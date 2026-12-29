#!/usr/bin/env bash
# Host consumption of the direct GitHub Release attachments (ADR-153, ADR-163, ADR-165, ADR-166, ADR-167, ADR-168, ADR-170 and ADR-171).
set -euo pipefail
unset CDPATH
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
# A workspace build can share native grammars with Desktop. Check the standalone binary.
separate=(rust python go c cpp java kotlin c-sharp dart swift bash powershell lua php ruby json toml sql html css markdown javascript typescript)
HOME="$profile" PATH="" "$talos" diagnostics languages > "$profile/build.txt"
for language in "${separate[@]}"; do
  grep -E "^language[.]${language}[[:space:]].*[[:space:]]no[[:space:]]+talos-language-${language}$" "$profile/build.txt"
done
test ! -e "$profile/.talos"
for language in "${separate[@]}"; do
  HOME="$profile" PATH="" "$talos" bundle add "$language"
  file="$profile/.talos/release-languages/$language.tbnd"
  cp "$file" "$profile/backup.tbnd"
  HOME="$profile" PATH="" "$talos" bundle remove "$language"
  test ! -e "$file"
  HOME="$profile" PATH="" "$talos" bundle add "$language" --from-file "$profile/backup.tbnd"
  cmp "$file" "$profile/backup.tbnd"
done
direct=bundle::direct::acceptance::public_languages_drive_cli_and_tui
cargo test --locked -p talos-cli --features plugin-acceptance --bin talos \
  "$direct" -- --exact --format pretty --color never | tee "$profile/direct-test.log"
grep -Fx "test $direct ... ok" "$profile/direct-test.log"
bash scripts/validate_language_consumers.sh "$profile/fixtures"
