"""Exercise the release download layout using disposable archives only."""
import io
import os
from pathlib import Path
import tarfile
import tempfile
import unittest
import zipfile

from stage_release_artifacts import CLI, inventory, stage
from verify_plugin_testkit_release import TARGETS


def package(path, payload=b"test", filename=None):
    if path.suffix == ".zip":
        with zipfile.ZipFile(path, "w") as archive:
            archive.writestr(filename or "talos.exe", payload)
    else:
        with tarfile.open(path, "w:gz") as archive:
            info = tarfile.TarInfo(filename or "talos")
            info.size = len(payload)
            info.mode = 0o755
            archive.addfile(info, io.BytesIO(payload))


class ReleaseAssets(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.source = Path(folder.name)
        self.dest = self.source / "dist"
        for name, members in inventory(False).items():
            (self.source / name).mkdir()
            package(self.source / name / next(iter(members)))

    def reject(self, kit=False):
        with self.assertRaises((EOFError, OSError, ValueError, tarfile.TarError, zipfile.BadZipFile)):
            stage(self.source, self.dest, kit)
        self.assertFalse(self.dest.exists())

    def test_exact_targets_and_optional_kit(self):
        self.assertEqual(set(CLI), set(TARGETS))
        self.assertEqual(len(set(CLI.values())), 5)
        self.reject(kit=True)
        for name, members in inventory(True).items():
            if name.startswith("talos-plugin-testkit-"):
                (self.source / name).mkdir()
                for file in members:
                    (self.source / name / file).write_bytes(b"fixture")
        self.reject()
        stage(self.source, self.dest, True)
        self.assertEqual(len(list(self.dest.iterdir())), 15)

    def test_each_required_archive(self):
        for name, members in inventory(False).items():
            path = self.source / name / next(iter(members))
            with self.subTest(asset=name):
                path.unlink()
                self.reject()
                path.touch()
                self.reject()
                package(path, b"")
                self.reject()
                package(path, filename="wrong")
                self.reject()
                package(path)
        stage(self.source, self.dest, False)
        self.assertEqual({p.name for p in self.dest.iterdir()}, set(CLI.values()))

    def test_reject_truncated_or_corrupt_gzip_before_staging(self):
        archives = list(self.source.glob("*/*.tar.gz"))
        self.assertEqual(len(archives), 4)
        for path in archives:
            original = path.read_bytes()
            for kind in ("truncated", "crc", "size"):
                with self.subTest(asset=path.name, damage=kind):
                    data = bytearray(original)
                    if kind == "truncated":
                        del data[-8:]
                    else:
                        data[-8 if kind == "crc" else -4] ^= 1
                    path.write_bytes(data)
                    self.reject()
                    path.write_bytes(original)
        stage(self.source, self.dest, False)
        self.assertEqual({p.name for p in self.dest.iterdir()}, set(CLI.values()))

    def test_extra_duplicate_swapped_or_linked(self):
        first, second, *_ = CLI.values()
        left = self.source / first.split(".")[0] / first
        right = self.source / second.split(".")[0] / second
        duplicate = right.with_name(first)
        duplicate.write_bytes(left.read_bytes())
        self.reject()
        duplicate.unlink()
        right.rename(duplicate)
        self.reject()
        duplicate.rename(right)
        if os.name == "posix":
            left.unlink()
            left.symlink_to(right)
            self.reject()
            left.unlink()
            package(left)
        (self.source / "unreviewed").mkdir()
        self.reject()


if __name__ == "__main__":
    unittest.main()
