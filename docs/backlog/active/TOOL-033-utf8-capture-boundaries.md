# TOOL-033 UTF-8 boundaries in truncated command output

Status: Intake / Unclaimed

Source: [GitHub Issue #1517](https://github.com/wjhuang88/talos/issues/1517)

The reporter reproduced replacement characters when a capture limit cut
through valid UTF-8 in a long Chinese string. `talos-tools` decodes retained
segments separately at a gap. This can occur with UTF-8 input on any platform.
[PowerShell diagnostic encoding](TOOL-032-windows-powershell-output.md) is
tracked separately.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Unclaimed |
| Responsible Actor | Not assigned |
| Executing Agent | Not assigned |
| Work Slice | Preserve complete UTF-8 characters and byte accounting at shell and exec capture gaps |
| Claimed At | Not applicable |
| Source Issue | #1517 |
| Governance Claim PR | Not applicable |
| Authorization Mode | Not applicable |
| Authorization Evidence | Not applicable |
| Implementation PR | Not started |
| Last Updated | 2026-12-25 |
| Handoff / Release Condition | Specify boundary and offset tests before a separate claim. |

## Verification to plan

- Compare full output, ordinary read splits, head and tail capture, and
  prefix-only capture for shell and exec where applicable. Include Chinese
  text, emoji, exact character boundaries and genuinely invalid bytes.
- Check that valid input gains no replacement character at a gap. Never join
  characters across missing bytes. Account for incomplete bytes omitted at
  each cut and verify original byte ranges, continuation offsets and limits.

This registration leaves [#1338](TOOL-028-tool-output-continuation.md)
closed. A future fix should document truncation and continuation in both
READMEs.

## Required reads

Review the [report](https://github.com/wjhuang88/talos/issues/1517),
[ADR-132](../../decisions/132-tool-output-continuation.md),
[shell rendering](../../../crates/talos-tools/src/bash_tool.rs) and
[exec rendering](../../../crates/talos-tools/src/exec_tool.rs).
