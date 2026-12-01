# TEST-005-A CI failure census — initial causal job classification

Window: 2026-11-01T05:00:00Z..2026-12-01T04:59:59Z
Collection commit: 7452e94f (run ledger).
Collection method: GitHub Actions workflow API, five-day pagination slices, then the jobs endpoint for every failure or action-required run. No logs or secrets were copied.

## Coverage

- Run-level records: 1,179 (490 success, 203 failure, 479 cancelled, 7 action_required).
- Non-success run records inspected for jobs: 210.
- Job records collected: 1697. Job-level results are not causal test counts. A single run can contain multiple failed or skipped jobs.
- Raw job logs remain on GitHub Actions. This report preserves the run and job identifiers through the source ledger and API collection procedure.

## Job result census

| Job | Result | Count |
|---|---:|---:|
| Classify CI change scope | success | 195 |
| Format + Check + Clippy + Test | cancelled | 1 |
| Format + Check + Clippy + Test | failure | 150 |
| Format + Check + Clippy + Test | success | 44 |
| I334 TEMPORARY independent SDK lock generation (not acceptance) | success | 1 |
| Linux Desktop explicit feature | failure | 6 |
| Linux Desktop explicit feature | skipped | 41 |
| Linux Desktop explicit feature | success | 148 |
| Project governance and claim registration | failure | 4 |
| Project governance and claim registration | skipped | 4 |
| Project governance and claim registration | success | 17 |
| Remote issue / owner reconciliation | failure | 58 |
| Remote issue / owner reconciliation | success | 137 |
| Windows Desktop explicit feature | failure | 15 |
| Windows Desktop explicit feature | skipped | 41 |
| Windows Desktop explicit feature | success | 139 |
| Windows Rust workspace | failure | 118 |
| Windows Rust workspace | skipped | 38 |
| Windows Rust workspace | success | 39 |
| Windows installer fixture | skipped | 8 |
| Windows installer fixture | success | 187 |
| Windows workspace validation | cancelled | 1 |
| Windows workspace validation | failure | 110 |
| Windows workspace validation | skipped | 41 |
| Windows workspace validation | success | 43 |
| macOS Desktop explicit feature | skipped | 9 |
| macOS Desktop explicit feature | success | 28 |
| macOS language plugins | failure | 4 |
| macOS language plugins | skipped | 9 |
| macOS language plugins | success | 24 |
| macOS workspace preflight | failure | 16 |
| macOS workspace preflight | skipped | 8 |
| macOS workspace preflight | success | 13 |

## Initial classification limits

- This is a run/job census, not a claim that each failed job is a distinct failure. Downstream aggregate failures and cancellation fan-out require step-level log inspection before causal counting.
- The largest follow-up surfaces are Format + Check + Clippy + Test, Windows Rust workspace, Windows workspace validation, and macOS workspace preflight.
- The Windows workspace timeout observed during release validation remains a step-budget candidate until its first causal step is extracted. It is not counted as a flaky assertion here.
- Governance and remote-owner failures are classified separately from compile/test failures.
- Historical E1–E7 evidence remains in the TEST-005 parent and #1070. This report does not reassign #316, #717, #768, #919 or #1054.

## Next audit input

1. Inspect the first failing step for each failed job family and preserve the original attempt link.
2. Deduplicate aggregate failures against prerequisite jobs and classify timeout, compile/format, governance drift, environment/oracle, product defect, or unknown.
3. Record same-SHA rerun comparisons only when checkout SHA, workflow inputs and runner facts are comparable.
4. Add denominator and age fields before selecting TEST-005-B oracle audit or implementation remediation.
