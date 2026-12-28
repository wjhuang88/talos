# SEARCH-001-M2-E Offline proxy budget parity

Status: In Progress

[Parent](SEARCH-001-M-provider-plugins.md) · [I428](../../iterations/I428-search-proxy-budget.md) · [#1392](https://github.com/wjhuang88/talos/issues/1392)

Activation requires merge of #1562. This test-only slice protects the host attempt limit across route changes.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | SEARCH-001-M2-E offline proxy budget regression tests and evidence |
| Claimed At | 2026-12-28 |
| Source Issue | #1392 |
| Governance Claim PR | #1562 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | On 2026-12-28 the maintainer authorized independent review, governance merge and offline development conditional on passing review, CI and final branch checks. Implementation merge requires separate authorization. |
| Implementation PR | Not started |
| Last Updated | 2026-12-28 |
| Handoff / Release Condition | Record reproducible offline results and evidence limits, or document the blocker and successor scope. Keep live delegation NO-GO. |

Ownership and activation take effect only on merge of [#1562](https://github.com/wjhuang88/talos/pull/1562) to main. No implementation before merge.

## Required reads

- [I423 evidence](../../reference/SEARCH-001-M2-D-OFFLINE.md) and ADR-157
- [Transport reservation](../../../crates/talos-tools/src/search_backend/transport.rs) and [dispatch model](../../../crates/talos-tools/tests/i423_search_dispatch.rs)

## Acceptance

- Verify a direct request costs one and a proxied HTTPS request reserves two units for CONNECT and send together. A single remaining unit must reject a proxy route before DNS without partial debit. That unit remains available for a direct attempt.
- Exercise the production reservation through an offline fixture. Demonstrate that changing the production proxy cost to one breaks the regression. Keep the mutation out of the PR.
- Cover exact exhaustion, retries and redirects switching routes under one counter and absolute deadline. Preserve authorization checks. An interruption after reservation cannot refund units.
- Record synthetic interruption separately. The compound reqwest operation offers no evidence of revocation between CONNECT and send.

No production behavior, API, dependencies, CI, syscall auditing, real traffic, provider activation, Auto changes or M3. M2, #1392 and #624 remain open. Live delegation stays NO-GO.
