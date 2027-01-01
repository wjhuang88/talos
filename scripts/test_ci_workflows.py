"""Check the workflow inventory and execute the CI gate with offline inputs."""
from itertools import product
import os
from pathlib import Path
import re
import shutil
import subprocess
from textwrap import dedent
import unittest
from unittest.mock import patch

import validate_native_contracts as native

from stage_release_artifacts import CLI

ROOT = Path(__file__).resolve().parents[1]
WORKFLOWS = ROOT / ".github/workflows"
CI = (WORKFLOWS / "ci.yml").read_text(encoding="utf-8")
JOBS = dict(re.findall(r"^  ([a-z-]+):\n(.*?)(?=^  [a-z-]+:\n|\Z)", CI.split("jobs:\n", 1)[1], re.M | re.S))
EXPECTED = {"actions-maintenance.yml", "ci.yml", "pages.yml", "plugin-testkit.yml", "release.yml"}


class ContractTests(unittest.TestCase):
    def test_required_cases_belong_to_their_binary(self):
        expected = native.STORAGE | native.RUNTIME | native.WINDOWS | native.AGENT
        self.assertEqual([len(names) for names in expected.values()], [7, 3, 10, 15, 10, 4, 4, 1])
        lines = []
        for binary, names in expected.items():
            source = "unittests src/lib.rs" if binary.startswith("talos_") else f"tests/{binary}.rs"
            lines.append(f"     Running {source} (target/debug/deps/{binary}-1234567890abcdef)")
            lines.extend(f"test {name} ... ok" for name in names)
            lines.append(f"test result: ok. {len(names)} passed; 0 failed; 0 ignored; 0 measured; 0 filtered out")
        transcript = "\n".join(lines)
        native.require_passes(transcript, expected)
        native.require_passes(transcript.replace("/", "\\").replace("abcdef)", "abcdef.exe)"), expected)
        for names in expected.values():
            case = f"test {names[0]} ... ok"
            for substitute in ["", case.replace("ok", "FAILED"), case + "\n" + case, "test renamed ... ok"]:
                with self.assertRaises(ValueError):
                    native.require_passes(transcript.replace(case, substitute), expected)
        for invalid in ["test result: ok. 0 passed", transcript.replace("talos_memory-", "other-"),
                        transcript.replace("result: ok. 1 passed", "result: ok. 0 passed"),
                        transcript.rsplit("test result:", 1)[0],
                        transcript.replace("test result: ok", "test result: FAILED"),
                        transcript.replace("tests/i421_notebook.rs", "tests/other.rs"),
                        transcript + "\n" + transcript]:
            with self.assertRaises(ValueError):
                native.require_passes(invalid, expected)

    def test_failed_cargo_cannot_supply_evidence(self):
        result = subprocess.CompletedProcess(["cargo"], 101, stdout="test expected ... ok")
        with patch.object(subprocess, "run", return_value=result):
            with self.assertRaises(subprocess.CalledProcessError):
                native.verify(("talos-runtime", "--lib"), {"talos_runtime": ("expected",)})


class WorkflowTests(unittest.TestCase):
    def test_exact_inventory_and_timeouts(self):
        files = [p for p in WORKFLOWS.iterdir() if p.suffix.lower() in {".yaml", ".yml"}]
        self.assertEqual({p.name for p in files}, EXPECTED)
        for path in files:
            self.assertFalse(path.is_symlink())
            text = path.read_text(encoding="utf-8").split("\njobs:\n", 1)[1]
            for block in re.split(r"^  [\w-]+:\n", text, flags=re.M):
                if "\n    runs-on:" in block:
                    self.assertRegex(block, r"\n    timeout-minutes: [1-9]\d*\n", path.name)

    def test_no_ordinary_windows_step_overrides_success(self):
        windows = JOBS["windows-workspace"]
        ordinary, diagnostics = windows.split("      - name: Diagnose concurrent SQLite")
        self.assertNotIn("        if:", ordinary)
        self.assertNotIn("continue-on-error", windows)
        self.assertNotIn("--no-fail-fast", windows)
        self.assertIn('    "started=true" >> $env:GITHUB_OUTPUT\n            cargo test --workspace', ordinary)
        self.assertIn("steps.workspace.outputs.started == 'true'", diagnostics)
        self.assertIn("steps.wal.outcome == 'failure'", diagnostics)
        self.assertIn("failure() && steps.workspace.outcome == 'failure'", diagnostics)
        self.assertNotIn("validate_collaboration_claims.sh", JOBS["windows-desktop"])
        self.assertIn("runtime_lease::", JOBS["linux-desktop"])
        for name in ("linux-desktop", "preflight", "windows-workspace"):
            self.assertIn("validate_native_contracts.py", JOBS[name])
            self.assertNotIn("validate_i334_sdk_acceptance.py", JOBS[name])
            self.assertNotIn("tests::i334_sdk_durable_standalone_interrupt", JOBS[name])

    def test_reuse_workspace_results_without_losing_isolation(self):
        win = JOBS["windows-workspace"]
        graph = "cargo test --workspace --locked --features talos-runtime/shared-composition"
        self.assertIn(graph + " --no-run", win)
        self.assertIn(graph + " --lib --color never -- --exact $checkpoint --nocapture", win)
        self.assertIn(graph + " --color never -- --nocapture @filters", win)
        self.assertIn(f"$checkpoint = '{native.CHECKPOINT}'", win)
        self.assertLess(win.index("--checkpoint $log"), win.index("@('--skip', $checkpoint)"))
        self.assertIn("--windows windows-workspace-tests.log", win)
        for redundant in ("-p talos-agent --lib", "--test i300_native_pull", "--test git_pull_prepared"):
            self.assertNotIn(redundant, win)
        mac = JOBS["preflight"]
        self.assertIn("--features local-storage --lib --test vector_source", mac)
        self.assertIn('--macos "$RUNNER_TEMP/workspace.log" "$RUNNER_TEMP/local-storage.log"', mac)
        self.assertIn("filesystem_error=PermissionDenied", mac)
        self.assertIn("test result: ok. 1 passed", mac)
        self.assertIn("cargo build --locked -p talos-cli", mac)

    def test_cache_and_debug_settings_keep_release_and_local_defaults(self):
        for name in ("preflight", "windows-workspace"):
            for key in ("CARGO_PROFILE_DEV_DEBUG", "CARGO_PROFILE_TEST_DEBUG", "CARGO_INCREMENTAL"):
                self.assertIn(f'{key}: "0"', JOBS[name])
            self.assertIn("save-if: ${{ github.event_name == 'push' && github.ref == 'refs/heads/main' }}", JOBS[name])
            self.assertNotIn("DEBUG_ASSERTIONS", JOBS[name])
        self.assertNotIn("CARGO_PROFILE_", (ROOT / "scripts/release_preflight.sh").read_text())
        kit = (WORKFLOWS / "plugin-testkit.yml").read_text()
        self.assertIn("save-if: ${{ github.event_name != 'pull_request' }}", kit)
        self.assertIn("cargo build --release --locked -p talos-plugin-testkit", kit)

    def test_only_windows_desktop_runs_the_full_suite_serially(self):
        command = "cargo test -p talos-desktop --features desktop-ui --locked"
        for name in ("windows-desktop", "macos-desktop", "linux-desktop"):
            tests = [line.strip() for line in JOBS[name].splitlines()
                     if line.strip().startswith("cargo test -p talos-desktop ")]
            suffix = " -- --test-threads=1" if name == "windows-desktop" else ""
            self.assertEqual(tests, [command + suffix], name)
            self.assertNotIn("RUST_TEST_THREADS", JOBS[name])

    def test_unix_actions_follow_existing_computer_sessions(self):
        self.assertRegex(CI, r"\n  COMPUTER_ACTION_SOURCE: '[0-9a-f]{40}'\n")
        for job, os_name, previous in (
            ("computer-host", "apple-darwin", "run: python -B scripts/accept_computer_host.py\n"),
            ("computer-linux", "unknown-linux-musl", "computer-gnu.log"),
        ):
            before, after = JOBS[job].split("ref: ${{ env.COMPUTER_ACTION_SOURCE }}")
            for cpu in ("x86_64", "aarch64"):
                self.assertIn(f"target: {cpu}-{os_name} }}", before)
            self.assertIn(previous, before)
            self.assertIn("persist-credentials: false", after)
            self.assertIn("path: target/computer-actions", after)
            self.assertIn("SOURCE: ${{ env.COMPUTER_ACTION_SOURCE }}", after)
            self.assertNotIn("continue-on-error", JOBS[job])
            run = "python -B scripts/accept_computer_host.py --actions"
            if job == "computer-host":
                self.assertIn("if: runner.os == 'macOS'", before.rsplit("- uses:", 1)[1])
                self.assertIn("if: runner.os == 'macOS'", after)
            else:
                run = "dbus-run-session -- " + run
            self.assertIn("run: " + run, after)

    def test_selected_jobs_and_release_only_call_one_kit(self):
        for name in ("testkit", "computer-linux", "computer-host"):
            self.assertIn("needs: [governance, classify-changes]", JOBS[name])
            self.assertIn("github.event_name == 'pull_request'", JOBS[name])
            output = "testkit" if name == "testkit" else "computer_host"
            self.assertIn(f"needs.classify-changes.outputs.{output} != 'false'", JOBS[name])
        kit = (WORKFLOWS / "plugin-testkit.yml").read_text(encoding="utf-8")
        self.assertNotIn("  pull_request:", kit)
        self.assertIn("ref: ${{ inputs.commit }}", kit)
        self.assertIn("commit: ${{ github.event.pull_request.head.sha }}", JOBS["testkit"])
        release = (WORKFLOWS / "release.yml").read_text(encoding="utf-8")
        for source in (CI, release):
            self.assertEqual(source.count("uses: ./.github/workflows/plugin-testkit.yml"), 1)
        self.assertEqual(release.count("if-no-files-found: error"), 5)
        self.assertIn("merge-multiple: false", release)
        self.assertLess(release.index("stage_release_artifacts.py"), release.index("Generate checksum"))
        for target, filename in CLI.items():
            self.assertEqual(kit.count("target: " + target), 1)
            self.assertIn("name: " + filename.split(".", 1)[0] + "\n", release)
            self.assertIn("/" + filename + "\n          if-no-files-found: error", release)
        self.assertNotIn("--before", release)
        pages = (WORKFLOWS / "pages.yml").read_text(encoding="utf-8")
        self.assertLess(pages.index("validate_public_site.sh"), pages.index("actions/upload-pages-artifact"))

    def test_maintenance_is_manual_and_read_only_by_default(self):
        workflow = (WORKFLOWS / "actions-maintenance.yml").read_text(encoding="utf-8")
        self.assertNotIn("\n  push:", workflow)
        self.assertIn("default: true", workflow)
        self.assertEqual(workflow.count("actions: write"), 1)
        cleanup = workflow.split("  cleanup:\n")[1].split("\n  report:")[0]
        self.assertIn("github.event_name == 'workflow_dispatch'", cleanup)
        self.assertIn("github.ref == 'refs/heads/main'", cleanup)
        self.assertIn("github.event.inputs.dry_run == 'false'", cleanup)
        self.assertIn("actions: write", cleanup)
        self.assertIn("actions_maintenance.py --apply", cleanup)

    def test_language_filters_require_unique_success(self):
        script = (ROOT / "scripts/validate_language_consumers.sh").read_text(encoding="utf-8")
        helper = "require_pass() {" + script.split("require_pass() {", 1)[1].split("\n}", 1)[0] + "\n}"
        for lines, code, ok in [(0, 0, False), (2, 0, False), (1, 1, False), (1, 0, True)]:
            mock = "cargo() {\n" + "echo 'test expected ... ok'\n" * lines + f"return {code}\n}}\n"
            result = subprocess.run([shutil.which("bash") or "bash", "-ec",
                                     mock + helper + "\nrequire_pass expected"], capture_output=True, timeout=10)
            self.assertEqual(result.returncode == 0, ok)

    def test_aggregate_requires_every_selected_result(self):
        script = dedent(JOBS["macos-gate"].split("        run: |\n")[1])
        for reduced, kit, computer in product(("true", "false"), repeat=3):
            native = "skipped" if reduced == "true" else "success"
            hosts = "success" if computer == "true" else "skipped"
            env = dict(REDUCED=reduced, NEED_KIT=kit, NEED_COMPUTER=computer, CLASSIFICATION="success",
                       INSTALLER="success", PREFLIGHT="success", DESKTOP=native, LINUX=native,
                       PLUGINS=native, KIT="success" if kit == "true" else "skipped", HOST=hosts, DOWNLOAD=hosts)
            # Use the runner's errexit semantics, once per group of fixtures.
            cases = []
            for key, expected in env.items():
                if expected in ("true", "false"):
                    continue
                for status in ("failure", "cancelled", "skipped", "success", ""):
                    if status != expected:
                        cases.append(f"(set -e; {key}={status}; gate)\nif [ $? -eq 0 ]; then exit 1; fi")
            command = "gate() {\n" + script + "\n}\n(set -e; gate)\nif [ $? -ne 0 ]; then exit 1; fi\n"
            subprocess.run([shutil.which("bash") or "bash", "-c", command + "\n".join(cases)], check=True,
                           env={**os.environ, **env}, timeout=20)


if __name__ == "__main__":
    unittest.main()
