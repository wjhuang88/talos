# TOOL-032 Windows PowerShell 5.1 diagnostic encoding

Status: Review

Source: [GitHub Issue #1516](https://github.com/wjhuang88/talos/issues/1516)

The reporter reproduced garbled Chinese text by passing CP936 bytes to the
UTF-8 decoder in `talos-tools`. Even short diagnostics can be affected. A
native byte capture is still needed to identify the encoding used by each
writer. The report does not establish why a command exited nonzero.

Product Story · No parent · [I419](../../iterations/I419-command-utf8.md)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | TOOL-032 capture and correct Windows PowerShell 5.1 foreground text encoding for redirected stdout and stderr |
| Claimed At | 2026-12-25 |
| Source Issue | #1516 |
| Governance Claim PR | #1520 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The maintainer requested delivery of #1516 and #1517 and delegated verified merges. Require independent technical, API and security review for the command and sandbox boundaries. Record the decision separately under the shared account. |
| Implementation PR | Not started |
| Last Updated | 2026-12-26 |
| Handoff / Release Condition | Require same-host native byte comparisons, actual CLI behavior, preserved approvals, parent environment, exit status and cleanup. |

[#1520](https://github.com/wjhuang88/talos/pull/1520) established ownership and activation on main at `b3cc93ff6`.

## Acceptance

1. In a console-less Windows host, capture a Windows PowerShell 5.1
   control and the foreground tool on the same node. Separate redirected
   stdout and stderr, record the control encoding and compare the candidate
   bytes with known UTF-8. Use a Chinese path, PowerShell output, warnings
   and errors, explicit encoding and a native child emitting UTF-8.
2. Exercise normal completion, an explicit failing exit and stderr on
   success. Preserve the original approved command, exit semantics, parent
   environment and console, Job ownership, timeout and cancellation. Do not
   retry the command. Do not assume every native writer uses one code page.
3. Verify through the actual CLI. Report any limits for raw, legacy or
   explicitly overridden output. The independent [#1517](TOOL-033-utf8-capture-boundaries.md)
   owns UTF-8 cuts. Background jobs, shell selection, exec argv, file
   encodings and the permission model stay unchanged.

### Evidence order

Intake called for a native capture before selecting a fix. The existing
[Windows test](../../../crates/talos-tools/src/process_boundary/windows_launch_command_tests.rs)
establishes console-less execution, separate markers and status in
[job 159986476162](https://github.com/wjhuang88/talos/actions/runs/51751349773/job/159986476162).
It does not establish the character encoding. This claim covers the
control measurement itself. Compare the original invocation before the
candidate in the same isolated Windows fixture. Require the byte evidence
before accepting any encoding change. Keep the reporter's locale distinct
from the runner's. No inferred cause for the nonzero exit.

Document verified behavior and limits in the [English](../../../README.md)
and [Chinese](../../../README.zh-CN.md) guides. Keep unresolved acceptance
on this issue until the implementation and evidence reach main.

## Required reads

Review the [report](https://github.com/wjhuang88/talos/issues/1516),
[PowerShell process boundary](../../decisions/057-windows-powershell-process-boundary.md)
and [shell launch and rendering code](../../../crates/talos-tools/src/bash_tool.rs).

## Candidate on 2026-12-26

The [foreground adapter](../../../crates/talos-tools/src/process_boundary/windows_foreground.rs)
keeps the original command-line admission and sends the approved source once
through a finite input pipe. See the [ADR-057 amendment](../../decisions/057-windows-powershell-process-boundary.md#i419-amendment-for-redirected-text-on-2026-12-26)
for the UTF-8 writers, error handling and exit semantics. An independent
source review covered the Windows launcher and embedded script before
updating the [native inventory](../../../crates/talos-tools/src/process_boundary/native_inventory.rs).

The [detached host](../../../crates/talos-tools/src/process_boundary/windows_launch_command_tests.rs)
records both original redirected writers before testing PowerShell 5.1
with a Chinese working directory, a native UTF-8 child, explicit raw bytes,
parser failure, stderr on success and nonzero exits. It also checks EOF,
a short delivery, oversized and NUL input, a single write and cleanup.
The [CLI test](../../../crates/talos-cli/tests/responses_agent.rs) requires
the original approval text, separate read approvals and a single execution.
Native Windows results and review remain required. Never infer the original
machine's encoding or the cause of its exit from the hosted sample.
