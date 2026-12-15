# I380 Download one language from an approved alternate

Status: Active upon merge of #1345

[PLUGIN-002-N](../backlog/active/PLUGIN-002-N-language-mirror.md) / [#1189](https://github.com/wjhuang88/talos/issues/1189) lets an operator preview and install one language when only a regional copy is reachable. The [decision](../decisions/129-language-mirror.md) and the assignment require review and merge before work starts.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-N one approved alternate HTTPS source for a single language download |
| Claimed At | 2026-12-15 |
| Source Issue | #1189 |
| Governance Claim PR | #1345 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1345](https://github.com/wjhuang88/talos/pull/1345) requires independent security and API review, applicable CI and a separate maintainer decision on the reviewed commit. The implementation requires its own review and decision. |
| Implementation PR | Not started |
| Last Updated | 2026-12-15 |
| Handoff / Release Condition | Verify source binding, single-switch recovery, actual provenance and refusal on trust failures. |

## Selection and dependencies

Inventory at `1942ae3f1569ad25cad91f6acb27bce1c84f6e8c` on 2026-12-15 retains I164 paused and I249 Planned and deferred. Keep I277, I302 and I318 in Review for visual, Windows and device acceptance. I324 remains blocked on its Git production decision. No separate Blocked header was found. Keep I334 on CLI and SDK parity, I340 on provider authorization in #1089, I359, I360 and I362 on Computer, I363 on Git, I364 on hosted MCP under #1330, I377 on lease release, I378 on tool counts under #1342 and I379 on Windows environment handling. I376 closed with #1344. The pending #1324, #1327 and #1328 address Kit and host qualification.

[I368](I368-language-download.md) already supplies a signed one-source path. This [change](../sop/CHANGE-CONTROL.md) adds a distinct approval for a pair of bases. Keep I368 closed. No production root, publisher, change to ordinary startup, automatic activation, plugin repository modification or release in this assignment. The [parent](../backlog/active/PLUGIN-002-official-bundle-delivery.md) retains regional service selection, three-carrier field evidence, installed-host release checks and migration.

## Execution and acceptance

1. Verify the effective claim. Read the [required context](../backlog/active/PLUGIN-002-N-language-mirror.md#required-reads). Capture the single-source preview and an unavailable first endpoint. Add failing controls for paired authorization and recovery after an interrupted transfer.
2. Extend `talos-plugin` for the reviewed pair and verified selection. Extend `talos-cli` for operator input, source diagnostics and bounded HTTPS requests. Prove both surfaces with [every acceptance row](../backlog/active/PLUGIN-002-N-language-mirror.md#acceptance). Use isolated stores, two test servers with separate request logs and both language orders. Count requests and bytes, compare receipts, trust, unrelated files and actual target digests. Cover cancellation during metadata and transfer, cache reuse, upgrade, rollback, withdrawal, conflicting sources, stale consent, parallel installers and old single-source clients. Confirm that requests contain no private paths, model credentials or project data.
3. Update [English](../../README.md) and [Chinese](../../README.zh-CN.md) instructions, the [language download guide](../reference/LANGUAGE-DOWNLOAD.md), [architecture](../reference/ARCHITECTURE.md), owners and indexes. Describe both the direct regional route and the ordered alternate, visible sources, limits, safe retry and offline recovery. Withdraw the option if authorization, origin reporting or recovery regresses. Preserve trust and installed bytes.

Run pinned formatting, locked plugin and CLI tests, reduced features, strict Clippy, [Windows MSVC checks](../sop/LOCAL-DEV.md), both governance checks and `./scripts/release_preflight.sh`. Require independent security and API review, applicable native CI, five platform Kit checks and file verification, and a separate maintainer decision. Record commands and results, hashes for both language inputs, reproducible failure controls and any residual before closing the assignment.
