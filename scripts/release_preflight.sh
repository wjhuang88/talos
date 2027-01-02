#!/usr/bin/env bash
set -euo pipefail

reuse_governance=false
if [[ "${1:-}" == "--after-ci-governance" ]]; then
  [[ "${GITHUB_ACTIONS:-}" == true && $# == 1 ]] || exit 2
  reuse_governance=true
  shift
fi
tag_name="${1:-}"
workspace_version="$(sed -n '/^\[workspace.package\]/,/^\[/p' Cargo.toml | sed -n 's/^version = "\([^"]*\)"/\1/p' | head -n 1 | tr -d '\r')"

if [[ -z "${workspace_version}" ]]; then
  echo "release preflight: unable to read workspace version" >&2
  exit 1
fi

if [[ -n "${tag_name}" ]]; then
  expected_version="${tag_name#v}"
  if [[ "${expected_version}" != "${tag_name}" && "${expected_version}" != "${workspace_version}" ]]; then
    echo "release preflight: tag ${tag_name} does not match workspace version ${workspace_version}" >&2
    exit 1
  fi
fi

versions="$(cargo metadata --locked --no-deps --format-version 1 | jq -r '.packages[] | select(.name | startswith("talos-")) | .version' | sort -u)"
if [[ "${versions}" != "${workspace_version}" ]]; then
  echo "release preflight: Talos package versions are not synchronized:" >&2
  printf '%s\n' "${versions}" >&2
  exit 1
fi

echo "release preflight: Talos version ${workspace_version}"
./scripts/validate_public_site.sh "v${workspace_version}"
./scripts/validate_installers.sh
case "$(uname -s)" in
  Darwin|Linux) bash ./scripts/test_installer_fixtures.sh ;;
esac
# Validate both the existing owner-document model and the collaboration claim extension.
if [[ "$reuse_governance" == false ]]; then
  ./scripts/validate_project_governance.sh .
  bash ./scripts/validate_collaboration_claims.sh .
fi
python3 ./scripts/validate_text_boundary.py .
python3 ./scripts/test_ci_change_classifier.py
python3 ./scripts/audit_provider008a_projection.py
python3 ./scripts/audit_provider008c_azure.py
cargo fmt --all -- --check
cargo check --locked --workspace
cargo clippy --locked --workspace -- -D warnings
if [[ "$reuse_governance" == true ]]; then
  cargo test --locked --workspace --color never 2>&1 | tee "$RUNNER_TEMP/workspace.log"
else
  cargo test --locked --workspace
fi
python3 ./scripts/validate_runtime_sdk_fixture.py
cargo run --locked --manifest-path tests/fixtures/sqlite-api-external/Cargo.toml \
  --target-dir "${CARGO_TARGET_DIR:-target}"
echo "release preflight: passed"
