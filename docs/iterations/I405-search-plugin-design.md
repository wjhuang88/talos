# I405 Evaluate the Search provider boundary

[SEARCH-001-M1](../backlog/active/SEARCH-001-M1-search-plugin-design.md) / [#1392](https://github.com/wjhuang88/talos/issues/1392). One offline design review under SEARCH-001-M.

Status: Active

Claim and activation take effect together only when the finalized governance PR reaches main.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | SEARCH-001-M1 review the offline Search provider contract and migration options |
| Claimed At | 2026-12-21 |
| Source Issue | #1392 |
| Governance Claim PR | #1446 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Sole maintainer decision pending on #1446. Require exact-head CI, independent technical, API and security review, explicit approval and a final ownership and head check before merge. |
| Implementation PR | Not started |
| Last Updated | 2026-12-21 |
| Handoff / Release Condition | Record the reviewed proposal or a reason to stop. Keep runtime and provider admission unchanged. Assign further work separately. |

## Inventory and dependencies

At [287fde69](https://github.com/wjhuang88/talos/commit/287fde6970686a4eeb80f052f7631abde9c69bc9) the 396 numbered iterations retain I164 paused and I249 deferred. Retain I277, I302 and I318 in Review for manual evidence. I324 retains its blocked Git decision. Preserve active I334 for SDK integration, I340 for inference authorization, I359, I360 and I362 for Computer, I363 for legacy Git and I404 for store locks. No separate Blocked header. The three open host PRs cover SDK, inference and locks. The [plugin repository](https://github.com/wjhuang88/talos-plugins/commit/5cb96f91d93e603fd84ef476d44d6262049ab121) had no open PR. No competing Search design claim found. [#1393](https://github.com/wjhuang88/talos/pull/1393) registered the parent. Shared delivery can progress independently.

## Work and validation

After activation, verify the inventory, map the existing code, then complete the [acceptance matrix](../backlog/active/SEARCH-001-M1-search-plugin-design.md#scope-and-acceptance) in a separate proposal PR. Check each source link at its pinned revision and replay the request examples on paper against the cited authority checks. Distinguish expected behavior from measured results. Run both governance validators, remote issue reconciliation and exact-head CI. Obtain independent review before recommending any next slice.

Update the owner, indexes, Board and #1392 with the decision and evidence. Identify any future operator and plugin author documentation changes in the proposal. User behavior stays unchanged. If evidence conflicts, withdraw the recommendation, retain the current routes and document the blocker. No production rollback is needed.
