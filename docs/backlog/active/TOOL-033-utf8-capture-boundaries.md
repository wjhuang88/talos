# TOOL-033 UTF-8 boundaries in truncated command output

Status: Complete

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
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | TOOL-033 render UTF-8 safely at bounded shell and exec capture gaps and verify source loss, rendered ranges and continuation |
| Claimed At | 2026-12-25 |
| Source Issue | #1517 |
| Governance Claim PR | #1520 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The [independent reviews](https://github.com/wjhuang88/talos/pull/1522#issuecomment-8084955105) and [delegated maintainer decision](https://github.com/wjhuang88/talos/pull/1522#issuecomment-8084969837) cover `d22575dc9` on main. All 12 applicable checks passed. |
| Implementation PR | #1522 |
| Last Updated | 2026-12-26 |
| Handoff / Release Condition | Confirm intact code points, exact omission counts, unchanged pipeline bytes and correct page offsets. |

[#1520](https://github.com/wjhuang88/talos/pull/1520) established ownership and activation on main at `b3cc93ff6`.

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

## Candidate on 2026-12-26

The [capture buffer](../../../crates/talos-sandbox/src/command_stream.rs)
keeps at most three omitted bytes beside each cut. It excludes a fragment
from diagnostics only when the adjacent bytes establish a valid code point.
The raw prefix passed to a downstream process stays unchanged. Malformed
input remains visible. Shell and exec use the same boundaries for rendered
ranges and byte loss.

A local Linux CLI run over 400,000 copies of `中` changed the loss report
from 151,424 to 151,428 bytes. Each 524,288-byte half displays 174,762
whole characters. The [CLI test](../../../crates/talos-cli/tests/responses_agent.rs)
checks the first page, both sides of the omission, the next page and the
final stderr and status against the expected UTF-8 bytes. Tool previews
and reads stay within 4,000 bytes. The marker file contains a single
write. See [I419](../../iterations/I419-command-utf8.md#verified-merge) for the
cross-platform results.

## Verified merge

Completion Commit: af1c393f618d1d6a8cfa0c7f8e1dbaca10d68c5a

[#1522](https://github.com/wjhuang88/talos/pull/1522) preserved 349,524 complete characters and reported 151,428
omitted bytes for the 1,200,000-byte sample. A separate local comparison
covered 706,680 capture cases. Malformed source bytes still produce a
replacement character. The [Windows CLI](https://github.com/wjhuang88/talos/actions/runs/51888436529/job/160425234367) and
[macOS preflight](https://github.com/wjhuang88/talos/actions/runs/51888436529/job/160435863968) passed the real command and continuation test.

The [Linux terminal runs](../../iterations/I419-command-utf8.md#verified-merge)
verified both the unmodified raw pipeline prefix and the shorter text
projection. A denied page or an invalid offset did not execute the
command again. Output budgets did not change.
