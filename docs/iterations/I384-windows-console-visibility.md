# I384 Check Windows console visibility in GUI hosts

Status: Active on merge of #1367

[TOOL-030](../backlog/active/TOOL-030-windows-console-visibility.md) / [#1363](https://github.com/wjhuang88/talos/issues/1363) aims to let a Windows GUI user run non-interactive PowerShell and exec calls without a flashing console or a focus change. Registration [#1365](https://github.com/wjhuang88/talos/pull/1365) reached main at `d30f0c0f`. Require independent process-boundary review. Neither activation nor assignment is effective before a finalized claim merges.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | TOOL-030 attribute and prevent Windows console flashes for non-interactive PowerShell and exec in GUI hosts |
| Claimed At | 2026-12-16 |
| Source Issue | #1363 |
| Governance Claim PR | #1367 |
| Authorization Mode | Independent review |
| Authorization Evidence | [#1367](https://github.com/wjhuang88/talos/pull/1367) proposes this assignment. Require independent process review and a maintainer decision before merge. The implementation needs separate security review and Windows evidence. |
| Implementation PR | Not started |
| Last Updated | 2026-12-16 |
| Handoff / Release Condition | Identify the process that opens the window and verify focus, output, permissions and cleanup on Windows. |

## Selection and dependencies

Inventory on 2026-12-16 at `093d2a077` retains I164 paused and defers Planned I249. Keep I277, I302 and I318 in Review for visual, Windows and keyboard evidence. I378, I380 and I382 await #1351, #1357 and #1364 respectively. Keep I324 blocked on its Git decision. No other Blocked header was present. Preserve I334 for CLI and SDK parity (#1354), I340 for provider authorization (#1089), I359, I360 and I362 for Computer, I363 for Git and I364 for hosted MCP (#1330).

Rechecked at `3024f1f3`. I378 closed in #1351. I380 and I382 remain in Review. Keep [the I383 proposal](https://github.com/wjhuang88/talos/pull/1366) on output capture and continuation. Check any changes to the same Windows adapter before starting. I384 concerns launch visibility only. Schedule implementation after I383 reaches Review or obtain explicit parallel authorization. I379 already covers environment encoding. This [new objective](../sop/CHANGE-CONTROL.md) preserves existing Git and project validation, explicit interactive launches, permission decisions and Job Object ownership. Do not widen scope to GUI windows created explicitly by a descendant.

## Execution and verification

1. Follow the [required reading](../backlog/active/TOOL-030-windows-console-visibility.md#required-reads). Reproduce on a Windows desktop, associate the window with the parent, direct command or descendant and compare to an attached console. Use process IDs and executable names locally to correlate events. Publish only process roles, timing and synthetic fixture output. If a different launcher is responsible, revisit the assignment before selecting a fix.
2. Exercise the foreground and supervised background paths with manual and automatic approval. Verify focus in a separate application. Require distinct stdout and stderr markers, successful and failing exits, denial before launch, finite pipeline input, cancellation, timeout, child cleanup and stable handle counts. Check ordinary console and pseudoconsole sessions, unrelated consumers and interactive launches. Record all [acceptance rows](../backlog/active/TOOL-030-windows-console-visibility.md#acceptance-and-verification) and any remaining device work here.
3. Review proposed flag semantics against [ADR-057](../decisions/057-windows-powershell-process-boundary.md) and [ADR-068](../decisions/068-windows-job-object-process-ownership.md). Any new unsafe site needs its own decision before implementation. Require independent security review of process creation, handle transfer, error paths and the native source inventory. Revert the change on any regression in ownership, visibility, streams or interactive behavior.
4. Use pinned Rust and `cargo xwin check --locked -p talos-tools --all-features --tests --target x86_64-pc-windows-msvc`, both governance validators, `./scripts/release_preflight.sh`, native Windows regression tests and the desktop comparison. Update the [English](../../README.md) and [Chinese](../../README.zh-CN.md) instructions with the verified behavior. Keep the issue open until implementation and evidence are on main.
