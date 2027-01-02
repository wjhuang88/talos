"""Check the workflow inventory and execute the CI gate with offline inputs."""
from datetime import date
import io
from itertools import product
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory
from textwrap import dedent
import unittest
from unittest.mock import patch

import validate_ci_checks as checks
import validate_native_contracts as native

from stage_release_artifacts import CLI

ROOT = Path(__file__).resolve().parents[1]
WORKFLOWS = ROOT / ".github/workflows"
CI = (WORKFLOWS / "ci.yml").read_text(encoding="utf-8")
JOBS = dict(re.findall(r"^  ([a-z-]+):\n(.*?)(?=^  [a-z-]+:\n|\Z)", CI.split("jobs:\n", 1)[1], re.M | re.S))
EXPECTED = {"actions-maintenance.yml", "ci.yml", "pages.yml", "plugin-testkit.yml", "release.yml"}


class InventoryTests(unittest.TestCase):
    def test_project_governance_enforces_inventory(self):
        self.assertIn("run: ./scripts/validate_project_governance.sh .", JOBS["governance"])
        self.assertIn("run: ./scripts/validate_project_governance.ps1 .", JOBS["windows-workspace"])
        shell = (ROOT / "scripts/validate_project_governance.sh").read_text(encoding="utf-8")
        powershell = (ROOT / "scripts/validate_project_governance.ps1").read_text(encoding="utf-8")
        self.assertIn('if ! python3 -B "$root/scripts/validate_ci_checks.py"; then\n'
                      '  error "CI inventory validation failed"', shell)
        self.assertIn('Join-Path $script:Root "scripts/validate_ci_checks.py"', powershell)
        self.assertIn('& $PythonCommand.Source -B $CiValidator\n'
                      '    if ($LASTEXITCODE -ne 0) {\n'
                      '        Add-ErrorMessage "CI inventory validation failed"', powershell)
        guide = (ROOT / "AGENTS.md").read_text(encoding="utf-8")
        manifest = (ROOT / ".agent-governance/manifest.yaml").read_text(encoding="utf-8")
        for key, path in (("testing_policy", "docs/sop/TESTING.md"),
                          ("ci_checks", "docs/reference/ci-checks.tsv"),
                          ("ci_validator", "scripts/validate_ci_checks.py")):
            self.assertIn(path, guide)
            self.assertIn(f'\n  {key}: "{path}"\n', manifest)
            self.assertTrue((ROOT / path).is_file())

    def test_unregistered_nested_and_expired_invocations(self):
        workflow = """name: CI
jobs:
  example:
    steps:
      - name: Example
        run: bash scripts/outer.sh
"""
        with TemporaryDirectory() as directory:
            root = Path(directory)
            scripts = root / "scripts"
            scripts.mkdir()
            (scripts / "outer.sh").write_text('python3 "$root/scripts/inner.py"')
            inner = scripts / "inner.py"
            inner.write_text("def check():\n    import helper\nfiles = ['scripts/unrelated.py']")
            nested = scripts / "lib"
            nested.mkdir()
            (scripts / "helper.py").write_text('import subprocess\nsubprocess.run(["bash", "scripts/lib/probe.sh"])')
            probe = nested / "probe.sh"
            probe.write_text("echo ready")
            unrelated = scripts / "unrelated.py"
            unrelated.write_text("print(1)")
            current = checks.inventory(workflow, root)
            row = dict(job="example", contract="Example", owner="@maintainer", seconds="4",
                       isolation="independent features", review="fixture changes", expires="2027-02-01",
                       exit="fold into integration tests", signature=current["example", "Example"])
            today = date(2027, 1, 1)
            checks.validate(current, [row], today)
            unrelated.write_text("print(2)")
            probe.write_text("# comment only\necho ready\n")
            self.assertEqual(checks.inventory(workflow, root), current)
            probe.write_text("cargo test --locked")
            with self.assertRaises(ValueError):
                checks.validate(checks.inventory(workflow, root), [row], today)
            probe.write_text("echo ready")
            for label in ("Extra", "Example"):
                with self.assertRaises(ValueError):
                    checks.validate(current, [row, dict(row, contract=label, signature=None)], today)
            for field in ("owner", "isolation", "review", "seconds", "exit", "expires"):
                with self.assertRaises(ValueError):
                    checks.validate(current, [{**row, field: ""}], today)
            for value in (dict(exit="TBD"), dict(expires="20270201"), dict(seconds=None),
                          dict(expires="2027-13-01"), dict(seconds="-2")):
                with self.assertRaises(ValueError):
                    checks.validate(current, [{**row, **value}], today)
            temporary = ("example", "I334 acceptance")
            with self.assertRaises(ValueError):
                checks.validate({temporary: row["signature"]},
                                [dict(row, contract=temporary[1], expires="permanent")], today)
            with self.assertRaises(ValueError):
                checks.validate(current, [row], date(2027, 2, 1))
            with self.assertRaises(ValueError):
                checks.validate(current, [], today)
            added = workflow + "      - name: Extra\n        run: cargo test --locked\n"
            with self.assertRaises(ValueError):
                checks.validate(checks.inventory(added, root), [row], today)
            inner.write_text('import subprocess\nsubprocess.run(["cargo", "test", "--locked"])')
            with self.assertRaises(ValueError):
                checks.validate(checks.inventory(workflow, root), [row], today)
            for extra in ("run: cargo test --locked", "uses: example/action@v1"):
                with self.assertRaises(ValueError):
                    checks.inventory(workflow + "      - " + extra + "\n", root)
            (scripts / "outer.sh").write_text(r".\scripts\lib\probe.sh")
            windows = checks.inventory(workflow, root)
            probe.write_text("cargo check --locked")
            self.assertNotEqual(windows, checks.inventory(workflow, root))
            (scripts / "outer.sh").write_text("scripts/lib/probe.sh \\\n  --offline")
            continued = checks.inventory(workflow, root)
            probe.write_text("cargo test --locked")
            self.assertNotEqual(continued, checks.inventory(workflow, root))

    def test_python_helper_path_assigned_before_execution(self):
        with TemporaryDirectory() as directory:
            root = Path(directory)
            scripts = root / "scripts"
            scripts.mkdir()
            helper = scripts / "gate.sh"
            for path in ('Path(__file__).resolve().with_name("gate.sh")', r'r"scripts\gate.sh"'):
                (scripts / "run.py").write_text(
                    f"import subprocess\nfrom pathlib import Path\ngate = {path}\n"
                    'command = ["bash", gate]\ncommand = command + ["--check"]\n'
                    'subprocess.run(command, check=True)')
                helper.write_text("echo start")
                before = checks.signature("python3 scripts/run.py", root)
                helper.write_text("cargo test --locked")
                self.assertNotEqual(before, checks.signature("python3 scripts/run.py", root))

    def test_nested_python_entrypoint_uses_its_own_directory(self):
        with TemporaryDirectory() as directory:
            root = Path(directory)
            nested = root / "scripts/lib"
            nested.mkdir(parents=True)
            (nested / "run.py").write_text('import check\ncheck.main()')
            helper = nested / "check.py"
            helper.write_text("def main(): pass")
            command = "python3 scripts/lib/run.py"
            before = checks.signature(command, root)
            helper.write_text('def main():\n    import subprocess\n    subprocess.run(["cargo", "test", "--locked"])')
            self.assertNotEqual(before, checks.signature(command, root))


class ContractTests(unittest.TestCase):
    @staticmethod
    def transcript(expected):
        lines = []
        for binary, names in expected.items():
            source = "unittests src/lib.rs" if binary.startswith("talos_") else f"tests/{binary}.rs"
            lines.append(f"     Running {source} (target/debug/deps/{binary}-1234567890abcdef)")
            lines.append(f"running {len(names)} tests")
            lines.extend(f"test {name} ... ok" for name in names)
            lines.append(f"test result: ok. {len(names)} passed; 0 failed; 0 ignored; 0 measured; 0 filtered out")
        return "\n".join(lines)

    def test_required_cases_belong_to_their_binary(self):
        expected = native.STORAGE | native.RUNTIME | native.WINDOWS | native.AGENT
        self.assertEqual([len(names) for names in expected.values()], [7, 3, 10, 15, 10, 4, 4, 1])
        transcript = self.transcript(expected)
        native.require_passes(transcript, expected)
        native.require_passes(transcript.replace("/", "\\").replace("abcdef)", "abcdef.exe)"), expected)
        for names in expected.values():
            case = f"test {names[0]} ... ok"
            for substitute in ["", case.replace("ok", "FAILED"), case + "\n" + case, "test renamed ... ok"]:
                with self.assertRaises(ValueError):
                    native.require_passes(transcript.replace(case, substitute), expected)
        for invalid in ["test result: ok. 0 passed", transcript.replace("talos_memory-", "other-"),
                        transcript.replace("running 7 tests", ""),
                        transcript.replace("result: ok. 1 passed", "result: ok. 0 passed"),
                        transcript.rsplit("test result:", 1)[0],
                        transcript.replace("test result: ok", "test result: FAILED"),
                        transcript.replace("tests/i421_notebook.rs", "tests/other.rs"),
                        transcript + "\n" + transcript]:
            with self.assertRaises(ValueError):
                native.require_passes(invalid, expected)

    def test_next_cargo_header_can_precede_the_previous_libtest_summary(self):
        # Cargo writes headers to stderr. A Windows pipeline or an Actions
        # log can receive one before it drains the previous process' stdout.
        lines = [
            "Running tests/replay.rs (target/debug/deps/replay-1234567890abcdef)",
            "running 1 test",
            "test restored ... ok",
            "Running tests/other.rs (target/debug/deps/other-1234567890abcdef)",
            "test result: ok. 1 passed; 0 failed; 0 ignored",
            "running 1 test",
            "test checked ... ok",
            "test result: ok. 1 passed; 0 failed; 0 ignored",
        ]
        expected = {"replay": ("restored",), "other": ("checked",)}
        native.require_passes("\n".join(lines), expected)
        with self.assertRaises(ValueError):
            native.require_passes("\n".join(lines[:4] + lines[5:]), expected)
        lines[2], lines[6] = lines[6], lines[2]
        with self.assertRaises(ValueError):
            native.require_passes("\n".join(lines), expected)

    def test_late_and_early_headers_keep_the_original_executable_order(self):
        expected = {"replay": ("restored",), "other": ("checked",)}
        first, *body = self.transcript({"replay": ("restored",)}).splitlines()
        second, *last = self.transcript({"other": ("checked",)}).splitlines()
        native.require_passes("\n".join(body + [first]), {"replay": ("restored",)})
        for lines in ([first, second] + body + last,
                      [first] + body + last[:2] + [second] + last[2:]):
            native.require_passes("\n".join(lines), expected)
        # A child libtest summary cannot complete a larger parent suite.
        child = ["running 1 test", "test nested ... ok", last[-1]]
        parent = ["running 2 tests", *child, "test plain ... ok", body[1],
                  body[-1].replace("1 passed", "2 passed")]
        native.require_passes("\n".join([first, second] + parent + last), expected)
        for invalid in ([second, first] + body + last, [first, second] + parent[:-1] + last,
                        [first, second] + body[1:] + last, [first, second] + body + body):
            with self.assertRaises(ValueError):
                native.require_passes("\n".join(invalid), expected)

    def test_windows_cargo_diagnostics_preserve_unicode_and_failure(self):
        warning = "warning: talos-config: models.toml compressed: 10 → 2 bytes"
        text = warning + "\n" + self.transcript(native.STORAGE | native.RUNTIME)
        for code in (0, 101):
            result = subprocess.CompletedProcess(["cargo"], code, stdout=text)
            buffer = io.BytesIO()
            with (io.TextIOWrapper(buffer, encoding="cp1252") as stream,
                  patch.object(sys, "stdout", stream), patch.object(sys, "argv", ["selector"]),
                  patch.object(native, "report_tree"), patch.object(subprocess, "run", return_value=result)):
                if code:
                    with self.assertRaises(subprocess.CalledProcessError) as error:
                        native.main()
                    self.assertEqual(error.exception.returncode, code)
                else:
                    native.main()
                self.assertIn(warning, buffer.getvalue().decode("utf-8"))

    def test_windows_compact_requires_checkpoint_in_the_ordinary_suite(self):
        with TemporaryDirectory() as folder:
            log = Path(folder) / "workspace.log"
            cases = native.STORAGE | native.WINDOWS
            log.write_text(self.transcript(cases), encoding="utf-8")
            with (patch.object(sys, "argv", ["selector", "--windows", str(log)]),
                  patch.object(native, "report_tree"), patch.object(native, "verify") as verify,
                  patch.dict(os.environ, TALOS_TEST_CHECKPOINT_FIXTURE="compact")):
                with self.assertRaisesRegex(ValueError, native.CHECKPOINT):
                    native.main()
                verify.assert_not_called()
                log.write_text(self.transcript(cases | native.AGENT), encoding="utf-8-sig")
                native.main()
                verify.assert_called_once_with(
                    ("talos-runtime", "--features", "local-storage", "--lib", "--test", "i421_notebook"),
                    native.RUNTIME)

    def test_macos_denial_requires_named_pass_and_real_filesystem_error(self):
        lines = [line.strip() for line in JOBS["preflight"].splitlines()
                 if line.strip().startswith("grep ") and '"${result_log}"' in line]
        evidence = ("test pending_submission::tests::recovery_preserves_filesystem_permission_errors ... ok\n"
                    "test result: ok. 1 passed; 0 failed; 0 ignored\n"
                    "pending-journal permission fixture filesystem_error=PermissionDenied\n")
        with TemporaryDirectory() as folder:
            log = Path(folder) / "denial.log"
            for text in (evidence, evidence.replace("PermissionDenied", "NotFound"),
                         evidence.replace("1 passed", "0 passed"), evidence.replace("recovery_", "other_")):
                log.write_text(text, encoding="utf-8")
                result = subprocess.run(["bash", "-eu", "-c", "\n".join(lines)],
                                        env={**os.environ, "result_log": str(log)},
                                        stdout=subprocess.DEVNULL, timeout=10)
                self.assertEqual(result.returncode == 0, text == evidence)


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
        self.assertIn("$log = Join-Path $PWD 'windows-agent-checkpoint-validation.log'", ordinary)
        self.assertIn("Tee-Object -FilePath $log", ordinary)
        upload = diagnostics.split("Upload Windows workspace failure logs", 1)[1].split("      - name:", 1)[0]
        for path in ("windows-agent-checkpoint-validation.log", "windows-workspace-tests.log",
                     "windows-workspace-failures.log", "windows-workspace-processes.jsonl"):
            self.assertIn(f"\n            {path}\n", upload)
        self.assertNotIn("validate_collaboration_claims.sh", JOBS["windows-desktop"])
        self.assertIn("runtime_lease::", JOBS["linux-desktop"])
        for name in ("linux-desktop", "preflight", "windows-workspace"):
            self.assertIn("validate_native_contracts.py", JOBS[name])
            self.assertNotIn("validate_i334_sdk_acceptance.py", JOBS[name])
            self.assertNotIn("tests::i334_sdk_durable_standalone_interrupt", JOBS[name])

    def test_reuse_workspace_results_without_losing_isolation(self):
        win = JOBS["windows-workspace"]
        graph = ("cargo test --workspace --locked --features talos-runtime/shared-composition "
                 "--config $env:TALOS_WINDOWS_CARGO_CONFIG")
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

    def test_windows_signature_dependency_profile_is_scoped_and_cached(self):
        key = "TALOS_WINDOWS_CARGO_CONFIG"
        win = JOBS["windows-workspace"]
        profile = "profile.dev.package.curve25519-dalek.opt-level=2"
        self.assertIn(f'\n      {key}: "{profile}"\n', win.split("    steps:", 1)[0])
        self.assertIn(f"\n          env-vars: {key}\n", win.split("Swatinem/rust-cache@", 1)[1])
        self.assertEqual(win.count(f"--config $env:{key}"), 4)
        self.assertIn(f"cargo run -p talos-cli --locked --config $env:{key} -- --mock", win)
        self.assertEqual(CI.count(key), 6)
        self.assertEqual(CI.count(profile), 1)
        for path in [*WORKFLOWS.glob("*.yml"), ROOT / "scripts/release_preflight.sh"]:
            if path.name != "ci.yml":
                self.assertNotIn(key, path.read_text(encoding="utf-8"), path)
                self.assertNotIn(profile, path.read_text(encoding="utf-8"), path)

    def test_cache_and_debug_settings_keep_release_and_local_defaults(self):
        for name in ("preflight", "windows-workspace"):
            for key in ("CARGO_PROFILE_DEV_DEBUG", "CARGO_PROFILE_TEST_DEBUG", "CARGO_INCREMENTAL"):
                self.assertIn(f'{key}: "0"', JOBS[name])
            self.assertNotIn("DEBUG_ASSERTIONS", JOBS[name])
        self.assertNotIn("CARGO_PROFILE_", (ROOT / "scripts/release_preflight.sh").read_text())

    def test_full_main_runs_can_repopulate_the_same_caches(self):
        main_only = ("${{ github.ref == 'refs/heads/main' && "
                     "(github.event_name == 'push' || github.event_name == 'workflow_dispatch') }}")
        for name in ("preflight", "windows-workspace", "macos-desktop", "windows-desktop",
                     "linux-desktop", "language-consumers", "computer-host", "computer-linux"):
            policy = "false" if name.startswith("computer-") else main_only
            self.assertEqual(re.findall(r"^ +save-if: (.+)$", JOBS[name], re.M), [policy], name)
        self.assertIn("cache-targets: false", JOBS["language-consumers"])
        kit = (WORKFLOWS / "plugin-testkit.yml").read_text()
        self.assertIn("save-if: ${{ github.event_name != 'pull_request' }}", kit)
        self.assertIn("cargo build --release --locked -p talos-plugin-testkit", kit)

    def test_workspace_linkers_leave_other_jobs_unchanged(self):
        win = "CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER"
        settings = JOBS["windows-workspace"].split("    steps:", 1)[0]
        self.assertIn(f"\n      {win}: rust-lld.exe\n", settings)
        flags = "CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS"
        self.assertIn(f'\n      {flags}: "-C link-arg=/DEBUG:NONE"\n', settings)
        mac = "CARGO_TARGET_AARCH64_APPLE_DARWIN_RUSTFLAGS"
        setup, rest = JOBS["preflight"].split("      - name: Configure macOS workspace linker\n")
        self.assertIn("          components: llvm-tools\n", setup)
        self.assertNotIn("Swatinem/rust-cache@", setup)
        config, _ = rest.split("      - uses: Swatinem/rust-cache@", 1)
        self.assertIn("if: needs.classify-changes.outputs.full_validation != 'false'", config)
        self.assertIn("$(rustc --print sysroot)/lib/rustlib/aarch64-apple-darwin/bin/gcc-ld/ld64.lld", config)
        self.assertIn('"$linker" --version', config)
        self.assertIn(f'{mac}=-C link-arg=-fuse-ld=lld -C link-arg=--ld-path=$linker" >> "$GITHUB_ENV"', config)
        for key in (win, flags, mac):
            self.assertEqual(CI.count(key), 1)
        # Test Kit sets the same target variable for its static CRT.
        for key in (win, "/DEBUG:NONE", mac):
            for path in WORKFLOWS.glob("*.yml"):
                if path.name != "ci.yml":
                    self.assertNotIn(key, path.read_text(encoding="utf-8"), path)
            self.assertNotIn(key, (ROOT / "scripts/release_preflight.sh").read_text())
        kit = (WORKFLOWS / "plugin-testkit.yml").read_text(encoding="utf-8")
        self.assertIn(f'export {flags}="-C target-feature=+crt-static"', kit)

    def test_manual_validation_selects_full_checks_without_cancelling_pushes(self):
        self.assertIn("\n  workflow_dispatch:\n", CI.split("concurrency:", 1)[0])
        self.assertIn("group: ci-${{ github.event_name }}-${{ github.ref }}", CI)
        self.assertIn("cancel-in-progress: ${{ github.event_name != 'workflow_dispatch' }}", CI)
        self.assertIn('if [[ -n "$BASE" ]] && git diff --quiet "$BASE...HEAD" -- .github/workflows;',
                      JOBS["governance"])
        classifier = dedent(JOBS["classify-changes"].split("        run: |\n")[1])
        with TemporaryDirectory() as folder:
            output = Path(folder) / "classification"
            subprocess.run([shutil.which("bash") or "bash", "-c", classifier], check=True,
                           env={"EVENT_NAME": "workflow_dispatch", "GITHUB_OUTPUT": str(output)}, timeout=10)
            self.assertEqual(output.read_text().splitlines(),
                             ["full_validation=true", "checkpoint_fixture=full", "reason=manual full validation"])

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
