"""Exercise the release job's complete five-target asset contract without publishing."""

import hashlib
import json
import os
import re
from pathlib import Path
import subprocess
import tempfile
import textwrap
import tomllib
import unittest
from unittest.mock import patch

from package_plugin_testkit import (
    check_archive, check_directory, check_native, qualify_archive, qualify_directories, qualify_native,
    qualify_protocol,
)
from verify_plugin_testkit_release import verify


class TestKitRelease(unittest.TestCase):
    def test_protocol_requires_both_counts_and_distinct_redacted_failures(self):
        report = "offline-only protocol=1.0 requests=2 results=1 errors=1\n"
        valid = subprocess.CompletedProcess([], 0, report, "")
        lost = subprocess.CompletedProcess([], 1, "", "Error: helper reply indeterminate\n")
        invalid = subprocess.CompletedProcess([], 1, "", "Error: invalid helper protocol recording\n")
        success = [valid, lost, lost, invalid]
        with tempfile.TemporaryDirectory() as tmp:
            for index, bad in (
                (0, subprocess.CompletedProcess([], 0, report.replace("errors=1", "errors=0"), "")),
                (1, invalid),
                (2, valid),
                (3, subprocess.CompletedProcess([], 1, "", invalid.stderr + "private request")),
            ):
                results = success.copy()
                results[index] = bad
                with self.subTest(index=index), patch("package_plugin_testkit.subprocess.run", side_effect=results):
                    with self.assertRaises(ValueError):
                        qualify_protocol("kit", Path(tmp))

    def test_native_qualification_rejects_a_helper_only_report(self):
        target = "x86_64-pc-windows-msvc"

        def inspect(args, **kwargs):
            tool, action, flag, assertion, path = args
            self.assertEqual((tool, action, flag), (program, "inspect-native", "--target"))
            if assertion != target:
                return subprocess.CompletedProcess(args, 1, "", "invalid native bundle identity, protocol or target")
            digest = hashlib.sha256(path.read_bytes()).hexdigest()
            lines = [
                f"static-only publisher=unverified kit-probe 1.0.0 {target} sha256:{digest}",
                f"component probe test.probe 1.0.0 ABI 1 plugins/probe/helper.exe 3 sha256:{image_digest}",
            ]
            return subprocess.CompletedProcess(args, 0, "\n".join(lines) + "\n", "")

        with tempfile.TemporaryDirectory() as tmp:
            program = Path(tmp) / "kit.exe"
            program.write_bytes(b"kit")
            image_digest = hashlib.sha256(program.read_bytes()).hexdigest()
            with patch("package_plugin_testkit.subprocess.run", side_effect=inspect):
                with self.assertRaisesRegex(ValueError, "unexpected native inspection report"):
                    qualify_native(program, Path(tmp), target)

    def test_native_damage_requires_the_right_path_and_a_clean_rejection(self):
        args = ["inspect-native", "--target", "x86_64-unknown-linux-musl"]
        error = "plugins/probe/bin/query: digest mismatch"
        for code, stdout, stderr in ((0, "", error), (-1, "", error), (1, "partial", error),
                                     (1, "", "plugins/probe/bin/worker: digest mismatch")):
            with self.subTest(code=code, stdout=stdout, stderr=stderr), tempfile.TemporaryDirectory() as tmp:
                result = subprocess.CompletedProcess(args, code, stdout, stderr)
                with patch("package_plugin_testkit.subprocess.run", return_value=result):
                    with self.assertRaisesRegex(ValueError, "did not reject"):
                        check_native("kit", Path(tmp), b"fixture", args, error=error)

    def test_directory_matrix_keeps_static_dynamic_and_recovery_cases(self):
        with patch("package_plugin_testkit.check_directory") as check:
            qualify_directories("kit", Path("."))
        cases = [(call.args[2], call.kwargs) for call in check.call_args_list]
        self.assertEqual(len(cases), 9)
        self.assertIn(b"i32.const 1)", cases[0][0])
        self.assertEqual(cases[0][1], {})
        self.assertTrue(cases[1][1]["damaged"])
        self.assertIn(b"i32.const 99)", cases[2][0])
        self.assertIn("unsupported provider ABI version", cases[2][1]["errors"])
        self.assertIn(b"i64.const 0", cases[3][0])
        self.assertIn("provider response decode failed", cases[3][1]["errors"])
        self.assertIn(b"loop", cases[4][0])
        self.assertIn("execution timed out", cases[4][1]["errors"])
        self.assertIn(b"i32.const 99)", cases[5][0])
        self.assertEqual(cases[6][0], cases[4][0])
        for index, delay in ((5, 0), (6, 10)):
            self.assertEqual(cases[index][1], dict(cancel_after=delay, errors=("language probe cancelled",)))
        self.assertEqual(cases[7][1], dict(cancel_after=499))
        self.assertIn(b"talos_language_alloc", cases[8][0])
        self.assertEqual(cases[7][0], cases[8][0])
        self.assertEqual(cases[8][1], {})

    def test_cancellation_requires_the_requested_command_and_specific_failure(self):
        component = "release-probe: language probe"
        error = f"{component}\nlanguage probe cancelled"
        for code, out, err in ((1, "", error), (0, "", error), (-1, "", error), (1, "partial", error),
                               (1, "", "language probe cancelled"), (1, "", f"{component}\nexecution timed out"),
                               (1, "", f"{component}\nplugin fuel exhausted")):
            with self.subTest(code=code, out=out, err=err), tempfile.TemporaryDirectory() as tmp:
                result = subprocess.CompletedProcess([], code, out, err)
                with patch("package_plugin_testkit.subprocess.run", return_value=result) as run:
                    def check():
                        check_directory("kit", Path(tmp), b"guest", cancel_after=10,
                                        errors=("language probe cancelled",))

                    if (code, out, err) == (1, "", error):
                        check()
                    else:
                        with self.assertRaisesRegex(ValueError, "test --cancel-after-ms 10"):
                            check()
                    self.assertEqual(run.call_args.args[0][:-1], ["kit", "test", "--cancel-after-ms", "10"])

    def test_directory_checks_reject_duplicate_reports_and_mutated_inputs(self):
        def inspect(args, *, cwd, **kwargs):
            _, action, directory = args
            self.assertEqual(directory, Path(cwd))
            self.assertEqual(kwargs["timeout"], 30)
            seen.append(action)
            if action == affected and defect == "mutation":
                (directory / "extra").touch()
            data = (directory / "provider.wat").read_bytes()
            line = f"release-probe 1.0.0 sha256:{hashlib.sha256(data).hexdigest()}\n"
            if action == affected and defect == "report":
                line += line
            return subprocess.CompletedProcess(args, 0, line, "")

        for affected in ("validate", "test", "verify"):
            for defect in ("report", "mutation"):
                seen = []
                with self.subTest(action=affected, defect=defect), tempfile.TemporaryDirectory() as tmp:
                    with patch("package_plugin_testkit.subprocess.run", side_effect=inspect):
                        with self.assertRaisesRegex(ValueError, affected):
                            check_directory("kit", Path(tmp), b"guest")
                self.assertEqual(seen[-1], affected)

    def test_dynamic_failure_requires_guest_diagnostic_and_normal_exit(self):
        def inspect(args, **kwargs):
            _, action, _ = args
            if action == "validate":
                report = f"release-probe 1.0.0 sha256:{hashlib.sha256(guest).hexdigest()}\n"
                return subprocess.CompletedProcess(args, 0, report, "")
            return subprocess.CompletedProcess(args, code, out, err)

        guest = b"invalid response"
        error = "release-probe: language probe\nprovider response decode failed"
        for code, out, err in ((0, "", error), (-1, "", error), (1, "success", error),
                               (1, "", "provider response decode failed"), (1, "", "release-probe: language probe")):
            with self.subTest(code=code, out=out, err=err), tempfile.TemporaryDirectory() as tmp:
                with patch("package_plugin_testkit.subprocess.run", side_effect=inspect):
                    with self.assertRaisesRegex(ValueError, "test"):
                        check_directory("kit", Path(tmp), guest, errors=("provider response decode failed",))

    def test_qualification_includes_both_single_provider_files(self):
        with patch("package_plugin_testkit.check_archive") as check:
            qualify_archive("kit", Path("."))
        singles = {}
        for call in check.call_args_list:
            _, _, bundle, providers = call.args
            if call.kwargs.get("damage") or call.kwargs.get("mismatch") or len(providers) != 1:
                continue
            (component, language, abi, module), = providers
            self.assertEqual((bundle, component, abi), (f"talos-language-{language}", bundle, 2))
            self.assertNotIn(language, singles)
            singles[language] = module
        self.assertEqual(set(singles), {"rust", "python"})
        self.assertNotEqual(singles["rust"], singles["python"])

    def test_single_provider_reports(self):
        def inspect(args, *, cwd, **kwargs):
            _, command, archive = args
            self.assertEqual(list(Path(cwd).iterdir()), [archive])
            data = archive.read_bytes()
            size = int.from_bytes(data[8:12], "little")
            manifest = tomllib.loads(data[16:16 + size].decode())
            self.assertEqual(manifest["bundle"]["id"], identity)
            component, = manifest["components"]
            self.assertEqual(component["id"], identity)
            self.assertEqual(component["capability"], f"language.{language}")
            self.assertEqual(component["abi"], 2)
            self.assertEqual({a["entry"] for a in manifest["assets"]},
                             {"assets/license", "assets/third-party-notices.txt"})
            lines = [f"{identity} 1.0.0 sha256:{hashlib.sha256(data).hexdigest()}",
                     f'{identity} language.{language} ABI 2 {component["digest"]}']
            if command == action:
                if action == "validate":
                    lines.append(lines[1])
                elif action == "test":
                    lines.pop()
                else:
                    lines[1] = lines[1].replace(component["digest"], "sha256:" + "0" * 64)
            return subprocess.CompletedProcess(args, 0, "\n".join(lines) + "\n", "")

        for language in ("rust", "python"):
            identity = f"talos-language-{language}"
            providers = [(identity, language, 2, b"provider" * 64)]
            for action in ("validate", "test", "verify"):
                with self.subTest(language=language, action=action), tempfile.TemporaryDirectory() as tmp:
                    with patch("package_plugin_testkit.subprocess.run", side_effect=inspect):
                        with self.assertRaisesRegex(ValueError, f"{action}.*{identity}"):
                            check_archive("kit", Path(tmp), identity, providers)

    def test_release_gate_preserves_the_tag_and_checks_the_push_commit(self):
        repo = Path(__file__).resolve().parents[1]
        workflow = (repo / ".github/workflows/release.yml").read_text(encoding="utf-8")
        checkout, gate = workflow.split("      - name: Resolve immutable release source\n")
        # Checkout v4 can fetch the peeled commit into the local tag ref when
        # given a tag push implicitly. A full-history SHA checkout preserves it.
        inputs = checkout.split("uses: actions/checkout@v4\n")[-1]
        self.assertIn("ref: ${{ github.sha }}", inputs)
        self.assertIn("fetch-depth: 0", inputs)
        script = textwrap.dedent(gate.split("run: |\n", 1)[1].split("\n      - name:", 1)[0])
        with tempfile.TemporaryDirectory() as tmp:
            def git(*args):
                return subprocess.check_output(
                    ["git", "-c", "user.name=Test", "-c", "user.email=test@example.org", *args],
                    cwd=tmp, text=True,
                ).strip()

            git("init", "-q")
            git("commit", "-qm", "base", "--allow-empty")
            base = git("rev-parse", "HEAD")
            git("commit", "-qm", "release", "--allow-empty")
            head = git("rev-parse", "HEAD")
            git("update-ref", "refs/remotes/origin/main", head)
            tag = "v1.0.0-preview.2"
            git("tag", "-a", tag, "-m", "preview")
            git("tag", "v1.0.0-preview.3")
            (Path(tmp) / "scripts").mkdir()
            source = repo / "scripts/plugin_testkit_required.sh"
            (Path(tmp) / "scripts" / source.name).write_bytes(source.read_bytes())
            script = re.sub(r"(plugin_testkit_required\.sh )[0-9a-f]{40}", r"\g<1>" + base, script)
            output = Path(tmp) / "output"
            for name, event, sha, ok in (
                (tag, "push", head, True),
                (tag, "push", base, False),
                ("v1.0.0-preview.3", "push", head, False),
                (tag, "workflow_dispatch", base, True),
            ):
                with self.subTest(tag=name, event=event, sha=sha):
                    output.write_text("")
                    result = subprocess.run(
                        ["bash", "-ec", script], cwd=tmp, capture_output=True, text=True, timeout=10,
                        env={**os.environ, "GITHUB_EVENT_NAME": event, "GITHUB_SHA": sha,
                             "RELEASE_TAG": name, "GITHUB_OUTPUT": str(output)},
                    )
                    self.assertEqual(result.returncode == 0, ok, result.stderr)
                    self.assertEqual(output.read_text().splitlines(), ["kit=true", f"commit={head}"] if ok else [])

    def test_only_older_recovery_can_skip_kit(self):
        gate = Path(__file__).resolve().with_name("plugin_testkit_required.sh")
        with tempfile.TemporaryDirectory() as tmp:
            def git(*args):
                return subprocess.check_output(
                    ["git", "-c", "user.name=Test", "-c", "user.email=test@example.org", *args],
                    cwd=tmp, text=True,
                ).strip()

            git("init", "-q")
            git("commit", "-qm", "old", "--allow-empty")
            old = git("rev-parse", "HEAD")
            git("commit", "-qm", "kit", "--allow-empty")
            first = git("rev-parse", "HEAD")
            git("commit", "-qm", "new", "--allow-empty")
            divergent = git("commit-tree", "HEAD^{tree}", "-m", "unrelated")
            for event, boundary, target, code, result in (
                ("push", first, first, 0, "true"),
                ("push", first, "HEAD", 0, "true"),
                ("workflow_dispatch", first, "HEAD", 0, "true"),
                ("workflow_dispatch", first, old, 0, "false"),
                ("push", first, old, 1, ""),
                ("workflow_dispatch", first, divergent, 1, ""),
                ("workflow_dispatch", "0" * 40, "HEAD", 128, ""),
                ("push", first, "0" * 40, 128, ""),
            ):
                with self.subTest(event=event, boundary=boundary, target=target):
                    run = subprocess.run(
                        ["bash", gate, boundary, target], cwd=tmp, text=True, capture_output=True,
                        env={**os.environ, "GITHUB_EVENT_NAME": event}, timeout=10,
                    )
                    self.assertEqual((run.returncode, run.stdout.strip()), (code, result), run.stderr)

    def test_verified_set_and_rejections(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            pairs = []
            for target in (
                "x86_64-unknown-linux-musl", "aarch64-unknown-linux-musl",
                "x86_64-apple-darwin", "aarch64-apple-darwin", "x86_64-pc-windows-msvc",
            ):
                suffix = ".exe" if "windows" in target else ""
                binary = root / f"talos-plugin-testkit-{target}{suffix}"
                binary.write_bytes(target.encode())
                metadata = root / f"{binary.name}.json"
                record = dict(file=binary.name, target=target, version="1.2.3",
                              source_commit="a" * 40, bytes=binary.stat().st_size,
                              sha256=hashlib.sha256(binary.read_bytes()).hexdigest(),
                              bundle_schemas={"directory": 1, "tbnd": 1, "manifest": 3, "native_manifest": 4},
                              language_abi=[1, 2], commands=["validate", "test", "verify", "inspect-native", "check-protocol"])
                metadata.write_text(json.dumps(record))
                pairs.append((binary, metadata, record))

            args = (root, "1.2.3", "a" * 40)
            verify(*args)
            for binary, metadata, record in pairs:
                raw = metadata.read_bytes()
                metadata.write_bytes(raw.ljust(65536))
                verify(*args)
                for case, invalid in (
                    ("oversized", raw.ljust(65537)),
                    ("invalid UTF-8", b"\xff" + raw),
                    ("incomplete", raw[:-1]),
                    ("duplicate", b'{"version":"1.2.3",' + raw[1:]),
                    ("conflicting", b'{"sha256":"wrong",' + raw[1:]),
                    ("nested", raw.replace(b'"tbnd": 1', b'"tbnd": 2, "tbnd": 1')),
                ):
                    with self.subTest(asset=metadata.name, case=case):
                        metadata.write_bytes(invalid)
                        with self.assertRaises(ValueError) as error:
                            verify(*args)
                        self.assertIn(metadata.name, str(error.exception))
                metadata.write_bytes(raw)
                for asset in (binary, metadata):
                    saved = asset.rename(root / "absent")
                    with self.subTest(missing=asset.name), self.assertRaises(FileNotFoundError):
                        verify(*args)
                    asset.symlink_to(saved)
                    with self.subTest(linked=asset.name), self.assertRaisesRegex(ValueError, re.escape(asset.name)):
                        verify(*args)
                    asset.unlink()
                    saved.rename(asset)
                payload = binary.read_bytes()
                binary.write_bytes(b"")
                empty = dict(record, bytes=0, sha256=hashlib.sha256(b"").hexdigest())
                metadata.write_text(json.dumps(empty))
                with self.subTest(empty=binary.name), self.assertRaisesRegex(ValueError, re.escape(binary.name)):
                    verify(*args)
                binary.write_bytes(payload)
                for field, value in dict(sha256="0" * 64, target="unknown", language_abi=[2],
                                         bundle_schemas={"directory": 1},
                                         commands=["validate", "test", "verify", "inspect-native"],
                                         source_commit="b" * 40, bytes=0, version="1.2.4").items():
                    metadata.write_text(json.dumps({**record, field: value}))
                    with self.subTest(asset=binary.name, field=field), self.assertRaises(ValueError):
                        verify(*args)
                for formats in ({"directory": 1, "portable_zip": 2},
                                {"directory": 1, "tbnd": 1, "manifest": 3},
                                dict(record["bundle_schemas"], native_manifest=3),
                                dict(record["bundle_schemas"], native_manifest=4.0),
                                dict(record["bundle_schemas"], directory=True),
                                dict(record["bundle_schemas"], tbnd=True),
                                dict(record["bundle_schemas"], manifest=2),
                                dict(record["bundle_schemas"], tbnd=3, manifest=1)):
                    metadata.write_text(json.dumps({**record, "bundle_schemas": formats}))
                    with self.subTest(formats=formats), self.assertRaises(ValueError):
                        verify(*args)
                metadata.write_text(json.dumps(record))
                binary.write_bytes(b"!" + payload[1:])
                with self.subTest(changed=binary.name), self.assertRaises(ValueError):
                    verify(*args)
                binary.write_bytes(payload)

            verify(*args)
            (root / "talos-plugin-testkit-unlisted").touch()
            with self.assertRaises(ValueError):
                verify(*args)


if __name__ == "__main__":
    unittest.main()
