# I382 Inspect the publisher of an installed language

Status: Active

[PLUGIN-002-O](../backlog/active/PLUGIN-002-O-installed-publisher.md) / [#1189](https://github.com/wjhuang88/talos/issues/1189) gives an operator a local answer to a specific question. Does this installed language match a release the host recognizes? Deliver an explicit `talos bundle status talos-language-rust --publisher` and its Python equivalent under [ADR-131](../decisions/131-installed-publisher.md). The assignment and decision take effect together on merge of [#1360](https://github.com/wjhuang88/talos/pull/1360) to main.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-O read-only comparison of one installed language against the host distribution's publisher record |
| Claimed At | 2026-12-16 |
| Source Issue | #1189 |
| Governance Claim PR | #1360 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1360](https://github.com/wjhuang88/talos/pull/1360) requires independent security and API review, both governance validators, applicable CI and a separate maintainer decision on the reviewed commit. Effective only on merge. The implementation requires its own review and decision. |
| Implementation PR | Not started |
| Last Updated | 2026-12-16 |
| Handoff / Release Condition | Verify independent roots, exact package comparison, refusal on uncertainty and unchanged local state. Keep production entries and offers with #1189. |

## Selection and dependencies

Inventory on 2026-12-16 at `3f65498286add0d4b50859c1edcde2fa65a74a46` retains I164 paused and defers Planned I249. Keep I277, I302 and I318 in Review for visual, Windows and physical keyboard acceptance. I378 and I380 remain in Review pending their own records in #1351 and #1357. I324 remains blocked on the Git production decision. No separate Blocked header was found. Preserve I334 on CLI and SDK parity, I340 on provider authorization, I359, I360 and I362 on Computer, I363 on Git and I364 on hosted MCP. I377, I379 and I381 are complete.

This is a [new objective](../sop/CHANGE-CONTROL.md) after [I369](I369-local-discovery.md) and [I374](I374-managed-language-session.md). The signed store, language profile and bounded local inspection are on main. The [observed difference](https://github.com/wjhuang88/talos/issues/1189#issuecomment-7741641656) and [rotation and withdrawal checks](https://github.com/wjhuang88/talos/issues/1189#issuecomment-7743152275) use disposable publishers. No live trust entry or published Kit is needed to compare test inputs. Keep #1324, #1327 and #1328 on Kit and host qualification. #1358 and #1359 cover future prompts. Plugin [#68](https://github.com/wjhuang88/talos-plugins/pull/68) proposes producer custody. None owns the local comparison.

## Execution and verification

1. Verify the effective claim and read the [required context](../backlog/active/PLUGIN-002-O-installed-publisher.md#required-reads). Start from an isolated private store. Capture the current CLI behavior and write failing controls for the [acceptance rows](../backlog/active/PLUGIN-002-O-installed-publisher.md#acceptance).
2. Reuse the bounded, read-only language inspection in `talos-plugin`. Add the opt-in view in `talos-cli` before model setup. Run the built binary offline with real signed Rust and Python TBND files. Compare the empty shipping table against controlled test entries using the same verification path. Include same-name publishers, same module in two releases, a rotated root, untrusted history, expired metadata, withdrawal, partial inventory, cancellation and concurrent changes. Check store bytes and timestamps, stdout, exit codes and the absence of network and execution. Verify old command output and approval digests.
3. Update both [English](../../README.md) and [Chinese](../../README.zh-CN.md) instructions, [local management](../reference/LOCAL-BUNDLES.md), [offline installation](../reference/OFFLINE-BUNDLES.md), [architecture](../reference/ARCHITECTURE.md), owners and indexes. Explain how to verify an independent author and what local evidence cannot show. Withdraw the new view on regression. No storage migration.

Run pinned formatting, locked plugin and CLI tests, reduced features, strict Clippy, [Windows MSVC checks](../sop/LOCAL-DEV.md), both governance validators and `./scripts/release_preflight.sh`. Require applicable native CI, five-platform Kit checks and download verification, independent security and API review and a separate maintainer decision. Record host and test input digests, commands, results and residuals. The [parent](../backlog/active/PLUGIN-002-official-bundle-delivery.md) retains trusted host distribution, production roots, official offers, activation and release.
