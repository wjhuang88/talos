# TEST-005-A: CI Failure Census and Evidence Taxonomy

**Status**: Complete / Closed
Completion Commit: `972137e5cb0aa4bb8ae98562c0fb233286863cce`
**Type**: Governance / Research Story
**Parent Epic**: [TEST-005 / #1069](TEST-005-deterministic-testing-ci-reliability.md)

| Field | Value |
|---|---|
| Story ID | TEST-005-A |
| Priority | P1 (proposed; scheduling not selected) |
| Source Issue | [#1070](https://github.com/wjhuang88/talos/issues/1070) |
| Selected Iteration | [I342](../../iterations/I342-ci-failure-census.md), effective on merge of #1087 |
| Depends On | GitHub Actions history and available logs/artifacts; parent evidence and existing owner inventory |

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex |
| Work Slice | TEST-005-A 30-day CI failure census and evidence taxonomy |
| Claimed At | 2026-12-01 |
| Source Issue | #1070 |
| Governance Claim PR | #1087 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Maintainer requested start of the TEST-005 testing optimization series. Scope is limited to the read-only census before implementation changes. |
| Implementation PR | #1090 |
| Last Updated | 2026-12-01 |
| Handoff / Release Condition | Census published on `main` via #1090; audit follow-up belongs to TEST-005-B / #1092 (I343). |

## Identity / Goal / Value

Provide maintainers with a reproducible, sanitized baseline of CI failures and nondeterministic outcomes before selecting remediation. Read-only audit, not a runtime/CI implementation.

## Scope

- Freeze a 30-day UTC window at execution start, enumerate main and PR workflow runs and attempts, applicable jobs, steps, exact checkout/head SHA, runner OS/image, pinned toolchain, feature flags, and test names; record collection method and pagination coverage. Include historical E1–E7 from parent even if outside the window, separately labeled.
- Collect first causal anomaly and typed failure reason, test or fixture, run/attempt/job/step links, seed/parallelism when known, comparable same-SHA and same-input retries, owner, disposition, evidence confidence. Do not count expected injected panics or downstream aggregate failures twice.
- Classify deterministic compile/format, remote governance drift, infrastructure/availability, test oracle/environment, confirmed product defect, unknown; separate environment hypotheses from verified causes. Distinguish changed checkout/merge SHA and external state from genuine comparable reruns.
- Baseline first-attempt success, same-SHA discordance, per-platform/level classification, recurrence, unresolved counts/age with explicit denominators and missing data; record cancelled/skipped/non-applicable separately. Preserve original failures even when later attempts pass.
- Produce a repository-versioned sanitized ledger and report under docs/reference (paths chosen in iteration), a reproducible collection procedure and ranked inputs for TEST-005-B. Coordinate #316, #717, #768, #919, #1054 and I338 without claiming existing scope.

## Exclusions

No source/test changes, timeout/retry or CI gate changes, new test infrastructure, new production behavior, live fault injection, or root-cause declarations without evidence. Do not collect secrets, user content or sensitive host paths. No reopening completed scopes or replacing their owners. No implementation authority or iteration selection in this intake.

## Dependencies / Constraints / Uncertainty

Read parent and evidence, existing ownership and open PRs; verify actual CI APIs include all attempts, not only latest jobs. If historical attempts/logs are unavailable, record exact missing coverage and reason; do not substitute current attempt or invent denominators. Need effective claim and bounded iteration before executing this Story. ADR-071 scope-aware remote gates and existing testing/security constraints remain unchanged. Read-only evidence access is sufficient for audit; any new collection tooling needs separate scope review.

## Required Reads

- [TEST-005 parent](TEST-005-deterministic-testing-ci-reliability.md), #1069, #1070, linked raw CI logs and PRs.
- [AGENTS.md](../../../AGENTS.md), [Testing SOP](../../sop/TESTING.md), [Requirement Intake](../../sop/REQUIREMENT-INTAKE.md), [Agent Collaboration](../../sop/AGENT-COLLABORATION.md), [Start Iteration](../../sop/START-ITERATION.md), [Doc Check](../../sop/DOC-CHECK.md).
- [TEST-001](TEST-001-process-home-test-isolation.md), [TEST-003](TEST-003-windows-owned-handle-evidence.md), [Board](../../BOARD.md), [Product Backlog](../PRODUCT-BACKLOG.md), [iteration index](../../iterations/README.md), current effective owners and ADR-071; Cargo.toml, Cargo.lock, rust-toolchain.toml, workflow files and release preflight/classifier scripts.

## Acceptance For Technical/Governance Work

- [x] Window, enumeration/pagination, exclusions, missing records and denominator definitions are reproducible; every in-scope failed attempt is reconciled or explicitly unavailable, historical E1–E7 linked with distinct scope.
- [x] Ledger distinguishes first causal failures from aggregates and expected panics; samples verify classification against actual logs; comparisons use exact relevant checkout/head, input and environment facts or mark differences unknown.
- [x] Baseline metrics include denominators and missing data; unresolved failures retain owner dispositions or are recorded as residuals.
- [x] Reviewed report and procedure are committed as audit evidence; prioritized B inputs and known-owner coordination are recorded; governance validation and exact-head CI/review passed.
- [x] Record A completion against merged evidence and synchronize owner-first; no product delivery claim. Reconcile #1070 only after this closeout reaches `main`; #1069 stays open.

## Completion Evidence — 2026-12-01

[PR #1090](https://github.com/wjhuang88/talos/pull/1090) merged to `main` at the Completion
Commit above. Independent review approved the exact evidence head
`0ba7db3209df87182b9903574abf3f7dd2e0f84f`.
[CI #4862, attempt 2](https://github.com/wjhuang88/talos/actions/runs/46601089209/attempts/2)
completed successfully on that head (12/12 checks).

The [report and collection procedure](../../reference/TEST-005-A-ci-failure-census.md),
[run ledger](../../reference/TEST-005-A-ci-run-ledger-2026-12-01.md),
[attempt evidence](../../reference/TEST-005-A-attempt-evidence.tsv), and
[fingerprints](../../reference/TEST-005-A-failure-fingerprints.tsv) reconcile the frozen census:
1,179 runs and 1,255 attempts. Of 255 failed attempts, 247 exposed failed jobs and eight
returned zero jobs; those eight remain an explicit evidence gap. All 622 failure-conclusion
job rows have matching fingerprints. Strict same-input discordance is undefined, not zero:
none of the 67 same-head groups has fully verified input equivalence.

### Post-window observations — separate from the frozen census

The original failures from CI #4862 attempt 1 remain evidence, even though attempt 2 passed:

- [macOS Desktop](https://github.com/wjhuang88/talos/actions/runs/46601089209/job/142483839017):
  `running_shell_shutdown_waits_for_descendant_cleanup` reported incomplete runtime shutdown
  before checking process state. Neither a process leak nor a defective deadline was established.
- [Windows workspace](https://github.com/wjhuang88/talos/actions/runs/46601089209/job/142483839031):
  `append_cannot_exceed_physical_limit_when_logical_records_still_fit` got
  `fork inheritance receipt unavailable` instead of the expected physical byte-bound error.
  The transcript digest assertion was not reached; the receipt-validation cause remains unverified.

Route these observations to [TEST-005-B / #1092](TEST-005-B-repository-wide-oracle-audit.md)
in [I343](../../iterations/I343-repository-wide-oracle-audit.md) for audit triage, without
reassigning existing product owners. B and the Epic remain open.

## State / Status Owners

This file owns Story status; #1070 is evidence/coordination; TEST-005 is Epic; backlog, Board and rolling Issue register mirror. Implementation/iteration details follow an effective claim. Existing product-specific findings stay under their original owners.

## User-Facing Documentation

None — infrastructure research only. Publish developer-facing evidence report, collection method and residuals.
