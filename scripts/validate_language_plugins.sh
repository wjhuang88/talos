#!/usr/bin/env bash
# Host consumption of the direct GitHub Release attachments (ADR-153 and ADR-172).
set -euo pipefail
unset CDPATH
archives=
if (( $# )); then
  if [[ $# != 2 || $1 != --offline || -z ${2:-} ]]; then
    echo "usage: bash scripts/validate_language_plugins.sh [--offline DIRECTORY]" >&2
    exit 2
  fi
  archives=$2
  [[ $archives == /* ]] || archives="$PWD/$archives"
  if [[ ! -d $archives || -L ${archives%/} ]]; then
    echo "Expected a local directory of current language archives." >&2
    exit 2
  fi
  export CARGO_NET_OFFLINE=true
fi
cd "$(dirname "$0")/.."
case "$(uname -s)" in
  Darwin|Linux) ;;
  *) echo "Use a disposable Unix HOME for this acceptance suite." >&2; exit 2 ;;
esac
umask 077
profile=$(mktemp -d "${TMPDIR:-/tmp}/talos-language-acceptance.XXXXXX")
trap 'rm -rf -- "$profile"' EXIT
profile=$(cd "$profile" && pwd -P)
export TALOS_DIRECT_TEST_ROOT="$profile"
cargo build --locked -p talos-cli --bin talos
talos="${CARGO_TARGET_DIR:-target}/debug/talos"

check_direct() {
  local name="bundle::direct::acceptance::$1"
  cargo test --locked -p talos-cli --features plugin-acceptance --bin talos \
    "$name" -- --exact --show-output --format pretty --color never | tee "$profile/direct-test.log"
  grep -Fqx "test $name ... ok" "$profile/direct-test.log"
}

# A workspace build can share native grammars with Desktop. Check the standalone binary.
HOME="$profile" PATH="" "$talos" diagnostics languages --json > "$profile/build.json"
test ! -e "$profile/.talos"
check_direct standalone_language_targets
read -r -a languages < "$profile/targets.txt"
for language in "${languages[@]}"; do
  if [[ -n $archives ]]; then
    HOME="$profile" PATH="" "$talos" bundle add "$language" --from-file "$archives/$language.tbnd"
  else
    HOME="$profile" PATH="" "$talos" bundle add "$language"
  fi
  file="$profile/.talos/release-languages/$language.tbnd"
  cp "$file" "$profile/backup.tbnd"
  HOME="$profile" PATH="" "$talos" bundle remove "$language"
  test ! -e "$file"
  HOME="$profile" PATH="" "$talos" bundle add "$language" --from-file "$profile/backup.tbnd"
  cmp "$file" "$profile/backup.tbnd"
done
check_direct public_languages_drive_cli_and_tui
bash scripts/validate_language_consumers.sh "$profile/fixtures"
