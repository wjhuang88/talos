# I373 Edit one managed Bundle exclusion

Status: Complete

Completion Commit: 1ae574ee697d1a078a8728445161dd405296df9e

[PLUGIN-002-J](../backlog/active/PLUGIN-002-J-bundle-policy.md) owns the policy editor under #1189. The assignment, activation and [ADR-124](../decisions/124-bundle-policy.md) took effect with [#1316](https://github.com/wjhuang88/talos/pull/1316) at `271817ed`.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-J explicit operator changes to one managed Bundle exclusion in the private store |
| Claimed At | 2026-12-14 |
| Source Issue | #1189 |
| Governance Claim PR | #1316 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [Claim #1316](https://github.com/wjhuang88/talos/pull/1316) took effect at 271817ed. [Implementation #1317](https://github.com/wjhuang88/talos/pull/1317) passed [independent security and API review](https://github.com/wjhuang88/talos/pull/1317#issuecomment-7692408568) and [CI](https://github.com/wjhuang88/talos/actions/runs/49244882214). The [separate maintainer decision](https://github.com/wjhuang88/talos/pull/1317#issuecomment-7693563710) applied only to 11d057c7. |
| Implementation PR | #1317 |
| Last Updated | 2026-12-14 |
| Handoff / Release Condition | Prove isolated, approved policy changes and recovery with unchanged installs and trust. Keep offers, removal of files and runtime authority with #1189. |

## Selection and dependencies

On main `725841d7ad3783e97f44291da6937ae2a99e6461`, [I372](I372-language-capabilities.md#acceptance-on-2026-12-14) met its acceptance through #1315. Record its closure before selecting this child. LANG-004-D awaits qualified external availability and a distribution decision. Keep PLUGIN-002-B in Review for deferred publication. [I369](I369-local-discovery.md#acceptance-on-2026-12-14) supplies the existing schema and reader. [Stage 3](../backlog/active/PLUGIN-002-official-bundle-delivery.md#remaining-stage-3-ownership) requires a separate decision for the editor. This gives users durable control before first use or setup. Neither H nor I is claimed here.

Keep I164 paused, I249 Planned and deferred, and I277, I302 and I318 in Review for visual, Windows and physical evidence. Retain I324's production decision block. No other Blocked header was found. Keep I334 with #1306, I340 with #1089, I359, I360 and I362 with Computer, I363 with Git approval and I364 with #1293. No overlapping claim or open PR was found. Plugin [#4](https://github.com/wjhuang88/talos-plugins/issues/4) retains guest builds, packaging, signing and independent release.

## Ordered delivery

1. Repeat the [baseline](../backlog/active/PLUGIN-002-J-bundle-policy.md#baseline-and-dependencies). Write failing API and CLI tests for editing one ID, then implement preview and approved publication in `talos-plugin`. Preserve the existing reader and check limits before writing.
2. Deliver `talos bundle policy <ID> <disabled|removed|clear> [--root PATH] [--approve SHA256]` before application setup. Check changes in a second CLI process and the shared read API. Exercise the [owner scenarios](../backlog/active/PLUGIN-002-J-bundle-policy.md#acceptance) with two signed language packages and a disposable store.
3. Update [README](../../README.md), [Chinese README](../../README.zh-CN.md), [local policy](../reference/LOCAL-BUNDLES.md), [offline installation](../reference/OFFLINE-BUNDLES.md), [architecture](../reference/ARCHITECTURE.md), the owner, this iteration and the derived records. Explain the removal marker, no-op behavior, stale approvals, interruption and safe recovery.

## Validation and recovery

Use the pinned Rust toolchain and tracked lockfile. Run formatting, locked plugin and CLI tests, strict Clippy, reduced features, an independent Rust consumer, [Windows MSVC test compilation](../sop/LOCAL-DEV.md), both governance validators and `./scripts/release_preflight.sh`. Require independent security and API review, native CI, the five standalone Kit jobs and downloaded files, and a separate maintainer decision on the proposed implementation.

Stop on any overwritten foreign file, changed trust or selection, unapproved mutation, lost concurrent choice, partial publication or implicit runtime effect. Withdraw only the editor. Keep stored choices and preserve all evidence for operator recovery. Leave #1189 and #616 open. No automatic installation, activation, file removal, permission change, production root or release.

## Review on 2026-12-14

The [owner record](../backlog/active/PLUGIN-002-J-bundle-policy.md#candidate-validation-on-2026-12-14) covers the CLI and public API, simultaneous edits, interruption and both installation orders. The [operator guide](../reference/LOCAL-BUNDLES.md#recover-an-interrupted-edit) covers recovery. The locked Windows MSVC test compilation and strict Clippy passed locally. Native CI, independent review, five-platform Kit validation, verification of the downloaded files and a separate maintainer decision remain required. Keep #1189 and #616 open.

## Acceptance on 2026-12-14

[Implementation #1317](https://github.com/wjhuang88/talos/pull/1317) delivered the explicit CLI and public policy API at `1ae574ee`. The [owner](../backlog/active/PLUGIN-002-J-bundle-policy.md#acceptance-on-2026-12-14) records the final preflight, independent reviews, native and downloaded Kit checks and separate merge decision. The policy editor leaves installed bytes and trust untouched. #1189 and #616 remain open.
