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
# A successful Cargo exit alone can also mean that the filter matched zero tests.
require_pass() {
  local name="$1" output
  shift
  output=$(cargo test --locked "$@" -- --format pretty --color never) || {
    printf '%s\n' "$output"
    return 1
  }
  printf '%s\n' "$output"
  if [[ $(grep -Fxc "test $name ... ok" <<< "$output") != 1 ]]; then
    echo "Missing unique passing language test: $name" >&2
    return 1
  fi
}

require_pass highlight::installed_plugin_acceptance::real_installed_language_plugins_drive_tui_segments \
  -p talos-tui --features plugin-acceptance --lib real_installed_language_plugins_drive_tui_segments
require_pass installed_plugins_drive_all_four_symbol_tools \
  -p talos-tools --features plugin-acceptance --test installed_language_plugins
require_pass installed_language_tool_obeys_production_agent_deny \
  -p talos-cli --features plugin-acceptance --test installed_language_permissions
require_pass language_routing::integration::two_real_guests_keep_independent_lifetimes \
  -p talos-cli --features plugin-acceptance --bin talos \
  language_routing::integration::two_real_guests_keep_independent_lifetimes
