"""Exercise the release job's complete five-target asset contract without publishing."""

import hashlib
import json
import os
from pathlib import Path
import subprocess
import tempfile
import unittest

from verify_plugin_testkit_release import verify


class TestKitRelease(unittest.TestCase):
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
                              bundle_schemas={"directory": 1, "tbnd": 1, "manifest": 3}, language_abi=[1, 2],
                              commands=["validate", "test", "verify"])
                metadata.write_text(json.dumps(record))
                pairs.append((binary, metadata, record))

            args = (root, "1.2.3", "a" * 40)
            verify(*args)
            for binary, metadata, record in pairs:
                for asset in (binary, metadata):
                    saved = asset.rename(root / "absent")
                    with self.subTest(missing=asset.name), self.assertRaises(FileNotFoundError):
                        verify(*args)
                    saved.rename(asset)
                for field, value in dict(sha256="0" * 64, target="unknown", language_abi=[2],
                                         bundle_schemas={"directory": 1},
                                         commands=["validate", "test"],
                                         source_commit="b" * 40, bytes=0, version="1.2.4").items():
                    metadata.write_text(json.dumps({**record, field: value}))
                    with self.subTest(asset=binary.name, field=field), self.assertRaises(ValueError):
                        verify(*args)
                for formats in ({"directory": 1, "portable_zip": 2},
                                {"directory": True, "tbnd": 1, "manifest": 3},
                                {"directory": 1, "tbnd": True, "manifest": 3},
                                {"directory": 1, "tbnd": 1, "manifest": 2},
                                {"directory": 1, "tbnd": 3, "manifest": 1}):
                    metadata.write_text(json.dumps({**record, "bundle_schemas": formats}))
                    with self.subTest(formats=formats), self.assertRaises(ValueError):
                        verify(*args)
                metadata.write_text(json.dumps(record))
                payload = binary.read_bytes()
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
