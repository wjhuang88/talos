# MEM-012: Model-managed global and session notebook

| Field | Value |
|---|---|
| Story ID | MEM-012 |
| Type | Memory / Transition |
| Priority | P1 |
| Status | In Progress |
| Source | [GitHub Issue #475](https://github.com/wjhuang88/talos/issues/475) |
| Selected Iteration | [I421](../../iterations/I421-notebook.md) |
| Depends On | ADR-161, MEM-010 and MEM-011 |

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | Coordinate the notebook transition and verify removal of the legacy cognitive code and public API migration |
| Claimed At | 2026-12-26 |
| Source Issue | #475 |
| Governance Claim PR | #1525 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Sole maintainer delegated concurrent delivery, independent Agent reviews and merges after checks. Require independent security, technical and API review and a separate maintainer decision for each candidate. |
| Implementation PR | Not started |
| Last Updated | 2026-12-26 |
| Handoff / Release Condition | Retain until the assigned acceptance has verified implementation evidence or an explicit handoff. |

Effective only on merge of [#1525](https://github.com/wjhuang88/talos/pull/1525) to main.

## Change control and acceptance

The December 4–5 revisions of [#475](https://github.com/wjhuang88/talos/issues/475)
supersede the September intake and its proposed Reflection, ranked Recall
and outcome-aware experience work. [ADR-161](../../decisions/161-model-managed-notebook.md)
records the migration decision and exact inventory. Retain the historical
experiments. No fifth layer, separate model, remote service, automatic
injection, transcript replacement or production data migration by the Agent.

Select the [user-only correction](MEM-010-user-origin-memory-admission.md),
[scope and migration](MEM-011-extensible-memory-scopes.md),
[page operations](MEM-012-B-pages.md) and [host integration](MEM-012-C-hosts.md)
in dependency order. This owner verifies final retirement. Remove legacy
algorithms, callbacks, score-based commands, config and unused dependencies.
Compare the final tree to the ADR inventory. Classify every residual as a
fixture, inert migration reader, history or unrelated feature. Verify external
API consumers, no automatic requests, no legacy fallback, data recovery,
user controls and live behavior. Require independent review and locked checks.

## Required Reads

- [Execution, evidence and residuals](../../iterations/I421-notebook.md)
- [Decision, disposition and API migration](../../decisions/161-model-managed-notebook.md)

## Residual Destination

Keep this Story open for any remaining engine, migration, host, model or
review gap. Update the architecture reference, README translations, SDK
and CLI migration guides before closure. A new store alone cannot close #475.
