# COMPUTER-005 Explicit Linux helper selection for embedded GNU hosts

Status: Review

API Story · [#1512](https://github.com/wjhuang88/talos/issues/1512) · [I418](../../iterations/I418-computer-gnu-musl.md) · No parent

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | I418 explicitly select a same-architecture static musl Computer helper from an embedded Linux GNU host |
| Claimed At | 2026-12-25 |
| Source Issue | #1512 |
| Governance Claim PR | #1513 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The sole maintainer requested #1512 and delegated process-compliant merges after validation. Record independent technical, security and API reviews separately from the decision under the shared account. |
| Implementation PR | Not started |
| Last Updated | 2026-12-25 |
| Handoff / Release Condition | Verify explicit selection, default refusal and supervised local sessions on both Linux architectures. Retain exact-target defaults and recovery. |

[#1513](https://github.com/wjhuang88/talos/pull/1513) established ownership and activation on main at `efc4b3c90`.

## Request

An application that embeds Talos and uses GNU builds of GTK or WebKitGTK wants
to run a trusted static musl helper as a separate process. The reporter tested
package reading on x86_64 with preview.5. The GNU build rejected the musl file
and the musl build accepted it, as [#1496](COMPUTER-004-musl-download.md)
requires. The report covers neither execution nor aarch64.

Add an explicit target choice in the embedding API. Keep exact matching by
default. Exclude automatic fallback, changes to CLI and TUI selection or
downloads, in-process loading, new GNU packages and producer changes.

## Acceptance

- On Linux GNU x86_64 and aarch64, given a matching static musl package,
  the existing reader and application selection reject it. With explicit
  selection, `talos-plugin` and `talos-tools` accept the same checked bytes
  and report the actual GNU host and musl package targets separately.
- Require the [ADR-159](../../decisions/159-computer-gnu-musl.md) executable
  checks. Reject incompatible or dynamic executables, wrong architectures,
  invalid package identities, protocol mismatches and incorrect whole-file
  SHA-256 values. No package may choose its own validation policy.
- Verify startup, communication and child cleanup with trusted local builds.
  Retain application binding, consent for each operation and recovery without
  replay. Selection or refusal must never start the peer.

## Required reads

Review [ADR-155](../../decisions/155-computer-session.md),
[ADR-158](../../decisions/158-computer-platforms.md),
[ADR-159](../../decisions/159-computer-gnu-musl.md),
[`read_computer_package`](../../../crates/talos-plugin/src/archive/native.rs)
and [`LocalComputer::select_application`](../../../crates/talos-tools/src/computer_host/local.rs).
Document the boundary in the
[SDK guide](../../reference/RUNTIME-SDK-CONTRACT.md#local-computer-sessions)
and [Computer guide](../../reference/COMPUTER.md).

## Implementation review

`ComputerPackageTarget::StaticMusl` opts in for one local selection.
`read_computer_package_for` and `LocalComputer::select_application_for`
retain the actual host and verified package targets. Existing callers
keep exact matching. See the [SDK example](../../reference/RUNTIME-SDK-CONTRACT.md#a-static-musl-helper-for-a-gnu-application)
and [I418 validation](../../iterations/I418-computer-gnu-musl.md#local-validation).
The published preview.5 predates these APIs.
