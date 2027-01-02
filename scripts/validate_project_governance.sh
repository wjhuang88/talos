#!/bin/sh
set -u

errors=0
warnings=0

warn() {
  printf 'WARNING: %s\n' "$1"
  warnings=$((warnings + 1))
}

error() {
  printf 'ERROR: %s\n' "$1"
  errors=$((errors + 1))
}

manifest_value() {
  awk -v key="$1" '
    $0 ~ "^[[:space:]]*" key ":[[:space:]]*" {
      sub("^[[:space:]]*" key ":[[:space:]]*", "")
      sub(/[[:space:]]*#.*/, "")
      gsub(/^["'\''"]|["'\''"]$/, "")
      print
      exit
    }
  ' "$manifest"
}

section_value() {
  awk -v section="$1" -v key="$2" '
    /^[A-Za-z0-9_]+:[[:space:]]*($|#)/ {
      current=$1
      sub(":", "", current)
      next
    }
    current == section && $0 ~ "^[[:space:]]{2}" key ":[[:space:]]*" {
      sub("^[[:space:]]*" key ":[[:space:]]*", "")
      sub(/[[:space:]]*#.*/, "")
      gsub(/^["'\''"]|["'\''"]$/, "")
      print
      exit
    }
  ' "$manifest"
}

section_pairs() {
  awk -v section="$1" '
    /^[A-Za-z0-9_]+:[[:space:]]*($|#)/ {
      current=$1
      sub(":", "", current)
      next
    }
    current == section && /^[[:space:]]{2}[A-Za-z0-9_]+:[[:space:]]*[^#[:space:]]/ {
      line=$0
      sub(/^[[:space:]]*/, "", line)
      sub(/[[:space:]]*#.*/, "", line)
      split(line, parts, ":")
      key=parts[1]
      sub("^[^:]+:[[:space:]]*", "", line)
      gsub(/^["'\''"]|["'\''"]$/, "", line)
      print key "\t" line
    }
  ' "$manifest"
}

capability_value() {
  section_value "capabilities" "$1"
}

contains_text() {
  [ -f "$1" ] && grep -Fq "$2" "$1"
}

claims_completion() {
  grep -Eiq '^[[:space:]*_>-]*status\b.*\b(complete|completed|done|shipped|delivered)\b|\b(COMPLETE|COMPLETED|DONE|SHIPPED|DELIVERED)\b' "$1"
}

shows_evidence() {
  grep -Eiq '```|\b(test|tests|tested|testing|cargo|npm|pnpm|yarn|pytest|gradle|mvn|make|go test|passed|passing|verified|verify|evidence|exit[[:space:]]*0|coverage|benchmark|smoke)\b' "$1"
}

check_capability_file() {
  capability="$1"
  shift
  [ "$(capability_value "$capability")" = "conformant" ] || return 0
  for relative_path in "$@"; do
    if [ ! -e "$root/$relative_path" ]; then
      error "$capability is conformant but required file is missing: $relative_path"
    fi
    if [ "$capability" != "task_router" ] && [ "$capability" != "evolution_feedback" ] && [ -f "$root/AGENTS.md" ] && ! grep -Fq "$relative_path" "$root/AGENTS.md"; then
      error "conformant recurring workflow is not routed from AGENTS.md: $capability -> $relative_path"
    fi
  done
}

usage() {
  printf 'Usage: %s <project-root>\n' "$0" >&2
}

if [ "$#" -ne 1 ]; then
  usage
  exit 2
fi

root="$(cd "$1" 2>/dev/null && pwd)"
if [ -z "${root:-}" ]; then
  printf 'ERROR: project root does not exist: %s\n' "$1" >&2
  exit 2
fi

manifest="$root/.agent-governance/manifest.yaml"
if [ ! -f "$manifest" ]; then
  error "missing .agent-governance/manifest.yaml"
  printf 'Governance validation failed: %d error(s), %d warning(s).\n' "$errors" "$warnings"
  exit 1
fi

profile="$(manifest_value profile)"
status="$(manifest_value status)"

while IFS="$(printf '\t')" read -r name target; do
  [ -n "$name" ] || continue
  if [ ! -e "$root/$target" ]; then
    error "declared entrypoint does not exist: $name -> $target"
  fi
done <<EOF
$(section_pairs entrypoints)
EOF

if [ "$profile" = "product" ] || [ "$profile" = "high-risk" ]; then
  for capability in task_router evolution_feedback testing_policy git_workflow requirement_intake iteration_workflow change_control; do
    if [ "$(capability_value "$capability")" = "not_applicable" ]; then
      error "$profile profile cannot mark $capability as not_applicable"
    fi
  done
  if [ ! -f "$root/docs/README.md" ]; then
    if [ "$status" = "conformant" ]; then
      error "product governance is missing documentation map: docs/README.md"
    else
      warn "product governance is missing documentation map: docs/README.md"
    fi
  fi
  if [ ! -f "$root/docs/sop/DOC-CHECK.md" ]; then
    if [ "$status" = "conformant" ]; then
      error "multi-layer product governance is missing docs/sop/DOC-CHECK.md"
    else
      warn "multi-layer product governance is missing docs/sop/DOC-CHECK.md"
    fi
  fi
fi

iteration_records=""
if [ -d "$root/docs/iterations" ]; then
  iteration_records="$(find "$root/docs/iterations" -maxdepth 1 -type f -name '*.md' ! -name 'README.md' ! -name 'readme.md' -print)"
fi
if [ -n "$iteration_records" ] && [ "$(capability_value iteration_workflow)" = "not_applicable" ]; then
  error "iteration records exist but iteration_workflow is marked not_applicable"
fi

if [ "$status" = "degraded" ] || [ "$status" = "adopting" ]; then
  warn "manifest status is '$status': declared capabilities are not fully trustworthy yet; verify they reflect reality before relying on the governance state"
fi

if [ -n "$iteration_records" ]; then
  while IFS= read -r record; do
    [ -n "$record" ] || continue
    if claims_completion "$record" && ! shows_evidence "$record"; then
      relative="${record#"$root/"}"
      warn "iteration claims completion but records no validation evidence (command, test, or recorded result): $relative"
    fi
  done <<EOF
$iteration_records
EOF
fi

board="$root/docs/BOARD.md"
if [ -f "$board" ]; then
  if ! grep -Eiq 'derived[[:space:]-]+operating[[:space:]-]+view' "$board"; then
    warn "docs/BOARD.md exists but is not explicitly marked as a derived operating view"
  fi
  if ! grep -Fq "Owner Doc" "$board"; then
    warn "docs/BOARD.md exists but does not include an Owner Doc column or equivalent label"
  fi
  if ! grep -Fq "Gate" "$board"; then
    warn "docs/BOARD.md exists but does not include a Gate column or equivalent label"
  fi
fi

check_capability_file task_router AGENTS.md
check_capability_file evolution_feedback EVOLUTION.md docs/sop/EVOLUTION-FEEDBACK.md
check_capability_file long_running_task docs/sop/LONG-RUNNING-TASK.md
if [ "$(capability_value evolution_feedback)" = "conformant" ] && [ -f "$root/AGENTS.md" ] && ! grep -Fq "docs/sop/EVOLUTION-FEEDBACK.md" "$root/AGENTS.md"; then
  error "conformant evolution_feedback is not routed from AGENTS.md: docs/sop/EVOLUTION-FEEDBACK.md"
fi
check_capability_file testing_policy docs/sop/TESTING.md docs/reference/ci-checks.tsv scripts/validate_ci_checks.py
check_capability_file git_workflow docs/sop/GIT-WORKFLOW.md
check_capability_file requirement_intake docs/sop/REQUIREMENT-INTAKE.md
check_capability_file iteration_workflow docs/sop/START-ITERATION.md docs/sop/ITERATION-WORKFLOW.md
check_capability_file change_control docs/sop/CHANGE-CONTROL.md
check_capability_file decision_records docs/decisions/README.md
check_capability_file release_workflow docs/sop/RELEASE.md

if [ "$(capability_value iteration_workflow)" = "conformant" ]; then
  if [ ! -f "$root/docs/iterations/TEMPLATE.md" ]; then
    error "conformant iteration workflow is missing published-baseline template: docs/iterations/TEMPLATE.md"
  elif ! contains_text "$root/docs/iterations/TEMPLATE.md" "Published plan date"; then
    error "iteration template is missing published baseline metadata: Published plan date"
  fi
  if ! contains_text "$root/AGENTS.md" "published baseline"; then
    error "AGENTS.md does not expose the published iteration baseline rule"
  fi
  if ! contains_text "$root/docs/sop/START-ITERATION.md" "Inventory Existing Iterations"; then
    error "START-ITERATION does not require non-terminal iteration inventory"
  fi
  if ! contains_text "$root/docs/sop/START-ITERATION.md" "runnable, testable deliverable"; then
    error "START-ITERATION does not require a runnable, testable deliverable"
  fi
  if ! contains_text "$root/docs/sop/CHANGE-CONTROL.md" "Never overwrite a published iteration baseline"; then
    error "CHANGE-CONTROL does not preserve published iteration baselines"
  fi
fi

if [ "$(capability_value requirement_intake)" = "conformant" ]; then
  for required_text in "Given/When/Then" "Required Reads" "Decision links" "user-facing documentation"; do
    if ! contains_text "$root/docs/sop/REQUIREMENT-INTAKE.md" "$required_text"; then
      error "REQUIREMENT-INTAKE is missing current ready-story rule: $required_text"
    fi
  done
fi

if [ "$(capability_value long_running_task)" = "conformant" ]; then
  for required_text in "Startup Contract" "Consolidated Confirmation" "Recovery or resume instruction" "Completion Gate"; do
    if ! contains_text "$root/docs/sop/LONG-RUNNING-TASK.md" "$required_text"; then
      error "LONG-RUNNING-TASK is missing required contract section: $required_text"
    fi
  done
  if ! contains_text "$root/AGENTS.md" "docs/sop/LONG-RUNNING-TASK.md"; then
    error "conformant long-running task workflow is not routed from AGENTS.md"
  fi
fi

if [ -f "$root/AGENTS.md" ] && { [ "$profile" = "product" ] || [ "$profile" = "high-risk" ]; } && [ "$(capability_value task_router)" = "conformant" ]; then
  for section in "Hard Constraints" "Coding Behavior" "Git Rules" "Task Router" "Session End Checklist"; do
    if ! grep -Fq "$section" "$root/AGENTS.md"; then
      error "AGENTS.md is missing required section: $section"
    fi
  done
  if ! grep -Eq 'type\(scope\):[[:space:]]+description.*\[model:[[:space:]]*<model-name>\]' "$root/AGENTS.md"; then
    error "AGENTS.md Git Rules must include the Agent commit model tag format: type(scope): description (#story-id) [model:<model-name>]"
  fi
  if ! grep -Eq '\[model:[[:space:]]*<model-name>\].*(required|mandatory)|required.*\[model:[[:space:]]*<model-name>\]|mandatory.*\[model:[[:space:]]*<model-name>\]' "$root/AGENTS.md"; then
    error "AGENTS.md Git Rules must say the model tag is required for Agent-authored or Agent-assisted commits"
  fi
fi

# Check the same owners, links and explicit source references without spawning
# Git for each unchanged document or shell utilities for each Markdown link.
if ! python3 "$root/scripts/validate_governance_documents.py" "$root"; then
  error "governance document validation failed"
fi

sqlite_validator="$root/scripts/validate_sqlite_consumers.py"
if [ ! -f "$sqlite_validator" ]; then
  error "missing ADR-008 SQLite consumer validator: scripts/validate_sqlite_consumers.py"
elif ! command -v python3 >/dev/null 2>&1; then
  error "ADR-008 SQLite consumer validation requires Python 3"
elif ! python3 "$sqlite_validator" "$root" --self-test; then
  error "ADR-008 SQLite consumer validation failed"
fi

if ! python3 -B "$root/scripts/validate_ci_checks.py"; then
  error "CI inventory validation failed"
fi

delivery_workflow_validator="$root/scripts/validate_delivery_workflow.py"
if [ ! -f "$delivery_workflow_validator" ]; then
  error "missing delivery workflow validator: scripts/validate_delivery_workflow.py"
elif ! command -v python3 >/dev/null 2>&1; then
  error "delivery workflow validation requires Python 3"
elif ! python3 "$delivery_workflow_validator"; then
  error "delivery workflow scenario validation failed"
fi

remote_owner_tests="$root/scripts/test_remote_issue_owners.py"
if [ ! -f "$remote_owner_tests" ]; then
  error "missing remote Issue owner regressions: scripts/test_remote_issue_owners.py"
elif ! python3 "$remote_owner_tests"; then
  error "remote Issue owner regressions failed"
fi

if [ "$errors" -gt 0 ]; then
  printf 'Governance validation failed: %d error(s), %d warning(s).\n' "$errors" "$warnings"
  exit 1
fi

printf 'Governance validation passed: %d warning(s).\n' "$warnings"
