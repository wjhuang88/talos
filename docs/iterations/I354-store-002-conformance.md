# I354 STORE-002 local storage conformance

Status: Active / Claimed upon merge of #1204

Source: [#670](https://github.com/wjhuang88/talos/issues/670). Proposed F activation, effective only after the governance claim reaches main.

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

- [ ] SQLite schemas are unchanged.
- [ ] SQL statements and query semantics are unchanged.
- [ ] migration/version behavior is unchanged.
- [ ] transaction boundaries and transaction modes are unchanged.
- [ ] locking/busy/retry behavior is unchanged.
- [ ] TLOG format is unchanged.
- [ ] JSONL format is unchanged.
- [ ] persistence paths and filenames are unchanged.
- [ ] Session source-of-truth rules are unchanged.
- [ ] FTS query syntax, ranking, filtering, and snippets are unchanged.
- [ ] existing failure behavior is unchanged.
- [ ] runtime/session/permission authority is unchanged.
- [ ] current local CLI/TUI/Desktop behavior is unchanged.
- [ ] no new production storage dependency is added.
- [ ] SQLite remains the current relational/FTS implementation.
- [ ] TLOG/JSONL remain the current Session transcript implementations.

---

## Architecture acceptance criteria

- [ ] Every current persistence/retrieval responsibility has exactly one explicit capability classification.
- [ ] Log, Relational, Object, Lexical Search, Vector Search, Embedding, and Rerank boundaries are either implemented by the current system or explicitly unavailable.
- [ ] Semantic retrieval is modeled as composition rather than a monolithic storage engine.
- [ ] Domain invariants remain in domain Stores/Repositories rather than generic capability providers.
- [ ] No generic ORM/query DSL is introduced.
- [ ] Existing `SessionStore` is reused rather than replaced solely for architectural symmetry.
- [ ] Existing SQLite consumers remain implementation owners unless a later migration explicitly moves them.
- [ ] Upper runtime/composition code no longer needs SQLite-specific knowledge to describe required capabilities.
- [ ] The default local capability profile reproduces current behavior exactly.
- [ ] A future `SERVER-002` relational implementation can bind without changing domain contracts again.
- [ ] A future Zvec retrieval implementation can bind without changing domain contracts again.

---
