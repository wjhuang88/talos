# COMPUTER-008 Observe and act on a window in an ordinary chat task

Status: Intake / Unclaimed

Source: [GitHub Issue #1583](https://github.com/wjhuang88/talos/issues/1583)

A TUI or Rust SDK user wants Talos to select a control, scroll to an
item, open its details and verify the result in the approved application.
The [operation types](../../../crates/talos-core/src/computer.rs) cover
more actions than the [task inventory](../../../crates/talos-tools/src/computer_host/local/task.rs)
currently admits. [ADR-164](../../decisions/164-computer-task-access.md)
still limits task access. This Epic needs refinement, child Stories and
a reviewed permission decision before activation. This record grants
no new capability and keeps setup off by default.

## Proposed acceptance

1. Offer only supported and authorized actions. Prefer semantic controls
   and verify an invocation without screenshots. Distinguish insertion
   from whole-value replacement and retain existing Helper behavior.
2. Separate local capture from disclosure to the model. When both are
   approved, share only a current target window with a capable model.
   Keep pixels out of history, diagnostics and audit. On refusal or
   expiry, withhold pixels and keep available semantic actions.
3. Bind clicks, scrolling, keys and text to current observations. Check
   the result after each action. Invalidate stale focus, geometry and
   target bindings. Review expanded scope and consequential effects.
4. Respect corrections, takeover, cancellation and session changes.
   Stop dispatch on refusal or timeout. Never replay uncertain effects.
5. Start with an isolated Windows x64 app in the TUI and a minimal SDK
   host. Verify state, action counts, refusals, expired observations,
   app changes and cleanup. Record platform support and SDK examples.

Keep native adapters, platform checks and publication with
[plugin #210](https://github.com/wjhuang88/talos-plugins/issues/210).
Leave dragging, chords and complex cross-app navigation for separate
review. Keep open questions and any later decomposition here.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Unclaimed |
| Responsible Actor | Not assigned |
| Executing Agent | Not assigned |
| Work Slice | Task-scoped observation and action in TUI and SDK chat |
| Claimed At | Not applicable |
| Source Issue | #1583 |
| Governance Claim PR | Not applicable |
| Authorization Mode | Not applicable |
| Authorization Evidence | Not applicable |
| Implementation PR | Not started |
| Last Updated | 2026-12-29 |
| Handoff / Release Condition | Separate effective claim and activation required before implementation. |

## Required reads

Read [#1583](https://github.com/wjhuang88/talos/issues/1583),
[COMPUTER-006](COMPUTER-006-task-access.md),
[COMPUTER-007](COMPUTER-007-task-package-target.md),
[ADR-164](../../decisions/164-computer-task-access.md) and
[the operator guide](../../reference/COMPUTER.md).
