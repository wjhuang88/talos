#!/usr/bin/env bash
# Offline maintainer check for the two independently reviewed 0.3.0 releases (ADR-151).
set -euo pipefail
unset CDPATH
if [[ $# != 2 || $1 != --reviewed-previews || $2 != /* ]]; then
  echo 'usage: bash scripts/validate_released_languages.sh --reviewed-previews /absolute/pair' >&2
  exit 2
fi

cd "$(dirname "$0")/.."
umask 077
export CARGO_NET_OFFLINE=true CARGO_TERM_COLOR=never RUST_TEST_THREADS=1
timer=timeout
command -v timeout >/dev/null || timer=gtimeout
command -v "$timer" >/dev/null || { echo 'Need timeout or gtimeout for the review deadline' >&2; exit 1; }

# End the entire group before 2027-01-19 14:10:00 UTC, including a stalled Cargo child.
before_expiry() {
  local now left
  now=$(date -u +%s) || return 1
  [[ $now =~ ^[0-9]+$ ]] || return 1
  left=$((1800367800 - now - 3))
  ((left > 0)) || return 1
  if ((left > 3600)); then left=3600; fi
  "$timer" -k 2 "$left" "$@"
}

scratch=$(mktemp -d "${TMPDIR:-/tmp}/talos-released.XXXXXXXX")
trap 'rm -rf -- "$scratch"' EXIT
TMPDIR=$(cd "$scratch" && pwd -P)
export TMPDIR
# Cargo and rustup may use their existing caches. Keep test user state disposable.
export CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}" RUSTUP_HOME="${RUSTUP_HOME:-$HOME/.rustup}"
export HOME="$TMPDIR/home"
mkdir "$HOME"
unset TALOS_HOME XDG_CONFIG_HOME XDG_DATA_HOME XDG_STATE_HOME XDG_CACHE_HOME
# Keep installer state and any paths in build/test diagnostics in this private area.
if ! before_expiry cargo run --quiet --locked --offline -p talos-plugin \
    --features signed-bundles,wasm,code-intelligence --example verify_released_languages -- \
    "$1" "$2" "$TMPDIR/check" >"$scratch/admission" 2>&1; then
  echo 'Release verification failed. Check the ten files, clock, cached toolchain and dependencies.' >&2
  exit 1
fi
if ! grep -Fxq 'Rust 490553890 and Python 490556453 passed signed installation, session and revocation checks' "$scratch/admission"; then
  echo 'Missing the signed pair verification result' >&2
  exit 1
fi
echo 'Verified Rust 490553890 and Python 490556453 in a disposable store'

if ! before_expiry bash scripts/validate_language_consumers.sh "$TMPDIR/check/fixtures" \
    >"$scratch/report" 2>"$scratch/build"; then
  echo 'Host consumer check failed or the preview review expired' >&2
  exit 1
fi

# Cargo can succeed with no matching tests. Require each example and named assertion.
require_line() {
  if [[ $(grep -Fxc -- "$1" "$scratch/report") != 1 ]]; then
    echo "Expected one successful result for $1" >&2
    exit 1
  fi
}
for language in rust python; do
  require_line "$language: real WASM ABI admission, highlights and Unicode/comment symbol checks passed"
  require_line "$language: digest install, activation gate, real shared context, trusted path and stop passed"
done
require_line 'test highlight::installed_plugin_acceptance::real_installed_language_plugins_drive_tui_segments ... ok'
require_line 'test installed_plugins_drive_all_four_symbol_tools ... ok'
require_line 'test installed_language_tool_obeys_production_agent_deny ... ok'
require_line 'test language_routing::integration::two_real_guests_keep_independent_lifetimes ... ok'
rm -rf -- "$scratch"
trap - EXIT
echo 'All six host consumer checks passed with the two published modules'
