# COMPUTER-009 Use approved controls on Linux and macOS in chat

Status: Complete

Source: [#1629](https://github.com/wjhuang88/talos/issues/1629)

A TUI or Rust SDK operator can already select a trusted Windows action
package in [I436](../../iterations/I436-computer-actions.md). On Linux
or macOS the same task needs to identify a button, invoke it once and
check its state without sharing the screen. Preserve the manual session,
ordinary 0.1.0 tasks and Windows behavior. Keep setup off by default.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | I445 COMPUTER-009 A through D, opt-in Linux and macOS semantic actions in TUI and SDK chat |
| Claimed At | 2026-12-31 |
| Source Issue | #1629 |
| Governance Claim PR | #1630 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Sole maintainer delegation for unattended host work. [Technical, API, permission and security reviews](https://github.com/wjhuang88/talos/pull/1631#issuecomment-8239825942), [CI](https://github.com/wjhuang88/talos/actions/runs/52873109451) and [separate decision](https://github.com/wjhuang88/talos/pull/1631#issuecomment-8241324452) for #1631. |
| Implementation PR | #1631 |
| Last Updated | 2026-12-31 |
| Handoff / Release Condition | Verify both host clients and record platform evidence and limits. Keep device qualification and release with talos-plugins#210. |

## Acceptance

One delivery owner for A through D in [I445](../../iterations/I445-unix-computer-actions.md).
This work starts after independent review and merger of [#1630](https://github.com/wjhuang88/talos/pull/1630) into main.

- **A. Selection.** Given an absolute local path and independent digest,
  when the operator selects actions in TUI or SDK, require the exact
  0.2.0 profile for the platform and CPU. On Linux select static musl
  explicitly, including from GNU. Reject incompatible packages, targets,
  versions, bytes and implicit selection before execution.
- **B. Approved actions.** After A, given a live approved app, negotiate
  exactly seven semantic operations. Even an image-capable model gets
  no capture or visual input. Review the exact operation privately.
  Invoke one eligible button or replace one complete value. Check fresh
  state. Reject stale or ambiguous controls. Exercise denial, revocation,
  interrupted delivery and independent recovery without replay.
- **C. Linux clients.** After B, exercise a trusted local build from
  [plugin #219](https://github.com/wjhuang88/talos-plugins/pull/219)
  in an installed TUI and external SDK client on isolated X11 and
  Wayland desktops. Check application state, effect counts, protected
  controls, refusal and cleanup independently. Distinguish simulated
  login state from a physical session.
- **D. Platform coverage.** With B in place, exercise selection, protocol
  restrictions and lifecycle on native macOS CI. Check Windows
  compatibility and record target and device limits separately. Confirm
  the operator and SDK examples against the implementation.

Native accessibility adapters, interactive device qualification,
production packaging, Test Kit acceptance and distribution stay with
[plugin #210](https://github.com/wjhuang88/talos-plugins/issues/210). No Unix pixels, gestures, global input,
automatic acquisition or fallback. Leave [#1583](https://github.com/wjhuang88/talos/issues/1583)
and [#1568](https://github.com/wjhuang88/talos/issues/1568) closed.

## Required reads

See [COMPUTER-007](COMPUTER-007-task-package-target.md),
[COMPUTER-008](COMPUTER-008-task-observation.md),
[ADR-158](../../decisions/158-computer-platforms.md),
[ADR-169](../../decisions/169-computer-actions.md) and
[ADR-176](../../decisions/176-unix-computer-actions.md).
Update the [operator guide](../../reference/COMPUTER.md) and
[SDK contract](../../reference/RUNTIME-SDK-CONTRACT.md).
Keep remaining host requirements here and test evidence in I445.

## Host implementation

The [I445 verification record](../../iterations/I445-unix-computer-actions.md#host-verification)
tracks the [host](https://github.com/wjhuang88/talos/commit/198c73e5bf58b84a38e0a9ca7cafdda3906f3d43)
and [native checks](https://github.com/wjhuang88/talos/commit/7fd3c263151d44c12b5f923504a25dbe3abdfa20).
The TUI and Rust task API both require explicit action setup and
separate application and effect approval. The isolated X11 and Wayland
runs checked both clients under GNU and musl with the initial Linux
handoff and the [replacement build](https://github.com/wjhuang88/talos-plugins/pull/221).
A lost receipt required independent reconciliation without replay.

## Verified merge

Completion Commit: ed610f78e0c3dbe52e566d9d1457b3b55a5de567

[PR #1631](https://github.com/wjhuang88/talos/pull/1631) delivered A through D. [I445](../../iterations/I445-unix-computer-actions.md#verified-merge)
records the revisions, verification and limits. The mainline TUI
and an external Rust host both passed on isolated x86_64 Linux with
local 0.2.0 builds. On both CPU architectures for Linux and macOS,
native jobs verified selection, approval and session cleanup without
enumerating windows. Windows regression checks also passed. Keep
real device and distribution work in
[plugin #210](https://github.com/wjhuang88/talos-plugins/issues/210).
