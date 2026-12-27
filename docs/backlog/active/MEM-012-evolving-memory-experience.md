# MEM-012: Model-managed global and session notebook

| Field | Value |
|---|---|
| Story ID | MEM-012 |
| Type | Memory / Transition |
| Priority | P1 |
| Status | Review |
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
| Last Updated | 2026-12-27 |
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

## Implementation review on 2026-12-27

The [ADR inventory](../../decisions/161-model-managed-notebook.md#public-symbol-and-table-disposition)
was rechecked against 3d9d7ffc5fb830d3ec0d264d32ff7e3a3c0a8477.
The cutover deletes nine old Rust files with 4,471 lines. These include
benchmark, consolidation, entities, graph, prompt, storage_contracts,
store, tests and types at the old crate root. The replacement has a single
notebook module with domain contracts, a selectable SQLite adapter, page
operations, legacy inspection and fixtures. The reusable sensitivity check
remains in lib.rs.

The old callback, store, persistence, item, kind, extractor, candidate,
formatter, configuration, memory query, section setter and lazy open
symbols occurred in 23 files under crates, tests and scripts. None remain
there. The old configuration key survives only in rejection and round-trip
tests. The CLI regression target keeps its historical filename and checks
the absence of automatic injection. The old database name is confined to
the legacy path selector, reader and fixtures. Consolidate and retention only return
migration guidance. Dated architecture and STORE-002 inventories, older
ADRs, iterations and benchmark results are historical evidence. Other
graph, retention and lexical interfaces belong to separate domains.

Agent drops its direct memory dependency. The storage crate drops core
and tracing. Its SQLite feature enables bundled SQLite with hooks, limits,
the clock used for local timestamps and tempfile for initial publication.
The domain can validate RFC 3339
without SQLite. Runtime adds opt-in notebook contracts. The existing
local-storage feature selects the adapter for CLI and Desktop. Session
retains its own SQLite dependency. The [migration notice](../../releases/notebook-migration.md)
covers source compatibility and pins the removal to the next incompatible
release. See [I421](../../iterations/I421-notebook.md) for validation and
the remaining merge gates.
