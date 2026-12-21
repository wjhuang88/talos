# PLUGIN-002-AD Release signed store locks at the end of local ownership

Status: Paused

[PLUGIN-002](PLUGIN-002-official-bundle-delivery.md#remaining-stage-3-ownership) / [#1189](https://github.com/wjhuang88/talos/issues/1189). This proposal and [I404](../../iterations/I404-signed-store-locks.md) take effect only together on main. An operator should be able to repeat a preview or uninstall after the last active user has finished, even if a child process retains a duplicate descriptor.

## Pause on 2026-12-21

The maintainer moved trust work to [PLUGIN-003](PLUGIN-003-publisher-trust.md) / [#1447](https://github.com/wjhuang88/talos/issues/1447). Release the #1444 assignment without completion. [Draft #1445](https://github.com/wjhuang88/talos/pull/1445) at `226419601fd67db66558eed594630425a8761488` retains the proposed fix, tests and Windows test scheduling change. The local preflight passed 6,275 tests. No implementation merged. Leave the original scope and validation below as history. Resume only under a fresh claim after independent review of the remaining work.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Released |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-AD release signed store locks after the final local owner finishes |
| Claimed At | 2026-12-21 |
| Source Issue | #1189 |
| Governance Claim PR | #1444 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The sole maintainer authorized reviewed merges after verification. Require independent security, API and technical review for [#1444](https://github.com/wjhuang88/talos/pull/1444) and its implementation. Record the maintainer decision separately. |
| Implementation PR | #1445 |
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
