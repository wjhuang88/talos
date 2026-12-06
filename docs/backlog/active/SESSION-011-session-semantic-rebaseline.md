# SESSION-011: Session Semantic Rebaseline

> Document status: Refinement / Claimed

| Field | Value |
|---|---|
| Story ID | SESSION-011 |
| Type | Session Architecture / Migration Governance |
| Priority | P1 |
| Status | Refinement / Claimed |
| Source | [GitHub Issue #612](https://github.com/wjhuang88/talos/issues/612) |
| Selected Iteration | None |
| Depends On | ADR-037; ADR-039; ADR-042; ADR-056; ADR-058; SESSION-004; SESSION-009 |

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex |
| Work Slice | Document current session semantics, fork compatibility and child migration ownership. |
| Claimed At | 2026-12-06 |
| Source Issue | #612 |
| Governance Claim PR | #1188 |
| Authorization Mode | Independent review |
| Authorization Evidence | Maintainer requested work on #612 and #614 on 2026-12-06 |
| Implementation PR | Not started |
| Last Updated | 2026-12-06 |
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
