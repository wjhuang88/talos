# SEARCH-001-M2-G Offline parser adapter

Status: In Progress

[Parent](SEARCH-001-M-provider-plugins.md) · [I441](../../iterations/I441-search-parser-adapter.md) · [#1392](https://github.com/wjhuang88/talos/issues/1392)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | SEARCH-001-M2-G private offline parser adapter design and conformance |
| Claimed At | 2026-12-30 |
| Source Issue | #1392 |
| Governance Claim PR | #1606 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | On 2026-12-30 the maintainer authorized design, claim proposal and independent review only. Merge and implementation require separate authorization. |
| Implementation PR | Not started |
| Last Updated | 2026-12-30 |
| Handoff / Release Condition | Record both consumers' results, mismatches and remaining integration gaps, or release with a blocker. Live delegation stays NO-GO. |

Activation only on merge of [#1606](https://github.com/wjhuang88/talos/pull/1606). No implementation before activation and authorization.

## Acceptance

- Two test consumers exercise one private adapter against all 39 frozen I414 cases. Preserve independent expected values and the old model. Demonstrate a negative control that fails when correlation or admission is broken.
- Verify negotiated frames, exact typed outcomes, denied calls, per-invocation reservations, single-use IDs and post-call invalidation. Distinguish rejected operation tags from actual external effects.
- Synthetic bytes only. No production dispatch, public ABI, package changes, CI edits, network, syscall auditing, provider assignment or M3. M2, #1392 and #624 remain open.

## Required reads

[Design](../../proposals/search-offline-parser-adapter.md), [ADR-157](../../decisions/157-search-provider-boundary.md), [host applicability](../../reference/SEARCH-001-M2-F-OFFLINE.md), [I414 model](../../../tests/fixtures/search-contract/model.rs) and [vectors](../../../tests/fixtures/search-contract/cases.txt).
