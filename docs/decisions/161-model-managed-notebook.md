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
