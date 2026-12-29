# TOOL-034 Native output and exit status in PowerShell pipelines

Status: Review

Source: [GitHub Issue #1557](https://github.com/wjhuang88/talos/issues/1557)

A Windows user can see garbled native output after a pipeline or stderr
merge, even when the final PowerShell writers emit valid UTF-8. A shell
exit of 1 alone cannot establish the child's exit code. This follow-up
keeps [TOOL-032](TOOL-032-windows-powershell-output.md) closed.

The report compares PowerShell 7.1.7 and 7.7.1 on Linux with controlled
code pages. The original Windows version, code page and native status
are unknown. The [foreground script](../../../crates/talos-tools/src/process_boundary/foreground.ps1)
at `ba196b881` sets the final writers. Native decoding earlier in the
pipeline still needs a Windows PowerShell 5.1 control.

Product Story · No parent · [I434](../../iterations/I434-powershell-native-pipeline.md)

## Acceptance

1. Given a console-less Windows PowerShell 5.1 foreground tool, compare
   direct invocation, stderr merge, a pipeline and both together. Use
   known UTF-8 and legacy bytes, stdout alone and both streams, and
   native exits 0 and 7. Record version, code page, bytes, pipeline
   objects and tool results. Measure unmodified shell status separately
   from any diagnostic probe.
2. When the encoding is reliable, evaluate an explicit per-call policy.
   Otherwise document direct `exec` and output continuation. Avoid shared
   console changes, code-page guesses and attempts to reverse arbitrary
   decoded text.
3. Preserve shell success and failure. Report native status separately
   only when attributable to this invocation. Otherwise mark it unknown.
   Neither stderr nor a stale `$LASTEXITCODE` determines pipeline success.
   Preserve the approved command, one execution, cancellation and cleanup.
4. Given a mixed script, an explicit shell exit, a failed command or
   a timeout, verify the user sees the shell result and no invented
   native code. Exercise the actual CLI, including approval and reading
   retained output without executing the source again.

Keep the [I419](../../iterations/I419-command-utf8.md) redirected writers,
[Job ownership](../../decisions/068-windows-job-object-process-ownership.md),
[console isolation](../../decisions/134-windows-command-console.md) and
[continuation limits](../../decisions/132-tool-output-continuation.md).
No background, Unix, shell selection, grant expansion or release changes.
Document verified behavior and limits in the [English](../../../README.md)
and [Chinese](../../../README.zh-CN.md) guides. Keep unresolved checks
here and in I434. Claim and activation require the finalized merge into main.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | Windows foreground PowerShell native pipeline decoding and status reporting |
| Claimed At | 2026-12-29 |
| Source Issue | #1557 |
| Governance Claim PR | #1584 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The sole maintainer authorized parallel work on #1557, independent Agent reviews, PRs and delegated merges after CI and review. Require separate merge decisions and independent security review of protected changes. |
| Implementation PR | Not started |
| Last Updated | 2026-12-29 |
| Handoff / Release Condition | Keep #1557 open until the Windows evidence, implementation and closure records reach main. |

## Required reads

Read [#1557](https://github.com/wjhuang88/talos/issues/1557),
[I419](../../iterations/I419-command-utf8.md),
[ADR-057](../../decisions/057-windows-powershell-process-boundary.md) and
[ADR-132](../../decisions/132-tool-output-continuation.md).

## Candidate on 2026-12-29

Claim [#1584](https://github.com/wjhuang88/talos/pull/1584) took effect
at `00916697e`. The [Windows adapter](../../../crates/talos-tools/src/process_boundary/windows_foreground.rs)
and [bootstrap](../../../crates/talos-tools/src/process_boundary/foreground.ps1)
pair the opt-in `native_output_encoding` value `"utf-8"` with a private
console. The [tool](../../../crates/talos-tools/src/bash_tool.rs) validates
the option and adds a separate exact Execute resource. The shell owns
the reported status. A native exit remains unknown under PowerShell.
Direct `exec` has a supervised per-step exit code. See the
[decision](../../decisions/057-windows-powershell-process-boundary.md#i434-native-pipeline-decoding-and-status)
and [preview](../../../crates/talos-agent/src/tool_output.rs).

The [Windows matrix](../../../crates/talos-tools/src/process_boundary/native_pipeline.rs)
checks producer bytes, direct status, unmodified shell results and separate
probes. The [CLI test](../../../crates/talos-cli/tests/responses_agent.rs)
checks single execution, command and option approval, bounded output, and
four authorized reads. Keep the issue open for the [I434 checks](../../iterations/I434-powershell-native-pipeline.md#candidate-checkpoint),
independent review, Windows evidence and verified merges.
