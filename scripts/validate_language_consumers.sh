#!/usr/bin/env bash
# Host checks for a trusted, independently verified pair of development directories.
set -euo pipefail
unset CDPATH
if [[ $# -ne 1 || -z ${1:-} || $1 == -* ]]; then
  echo "usage: bash scripts/validate_language_consumers.sh BUNDLE_ROOT" >&2
  exit 2
fi
bundle_test_root=$1
if [[ "$bundle_test_root" != /* ]]; then
  bundle_test_root="$PWD/$bundle_test_root"
fi
for language in rust python; do
  directory="$bundle_test_root/$language"
  if [[ ! -d "$directory" || -L "$directory" ]]; then
    echo "Expected a development directory at $directory" >&2
    exit 1
  fi
  for file in manifest.toml talos-plugin.toml provider.wasm; do
    if [[ ! -f "$directory/$file" || -L "$directory/$file" ]]; then
      echo "Expected a regular file at $directory/$file" >&2
      exit 1
    fi
  done
done

cd "$(dirname "$0")/.."
export TALOS_LANGUAGE_BUNDLE_ROOT="$bundle_test_root"
cargo run --locked -p talos-plugin --features wasm --example verify_language_guests -- \
  "$bundle_test_root/rust/provider.wasm" "$bundle_test_root/python/provider.wasm"
cargo run --locked -p talos-plugin --features wasm,code-intelligence --example verify_installed_languages -- \
  "$bundle_test_root/rust" "$bundle_test_root/python"
cargo test --locked -p talos-tui --features plugin-acceptance \
  real_installed_language_plugins_drive_tui_segments
cargo test --locked -p talos-tools --features plugin-acceptance --test installed_language_plugins
cargo test --locked -p talos-cli --features plugin-acceptance --test installed_language_permissions
cargo test --locked -p talos-cli --features plugin-acceptance --bin talos \
  language_routing::integration::two_real_guests_keep_independent_lifetimes -- --exact
