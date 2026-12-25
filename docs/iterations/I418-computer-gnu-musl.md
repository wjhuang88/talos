# I418 Select a static musl Computer helper from an embedded GNU host

> Document status: Active
> Published plan date: 2026-12-25
> Planned objective: Let an embedding application select a compatible local helper without replacing its GNU host.
> MVP deliverable: A Linux GNU Rust consumer that selects and supervises a same-architecture static musl Computer package.

[COMPUTER-005](../backlog/active/COMPUTER-005-gnu-musl-helper.md) · [#1512](https://github.com/wjhuang88/talos/issues/1512) · [ADR-159](../decisions/159-computer-gnu-musl.md)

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

[#1513](https://github.com/wjhuang88/talos/pull/1513) proposes ownership and activation together. Both take effect only on merge to main.

## Selection on 2026-12-25

At `f000996a7`, the 409 numbered iteration files retain I164 and I404
paused, I249 planned and deferred, and I277, I302 and I318 in Review for
their existing evidence. I324 stays decision-blocked on Git. No separate
Blocked header. Retain the independent I340, I363 and I417 assignments.
Open #1089, #1445, #1473 and #1510 own no part of this selection. Reconcile
shared CI and index files without changing those projects. The maintainer
requested #1512 alongside that work. The [I415](I415-computer-musl.md)
download policy is complete. This is a new SDK objective.

Select the ready COMPUTER-005 Story with no parent. The verified local
session from [I411](I411-computer-session.md), Linux packages from I415
and the [producer source](https://github.com/wjhuang88/talos-plugins/commit/ae68a51c2d2ead362f6be0d9b8b3b11dab55cda1)
are available. Keep the producer, published versions and operator defaults
unchanged. No TUI fallback or native library loading.

## Execution and validation

1. Confirm the effective claim on main before branching for code. Add
   failing tests for [the Story criteria](../backlog/active/COMPUTER-005-gnu-musl-helper.md#acceptance).
   Implement the archive checks, then pass the explicit choice through the
   existing local application selection path. Update the SDK and Computer
   guides, owners, indexes, Board and Issue.
2. Run locked Rust 1.99.0 focused tests, both governance validators and
   `./scripts/release_preflight.sh`. Cover both CPU mappings, mismatches,
   static PIE, dynamic dependencies, invalid package identity, digest,
   protocol and cancellation. Preserve exact host, CLI and TUI behavior.
3. Exercise a GNU consumer on native x86_64 and aarch64 with trusted local
   musl builds. Use a test PID and private profile. Observe denial, a
   grant for each allowed request, handshake, capabilities, open, close
   and confirmed shutdown. Never operate a user desktop or run downloaded
   files. Obtain independent security, API and technical reviews, applicable
   CI, remote reconciliation and final head, base, feedback and tree checks.

Work mode: Standard. No deferred tracker. Use an isolated worktree and bounded
local builds. Only normal PR, CI and Issue synchronization under the existing
delegation. No release or repository settings changes. Local Linux session
services remain necessary for actual desktop operations. If unavailable,
refuse selection or the affected operation. Do not introduce a fallback.
Checkpoint evidence here. On interruption verify main and ownership before
resuming at the first incomplete step. Keep gaps on #1512. On failure
withhold the opt-in or revert by reviewed PR, preserving recovery state.
