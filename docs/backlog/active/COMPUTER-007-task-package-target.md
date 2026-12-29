# COMPUTER-007 Choose a static musl helper for Computer tasks

Status: Complete

Source: [GitHub Issue #1568](https://github.com/wjhuang88/talos/issues/1568)

A Rust application using GTK or WebKitGTK on Linux GNU needs the same
trusted static musl helper for task access that it can already select
manually. This standalone SDK Story depends on completed I418 and I427.
[I430](../../iterations/I430-computer-task-target.md) owns execution and
any incomplete checks.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | I430 / COMPUTER-007 explicit package target for Rust ComputerTasks setup and every application binding |
| Claimed At | 2026-12-28 |
| Source Issue | #1568 |
| Governance Claim PR | #1569 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The sole maintainer delegated #1568 on 2026-12-28. See the [technical, API and security reviews](https://github.com/wjhuang88/talos/pull/1570#issuecomment-8155246276), [integration reviews](https://github.com/wjhuang88/talos/pull/1570#issuecomment-8156611640) and [separate delegated decision](https://github.com/wjhuang88/talos/pull/1570#issuecomment-8156678279) for #1570. |
| Implementation PR | #1570 |
| Last Updated | 2026-12-29 |
| Handoff / Release Condition | Verified native bindings on both GNU architectures and the merged SDK on isolated Linux x86_64 GNU. No release. |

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
The candidate remained in Review pending native CI, independent reviews
and verification on main.

## Acceptance on main

Completion Commit: f358b48bb5bd5af5b798bc9ef67075f5d580cb21

On 2026-12-29 verified [#1570](https://github.com/wjhuang88/talos/pull/1570)
against all three acceptance rows. The [SDK example](../../reference/RUNTIME-SDK-CONTRACT.md#computer-access-for-a-task)
keeps selection in the host. Default setup and the TUI remain strict.
Both native GNU jobs opened two applications with separate approvals.
On the merged SDK the x86_64 desktop client continued in the original
turn, reviewed each overwrite and rejected a substituted package before
the next application approval. Denial, takeover and expiry caused no
extra write. Cleanup and pending-write checks passed. See the
[I430 evidence](../../iterations/I430-computer-task-target.md#verified-merge).
