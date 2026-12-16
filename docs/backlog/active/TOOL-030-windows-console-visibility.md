# TOOL-030 Windows console visibility for non-interactive commands

Status: Complete

Completion Commit: 4175582024f80c38d0de94694a6c115e71fcaf8b

Source: [#1363](https://github.com/wjhuang88/talos/issues/1363)

Type: Product Story

Parent Epic: None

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

## User goal and scope

A Windows user reports a blue console window appearing over other applications during automatically approved commands. A GUI host running non-interactive PowerShell or exec commands with redirected streams should preserve the user's focus. The process that owns the window remains unconfirmed.

Trace the launch from a GUI host without an attached console to the actual child and any descendants. Check foreground and background paths in `talos-tools` and record which reach the affected launcher. The two reported [process creation](../../../crates/talos-tools/src/process_boundary.rs) [sites](../../../crates/talos-tools/src/process_boundary/handle_lifecycle_control.rs) use suspended creation, extended startup information and a Unicode environment at `093d2a07`. The report's proposed creation flag needs verification against the observed process and [Windows semantics](https://learn.microsoft.com/en-us/windows/win32/procthread/process-creation-flags). [TOOL-029](TOOL-029-windows-child-environment.md) covers a separate failure during startup.

Preserve interactive launch behavior, permission checks, handle isolation and Job Object ownership. Keep unrelated launchers and plugin delivery outside this story. Require an effective claim and process-hardening review before implementation.

## Acceptance and verification

- Given a GUI host without a console, run repeated short non-interactive PowerShell and exec commands with both manual and automatic approval. Switch to another app. Verify on a real Windows desktop that no console appears and focus stays with that app. Record the host, command mode and process responsible for the original window.
- For the same commands, compare stdout, stderr and exit codes, including failure. Confirm a denied command never starts. Cancel a running process tree and verify descendant cleanup and handle release.
- Verify explicitly interactive commands and existing console sessions still behave as intended. Cover the affected launch paths with native regression tests. A cross-check alone cannot establish window visibility.

This document owns scope, acceptance and remaining work. Record the implementation commit, native results and residuals here before updating the backlog, Board and Issue. Document verified behavior and limits in the [English](../../../README.md) and [Chinese](../../../README.zh-CN.md) instructions.

## Launch trace on 2026-12-16

The original flashing window still needs attribution on the affected Windows host. [I384](../../iterations/I384-windows-console-visibility.md) proposes that check and the verified repair as one delivery. The assignment takes effect only on merge of a finalized claim.

| Path | Entry | Shared operation |
|---|---|---|
| Foreground PowerShell | `bash_tool.rs` calls `execute_tool_command` with `-NonInteractive` | `windows_foreground.rs` prepares a supervised command with captured pipes |
| Foreground exec | `exec_tool.rs` passes argv and optional finite input | The same operation covers literal commands, steps and pipes |
| Background shell and exec | `WindowsBackgroundLauncher::launch` | `create_windows_job_with_memory` prepares a supervised launch |
| Git and project validation | Other operations in `windows_foreground.rs` | They share the final launcher and need their current flags |
| Direct handle lifecycle probe | `process_boundary/handle_lifecycle_control.rs` | `cfg(all(test, windows))` only |

All production rows above converge at `create_windows_job_native_checked` in `crates/talos-tools/src/process_boundary.rs`. Redirection alone says nothing about whether the parent has a console. [Microsoft documents](https://learn.microsoft.com/en-us/windows/console/getconsolewindow) a non-null handle even with a pseudoconsole. Its [flag contract](https://learn.microsoft.com/en-us/windows/win32/procthread/process-creation-flags) limits CREATE_NO_WINDOW to console programs. A GUI program or a descendant that opens its own window needs separate attribution.

### Windows evidence

On the affected Windows build, record the executable names, parent and child process IDs and window owner while a GUI host with no console issues an inert command in a disposable workspace. Keep command text, paths, environment and screen contents private. Distinguish the immediate command from a helper or descendant. Repeat the same sequence on the candidate. For each observation record host type, approval, command type, status, focus before and after, visible console, stream checks and cleanup. Use a foreground application unrelated to Talos as the focus control.

- Run several short exec and PowerShell requests with manual approval and automatic approval, in foreground and supervised background modes. Emit different stdout and stderr markers and exit with zero and a nonzero status. Verify a denied operation never starts.
- Cancel and time out a command with a child. Verify the full tree exits, final output and status are delivered once and the host handle count returns to baseline.
- Repeat in a terminal with an attached console, a pseudoconsole and redirected streams. Check interactive programs explicitly launched outside these non-interactive command paths. Compare a literal exec pipeline with finite input and an unrelated Git operation.
- Check Windows lifecycle, permission and process ownership tests and obtain independent protected review of the launcher and native inventory before accepting any code change. A Linux MSVC cross-check cannot establish absence of focus loss.

An observed window from another launcher requires a fresh scope decision. Preserve all handle, environment and Job Object checks. See the revised acceptance decision below.

## Implementation and acceptance

The assignment took effect at `5819eb0d`. [ADR-134](../../decisions/134-windows-command-console.md) scopes the creation flag to the non-interactive command adapters. The foreground command adapter and supervised background launcher both opt in. The check uses the host console immediately before creation and retains the existing suspended launch and Job lifetime. Git and project validation keep their previous behavior.

The isolated Windows fixture covers a detached host, exec, PowerShell and a background job. An attached runner also compares the inherited console handle. The fixture checks the window style when the child runs. The maintainer accepted local Windows validation on a different machine. Five runs showed no focus change or increase in visible console count across 91 samples. See [I384](../../iterations/I384-windows-console-visibility.md#accepted-windows-evidence-2026-12-17) for test results and limits. The original window owner remains unknown.

## Required Reads

Read [ADR-057](../../decisions/057-windows-powershell-process-boundary.md), [ADR-068](../../decisions/068-windows-job-object-process-ownership.md), the [foreground adapter](../../../crates/talos-tools/src/process_boundary/windows_foreground.rs), both creation sites above and the [Windows validation procedure](../../sop/LOCAL-DEV.md).
