# I451 Offline Search conformance matrix

> Document status: Planned
> Published plan date: 2027-01-02
> Planned objective: Compare all frozen Search outcomes across three test paths.
> Baseline rule: Preserve this objective. Different work requires a new iteration.
> MVP deliverable: Offline tests and a sanitized per-case evidence matrix.

[SEARCH-001-M2-I](../backlog/active/SEARCH-001-M2-I-offline-matrix.md) · [#1392](https://github.com/wjhuang88/talos/issues/1392)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Unclaimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | SEARCH-001-M2-I offline conformance across tools, Test Kit and WASM |
| Claimed At | 2027-01-02 |
| Source Issue | #1392 |
| Governance Claim PR | Pending |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | On 2027-01-02 the maintainer authorized design, claim proposal and independent review. Activation, merge and implementation require separate authorization. |
| Implementation PR | Not started |
| Last Updated | 2027-01-02 |
| Handoff / Release Condition | Record the 39-case comparison and gaps or release with a documented blocker. Keep live delegation NO-GO. |

Claim and activation take effect only on governance merge. No implementation before activation and authorization.

## Acceptance

- Preserve the frozen inventory. Check all 39 outcomes in each consumer, including 14 preflight denials, 25 actual WASM entries in the bridge and five blocked follow-ups.
- Verify exact frames, row boundaries, raw failure stages, reservations and rejected operations. Require mutation controls and clean reruns.
- Test-only scope. No production, live traffic, CI, dependency or public API changes. No M2 closure or M3 activation.

## Selection and dependencies

I446 closed in #1654. At talos e981c5a0 and talos-plugins 78272eb9 no competing Search PR was identified. Retain I164 and I404 pauses, I249 deferral, I277/I302/I318 and I450 review, I324 block and other published plans. Leave I363, I447 and CI-001 with their owners. This isolated test proposal requires separate approval for parallel activation. Recheck effective claims, shared indexes and both repositories before merge.

## Execution after authorization

Read the [owner references](../backlog/active/SEARCH-001-M2-I-offline-matrix.md#required-reads). Establish baseline counts, implement the private test comparison, run [verification](../proposals/search-offline-matrix.md#verification-and-rollback) and publish bounded evidence for independent technical, API and security review and exact-head CI. M2, #1392 and #624 stay open.
