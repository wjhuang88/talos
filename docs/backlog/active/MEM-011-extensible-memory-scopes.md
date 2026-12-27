# MEM-011: Extensible Memory Scopes And Automatic Migration

**Status**: Complete

| Field | Value |
|---|---|
| Story ID | MEM-011 |
| Type | Memory / Architecture Story |
| Priority | P1 |
| Source | [GitHub Issue #116](https://github.com/wjhuang88/talos/issues/116) |
| Selected Iteration | [I421](../../iterations/I421-notebook.md) |
| Depends On | MEM-001 storage; DATA-001 lifecycle; complementary to MEM-010 admission |

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | Own notebook identity, v1–v3 legacy classification, migration and erasure mappings |
| Claimed At | 2026-12-26 |
| Source Issue | #116 |
| Governance Claim PR | #1525 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [Independent technical, API and security review](https://github.com/wjhuang88/talos/pull/1531#issuecomment-8112231124) and [delegated maintainer decision](https://github.com/wjhuang88/talos/pull/1531#issuecomment-8113029635) for `8e21c8290`. All 22 checks passed. |
| Implementation PR | #1531 |
| Last Updated | 2026-12-27 |
| Handoff / Release Condition | Acceptance verified on main in #1531. Release and personal migration remain separate. |

Effective only on merge of [#1525](https://github.com/wjhuang88/talos/pull/1525) to main.

## Change control on 2026-12-26

The December revision of [#475](https://github.com/wjhuang88/talos/issues/475)
and [ADR-161](../../decisions/161-model-managed-notebook.md) supersede the
multi-dimensional reservation and legacy retrieval requirement below.
The live keys are trusted user and current durable session. Unknown scope
is quarantined. Automatic classification occurs on explicit enable, never
on disabled startup. Preserve old IDs, evidence, relationships, timestamps
and user access through read-only inspection. Require transactional counts,
retries, unsupported schema rejection, no reimport after erasure, old-writer
and rollback fixtures. Update the migration guide. Keep gaps on #116.

## Original scope before the December refinement

### Identity / Goal / Value

Reserve first-class, multi-dimensional memory ownership/applicability/visibility scopes and automatically migrate every supported legacy `memory.db` without data loss or retrieval broadening.

### Scope

- Separate origin provenance from retrieval applicability.
- Reserve owner, workspace, project/repository, session, agent/profile, audience, and future dimensions.
- Add explicit retrieval context and versioned ordered transactional migrations.
- Backfill legacy rows with an explicit compatibility scope and expose migration status safely.

### Exclusions

- No immediate scope-aware filtering policy, automatic scope inference, team/cloud sharing, vector dependency, or manual migration requirement.

### Dependencies

MEM-001 storage; DATA-001 lifecycle; complementary to MEM-010 admission

### Decision Links And Constraints

- Existing database content, stable IDs, evidence, contradictions, entities, graph edges, hashes, and timestamps are product data and must be preserved.
- Migration is automatic, ordered, transactional where possible, idempotent, and fail-closed.
- Unknown/malformed scope data never broadens visibility.

### Uncertainty And Validation Path

Select schema representation, compatibility scope, version ledger, rollback behavior, duplicate identity, workspace/project identity, and future-schema rejection in an accepted ADR before Ready.

### State / Status Owners

- Story status and acceptance: this file.
- Remote request state and discussion: GitHub Issue #116.
- Current operating view: `docs/BOARD.md`.
- Compact selection view: `docs/backlog/PRODUCT-BACKLOG.md`.

### User-Facing Documentation

Update user or SDK documentation only when observable behavior or a public integration contract changes.
Do not present this Story as shipped while it remains Refinement.

### Required Reads

- docs/backlog/active/MEM-001-layered-memory-foundation.md
- docs/backlog/active/DATA-001-local-data-lifecycle-storage-hygiene.md
- docs/backlog/active/MEM-010-user-origin-memory-admission.md
- crates/talos-memory/src/store.rs
- crates/talos-memory/src/lib.rs

### Acceptance For Behavior / Technical Work

- Fresh and every supported legacy fixture open at the newest schema automatically.
- Repeated migration is idempotent and failure rolls back without empty replacement.
- Legacy retrieval behavior is intentionally preserved through explicit compatibility scope.
- Identity/relationships/timestamps survive migration and future schemas fail closed without mutation.

### Residual Destination

Scope-aware ranking, sharing UX, and policy activation require separately selected follow-up Stories.

## Local migration checkpoint

The legacy formats do not establish both role and intended scope. Classify
suitable rows as pending and require an explicit owner confirmation of the
exact body and destination. Use a separate SQLite writer reservation while a
read-only snapshot scans the source. The reservation executes no data changes
and disables last-close checkpointing. Without a reservation fail closed.
The v1–v3 fixtures verify counts, private inspection, WAL readback, contention,
conflict, failed import rollback, retry, dismissal and no resurrection.

## Implementation review on 2026-12-27

The migration implementation at de99a0f2f is now wired into explicit
enable. The independent source check includes the owner, schema version,
row ID and content fingerprint. Fixtures cover old backups, changed source,
cross-owner handles and retirement after adoption. See the
[inspection and recovery procedures](../../reference/NOTEBOOK.md#review-older-data).
The original database and user-managed backups are retained.

The migration now checks both SQLite handles after acquiring the snapshot
and immediately before committing the result. The Unix interleaving test
replaces the source before reader open and after snapshot acquisition.
Both cases rejected the displaced source. A failed first classification
leaves no partial ledger. Session cleanup and a later retry still work.

The owner policy checks the physical legacy path for first activation
with a source, inspection and adoption. Denying a read cannot silently
skip classification. Ledger queries and reactivation after cutover do
not depend on the source. A separate test process exited after staging
two dispositions and an epoch but before commit. Recovery kept the
notebook disabled, the ledger empty, the old source byte-identical and
the previous session retirement effective. Retrying twice counted two
rows in total. Windows has a separate native source rename regression.

Review of 91ae75f48 identified an interrupted source writer as distinct
from an interrupted destination. The new subprocess fixture flushed an
uncommitted change before exiting. The earlier reader incorrectly let
SQLite recover the source on activation. The corrected reader rejects a
rollback journal before opening SQLite and holds a read-only transaction
through reservation. The fixture verified byte preservation of both
files, disabled consent, an empty ledger and successful retry after
separate SQLite recovery. Detached journals and WAL sidecars also block
classification. See [recovery](../../reference/NOTEBOOK.md#review-older-data).

## Verified merge

Completion Commit: 6310b9a3cea881b2f7138b2c528f0b715b62f917

Explicit enable classifies v1–v3 sources without granting model access
to pending entries. CLI checks in disposable profiles confirmed exact
body matching, rejected a stale deletion, allowed export while disabled
and kept erased pages absent after reactivation. Each source remained
byte-identical. [Windows](https://github.com/wjhuang88/talos/actions/runs/52058942542/job/160968178122)
also verified that an open snapshot blocks rename until released.
A rollback journal or detached sidecar still requires owner recovery.
See [inspection and recovery](../../reference/NOTEBOOK.md#review-older-data).
No personal database was converted.

See [I421 validation](../../iterations/I421-notebook.md#verified-merge)
for the [implementation](https://github.com/wjhuang88/talos/pull/1531) and
[platform results](https://github.com/wjhuang88/talos/actions/runs/52058942542).
