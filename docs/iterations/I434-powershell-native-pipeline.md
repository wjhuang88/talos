# I434 Native output and exit status in PowerShell pipelines

> Document status: Complete
> Published plan date: 2026-12-29
> Planned objective: Preserve the PowerShell result and help Windows users read native command output through a pipeline.
> MVP deliverable: The Talos CLI shows known UTF-8 text, shell status and the limits of native exit attribution after stderr merging and filtering.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | I434 verify foreground PowerShell pipeline text and attributable status through the Windows CLI |
| Claimed At | 2026-12-29 |
| Source Issue | #1557 |
| Governance Claim PR | #1584 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The [independent reviews](https://github.com/wjhuang88/talos/pull/1591#issuecomment-8188391821) and [delegated maintainer decision](https://github.com/wjhuang88/talos/pull/1591#issuecomment-8188402659) cover `e6a0790ea` against `8baa2f3e0`. All 17 applicable checks passed on the candidate. |
| Implementation PR | #1591 |
| Last Updated | 2026-12-29 |
| Handoff / Release Condition | Close #1557 once both completion records reach main. No release. |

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

The maintainer authorized this parallel Work Slice on 2026-12-29.
Rechecked at `2bf91603d`. #1573 merged and #1582 tracks the unrelated
I428 closeout. [#1584](https://github.com/wjhuang88/talos/pull/1584)
proposes the Story and iteration together. Limit pushes, reviews,
comments and merges to #1557 and its associated PRs. No release.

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

## Candidate checkpoint

The claim merged in [#1584](https://github.com/wjhuang88/talos/pull/1584)
at `00916697ea8a3e8172663a1d4379b6f43cc30d09`. Rechecked at
`91ca8cba4` after #1574 and I435. Neither changes this Work Slice.

- On Linux x86_64, PowerShell 7.7.1 controls covered CP936 and CP65001,
  UTF-8 and GBK bytes, both stderr choices, exits 0 and 7 and all four
  command shapes. The 64 default results matched the earlier bootstrap.
  The 16 explicit UTF-8 runs matched the isolated CP65001 controls.
  Separate probes showed a successful final command after native 7 and
  a failed final command after native 0. These are comparison data only.
- Before updating [inventory](../../crates/talos-tools/src/process_boundary/native_inventory.rs)
  entries 0, 4 and 5 an independent Agent reviewed the launcher, foreground
  adapter and bootstrap blobs `d3ffad798`, `9964541cb` and `45b8dbea0`.
  No new unsafe operation or handle transfer. Preserve the suspended Job,
  stream handles, cancellation, deadlines and confirmed cleanup.
- The original admission check accepted an invalid encoding field. The
  regression now rejects unsupported calls before dispatch. Pinned Linux
  focused checks passed 197 shell package tests, ten preview tests and
  the real CLI continuation test. Locked MSVC checks included tools with
  shell and all features, Agent and CLI tests. Strict MSVC library Clippy
  passed. Extra strict all-feature test Clippy found existing findings in
  `i423_search_dispatch.rs`, `proxy_snapshot_tests.rs` and Git
  `config_state_tests/parsing.rs`. Leave those to Search and Git owners.
- Require Windows PowerShell 5.1 raw
  streams, object types, separate status probes, private console checks
  and real CLI continuation in CI. Keep #1557 open until implementation
  and owner closeout have merged and the trees match.

### Synchronization with I436

Candidate [#1591](https://github.com/wjhuang88/talos/pull/1591) at
`aae31b666` passed [independent reviews](https://github.com/wjhuang88/talos/pull/1591#issuecomment-8185356775)
and local governance checks. In the initial Linux preflight, two unchanged
checkpoint history tests failed at preparation and recovery. Both passed
alone on the same binary and in the unchanged full rerun of 6,533 tests.
The cause is unconfirmed.

[#1590](https://github.com/wjhuang88/talos/pull/1590) introduced I436 at
`0e9a66ce4` during [CI](https://github.com/wjhuang88/talos/actions/runs/52519869104).
Keep both index entries. The combined tree preserves each product file.
Resume with fresh governance, preflight, review and native CI on the
synchronized head.

### Windows fixture correction

On `0993ff59f`, the [Windows run](https://github.com/wjhuang88/talos/actions/runs/52522199051/job/162496152230)
passed the CLI round, admission, compound command, explicit exit and
timeout checks. The first default shell in the attached fixture reported
437 instead of 936 **before** the explicit child started. The detached
matrix never ran. The log did not record the parent window handle.

A [hidden console](../decisions/134-windows-command-console.md#i434-private-console-for-native-utf-8)
alone did not establish that the test host would take the attached path.
The launcher uses [GetConsoleWindow](https://learn.microsoft.com/en-us/windows/console/getconsolewindow)
to choose that path. Separate the two tests. Only the attached fixture
uses PowerShell `Start-Process` with hidden window and redirected files
to request a [new console](https://learn.microsoft.com/en-us/windows/console/creation-of-a-console).
The [PowerShell 7.1.7 implementation](https://github.com/PowerShell/PowerShell/blob/v7.1.7/src/Microsoft.PowerShell.Commands.Management/commands/management/Process.cs#L2386-L2423)
illustrates the flags. Require a non-null window on 5.1, then a fresh
default shell for each CP936 reading to avoid the [Framework cache](https://github.com/microsoft/referencesource/blob/main/mscorlib/system/console.cs#L594-L610).
Fail the test if setup fails. No change to production or native inventory.

Integrated the independent I433 language work from #1586 at `aeed4ed77`.
Keep #1557 in Review pending the complete matrix, isolation, full CI and
independent reviews of the new head.

## Verified merge

Completion Commit: f3a87ddfeb262de6442aca638625758ab7d911d4

[PR #1591](https://github.com/wjhuang88/talos/pull/1591) merged after
[17 applicable checks](https://github.com/wjhuang88/talos/actions/runs/52532195747)
passed on `e6a0790ea2d33fc57fb76a2ac0c6fe7f52dd4c22`.
The tested base was `aeed4ed77`. [#1592](https://github.com/wjhuang88/talos/pull/1592)
then changed seven I433 documents. Both reviewers verified the combined
tree against `8baa2f3e0` and the same implementation patch. The merge
parents match that base and candidate. The merged tree matches
`838ef8d37385e30d07276d8ca921515c6a9e1f8d`.
The two governance validators, skill and local links passed with two
existing Search claim warnings. The pinned Linux preflight passed
6,533 unfiltered tests and both external fixtures. Locked MSVC checks
covered the corrected shell and all-feature tests.

The [Windows job](https://github.com/wjhuang88/talos/actions/runs/52532195747/job/162530132030)
recorded the candidate SHA and the [64 native pipeline results](../backlog/active/TOOL-034-powershell-native-pipeline.md#verified-merge).
The corrected attached host had a non-null window handle. Three fresh
default shells reported CP936 before, during and after the private CP65001
child. The separate detached host had no console window. Compound scripts,
stale native status, explicit exit 17, stderr on success, invalid input,
timeout, cancellation and Job cleanup passed. The direct-child timeout
walkthrough and the Job grandchild cleanup test check separate guarantees.

The [real CLI](../../crates/talos-cli/tests/responses_agent.rs) used a
loopback model. It showed the original command and UTF-8 option for
approval. A marker verified that the native producer ran once. The
1,200,000 bytes of stdout lost 151,428 bytes at capture. Each preview
stayed within 4,000 bytes. Four separately authorized reads sampled
`0..3742`, `524581..528325`, `528325..532069` and `1048939..1049038`
of the 1,049,038-byte retained report. They verified the original source,
the capture gap, continuation, Chinese stderr and final shell status.

Close #1557 after confirming both owner records on main. No deferred
acceptance, release or changes to #1516. For a regression, retain the
failing inputs and environment, then review a rollback of the option
and private launch together.
