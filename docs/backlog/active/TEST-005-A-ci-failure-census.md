# TEST-005-A: CI Failure Census and Evidence Taxonomy

**Status**: Active / Claimed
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
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex |
| Work Slice | TEST-005-A 30-day CI failure census and evidence taxonomy |
| Claimed At | 2026-12-01 |
| Source Issue | #1070 |
| Governance Claim PR | #1087 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Maintainer requested start of the TEST-005 testing optimization series. Scope is limited to the read-only census before implementation changes. |
| Implementation PR | Not started |
| Last Updated | 2026-12-01 |
| Handoff / Release Condition | Effective claim, then produce the versioned sanitized census and report. |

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

- [ ] Window, enumeration/pagination, exclusions, missing records and denominator definitions are reproducible; every in-scope failed attempt is reconciled or explicitly unavailable, historical E1–E7 linked with distinct scope.
- [ ] Ledger distinguishes first causal failures from aggregates and expected panics; samples verify classification against actual logs; comparisons use exact relevant checkout/head, input and environment facts or mark differences unknown.
- [ ] Baseline metrics include denominators and missing data; each unresolved failure has proposed/confirmed owner and next diagnostic action, or explicitly unowned residual requiring maintainer decision.
- [ ] Reviewed report and procedure are committed as actual audit evidence; prioritized B inputs and known-owner coordination recorded; governance validators and applicable exact-head CI/review pass.
- [ ] Close A only after actual evidence commit and owner-first status sync; #1069 stays open. No product delivery claim.

## State / Status Owners

This file owns Story status; #1070 is evidence/coordination; TEST-005 is Epic; backlog, Board and rolling Issue register mirror. Implementation/iteration details follow an effective claim. Existing product-specific findings stay under their original owners.

## User-Facing Documentation

None — infrastructure research only. Publish developer-facing evidence report, collection method and residuals.
