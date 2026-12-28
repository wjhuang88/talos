# CI workflow gates

Status: Complete

Completion Commit: cfd4ad0c0bdd51399166b1b21115b25abf1bf65c

Keep failed prerequisites from running dependent tests. Preserve the native
platform checks and reduce repeated work on documentation and SDK changes.
This infrastructure task has no product acceptance or release authority.

## Selection on 2026-12-26

At `6e26c9214`, the 412 numbered owners leave I164 and I404 paused,
I249 planned, I277, I302 and I318 in Review, and I324 decision-blocked.
Keep I340, I363, I417 and I420 with their actors. Leave #1089, #1445,
#1473 and #1510 in place, including the Desktop test concurrency proposal
and Search observation. Keep #1521's Linux language checks. The completed
routing and reporting tasks do not own these repairs. No iteration is activated.

## Execution

Use Standard mode with no deferred tracker. The maintainer requested these
repairs and authorized registration, separate branches, independent review
and merge after CI. Use the existing runners, pinned toolchain and locked
dependencies. No paid services, rule changes, product edits, history deletion,
publication or deployment. The plugin repository owns its own orchestration.

1. After the claim reaches main, test the routing and failure cases, then
   update CI and its scripts. Keep remote reconciliation and governance as
   prerequisites. Preserve diagnostics and required checks. Bound waits,
   remove duplicate work, and require full validation on ambiguous changes.
2. Validate preview-only defaults, preservation of active workflow evidence,
   the five CLI artifacts and optional Test Kit before publication, and the
   site before upload. Use fixtures only. Keep tag and release authority intact.
3. Reconcile the testing and collaboration guides and platform map. Run both
   governance validators, targeted regressions and locked preflight. Verify
   independent review, exact PR checks and concurrent changes before merge.
   Close here and in the [Board](../BOARD.md) using the merged commit.

Use a separate checkout and one implementation PR. If a step fails, retain
the example, fix and rerun it before continuing. Record any blocked check
and the next command here. Revert through a reviewed PR if necessary.

## Candidate validation

The candidate keeps the reconciliation and governance dependencies. Windows
normal steps now require prior success. The SDK verifier checks the named
subset on each platform. Linux retains its session tests and language checks.
The target classifier selects the optional matrices and Ubuntu documentation
route. Only a verified full PR may supply release evidence.

Use the [routing and fixture checks](../sop/TESTING.md#pull-request-ci-routing),
project governance, collaboration validation and `./scripts/release_preflight.sh`.
Review the five-platform CLI and Kit contract against the plugin repository.
Use synthetic inputs for maintenance, publication and deployment checks. Verify
the resulting job set and independent review on the implementation PR. Close
with the existing merge commit and the PR number after validation.

## Windows Desktop scheduling on 2026-12-27

The maintainer added one CI adjustment to #1528 after two Windows Desktop
failures. Keep [I404](../iterations/I404-signed-store-locks.md) paused and
its claim released. Adopt the Windows Desktop test scheduling proposed in
[#1445](https://github.com/wjhuang88/talos/pull/1445) independently here.
Leave that branch and all signed-store code untouched.

On `0d267a77b`, both the [first run](https://github.com/wjhuang88/talos/actions/runs/52046864537/job/160929187965)
and [failed-job retry](https://github.com/wjhuang88/talos/actions/runs/52046864537/job/160962264085)
reached `process_started` in the Auto approval case. The 15-second watchdog
expired before a tool result. Both runs passed the other 126 tests. On a
local Windows host the case passed three times in isolation. Two default
and two single-thread runs each passed the same 127 names. These observations
do not identify the cause of the hosted timeout.

Use the Rust [test harness](https://doc.rust-lang.org/book/ch11-02-running-tests.html#running-tests-in-parallel-or-consecutively)
to run only the Windows Desktop test cases consecutively. Keep all tests,
internal concurrency, watchdogs, job limits, Clippy and other jobs intact.
Verify the configured commands and compare test names on the updated base.
Reconsider this setting when the process and persistence fixtures can run
together reliably on the hosted Windows runner.

The [Windows workspace](https://github.com/wjhuang88/talos/actions/runs/52046864537/job/160929187946)
failed during the large fork refusal fixture's intent setup. The identity
custody check failed before the compaction assertion. The WAL probe and
failure log uploads ran. Dependent tests stayed skipped. The isolated case
passed three times locally and all 431 Session tests passed together. The
[workspace retry](https://github.com/wjhuang88/talos/actions/runs/52046864537/job/160962263770)
passed on the same revision. No Session change or root-cause claim follows
from that retry. The Windows summary remained red because Desktop failed.

## Verification on 2026-12-27

[PR #1528](https://github.com/wjhuang88/talos/pull/1528) merged the reviewed
head `685e95c2ffa81b6979361dd58febbceb694192d2` against
`58ac3a645e80180d1f5e333df35384108615247c`. The merge preserved
the reviewed tree. The [review record](https://github.com/wjhuang88/talos/pull/1528#issuecomment-8123776253)
distinguishes the independent agent's technical, security and API assessment
from the sole maintainer's authorization under a shared account.

All 22 jobs passed on the first [run for that head](https://github.com/wjhuang88/talos/actions/runs/52121108366).
The two native workspaces, three Desktop jobs and five targets each for
Computer and Test Kit passed. [Windows Desktop](https://github.com/wjhuang88/talos/actions/runs/52121108366/job/161166828870)
passed all 130 tests, including Auto, with no ignored or filtered cases.
The names matched two default and two serial local runs on the same Rust
tree and a final serial run on the reviewed head. This confirms coverage
and one successful hosted run. The cause of the earlier timeouts remains
unknown. [Windows workspace](https://github.com/wjhuang88/talos/actions/runs/52121108366/job/161166828845)
passed its tests, WAL diagnostic and subsequent checks.

The [first main push](https://github.com/wjhuang88/talos/actions/runs/52130049936)
selected the reduced route. Reconciliation and both governance checks
passed. The next push from #1530 superseded the run during documentation
and installer checks. Those jobs were cancelled and the summary failed.
The installer step passed but the cancelled job and skipped tests do not
count as successful jobs.
Read-only verification of the merge with and without the prior main SHA
returned the full PR run in both cases.

The [next push](https://github.com/wjhuang88/talos/actions/runs/52130355028)
lacked the #1536 registration. Reconciliation failed, 11 jobs stayed
skipped and both summaries failed. Replaying the report counted one
governance failure. [#1537](https://github.com/wjhuang88/talos/pull/1537)
owned that registration separately. After the branch included the current
validation scripts, its [six selected checks](https://github.com/wjhuang88/talos/actions/runs/52131297321)
passed.

Local checks used Rust 1.99.0 with locked dependencies. The untagged
preflight passed 6,458 tests with one existing ignore. Both governance
validators, native PowerShell governance, 63 Linux script tests, 14 Linux
lease tests, five installed language checks and 45 named SDK, replay,
profile and storage checks passed. The platform guide covers 24 members
and 42 declared features. The two existing collaboration warnings remain.

Local WSL runs used wide process output, four Rust test threads and
synchronous temporary writes for Session with directory synchronization
elsewhere. These settings made it possible to repeat the local checks after
truncated process output and filesystem-sensitive history failures. An intermittent
long-history failure was not attributed to a product change. Product code stayed
unchanged. No test assertion or deadline was relaxed. Cleanup, release and site deployment
checks used fixtures. No history was deleted or release published.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | Talos CI prerequisites, routing, workflow maintenance and artifact checks |
| Claimed At | 2026-12-26 |
| Source Issue | None |
| Governance Claim PR | #1524 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Maintainer requires independent agent review and passing CI before merge. The maintainer also authorized serial Windows Desktop testing in #1528. The shared account records the merge decision separately. |
| Implementation PR | #1528 |
| Last Updated | 2026-12-27 |
| Handoff / Release Condition | Record the merged checks and evidence here or hand off the remaining checks explicitly. |

[#1524](https://github.com/wjhuang88/talos/pull/1524) established the assignment on main.
