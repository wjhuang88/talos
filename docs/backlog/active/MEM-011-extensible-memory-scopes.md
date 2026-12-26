# MEM-011: Extensible Memory Scopes And Automatic Migration

| Field | Value |
|---|---|
| Story ID | MEM-011 |
| Type | Memory / Architecture Story |
| Priority | P1 |
| Status | In Progress |
| Source | [GitHub Issue #116](https://github.com/wjhuang88/talos/issues/116) |
| Selected Iteration | [I421](../../iterations/I421-notebook.md) |
| Depends On | MEM-001 storage; DATA-001 lifecycle; complementary to MEM-010 admission |

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | Own notebook identity, v1–v3 legacy classification, migration and erasure mappings |
| Claimed At | 2026-12-26 |
| Source Issue | #116 |
| Governance Claim PR | #1525 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Sole maintainer delegated concurrent delivery, independent Agent reviews and merges after checks. Require independent security, technical and API review and a separate maintainer decision for each candidate. |
| Implementation PR | Not started |
| Last Updated | 2026-12-26 |
| Handoff / Release Condition | Retain until the assigned acceptance has verified implementation evidence or an explicit handoff. |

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
