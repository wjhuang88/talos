# TEST-005-C: Deterministic Test Contracts and Review Criteria

**Status**: Complete / Closed on closeout publication
**Type**: Governance Story
**Parent Epic**: [TEST-005 / #1069](TEST-005-deterministic-testing-ci-reliability.md)

| Field | Value |
|---|---|
| Story ID | TEST-005-C |
| Priority | P1 (I344) |
| Source Issue | [#1097](https://github.com/wjhuang88/talos/issues/1097) |
| Selected Iteration | [I344](../../iterations/I344-deterministic-test-contracts.md) |
| Evidence inputs | Published TEST-005-A census from #1070; TEST-005-B findings published in #1096 (5138771c) |

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex |
| Work Slice | TEST-005-C / #1097 deterministic testing SOP and review criteria |
| Claimed At | 2026-12-01 |
| Source Issue | #1097 |
| Governance Claim PR | #1100 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Maintainer requested completion of #1069 and authorized related merges after review and CI. |
| Implementation PR | #1101 |
| Last Updated | 2026-12-01 |
| Handoff / Release Condition | Effective on #1100 merge. Publish reviewed SOP and trace its criteria to A and B. |

## Identity / Goal / Value

Give Talos maintainers and test authors a reviewable, evidence-based definition of deterministic
test contracts. #1098 registered this Story. Publication of #1100 activates I344 for the testing SOP and review criteria.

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

Use the published A census as historical failure and evidence-taxonomy input. Use the reviewed B findings published in #1096 to refine the contracts. Do not treat occurrence counts, suspected cases,
or unknown causes as established defects.

### Registered evidence inputs

- **A / #1070**: The census and attempt evidence were published through [#1090](https://github.com/wjhuang88/talos/pull/1090), with owner Completion Commit `972137e5cb0aa4bb8ae98562c0fb233286863cce`. The report reconciles 1,179 runs and 1,255 attempts; eight failed attempts had no job evidence, and strict same-input rerun discordance is undefined because input equivalence was not established. Use its taxonomy and ranked oracle candidates as evidence, not as a blanket flaky-test rate or proven root-cause list.
- **B / #1092**: The registered B owner and I343 define a manual audit of test contracts, preconditions, assertion reachability, effects, and crate/feature/platform coverage. Use the [audit report](../../reference/TEST-005-B-workspace-oracle-inventory.md) and [platform matrix](../../reference/TEST-005-B-platform-coverage.md) published at 5138771c with their stated confidence limits.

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
- B / #1092 remains an independent read-only audit under I343. Its audit evidence is published in #1096. Governance closeout of #1092 is independent. C does
  not close, alter, or take ownership of B.
- The initial registration was Refinement / Unclaimed. #1100 selects I344 on merge. Publication of this claim satisfies the execution prerequisite.
- Existing safety and release gates remain binding. If refinement identifies a proposed gate
  change, route it as separately authorized scope rather than embedding it in this Story.

## Required Reads

- [TEST-005 Epic](TEST-005-deterministic-testing-ci-reliability.md), #1069.
- [TEST-005-A owner](TEST-005-A-ci-failure-census.md), #1070, published
  [census report](../../reference/TEST-005-A-ci-failure-census.md), attempt evidence, and
  [#1090](https://github.com/wjhuang88/talos/pull/1090).
- [TEST-005-B owner](TEST-005-B-repository-wide-oracle-audit.md), #1092, and [I343](../../iterations/I343-repository-wide-oracle-audit.md);
  retain the confidence classifications of the published audit.
- [AGENTS.md](../../../AGENTS.md), [Testing SOP](../../sop/TESTING.md),
  [Requirement Intake](../../sop/REQUIREMENT-INTAKE.md),
  [Agent Collaboration](../../sop/AGENT-COLLABORATION.md), [Board](../../BOARD.md), and
  [Product Backlog](../PRODUCT-BACKLOG.md).

## Historical registration acceptance (#1098, merged)

- [x] This owner records TEST-005-C / #1097 as Refinement / Unclaimed, with bounded scope,
  evidence inputs, future acceptance, explicit limits, and no active claim or iteration.
- [x] The Epic, Product Backlog, Board, and rolling open Issue register link to this owner and
  consistently show the registration as Refinement / Unclaimed.
- [x] A and B remain independently owned; no A/B closeout or implementation state is changed by
  this registration.
- [x] Project governance and Collaboration Claim validators pass, and the documentation diff is
  reviewed for scope and consistency.

## Acceptance For I344 Implementation

- [x] `docs/sop/TESTING.md` and its test-review criteria define the L1–L4 contracts and
  deterministic practices above, with evidence traceable to A and completed B findings.
- [x] The SOP distinguishes `current_thread` scheduling from timeout/watchdog behavior and states
  when real elapsed-time/SLA checks remain appropriate.
- [x] Negative-test criteria require a reachable target behavior and precise outcome/state/effect
  checks; diagnostic criteria preserve useful sanitized failure evidence.
- [x] Exceptions have rationale, owner, evidence, and review routing; existing CI/security/release
  gates remain intact unless separately authorized.
- [x] The claimed implementation passes applicable documentation and governance validation; no
  product behavior is claimed.

## State / Status Owners

This file owns C scope and status. #1097 is the intake Issue under #1069. The TEST-005 Epic,
Product Backlog, Board, and rolling Issue register mirror this owner. A/#1070, B/#1092, and their
iteration owners retain their own status and evidence.

## User-Facing Documentation

Future C implementation updates the developer-facing [Testing SOP](../../sop/TESTING.md), including
its test-review criteria. This registration makes no documentation policy change.

## Completion evidence

Completion Commit: `b79880e06fbcdf897ba0c4f0d3bd125988483629`

[#1101](https://github.com/wjhuang88/talos/pull/1101) published the [testing SOP](../../sop/TESTING.md) after independent review of a74d8c79 and successful applicable CI. The SOP specifies L1–L4 contracts, watchdog behavior, isolation, negative cases and diagnostic routing. The open Epic retains infrastructure, remediation and qualification work.
