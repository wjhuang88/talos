# I406 Install and use GitHub Release language bundles

Status: Complete

Completion Commit: 56b45f39cbb36f14336d3860eb6c740c4685838a

[PLUGIN-002-AE](../backlog/active/PLUGIN-002-AE-direct-releases.md) / [#1189](https://github.com/wjhuang88/talos/issues/1189) under [ADR-153](../decisions/153-direct-releases.md). Users can add a language and use it in a fresh session without a source checkout or publisher setup. The claim and activation took effect on main at `f0fd1fd5`.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-AE direct GitHub language delivery and migration of duplicate plugin producers |
| Claimed At | 2026-12-21 |
| Source Issue | #1189 |
| Governance Claim PR | #1448 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1448](https://github.com/wjhuang88/talos/pull/1448) took effect at `f0fd1fd5`. [#1451](https://github.com/wjhuang88/talos/pull/1451) at [`56b45f39`](https://github.com/wjhuang88/talos/commit/56b45f39cbb36f14336d3860eb6c740c4685838a) records independent Agent technical, security and API approval of `d38e388d` and the sole maintainer’s separate decision authorizing verified merges. |
| Implementation PR | #1451 |
| Last Updated | 2026-12-22 |
| Handoff / Release Condition | Verify direct download, offline use, recovery and equivalent producer coverage. Keep host contracts and independent product work with their owners. |

## Selection on 2026-12-21

Of 396 numbered files at [287fde69](https://github.com/wjhuang88/talos/commit/287fde6970686a4eeb80f052f7631abde9c69bc9), keep I164 paused, I249 planned and deferred, I277, I302 and I318 in review for visual, Windows and keyboard evidence. Retain I324 for its blocked Git decision, I334 for SDK parity, I340 for provider authorization and I363 for Git commands. Keep I359, I360 and I362 responsible for Computer functionality, device receipts and product composition. This migration changes producer location only. No separate Blocked header. Pause I404 under [#1447](https://github.com/wjhuang88/talos/issues/1447). I405 in [#1446](https://github.com/wjhuang88/talos/pull/1446) is separate Search work. Checked open PRs, branch names, [roadmap](../roadmap/IMPLEMENTATION-ROADMAP.md), prior [handoff](https://github.com/wjhuang88/talos/issues/1189#issuecomment-7903842027) and plugin [source](https://github.com/wjhuang88/talos-plugins/issues/4) and [delivery](https://github.com/wjhuang88/talos-plugins/issues/80) owners. No direct delivery claim overlaps.

## Verification

Use Standard mode, normal CI limits and no deferred CI. Start implementation from the merged claim or later. Verify the [acceptance criteria](../backlog/active/PLUGIN-002-AE-direct-releases.md#acceptance) in disposable profiles. Check actual requests and resulting guest calls, including print, pipe, inline, RPC and TUI coverage. Test malformed and oversized archives, wrong identity, unsafe paths, failed downloads, offline restart, rollback, removal, explicit selection and interaction with prior installations. Use published 0.3.0 and the independent [0.3.2 build](https://github.com/wjhuang88/talos-plugins/pull/145). Never operate on the user's existing stores or keys.

Compare the host consumer suite, plugin CI and Computer SDK fixtures before retiring producer paths. Preserve device evidence gaps in their domain owners. Run locked focused tests, formatting, strict Clippy, [Windows test cross-check](../sop/LOCAL-DEV.md), both governance validators, `./scripts/release_preflight.sh`, applicable native and Kit CI and independent technical, API and security review. Record actual results and merged evidence before closure. If coverage regresses, keep or restore the affected producer through review. Users can bypass saved languages and remove a bad selection.

Update the [README](../../README.md), [local bundle guide](../reference/LOCAL-BUNDLES.md), author and CI instructions, host and receiving owners, indexes, Board and #1189. No real desktop or browser operation, new platform, production trust or new public release.

## Candidate on 2026-12-22

[Claim #1448](https://github.com/wjhuang88/talos/pull/1448) took effect at `f0fd1fd558a40d90edd90353f80d148c1d75c35f`. See [producer handoff and test inputs](../backlog/active/PLUGIN-002-AE-direct-releases.md#producer-handoff). The implementation offers `talos bundle add rust`, `talos bundle add python`, private TUI choices, listing, bypass and removal. Host CI consumes the two public files and keeps its existing six checks. Local checks include the MSVC test cross-check and classifier regressions. The candidate remained in Review until the checks and handoff below passed.

## Acceptance on 2026-12-22

[#1451](https://github.com/wjhuang88/talos/pull/1451) at [`56b45f39`](https://github.com/wjhuang88/talos/commit/56b45f39cbb36f14336d3860eb6c740c4685838a) passed the [direct delivery and transfer checks](../backlog/active/PLUGIN-002-AE-direct-releases.md#acceptance-on-2026-12-22). The receiving record is [plugin #147](https://github.com/wjhuang88/talos-plugins/pull/147) at [`021ba1aa`](https://github.com/wjhuang88/talos-plugins/commit/021ba1aa7484e1e8bf8fc57d961826c3e8bde054). This closes the I406 assignment under #1448. Keep the original prebuilt CLI separate from current source builds. Publisher policy, distribution options, built-in grammar retirement and real device support retain their own owners.
