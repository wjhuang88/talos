# SEARCH-001-M2-I Offline conformance matrix

Status: In Progress

[Parent](SEARCH-001-M-provider-plugins.md) · [I451](../../iterations/I451-search-matrix.md) · [#1392](https://github.com/wjhuang88/talos/issues/1392)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | SEARCH-001-M2-I offline conformance across tools, Test Kit and WASM |
| Claimed At | 2027-01-02 |
| Source Issue | #1392 |
| Governance Claim PR | #1662 |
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

## Required reads

[Design](../../proposals/search-offline-matrix.md), [I441 evidence](../../reference/SEARCH-001-M2-G-OFFLINE.md), [I446 evidence](../../reference/SEARCH-001-M2-H-OFFLINE.md), [ADR-157](../../decisions/157-search-provider-boundary.md), [driver](../../../tests/fixtures/search-contract/adapter/corpus.rs) and [bridge](../../../crates/talos-plugin/src/wasm/search_bridge.rs).
