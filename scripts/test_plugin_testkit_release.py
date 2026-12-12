"""Exercise the release job's complete five-target asset contract without publishing."""

import hashlib
import json
from pathlib import Path
import tempfile
import unittest

from verify_plugin_testkit_release import verify


class TestKitRelease(unittest.TestCase):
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
                              bundle_schema=1, language_abi=[1, 2], input_format="directory",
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
                                         source_commit="b" * 40, bytes=0, version="1.2.4").items():
                    metadata.write_text(json.dumps({**record, field: value}))
                    with self.subTest(asset=binary.name, field=field), self.assertRaises(ValueError):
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
