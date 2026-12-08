# SESSION-011: Session Semantic Rebaseline

> Document status: Complete / Closed

Completion Commit: 24c64e98f21e2dd832e20b286bf7f129620e05ff

| Field | Value |
|---|---|
| Story ID | SESSION-011 |
| Type | Session Architecture / Migration Governance |
| Priority | P1 |
| Status | Complete / Closed |
| Source | [GitHub Issue #612](https://github.com/wjhuang88/talos/issues/612) |
| Selected Iteration | I353 |
| Depends On | ADR-037; ADR-039; ADR-042; ADR-056; ADR-058; SESSION-004; SESSION-009 |

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex |
| Work Slice | Coordinate architecture acceptance and child ownership. I353-A owns implementation of context provenance and sealed dispatch correlation. |
| Claimed At | 2026-12-06 |
| Source Issue | #612 |
| Governance Claim PR | #1196 |
| Authorization Mode | Independent review |
| Authorization Evidence | Maintainer requested work on #612 and #614 on 2026-12-06 |
| Implementation PR | [#1199](https://github.com/wjhuang88/talos/pull/1199) |
| Last Updated | 2026-12-07 |
| Handoff / Release Condition | Refine architecture truth, compatibility paths and child ownership before selecting any implementation slice |

## Scope

- Preserve current TLOG identity, parent-link, archival-chain, recovery, custody and first-terminal-outcome-wins semantics.
- Separate durable Session facts, model-context provenance, runtime-instance identity, external operation intent and turn settlement conceptually without creating a duplicate transcript authority.
- Reconcile current fork/storage documentation truth before implementation.
- Decompose implementation into bounded child owners with explicit compatibility-removal ownership.

## Exclusions

No TLOG format migration, provider-context rewrite, public API change, replay architecture, task engine, persistence replacement or runtime implementation is authorized by this owner.

## Acceptance

- Current durable/TLOG invariants and superseded documentation are reconciled.
- Truth/context/execution/control/settlement ownership is explicit.
- Every additive compatibility path has a canonical path, removal trigger and named owner.
- Implementation remains split into separately claimable children.

## Current work slice

Map durable facts, context provenance, execution, control and settlement to existing owners and regression tests. Reconcile ADR-037 fork descriptions and record the migration owners and exit conditions for #613 and #614.

Use [ADR-105](../../decisions/105-selected-session-history-recovery.md#archived-fork-compatibility-and-receipt-migration) when reconciling ADR-037. Direct fork refuses legacy archive placeholders before mutation. Startup, TUI and REPL use receipt-backed publication for these histories. Verify child recovery after parent removal and rejection of incomplete provenance against the current storage tests.

## Authority inventory at 36923e758

| Question | Owner and evidence |
|---|---|
| What happened? | talos-session stores entry identity, ancestry and recorded content in the transcript. Reopening a receipt-backed fork can recover its inherited prefix after parent removal. See `manager_reopen_restores_receipt_branch_after_compaction_and_parent_removal`. |
| What could the model see? | talos-agent constructs the sealed ProviderRequestPlan. HistorySource associates eligible request positions with verified history identities. Summaries and synthetic prompt material can change the model view while the transcript retains the original records. See `synthetic_reordered_changed_and_stale_messages_have_no_raw_authority`. |
| Who can execute? | The session actor admits work for its current generation. The runtime lease coordinates active ownership. The pending store persists and advances the generation across reopen (`runtime_generation_survives_store_reopen_and_advances_atomically`). Structured admission checks the supplied sender generation in `validate_current_generation`. Ordinary Submit uses the receiving actor’s generation. Isolation of an old convenience handle depends on channel and runtime lifecycle and needs separate verification. |
| What did the caller request? | StructuredSubmission carries batch and item identities, source, generation and intent. The pending journal and submission receipt track custody. See `selected_turn_missed_final_request_returns_input_to_host`. |
| What became final? | DurableSession finalizes the turn with its transcript outcome. A conflicting retry preserves the first terminal result. See `partial_finalization_conflicting_retry_preserves_original_state`. |

ADR-037 fork reconciliation landed in #1191. Event projection consumers migrate under #613 before legacy event removal. #614 owns convenience admission and receipt reconciliation. Future multi-client attach and replay belong to #46 and consume these session identities and settlement records. A context provenance model that classifies loss for *every* prompt transformation remains to be verified separately from existing checkpoint source binding.

## I353 verification

SESSION-011-A records the provider dispatch and archive/fork acceptance for #1199.
RUNTIME-009 records the separately merged SDK admission implementation in #1197
and its receipt, restart and write-failure evidence. Event projection compatibility
remains owned by #613 and multi-client replay remains owned by #46.

After #1197, convenience submission carries the generation bound to its
RuntimeHandle. The runtime test
`empty_shutdown_preserves_receipts_without_creating_pending_storage` retains
the old handle across shutdown and verifies that a subsequent submit returns
`RuntimeClosing`. The store test
`runtime_generation_survives_store_reopen_and_advances_atomically` covers
generation persistence and advancement across reopen.
