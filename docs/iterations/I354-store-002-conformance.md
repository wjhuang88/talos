# I354 STORE-002 local storage conformance

Status: Complete

Completion Commit: e3e2b32b9a1223d25d290f0ff9905b0c95b2fe1c, dd7177125770ffa5ded76511c855f3e8b678c025

Source: [#670](https://github.com/wjhuang88/talos/issues/670). F was activated by #1204. Implementation #1205 and supplemental tests #1206 have merged to main.

## Selection inventory

I354 continues accepted STORE-002 A–E. Carry forward the I352 selection dispositions for I164, I249, I277, I302, I318, I324 and I329. I352 and I353 have since completed. The open I334 shutdown, I339 hosted search, I340 provider authorization and TUI performance acceptance candidates retain their owners. F exercises the existing storage profile at its domain boundaries. Host wiring and cross-host equivalence remain with ARCH-035. At selection, #1204 was the sole open STORE-002 F candidate.

## Deliverable

Compare the local profile and direct domain stores using deterministic fixtures for persisted results, typed failures, replay and reopen. Record source locations, commands and results for each criterion. Document verified contract boundaries in the storage architecture reference and resolve gaps before owner-first closeout.

## Phase 1 required deliverables

1. Complete inventory of current storage/retrieval/semantic capability usage.
2. Accepted capability taxonomy and ownership map.
3. Narrow capability interfaces for all accepted capability points.
4. Existing domain Store/Repository interfaces made explicit where currently concrete-only.
5. Existing SQLite/TLOG/JSONL implementations adapted/delegated to the new contracts.
6. Explicit unavailable semantics for capabilities without an implementation, especially vector search and optional semantic capabilities.
7. One default local composition profile/bindings object representing current behavior exactly.
8. Authority/rebuildability classification for every durable/indexed data family.
9. Characterization/conformance tests proving old behavior remains unchanged behind the interfaces.
10. Architecture documentation showing how future server/Zvec implementations bind without redefining runtime/domain contracts.

---

## Hard zero-behavior-change acceptance criteria

Phase 1 is accepted only if all of the following remain unchanged unless an independently governed fix is explicitly split out:

- [x] SQLite schemas are unchanged.
- [x] SQL statements and query semantics are unchanged.
- [x] migration/version behavior is unchanged.
- [x] transaction boundaries and transaction modes are unchanged.
- [x] locking/busy/retry behavior is unchanged.
- [x] TLOG format is unchanged.
- [x] JSONL format is unchanged.
- [x] persistence paths and filenames are unchanged.
- [x] Session source-of-truth rules are unchanged.
- [x] FTS query syntax, ranking, filtering, and snippets are unchanged.
- [x] existing failure behavior is unchanged.
- [x] runtime/session/permission authority is unchanged.
- [x] current local CLI/TUI/Desktop behavior is unchanged.
- [x] no new production storage dependency is added.
- [x] SQLite remains the current relational/FTS implementation.
- [x] TLOG/JSONL remain the current Session transcript implementations.

---

## Architecture acceptance criteria

- [x] Every current persistence/retrieval responsibility has exactly one explicit capability classification.
- [x] Log, Relational, Object, Lexical Search, Vector Search, Embedding, and Rerank boundaries are either implemented by the current system or explicitly unavailable.
- [x] Semantic retrieval is modeled as composition rather than a monolithic storage engine.
- [x] Domain invariants remain in domain Stores/Repositories rather than generic capability providers.
- [x] No generic ORM/query DSL is introduced.
- [x] Existing `SessionStore` is reused rather than replaced solely for architectural symmetry.
- [x] Existing SQLite consumers remain implementation owners unless a later migration explicitly moves them.
- [x] Upper runtime/composition code no longer needs SQLite-specific knowledge to describe required capabilities.
- [x] The default local capability profile reproduces current behavior exactly.
- [x] A future `SERVER-002` relational implementation can bind without changing domain contracts again.
- [x] A future Zvec retrieval implementation can bind without changing domain contracts again.

---

## Session evidence at `4db5841e`

- `cargo test --locked -p talos-session --lib search` passed 8 tests. The SessionIndex fixtures exercise BM25, phrase queries, limits, snippets and absence of results. The manager fixture verifies that a new Session becomes searchable after index update.
- `cargo test --locked -p talos-session --lib binding` passed 18 tests. The durable binding fixtures exercise identity and byte preservation across reopen, schema initialization rollback, migration preserving existing rows, and typed busy exhaustion.
- Session lexical search belongs to the derived SessionIndex projection. External session identity mappings belong to the authoritative durable bindings store. See the [capability inventory](../reference/STORE-002-I321-CAPABILITY-AUTHORITY-INVENTORY-2026-11-10.md).
- These runs establish existing local behavior. The lexical interface and the public domain transaction fixture are covered below.

## Capability evidence at `4db5841e`

| Requirement | Evidence | Remaining verification |
|---|---|---|
| Profile distinguishes supported capabilities | `profile_offers_only_local_implemented_capabilities` checks all seven capability IDs and verifies that discovery creates no files. | Confirm on the feature-enabled CI path. |
| Derived vector hits resolve authority | `external_index_hit_resolves_authoritative_source` implements the public trait in an integration test and resolves an ID through ExplorationPersistence, checking URL and content hash. | The follow-up in #1206 uses a lexical hit to cite its persisted chunk and recovers the corresponding source. |
| Remote relational substitution | The existing domain traits expose storage operations and their domain invariants. | The #1206 external consumer exercises duplicate chunk conflicts, rollback and retry. A remote implementation remains with SERVER-002. |

## Local lexical interfaces

`SessionIndex` implements the `LexicalSearch` trait with its existing hit and error types. Its basic FTS test now calls through a trait object and verifies the returned Session IDs. The full `--lib search` filter passed all eight tests after this change. MemoryStore and ExplorationStore now also implement the shared retrieval trait by forwarding to their existing query methods. The three domain library suites passed 543 tests with the adapters present. Their existing persistence trait signatures remain compatible.

## Behavior comparison for the parent issue

| Acceptance criteria | Evidence |
|---|---|
| SQLite schema, SQL, migration, transaction modes, locking and retry | First-parent review of A–E (`a9914b7`, `3df409ef`, `027b8a59`, `a28c1ccc`). Domain adapters delegate to the existing methods. The F diff through `d2937f0d1` introduces only a forwarding implementation in `sqlite.rs`. Binding tests exercise upgrade, rollback and lock exhaustion. |
| TLOG and JSONL format and transcript authority | No encoder or replay implementation changes in A–F through `d2937f0d1`. The Session reopen suite exercises both formats. The profile round-trip verifies persisted record IDs and parent links. |
| Paths, failure behavior and current product authorities | The profile uses existing constructors. Its tests cover missing paths, corrupt files, and transcript reopen. Product Host wiring and permission authority are outside the F diff. |
| FTS behavior | The Session, Memory and Exploration adapters call their original query methods. The tests cover ranking, limits, excerpts and source IDs. |
| Storage engines and dependency scope | SQLite and FTS5 remain the relational and lexical implementations. TLOG and JSONL remain the log implementations. The lexical adapters add only workspace edges to talos-core. |

## F acceptance evidence from the reviewed candidates

- #1205 at `0cf52c1a7` supplies profile discovery, direct/profile fault and transcript checks, lexical retrieval for SessionIndex, MemoryStore and ExplorationStore, and the external vector adapter contract. The Memory regression reopens the database to verify retrieval access bookkeeping. The independent API review approved this revision.
- #1206 at `27b6f3659` exercises an external consumer of the domain transaction through `dyn ExplorationPersistence`. Duplicate chunk IDs cause the operation to fail. A source lookup and lexical query return no result, retry succeeds, and the returned chunk ID supports a citation. Vector candidates resolve a source URL and content hash from the authoritative repository. Independent review reproduced the locked test. The observable rollback guarantee covers domain queries.
- The local implementation remains the reference for future SERVER-002 implementations of these operations. Phase 1 excludes a production remote database, object storage engine, and vector backend. Actual backend qualification belongs to the corresponding implementation task.

## Architecture acceptance review

The I321 authority inventory maps each durable data family and distinguishes primary records, projections and quarantined model data. Its capability table assigns Log to transcript replay, Relational to structured domain state and LexicalSearch to ranked text queries. The seven-family enum and profile test exhaustively classify local bindings. Object, VectorSearch, Embedding and Rerank are unavailable in the local profile. Semantic retrieval is documented as a composition of query, embedding and optional reranking operations.

Domain persistence traits retain transaction-level operations and typed results. Session continues to use SessionStore. The SQLite consumer validator checks the permitted dependency edges; runtime capability selection takes a StorageCapabilityKind and uses no SQLite type. Local profile equivalence is exercised through the feature-enabled constructor, fault and reopen tests. SERVER-002 may implement those domain traits on its own types. The reviewed #1206 fixture demonstrates the consumer-side atomicity and conflict behavior a future adapter must reproduce. The external VectorSearch implementation and the three domain LexicalSearch implementations exercise the retrieval interfaces.
