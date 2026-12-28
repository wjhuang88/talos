# COMPUTER-007 Choose a static musl helper for Computer tasks

Status: Review

Source: [GitHub Issue #1568](https://github.com/wjhuang88/talos/issues/1568)

A Rust application using GTK or WebKitGTK on Linux GNU needs the same
trusted static musl helper for task access that it can already select
manually. This standalone SDK Story depends on completed I418 and I427.
[I430](../../iterations/I430-computer-task-target.md) owns execution and
any incomplete checks.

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

## Required Reads

- [ADR-159](../../decisions/159-computer-gnu-musl.md) limits the explicit
  choice to a verified, same-CPU static image on supported Linux GNU hosts.
- [ADR-164](../../decisions/164-computer-task-access.md) binds consent to
  a live task and application. Every overwrite needs its own approval.
- [SDK task access](../../reference/RUNTIME-SDK-CONTRACT.md#computer-access-for-a-task)
  and the [Computer guide](../../reference/COMPUTER.md) describe the
  host's responsibilities. Update both with the new entry point.

## Acceptance

1. Given a trusted package and independent digest, when a Rust host calls
   `ComputerTasks::setup` or selects `Host`, require the build target.
   Never infer a choice from model input, environment, filename or bytes.
2. Given Linux GNU x86_64 or aarch64, when the host explicitly selects
   `StaticMusl` in `setup_for`, check the same target and digest at setup
   and before every application review. Setup alone grants no access.
   After consent, continue in the original turn. Switching applications
   must retire the previous binding and request fresh consent.
3. Given a wrong architecture, dynamic image, unsupported host, incorrect
   digest or package replaced after setup, refuse the affected selection
   without fallback or launch. Preserve denial, revocation, independent
   confirmation for each overwrite, shutdown and pending-write recovery.

Reuse the existing archive and selection checks in `talos-tools`. Leave
TUI defaults, executor protocol, helper builds, package distribution and
permissions unchanged. No new dependency, release or migration.

## Local verification

[Claim #1569](https://github.com/wjhuang88/talos/pull/1569) took effect
at `70bead817`. The [I430 checks](../../iterations/I430-computer-task-target.md#local-verification)
cover both setup modes, fresh consent and the post-setup file change.
Retain Review until CI verifies both GNU architectures, independent
reviews pass and the merged result is checked.
