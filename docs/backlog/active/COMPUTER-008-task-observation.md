# COMPUTER-008 Observe and act on a window in an ordinary chat task

Status: Complete

Source: [GitHub Issue #1583](https://github.com/wjhuang88/talos/issues/1583)

A TUI or Rust SDK user wants Talos to select a control, scroll to an
item, open its details and verify the result in the approved application.
Before I436, the [operation types](../../../crates/talos-core/src/computer.rs)
covered more actions than the [task inventory](../../../crates/talos-tools/src/computer_host/local/task.rs)
admitted. [ADR-164](../../decisions/164-computer-task-access.md)
limits legacy access. [#1590](https://github.com/wjhuang88/talos/pull/1590)
activated the four child Stories on main. Setup stays off by default.
Native acceptance depends on the helper from plugin #210.

## Acceptance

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
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | I436 COMPUTER-008 A through D, Windows task actions and observation in ordinary TUI and SDK chat |
| Claimed At | 2026-12-29 |
| Source Issue | #1583 |
| Governance Claim PR | #1590 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Sole maintainer delegation on 2026-12-29. [Technical and API review](https://github.com/wjhuang88/talos/pull/1608#issuecomment-8210078816), [security and permission review](https://github.com/wjhuang88/talos/pull/1608#issuecomment-8210079799) and [separate merge decision](https://github.com/wjhuang88/talos/pull/1608#issuecomment-8211543160) for #1608. See [PR CI](https://github.com/wjhuang88/talos/actions/runs/52680004131). |
| Implementation PR | #1608 |
| Last Updated | 2026-12-30 |
| Handoff / Release Condition | Host checks complete. Native distribution and additional device coverage remain with talos-plugins#210. No release. |

## Child Stories for I436

One delivery owner for the [I436](../../iterations/I436-computer-actions.md)
children below. Each belongs to COMPUTER-008. They share the same
permission and interruption boundary under
[ADR-169](../../decisions/169-computer-actions.md). Keep the Epic open
through D. Record unfinished gates here and detailed evidence in I436.

### COMPUTER-008-A Semantic control

Given explicit setup and an approved test app, when a user asks for
the to-do button with capture disabled, the SDK and TUI negotiate only
supported actions, show a private target review, invoke that button
once and read the changed status. Reject ambiguous and ineligible
controls. Keep existing setup, manual sessions and overwrite checks.
Requires the reviewed host decision and the existing v1 contract.

### COMPUTER-008-B Window observation

After A, given distinct capture and disclosure decisions, when a capable
model requests the approved window, it receives one current image with
dimensions, scale and a short-lived reference. With either grant absent,
a text model, expired image or withdrawn authority, send no pixels.
Retain permitted semantics. Check history, diagnostics and audit.

### COMPUTER-008-C Consecutive actions and recovery

After A and B, given a valid observation, when the user approves a
gesture or literal, distinguish click, scroll, one key, insertion and
replacement. Consume the observation and verify the outcome with fresh
state before more input. No stale delivery on focus, geometry, owner,
turn or intent change. Exercise correction, denial, timeout, cancellation,
takeover and an uncertain result. Require independent recovery without
replay and cleanup before reuse.

### COMPUTER-008-D Installed clients

After A through C and a compatible local build from
[plugin #210](https://github.com/wjhuang88/talos-plugins/issues/210),
run the Windows scenario in ordinary TUI chat and a minimal external
Rust client. Independently verify status, effect counts, untouched
neighbor, helper exit, negative cases and compatibility. Keep this gate
open if native evidence is unavailable. Publish a platform matrix and
SDK example in the [operator guide](../../reference/COMPUTER.md) and
[SDK contract](../../reference/RUNTIME-SDK-CONTRACT.md).

## Required reads

Read [#1583](https://github.com/wjhuang88/talos/issues/1583),
[COMPUTER-006](COMPUTER-006-task-access.md),
[COMPUTER-007](COMPUTER-007-task-package-target.md),
[ADR-164](../../decisions/164-computer-task-access.md),
[ADR-169](../../decisions/169-computer-actions.md) and
[the operator guide](../../reference/COMPUTER.md).

## Implementation review

[Claim #1590](https://github.com/wjhuang88/talos/pull/1590) reached main
at `0e9a66ce41357aafa1196a99b9975a37425b5bc1`. Implementation
`468a0756f122f427442314c7c57350cdb95df28b` keeps the action package
explicit and the 0.1.0 path intact. A and B cover private task consent,
semantic invocation and separate capture and model disclosure. C covers
single-use input, fresh observations, withdrawal and recovery. D exercised
ordinary TUI chat and an external Rust SDK host against a locally built
Windows x64 helper from [plugin #215](https://github.com/wjhuang88/talos-plugins/pull/215).
See [I436 evidence](../../iterations/I436-computer-actions.md#implementation-and-validation)
for observed results, retries, scope and the next gate. No helper release
or default enablement. Integration was verified below.

## Verified merge

Completion Commit: f70cf124e18247aae369eec963c55bba7fe02444

[PR #1608](https://github.com/wjhuang88/talos/pull/1608) delivered A through D under #1590.
Both clients invoked a control without capture, then completed the
approved visual task using fresh observations. The SDK and TUI stopped
after an unverified result without repeating the action. A lost receipt
required separate recovery. The [I436 record](../../iterations/I436-computer-actions.md#verified-merge)
covers the two Windows runs, CI, independent reviews and merge checks.

Setup remains off by default. See the [platform matrix](../../reference/COMPUTER.md#window-actions-on-windows)
and [Rust example](../../reference/RUNTIME-SDK-CONTRACT.md#window-actions-for-a-task).
No deferred host acceptance. Additional native qualification and distribution
remain with [plugin #210](https://github.com/wjhuang88/talos-plugins/issues/210).
