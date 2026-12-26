# MEM-012: Evolving Memory Experience

| Field | Value |
|---|---|
| Story ID | MEM-012 |
| Type | Memory / Architecture Intake |
| Priority | P1 |
| Status | Intake / Unclaimed |
| Source | [GitHub Issue #475](https://github.com/wjhuang88/talos/issues/475) |
| Selected Iteration | None |
| Depends On | ADR-016; MEM-010; MEM-011; existing talos-memory storage and retrieval |

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Unclaimed |
| Responsible Actor | Not assigned |
| Executing Agent | Not assigned |
| Work Slice | Requirement intake only; no memory schema or runtime changes |
| Claimed At | Not applicable |
| Source Issue | #475 |
| Governance Claim PR | Pending |
| Authorization Mode | Not applicable |
| Authorization Evidence | Not applicable |
| Implementation PR | Not started |
| Last Updated | 2026-09-02 |
| Handoff / Release Condition | Reconcile ADR-016 and scope/migration ownership, then select bounded child slices. |

## Scope

Record the architecture direction for outcome-aware procedural experience, lifecycle/revision,
bounded Reflection, and task-aware Recall while preserving the existing layered Memory model.
This intake does not authorize schema, persistence, ranking, or prompt-injection changes.

## Residual Destination

Data-model characterization and each implementation child require separate ADR/refinement, iteration,
effective claim, migration evidence, and security review where applicable.

## Change request on 2026-12-26

The December 4 and 5 revisions of [#475](https://github.com/wjhuang88/talos/issues/475)
replace the September direction. I421 proposes a local, opt-in notebook for the
current model, with one user book and one session book. Retire the old live
engine and preserve the source database for controlled migration. Coordinate
user provenance with #114 and scope and migration with #116. The draft has no
ownership or activation effect.
