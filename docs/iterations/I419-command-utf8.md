# I419 Preserve command text through capture and display

> Document status: Review
> Published plan date: 2026-12-25
> Planned objective: Preserve valid UTF-8 in redirected PowerShell text and bounded shell and exec diagnostics.
> MVP deliverable: A Talos CLI run showing Chinese output and error text, intact truncated text, correct byte loss and usable continuation.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | I419 validate command text from the foreground shell and exec through the CLI and bounded model output |
| Claimed At | 2026-12-25 |
| Source Issue | #1516 and #1517 |
| Governance Claim PR | #1520 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The maintainer requested delivery of #1516 and #1517 and delegated verified merges. Require independent technical, API and security review for the command and sandbox boundaries. Record the decision separately under the shared account. |
| Implementation PR | Not started |
| Last Updated | 2026-12-26 |
| Handoff / Release Condition | Close each Story against its own acceptance and merged implementation evidence. |

[#1520](https://github.com/wjhuang88/talos/pull/1520) established ownership and activation on main at `b3cc93ff6`.

## Selection on 2026-12-25

At `0ebd2a9cc` the 410 numbered iterations include I164 and I404 paused,
I249 planned and deferred, and I277, I302 and I318 retained in Review.
The preceding I418 record reconciles #1512 at `79d2f0c41`. Keep I324
decision-blocked on Git. No separate Blocked header. Preserve the unrelated
I340, I363 and I417 assignments and #1089, #1473, #1510, #1445 and #1518.
The maintainer requested both command fixes alongside that work. They
share one foreground output path and one assigned iteration. No overlapping
command text claim was found.

The two independent Stories registered in #1519 have no parent. Both
are ready for the checks below. I383 provides bounded capture and paging.
I384 provides the supervised Windows launch and detached test host.
The Windows locale at the reporting site remains unverified.

## Execution and validation

1. After the claim reaches main, exercise the [TOOL-033 acceptance](../backlog/active/TOOL-033-utf8-capture-boundaries.md#acceptance)
   for [#1517](https://github.com/wjhuang88/talos/issues/1517). Test the
   original loss, exact limits, ordinary chunk splits, invalid bytes,
   unjoined segments and byte-for-byte pipeline input. Check observed
   command steps and read back retained text through the CLI.
2. For [#1516](https://github.com/wjhuang88/talos/issues/1516), use
   [TOOL-032](../backlog/active/TOOL-032-windows-powershell-output.md#acceptance)
   to check native bytes and projected text. Use child-local redirected
   writers. Keep the PowerShell 5.1 requirement of [ADR-057](../decisions/057-windows-powershell-process-boundary.md).
   Refuse failed preparation without executing a second command.
   The [framework source](https://github.com/microsoft/referencesource/blob/main/mscorlib/system/console.cs)
   shows why changing the shared console code page is unsuitable.
   [$OutputEncoding](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_character_encoding?view=powershell-5.1)
   alone does not configure PowerShell's own text writers.
3. Preserve permission checks, original command identity, Job lifecycle,
   budgets, exits and [ADR-132](../decisions/132-tool-output-continuation.md).
   No background protocol, release, plugin work or new runtime dependency.
   Test the actual Talos executable in an isolated workspace with a local
   test peer. Update [README](../../README.md), [中文说明](../../README.zh-CN.md),
   Story and iteration records, indexes, Board, matrix and Issues.
4. Use pinned Rust 1.99.0, focused locked tests, MSVC checks with tests
   via `cargo xwin`, both governance validators, `./scripts/release_preflight.sh`,
   native Windows CI and independent API, technical and security reviews.
   Verify exact commits, feedback, ownership and merge tree before merge.
   Append results here. Keep any gaps on their own issue. Resume from
   the first incomplete check after verifying main and claims. Revert the
   affected change through review on regression. No automatic rerun.

## Candidate on 2026-12-26

The two fixes share one capture path. [TOOL-033](../backlog/active/TOOL-033-utf8-capture-boundaries.md#candidate-on-2026-12-26)
separates raw pipe data from display boundaries.
[TOOL-032](../backlog/active/TOOL-032-windows-powershell-output.md#candidate-on-2026-12-26)
prepares only the foreground PowerShell child's text writers. Existing
public methods continue to return their original types. The separate
capture result carries the cut positions through process cleanup.

The pinned Linux tests passed for `talos-sandbox` (50 tests and 2 doc tests),
`talos-tools --features shell` (182) and `talos-agent` (850).
The real CLI in a temporary workspace received one approval for the
command and four for reading its retained output. No page split a valid
UTF-8 character or replayed the command. A local comparison of 43 commands
on PowerShell 7.7.1 matched the unwrapped exit codes. That comparison
cannot establish Windows PowerShell 5.1 behavior.

Run both governance checks, the locked workspace preflight, MSVC checks
including tests and native CI. Review the same-host Windows byte evidence
and the actual CLI round before acceptance. Require independent technical,
API and security review of the submitted commit. Both issues remain open
until the merged implementation and evidence are recorded.
