# PLUGIN-002-AD Release signed store locks at the end of local ownership

Status: Review

[PLUGIN-002](PLUGIN-002-official-bundle-delivery.md#remaining-stage-3-ownership) / [#1189](https://github.com/wjhuang88/talos/issues/1189). The claim and [I404](../../iterations/I404-signed-store-locks.md) took effect in [#1444](https://github.com/wjhuang88/talos/pull/1444) at [287fde69](https://github.com/wjhuang88/talos/commit/287fde6970686a4eeb80f052f7631abde9c69bc9). An operator should be able to repeat a preview or uninstall after the last active user has finished, even if a child process retains a duplicate descriptor.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-AD release signed store locks after the final local owner finishes |
| Claimed At | 2026-12-21 |
| Source Issue | #1189 |
| Governance Claim PR | #1444 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The sole maintainer authorized reviewed merges after verification. Require independent security, API and technical review for [#1444](https://github.com/wjhuang88/talos/pull/1444) and its implementation. Record the maintainer decision separately. |
| Implementation PR | Not started |
| Last Updated | 2026-12-21 |
| Handoff / Release Condition | Prove immediate lock reuse with a passive duplicate, continued exclusion with a real owner and safe failure recovery. Keep user storage, releases and policy unchanged. |

## Problem

At `321c7f78` the signed store uses file close to end each lock. A second process retaining the same open file description can keep a writer out after the last Talos operation has ended. [The Linux control](../../iterations/I404-signed-store-locks.md#evidence-before-activation) reproduced this for both the installation anchor and version receipt. A conflicting acquisition must still fail while a legitimate reader or writer owns the lock.

## Acceptance

| Given | When | Required result |
|---|---|---|
| A disposable signed store with two versions and a passive duplicate in a child | The installation or receipt owner finishes on a cooperating Unix filesystem | An independent caller with no competing owner sees the committed state without waiting for the child. A stale approval still fails and no unauthorized change occurs. |
| Two independent readers or a retired language with a retained provider reference | One reader or the session owner stops | Deletion remains blocked until the final legitimate reference ends. An independent writer also blocks all conflicting acquisitions. |
| An acquisition fails, a different process drops a copied guard or an operation is cancelled | The scope ends | No other owner's lock is released. Preserve cancellation, interrupted removal, checked re-preview and recovery. Cleanup cannot panic or replace an already committed result. |
| The installer or optional reviewer is interrupted | The operator reads status again | Permanent anchors, receipts, trust history, exclusions and independent review evidence keep their current semantics. A crash or failed unlock can still require waiting for OS cleanup. |

## Required reads

Read [ADR-152](../../decisions/152-signed-store-locks.md), [installation](../../decisions/117-signed-offline-bundle-installation.md), [managed sessions](../../decisions/125-managed-language-session.md), [uninstall](../../decisions/126-managed-bundle-uninstall.md), [publisher review](../../decisions/150-preview-publisher-review.md), [I377](../../iterations/I377-session-lease-release.md) and [I404 verification](../../iterations/I404-signed-store-locks.md#verification-and-recovery). Use the existing [store assumptions](../../decisions/117-signed-offline-bundle-installation.md#authority-and-threats) and advisory locks on cooperative filesystems. Keep scope within the private Rust file guards of `talos-plugin::signed`, their existing consumers and tests. Keep [the operator guide](../../reference/LOCAL-BUNDLES.md#recover-an-interrupted-uninstall) in sync. No new lock protocol, API, format, native dependency, automatic retry, release, journal operation or real store mutation.

## Candidate on 2026-12-21

The [private guard](../../../crates/talos-plugin/src/signed/local.rs) releases a Unix lock in the acquiring process at the end of ownership. Live providers retain their receipt leases. The [four retained descriptor cases](../../../crates/talos-plugin/src/signed/tests/uninstall_tests.rs) failed before the fix and passed with the guard. [Local checks](../../iterations/I404-signed-store-locks.md#candidate-checks-on-2026-12-21) include the real CLI and a separate SDK consumer with both published language previews in disposable stores. Keep the claim open for native CI, Kit acceptance, review and the merge record.
