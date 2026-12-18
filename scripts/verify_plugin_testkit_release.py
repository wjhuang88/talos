"""Check downloaded Test Kit release assets against their platform qualification records."""

import argparse
import hashlib
import json
from pathlib import Path
import stat


TARGETS = (
    "x86_64-unknown-linux-musl",
    "aarch64-unknown-linux-musl",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
)
MAX_RECORD_BYTES = 64 * 1024


def read_record(metadata):
    def unique_fields(pairs):
        fields = dict(pairs)
        if len(fields) != len(pairs):
            raise ValueError("duplicate field")
        return fields

    with metadata.open("rb") as stream:
        raw = stream.read(MAX_RECORD_BYTES + 1)
    if len(raw) > MAX_RECORD_BYTES:
        raise ValueError(f"oversized qualification record: {metadata.name}")
    try:
        return json.loads(raw.decode("utf-8"), object_pairs_hook=unique_fields)
    except (ValueError, RecursionError) as error:
        raise ValueError(f"invalid qualification record {metadata.name}: {error}") from error


def verify(directory, version, commit):
    expected_files = set()
    for target in TARGETS:
        suffix = ".exe" if target.endswith("-windows-msvc") else ""
        name = f"talos-plugin-testkit-{target}{suffix}"
        binary = directory / name
        metadata = directory / f"{name}.json"
        expected_files.update((name, metadata.name))
        for asset in (binary, metadata):
            info = asset.lstat()
            if not stat.S_ISREG(info.st_mode) or not info.st_size:
                raise ValueError(f"expected a nonempty regular Test Kit file: {asset.name}")
        record = read_record(metadata)
        with binary.open("rb") as stream:
            digest = hashlib.file_digest(stream, "sha256").hexdigest()
        expected = {
            "file": name,
            "target": target,
            "source_commit": commit,
            "version": version,
            "sha256": digest,
            "bytes": binary.stat().st_size,
            "bundle_schemas": {"directory": 1, "tbnd": 1, "manifest": 3, "native_manifest": 4},
            "language_abi": [1, 2],
            "commands": ["validate", "test", "verify", "inspect-native", "check-protocol"],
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
