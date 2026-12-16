# I383 Continue reading bounded tool output

Status: Active on merge of #1366

[TOOL-028](../backlog/active/TOOL-028-tool-output-continuation.md) / [#1338](https://github.com/wjhuang88/talos/issues/1338) lets a CLI model reach the end of a long file and inspect a command failure without executing the command again. Assignment, activation and [ADR-132](../decisions/132-tool-output-continuation.md) take effect together only on merge of the finalized claim to main.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | TOOL-028 bounded tool previews, revision-checked file pages and authorized diagnostic retrieval in one turn |
| Claimed At | 2026-12-16 |
| Source Issue | #1338 |
| Governance Claim PR | #1366 |
| Authorization Mode | Independent review |
| Authorization Evidence | [#1366](https://github.com/wjhuang88/talos/pull/1366) proposes this assignment. Independent review, checks and a maintainer decision are required before merge. Protected code requires its own security review. |
| Implementation PR | Not started |
| Last Updated | 2026-12-16 |
| Handoff / Release Condition | Keep this item open until the model can recover omitted output within the approved limits and the checks below pass. |

## Selection and dependencies

Inventory on 2026-12-16 at `093d2a077` retains I164 paused and defers Planned I249. Keep I277, I302 and I318 in Review for visual, Windows and keyboard evidence. I378, I380 and I382 await #1351, #1357 and #1364 respectively. Keep I324 blocked on its Git decision. No other Blocked header was present. Preserve I334 for CLI and SDK parity (#1354), I340 for provider authorization (#1089), I359, I360 and I362 for Computer, I363 for Git and I364 for hosted MCP (#1330).

[I378](I378-turn-tool-count.md) subsequently closed at `3024f1f3`. [TOOL-030](../backlog/active/TOOL-030-windows-console-visibility.md) was registered in #1365 at `d30f0c0f`. The two changes leave output policy open.

This is a [new objective](../sop/CHANGE-CONTROL.md). Keep #1336 on call counts, #1363 on Windows console visibility, #143 on optional filters and #1189 on plugin delivery. I379 and I381 are complete. Check for overlapping changes to Windows capture and tool observation before submission. Preserve the [existing acceptance rows and required reading](../backlog/active/TOOL-028-tool-output-continuation.md#required-reads). No provider limits, new dependencies, session format migration, release or automatic command retry.

## Execution and verification

1. First verify the merged assignment. Reproduce the nine [read controls](../backlog/active/TOOL-028-tool-output-continuation.md#可复现的现状). Follow only returned continuations through all 2,500 rows of each sample and the long line. Check exact payloads, byte boundaries, stale revisions, legacy ranges, edit anchors, permission denial and result ordering.
2. Verify bounded command capture and preview separately. Use independent stdout and stderr markers around each limit, errors, cancellation, timeout and a side-effect counter. Check pipe input, foreground and background ownership, quota exhaustion, expiry, restart, permissions, clean export and empty or corrupt inputs. Exercise searches, HTTP and document limits. Compare serial, batched, streaming, UI, persisted and near-context-limit results.
3. Update the [English](../../README.md) and [Chinese](../../README.zh-CN.md) guides, tool schemas, owner and indexes. Record loopback request sizes, returned ranges, peak memory, request admission and all outstanding native evidence here. Keep the issue open until each owner records an existing implementation commit and acceptance passes.

Run pinned formatting, locked agent, tools, sandbox and affected session and client tests, both governance validators and `./scripts/release_preflight.sh`. Follow [local Windows validation](../sop/LOCAL-DEV.md) with MSVC test cross-checks and native Windows PowerShell and exec runs. Require independent technical, API and security review of the actual changes, including capture, permission, isolation and cleanup, plus CI on the proposed commit. Revert the affected code if input bytes change, a cursor skips data or output crosses an authorization boundary. Discard transient state on rollback.
