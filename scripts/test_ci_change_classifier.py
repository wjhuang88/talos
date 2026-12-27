#!/usr/bin/env python3
"""Dependency-free adversarial tests for change-aware CI classification."""

from __future__ import annotations

import importlib.util
import subprocess
import sys
import tempfile
import re
import unittest
from pathlib import Path


sys.dont_write_bytecode = True
SCRIPT = Path(__file__).with_name("classify_ci_changes.py")
SPEC = importlib.util.spec_from_file_location("classify_ci_changes", SCRIPT)
if SPEC is None or SPEC.loader is None:
    raise RuntimeError(f"unable to load {SCRIPT}")
MODULE = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = MODULE
SPEC.loader.exec_module(MODULE)


def payload(*records: tuple[str, str]) -> bytes:
    return b"".join(
        status.encode("ascii") + b"\0" + path.encode("utf-8") + b"\0"
        for status, path in records
    )


class ClassifierTests(unittest.TestCase):
    def test_successful_reduced_classification_runs_reduced_preflight_only(self) -> None:
        workflow = (Path(__file__).parents[1] / ".github/workflows/ci.yml").read_text(
            encoding="utf-8"
        )
        preflight = workflow.split("\n  preflight:\n", 1)[1].split("\n  language-consumers:\n", 1)[0]
        self.assertIn("needs: [governance, classify-changes]", preflight)
        self.assertIn("if: needs.classify-changes.outputs.full_validation == 'false'", preflight)
        self.assertIn("if: needs.classify-changes.outputs.full_validation != 'false'", preflight)

    def test_native_runners_require_successful_registration(self) -> None:
        workflow = (Path(__file__).parents[1] / ".github/workflows/ci.yml").read_text()
        jobs = dict(re.findall(r"^  ([a-z-]+):\n(.*?)(?=^  [a-z-]+:\n|\Z)", workflow.split("jobs:\n", 1)[1], re.M | re.S))
        self.assertIn("needs: remote-governance-reconciliation", jobs["governance"])
        self.assertNotIn("continue-on-error", jobs["remote-governance-reconciliation"])
        for validator in ("validate_project_governance.sh", "validate_collaboration_claims.sh"):
            self.assertIn(validator, jobs["governance"])
        # Conditional jobs use Actions' default success() on both dependencies.
        # Check job conditions separately from cleanup steps and reporting jobs.
        for name in ("preflight", "language-consumers", "macos-desktop", "windows-workspace",
                     "windows-desktop", "linux-desktop", "windows-installer-fixture",
                     "testkit", "computer-host", "computer-linux"):
            header = jobs[name].split("    steps:", 1)[0]
            self.assertIn("needs: [governance, classify-changes]", header, name)
            self.assertNotRegex(header, r"(?i)\b(?:always|cancelled|failure)\s*\(", name)
            self.assertNotIn("continue-on-error", header, name)

    def test_gate_requires_linux_language_consumers_and_macos_desktop_for_full_validation(self) -> None:
        workflow = (Path(__file__).parents[1] / ".github/workflows/ci.yml").read_text()
        for job in ("language-consumers", "macos-desktop"):
            block = workflow.split(f"\n  {job}:\n", 1)[1].split("\n\n  ", 1)[0]
            self.assertIn("needs: [governance, classify-changes]", block)
            self.assertIn("needs.classify-changes.outputs.full_validation != 'false'", block)
        host = workflow.split("\n  language-consumers:\n", 1)[1].split("\n  macos-desktop:", 1)[0]
        self.assertIn("runs-on: ubuntu-latest", host)
        self.assertIn("run: bash scripts/validate_language_plugins.sh", host)
        name = "Linux language bundle host checks"
        self.assertIn(f"name: {name}", host)
        evidence = Path(__file__).with_name("verified_pr_ci.py").read_text()
        self.assertIn(f'"{name}"', evidence)
        gate = workflow.split("\n  macos-gate:\n", 1)[1].split("\n  windows-rust:", 1)[0]
        self.assertIn("needs: [classify-changes, preflight, language-consumers, macos-desktop, linux-desktop,", gate)
        self.assertIn('test "$PREFLIGHT" = success', gate)
        self.assertIn("needs.language-consumers.result", gate)
        self.assertIn('test "$PLUGINS" = "$expected"', gate)
        self.assertIn('test "$DESKTOP" = "$expected"', gate)

    def test_windows_gate_requires_workspace_and_desktop(self) -> None:
        workflow = (Path(__file__).parents[1] / ".github/workflows/ci.yml").read_text()
        gate = workflow.split("  windows-rust:", 1)[1].split("  windows-workspace:", 1)[0]
        self.assertIn("needs: [classify-changes, windows-workspace, windows-desktop]", gate)
        self.assertIn('test "$WORKSPACE_RESULT" = success', gate)
        self.assertIn('test "$DESKTOP_RESULT" = success', gate)
        self.assertIn("if: always()", gate)

    def assert_reduced(self, *records: tuple[str, str]) -> None:
        self.assertFalse(MODULE.classify_name_status(payload(*records)).full_validation)

    def assert_full(self, changed_paths: bytes) -> None:
        self.assertTrue(MODULE.classify_name_status(changed_paths).full_validation)

    def test_allowlisted_documentation_is_reduced(self) -> None:
        self.assert_reduced(("M", "README.md"), ("A", "docs/reference/new-guide.md"))
        self.assert_reduced(("M", "docs/backlog/active/GOV-005-change-aware-ci-routing.md"))
        self.assert_reduced(("M", "crates/talos-plugin/README.md"))
        self.assert_full(payload(("A", "plugins/README.md")))

    def test_code_dependencies_and_runtime_control_files_are_full(self) -> None:
        for path in (
            "crates/talos-tui/src/app.rs",
            "Cargo.toml",
            "Cargo.lock",
            "scripts/release_preflight.sh",
            "scripts/fixtures/case.json",
            "docs/reference/policy.json",
            "target/generated.bin",
            "plugins/languages/rust/src/lib.rs",
            "plugins/Cargo.lock",
            "crates/talos-text/src/symbol.rs",
            "crates/talos-text/src/symbol_queries.rs",
            "site/install.sh",
            "site/install.ps1",
            "site/app.js",
            "site/styles.css",
            "site/data.json",
        ):
            with self.subTest(path=path):
                self.assert_full(payload(("M", path)))

    def test_root_evolution_document_is_reduced_without_widening_allowlist(self) -> None:
        for status in ("A", "M"):
            with self.subTest(status=status):
                self.assert_reduced((status, "EVOLUTION.md"))
        self.assert_reduced(("M", "EVOLUTION.md"), ("M", "docs/BOARD.md"))
        self.assert_full(payload(("M", "EVOLUTION.md"), ("M", "Cargo.toml")))
        self.assert_full(payload(("D", "EVOLUTION.md")))
        for path in ("OTHER.md", "evolution.md", "nested/EVOLUTION.md", "EVOLUTION.md.sh"):
            with self.subTest(path=path):
                self.assert_full(payload(("M", path)))

    def test_site_html_is_reduced_but_mixed_code_is_full(self) -> None:
        self.assert_reduced(("M", "site/install.html"), ("A", "site/zh/install.html"))
        self.assert_full(payload(("M", "site/install.html"), ("M", "site/install.sh")))
        self.assert_full(payload(("M", "site/zh/docs.html"), ("M", "Cargo.toml")))
        self.assert_full(payload(("D", "site/install.html")))
        self.assert_full(payload(("M", "site/../other.html")))

    def test_governance_prose_is_reduced(self) -> None:
        for path in (
            "AGENTS.md",
            "docs/sop/TESTING.md",
        ):
            with self.subTest(path=path):
                self.assert_reduced(("M", path))

    def test_workflow_changes_require_full_validation(self) -> None:
        for name in ("ci.yml", "pages.yaml", "plugin-testkit.yml", "actions-maintenance.yml", "release.yml"):
            self.assert_full(payload(("M", f".github/workflows/{name}")))

    def test_optional_matrices(self) -> None:
        for path in ("Cargo.lock", "rust-toolchain.toml", ".github/workflows/ci.yml", ".cargo/config.toml"):
            self.assertTrue(all(MODULE.extra_checks([path]).values()))
        self.assertTrue(all(MODULE.extra_checks([]).values()))
        for path in ("crates/talos-tools/src/process_boundary/native_inventory.rs",
                     "crates/talos-agent/src/tests/session_computer.rs",
                     "crates/talos-core/tests/fixtures/computer/v1/request.json",
                     "scripts/accept_computer_host.py", "crates/talos-cli/src/tui_bridge/bundles.rs",
                     "crates/talos-cli/src/bundle/transport.rs", "crates/talos-plugin/src/archive.rs"):
            self.assertTrue(MODULE.extra_checks([path])["computer_host"], path)
        for path in ("crates/talos-text/src/lib.rs", "crates/talos-plugin-testkit/tests/fixtures/case",
                     "scripts/package_plugin_testkit.py", ".github/workflows/release.yml"):
            self.assertTrue(MODULE.extra_checks([path])["testkit"], path)
        self.assertFalse(any(MODULE.extra_checks(["docs/file.md"]).values()))
        self.assertFalse(MODULE.extra_checks(["crates/talos-memory/src/lib.rs"])["computer_host"])
        self.assertFalse(MODULE.extra_checks(["crates/talos-memory/src/lib.rs"])["testkit"])

    def test_plain_text_governance_manifest_is_reduced(self) -> None:
        self.assert_reduced(("M", ".agent-governance/manifest.yaml"))

    def test_mixed_change_is_full(self) -> None:
        self.assert_full(payload(("M", "docs/reference/guide.md"), ("M", "Cargo.toml")))

    def test_non_add_modify_status_is_full(self) -> None:
        for status in ("D", "R100", "C100", "T", "U", "X"):
            with self.subTest(status=status):
                self.assert_full(payload((status, "docs/reference/guide.md")))

    def test_malformed_empty_and_non_utf8_inputs_are_full(self) -> None:
        for changed_paths in (b"", b"M\0docs/reference/guide.md", b"M\0", b"M\0\xff\0"):
            with self.subTest(changed_paths=changed_paths):
                self.assert_full(changed_paths)

    def test_path_bypass_attempts_are_full(self) -> None:
        for path in (
            "/docs/reference/guide.md",
            "docs/../Cargo.md",
            "docs//reference/guide.md",
            "docs\\reference\\guide.md",
            "docs/reference/guide.md\nCargo.toml",
            "docs/reference/policy.json",
        ):
            with self.subTest(path=path):
                self.assert_full(payload(("M", path)))

    def test_missing_and_malformed_revisions_are_full(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            repo = Path(directory)
            for base, head in (("", "0" * 40), ("x" * 40, "0" * 40), ("0" * 40, "1" * 40)):
                with self.subTest(base=base, head=head):
                    self.assertTrue(MODULE.classify_repository(repo, base, head).full_validation)

    def test_real_git_changes_follow_fail_closed_routes(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            repo = Path(directory)

            def git(*args: str) -> str:
                completed = subprocess.run(
                    ["git", "-C", str(repo), *args],
                    check=True,
                    stdout=subprocess.PIPE,
                    text=True,
                )
                return completed.stdout.strip()

            git("init", "--quiet")
            git("config", "user.name", "CI fixture")
            git("config", "user.email", "ci-fixture@example.invalid")
            (repo / "docs" / "reference").mkdir(parents=True)
            guide = repo / "docs" / "reference" / "guide.md"
            guide.write_text("baseline\n", encoding="utf-8")
            git("add", ".")
            git("commit", "--quiet", "-m", "baseline")
            base = git("rev-parse", "HEAD")

            guide.write_text("documentation update\n", encoding="utf-8")
            git("commit", "--quiet", "-am", "docs update")
            docs_head = git("rev-parse", "HEAD")
            self.assertFalse(MODULE.classify_repository(repo, base, docs_head).full_validation)

            (repo / "site" / "zh").mkdir(parents=True)
            page = repo / "site" / "zh" / "install.html"
            page.write_text("<!doctype html><title>安装</title>\n", encoding="utf-8")
            git("add", ".")
            git("commit", "--quiet", "-m", "add site documentation")
            site_head = git("rev-parse", "HEAD")
            self.assertFalse(MODULE.classify_repository(repo, docs_head, site_head).full_validation)

            page.write_bytes(b"html\0binary")
            git("commit", "--quiet", "-am", "binary site content")
            self.assertTrue(
                MODULE.classify_repository(repo, site_head, git("rev-parse", "HEAD")).full_validation
            )

            git("mv", "docs/reference/guide.md", "docs/reference/renamed.md")
            git("commit", "--quiet", "-m", "rename docs")
            rename_head = git("rev-parse", "HEAD")
            self.assertTrue(MODULE.classify_repository(repo, docs_head, rename_head).full_validation)

            (repo / "Cargo.toml").write_text("[workspace]\n", encoding="utf-8")
            git("add", "Cargo.toml")
            git("commit", "--quiet", "-m", "mixed control change")
            mixed_head = git("rev-parse", "HEAD")
            self.assertTrue(MODULE.classify_repository(repo, base, mixed_head).full_validation)
            git("mv", "Cargo.toml", "docs/reference/was-manifest.md")
            git("commit", "--quiet", "-m", "rename across scope")
            self.assertTrue(all(MODULE.selected_checks(repo, mixed_head, git("rev-parse", "HEAD")).values()))
            self.assertTrue(all(MODULE.selected_checks(repo, "bad", mixed_head).values()))

    def test_real_git_rejects_disguised_non_prose_documents(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            repo = Path(directory)

            def git(*args: str) -> str:
                completed = subprocess.run(
                    ["git", "-C", str(repo), *args],
                    check=True,
                    stdout=subprocess.PIPE,
                    text=True,
                )
                return completed.stdout.strip()

            git("init", "--quiet")
            git("config", "user.name", "CI fixture")
            git("config", "user.email", "ci-fixture@example.invalid")
            (repo / "docs").mkdir()
            (repo / "docs" / "baseline.md").write_text("baseline\n", encoding="utf-8")
            git("add", ".")
            git("commit", "--quiet", "-m", "baseline")
            base = git("rev-parse", "HEAD")

            binary = repo / "docs" / "binary.md"
            binary.write_bytes(b"prose\0payload")
            git("add", ".")
            git("commit", "--quiet", "-m", "binary markdown")
            binary_head = git("rev-parse", "HEAD")
            self.assertTrue(MODULE.classify_repository(repo, base, binary_head).full_validation)

            executable = repo / "docs" / "executable.md"
            executable.write_text("#!/bin/sh\n", encoding="utf-8")
            git("add", "--chmod=+x", "docs/executable.md")
            git("commit", "--quiet", "-m", "executable markdown")
            executable_head = git("rev-parse", "HEAD")
            self.assertTrue(
                MODULE.classify_repository(repo, binary_head, executable_head).full_validation
            )

            # Construct the committed link without requiring host symlink privileges.
            link_blob = subprocess.check_output(
                ["git", "-C", str(repo), "hash-object", "-w", "--stdin"], input=b"baseline.md"
            ).decode().strip()
            git("update-index", "--add", "--cacheinfo", f"120000,{link_blob},docs/symlink.md")
            git("commit", "--quiet", "-m", "symlink markdown")
            symlink_head = git("rev-parse", "HEAD")
            self.assertTrue(
                MODULE.classify_repository(repo, executable_head, symlink_head).full_validation
            )

            git("update-index", "--chmod=-x", "docs/executable.md")
            git("commit", "--quiet", "-m", "remove executable bit")
            mode_removal_head = git("rev-parse", "HEAD")
            self.assertTrue(
                MODULE.classify_repository(repo, symlink_head, mode_removal_head).full_validation
            )


if __name__ == "__main__":
    unittest.main(verbosity=2)
