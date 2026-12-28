# I430 Host-selected Computer packages for Rust tasks

> Document status: Active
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
