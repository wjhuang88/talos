# TOOL-032 Windows PowerShell 5.1 diagnostic encoding

Status: In Progress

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
| Last Updated | 2026-12-25 |
| Handoff / Release Condition | Require same-host native byte comparisons, actual CLI behavior, preserved approvals, parent environment, exit status and cleanup. |

Ownership and activation take effect only on merge of [#1520](https://github.com/wjhuang88/talos/pull/1520) to main.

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
