#!/usr/bin/env python3
"""Check and run the independently resolved single-direct-Talos-dependency consumer."""
import argparse
import json
import os
from pathlib import Path
import re
import subprocess
import tomllib


def verify_notebook_selection(manifest, features, expected):
    # Session may still use SQLite. Inspect the domain crate's own activation.
    graph = subprocess.check_output([
        "cargo", "tree", "--locked", "--manifest-path", str(manifest),
        "--edges", "normal", "--prefix", "none", "--format", "{p}|{f}", *features,
    ], text=True, encoding="utf-8")
    rows = [row for row in graph.splitlines() if row.startswith("talos-memory ")]
    actual = None if not rows else "sqlite" in rows[0].rsplit("|", 1)[1].split(",")
    if actual != expected:
        raise ValueError(f"Unexpected notebook implementation for {features}: {rows}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check-only", action="store_true")
    args = parser.parse_args()
    root = Path(__file__).resolve().parent.parent
    fixture = root / "tests/fixtures/runtime-sdk-external"
    manifest = fixture / "Cargo.toml"
    data = tomllib.loads(manifest.read_text())
    if data.get("workspace") != {}:
        raise ValueError("fixture must declare an independent, empty workspace")
    metadata = json.loads(subprocess.check_output([
        "cargo", "metadata", "--locked", "--no-deps", "--format-version", "1",
        "--manifest-path", str(manifest),
    ], cwd=fixture))
    if Path(metadata["workspace_root"]).resolve() != fixture:
        raise ValueError("fixture resolved through parent workspace")
    package = next(p for p in metadata["packages"] if Path(p["manifest_path"]) == manifest)
    talos = [d for d in package["dependencies"] if d["name"].startswith("talos-")]
    if len(talos) != 1 or talos[0]["name"] != "talos-runtime" or talos[0]["kind"] is not None:
        raise ValueError("exactly one normal direct Talos dependency is required: talos-runtime")
    if data.get("features", {}).get("local-storage") != ["talos-runtime/local-storage"]:
        raise ValueError("SDK fixture local-storage must remain explicit talos-runtime feature opt-in")
    if data["features"].get("notebook") != ["talos-runtime/notebook"]:
        raise ValueError("SDK replacement must use only the notebook feature")
    if data["features"].get("bundle-discovery") != ["talos-runtime/bundle-discovery"]:
        raise ValueError("SDK fixture must explicitly opt in to bundle discovery")
    if data["features"].get("managed-languages") != ["talos-runtime/managed-languages"]:
        raise ValueError("SDK fixture must explicitly opt in to installed languages")
    for source in (fixture / "src").rglob("*.rs"):
        imports = set(re.findall(r"\btalos_\w+\s*::", source.read_text()))
        if imports - {"talos_runtime::"}:
            raise ValueError(f"internal Talos import in {source}: {imports}")
    print("runtime SDK fixture boundary: one direct Talos dependency, independent Cargo root", flush=True)
    if not args.check_only:
        # Honor the same cache selection as the enclosing workspace preflight.
        target_dir = Path(os.environ.get("CARGO_TARGET_DIR", root / "target"))
        if not target_dir.is_absolute():
            target_dir = Path.cwd() / target_dir
        for feature in (None, "coding", "notebook", "local-storage", "bundle-discovery", "managed-languages"):
            features = ["--features", feature] if feature else []
            if feature in (None, "notebook", "local-storage"):
                expected = None if feature is None else feature == "local-storage"
                verify_notebook_selection(manifest, features, expected)
            subprocess.run([
                "cargo", "run", "--locked", "--manifest-path", str(manifest),
                "--target-dir", str(target_dir), *features,
            ], cwd=fixture, check=True)


if __name__ == "__main__":
    main()
