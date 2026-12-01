# Iteration I343: Repository-wide test oracle audit

> Document status: Complete / Closed on closeout publication
> Published plan date: 2026-12-01
> Baseline: main `ea4c8f775a85cf1bca444d0c59cf486a877edb5b` (#1091 registration)
> Planned objective: execute TEST-005-B / #1092 as a read-only, manually verified repository-wide test oracle audit under Epic #1069.
> Baseline rule: preserve this target; changed objectives require a new iteration ID.
> MVP deliverable: a reviewable, revision-pinned audit report and crate × feature × native-platform coverage matrix, with traceable findings, exclusions, unknowns and owner routing.

Infrastructure/research-only exception: no product behavior or runnable application is delivered.
The testable result is an evidence-backed inventory whose rows can be retraced against the named
tests, fixtures, contracts and execution evidence; source inspection is not test execution.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex |
| Work Slice | TEST-005-B / #1092: read-only repository-wide test oracle audit, manually verified findings and crate × feature × native-platform coverage matrix; no remediation or A closure |
| Claimed At | 2026-12-01 |
| Source Issue | #1092 |
| Governance Claim PR | #1093 |
| Authorization Mode | Independent review |
| Authorization Evidence | Maintainer requested progression of Epic #1069 and this governance-only B claim/iteration selection. Exact-head independent review, applicable CI, both governance validators and merge-time CAS remain required; no approval or merge authorization is claimed here. |
| Implementation PR | #1096 |
| Last Updated | 2026-12-01 |
| Handoff / Release Condition | Evidence published by #1096; retain remediation with existing owners and reconcile #1092 after closeout reaches main. |

This mirrors the [Story claim](../backlog/active/TEST-005-B-repository-wide-oracle-audit.md):
one child scope and claimant, not a second delegation. Claim and activation became effective
when #1093 reached main; that candidate contained governance only.

## Published Baseline

### Selected Stories

| Story | Parent | Status At Selection | Depends On | Outcome |
|---|---|---|---|---|
| [TEST-005-B](../backlog/active/TEST-005-B-repository-wide-oracle-audit.md) / #1092 | TEST-005 / #1069 | Refinement / Unclaimed; scope accepted for proposed selection, execution gated | Effective #1093 claim; published A attempt evidence and ranked inputs from #1090 on main | Manually verified report and auditable workspace coverage matrix |

### Scope and acceptance

Preserve the Story's complete registered scope, ranked E1/E3/E5/platform/Desktop inputs, evidence
categories and acceptance. Inventory all current Cargo workspace members and applicable feature
and native-platform lanes, including test source, integration fixtures, scripts and CI oracles.
For each verified finding record test/path, contract, trigger, revision/evidence, severity,
L1–L4 layer, disposition/confidence, owner and proposed action. Include suspected, excluded and
unverified candidates without presenting them as confirmed defects.

Given a named test and coherent fixture, when its execution path and assertions are manually
traced, the report must show whether the intended stage is reachable and the oracle distinguishes
the contract from earlier failures, including state/side effects and positive/negative controls.
Review all ranked/high-risk candidates. Every crate/feature/platform lane must have a cited
covered/not covered/not applicable/unknown disposition; unavailable native execution stays unknown.
Maintainer review of the report and matrix is required before Story completion.

### Dependencies and execution order

1. Merge this governance-only claim after exact-head validation, review and CAS.
2. Verify A evidence publication on main. The existing
   [initial report](../reference/TEST-005-A-ci-failure-census.md) and
   [run ledger](../reference/TEST-005-A-ci-run-ledger-2026-12-01.md) are preliminary. Open
   [#1090](https://github.com/wjhuang88/talos/pull/1090), observed head
   `0ba7db3209df87182b9903574abf3f7dd2e0f84f`, proposes the updated report,
   `docs/reference/TEST-005-A-attempt-evidence.tsv` and
   `docs/reference/TEST-005-A-failure-fingerprints.tsv`. Record the actual published revision
   and refresh ranked inputs before execution; do not treat an open PR as accepted evidence.
3. If publication remains outstanding after claim merge, record Blocked and wait; do not start
   the audit or open an implementation branch. No separate activation PR is needed.
4. The primary Codex agent refreshes main/owners and starts the audit branch from the claim merge
   or later main only after the gate passes. A closure/#1070 status is not a dependency.
5. Publish the evidence report/matrix, obtain review, then perform owner-first status synchronization.
   No Complete state without an already-existing evidence commit.

### Non-goals

No source, test, fixture, script, dependency, timeout/retry or CI gate changes; no new tooling,
fault injection or committed mutation fixtures. No assertion weakening or remediation. Route fixes
to their existing owners or separately authorized residuals. Do not close A/#1070, Epic #1069,
or transfer #316, #717, #768, #919, #1054, I338 or Desktop/runtime work. Any permitted execution
must use existing tools/tests, isolated inputs and the Story's evidence/security boundaries.

### Planned validation and documentation

- Governance candidate: both governance validators, `git diff --check`, remote Issue/owner
  reconciliation, applicable exact-head CI, independent review and merge-time CAS.
- Audit: reconcile matrix membership against `Cargo.toml`, manifests and supported CI lanes;
  manually retrace findings and exclusions against exact revisions. Record commands, inputs,
  toolchain/features/platform, results and unavailable evidence separately.
- If existing tests are executed, use pinned Rust `1.99.0` and `--locked`; no blanket full-workspace
  or native-platform success claim without actual execution. No Rust checks are needed for this
  documentation-only claim.
- Developer-facing deliverables: publish the report and coverage matrix under `docs/reference/`;
  update the Story, iteration evidence, Epic child summary, backlog, iteration index, Board and
  rolling Issue register. No README product-behavior change or testing-SOP policy change here.

### Risks and rollback

Stale A evidence, incomplete native coverage and early fixture failures can create false findings.
Pin revisions, preserve unknowns, validate reachability and retain original owner boundaries.
If dependencies or overlap change, stop and record Blocked or explicitly release the claim;
reverting governance does not change runtime behavior. Never infer A closure from publication.

## Selection inventory and disposition

At the baseline above, all iteration owner files were scanned for lifecycle status, with current
owner closeouts taking precedence over historical index entries. Highest existing ID is I342;
I343 is unused in the directory, index and live branch/open-PR inventory. Maintainer requested
this separate B child alongside existing work; parallel selection is restricted to read-only
audit and does not authorize edits to concurrent implementations.

| Iteration / gate | Disposition for this selection |
|---|---|
| I324 Active / Claimed, #919, PR #1062 | Retain Git native compatibility and acceptance; audit/routing only, no Git repair. |
| I334 Active / Review, #897, PR #1082 | Retain CLI/SDK permission/parity residuals; no host composition or test changes. |
| I339 Active / Claimed, #1039, PRs #1059/#1083 | Retain MCP execution and reconciliation; no Search admission or transport changes. |
| I340 Active, #1063, PR #1089 | Retain final-request authorization/replay and its review gates; no Provider changes. |
| I342 Active / Claimed, #1070, PR #1090 | Retain A census/evidence and independent closure; publication is B's execution dependency. |
| I277 Review / Claimed, #29 | Retain deferred Desktop human/device acceptance. |
| I302 Review / Claimed, #717 | Retain unknown Windows native-handle residual; TEST-004 closure does not resolve it. |
| I318 Review / Claimed, #269 | Retain physical terminal/key-repeat/IME acceptance. |
| I249 Planned / Unclaimed | Explicitly defer dependency-upgrade pilot unchanged; no dependency work selected. |
| I329 T3b Blocked / Unclaimed, #957 | Continue external rights/region/admission blocker; T3a remains Complete / Closed. |
| I164 Paused / superseded | Preserve layout replacement/resume gate; no reactivation. |

All other iteration owners are terminal for their bounded slices; in particular I300 is
authoritatively Complete / Closed (its older Active index entry is historical), and I341 is
Complete / Closed. Terminal Search research outcomes do not remove external admission gates.
Other task owners and review queues remain unchanged, including #1074's #923 closeout.

Live open PRs at selection: #1059, #1062, #1074, #1082, #1083, #1089, #1090 and this #1093.
Branch inventory also contains A's `chore/test005a-claim` and
`docs/i342-ci-attempt-evidence`, plus existing Git/ARCH/Search/Provider branches. No other B or
I343 claimant/implementation was found; #1091 is merged registration, not a competing claim.
Check again immediately before merge: latest main, unused ID, target Story claimant, overlapping
PRs/branches, A publication gate, actual #1093 reference, exact-head CI, validators, independent
review and authorization, and unresolved blocking feedback. This records selection, not a
completed merge-time CAS or approval.

## Actual activation and execution

| Date | Type | Record |
|---|---|---|
| 2026-12-01 | Proposed atomic claim and activation | #1093 selects I343 / TEST-005-B for Codex; effective only on main merge, then execution gated on published A evidence. No audit performed. |
| 2026-12-01 | Evidence and closeout | #1096 merged the read-only inventory, manual traces and platform matrix. See the owner for evidence limits and residual routing. |

## Closeout — 2026-12-01

Completion Commit: `5138771cf6dc21c89aa089072bb556672f8d86d2`

The [owner](../backlog/active/TEST-005-B-repository-wide-oracle-audit.md#closeout-evidence-and-residuals--2026-12-01)
records eight manually traced tests in five crates, and inventory-only coverage for the other
18 of 23 workspace members. The evidence does not establish exhaustive assertion or native
platform coverage. Existing owners retain the P1/P2 diagnostic follow-ups; no remediation or
testing SOP change is delivered. #1092 is to be reconciled only after closeout reaches main;
the C registration #1098 has merged; Epic #1069 remains open.

## Verification evidence / residuals

- `scripts/validate_project_governance.sh .`: PASS, 0 warnings, including its existing fixtures.
- `COLLABORATION_VALIDATION_BASE=ea4c8f775a85cf1bca444d0c59cf486a877edb5b bash scripts/validate_collaboration_claims.sh .`:
  PASS, 2 pre-existing warnings for the unclaimed SEARCH-001-D3 and D3-G0 claim references.
- `git diff --check`: PASS.
- `GITHUB_REPOSITORY=wjhuang88/talos python scripts/validate_remote_issue_owners.py`:
  BLOCKED by sandbox DNS monitoring proxy, GitHub API HTTP 403. Remote reconciliation remains
  unverified and must pass in the authorized CI environment before governance merge.

The preceding results describe the original #1093 claim candidate, not this closeout. Exact-head
CI and applicable review remain gates for this closeout candidate.

Closeout validation: `scripts/validate_project_governance.sh .` passed with no warnings;
`bash scripts/validate_collaboration_claims.sh .` passed with two existing SEARCH-001-D3 and
D3-G0 warnings; `git diff --check` passed.
