"""Check downloaded Test Kit release assets against their platform qualification records."""

import argparse
import hashlib
import json
from pathlib import Path


TARGETS = (
    "x86_64-unknown-linux-musl",
    "aarch64-unknown-linux-musl",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
)


def verify(directory, version, commit):
    expected_files = set()
    for target in TARGETS:
        suffix = ".exe" if target.endswith("-windows-msvc") else ""
        name = f"talos-plugin-testkit-{target}{suffix}"
        binary = directory / name
        metadata = directory / f"{name}.json"
        expected_files.update((name, metadata.name))
        record = json.loads(metadata.read_text(encoding="utf-8"))
        with binary.open("rb") as stream:
            digest = hashlib.file_digest(stream, "sha256").hexdigest()
        expected = {
            "file": name,
            "target": target,
            "source_commit": commit,
            "version": version,
            "sha256": digest,
            "bytes": binary.stat().st_size,
            "bundle_schemas": {"directory": 1, "tbnd": 1, "manifest": 3},
            "language_abi": [1, 2],
            "commands": ["validate", "test", "verify"],
        }
        if json.dumps(record, sort_keys=True) != json.dumps(expected, sort_keys=True):
            raise ValueError(f"platform qualification record mismatch for {name}")
    extras = {p.name for p in directory.glob("talos-plugin-testkit-*")} - expected_files
    if extras:
        raise ValueError(f"unexpected Test Kit release files: {sorted(extras)}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    parser.add_argument("version")
    parser.add_argument("commit")
    args = parser.parse_args()
    verify(args.directory, args.version, args.commit)
