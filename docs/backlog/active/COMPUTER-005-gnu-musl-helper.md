# COMPUTER-005 Explicit Linux helper selection for embedded GNU hosts

Status: Intake / Unclaimed

API Story · [#1512](https://github.com/wjhuang88/talos/issues/1512) · No parent

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Unclaimed |
| Responsible Actor | Not assigned |
| Executing Agent | Not assigned |
| Work Slice | Let a Linux GNU embedding host explicitly select a static musl Computer helper for the same CPU architecture |
| Claimed At | Not applicable |
| Source Issue | #1512 |
| Governance Claim PR | Not applicable |
| Authorization Mode | Not applicable |
| Authorization Evidence | Not applicable |
| Implementation PR | Not started |
| Last Updated | 2026-12-25 |
| Handoff / Release Condition | Review the API and executable checks before claiming implementation. |

## Request

An application that embeds Talos and uses GNU builds of GTK or WebKitGTK wants
to run a trusted static musl helper as a separate process. The reporter tested
package reading on x86_64 with preview.5. The GNU build rejected the musl file
and the musl build accepted it, as [#1496](COMPUTER-004-musl-download.md)
requires. The report covers neither execution nor aarch64.

Registration only. No iteration, API decision, new GNU release, change to
TUI downloads or automatic fallback. Keep the current exact-target default.

## Proposed acceptance

- On x86_64 and aarch64, verify default rejection. With explicit opt-in,
  verify that `talos-plugin` package checks and `talos-tools` application
  selection agree on a same-architecture static musl helper. Report both
  the actual GNU host target and the package target.
- Establish how to verify the executable independently of its label. Reject
  incompatible or dynamic executables, wrong architectures, invalid package
  identities, protocol mismatches and incorrect whole-file SHA-256 values.
- Use trusted local builds to verify startup, communication and child cleanup.
  Preserve source trust, application selection, consent for each operation
  and recovery without replay. Limit compatibility to separate helper processes.

## Required reads

Review [ADR-155](../../decisions/155-computer-session.md),
[ADR-158](../../decisions/158-computer-platforms.md),
[`read_computer_package`](../../../crates/talos-plugin/src/archive/native.rs)
and [`LocalComputer::select_application`](../../../crates/talos-tools/src/computer_host/local.rs).
Any implementation must document the boundary in the
[SDK guide](../../reference/RUNTIME-SDK-CONTRACT.md#local-computer-sessions)
and [Computer guide](../../reference/COMPUTER.md).
