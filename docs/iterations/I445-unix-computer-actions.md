# I445 Semantic Computer actions on Linux and macOS

> Document status: Active
> Published plan date: 2026-12-31
> Planned objective: Let a chat task use a named control without sharing pixels.
> MVP deliverable: Invoke a button or replace an edit value and verify the result in the TUI and an external Rust host.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | I445 COMPUTER-009 A through D, opt-in Linux and macOS semantic actions in TUI and SDK chat |
| Claimed At | 2026-12-31 |
| Source Issue | #1629 |
| Governance Claim PR | #1630 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Sole maintainer delegation for unattended host work. Require independent technical, API, permission and security reviews and a separate merge decision per candidate. |
| Implementation PR | Not started |
| Last Updated | 2026-12-31 |
| Handoff / Release Condition | Verify both host clients and record platform evidence and limits. Keep device qualification and release with talos-plugins#210. |

## Selection and dependencies

Select [COMPUTER-009 A through D](../backlog/active/COMPUTER-009-unix-actions.md#acceptance)
under [#1629](https://github.com/wjhuang88/talos/issues/1629). I427, I430 and I436 provide selection, task approval and
action handling. [ADR-176](../decisions/176-unix-computer-actions.md)
extends only explicit action setup. Approval and activation take effect
together on main after independent review of [#1630](https://github.com/wjhuang88/talos/pull/1630).

At `e577ffb6e`, checked 436 numbered iterations and the historical
index. Keep I164 and I404 paused, I249 deferred in Planned and I277,
I302 and I318 in Review. Keep I324 active with its Git decision blocked,
I363 in progress and I424 and I441 active under their owners. No separate
Blocked header. I444 is complete. No overlap with #1445, #1541,
#1625, #1626 or the [macOS image lifetime](../tasks/computer-macos-image-lifetime.md)
review. Preserve its cleanup contract.

## Unattended execution

Work mode: Standard. Deferred validation tracker: None.

The maintainer requested coordinated unattended delivery.
Limit local work, commits, pushes, Issues, CI and separately reviewed
merges to this host slice. Use an isolated worktree and branch from
the effective claim or later main, Rust 1.99.0, disposable apps, local
model fixtures and existing CI within this session. No paid services,
real user desktop interaction, destructive operations, release, tags,
deployment, plugin changes, new native dependencies or root guide changes.

1. A. Verify package identity, static linkage, architecture, SDK setup
   and TUI selection in talos-plugin, talos-tools and talos-cli.
2. B. Exercise the private launcher, per-task capability filter, model
   tools and actual dispatch. Check single-use controls, approval,
   protected fields, failure handling and cleanup. Preserve the manual
   route, Windows visuals and all default behavior.
3. C. Use the [Linux handoff](https://github.com/wjhuang88/talos-plugins/tree/0fea3fd340deeb5b03c8b487fb64145a5c85a4ce/computer/qualification/linux/actions)
   and a source-built helper on private X11 and Wayland with a test
   login service. Check both clients against the application's counters,
   including refusal and a positive effect. Check process and file cleanup.
4. D. Run native macOS and Windows host tests and distinguish automated
   host coverage from a live accessibility demonstration. Record any
   producer interoperability evidence separately. Native device and
   real login testing remain with [plugin #210](https://github.com/wjhuang88/talos-plugins/issues/210).
5. Update [Computer](../reference/COMPUTER.md), the
   [SDK contract](../reference/RUNTIME-SDK-CONTRACT.md) and
   [architecture](../reference/ARCHITECTURE.md). Run focused locked
   tests, platform checks, both governance validators and
   `./scripts/release_preflight.sh` including locked workspace tests.
   Require current ownership, exact candidate CI, separate independent
   technical/API and permission/security reviews, a separate delegated
   decision and verified main before closing on a prior code SHA.

Checkpoint evidence and next actions here at phase boundaries. Update
the Story before indexes, Board, Issue matrix and Issue. Retry transient
infrastructure failures with unchanged inputs. Never retry an effect.
Stop the affected path on identity, consent, recovery or cleanup doubt.
Resume from the recorded commit and first outstanding check. Keep
unresolved host criteria open in COMPUTER-009. Return one final receipt
to the plugin owner.
