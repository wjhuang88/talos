# I427 Computer access from ordinary tasks

> Document status: Complete
> Published plan date: 2026-12-28
> Planned objective: Resolve and approve an application for one user task.
> MVP deliverable: An installed Talos TUI and a minimal Rust SDK host complete a semantic edit through shared task consent.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | I427 / COMPUTER-006 task access, application resolution, scoped approvals and revocation in ordinary TUI chat and the Rust SDK |
| Claimed At | 2026-12-28 |
| Source Issue | #1546 |
| Governance Claim PR | #1555 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The sole maintainer delegated #1546 on 2026-12-28. See the [independent Agent technical, permission, security and API reviews](https://github.com/wjhuang88/talos/pull/1561#issuecomment-8148809427) and [separate delegated decision](https://github.com/wjhuang88/talos/pull/1561#issuecomment-8150023950) for #1561. |
| Implementation PR | #1561 |
| Last Updated | 2026-12-28 |
| Handoff / Release Condition | Verified the merged TUI and SDK on isolated Linux x86_64 GNU. Helper and OS adapter work stays with talos-plugins#10. No release. |

The finalized claim and activation take effect together on main. Start
implementation from that merge or later. Preserve this plan and append
execution evidence.

## Selection

At `04f34919c`, checked 418 numbered iteration files. Retain I164 and
I404 paused, I249 Planned and deferred, I277, I302 and I318 in Review,
I324 blocked on Git policy and I363 with its Git owner. No separate
Blocked header. Leave I423 Search (merged, closeout #1554), I424 Vertex,
I425 Go and I426 compaction with their owners. The maintainer requested
#1546 in an independent worktree alongside these scopes. No overlap with
open #1445, #1541 or #1554. Recheck shared Agent and index files at merge.
The earlier #1547 registered the request only. Select just the
[COMPUTER-006 Story](../backlog/active/COMPUTER-006-task-access.md#required-reads)
after completed I412. This new objective leaves the manual baseline intact.

## Execution contract

Standard mode. Deferred validation tracker is None. On 2026-12-28 the
maintainer authorized the full #1546 cycle in an isolated worktree,
GitHub branches, PRs and Issue updates, independent Agent technical,
security and API reviews and delegated merges and closeout after the
required checks. One maintainer account is available. Record reviewer
identity limits and each maintainer decision separately.

Follow [ADR-164](../decisions/164-computer-task-access.md) and all five
[acceptance rows](../backlog/active/COMPUTER-006-task-access.md#acceptance).
Use the pinned toolchain, bounded local builds and disposable profiles,
a loopback model and isolated Linux desktop within this task window. No
paid services, real user desktop, migration, deployment, destructive
operations, release or plugin changes. Each item depends on the last.

| ID | Output and verification | Failure and recovery |
|---|---|---|
| A | Test original arguments, private provider handling, Agent turn ownership, Tools task policy and SDK events. Check denial, expiry, steering, stop and stale replies. | Fail closed. Keep existing manual and injected tools working. |
| B | Connect the CLI and ordinary TUI, verify prompts, local status and teardown. Drive the installed TUI and minimal SDK host with a real helper, inspect actual controls and count writes independently. | Retain pending writes and require manual reconciliation. No automatic retry. |
| C | Update the English and Chinese READMEs, Computer guide, Runtime SDK contract and architecture. Run focused locked tests, MSVC test cross-check, both validators and full untagged release preflight. | Correct locally and repeat affected checks. Keep limitations with this Story. |
| D | Update owners before indexes and Board, review the staged diff, obtain exact-head CI and independent technical, API and permission/security reviews. Verify scope, feedback, merge parents and tree. Close from an existing implementation SHA and synchronize #1546. | Retry transient infrastructure failures on the same head. Revalidate changed candidates. Revert a failed route through review. |

Checkpoint here after each phase. Resume at the next unverified gate
using the last verified commit. Keep incomplete work in Review or Blocked.

## Baseline observation

At `04f34919c`, a disposable PTY ran the locked workspace test build of
`talos --tui --no-init --no-context` with Xvfb, private D-Bus, GTK 4 and
a loopback Chat Completions fixture in a separate network namespace. The
ordinary Chinese request from #1546 reached the model with 48 tools and
no Computer. Explicit manual selection exposed 49 tools. Five operation
reviews led to one SetTextContents call, the intended Unicode value on
independent GTK readback, the sibling unchanged and no helper remaining.
The next request had 48 tools. This measures the existing gap and the
manual control using the local GNU package recorded in [I412](I412-tui-computer.md).

Before finalizing [#1555](https://github.com/wjhuang88/talos/pull/1555)
the target advanced to `1d0f13fae`. Retain I423 Complete after #1554.
The Search closeout changed documentation only. Locked workspace check,
Clippy and tests passed on the same product tree with Rust 1.99.0, 6,484
top-level passes and three nested passes. One existing Git test runs as
a child of its parent test. No implementation has started.

## Local acceptance

**A · 2026-12-28.** Verified the parents and tree of claim #1555 at
`ba196b881c58451fb09bde6760d7aa1bbc2b4670` on main. Created the
implementation branch from that merge in the independent worktree. The
target later advanced to `40a84e081` for the unrelated #1558 intake.
Retained its index entries. Original-byte tests reject duplicate names
and intents, paths, numeric PIDs, mixed shapes and unsupported effects.
The signed replay binds the original call. Task tests cover expired and
abandoned reviews, client backpressure, stale inventory and ambiguous
targets. An SDK setup binds to one live Agent identity. Steering withdraws
authority before the acceptance receipt. Hook changes, mixed batches
and a model trying another tool after refusal cannot execute it.

**B · 2026-12-28.** Installed `talos` with Rust 1.99.0 and
`cargo install --locked --offline --path crates/talos-cli --debug --bin talos`
under a disposable root. Built a second, independent Rust workspace
using RuntimeBuilder, the OpenAI provider, Core and Tools with just
`computer-helper`. Both used a loopback Chat Completions fixture, empty
executable search path for Talos, private home, network and PID
namespaces, Xvfb, private D-Bus and GTK 4. Used the [I412 local GNU
rebuild](I412-tui-computer.md#linux-acceptance) with SHA-256
`398a8cf50d447df3942d0489f644a71a9d92b066f18bcfc9ddc8b2472b7fb687`.
No paid provider, real desktop, user profile or downloaded native code.

Use one window with one editable control per test process. Start TestPad,
then OtherPad, then a second TestPad. Drive the TUI through a PTY and
the separate SDK host through user submissions and private events. Count
`SetTextContents` calls with an independent bus monitor. Read each GTK
control directly after every case. Check the journal, run directories
and helper processes. Counts below are per client and exclude package
setup and instance choices.

| Ordinary user submission | Private decisions | Actual writes |
|---|---:|---:|
| Single TestPad, inventory, Unicode replacement, close | 2 | 1 |
| Discussion, two help questions with a mistaken model call, no match or old ID | 0 each | 0 |
| Refuse the app, refuse the overwrite | 1, 2 | 0 |
| Try writing under inspection only | 1 | 0 |
| Expand inspection to replacement in the same app and decline the literal | 3 | 0 |
| Inspect TestPad then replace in OtherPad | 3 | 1 |
| Choose the second of two TestPads, excluding OtherPad | 2 | 1 |
| Attempt to overwrite with two windows or two editable controls in one window | 1 each | 0 |
| Take over after observation, then release the delayed provider response | 1 | 0 |
| Correct the instruction after observation and approve the new value | 3 | 1 |
| Terminate OtherPad and launch a namesake before the old response | 1 | 0 |
| Fresh session and setup with previous session ID | 0 | 0 |
| Interrupt after GTK applied the value and before the receipt | 2 | 1 |

Both clients produced exactly five writes. Approval paths, native
identities and raw replacement arguments stayed out of later requests
and saved history. The last write left a content-free marker. Refuse
recovery, read the application independently, then confirm recovery.
No additional write or remaining helper. The TUI exposed 48 tools
before setup, 49 during task access and 48 after disable or a new
conversation. Compat and TalosStrict also passed single replacement
and refusal in the installed TUI. The manual regression used five
approvals and one Unicode write with a second control unchanged.

In a separate run for each client, approve an overwrite, list and
observe again, and decline the second overwrite in that task. Three
decisions led to one write. The first value remained. A fresh task
approved one write in two decisions. Resubmission of that consumed
element reference caused no new review or write. The bus monitor and
control readback confirmed two writes in total per client.

The short setup command also passed offline with the exact verified GNU
package in the private cache. Declining the initial download installed
nothing. A wrong digest failed before activation. An unattended two-minute
TUI approval expired and six late digits caused no launch or write. A
separate paused-clock test reproduced a ready reply racing the timer in
[Tokio 1.53.1](https://docs.rs/tokio/1.53.1/src/tokio/time/timeout.rs.html#207-225).
An explicit deadline check on delivery now rejects that reply. The
[regression](../../crates/talos-tools/src/computer_host/local/task/tests.rs)
passed after the correction.

**C · Review.** Both READMEs, the [operator guide](../reference/COMPUTER.md#ask-in-ordinary-chat),
[SDK contract](../reference/RUNTIME-SDK-CONTRACT.md#computer-access-for-a-task)
and [architecture](../reference/ARCHITECTURE.md#computer-task-access)
describe the source build. Compiled the SDK example independently.
Focused locked checks passed across Core, Provider, Agent, Tools, CLI,
TUI and Runtime, including the existing injected tool. The MSVC test
cross-check passed for all seven with `cargo xwin check --locked --tests
--target x86_64-pc-windows-msvc`. One existing unused test function
warning remains. Interactive qualification is limited to Linux x86_64
GNU. No change to the producer, release or other platform claims.

The first untagged preflight passed at the local development checkpoint
with 6,500 top-level passes, three nested passes, all six external SDK
configurations and the SQLite fixture. Integrated the unrelated Go work
from #1556 at `731b9f468`. Compared all 48 paths with the saved changes
and retained the incoming Runtime feature and documentation updates.

On this base, 64 focused library and binary tests plus five integration
tests passed. Rebuilt and reinstalled the TUI, rebuilt the independent
SDK and repeated the private desktop checks above. The MSVC cross-check
also passed. The locked install warned about the existing yanked
`async-executor 1.14.0`. Kept the lock unchanged. Checked the changed
Markdown links and compiled the SDK example. An additional strict
Rustdoc check failed on seven Core links. Compared diagnostics from
`cargo doc --locked --no-deps` for Core, Tools with `computer-helper`,
TUI and Runtime against a clean archive of `731b9f468`. Both builds
reported the same seven links and two empty TUI code blocks.

The updated candidate passed `./scripts/release_preflight.sh` without
a tag, including locked workspace check, Clippy, 6,509 top-level test
passes, three nested passes, all six external SDK configurations and
the SQLite consumer fixture. The one existing ignored Git fixture ran
under its isolated parent. Both governance validators passed with two
unrelated SEARCH-001 warnings. The installed skill validator, all eight
workflow and governance fixture suites, public site, installer and
whitespace checks passed.

**D · Next.** Keep the claim through exact-head CI, independent review,
merge verification and owner-first closure. Resume from the latest
verified main with [COMPUTER-006](../backlog/active/COMPUTER-006-task-access.md).

## Review corrections

**D · 2026-12-28.** [Independent Agent reviews](https://github.com/wjhuang88/talos/pull/1561#issuecomment-8146829450)
of `1cd04a324` approved the permission policy and requested two changes
in technical and API review. The reviewers share the maintainer account.
The first candidate is superseded. Integrated the unrelated I425
closeout at `259d4e49a` with its published status intact.

The [Runtime tests](../../crates/talos-runtime/tests/i427_computer_tasks.rs)
reproduced an ordinary read failing during steering and `FinishCurrent`
grace with Computer registered but unused. The read now succeeds exactly
once with and without setup. A late Computer request is still denied.
Once a Computer call is proposed, refusal still prevents a fallback.

An injected host panic in `revoke` interrupted shutdown. A second
fixture panicked before notifying the pending approval and exceeded
the eight-second test limit on steering. The Agent now contains task
callback panics, stops waiting for approval and checks withdrawal before
dispatch. Both regressions passed. Shutdown callers share the incomplete
report and the host must check cleanup independently. The [Agent tests](../../crates/talos-agent/src/tests/session_computer.rs)
also distinguish a help question from an explicit replacement ending
in quoted help text. This filter remains heuristic.

On `5c2e9ef28`, 65 focused tests, eight integration tests, strict
Clippy on the I427 SDK test and the seven-crate MSVC test cross-check
passed. The four I427 Runtime tests passed in 40 additional runs with
four test threads. The independent SDK example compiled. Rustdoc showed
the same nine diagnostics as the original product baseline.

Reinstalled the TUI, rebuilt the separate SDK client and repeated the
isolated desktop checks above. In an additional run per client, the
loopback provider proposed access for four help questions about quoted
names or text. No review, launch or write followed. For two explicit
replacements with quoted “如何使用画笔” and “How to use a brush”, each
client showed two reviews per submission and wrote exactly once per
submission. Independent GTK readback, method counts and cleanup passed.

[First PR run](https://github.com/wjhuang88/talos/actions/runs/52268471783)
passed all 22 jobs for the superseded head. Require fresh PR checks and
technical, permission, security and API review after the corrections.

## Integrated verification

The untagged preflight after the corrections passed with 6,513
top-level passes, three nested passes, six external SDK configurations
and the SQLite client. [#1559](https://github.com/wjhuang88/talos/pull/1559)
then changed the shared Agent call path. Integrated main `3173bdbc9`
at `48fa99e04`. Kept both Review rows in the Issue matrix and verified
identical additions and removals for the 50 Computer paths and the 39
incoming paths against their respective bases.

Rebuilt both clients and repeated the Linux desktop checks including
the quoted replacements and expiry. An additional pair of tasks per
client reused a completed write's call ID. One repeated the same request.
The other used a fresh observation and a different value. Each task had
one access review, one overwrite confirmation and one observed write.
Both repeats were rejected before another prompt. The approved values
remained in GTK with no pending write or remaining helper.

All 65 focused and eight integration tests, the MSVC test cross-check,
governance checks and workflow fixtures passed again. The full untagged
preflight passed with 6,526 top-level passes, three nested passes,
six external SDK configurations and the SQLite client. The existing
ignored Git fixture ran under its parent. A separate Rustdoc comparison
initially reused the baseline's Core metadata from a shared target
directory. Rebuilt the baseline and candidate in separate empty target
directories. Both reported the same nine warnings and the external SDK
example compiled.

Incorporated #1565 and #1560 from `966176aa9` without changes to Rust
sources or Cargo inputs. Keep the claim in Review pending checks on
the new PR head, independent reviews, merge and verification on main.

## Verified merge

Completion Commit: 472b986a0c75e4dec0aa2e9cb30672ca7208aa48

**D · 2026-12-28.** [#1561](https://github.com/wjhuang88/talos/pull/1561)
merged into main with parents `966176aa9547acf290daa06f94975fa262038b45`
and `369fa1ab41a357ab0bcfddd88755cd48ee66b401`. The merge tree
`4cb203a1337c76021dd08d4777a0ac393499ed2a` matched the reviewed head.
The [three independent Agent reviews](https://github.com/wjhuang88/talos/pull/1561#issuecomment-8148809427)
approved the revised technical, permission, security and SDK behavior
after checking the earlier findings. The reviewers shared the sole
maintainer's GitHub identity. The [delegated merge decision](https://github.com/wjhuang88/talos/pull/1561#issuecomment-8150023950)
was separate.

The untagged `./scripts/release_preflight.sh` on the submitted head
passed with Rust 1.99.0, locked workspace checks, Clippy, 6,526 top-level
test passes, three nested passes, six external SDK configurations and
the SQLite client. The isolated parent ran the existing ignored Git
fixture. Both governance validators passed with the two existing
SEARCH-001 warnings. [PR CI](https://github.com/wjhuang88/talos/actions/runs/52285147326)
passed all 22 jobs on the first attempt. [Main CI](https://github.com/wjhuang88/talos/actions/runs/52293760162)
passed six jobs and skipped nine.

In an additional real-time test on the reviewed build, each client
approved access and left an overwrite review open with a running helper.
After 123 seconds, a late confirmation yielded no write, pending record
or remaining helper. One fixture startup timed out. Increasing the
fixture's window startup allowance left the product deadlines unchanged.

Reinstalled the merged CLI offline and rebuilt the external SDK client.
Both binaries matched their tested SHA-256 digests. Repeated the
[isolated desktop cases](#local-acceptance) in both clients, including
cross-app consent, takeover, correction and recovery without replay.
Each client again made five writes across the main table. Independent
GTK readback and bus counts agreed. Multiple windows, multiple editable
controls, consumed references and reused call IDs produced no additional
write. Quoted edits, help questions, manual TUI use, cache checks, both
text protocols and TUI access expiry passed again. No helper remained.
All six Agent session tests and four I427 Runtime tests passed on main.

All five [acceptance rows](../backlog/active/COMPUTER-006-task-access.md#acceptance)
are complete for the documented semantic controls. A mistaken model
proposal can still prompt for consent. Custom SDK hosts must keep
synchronous callbacks nonblocking and check withdrawal at dispatch.
Interactive evidence covers Linux x86_64 GNU only. No helper change,
other platform qualification or version release.
