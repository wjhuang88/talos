"""Qualify a standalone Test Kit executable and emit its release files."""

import argparse
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import tempfile


def qualify(executable, version):
    with tempfile.TemporaryDirectory() as directory:
        root = Path(directory)
        program = Path(shutil.copy2(executable, root / executable.name))
        reported = subprocess.check_output([program, "--version"], cwd=root, text=True)
        if reported.strip() != f"talos-plugin-testkit {version}":
            raise ValueError(f"unexpected executable version: {reported!r}")
        provider = root / "provider.wat"
        for abi in (1, 2):
            allocator = '(func (export "talos_language_alloc") (param i32) (result i32) i32.const 4096)' if abi == 2 else ""
            provider.write_bytes((r'''(module
              (memory (export "memory") 1)
              (data (i32.const 2048) "\22PlainText\22")
              (func (export "talos_language_abi_version") (result i32) i32.const ABI)
              ALLOCATOR
              (func (export "talos_language_run") (param i32 i32) (result i64)
                i64.const 8796093022219))'''.replace("ABI", str(abi)).replace("ALLOCATOR", allocator)).encode())
            digest = hashlib.sha256(provider.read_bytes()).hexdigest()
            (root / "manifest.toml").write_text(
                f'schema_version=1\n[bundle]\nname="release-probe"\nversion="1.0.0"\n'
                f'carrier="wasm"\nartifact="provider.wat"\ndigest="sha256:{digest}"\n'
                '[language_provider]\nlanguage="fixture"\nartifact="provider.wat"\n',
                encoding="utf-8",
            )
            subprocess.run([program, "verify", root], cwd=root, check=True)
        provider.write_bytes(b"changed")
        result = subprocess.run([program, "verify", root], cwd=root, capture_output=True)
        if result.returncode == 0 or b"mismatched artifact digest" not in result.stderr:
            raise ValueError("modified artifact did not trigger the integrity check")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("executable", type=Path)
    parser.add_argument("target")
    parser.add_argument("version")
    parser.add_argument("commit")
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=True)
    name = f"talos-plugin-testkit-{args.target}{args.executable.suffix}"
    binary = Path(shutil.copy2(args.executable, args.output / name))
    qualify(binary, args.version)
    with binary.open("rb") as stream:
        digest = hashlib.file_digest(stream, "sha256").hexdigest()
    record = dict(file=name, version=args.version, source_commit=args.commit,
                  target=args.target, bytes=binary.stat().st_size, sha256=digest,
                  bundle_schema=1, language_abi=[1, 2], input_format="directory",
                  commands=["validate", "test", "verify"])
    (args.output / f"{name}.json").write_text(
        json.dumps(record, indent=2) + "\n", encoding="utf-8"
    )


if __name__ == "__main__":
    main()
