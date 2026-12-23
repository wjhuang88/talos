# I405 Evaluate the Search provider boundary

[SEARCH-001-M1](../backlog/active/SEARCH-001-M1-search-plugin-design.md) / [#1392](https://github.com/wjhuang88/talos/issues/1392). One offline design review under SEARCH-001-M.

Status: Review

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
| Authorization Evidence | The sole maintainer has no second merge approver. The [#1446 decision](https://github.com/wjhuang88/talos/pull/1446) conditionally authorized concurrent I405 activation and single-maintainer merge for 7d509e32 only. Any changed head requires renewed authorization recorded there. Check independent technical, API and security review, CI, feedback and final ownership and head separately. |
| Implementation PR | Not started |
| Last Updated | 2026-12-23 |
| Handoff / Release Condition | Record the reviewed proposal or a reason to stop. Keep runtime and provider admission unchanged. Assign further work separately. |

## Inventory and dependencies

At [287fde69](https://github.com/wjhuang88/talos/commit/287fde6970686a4eeb80f052f7631abde9c69bc9) the 396 numbered iterations retain I164 paused and I249 deferred. Retain I277, I302 and I318 in Review for manual evidence. I324 retains its blocked Git decision. Preserve active I334 for SDK integration, I340 for inference authorization, I359, I360 and I362 for Computer, I363 for legacy Git and I404 for store locks. No separate Blocked header. The three open host PRs cover SDK, inference and locks. The [plugin repository](https://github.com/wjhuang88/talos-plugins/commit/5cb96f91d93e603fd84ef476d44d6262049ab121) had no open PR. No competing Search design claim found. [#1393](https://github.com/wjhuang88/talos/pull/1393) registered the parent. Shared delivery can progress independently.

## Concurrent activation decision

At [f0fd1fd5](https://github.com/wjhuang88/talos/commit/f0fd1fd558a40d90edd90353f80d148c1d75c35f), [#1448](https://github.com/wjhuang88/talos/pull/1448) paused I404 under #1447 and activated I406 for direct language delivery. [#1381](https://github.com/wjhuang88/talos/pull/1381) merged and #1449 tracks I334 evidence. Recheck dispositions at merge. Keep I164 and I404 paused, I249 deferred and I277, I302 and I318 in Review.

The [#1446 decision](https://github.com/wjhuang88/talos/pull/1446) for 7d509e32 explicitly permitted I405 alongside I324 (Git decision still blocked), I334, I340, I359, I360, I362, I363 and I406 while active. A revised head requires renewed consent. Activation takes effect only on merge. I405 owns only the offline Search proposal. Read ADR-153 on main and distinguish the current language delivery path from deferred trust work. Neither grants Search execution authority.

At [712a06b8](https://github.com/wjhuang88/talos/commit/712a06b8f64660c9715e10647582b993f19e6e14), I334, I406, I407 and I408 have closed. I409 owns cross-host acceptance. Renew approval for offline I405 alongside I324 (decision blocked), I340, I359, I360, I362, I363 and I409 while active. Keep I404 paused. The direct language delivery completed in #1453 does not establish Search provider compatibility. No open PR other than this claim owns M1.

## Work and validation

After activation, verify the inventory, map the existing code, then complete the [acceptance matrix](../backlog/active/SEARCH-001-M1-search-plugin-design.md#scope-and-acceptance) in a separate proposal PR. Check each source link at its pinned revision and replay the request examples on paper against the cited authority checks. Distinguish expected behavior from measured results. Run both governance validators, remote issue reconciliation and exact-head CI. Obtain independent review before recommending any next slice.

Update the owner, indexes, Board and #1392 with the decision and evidence. Identify any future operator and plugin author documentation changes in the proposal. User behavior stays unchanged. If evidence conflicts, withdraw the recommendation, retain the current routes and document the blocker. No production rollback is needed.


## Proposal review on 2026-12-23

The [offline assessment](../proposals/search-provider-boundary.md) uses Talos c6d4d1d3 and talos-plugins 021ba1aa. [#1446](https://github.com/wjhuang88/talos/pull/1446) merged at d8873dcb after renewed authorization. The proposed next decision is whether to draft a Search ADR. Keep live delegation blocked. Local checks cover links, pinned source locations and diff hygiene. Remote governance checks and independent technical, API and security review are required before acceptance. No Search calls or package changes.
