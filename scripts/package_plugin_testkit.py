"""Qualify a standalone Test Kit executable and emit its release files."""

import argparse
from compression import zstd
import hashlib
import json
from pathlib import Path
import shutil
import struct
import subprocess
import tempfile


def qualify_archive(program, root):
    # The Rust archive integration test compares these bytes with its WAT probes.
    fixture = Path(__file__).resolve().parents[1] / "crates/talos-plugin-testkit/tests/fixtures/portable-providers.hex"
    rust, python = map(bytes.fromhex, fixture.read_text(encoding="ascii").splitlines())
    archive = root / "languages.tbnd"
    for failure in (None, "rust", "python", "license", "notices", "abi"):
        manifest = ('schema_version=3\n[bundle]\nid="languages"\nversion="1.0.0"\n'
                    'host_protocol_min=1\nhost_protocol_max=1\n')
        payload = {}
        for language, abi, data in (("rust", 1, rust), ("python", 2, python)):
            entry = f"plugins/{language}/provider.wasm"
            if failure == "abi" and language == "python":
                abi = 1
            manifest += (
                f'\n[[components]]\nid="{language}"\ncapability="language.{language}"\n'
                f'capability_version="1.0.0"\ncarrier="wasm"\nabi={abi}\ntarget="portable"\n'
                f'entry="{entry}"\nsize={len(data)}\ndigest="sha256:{hashlib.sha256(data).hexdigest()}"\n'
            )
            payload[entry] = data[:-1] + bytes([data[-1] ^ 1]) if failure == language else data
        for name in ("license", "notices"):
            entry = f"assets/{name}"
            data = name.encode()
            manifest += (
                f'\n[[assets]]\nentry="{entry}"\nsize={len(data)}\n'
                f'digest="sha256:{hashlib.sha256(data).hexdigest()}"\n'
            )
            payload[entry] = b"!" + data[1:] if failure == name else data
        raw = b"".join(payload[key] for key in sorted(payload))
        frame = zstd.compress(raw, level=9)
        if zstd.get_frame_info(frame).decompressed_size != len(raw) or len(frame) >= len(raw):
            raise ValueError("expected a compressed Zstandard fixture with content size")
        text = manifest.encode("utf-8")
        archive.write_bytes(struct.pack("<4sIII", b"TBND", 1, len(text), len(frame)) + text + frame)
        digest = hashlib.sha256(archive.read_bytes()).hexdigest()
        for action in ("validate", "test", "verify"):
            result = subprocess.run([program, action, archive], cwd=root, capture_output=True,
                                    text=True, timeout=30)
            if failure is None or (failure == "abi" and action == "validate"):
                result.check_returncode()
                if not all(value in result.stdout for value in (digest, "language.rust", "language.python")):
                    raise ValueError(f"{action} did not report both TBND components and digest")
            else:
                reason = ("python", "ABI mismatch") if failure == "abi" else (failure, "digest mismatch")
                if result.returncode != 1 or not all(value in result.stderr for value in reason):
                    raise ValueError(f"{action} did not reject {failure} as expected: {result.stderr}")


def qualify(executable, version):
    with tempfile.TemporaryDirectory() as directory:
        root = Path(directory)
        program = Path(shutil.copy2(executable, root / executable.name))
        reported = subprocess.check_output([program, "--version"], cwd=root, text=True, timeout=30)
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
            subprocess.run([program, "verify", root], cwd=root, check=True, timeout=30)
        provider.write_bytes(b"changed")
        result = subprocess.run([program, "verify", root], cwd=root, capture_output=True, timeout=30)
        if result.returncode == 0 or b"mismatched artifact digest" not in result.stderr:
            raise ValueError("modified artifact did not trigger the integrity check")
        qualify_archive(program, root)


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
                  bundle_schemas={"directory": 1, "tbnd": 1, "manifest": 3}, language_abi=[1, 2],
                  commands=["validate", "test", "verify"])
    (args.output / f"{name}.json").write_text(
        json.dumps(record, indent=2) + "\n", encoding="utf-8"
    )


if __name__ == "__main__":
    main()
