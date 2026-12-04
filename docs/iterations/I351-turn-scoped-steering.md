# I351: Host-selected turn steering

Status: Complete

Completion Commit: 025669f3c3453d81c7b390348d61b2ad4ea15773

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | OpenAI Codex |
| Work Slice | RUNTIME-009 / #1170: embedded structured turn start, exact-generation and exact-turn steering, stable ID retry and durable disposition for host custody |
| Claimed At | 2026-12-04 |
| Source Issue | #1170 |
| Governance Claim PR | #1172 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Independent Agent technical review of exact head `5a891ce02cf648b9fe35cb7b8c32885a87c919a0` ([review](https://github.com/wjhuang88/talos/pull/1175#issuecomment-7406400116)); sole-maintainer decision and CAS ([record](https://github.com/wjhuang88/talos/pull/1175#issuecomment-7406460330)); CI #5176 12/12. Shared GitHub identity, not a distinct human approval. |
| Implementation PR | [#1175](https://github.com/wjhuang88/talos/pull/1175), merged |
| Last Updated | 2026-12-04 |
| Handoff / Release Condition | Bounded #1170 implementation merged; close the Issue after owner-first closeout is published. Shared API and fixtures are available to #614, which remains Refinement / Unclaimed. |

## Scope and dependencies

Build on ADR-056/058, the existing tracked admission and reconciliation operations, and the RUNTIME-009 owner. Leave convenience submit migration, removal of legacy admission paths and migration-wide documentation with #614. Maintain interactive follow-up behavior. Keep the independent I350 trust research, I349 Auto publication, I334 host composition, I339 search and I340 provider work in their existing scopes.

## Acceptance and execution order

1. Reproduce the final-request race against main with a gated loopback provider. Use deterministic barriers and observable actor progress.
2. Expose structured start and turn identity to an embedded caller depending only on talos-runtime. Fence steering by session generation and active turn. Include the intended target and policy in retry conflict checks.
3. At the tool boundary, commit exactly one injection associated with the receipt. When turn finalization wins, settle host custody before reporting a definitive reclaimable result. A lost acknowledgement or interrupted write must never authorize duplicate delivery. Verify durable reconciliation across reopen and preserve existing journal and TLOG readers.
4. Hold the final provider request, await admission, release a final response without tools, await settlement, and assert zero follow-up requests before explicit host admission. Verify retry/conflict, wrong turn/generation, sibling isolation, explicit follow-up compatibility and SDK-only use. Publish the contract in docs/reference/RUNTIME-SDK-CONTRACT.md.
5. Validate with the pinned toolchain, affected crate tests, repository governance checks and exact-head CI. Review the public API and settlement race before merge. Roll back the opt-in entry point if custody cannot be established. Record completion evidence before owner-first closeout.

## Selection inventory

I324 Git compatibility and I346 test remediation retain existing scopes. Retain Review I277/I302/I318, deferred Planned I249, blocked I329 T3b and paused I164. Current open PRs cover history delivery deadlines, model catalog, trust research, lease lifecycle, provider authorization, TUI performance and MCP execution. The I351 branch search identified this governance branch. No scope transfers.

## Execution and acceptance evidence (2026-12-04)

- Claim and activation: #1172 merged at `63eb1eef38451384156689a8bdc399c67663152f` before implementation. Source #1175 merged at the Completion Commit above, with exact reviewed head `5a891ce02cf648b9fe35cb7b8c32885a87c919a0`.
- Public SDK exposes tracked structured start, receipt/reconciliation, session generation and `SelectedTurn(initial_receipt_uuid)`. The selected target must be active; changed-target retry conflicts, sibling runtimes reject the target, and the legacy interactive UserTurn path remains available.
- Actor releases unhanded selected-turn batches on finalization and recovery, fences execution on unresolved custody, and keeps durable reconciliation available. The SDK regression asserts one request before explicit resume, two after resume, stable retry receipt and terminal cancellation without turn ID across reopen. Tool-boundary injection fixture exercises the selected target. The SDK contract documents host reclaim conditions and pre-1.0 exhaustive enum match compatibility.
- Prior independent source/API review ([record](https://github.com/wjhuang88/talos/pull/1175#issuecomment-7404914718)) reports pinned Rust 1.99 local SDK regression 1/1 and boundary injection suite 5/5. Post-rebase review confirms six unchanged blobs. [CI #5176](https://github.com/wjhuang88/talos/actions/runs/47293038289) passed 12/12 jobs, including project governance, collaboration claims, macOS preflight, Windows workspace and native Desktop checks. Merge-time CAS: main was `abaff27cb9b79edda1b0c4cb63e8cee36d6f88b0`, candidate two ahead and zero behind, no conflicting claim or unresolved review threads; exact-head merge succeeded.
- Evidence limits: prior Windows Desktop timeout did not recur with the original watchdog/assertions; root cause remains unknown. A dedicated targeted custody write-failure fixture is a coverage improvement, not a test claimed as passed. No new local run or standalone red-run artifact was produced during administrative closeout. Carry additional failure-injection coverage into #614; do not treat ambiguous custody as permission to replay.

## Handoff to RUNTIME-009 / #614

Only the bounded #1170 slice is Complete / Closed. #614 remains Open, Refinement / Unclaimed for canonical convenience-submit migration, legacy admission path disposition, migration-wide SDK/reconciliation coverage and documentation. No release or version bump is implied.
