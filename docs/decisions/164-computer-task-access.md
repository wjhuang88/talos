# ADR-164 Computer access for one user task

Status: Accepted on merge of [#1555](https://github.com/wjhuang88/talos/pull/1555) for [I427](../iterations/I427-computer-tasks.md) and
[#1546](https://github.com/wjhuang88/talos/issues/1546). Effective only
after independent permission, security and API review and claim merge.

## Why

[ADR-155](155-computer-session.md) and [ADR-156](156-tui-computer.md)
require the user to select a process before the model can even ask for
Computer. Five separate prompts can be needed to replace one value.
Retain that manual mode. Add a separate opt-in mode to let a user start
with an ordinary instruction and review the actual application locally.
Neither a model's intent classification nor a remembered permission
preference can authorize a desktop operation.

## Decision

The TUI operator first chooses a trusted package for task requests in the
live conversation. Reuse the existing verified cache or explicit absolute
file and digest. An SDK host supplies that choice directly. Keep setup off
by default and distinct from OS accessibility, approval to inspect an app
and consent to a write. Setup can serve multiple turns. It launches
nothing, enumerates nothing and grants nothing. Do not restore access from
chat, a workspace or history.

For an explicit user request to act, allow the model to propose one
bounded application name and intent using original Computer arguments.
This is a host request, never an extension to the [executor v1
wire format](111-computer-executor-domain-contract.md). Keep the strict
parser, private projections, permission hooks and final grant checks.
Reject ambiguous payloads. Do not request access to answer a question
about software. Show the intended scope and actual identity locally.
Match executable names against a bounded same-user snapshot. Never use
model-supplied PIDs, paths, foreground focus or a near match. With several
matches require a choice among only those entries, then informed approval.
With none, explain how to proceed and stop. Keep candidates, paths, PIDs,
private review data and decisions out of model input and durable history.
Give the model only the original contract's opaque receipts or a bounded
outcome such as refusal or no match. Normal chat text retains its usual
provider and persistence semantics.

One task is one live user submission and its continuations. Bind access
to that turn, the current host session, a verified package, the approved
live application, a narrow set of operations and a finite deadline. Each
open, window inventory, semantic inventory and close can obtain a fresh
exact one-use grant under the approved scope. Recheck identity, expiry
and revocation through dispatch. Never treat the selection as approval
for arbitrary actions. A replacement requires a separate private review
of the exact target, overwrite effect and complete literal value. Do not
guess between controls. A new application or expanded scope requires a
new review and a fresh binding. End the old binding before reuse. Reject
unsupported operations including send, delete, pixels and global input.

Use the same Rust host policy and private event contract in the ordinary
TUI and SDK. Show the current target, activity and how to stop. Accept
corrections through the conversation, invalidate superseded work and
require the model to act on the new input. Reject stale replies. On
refusal do not prompt again or execute an alternative tool for that task.
Withdrawal, expiry, target loss, takeover, cancellation, turn end, host
replacement and exit invalidate outstanding authority. Never redirect
an old call. Confirm teardown before reuse. Cancellation cannot undo an
effect already dispatched. Preserve the content-free journal, warn on
uncertainty and require independent reconciliation without replay.

## Constraints and reversal

Keep the trusted host, terminal, OS, package, profile and application
assumptions, native supervision and fail-closed checks of
[ADR-158](158-computer-platforms.md) and [ADR-159](159-computer-gnu-musl.md).
Process names are hints. The helper must still bind the accessible owner
and live controls. Exact naming trades recall for a checkable choice.
No new native bindings, helper operation, implicit download, default
activation or public API break. Existing SDK injection stays valid.
If [acceptance](../backlog/active/COMPUTER-006-task-access.md#acceptance)
fails, disable or revert the task route, keep recovery available and
retain the manual workflow.
