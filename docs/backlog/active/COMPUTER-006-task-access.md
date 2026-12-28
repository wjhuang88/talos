# COMPUTER-006 Computer access for a task in ordinary chat

Status: Complete

Source: [GitHub Issue #1546](https://github.com/wjhuang88/talos/issues/1546)

Product and API Story, no parent Epic. A user can ask Talos to put meeting
notes into an open editor. They review the intended application and the
specific change without selecting a process before each task or resending
the message. A Rust host can offer the same interaction.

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

## Scope and dependencies

[I427](../../iterations/I427-computer-tasks.md) owns execution and evidence.
[ADR-164](../../decisions/164-computer-task-access.md) amends the selection
and approval rules only for the opt-in task route. Keep the completed
[manual workflow](COMPUTER-002-tui-session.md), injected SDK tools, local
package checks, session isolation and recovery. Use existing semantic
controls on an isolated Linux desktop. Report other platforms according
to evidence. Leave helper features, OS adapters and publication with
[plugin #10](https://github.com/wjhuang88/talos-plugins/issues/10). No
vision, global input, navigation, voice, Desktop UI or release work.

## Acceptance

1. Given one explicit setup, when the user submits an ordinary TUI task,
   the model can request the application and intent and continue that
   submission after consent. A help question causes no desktop action.
2. Given one, multiple or zero matching applications, when the host
   resolves the name, show the concrete target, offer just the matching
   choices or explain absence and the next step respectively. Keep native
   identity local. Refusal reaches the model without another prompt or
   alternate tool. Stop on exit or replacement.
3. Given task consent, when inspecting that application, check every
   action without prompting for each low-risk step. Separate OS access,
   task scope and exact action approval. Show the object and impact before
   each replacement. Require fresh consent on a scope or application
   change. Refuse unsupported effects.
4. Given work in flight, when the user corrects the request, use the new
   instruction for subsequent work. Show the current app, operation and
   stop control. Takeover, stop or session change prevents old dispatch.
   Warn on uncertain writes and never automatically replay one.
5. Given the built TUI and a minimal Rust SDK host, when exercising single,
   same-name, absent, denied, takeover and cross-app cases on an isolated
   desktop, independently check control values, approval and write counts,
   no inherited grant and no remaining helper. Verify manual mode too.

Update both READMEs, the [operator guide](../../reference/COMPUTER.md),
[SDK contract](../../reference/RUNTIME-SDK-CONTRACT.md) and architecture.
This Story retains incomplete acceptance until verified closeout.

## Review on 2026-12-28

Claim #1555 took effect at `ba196b881`. The opt-in route is available in
the implementation worktree. [I427](../../iterations/I427-computer-tasks.md#local-acceptance)
records the installed TUI and external Rust checks for all five rows.
Both clients used one application decision and one confirmation for a
single edit. A task write requires one window and one editable control
because the helper returns opaque identities. See the [operator procedure](../../reference/COMPUTER.md#ask-in-ordinary-chat)
and [SDK events](../../reference/RUNTIME-SDK-CONTRACT.md#computer-access-for-a-task).
Keep #1546 open for the remaining gates, merge and verification on main.
Interactive evidence covers Linux x86_64 GNU only. No release.

[Implementation #1561](https://github.com/wjhuang88/talos/pull/1561)
remains in review after the [first review corrections](../../iterations/I427-computer-tasks.md#review-corrections).
The new regressions exercise ordinary tools during a correction or
graceful shutdown and a failing SDK host during withdrawal.

## Acceptance on main

Completion Commit: 472b986a0c75e4dec0aa2e9cb30672ca7208aa48

[Implementation #1561](https://github.com/wjhuang88/talos/pull/1561)
and the [verification on main](../../iterations/I427-computer-tasks.md#verified-merge)
cover all five acceptance rows. After setup, the installed TUI and an
independent Rust SDK host each completed a single edit from the original
message with one application approval, one overwrite confirmation and
one observed write. The manual route still took five approvals.

Task access matches the whole executable name. Each overwrite requires
one window and one editable control. Decline any mistaken request for
access. Help detection uses a limited set of rules. Takeover stops later
dispatch and cannot undo a write already sent. Check uncertain results
in the application before recovery. Interactive evidence covers Linux
x86_64 GNU only.

## Required reads

Read [#1546](https://github.com/wjhuang88/talos/issues/1546),
[ADR-155](../../decisions/155-computer-session.md),
[ADR-156](../../decisions/156-tui-computer.md),
[the existing TUI acceptance](../../iterations/I412-tui-computer.md#verified-merge),
[ADR-164](../../decisions/164-computer-task-access.md) and
[I427](../../iterations/I427-computer-tasks.md).
