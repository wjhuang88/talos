# TEST-005-C: Deterministic Test Contracts and Review Criteria

**Status**: Refinement
**Type**: Governance Story
**Parent Epic**: [TEST-005 / #1069](TEST-005-deterministic-testing-ci-reliability.md)

| Field | Value |
|---|---|
| Story ID | TEST-005-C |
| Priority | P1 (proposed; scheduling not selected) |
| Source Issue | [#1097](https://github.com/wjhuang88/talos/issues/1097) |
| Selected Iteration | None |
| Evidence inputs | Published TEST-005-A census from #1070; TEST-005-B audit scope and findings from #1092 when available |

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Unclaimed |
| Responsible Actor | Not assigned |
| Executing Agent | Not assigned |
| Work Slice | None — available for a separate effective claim |
| Claimed At | Not applicable |
| Source Issue | #1097 |
| Governance Claim PR | Not applicable |
| Authorization Mode | Not applicable |
| Authorization Evidence | Not applicable |
| Implementation PR | None |
| Last Updated | 2026-12-01 |
| Handoff / Release Condition | Refine the documentation scope from A evidence and B audit findings; implementation starts only after a separate effective claim and iteration selection. |

## Identity / Goal / Value

Give Talos maintainers and test authors a reviewable, evidence-based definition of deterministic
test contracts. This Story is registered for refinement only; this registration does not change the
testing SOP or authorize implementation.

## Scope

The future, separately claimed deliverable is to update `docs/sop/TESTING.md` and the applicable
test-review criteria to define:

- L1–L4 responsibilities and the evidence expected at each layer.
- Controlled clocks and explicit time advancement, causal ordering and synchronization, and
  isolation of fixtures and process/environment state.
- Negative-test oracles that prove the target stage is reachable and assert the intended typed
  rejection, relevant state/effects, and cleanup rather than accepting an unrelated earlier error.
- Diagnostic evidence and redaction boundaries, exception documentation, and review routing.
- The distinction between Tokio's `current_thread` runtime flavor and an actual timeout or watchdog.
- Existing CI, security, permission fail-closed, cross-platform, and release gates that remain
  unchanged absent separately authorized work.

Use the published A census as historical failure and evidence-taxonomy input. Use B's audit scope
and, when available, its reviewed findings to refine the contracts; #1092 is currently a separate
claimed audit, not a completed source of findings. Do not treat occurrence counts, suspected cases,
or unknown causes as established defects.

### Registered evidence inputs

- **A / #1070**: The census and attempt evidence were published through [#1090](https://github.com/wjhuang88/talos/pull/1090), with owner Completion Commit `972137e5cb0aa4bb8ae98562c0fb233286863cce`. The report reconciles 1,179 runs and 1,255 attempts; eight failed attempts had no job evidence, and strict same-input rerun discordance is undefined because input equivalence was not established. Use its taxonomy and ranked oracle candidates as evidence, not as a blanket flaky-test rate or proven root-cause list.
- **B / #1092**: The registered B owner and I343 define a manual audit of test contracts, preconditions, assertion reachability, effects, and crate/feature/platform coverage. B is separately claimed and its findings are pending; its plan and candidate list are refinement inputs, not verified audit results. Incorporate published findings and confidence limits when available.

## Exclusions

- No edit to `docs/sop/TESTING.md`, review checklists, code, tests, fixtures, CI workflows, or
  dependencies in this governance-only registration.
- No timeout, retry, gate, assertion, or test-layer policy change before a separate effective
  claim; no default serialization or broad tolerance of failures.
- No implementation, closure, reassignment, or status change for TEST-005-A / #1070,
  TEST-005-B / #1092, or existing product/test owners.
- No completion or closure of Epic #1069, and no new iteration selection or claim in this Story.

## Dependencies, Constraints, and Uncertainty

- A's census and attempt-level evidence were published through #1090; TEST-005-A / #1070 was
  independently closed after its owner-first closeout merged via #1094. A closure is not a
  substitute for reviewing the evidence.
- B / #1092 remains an independent read-only audit under I343. Its audit findings are not yet
  available as C evidence; refresh its owner and published results before implementing C. C does
  not close, alter, or take ownership of B.
- This owner remains Refinement / Unclaimed with no selected iteration. Any SOP or review-criteria
  implementation requires a new effective claim on the target branch and a separately selected
  iteration.
- Existing safety and release gates remain binding. If refinement identifies a proposed gate
  change, route it as separately authorized scope rather than embedding it in this Story.

## Required Reads

- [TEST-005 Epic](TEST-005-deterministic-testing-ci-reliability.md), #1069.
- [TEST-005-A owner](TEST-005-A-ci-failure-census.md), #1070, published
  [census report](../../reference/TEST-005-A-ci-failure-census.md), attempt evidence, and
  [#1090](https://github.com/wjhuang88/talos/pull/1090).
- [TEST-005-B owner](TEST-005-B-repository-wide-oracle-audit.md), #1092, and [I343](../../iterations/I343-repository-wide-oracle-audit.md);
  treat planned or suspected findings as unverified until the audit publishes evidence.
- [AGENTS.md](../../../AGENTS.md), [Testing SOP](../../sop/TESTING.md),
  [Requirement Intake](../../sop/REQUIREMENT-INTAKE.md),
  [Agent Collaboration](../../sop/AGENT-COLLABORATION.md), [Board](../../BOARD.md), and
  [Product Backlog](../PRODUCT-BACKLOG.md).

## Acceptance For This Governance Registration

- [ ] This owner records TEST-005-C / #1097 as Refinement / Unclaimed, with bounded scope,
  evidence inputs, future acceptance, explicit limits, and no active claim or iteration.
- [ ] The Epic, Product Backlog, Board, and rolling open Issue register link to this owner and
  consistently show the registration as Refinement / Unclaimed.
- [ ] A and B remain independently owned; no A/B closeout or implementation state is changed by
  this registration.
- [ ] Project governance and Collaboration Claim validators pass, and the documentation diff is
  reviewed for scope and consistency.

## Acceptance For Future C Implementation

- [ ] `docs/sop/TESTING.md` and its test-review criteria define the L1–L4 contracts and
  deterministic practices above, with evidence traceable to A and completed B findings.
- [ ] The SOP distinguishes `current_thread` scheduling from timeout/watchdog behavior and states
  when real elapsed-time/SLA checks remain appropriate.
- [ ] Negative-test criteria require a reachable target behavior and precise outcome/state/effect
  checks; diagnostic criteria preserve useful sanitized failure evidence.
- [ ] Exceptions have rationale, owner, evidence, and review routing; existing CI/security/release
  gates remain intact unless separately authorized.
- [ ] The claimed implementation passes applicable documentation and governance validation; no
  product behavior is claimed.

## State / Status Owners

This file owns C scope and status. #1097 is the intake Issue under #1069. The TEST-005 Epic,
Product Backlog, Board, and rolling Issue register mirror this owner. A/#1070, B/#1092, and their
iteration owners retain their own status and evidence.

## User-Facing Documentation

Future C implementation updates the developer-facing [Testing SOP](../../sop/TESTING.md), including
its test-review criteria. This registration makes no documentation policy change.
