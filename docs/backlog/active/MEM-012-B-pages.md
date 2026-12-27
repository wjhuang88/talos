# MEM-012-B Bounded notebook operations

Status: Complete

Product Story · [Parent MEM-012](MEM-012-evolving-memory-experience.md)
· [#475](https://github.com/wjhuang88/talos/issues/475)
· [I421](../../iterations/I421-notebook.md)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | Implement the scoped page store, source checks, concurrency and lifecycle controls |
| Claimed At | 2026-12-26 |
| Source Issue | #475 |
| Governance Claim PR | #1525 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [Independent technical, API and security review](https://github.com/wjhuang88/talos/pull/1531#issuecomment-8112231124) and [delegated maintainer decision](https://github.com/wjhuang88/talos/pull/1531#issuecomment-8113029635) for `8e21c8290`. All 22 checks passed. |
| Implementation PR | #1531 |
| Last Updated | 2026-12-27 |
| Handoff / Release Condition | Acceptance verified on main in #1531. Release and personal migration remain separate. |

Effective only on merge of [#1525](https://github.com/wjhuang88/talos/pull/1525) to main.

## Acceptance

Exercise list, literal search, read, write and delete against a private
SQLite profile. Verify two users with two sessions each, stale writes,
duplicate invocation, limits, paging, Unicode, corruption, interruption,
disabled access, source exclusion, restart and session erasure. No graph
or ranking. MEM-011 owns legacy classification. Publish the page contract
and limits in the SDK migration guide.

## Required Reads

- [Execution order and validation](../../iterations/I421-notebook.md)
- [Contract and exclusions](../../decisions/161-model-managed-notebook.md)

## Residual Destination

Keep unverified acceptance here and in I421 with the next executable check.

## Local candidate

Scoped SQLite transactions, revocable consent, bounded Unicode navigation,
CAS and replay rejection passed focused tests. Integration with the host,
the legacy reader and final validation remains outstanding.

## Implementation review on 2026-12-27

STORE-002 contracts now live in talos-memory/notebook/storage_contracts.rs.
The [SDK guide](../../reference/RUNTIME-SDK-CONTRACT.md#replace-the-notebook-store-in-an-sdk-host)
documents storage selection and the trusted grant. The independent client
implements both traits and all five operations. The shared checks cover
bad output shapes, limits, origin and cancellation. The SQLite suite covers
concurrent mutation, replay, disable and retirement. User and session keys
are supplied by the host. The store must atomically enforce revocation.

Two new tests reproduced a stale session write after deletion before the
first enable, including during concurrent activation. The corrected adapter
records retirement in an inactive notebook and never classifies legacy
entries during deletion. Both tests passed in the 27-test locked storage
suite. Session cleanup attempts retirement before removing pending files.
A damaged destination keeps the files and transcript available for retry.

At 100,000 receipts the original quota check masked a replay conflict.
The corrected transaction detects a replay first and rolls back a new
over-quota receipt. The regression checks the error, unchanged receipt
count and unchanged pages. The SDK fixture now enforces the same ceiling.

## Verified merge

Completion Commit: 6310b9a3cea881b2f7138b2c528f0b715b62f917

The locked storage suite passed 31 local tests. The standalone SDK
client used a host store to exercise all five operations without selecting
the local notebook adapter. At the 100,000-receipt limit, a valid
replacement preserved the existing page, revision and receipt count.
After one fixture slot was freed, the same request succeeded once and
its replay conflicted. SQLite also reports replay before capacity.
Session storage retains its separate SQLite dependency.

See [I421 validation](../../iterations/I421-notebook.md#verified-merge)
for the [implementation](https://github.com/wjhuang88/talos/pull/1531) and
[platform results](https://github.com/wjhuang88/talos/actions/runs/52058942542).
