# I419 Preserve command text through capture and display

> Document status: Complete
> Published plan date: 2026-12-25
> Planned objective: Preserve valid UTF-8 in redirected PowerShell text and bounded shell and exec diagnostics.
> MVP deliverable: A Talos CLI run showing Chinese output and error text, intact truncated text, correct byte loss and usable continuation.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | I419 validate command text from the foreground shell and exec through the CLI and bounded model output |
| Claimed At | 2026-12-25 |
| Source Issue | #1516 and #1517 |
| Governance Claim PR | #1520 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The [independent reviews](https://github.com/wjhuang88/talos/pull/1522#issuecomment-8084955105) and [delegated maintainer decision](https://github.com/wjhuang88/talos/pull/1522#issuecomment-8084969837) cover `d22575dc9` on main. All 12 applicable checks passed. |
| Implementation PR | #1522 |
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

The candidate required both governance checks, the locked workspace
preflight, MSVC checks including tests, native CI, a same-host Windows
comparison, a real CLI round and independent technical, API and security
review. Keep both issues open until their evidence reaches main.

## Verified merge

Completion Commit: af1c393f618d1d6a8cfa0c7f8e1dbaca10d68c5a

[#1522](https://github.com/wjhuang88/talos/pull/1522) merged `d22575dc9452a403b3f01793ff97cf5227e836fb` on 2026-12-26.
Both parents and tree `6dfad9aca9229ea5d48a872e69a2c1991f443c51` matched
the pre-merge calculation. The [workflow](https://github.com/wjhuang88/talos/actions/runs/51888436529)
passed 12 applicable checks on attempt 2. Linux locked
preflight passed 6,364 unfiltered tests. The pinned MSVC cross-checks
included tests. Both governance checks passed with two prior Search warnings.

- [Windows](https://github.com/wjhuang88/talos/actions/runs/51888436529/job/160425234367) recorded the same-host 5.1 control and UTF-8
  candidate in [TOOL-032](../backlog/active/TOOL-032-windows-powershell-output.md#verified-merge).
  The normal exit and direct-child timeout walkthrough passed.
  `shell_utf8_preview_and_continuation_through_real_cli` approved one
  command and four reads. The byte ranges were
  `0..3742`, `524602..528346`, `528346..532090`, `1048960..1049025` of 1,049,025.
  The marker showed one execution. Each tool preview stayed within
  4,000 bytes. The OpenAI adapter can prepend its existing error label.
- In a private Linux TUI, `exec cat source` omitted 9,234 of 42,000
  source bytes. Three authorized reads matched the rendered report.
  In a separate `cat source | wc -c` pipeline the consumer received all
  32,768 captured bytes. The display retained 32,766 whole-character
  bytes. See [TOOL-033](../backlog/active/TOOL-033-utf8-capture-boundaries.md#verified-merge).
- The [first macOS attempt](https://github.com/wjhuang88/talos/actions/runs/51888436529/job/160425234358)
  passed the CLI test and later failed the unchanged durable fork
  recovery assertion. Zero intents retired after lock drop where one
  was expected. The isolated Linux test and [macOS rerun](https://github.com/wjhuang88/talos/actions/runs/51888436529/job/160435863968)
  passed. The log does not distinguish lock contention from a storage
  error. Keep the [existing diagnostic follow-up](../tasks/2026-11-08-tool-routing-guidance.md#remote-verification-and-residual)
  with session recovery. No assertions or deadlines changed.

Separate the measured writer encoding, raw capture and rendered report
when diagnosing future output issues. Revert the affected change through
review for a regression. No background or release behavior changed.
