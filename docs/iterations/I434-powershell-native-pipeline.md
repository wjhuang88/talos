# I434 Native output and exit status in PowerShell pipelines

> Document status: Planned
> Published plan date: 2026-12-29
> Planned objective: Preserve the PowerShell result and help Windows users read native command output through a pipeline.
> MVP deliverable: The Talos CLI shows known UTF-8 text, shell status and the limits of native exit attribution after stderr merging and filtering.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Unclaimed |
| Responsible Actor | Not assigned |
| Executing Agent | Not assigned |
| Work Slice | I434 verify foreground PowerShell pipeline text and attributable status through the Windows CLI |
| Claimed At | Not applicable |
| Source Issue | #1557 |
| Governance Claim PR | Pending |
| Authorization Mode | Not applicable |
| Authorization Evidence | Not applicable |
| Implementation PR | Not started |
| Last Updated | 2026-12-29 |
| Handoff / Release Condition | A separate effective claim and activation are required before implementation. |

Claim and activation take effect together only when the finalized record
reaches main. Begin implementation on a separate branch from that merge
or later.

## Selection

At `7462a4d4f` the 425 numbered iteration files and the
[historical index](ITERATIONS-INDEX-pre-I170-closeout-2026-08-01.md)
leave I164 and I404 paused. Defer I249 and retain I277, I302 and
I318 in Review. I324 stays active with its Git decision blocked.
No separate Blocked header. Preserve I363, I424, I428 and I433 with
their existing owners. No overlap with #1445, #1541, #1573 or #1574.
Recheck the shared records and other open PRs before merging.

[TOOL-034](../backlog/active/TOOL-034-powershell-native-pipeline.md)
is a standalone follow-up to [I419](I419-command-utf8.md#verified-merge)
registered in [#1558](https://github.com/wjhuang88/talos/pull/1558).
[I383](I383-tool-output-continuation.md) supplies bounded continuation.
[I384](I384-windows-console-visibility.md) supplies the detached test
host. Keep #1516 closed. The Windows reporter's exact code page and
native exit remain unknown.

## Execution plan

Work mode: Standard. Deferred validation tracker: None.

Use an isolated worktree, up to three local build jobs and temporary
fixtures. Limit remote work to the issue, its PRs and repository CI.
No destructive operations, deployment, paid service or credential
changes. Checkpoint the claim, verified candidate and closure here.
Keep the previous behavior when a safe per-call choice is unavailable.
Retry transient checks with unchanged inputs. Revalidate any corrections
on the same PR. Resume from the last verified commit.

1. Exercise the [acceptance cases](../backlog/active/TOOL-034-powershell-native-pipeline.md#acceptance)
   on Windows PowerShell 5.1. Compare native bytes, objects and the
   unmodified tool invocation on the same machine. Keep diagnostic
   probes separate. Cover direct, merged, filtered and merged plus
   filtered output for UTF-8 and legacy producers, with and without
   stderr, on success and genuine native failure.
2. Evaluate explicit per-call decoding for known producers. Require
   isolation from shared consoles, the [ADR-057](../decisions/057-windows-powershell-process-boundary.md)
   command boundary and the [ADR-068](../decisions/068-windows-job-object-process-ownership.md)
   cleanup guarantee. If safe decoding cannot be established, guide
   callers to direct `exec` and [retained output](../decisions/132-tool-output-continuation.md).
   Never guess an encoding or rerun the command. Keep shell status
   authoritative. Require a reliable source for any native code.
3. Check the original approval, single execution, compound commands,
   explicit exits, timeout, cancellation and bounded results. Verify
   the real CLI with a local test peer. Preserve public Rust APIs,
   permission boundaries, Unix behavior and background execution.
   No new runtime dependency or release.
4. Use pinned Rust, focused locked tests, `cargo xwin check --locked`
   with MSVC and tests, both governance validators and
   `./scripts/release_preflight.sh`. Require independent technical,
   API and security review, native Windows CI and a separate merge
   decision on the verified head. Check ownership, feedback and tree
   before merge.
5. Update [README](../../README.md), [中文说明](../../README.zh-CN.md),
   affected decisions, Story and iteration, indexes, Board, matrix
   and [#1557](https://github.com/wjhuang88/talos/issues/1557).
   Append evidence here. Keep failed checks open and resume at the
   first pending one. Revert the affected change through review if
   console isolation, status, approval or cleanup regresses.
