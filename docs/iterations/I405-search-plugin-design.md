# I405 Evaluate the Search provider boundary

[SEARCH-001-M1](../backlog/active/SEARCH-001-M1-search-plugin-design.md) / [#1392](https://github.com/wjhuang88/talos/issues/1392). One offline design review under SEARCH-001-M.

Status: Complete

Completion Commit: a1ddb0e4b35adb9b92edf5702cf2ab325ae88d9d

Claim and activation take effect together only when the finalized governance PR reaches main.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | SEARCH-001-M1 review the offline Search provider contract and migration options |
| Claimed At | 2026-12-21 |
| Source Issue | #1392 |
| Governance Claim PR | #1446 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The sole maintainer had no second merge approver. [#1446](https://github.com/wjhuang88/talos/pull/1446) authorized concurrent activation. [#1475](https://github.com/wjhuang88/talos/pull/1475) separately records the conditional merge decision for the proposal and review corrections. See acceptance below. |
| Implementation PR | #1475 |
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

## Offline acceptance on 2026-12-23

[Claim #1446](https://github.com/wjhuang88/talos/pull/1446) took effect at d8873dcb. [Proposal #1475](https://github.com/wjhuang88/talos/pull/1475) merged at [a1ddb0e4](https://github.com/wjhuang88/talos/commit/a1ddb0e4b35adb9b92edf5702cf2ab325ae88d9d). The verified head was `865b78b9c9c6d40228801d11663b311dd443b2d9`. Both trees matched `a3d2813a964071319a6bf746c096fc8d081bba54`. The [final CI](https://github.com/wjhuang88/talos/actions/runs/51216101994) passed all six selected jobs including governance and claims. Locally git diff hygiene, link and source checks and the claim validator passed with two existing Bing claim warnings. Local project validation lacked Cargo for the SQLite check. Remote governance passed.

[Copilot review](https://github.com/wjhuang88/talos/pull/1475#pullrequestreview-6471532823) closed the trace gap after the [proposal](https://github.com/wjhuang88/talos/blob/a1ddb0e4b35adb9b92edf5702cf2ab325ae88d9d/docs/proposals/search-provider-boundary.md) added before, cutover and rollback examples for Auto, explicit DDG, BingDual, Tavily and SearXNG. These are paper traces. No provider requests, binaries, guest builds or installed-host trials were part of this spike.

The [decision on #1392](https://github.com/wjhuang88/talos/issues/1392#issuecomment-7974674290) recommends a separate ADR review. No public API or production security guarantee was accepted. Keep delegation offline until template confinement, actual egress control including proxy revocation and installed guest withdrawal are proven. Retain the current routes and #848 decision. The parent remains open. M2 through M6 require separate claims.
