# I384 Check Windows console visibility in GUI hosts

Status: Complete

Completion Commit: 4175582024f80c38d0de94694a6c115e71fcaf8b

[TOOL-030](../backlog/active/TOOL-030-windows-console-visibility.md) / [#1363](https://github.com/wjhuang88/talos/issues/1363) aims to let a Windows GUI user run non-interactive PowerShell and exec calls without a flashing console or a focus change. Registration [#1365](https://github.com/wjhuang88/talos/pull/1365) reached main at `d30f0c0f`. Require independent process-boundary review. Neither activation nor assignment is effective before a finalized claim merges.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | TOOL-030 attribute and prevent Windows console flashes for non-interactive PowerShell and exec in GUI hosts |
| Claimed At | 2026-12-16 |
| Source Issue | #1363 |
| Governance Claim PR | #1367 |
| Authorization Mode | Independent review |
| Authorization Evidence | [Review](https://github.com/wjhuang88/talos/pull/1367#issuecomment-7759661647) and [concurrent activation decision](https://github.com/wjhuang88/talos/pull/1367#issuecomment-7759945493) for #1367 at `5819eb0d`. [Implementation review](https://github.com/wjhuang88/talos/pull/1368#issuecomment-7762531485) and [merge decision](https://github.com/wjhuang88/talos/pull/1368#issuecomment-7764503385) cover #1368. |
| Implementation PR | #1368 |
| Last Updated | 2026-12-17 |
| Handoff / Release Condition | The maintainer accepted local Windows validation on 2026-12-17 and waived the affected-device comparison. |

## Selection and dependencies

Inventory on 2026-12-16 at `093d2a077` retains I164 paused and defers Planned I249. Keep I277, I302 and I318 in Review for visual, Windows and keyboard evidence. I378, I380 and I382 await #1351, #1357 and #1364 respectively. Keep I324 blocked on its Git decision. No other Blocked header was present. Preserve I334 for CLI and SDK parity (#1354), I340 for provider authorization (#1089), I359, I360 and I362 for Computer, I363 for Git and I364 for hosted MCP (#1330).

Rechecked at `3024f1f3`. I378 closed in #1351. I380 and I382 remain in Review. Keep [the I383 proposal](https://github.com/wjhuang88/talos/pull/1366) on output capture and continuation. Check any changes to the same Windows adapter before starting. I384 concerns launch visibility only. Schedule implementation after I383 reaches Review or obtain explicit parallel authorization. I379 already covers environment encoding. This [new objective](../sop/CHANGE-CONTROL.md) preserves existing Git and project validation, explicit interactive launches, permission decisions and Job Object ownership. Do not widen scope to GUI windows created explicitly by a descendant.

## Candidate evidence

The maintainer authorized concurrent I383 and I384 work. Both branches start at `5819eb0d`, after #1366 and #1367. I380 and I382 closed in #1357 and #1364. Reconcile the shared Windows foreground inventory before merging the second implementation.

The independent source review covered the Job and pipe ownership paths, borrowed console handle, error cleanup, API and permission boundaries before refreshing the two native fingerprints in [ADR-134](../decisions/134-windows-command-console.md)'s scope. The three locked `talos-permission` background command tests passed on Linux. They cover explicit allow, deny and insufficient broad grants. The Windows fixture exercises the production launcher directly. Exercise the Agent separately for manual and automatic foreground approval and denial. For background requests verify both ordinary permission and the exact background grant, including refusal with a foreground-only grant. Background shell requires human review and background exec is excluded from automatic review.

The pinned MSVC cross-check with all features and tests passed after the attached-host assertion and native inventory update. Both governance validators passed with two existing unrelated SEARCH warnings. Record the final workspace preflight and exact candidate review on the implementation PR.

Run the native fixture in the Windows CI suite and record results on the PR. Original attribution, user focus, interactive controls and the approval and cleanup comparison on the affected desktop remain open. Final protected review, CI and a separate merge decision are required.

## Execution and verification

1. Follow the [required reading](../backlog/active/TOOL-030-windows-console-visibility.md#required-reads). Reproduce on a Windows desktop, associate the window with the parent, direct command or descendant and compare to an attached console. Use process IDs and executable names locally to correlate events. Publish only process roles, timing and synthetic fixture output. If a different launcher is responsible, revisit the assignment before selecting a fix.
2. Exercise the foreground and supervised background paths with manual and automatic approval. Verify focus in a separate application. Require distinct stdout and stderr markers, successful and failing exits, denial before launch, finite pipeline input, cancellation, timeout, child cleanup and stable handle counts. Check ordinary console and pseudoconsole sessions, unrelated consumers and interactive launches. Record all [acceptance rows](../backlog/active/TOOL-030-windows-console-visibility.md#acceptance-and-verification) and any remaining device work here.
3. Review proposed flag semantics against [ADR-057](../decisions/057-windows-powershell-process-boundary.md) and [ADR-068](../decisions/068-windows-job-object-process-ownership.md). Any new unsafe site needs its own decision before implementation. Require independent security review of process creation, handle transfer, error paths and the native source inventory. Revert the change on any regression in ownership, visibility, streams or interactive behavior.
4. Use pinned Rust and `cargo xwin check --locked -p talos-tools --all-features --tests --target x86_64-pc-windows-msvc`, both governance validators, `./scripts/release_preflight.sh`, native Windows regression tests and the desktop comparison. Update the [English](../../README.md) and [Chinese](../../README.zh-CN.md) instructions with the verified behavior. Keep the issue open until implementation and evidence are on main.

## Accepted Windows evidence (2026-12-17)

The maintainer accepted local Windows validation as sufficient for #1363. This supersedes the affected-device requirement in the original plan. [CI](https://github.com/wjhuang88/talos/actions/runs/49742279486) passed on the reviewed #1368 head `83fda81a`.

On Windows build 26300 with Rust 1.99.0 MSVC, locked talos-tools tests with the shell feature passed at the merge commit above. The Windows and process filters passed 68 library tests and 4 PowerShell integration tests. The shell and exec filters passed 61 library tests. The selections overlap.

Five additional runs of `console_visibility_in_command_hosts` passed from a console-less runner. The fixture checks foreground exec, PowerShell, background execution, both output streams and exit codes 0 and 17. Across 91 samples the foreground window stayed unchanged within each run and the visible console window count never rose above its starting value.

Sampling can miss a brief flash. The original window owner remains unknown. These runs did not reproduce the original GUI approval sequence or independently compare attached, pseudoconsole and interactive sessions. Reopen #1363 for process attribution if the symptom recurs.
