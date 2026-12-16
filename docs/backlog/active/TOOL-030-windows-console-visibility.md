# TOOL-030 Windows console visibility for non-interactive commands

Status: Refinement / Unclaimed

Source: [#1363](https://github.com/wjhuang88/talos/issues/1363)

Type: Product Story

Parent Epic: None

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Unclaimed |
| Responsible Actor | Not assigned |
| Executing Agent | Not assigned |
| Work Slice | Not assigned |
| Claimed At | Not applicable |
| Source Issue | #1363 |
| Governance Claim PR | Not applicable |
| Authorization Mode | Not applicable |
| Authorization Evidence | Not applicable |
| Implementation PR | Not started |
| Last Updated | 2026-12-16 |
| Handoff / Release Condition | Identify the process that opens the window and verify focus, output, permissions and cleanup on Windows. |

## User goal and scope

A Windows user reports a blue console window appearing over other applications during automatically approved commands. A GUI host running non-interactive PowerShell or exec commands with redirected streams should preserve the user's focus. The process that owns the window remains unconfirmed.

Trace the launch from a GUI host without an attached console to the actual child and any descendants. Check foreground and background paths in `talos-tools` and record which reach the affected launcher. The two reported [process creation](../../../crates/talos-tools/src/process_boundary.rs) [sites](../../../crates/talos-tools/src/process_boundary/handle_lifecycle_control.rs) use suspended creation, extended startup information and a Unicode environment at `093d2a07`. The report's proposed creation flag needs verification against the observed process and [Windows semantics](https://learn.microsoft.com/en-us/windows/win32/procthread/process-creation-flags). [TOOL-029](TOOL-029-windows-child-environment.md) covers a separate failure during startup.

Preserve interactive launch behavior, permission checks, handle isolation and Job Object ownership. Keep unrelated launchers and plugin delivery outside this story. Require an effective claim and process-hardening review before implementation.

## Acceptance and verification

- Given a GUI host without a console, run repeated short non-interactive PowerShell and exec commands with both manual and automatic approval. Switch to another app. Verify on a real Windows desktop that no console appears and focus stays with that app. Record the host, command mode and process responsible for the original window.
- For the same commands, compare stdout, stderr and exit codes, including failure. Confirm a denied command never starts. Cancel a running process tree and verify descendant cleanup and handle release.
- Verify explicitly interactive commands and existing console sessions still behave as intended. Cover the affected launch paths with native regression tests. A cross-check alone cannot establish window visibility.

This document owns scope, acceptance and remaining work. Record the implementation commit, native results and residuals here before updating the backlog, Board and Issue. Document verified behavior and limits in the [English](../../../README.md) and [Chinese](../../../README.zh-CN.md) instructions.

## Required Reads

Read [ADR-057](../../decisions/057-windows-powershell-process-boundary.md), [ADR-068](../../decisions/068-windows-job-object-process-ownership.md), the [foreground adapter](../../../crates/talos-tools/src/process_boundary/windows_foreground.rs), both creation sites above and the [Windows validation procedure](../../sop/LOCAL-DEV.md).
