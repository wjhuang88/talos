# I430 Host-selected Computer packages for Rust tasks

> Document status: Complete
> Published plan date: 2026-12-28
> Planned objective: Keep one explicit package target through setup and application changes.
> MVP deliverable: A GNU Rust client continues an approved task with a same-CPU static musl helper.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | I430 / COMPUTER-007 explicit package target for Rust ComputerTasks setup and every application binding |
| Claimed At | 2026-12-28 |
| Source Issue | #1568 |
| Governance Claim PR | #1569 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The sole maintainer delegated #1568 on 2026-12-28. See the [technical, API and security reviews](https://github.com/wjhuang88/talos/pull/1570#issuecomment-8155246276), [integration reviews](https://github.com/wjhuang88/talos/pull/1570#issuecomment-8156611640) and [separate delegated decision](https://github.com/wjhuang88/talos/pull/1570#issuecomment-8156678279) for #1570. |
| Implementation PR | #1570 |
| Last Updated | 2026-12-29 |
| Handoff / Release Condition | Verified native bindings on both GNU architectures and the merged SDK on isolated Linux x86_64 GNU. No release. |

Claim and activation take effect together only when the finalized record
reaches main. Branch for implementation from that merge or later.

## Selection

At `602b7c189`, checked 420 numbered iterations. Keep I164 and I404
paused, I249 Planned and deferred, I277, I302 and I318 in Review and
I324 blocked on the Git decision. No separate Blocked header. Leave
I363, I424 and I429 with their existing owners. Reserve I428 for Search
in #1562. Open #1445, #1541, #1562 and #1567 have separate scopes.
Recheck shared indexes before merging.

Select [COMPUTER-007](../backlog/active/COMPUTER-007-task-package-target.md#acceptance)
for [#1568](https://github.com/wjhuang88/talos/issues/1568). The
[I418](I418-computer-gnu-musl.md) package API and [I427](I427-computer-tasks.md)
task policy are complete. Preserve both decisions. This SDK-only change
leaves the CLI and TUI on their existing selection paths.

## Execution and verification

Work mode: Standard. Deferred validation tracker: None. Each step depends
on the previous one. Keep checkpoints and remaining work here.

| Step | Output and check | Recovery |
|---|---|---|
| A | From the effective claim, reproduce strict setup and binding, then add the explicit target in `talos-tools`. Check both ABI choices, digest and post-setup changes. Run the native archive tests and `cargo test --locked -p talos-runtime --test i427_computer_tasks`. | Retain exact matching on any error. |
| B | Exercise the locally rebuilt helper through the GNU consumer on x86_64 and aarch64. Verify the private consent sequence, same-task continuation, switch and cleanup. Run a separate SDK example with isolated desktop controls and independent readback on x86_64. | Refuse an unverified image or application. Preserve pending writes and never replay them. |
| C | Update the SDK contract, Computer guide, both READMEs, Story, indexes, matrix and Board. Run the pinned untagged preflight, both governance validators and exact-head CI. Obtain independent technical, API and security review before merge. | Correct locally and revalidate the candidate. Keep the Issue open until verified on main. |

Use an independent worktree, Rust 1.99.0, locked checks and bounded
builds. Use disposable profiles and a private session within this task
window. Limit external changes to authorized GitHub branches, PRs and
Issue synchronization. No real desktop, paid provider, release or plugin
repository change. Retry transient failures on the same inputs. Verify
ownership and review feedback before each merge. Resume at the first
unverified step. If necessary revert the opt-in through review.

## Local verification

On 2026-12-28 verified both parents and the tree of [claim #1569](https://github.com/wjhuang88/talos/pull/1569)
at `70bead8174a8a76615e08e5a630f7c7c308ec600` before branching.
The [independent review](https://github.com/wjhuang88/talos/pull/1569#issuecomment-8153159138)
and [delegated decision](https://github.com/wjhuang88/talos/pull/1569#issuecomment-8153215540)
were separate.

**A.** The [GNU integration test](../../crates/talos-tools/tests/computer_musl.rs)
first failed to compile without `setup_for`. Changing setup alone failed
before the first access prompt. Passing the stored target to
`select_application_for` let the same task approve two distinct test
processes, close the second session with its receipt and reject a changed
file before another approval. Verified cleanup on a private D-Bus session.
The [unit tests](../../crates/talos-tools/src/computer_host/local/task/tests.rs)
also reject a model-supplied target.

An independent x86_64 GNU client checked local rebuilds from the pinned
[I418 musl](I418-computer-gnu-musl.md#verified-merge) and
[I412 GNU](I412-tui-computer.md#linux-acceptance) sources. Both matched
their recorded digests. Default setup and explicit Host accepted only GNU.
StaticMusl accepted only musl. A native x86_64 musl client accepted its
package by default and with Host, and rejected StaticMusl.

With correct whole-file digests, setup rejected the aarch64 release
attachment on x86_64 and a musl package containing the dynamic GNU image.
The downloaded file was data only. In another run a second local static
package passed inspection with its own digest. Swapping it in after setup
denied the first binding with no access prompt, child or write. An
unresolved write remained pending across setup attempts.

**B.** Compiled both [SDK examples](../reference/RUNTIME-SDK-CONTRACT.md#computer-access-for-a-task)
in an external Rust workspace on Linux x86_64 GNU. Ran each with a
scripted original-argument provider, private PID and network namespaces,
Xvfb, GTK 4, AT-SPI, an empty executable search path and two single-field
applications. One submission made two replacements in TestPad, switched
to OtherPad and closed it. Two application decisions and two separate
overwrite reviews produced exactly two `SetTextContents` calls. GTK
reported `second ✓` and an unchanged second application. Declining access,
taking over or declining a replacement added no writes. No helper, run
directory or pending write remained. No user desktop or external provider.

**C.** On Rust 1.99.0 the locked native archive tests (13), Computer host
and process tests (37), I427 runtime tests (4), CLI Computer tests (14)
and CLI entry tests (2) passed. Both GNU integration tests passed locally
with `computer-helper,plugin-acceptance`. Clippy checked the integration
test. Test compilation passed for x86_64 musl and Windows x64 MSVC with
`cargo xwin` for Windows. Rustdoc links resolved. The built
`talos diagnostics computer` still reports x86_64 GNU and no default
executor. The SDK contract, Computer guide and both READMEs now describe
the opt-in. At that point native aarch64, CI, independent review and
verification on main were still pending.

## Verified merge

Completion Commit: f358b48bb5bd5af5b798bc9ef67075f5d580cb21

**2026-12-29.** [#1570](https://github.com/wjhuang88/talos/pull/1570)
merged head `6a3583a43bd9ace7d34174a06f694a1c8f981997` onto
`1ba6451700b27f68020ee2f3d42d0cd96ad00b02`. Verified both parents and
tree `a59305353c2cbc2f37b19108ee8e1e45497d69f8`. After integrating
#1567, the [three Agent reviews](https://github.com/wjhuang88/talos/pull/1570#issuecomment-8155246276)
checked the updated SDK features. The PR preview retained the older
base `07a4fa3e5`. Git and the live GitHub refs agreed on the actual base.
The [integration reviews](https://github.com/wjhuang88/talos/pull/1570#issuecomment-8156611640)
confirmed all 14 I430 changes and the 14 documentation changes from
#1571, #1562 and #1572 survived, including the four shared indexes.
Both governance validators passed with two existing SEARCH-001 warnings.
The Agents shared the sole maintainer's GitHub identity. The
[delegated decision](https://github.com/wjhuang88/talos/pull/1570#issuecomment-8156678279)
was separate.

[PR CI](https://github.com/wjhuang88/talos/actions/runs/52325957255)
passed all 17 selected jobs on attempt 1. Test Kit was outside the
selected scope. The [x86_64](https://github.com/wjhuang88/talos/actions/runs/52325957255/job/161833968419)
and [aarch64](https://github.com/wjhuang88/talos/actions/runs/52325957255/job/161833968547)
GNU jobs each passed 13 archive tests and both native integration tests
with local builds from `ae68a51c2`. The task test opened two processes,
obtained fresh consent, used the second receipt and refused a changed
file before another approval. CI inspected public downloads as data only.

On the merged SDK, repeated the 13 archive, 37 host and process, six
Agent session, four I427 Runtime, 14 CLI, two CLI entry and two native GNU
tests on x86_64. All passed. The CLI and six SDK test binaries matched
their pre-merge digests. In the isolated GTK desktop both documented
clients again produced exactly two approved writes per submission.
Declining the switch left the second application unchanged. Takeover
during an overwrite review and a late reply after 120 seconds caused
zero writes. Substitution during access review preserved the checked
image and blocked the next binding before consent.

One setup also served four inspection turns. The second turn refused
a replacement package. Restoring the original bytes required fresh
approval. The fourth turn rejected the first turn's receipt. All three
opened sessions shut down and the bus recorded zero writes. No helper
or pending write remained. GTK readback covers Linux x86_64 GNU only.
The aarch64 job used a private bus and test processes. No release.

## Validation retries

Two Linux preflights stopped in different unchanged Agent tests. The
command-output test reported a broken stdin pipe before checking the
output markers. The CLI history test reached its two-second idle deadline
before turn completion. Each passed in the other run and five isolated
runs of the same binary. The full untagged preflight passed with
`RUST_TEST_THREADS=4`, six external SDK configurations and the SQLite
client. The [default-parallel rerun](https://github.com/wjhuang88/talos/pull/1570#issuecomment-8155552152)
of `cargo test --locked --workspace` also passed. Both runs recorded
6,527 top-level passes and three nested passes. The isolated parent ran
the existing ignored Git fixture. No deadline or assertion changed.

On the first main run, [macOS](https://github.com/wjhuang88/talos/actions/runs/52335724857/job/161867580590)
failed the [missing-record check](../../crates/talos-plugin/src/signed/tests/review_tests.rs#L472)
after the concurrent proof and verified-state assertions passed. The log
does not show what the status operation returned instead of `Replay`.
The partial-record check was not reached.
[Windows](https://github.com/wjhuang88/talos/actions/runs/52335724857/job/161867580610)
failed the [highlight assertion](../../crates/talos-text/tests/language_identity.rs#L170)
before checking the outline. Its log does not identify the language.
Both tests passed on the PR. Neither subsystem changed in I430. On
Linux the first test passed 20 isolated runs and three four-thread runs
of all 278 plugin tests. All three language identity tests passed 20 runs.

[Main CI](https://github.com/wjhuang88/talos/actions/runs/52335724857)
passed all 12 selected jobs after retrying failed jobs on the same merge.
Verified both test results in the [macOS retry](https://github.com/wjhuang88/talos/actions/runs/52335724857/job/161885112055)
and [Windows retry](https://github.com/wjhuang88/talos/actions/runs/52335724857/job/161885112367).
Each used the same runner image version as its first attempt, Rust 1.99.0
and the full checkpoint fixture. The intermittent causes remain unknown.
