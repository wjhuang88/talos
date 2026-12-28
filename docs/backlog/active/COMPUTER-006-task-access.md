# COMPUTER-006 Computer access for a task in ordinary chat

Status: Intake / Unclaimed

Source: [GitHub Issue #1546](https://github.com/wjhuang88/talos/issues/1546)

The request starts in an ordinary Talos TUI conversation. A user asks to
put meeting notes into an open editor. The host would identify the intended
application locally, obtain any required approval and continue the original
request. The same behavior would be available to a Rust SDK host.

## Scope to refine

- Distinguish a request to operate an application from a question about it.
  Cover unique, ambiguous and absent targets. Keep process identity local.
- Review task-scoped approval, checks for every action, renewed consent for
  consequential actions or target changes, and stopping on refusal, loss
  of the target, user takeover or session change. Avoid replay after an
  uncertain write.
- Verify the actual control state, approval count and cleanup on an
  isolated desktop with both the ordinary TUI and a minimal SDK host.
  Coordinate any helper changes with [plugin #10](https://github.com/wjhuang88/talos-plugins/issues/10).

The source Issue retains the proposed acceptance. This intake leaves
[COMPUTER-002](COMPUTER-002-tui-session.md) complete. Explicit app
selection and individual approvals remain in effect. No change to
permissions, implementation, iteration or release is authorized here.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Unclaimed |
| Responsible Actor | Not assigned |
| Executing Agent | Not assigned |
| Work Slice | Computer access for a task in ordinary TUI chat and Rust SDK hosts |
| Claimed At | Not applicable |
| Source Issue | #1546 |
| Governance Claim PR | Not applicable |
| Authorization Mode | Not applicable |
| Authorization Evidence | Not applicable |
| Implementation PR | Not started |
| Last Updated | 2026-12-28 |
| Handoff / Release Condition | Review the proposed interaction and permission decisions before selecting work. |

## Required reads

Read [#1546](https://github.com/wjhuang88/talos/issues/1546),
[ADR-155](../../decisions/155-computer-session.md),
[ADR-156](../../decisions/156-tui-computer.md) and the
[existing TUI acceptance](../../iterations/I412-tui-computer.md#verified-merge).
