# I383 Continue reading bounded tool output

Status: Review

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
| Authorization Evidence | [Independent review](https://github.com/wjhuang88/talos/pull/1366#issuecomment-7759875056) and [maintainer decision](https://github.com/wjhuang88/talos/pull/1366#issuecomment-7759906010) for #1366 at `ac3fbdd7`. Separate review and merge decision required for this implementation. |
| Implementation PR | Not started |
| Last Updated | 2026-12-16 |
| Handoff / Release Condition | Keep this item open until the model can recover omitted output within the approved limits and the checks below pass. |

## Selection and dependencies

Inventory on 2026-12-16 at `093d2a077` retains I164 paused and defers Planned I249. Keep I277, I302 and I318 in Review for visual, Windows and keyboard evidence. I378, I380 and I382 await #1351, #1357 and #1364 respectively. Keep I324 blocked on its Git decision. No other Blocked header was present. Preserve I334 for CLI and SDK parity (#1354), I340 for provider authorization (#1089), I359, I360 and I362 for Computer, I363 for Git and I364 for hosted MCP (#1330).

[I378](I378-turn-tool-count.md) subsequently closed at `3024f1f3`. [TOOL-030](../backlog/active/TOOL-030-windows-console-visibility.md) was registered in #1365 at `d30f0c0f`. The two changes leave output policy open.

This is a [new objective](../sop/CHANGE-CONTROL.md). Keep #1336 on call counts, #1363 on Windows console visibility, #143 on optional filters and #1189 on plugin delivery. I379 and I381 are complete. Check for overlapping changes to Windows capture and tool observation before submission. Preserve the [existing acceptance rows and required reading](../backlog/active/TOOL-028-tool-output-continuation.md#required-reads). No provider limits, new dependencies, session format migration, release or automatic command retry.

## Candidate evidence

Claim #1366 reached main at `ac3fbdd7`. The maintainer authorized concurrent I383 and I384 execution starting from `5819eb0d`. I380 and I382 closed in #1357 and #1364. The combined Windows adapter retains the launch changes in #1368 and the stream collection in I383. The native inventory was reviewed for both changes together.

A Linux x86_64 CLI with isolated configuration and a loopback OpenAI Chat endpoint followed only the returned arguments and original path. Each tool ID matched the next request. Both 2,500-line files matched line for line with default arguments and with an initial limit of 2,000. The first pages covered rows 0–87 and 0–59. Both 30-line controls advanced to 30 then 60. The 5,012-byte line with limit 1 yielded two fragments and `FINAL_MARKER`. All nine controls passed.

| Sample | Pages | Largest result in bytes | Total result bytes | Peak request bytes | Total request bytes |
|---|---:|---:|---:|---:|---:|
| English, limit 2,000 | 30 | 3,972 | 116,888 | 191,751 | 3,974,428 |
| Chinese, limit 2,000 | 43 | 3,989 | 169,351 | 248,473 | 6,865,649 |
| Long line | 2 | 3,861 | 5,327 | 68,553 | 197,936 |

Initial requests measured 62,633 bytes. The largest child RSS across the run was 167,504 KiB. Repeated history accounts for much of the accumulated request cost. `continuation_budget_recovers_without_reexecuting_tools_or_losing_history` kept estimates at or below 11,000 tokens and all three results in history, with exactly three executions. Whole-request admission can remove older exchanges or reject an oversized request before dispatch.

The Linux Agent fixture reads a middle marker, denies the next page after revoking either permission and counts one write. The live UI receives the command result. After closing and reopening both session writer variants, replay, JSON, Markdown and raw session bytes contain neither the middle marker nor the output reference. Both exports retain the diagnostic preview. The cache is scoped to the turn, including cancellation. It uses no disk spool. Tests cover both quotas, unavailable pages, stale files, broken UTF-8 positions, changed hook identities and pipe input. The Bubblewrap fixture with two oversized streams observed 51,440 bytes lost per stream and exit 17. It also verifies timeout after a permission diagnostic. Capture places its own loss notice before the retained data. The preview never extracts a byte count from matching child output.

The first formal review identified two regressions. An isolated shell terminated by signal reproduced the false timeout. An oversized successful shell command with optional compression lost the start of stdout. The updated tests verify the separate timeout flag, both stream diagnostics, the short line-compression control and absence of an obsolete export hint.

Keep the issue open for final review, locked workspace preflight, Windows PowerShell and exec checks on the candidate and implementation evidence. Record final validation on the implementation PR.

## Execution and verification

1. First verify the merged assignment. Reproduce the nine [read controls](../backlog/active/TOOL-028-tool-output-continuation.md#可复现的现状). Follow only returned continuations through all 2,500 rows of each sample and the long line. Check exact payloads, byte boundaries, stale revisions, legacy ranges, edit anchors, permission denial and result ordering.
2. Verify bounded command capture and preview separately. Use independent stdout and stderr markers around each limit, errors, cancellation, timeout and a side-effect counter. Check pipe input, foreground and background ownership, quota exhaustion, expiry, restart, permissions, clean export and empty or corrupt inputs. Exercise searches, HTTP and document limits. Compare serial, batched, streaming, UI, persisted and near-context-limit results.
3. Update the [English](../../README.md) and [Chinese](../../README.zh-CN.md) guides, tool schemas, owner and indexes. Record loopback request sizes, returned ranges, peak memory, request admission and all outstanding native evidence here. Keep the issue open until each owner records an existing implementation commit and acceptance passes.

Run pinned formatting, locked agent, tools, sandbox and affected session and client tests, both governance validators and `./scripts/release_preflight.sh`. Follow [local Windows validation](../sop/LOCAL-DEV.md) with MSVC test cross-checks and native Windows PowerShell and exec runs. Require independent technical, API and security review of the actual changes, including capture, permission, isolation and cleanup, plus CI on the proposed commit. Revert the affected code if input bytes change, a cursor skips data or output crosses an authorization boundary. Discard transient state on rollback.
