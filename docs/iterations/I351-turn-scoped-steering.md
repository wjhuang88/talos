# I351: Host-selected turn steering

Status: Active proposed, effective only after the finalized claim merges into main.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | OpenAI Codex |
| Work Slice | RUNTIME-009 / #1170: embedded structured turn start, exact-generation and exact-turn steering, stable ID retry and durable disposition for host custody |
| Claimed At | 2026-12-04 |
| Source Issue | #1170 |
| Governance Claim PR | #1172 |
| Authorization Mode | Independent review |
| Authorization Evidence | Maintainer selected #1170 before the remaining #614 migration. Exact-head review, applicable CI and merge-time CAS required. |
| Implementation PR | Not started |
| Last Updated | 2026-12-04 |
| Handoff / Release Condition | Effective on finalized claim merge. Close #1170 after SDK and actor verification, hand the shared API and fixtures to #614. |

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
