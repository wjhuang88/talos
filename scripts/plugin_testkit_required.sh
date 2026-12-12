#!/usr/bin/env bash
# Only manual recovery of a confirmed pre-Kit release can omit the Kit.
set -euo pipefail
first_kit=$1
commit=$2
if git merge-base --is-ancestor "$first_kit" "$commit"; then
  echo true
else
  status=$?
  if [[ "$status" != 1 ]]; then exit "$status"; fi
  if [[ "$GITHUB_EVENT_NAME" != workflow_dispatch ]]; then
    echo "A new release must include the Test Kit distribution workflow" >&2
    exit 1
  fi
  git merge-base --is-ancestor "$commit" "$first_kit"
  echo false
fi
