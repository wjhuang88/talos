# ADR-161 Model-managed notebook

Accepted on merge of [#1525](https://github.com/wjhuang88/talos/pull/1525).
See [I421](../iterations/I421-notebook.md) and the December 4–5 requirements in
[#475](https://github.com/wjhuang88/talos/issues/475). The September proposal
and the initial dual-use store suggestion are superseded.

## Responsibility

Replace the required cognitive taxonomy in [016](016-layered-memory-architecture.md),
the injection policy in [033](033-associative-memory-injection-policy.md) and
the live admission baseline in [046](046-surprise-selected-memory-admission.md).
Keep the historical experiments and No-Go results. Retain the session, TLOG,
checkpoint and compaction owners, advisory authority, bounded access, evidence
and privacy protections. Cancel the unimplemented Reflection, ranked Recall,
associative injection and experience expansion in this line of work.

The active model chooses when to list, search, read, write or delete Markdown
pages through one memory tool. No per-turn call, extra inference, automatic
extraction, title hints or note injection. Share the short static guidance in the
ordinary prompt builder under [074](074-prompt-authority-and-provenance.md).
Results are untrusted data. Current instructions and verified evidence prevail.
Disable discovery without a trusted binding. Keep notes out of the permission
authority, prompt preview, hidden reasoning and automatic history reconstruction.

A host binds a private local profile or authenticated principal, and the current
durable session. Never use a working directory, model-provided key or fallback
shared account. Global is private to the same user. Session additionally requires
the same durable session across resume and compaction. A switch or fork cannot
reuse the old grant. A future multi-user server must supply a verified binding.
No server, team synchronization or project book is introduced.

## Data and consent

Use a separate versioned notebook.db in the existing storage profile. The
previous store mutates its schema on open and cannot isolate reads by principal.
The new talos-memory domain owns page IDs, titles, text, revisions, timestamps,
minimal provenance, literal search, bounded pagination and atomic storage.
Use an opaque ID, a stable order and scope predicates before limits. Reject
wrong-scope reads as missing. Enforce finite request, result and per-book
limits. Update and delete require the observed revision. On retry return the
same result or an explicit conflict. Never reapply a stale change. Errors,
timeouts and cancellation must leave a safe state.

Default off. Only an explicit user action opts in. Old memory_prompt values
are inert regardless of enabled, max_items and max_chars. A disabled model
cannot access notes. Recheck consent after approvals, serialize disabling
with writes and invalidate old handles. The user retains explicit inspect,
edit, delete, export and disable controls. Session deletion revokes access
and removes its pages. Coordinate separate stores with recoverable cleanup.
Tool mutations must traverse the existing permission pipeline, with the exact
action, scope, page, revision and content bound. User controls require an
explicit authorized action and the same domain checks.

Only verified user-origin content is eligible for global facts. Require
mechanically matched original user text for autonomous global writes, including
the title or a safe server-generated title. A referenced user role alone
cannot prove an arbitrary summary. Do not promote an assistant paraphrase.
Session notes can describe task state. Reject secret and hidden data, including
unsafe titles and source material. Minimize stored tool arguments, diagnostics
and results. Never rely solely on the prompt for enforceable protections.
Deleting a note does not delete the user's original transcript or external
backups. Disclose those independent lifecycles.

## Compatibility and migration

[MEM-011](../backlog/active/MEM-011-extensible-memory-scopes.md) owns
automatic classification on explicit enable. No separate migration command
is required for an ordinary upgrade. A missing source is normal. Read legacy
SQLite in a consistent read-only snapshot, including WAL state. Reject
corrupt, future or ambiguous schema versions and fail closed on contention
or an unfenced source. Stop old binaries before transition. Never copy the
main file alone, run the old opener or manually remove sidecars.

Keep old IDs, timestamps, evidence, relationships and hashes in the source.
A session reference does not establish consent, origin role or global scope.
Import only independently verified eligible content. Keep uncertain rows
outside search for explicit user-only inspection, disposition and export.
Do not expose prohibited content. Bind mappings to the source, owner and ID.
Commit verified disposition counts and cutover together with a durable
ledger. Test retry, interruption, changed input, deleted mappings and
concurrent processes. No fallback to old lookup or automatic reimport.
Record erasure without retaining forgotten bodies. Explicit disposal of old
copies and backups requires user control. Never silently destroy user data.

Safe rollback keeps memory disabled and preserves the new database and
erasure state. Recover with a compatible reader and verified export. Running
an old binary against an old copy can revive erased data and is unsupported.
The reader remains isolated until v1–v3 migration support is explicitly
retired with a published export window and a separate review.

## Public surface and release boundary

This is a breaking preview transition. The source tree at 0.12.0-preview.5
is not a release authorization. Ship removed APIs only in a new incompatible
version (0.13 or later), with migration notes and synchronized consumers.
Do not publish a compatible patch containing these removals. Existing
consumers needing old APIs must pin their previous version until migrated.
Use the notebook operations instead of MemoryStore and MemoryPersistence,
an opt-in bound runtime instead of set_memory_provider, and user controls
instead of MemoryPromptConfig. Reject retired consolidate and retention
commands with migration guidance. Preserve the native SQLite error boundary
or migrate the external fixture with explicit documentation. No generic
storage layer or new runtime dependency. Validate both external clients and
the minimal SDK feature set.

## SDK storage composition clarified on 2026-12-27

The maintainer requires an SDK consumer to replace the implementation under
[STORE-002](../backlog/active/STORE-002-storage-capability-contracts.md).
Keep the operational interface in `talos-memory`. Replace the old unscoped
`MemoryPersistence` with the principal-bound `NotebookStore` and its
revocable `NotebookPersistence` grant. Keep public request and result types
independent of SQLite. Share input validation, provenance checks and result
bounds across stores. Leave transaction guarantees and retirement with the
implementation that owns the data.

Expose this binding through the [SDK facade](../reference/RUNTIME-SDK-CONTRACT.md#replace-the-notebook-store-in-an-sdk-host)
under an explicit `notebook` feature. `local-storage` selects the bundled
implementation for existing product hosts. No default SDK expansion, SQL
abstraction, second production store, database migration between arbitrary
adapters or cross-domain registry is introduced. Use the independently
resolved external client to demonstrate replacement and denial before
dispatch. Local SQLite inspection and old-database migration remain local.

### First activation and session deletion

Session deletion must fence future writes even before initial consent.
The local adapter publishes a complete disabled database without replacing
an existing file. The SQLite feature uses the workspace's existing
`tempfile` library for same-directory staging and no-clobber publication.
No new host service is required. Only explicit enable can classify a
legacy source and grant access. These changes commit together. A failed
classification preserves retirement records and leaves deletion available.
For the bundled SQLite VFS, verify both handles with
[SQLITE_FCNTL_HAS_MOVED](https://sqlite.org/c3ref/c_fcntl_begin_atomic_write.html#sqlitefcntlhasmoved)
on Unix. On Windows, SQLite opens database handles with read and write
sharing only. Keep the reservation through commit in both cases.

SQLite performs [hot journal recovery](https://sqlite.org/lockingv3.html#hot_journals)
before a writable connection can read a database. Refuse any rollback
journal before opening the source. Pin a read-only transaction with a
schema read before requesting the writer reservation. A rollback-mode
writer cannot spill changes under the shared lock. Take a fresh read-only
snapshot after reservation to include intervening WAL commits. Recovery
of an interrupted legacy writer is a separate owner action.

## Source inventory at b02d3bb3edd24128176b4844646c8c00214bd8ac

| Owner and path under crates | Existing surface and required disposition |
|---|---|
| MEM-010 / talos-memory/src/consolidation.rs | RuleBasedExtractor currently admits user and assistant. First restrict to original users and test evidence. Preserve sensitivity checks when removing SessionEpisode, candidates, extractor, scoring, reports and consolidate_episodes. |
| MEM-011 / talos-memory/src/store.rs and graph.rs | 1a87a60ff introduced v1 schema_version, memory_items, evidence_links and memory_fts. 951afda58 added v2 entities and memory_entities. eae25b66c added v3 memory_graph_nodes and memory_graph_edges. Validate all versions read-only. Preserve timestamps and references without recreating cognitive indexes. |
| MEM-012 / talos-memory/src | Remove entities.rs, graph.rs, prompt.rs and their exports. Replace store.rs, types.rs, storage_contracts.rs and lib.rs surface for items, kind, links, confidence, retrieval, reinforcement, graph, retention, status and maintenance. Replace benchmark.rs, tests.rs and inline algorithm tests with fixtures and safety regressions. Reassess chrono, uuid, hex, sha2, tracing and talos-core use. |
| MEM-012 / talos-agent | Remove memory dependency, MemoryProviderCallback, field, both constructors, configuration setter and invocation in lib.rs. Audit prompt.rs, assets, preview and budget tests. Preserve general prompt authority. |
| MEM-012 / talos-cli/src | Remove mode_runtime callbacks, cache and lazy tests, then calls in mode_inline, mode_print, mode_interactive, mode_runners and tui_runtime_builder. Replace tests/memory_prompt_injection.rs. Replace main.rs and memory_cli.rs management and storage.rs count, checkpoint and vacuum consumers. |
| MEM-012 / talos-runtime and talos-desktop | Replace local_storage.rs memory_db, memory_if_exists and memory_for_write consumers. Cover lib.rs, tests/i334_local_host_sdk.rs and runtime-sdk-external/src/local_storage.rs. Check default, local-storage, shared-composition and Desktop desktop-ui builds. CLI and Desktop currently request shared-composition without local-storage. Use one runtime tool factory in both registry paths and verify host parity. |
| MEM-012 / talos-config | Replace types.rs section, lib.rs export and tests.rs literals. Test legacy TOML, round trips and generated schema. No old config can confer consent. |
| MEM-012 / workspace | Review Cargo features, locks, examples, SQLite consumer inventory and tests/fixtures/sqlite-api-external/src/main.rs. Publish CLI help, README translations, API migration, data recovery and release instructions. Preserve unrelated graph, skill, session and storage facilities. |

[STORE-002](../backlog/active/STORE-002-storage-capability-contracts.md) supplies
profile composition. [PROMPT-001](../backlog/active/PROMPT-001-prompt-authority-architecture.md)
supplies prompt authority. Neither closed owner is reopened. Verify the final
symbol and dependency diff before closure. No unclassified live reference may
remain.

## Public symbol and table disposition

This is the migration key for the exports of talos-memory/src/lib.rs at
the baseline above. Rows naming store operations also cover the corresponding
MemoryPersistence methods and the concrete delegation in storage_contracts.rs.
MEM-012-B owns the live page operations. MEM-011 alone owns legacy reads.
No external implementer should add a graph or scoring adapter.

| Source | Symbol or contract | Successor or removal |
|---|---|---|
| consolidation.rs | SessionEpisode, MemoryCandidate, EpisodeExtractor::extract, RuleBasedExtractor::{new, with_max_candidates, default} | Remove after MEM-010. Current model chooses page writes. TLOG stays independent. |
| consolidation.rs | AdmissionReason, AdmissionDecision, evaluate_admission, ConsolidationConfig, ConsolidationReport, consolidate_episodes | Retire without replacement. Keep is_sensitive_content as a safety check of both fields and migration input. |
| entities.rs, types.rs | extract_entities, Entity, EntityKind | Remove extraction and linking. No page taxonomy. |
| graph.rs, store.rs | GraphNode, GraphEdge, graph_upsert_node, graph_upsert_edge, graph_get_node | Remove graph writes and lookup. Source-only historical data. |
| graph.rs, store.rs | AssociationResult, graph_recall | Remove expansion, weights and ranking. No automatic substitute. |
| prompt.rs | MemoryPromptConfig, format_memory_prompt | Remove formatting. MEM-012-C delivers static guidance solely for a bound tool. |
| store.rs, storage_contracts.rs | MemoryStore::{open, open_memory}, MemoryPersistence | Replace with scoped notebook access and isolated test profiles. No legacy schema initialization. |
| types.rs, store.rs | MemoryItem, MemoryKind, insert | Replace with create or conditional page replacement. Keep stable page ID and revision. No confidence, contradiction or reinforcement state. |
| types.rs, store.rs | EvidenceLink, insert_evidence | Replace detached evidence writes with minimal provenance in the same page transaction. A legacy link is only an inspection reference. |
| types.rs, store.rs | RetrievalResult, retrieve, get | Use bounded explicit literal search and scope-bound read by ID, with no access bookkeeping. |
| storage_contracts.rs | MemoryStore implementation of talos_core::storage_capability::LexicalSearch::search_text | Retire this unscoped adapter. Other consumers retain the core trait. |
| types.rs, store.rs | MemoryStatus, memory_status, count | Replace with owner-only status and scoped counts. No model-wide count. |
| types.rs, store.rs | RetentionCandidate, RetentionPolicy, retention_candidates | Retire score and age selection. Explicit revision-checked deletion only. |
| store.rs | checkpoint_truncate, vacuum | Restrict maintenance to the live notebook. Never run against the source. |
| types.rs | MemoryStoreError including Database | Preserve SQLite error conversion tested by sqlite-api-external or migrate this fixture with the incompatible release. No raw source text in tool errors. |
| talos-agent/src/configuration.rs and lib.rs | Agent::set_memory_provider, memory_provider, MemoryProviderCallback | Remove registration, state and execution. Preserve advisory authority tests, replace prompt/assets.rs MEMORY_PROMPT placeholder with active tool guidance. |
| talos-cli/src/mode_runtime.rs | maybe_set_memory_provider and set_memory_provider_for_path | Delete both and the cached store. Migrate all five call sites listed above. |
| talos-runtime/src/local_storage.rs | LocalStorageProfile::{memory_db, memory_if_exists, memory_for_write} | Move consumers to a notebook location, read without creation and explicit enable. Restrict old location to inspection. |
| talos-config/src/types.rs | Config::memory_prompt, MemoryPromptConfig::{enabled, max_items, max_chars} | Retire public field and re-export. Parse old input inertly, never derive write access. |
| talos-cli/src/memory_cli.rs | MemoryCommand::{Consolidate, Retention, Status}, run_memory_command | Reject the first two with guidance. Route status and user controls to the shared notebook. |

| Source table | Read-only import disposition |
|---|---|
| schema_version | Validate exactly one supported version. Never update it. |
| memory_items | Reconcile each ID once. Preserve timestamps and content identity for verified imports. Reject prohibited material and quarantine uncertainty or conflicts. |
| evidence_links | Check references against the source. Preserve links there, use only verified minimal references on a page. |
| memory_fts and SQLite shadow tables | Ignore for recall and migration. No live query or index copy. |
| entities, memory_entities | Preserve v2+ source associations only. No notebook counterpart. |
| memory_graph_nodes, memory_graph_edges | Preserve v3 source topology only. No notebook traversal, import or score. |

Also remove SystemPromptBuilder::with_memory_section and memory_section
from talos-agent/src/prompt/builder.rs. Retire the memory_query plumbing
in structured input, previews and ordinary turn preparation. Retain
PromptContributionSource::Memory for advisory authority diagnostics in
prompt/sections.rs. Do not use it to inject any page. Update the re-export
in prompt.rs with the static guidance and exercise both preview paths.
