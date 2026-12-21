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


def archive_fixture(bundle, providers, damage):
    manifest = (f'schema_version=3\n[bundle]\nid="{bundle}"\nversion="1.0.0"\n'
                'host_protocol_min=1\nhost_protocol_max=1\n')
    payload = {}
    components = []
    for identifier, language, abi, data in providers:
        entry = f"plugins/{identifier}/provider.wasm"
        digest = hashlib.sha256(data).hexdigest()
        manifest += (
            f'\n[[components]]\nid="{identifier}"\ncapability="language.{language}"\n'
            f'capability_version="1.0.0"\ncarrier="wasm"\nabi={abi}\ntarget="portable"\n'
            f'entry="{entry}"\nsize={len(data)}\ndigest="sha256:{digest}"\n'
        )
        components.append(f"{identifier} language.{language} ABI {abi} sha256:{digest}")
        payload[entry] = data
    for name in ("license", "third-party-notices.txt"):
        entry = f"assets/{name}"
        data = name.encode()
        manifest += (
            f'\n[[assets]]\nentry="{entry}"\nsize={len(data)}\n'
            f'digest="sha256:{hashlib.sha256(data).hexdigest()}"\n'
        )
        payload[entry] = data
    if damage:
        data = payload[damage]
        payload[damage] = data[:-1] + bytes([data[-1] ^ 1])
    raw = b"".join(payload[key] for key in sorted(payload))
    frame = zstd.compress(raw, level=9)
    if zstd.get_frame_info(frame).decompressed_size != len(raw) or len(frame) >= len(raw):
        raise ValueError("expected a compressed Zstandard fixture with content size")
    text = manifest.encode("utf-8")
    encoded = struct.pack("<4sIII", b"TBND", 1, len(text), len(frame)) + text + frame
    return encoded, components


def check_archive(program, root, bundle, providers, *, damage=None, mismatch=None):
    encoded, components = archive_fixture(bundle, providers, damage)
    header = f"{bundle} 1.0.0 sha256:{hashlib.sha256(encoded).hexdigest()}"
    with tempfile.TemporaryDirectory(dir=root) as directory:
        archive = Path(directory) / f"{bundle}.tbnd"
        archive.write_bytes(encoded)
        for action in ("validate", "test", "verify"):
            result = subprocess.run([program, action, archive], cwd=directory, capture_output=True,
                                    text=True, timeout=30)
            if list(archive.parent.iterdir()) != [archive] or archive.read_bytes() != encoded:
                raise ValueError(f"{action} changed the input directory for {bundle}")
            if damage:
                reason = (damage, "digest mismatch")
            elif mismatch and action != "validate":
                reason = mismatch
            else:
                result.check_returncode()
                lines = result.stdout.splitlines()
                if lines[:1] != [header] or sorted(lines[1:]) != sorted(components):
                    raise ValueError(f"{action} returned an unexpected report for {bundle}: {result.stdout!r}")
                continue
            if result.returncode != 1 or not all(value in result.stderr for value in reason):
                raise ValueError(f"{action} did not reject {reason[0]} as expected: {result.stderr}")


def qualify_archive(program, root):
    # The Rust archive integration test compares these bytes with its WAT probes.
    fixtures = Path(__file__).resolve().parents[1] / "crates/talos-plugin-testkit/tests/fixtures"
    probes = (fixtures / "portable-providers.hex").read_text(encoding="ascii").splitlines()
    abi1, abi2 = map(bytes.fromhex, probes)
    rust = bytes.fromhex((fixtures / "rust-probe.hex").read_text(encoding="ascii"))
    combined = [("rust", "rust", 1, abi1), ("python", "python", 2, abi2)]
    for damage in (None, "plugins/rust/provider.wasm", "plugins/python/provider.wasm",
                   "assets/license", "assets/third-party-notices.txt"):
        check_archive(program, root, "languages", combined, damage=damage)
    check_archive(program, root, "languages", [combined[0], ("python", "python", 1, abi2)],
                  mismatch=("python: language probe", "ABI mismatch"))
    for language, module in (("rust", rust), ("python", abi2)):
        identity = f"talos-language-{language}"
        providers = [(identity, language, 2, module)]
        check_archive(program, root, identity, providers)
        check_archive(program, root, identity, providers, damage=f"plugins/{identity}/provider.wasm")
        check_archive(program, root, identity, [(identity, language, 2, abi1)],
                      mismatch=(f"{identity}: language probe", "ABI mismatch"))
    identity = "talos-language-python"
    check_archive(program, root, identity, [(identity, "python", 2, rust)],
                  mismatch=(f"{identity}: language probe", "wrong language"))


def check_directory(program, root, guest, *, errors=(), damaged=False, cancel_after=None):
    digest = hashlib.sha256(guest).hexdigest()
    manifest = (
        f'schema_version=1\n[bundle]\nname="release-probe"\nversion="1.0.0"\n'
        f'carrier="wasm"\nartifact="provider.wat"\ndigest="sha256:{digest}"\n'
        '[language_provider]\nlanguage="fixture"\nartifact="provider.wat"\n'
    ).encode()
    with tempfile.TemporaryDirectory(dir=root) as directory:
        bundle = Path(directory)
        inputs = {bundle / "manifest.toml": manifest, bundle / "provider.wat": b"changed" if damaged else guest}
        for path, data in inputs.items():
            path.write_bytes(data)
        commands = [("validate",), ("test",), ("verify",)] if cancel_after is None else [
            ("test", "--cancel-after-ms", str(cancel_after))
        ]
        for command in commands:
            action = " ".join(command)
            result = subprocess.run([program, *command, bundle], cwd=bundle, capture_output=True,
                                    text=True, timeout=30)
            if set(bundle.iterdir()) != inputs.keys() or any(
                    path.is_symlink() or path.read_bytes() != data for path, data in inputs.items()):
                raise ValueError(f"{action} changed the development bundle")
            if damaged:
                reason = "release-probe: missing or mismatched artifact digest" in result.stderr
            elif errors and action != "validate":
                reason = ("release-probe: language probe" in result.stderr
                          and any(detail in result.stderr for detail in errors))
            else:
                if result.returncode:
                    raise ValueError(f"{action} failed for release-probe ({result.returncode}): {result.stderr}")
                if result.stdout.splitlines() != [f"release-probe 1.0.0 sha256:{digest}"]:
                    raise ValueError(f"{action} returned an unexpected directory report: {result.stdout!r}")
                continue
            if result.returncode != 1 or result.stdout or not reason:
                raise ValueError(f"{action} did not report the expected directory failure: {result.stderr}")


def qualify_directories(program, root):
    # A successful probe returns the location and length of the encoded PlainText value.
    def provider(abi, run=f"i64.const {(2048 << 32) | 11}"):
        allocator = '(func (export "talos_language_alloc") (param i32) (result i32) i32.const 4096)' if abi == 2 else ""
        return fr'''(module
          (memory (export "memory") 1)
          (data (i32.const 2048) "\22PlainText\22")
          (func (export "talos_language_abi_version") (result i32) i32.const {abi})
          {allocator}
          (func (export "talos_language_run") (param i32 i32) (result i64) {run}))'''.encode()

    check_directory(program, root, provider(1))
    check_directory(program, root, provider(2), damaged=True)
    check_directory(program, root, provider(99), errors=("unsupported provider ABI version",))
    check_directory(program, root, provider(2, "i64.const 0"), errors=("provider response decode failed",))
    # The runtime may reach either limit first. The outer process timeout must never count as rejection.
    looping = provider(2, "(loop br 0) i64.const 0")
    check_directory(program, root, looping, errors=("execution timed out", "plugin fuel exhausted"))
    # An unsupported ABI would fail admission if the zero-delay check ran too late.
    check_directory(program, root, provider(99), cancel_after=0, errors=("language probe cancelled",))
    check_directory(program, root, looping, cancel_after=10, errors=("language probe cancelled",))
    check_directory(program, root, provider(2), cancel_after=499)
    check_directory(program, root, provider(2))


def check_native(program, root, data, args, *, expected=None, error=None):
    with tempfile.TemporaryDirectory(dir=root) as directory:
        archive = Path(directory) / ("exchange.bin" if args[0] == "check-protocol" else "probe.tbnd")
        archive.write_bytes(data)
        result = subprocess.run([program, *args, archive], cwd=directory, capture_output=True, text=True, timeout=60)
        if list(archive.parent.iterdir()) != [archive] or archive.is_symlink() or archive.read_bytes() != data:
            raise ValueError(f"{args[0]} changed the native input directory")
        if error is not None:
            matches = (result.stderr.strip() == f"Error: {error}" if args[0] == "check-protocol"
                       else error in result.stderr)
            if result.returncode != 1 or result.stdout or not matches:
                raise ValueError(f"{args[0]} did not reject {error!r} as expected: {result.stderr}")
        else:
            result.check_returncode()
            if result.stderr or result.stdout.splitlines() != expected:
                raise ValueError(f"unexpected native inspection report for {args[-1]}")


def qualify_native(program, root, target):
    # Distinct inert copies catch payload ordering mistakes without launching any bundled program.
    image = program.read_bytes()
    suffix = ".exe" if target.endswith("-windows-msvc") else ""
    payload = {}
    digests = {}
    lines = []

    def entry(path, data, label):
        payload[path] = data
        digest = digests[path] = "sha256:" + hashlib.sha256(data).hexdigest()
        lines.append(f"{label} {path} {len(data)} {digest}")
        return f'entry="{path}"\nsize={len(data)}\ndigest="{digest}"\n'

    manifest = (
        f'schema_version=4\n[bundle]\nid="kit-probe"\nversion="1.0.0"\n'
        f'host_protocol_min=1\nhost_protocol_max=1\ntarget="{target}"\n'
        f'[[components]]\nid="probe"\ncapability="test.probe"\ncapability_version="1.0.0"\n'
        f'carrier="helper"\nabi=1\ntarget="{target}"\n'
    )
    manifest += entry(f"plugins/probe/helper{suffix}", image, "component probe test.probe 1.0.0 ABI 1")
    for name, role, lifetime in (("worker", "service", "session"), ("query", "cli", "request")):
        manifest += (f'[[components.resources]]\nid="{name}"\nrole="{role}"\n'
                     f'lifetime="{lifetime}"\ntarget="{target}"\n')
        manifest += entry(f"plugins/probe/bin/{name}{suffix}", image + name.encode(),
                          f"resource probe {name} {role} {lifetime}")
    manifest += "[[assets]]\n" + entry("assets/license", b"license", "asset")
    frame = zstd.compress(b"".join(payload[key] for key in sorted(payload)), level=3)

    def encode(text):
        raw = text.encode()
        return struct.pack("<4sIII", b"TBND", 1, len(raw), len(frame)) + raw + frame

    data = encode(manifest)
    header = f"static-only publisher=unverified kit-probe 1.0.0 {target} sha256:{hashlib.sha256(data).hexdigest()}"
    inspect = ["inspect-native", "--target", target]
    check_native(program, root, data, inspect, expected=[header, *lines])
    alternate = "aarch64-apple-darwin" if target != "aarch64-apple-darwin" else "x86_64-apple-darwin"
    check_native(program, root, data, ["inspect-native", "--target", alternate],
                 error="invalid native bundle identity, protocol or target")
    for path, digest in digests.items():
        damaged = manifest.replace(digest, "sha256:" + "0" * 64)
        check_native(program, root, encode(damaged), inspect, error=f"{path}: digest mismatch")
    for current, wrong in (("session", "request"), ("request", "session")):
        invalid = manifest.replace(f'lifetime="{current}"', f'lifetime="{wrong}"')
        check_native(program, root, encode(invalid), inspect, error="invalid or duplicate native resource")
    for action in ("validate", "test", "verify"):
        check_native(program, root, data, [action], error="manifest schema mismatch")


def qualify_protocol(program, root):
    session = "0123456789abcdef0123456789abcdef"

    def message(kind, **fields):
        body = json.dumps(dict(type=kind, session=session, **fields)).encode()
        return struct.pack(">I", len(body)) + body

    args = ["check-protocol", "--capability", "test.computer"]
    offer = dict(major=1, minor=0, capability=args[-1])
    start = message("hello", max_frame=4096, **offer) + message("ready", max_frame=1024, **offer)
    pending = start + message("request", id=1, timeout_ms=100, payload="private request")
    reply = message("result", id=1, payload="private result")
    stop = message("stop") + message("stopped")
    complete = (pending + reply + message("request", id=2, timeout_ms=100, payload="private request")
                + message("error", id=2, payload='"stale_target"') + stop)
    check_native(program, root, complete, args,
                 expected=["offline-only protocol=1.0 requests=2 results=1 errors=1"])
    for data in (pending, pending + message("cancel", id=1, reason="timeout") + reply + stop):
        check_native(program, root, data, args, error="helper reply indeterminate")
    check_native(program, root, pending + reply, args, error="invalid helper protocol recording")


def qualify(executable, version, target):
    with tempfile.TemporaryDirectory() as directory:
        root = Path(directory)
        program = Path(shutil.copy2(executable, root / executable.name))
        reported = subprocess.check_output([program, "--version"], cwd=root, text=True, timeout=30)
        if reported.strip() != f"talos-plugin-testkit {version}":
            raise ValueError(f"unexpected executable version: {reported!r}")
        qualify_directories(program, root)
        qualify_archive(program, root)
        qualify_native(program, root, target)
        qualify_protocol(program, root)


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
    qualify(binary, args.version, args.target)
    with binary.open("rb") as stream:
        digest = hashlib.file_digest(stream, "sha256").hexdigest()
    record = dict(file=name, version=args.version, source_commit=args.commit,
                  target=args.target, bytes=binary.stat().st_size, sha256=digest,
                  bundle_schemas={"directory": 1, "tbnd": 1, "manifest": 3, "native_manifest": 4},
                  language_abi=[1, 2], commands=["validate", "test", "verify", "inspect-native", "check-protocol"])
    (args.output / f"{name}.json").write_text(
        json.dumps(record, indent=2) + "\n", encoding="utf-8"
    )


if __name__ == "__main__":
    main()
