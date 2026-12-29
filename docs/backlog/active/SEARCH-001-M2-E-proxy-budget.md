# SEARCH-001-M2-E Offline proxy budget parity

Status: Complete

[Parent](SEARCH-001-M-provider-plugins.md) · [I428](../../iterations/I428-search-proxy-budget.md) · [#1392](https://github.com/wjhuang88/talos/issues/1392)

This test-only slice protects the host attempt limit across route changes.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | SEARCH-001-M2-E offline proxy budget regression tests and evidence |
| Claimed At | 2026-12-28 |
| Source Issue | #1392 |
| Governance Claim PR | #1562 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | On 2026-12-28 the maintainer authorized independent review, governance merge and offline development conditional on passing review, CI and final branch checks. The maintainer separately authorized #1573 and I428 closeout on 2026-12-29. |
| Implementation PR | #1573 |
| Last Updated | 2026-12-29 |
| Handoff / Release Condition | Record reproducible offline results and evidence limits, or document the blocker and successor scope. Keep live delegation NO-GO. |

Claim #1562 activated I428 at `a2033645`.

## Required reads

- [I423 evidence](../../reference/SEARCH-001-M2-D-OFFLINE.md) and ADR-157
- [Transport reservation](../../../crates/talos-tools/src/search_backend/transport.rs) and [dispatch model](../../../crates/talos-tools/tests/i423_search_dispatch.rs)

## Acceptance

- Verify a direct request costs one and a proxied HTTPS request reserves two units for CONNECT and send together. A single remaining unit must reject a proxy route before DNS without partial debit. That unit remains available for a direct attempt.
- Exercise the production reservation through an offline fixture. Demonstrate that changing the production proxy cost to one breaks the regression. Keep the mutation out of the PR.
- Cover exact exhaustion, retries and redirects switching routes under one counter and absolute deadline. Preserve authorization checks. An interruption after reservation cannot refund units.
- Record synthetic interruption separately. The compound reqwest operation offers no evidence of revocation between CONNECT and send.

No production behavior, API, dependencies, CI, syscall auditing, real traffic, provider activation, Auto changes or M3. M2, #1392 and #624 remain open. Live delegation stays NO-GO.

## Offline acceptance on 2026-12-29

Completion Commit: `2bf91603d5ff8f3c4fee39d5c01389b8097a7b55`

[Implementation #1573](https://github.com/wjhuang88/talos/pull/1573) merged after independent technical, API and security review and [CI #6396](https://github.com/wjhuang88/talos/actions/runs/52333539898) on `a7dce04506ba53d273bdc87e07ebd1b0c19651e0`. All 12 executed jobs passed. The focused offline harness passed 24 tests. Charging one unit for a proxy in a temporary copy failed the new assertion, and restoring two passed.

The [offline replay](../../reference/SEARCH-001-M2-D-OFFLINE.md) shows that a rejected proxy retry preserves the last direct unit without calling DNS. Simulated interruption cannot establish revocation inside reqwest. Only I428 / M2-E closes. M2, #1392 and #624 remain open. Live delegation remains NO-GO.
