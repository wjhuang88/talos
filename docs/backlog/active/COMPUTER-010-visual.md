# COMPUTER-010 Select a full window action package

Status: Review

Source: [#1650](https://github.com/wjhuang88/talos/issues/1650)

Operators need to inspect one approved window and act on it in chat
using the same contract across five package targets.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | I450 COMPUTER-010 A through C, explicit full visual tasks in SDK and TUI |
| Claimed At | 2026-12-31 |
| Source Issue | #1650 |
| Governance Claim PR | #1651 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Claim #1651 and implementation #1652 approved separately. [Maintainer decision](https://github.com/wjhuang88/talos/pull/1652#issuecomment-8262688054) after independent review and CI. |
| Implementation PR | #1652 |
| Last Updated | 2027-01-02 |
| Handoff / Release Condition | Verify both clients and record platform limits. Coordinate device acceptance with talos-plugins#210. No release. |

## Acceptance

- A. Explicitly select a trusted local visual package and digest in Rust
  and TUI. Match Windows x64, native macOS or Linux static musl on x64
  and arm64. Select native X11 or Sway Wayland explicitly on Linux.
  Preserve manual sessions and earlier setup paths.
- B. After A, require all twelve ordered operations and reject partial
  or malformed replies. Check minimal environment and login binding.
  Test denied capture, disclosure and effects, stale observations,
  filtered schemas, single dispatch, verification, shutdown and recovery.
- C. After B, exercise both clients with synthetic fixtures. Distinguish
  host results from native device qualification. Coordinate the latter
  after all candidates arrive with [plugin #210](https://github.com/wjhuang88/talos-plugins/issues/210),
  which owns native delivery, packaging and Kit. No publishing.

## Required reads

Read [I450](../../iterations/I450-computer-visual.md),
[ADR-178](../../decisions/178-computer-visual.md),
[Computer](../../reference/COMPUTER.md) and
[COMPUTER-009](COMPUTER-009-unix-actions.md).

## Host review

[I450 evidence](../../iterations/I450-computer-visual.md#host-candidate)
covers the explicit routes and synthetic checks in `5c042f972` and
`b63b4c0d8`. Keep cross-platform CI, implementation approval and
coordinated native qualification distinct.

#1652 merged at `79afac936`. The [installed host checkpoint](../../iterations/I450-computer-visual.md#installed-host-checkpoint)
records the five package pins. [Authorized isolated execution](../../iterations/I450-computer-visual.md#authorized-isolated-execution)
passed 36 Linux x64 cases across X11 and Sway with simulated login1.
Keep #1650 in Review for the remaining four installed targets.
