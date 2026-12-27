"""Validate separate Actions downloads before any file enters the release directory."""
import argparse
import gzip
from pathlib import Path
import shutil
import stat
import tarfile
import zipfile

CLI = {
    "aarch64-apple-darwin": "talos-aarch64-darwin.tar.gz",
    "x86_64-apple-darwin": "talos-x86_64-darwin.tar.gz",
    "aarch64-unknown-linux-musl": "talos-aarch64-linux.tar.gz",
    "x86_64-unknown-linux-musl": "talos-x86_64-linux.tar.gz",
    "x86_64-pc-windows-msvc": "talos-x86_64-windows.zip",
}


def inventory(kit):
    files = {name.split(".", 1)[0]: {name} for name in CLI.values()}
    if kit:
        for target in CLI:
            artifact = f"talos-plugin-testkit-{target}"
            binary = artifact + (".exe" if target.endswith("msvc") else "")
            files[artifact] = {binary, binary + ".json"}
    return files


def check_directory(path, expected):
    if not stat.S_ISDIR(path.lstat().st_mode):
        raise ValueError(f"expected artifact directory {path.name}")
    actual = {item.name for item in path.iterdir()}
    if actual != set(expected):
        raise ValueError(f"missing or unexpected entries in {path.name}: {sorted(actual ^ set(expected))}")


def check_cli(path):
    # Inspect the one packaged file without extracting archive paths or running it.
    if path.suffix == ".zip":
        with zipfile.ZipFile(path) as archive:
            member, = archive.infolist()
            if member.filename != "talos.exe" or not member.file_size or stat.S_ISLNK(member.external_attr >> 16):
                raise ValueError(f"invalid CLI in {path.name}")
            if archive.testzip() is not None:
                raise ValueError(f"corrupt CLI in {path.name}")
    else:
        with gzip.open(path, "rb") as stream:
            with tarfile.open(fileobj=stream, mode="r:") as archive:
                member, = archive
                if member.name != "talos" or not member.isreg() or not member.size or not member.mode & 0o111:
                    raise ValueError(f"invalid CLI in {path.name}")
            # Tar stops at its end marker. Read to gzip EOF to check the CRC and size.
            while stream.read(1024 * 1024):
                pass


def stage(source, dest, kit):
    expected = inventory(kit)
    check_directory(source, expected)
    files = {}
    for name, members in expected.items():
        folder = source / name
        check_directory(folder, members)
        for member in members:
            path = folder / member
            info = path.lstat()
            if not stat.S_ISREG(info.st_mode) or not info.st_size or member in files:
                raise ValueError(f"empty, duplicate or non-regular asset: {member}")
            if member in CLI.values():
                check_cli(path)
            files[member] = path
    dest.mkdir()
    for name, path in files.items():
        shutil.copyfile(path, dest / name)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("dest", type=Path)
    parser.add_argument("--kit", required=True, choices=("true", "false"))
    args = parser.parse_args()
    stage(args.source, args.dest, args.kit == "true")
