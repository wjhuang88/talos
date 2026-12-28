# I430 Host-selected Computer packages for Rust tasks

> Document status: Review
> Published plan date: 2026-12-28
> Planned objective: Keep one explicit package target through setup and application changes.
> MVP deliverable: A GNU Rust client continues an approved task with a same-CPU static musl helper.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | I430 / COMPUTER-007 explicit package target for Rust ComputerTasks setup and every application binding |
| Claimed At | 2026-12-28 |
| Source Issue | #1568 |
| Governance Claim PR | #1569 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | On 2026-12-28 the sole maintainer delegated #1568, including parallel work, GitHub updates, independent Agent review and separate merge decisions after successful checks. |
| Implementation PR | Not started |
| Last Updated | 2026-12-28 |
| Handoff / Release Condition | Verify both GNU architectures, per-application consent and cleanup on the merged SDK before closing #1568. |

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
the opt-in. Keep the native aarch64 run, CI, reviews and merge verification
open here until confirmed.
