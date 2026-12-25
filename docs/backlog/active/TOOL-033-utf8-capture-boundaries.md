# TOOL-033 UTF-8 boundaries in truncated command output

Status: In Progress

Source: [GitHub Issue #1517](https://github.com/wjhuang88/talos/issues/1517)

The reporter reproduced replacement characters when a capture limit cut
through valid UTF-8 in a long Chinese string. `talos-tools` decodes retained
segments separately at a gap. This can occur with UTF-8 input on any platform.
[PowerShell diagnostic encoding](TOOL-032-windows-powershell-output.md) is
tracked separately.

Product Story · No parent · [I419](../../iterations/I419-command-utf8.md)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | TOOL-033 render UTF-8 safely at bounded shell and exec capture gaps and verify source loss, rendered ranges and continuation |
| Claimed At | 2026-12-25 |
| Source Issue | #1517 |
| Governance Claim PR | #1520 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The maintainer requested delivery of #1516 and #1517 and delegated verified merges. Require independent technical, API and security review for the command and sandbox boundaries. Record the decision separately under the shared account. |
| Implementation PR | Not started |
| Last Updated | 2026-12-25 |
| Handoff / Release Condition | Confirm intact code points, exact omission counts, unchanged pipeline bytes and correct page offsets. |

Ownership and activation take effect only on merge of [#1520](https://github.com/wjhuang88/talos/pull/1520) to main.

## Acceptance

1. For full streams and ordinary read splits, preserve the existing
   decoding of valid and malformed input. For a gap, handle the retained
   prefix and rolling suffix independently. Omit only incomplete code
   points at the cut. Keep genuine invalid data visible under lossy
   decoding. Cover Chinese text, emoji, aligned cuts and prefix-only pipes.
2. Account for all omitted source bytes in diagnostics and preview metadata.
   Check stdout and stderr independently, including shell line endings,
   exec pipeline steps and sandbox diagnostics. Verify that rendered ranges
   address the actual report and continuation advances on UTF-8 boundaries.
3. Reproduce the 400,000-character report. Exercise the real binary. Keep
   capture limits, raw pipe data, memory budgets, permissions and the
   no-replay rule. [#1338](TOOL-028-tool-output-continuation.md) stays closed.

Document verified behavior and limits in the [English](../../../README.md)
and [Chinese](../../../README.zh-CN.md) guides. Keep unresolved acceptance
on this issue until the implementation and evidence reach main.

## Required reads

Review the [report](https://github.com/wjhuang88/talos/issues/1517),
[ADR-132](../../decisions/132-tool-output-continuation.md),
[shell rendering](../../../crates/talos-tools/src/bash_tool.rs) and
[exec rendering](../../../crates/talos-tools/src/exec_tool.rs).
