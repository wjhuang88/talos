# TOOL-032 Windows PowerShell 5.1 diagnostic encoding

Status: Intake / Unclaimed

Source: [GitHub Issue #1516](https://github.com/wjhuang88/talos/issues/1516)

The reporter reproduced garbled Chinese text by passing CP936 bytes to the
UTF-8 decoder in `talos-tools`. Even short diagnostics can be affected. A
native byte capture is still needed to identify the encoding used by each
writer. The report does not establish why a command exited nonzero.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Unclaimed |
| Responsible Actor | Not assigned |
| Executing Agent | Not assigned |
| Work Slice | Determine how to capture redirected Windows PowerShell 5.1 diagnostics and native output without corrupting text |
| Claimed At | Not applicable |
| Source Issue | #1516 |
| Governance Claim PR | Not applicable |
| Authorization Mode | Not applicable |
| Authorization Evidence | Not applicable |
| Implementation PR | Not started |
| Last Updated | 2026-12-25 |
| Handoff / Release Condition | Collect native evidence and define the encoding contract before a separate claim. |

## Verification to plan

- Run Windows PowerShell 5.1 without a console. Capture stdout and stderr
  separately for Chinese paths, PowerShell warnings and native child output.
  Include explicit encoding settings and both zero and nonzero exit codes.
- Compare bytes with rendered text. Keep exit status independent of stderr,
  preserve the parent environment and avoid assuming a single code page
  for every writer. Track gaps in retained UTF-8 separately in [#1517](TOOL-033-utf8-capture-boundaries.md).

A future fix should document verified Windows behavior in both READMEs.
This registration makes no runtime change.

## Required reads

Review the [report](https://github.com/wjhuang88/talos/issues/1516),
[PowerShell process boundary](../../decisions/057-windows-powershell-process-boundary.md)
and [shell launch and rendering code](../../../crates/talos-tools/src/bash_tool.rs).
