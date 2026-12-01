# TEST-005-B: Repository-Wide Test Oracle Audit

**Status**: In Progress / Claimed (proposed; effective only on #1093 merge; audit execution gated below)
**Type**: Governance / Research Story
**Parent Epic**: [TEST-005 / #1069](TEST-005-deterministic-testing-ci-reliability.md)

| Field | Value |
|---|---|
| Story ID | TEST-005-B |
| Priority | P1 (selected for I343, proposed in #1093) |
| Source Issue | [#1092](https://github.com/wjhuang88/talos/issues/1092) |
| Selected Iteration | [I343](../../iterations/I343-repository-wide-oracle-audit.md), effective only on #1093 merge |
| Depends On | TEST-005 Epic evidence; published TEST-005-A attempt evidence, census and ranked inputs from #1090 on main, refreshed before B execution; A closure is not required |

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex |
| Work Slice | TEST-005-B / #1092: read-only repository-wide test oracle audit, manually verified findings and crate × feature × native-platform coverage matrix; no remediation or A closure |
| Claimed At | 2026-12-01 |
| Source Issue | #1092 |
| Governance Claim PR | #1093 |
| Authorization Mode | Independent review |
| Authorization Evidence | Maintainer requested progression of Epic #1069 and this governance-only B claim/iteration selection. Exact-head independent review, applicable CI, both governance validators and merge-time CAS remain required; no approval or merge authorization is claimed here. |
| Implementation PR | Not started |
| Last Updated | 2026-12-01 |
| Handoff / Release Condition | Primary Codex agent starts the audit only from #1093 merge or later main after verifying published A evidence from #1090; retain A/#1070 closure and all remediation with their existing owners. |

Claim and I343 activation are proposed atomically and ineffective until #1093 reaches main.
This PR prepares governance only; it performs no audit implementation. The maintainer's request
selects B as a separately owned, non-overlapping child alongside existing work, not the Epic itself.
If A evidence is not published when the claim merges, retain the execution gate and record Blocked
before audit execution; a separate activation PR is unnecessary.

## Identity / Goal / Value

Give maintainers a manually verified, evidence-backed map of where repository tests exercise their
intended contracts and where coverage or oracle gaps remain. Static searches may identify audit
candidates, but are not evidence that a defect exists or that the repository is covered.

## Scope

- Inventory every member of the Cargo workspace from `Cargo.toml`. For each crate, map applicable
  feature selections and native target/platform lanes from manifests, CI workflows, and repository
  support policy. Record covered, not covered, not applicable, or unknown with the source used;
  do not infer coverage from a job name alone.
- Identify test modules, integration tests, fixtures, scripts, and CI assertions/oracles in each
  applicable crate and feature/platform lane. Record the test identity and path, intended contract,
  relevant trigger/preconditions, observed assertion and effects, layer (L1–L4), and any gap or
  reason a candidate was excluded.
- Manually verify each reported candidate against its fixture and execution path: establish that
  the target behavior is reachable, the assertion distinguishes the intended outcome from an
  earlier/unrelated failure, and relevant state, side effects, typed failures, or cleanup are
  observed. Compare positive and negative cases where the contract requires both. Clearly separate
  source review, executed evidence, native-platform evidence, and any mutation/Red-Green evidence.
- Classify each disposition as **confirmed**, **suspected**, **excluded**, or **unverified**.
  Preserve confidence limits and exact evidence references; missing logs, unavailable platforms,
  and incomplete feature coverage remain explicit unknowns. Do not turn a candidate or repeated
  CI observation into a root-cause claim without causal evidence.
- Produce a prioritized audit report and crate × feature × platform coverage matrix. Rank follow-up
  candidates by contract/safety risk and evidence strength, while keeping remediation with its
  existing owner or recording it as an unowned residual for maintainer disposition.

## Ranked Inputs From TEST-005-A / PR #1090

These are audit priorities, not confirmed defects. They follow the [A report in PR #1090](https://github.com/wjhuang88/talos/pull/1090),
which is still open; refresh evidence against the effective target branch and retain the original
links and uncertainty.

| Rank | Input | Audit focus and boundary |
|---|---|---|
| 1 | E1 checkpoint discovery/admission and recovery | The A report records 54 failed-job occurrences of the named checkpoint test and identifies a checkpoint-budget case. Trace the first failed stage through discovery, admission, recovery, and the final business assertion; compare recurrence after #1054 without attributing a cause from counts alone. Keep any repair with the Session/Agent owner. |
| 2 | E3 Git auto-review and configuration discovery | The A report records 11 occurrences of the auto-allow-once runtime test; the Windows retry pair reports a first-attempt Git configuration-discovery error before the business oracle, with inputs not proven identical. Verify that fail-closed behavior and the intended authorization assertion are distinguishable. Coordinate with #919 / I324; do not change Git behavior here. |
| 3 | E5 malformed-byte and traversal negative fixtures | Review the #928 examples where an earlier blob/hash or missing-blob rejection could satisfy a broad `is_err()` assertion before the target parser/path check. Verify reachability, coherent fixtures, specific rejection reason, and side effects; use mutation or equivalent evidence only where authorized and feasible. |
| 4 | Platform and step-budget cases | A records macOS plugin retries that both exhausted a 15-minute step budget and a Windows workspace budget candidate; neither establishes a flaky assertion or common root cause. Audit the causal step, applicable platform/feature coverage, and whether the timeout is a watchdog or contract oracle. Keep build, governance, and test failures distinct. |
| 5 | Post-window Desktop shutdown observation in PR #1090 | [The PR comment](https://github.com/wjhuang88/talos/pull/1090#issuecomment-7304625053) reports a macOS Desktop shutdown test failure after descendant readiness and the Shutdown command, before process-state inspection. Route stage identification and a comparable native rerun to the Desktop/runtime owner. This observation alone proves neither a leaked process nor a defective deadline; it is outside A's frozen census window. |

The A report also notes that named-test occurrence counts are not flaky-test rates, strict same-input
rerun discordance is undefined, and platform/feature/toolchain attribution is incomplete. Preserve
those limits when ranking or summarizing B evidence.

## Existing Owner Boundaries

- **TEST-001 / #316** owns process-wide HOME isolation for configuration and CLI tests; audit the
  relevant coverage, but do not implement or transfer that scope.
- **TEST-002 / I227** is Complete / Closed for its bounded tombstone-pruning fixture performance
  change. Do not reopen it absent a newly evidenced regression.
- **TEST-003 / #717** retains the Windows current-process handle evidence and unknown-resource
  residual. **TEST-004 / #729** completed only its narrower known-resource cleanup criterion.
  Preserve both boundaries; do not interpret TEST-004 as closing #717.
- **#768** retains its socket-reset/refusal transport-contract investigation.
- **#919 / I324** retains Git configuration/discovery compatibility; **#1054** retains its
  checkpoint seal/revalidation fix and recurrence context; **I338 / #1024 / #1034** retains its
  producer deadline race and Red/Green evidence.
- Confirm each owner’s current status and any newer authorization/evidence before routing a finding.
  B records links, dispositions, and coordination only; it does not claim another owner’s Work Slice.

## Evidence Categories

For each finding or coverage gap, record the applicable evidence explicitly:

1. **Inventory evidence** — crate, test/fixture path and symbol, feature selection, target/platform
   lane, workflow/job source, and audited revision.
2. **Contract/oracle evidence** — intended invariant, reachable target stage, fixture validity,
   asserted result/reason, state or side effects, cleanup, and complementary positive/negative case.
3. **Execution evidence** — exact command, toolchain/features/target, result, and artifact or CI
   run/job link; distinguish source inspection from a test actually run.
4. **Causal CI evidence** — exact run/attempt/job/step and relevant checkout SHA, first abnormal
   event, runner/platform facts, and comparable retry inputs or explicit differences/unknowns.
5. **Native/manual evidence** — platform and feature actually exercised, reviewer’s manual trace,
   and any unavailable native confirmation. Cross-compilation or a job label alone is not native
   execution proof.
6. **Disposition evidence** — confirmed/suspected/excluded/unverified rationale, confidence,
   ranked risk, existing owner or residual destination, and proposed next diagnostic action.

Sanitize references and outputs. Do not include credentials, user/session content, or sensitive
host paths.

## Exclusions

- No source, test, fixture, script, production, or CI workflow changes; no new dependencies or test
  infrastructure.
- No timeout/retry changes, CI gate changes, ignored tests, assertion weakening, default
  serialization, or changes to security/release validation.
- No implementation, reassignment, closure, or status change for TEST-005-A, #1070, or existing
  owner scopes. The A census and #1070 closeout proceed independently.
- No TEST-005 Epic closure or authority outside B's read-only audit. The #1091 intake did not
  authorize iteration selection or activation; the subsequent #1093 proposal below does so only
  on target-branch merge and subject to its execution gate.
- No root-cause, flaky-rate, or full-coverage claim based only on static search, job counts, or
  unverified platform/feature labels.

## Dependencies / Constraints / Uncertainty

- Refresh `Cargo.toml`, feature definitions, workflow matrices, supported targets, active owner
  records, and the effective TEST-005-A report/ledger when B is claimed. PR #1090 and its
  post-window comment are candidate inputs until their evidence is available on the target branch.
- A may proceed or close independently; B does not require changing #1070 or its owner status.
- Execution gate for I343: the initial report and run ledger already on main are preliminary,
  not sufficient substitutes for the attempt-level evidence and ranked inputs proposed in #1090
  (observed head `0ba7db3209df87182b9903574abf3f7dd2e0f84f`). Before starting, the primary Codex
  agent must verify the published report, attempt evidence and fingerprints on main, record their
  exact revision, refresh owner boundaries and preserve the frozen-window/post-window distinction.
  Publication, not A's Complete state or #1070 closure, satisfies this dependency.
- Coverage and audit classifications are revision-sensitive. Record the audited revision and
  report inaccessible history, missing logs, unrun native targets, and unresolved causes instead
  of substituting assumptions.
- Any code fix, infrastructure work, CI policy proposal, or new owner scope discovered during B
  requires its own owner/claim and applicable review before implementation.

## Required Reads

- [TEST-005 Epic](TEST-005-deterministic-testing-ci-reliability.md), #1069, and the effective
  TEST-005-A owner, #1070, report, ledger, [PR #1090](https://github.com/wjhuang88/talos/pull/1090),
  and comments.
- [AGENTS.md](../../../AGENTS.md), [Testing SOP](../../sop/TESTING.md),
  [Requirement Intake](../../sop/REQUIREMENT-INTAKE.md),
  [Agent Collaboration](../../sop/AGENT-COLLABORATION.md),
  [Start Iteration](../../sop/START-ITERATION.md), and [Doc Check](../../sop/DOC-CHECK.md).
- [TEST-001](TEST-001-process-home-test-isolation.md),
  [TEST-002](TEST-002-tombstone-pruning-fixture-performance.md),
  [TEST-003](TEST-003-windows-owned-handle-evidence.md),
  [TEST-004](TEST-004-windows-known-resource-acceptance.md), the current Board and Product Backlog,
  relevant iteration/owner records, ADR-071, and applicable security/permission ADRs.
- `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, crate manifests, relevant `.github/workflows`,
  and the repository's current test/feature/platform validation configuration.

## Acceptance For Technical/Governance Work

- [ ] Every current workspace member has an auditable inventory row, with applicable features and
  native platform/CI lanes marked covered, not covered, not applicable, or unknown and cited to
  repository evidence. No unlisted crate or unsupported platform is silently counted as covered.
- [ ] The audit includes test source, integration/fixture surfaces, scripts, and CI oracles; each
  reported candidate has a manual execution-path and assertion review, contract, revision, layer,
  evidence references, confidence/disposition, and owner/residual routing.
- [ ] Review samples and all ranked/high-risk candidates establish target-stage reachability and
  meaningful assertions; broad `is_err()`/final-success checks and upstream fixture failures are
  not accepted as proof of the intended contract.
- [ ] Inventory and report distinguish source review, executed tests, native execution, and
  mutation/Red-Green evidence; unknowns, unavailable evidence, and feature/platform limits remain
  explicit. No claim of complete coverage or root cause exceeds the evidence.
- [ ] Ranked inputs from the published A evidence are dispositioned, including the post-window
  Desktop observation as a separately identified candidate; owner boundaries and A/#1070 state
  remain unchanged.
- [ ] Maintainer-reviewed report and matrix are published under `docs/reference/`; governance
  validators and applicable documentation checks pass. Any implementation follow-up has a separate
  owner, effective claim, and authorization.
- [ ] Preserve the intake's claim-first boundary: #1093 proposes the subsequent effective
  claim/iteration selection, with no execution before merge and publication of A evidence.
  Update this owner first, then backlog/Board and #1092; do not close A, #1070 or #1069 here.

## Selection Record — 2026-12-01

Registration #1091 is effective at main `ea4c8f775a85cf1bca444d0c59cf486a877edb5b`.
The [I343 selection inventory](../../iterations/I343-repository-wide-oracle-audit.md#selection-inventory-and-disposition)
records existing iterations, concurrent claims and the unused ID check. Scope, evidence rules,
ranked inputs, remediation exclusions and technical acceptance from registration are preserved.
No finding, coverage result, Completion Commit or A status change is delivered by this claim.

## State / Status Owners

This file owns B scope and status. TEST-005 is the Epic; #1092 is the Story intake Issue under
#1069. The Issue does not establish a claim or authorize implementation.
`docs/backlog/PRODUCT-BACKLOG.md` and `docs/BOARD.md` are derived views. TEST-005-A/#1070 and all
existing owner documents retain their own status and evidence.

## User-Facing Documentation

No product behavior is delivered. Publish the audit matrix/report and actionable developer-facing
testing/oracle findings; any later SOP or product documentation change is separately scoped.
