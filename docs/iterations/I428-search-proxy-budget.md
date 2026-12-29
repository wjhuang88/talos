# I428 Offline Search proxy budget parity

> Document status: Complete
> Published plan date: 2026-12-28
> Planned objective: Align simulated attempt accounting with production reservation semantics.
> Baseline rule: Preserve this objective. Different work requires a new iteration.
> MVP deliverable: Offline Rust regressions for direct and proxied attempt costs.

[SEARCH-001-M2-E](../backlog/active/SEARCH-001-M2-E-proxy-budget.md) · [#1392](https://github.com/wjhuang88/talos/issues/1392)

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

## Selection and dependencies

At talos 731b9f46, I423 closed via #1554. Its model charges one unit even for proxy routes. Production reserves two. This new objective preserves the closed I423 baseline. Keep I164 and I404 paused, I249 deferred, I277/I302/I318 in review and I324 blocked. Leave I363, I422, I424, I425 (#1556 merged), I426, I427 and WEB-002 with their owners. Other published plans retain their ordering. No overlapping open Search PR in talos or talos-plugins (b81af3db). Recheck ownership and shared indexes before merge.

## Execution after activation

1. Follow the [required reads](../backlog/active/SEARCH-001-M2-E-proxy-budget.md#required-reads). Map each reservation to the actual route and the invocation-wide counter.
2. Exercise the production path with a failing injected resolver before any socket operation. Stop and record the limitation if isolation requires production changes. Update the I423 simulator and expected traces in the same slice.
3. Run `cargo test --locked --offline -p talos-tools --test i423_search_dispatch` and the focused production regression. Replay I414 host and Kit tests. Record commands, results and gaps. Require independent technical, API and security review, CI and final branch verification.

No user-facing change. Roll back only the test and evidence delta through review. Live delegation remains NO-GO.

## Offline acceptance on 2026-12-29

Completion Commit: `2bf91603d5ff8f3c4fee39d5c01389b8097a7b55`

[Implementation #1573](https://github.com/wjhuang88/talos/pull/1573) merged after independent technical, API and security review and [CI #6396](https://github.com/wjhuang88/talos/actions/runs/52333539898) on `a7dce04506ba53d273bdc87e07ebd1b0c19651e0`. All 12 executed jobs passed. The focused offline harness passed 24 tests. Charging one unit for a proxy in a temporary copy failed the new assertion, and restoring two passed.

The [offline replay](../reference/SEARCH-001-M2-D-OFFLINE.md) shows that a rejected proxy retry preserves the last direct unit without calling DNS. Simulated interruption cannot establish revocation inside reqwest. Only I428 / M2-E closes. M2, #1392 and #624 remain open. Live delegation remains NO-GO.
