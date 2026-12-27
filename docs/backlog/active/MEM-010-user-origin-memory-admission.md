# MEM-010: User-Origin-Only Global Memory Admission

**Status**: Complete

| Field | Value |
|---|---|
| Story ID | MEM-010 |
| Type | Memory / Security Bug Story |
| Priority | P0 |
| Source | [GitHub Issue #114](https://github.com/wjhuang88/talos/issues/114) |
| Selected Iteration | [I421](../../iterations/I421-notebook.md) |
| Depends On | MEM-001 foundation; complementary to MEM-011 scope architecture |

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | Restrict pre-cutover global extraction to original users and verify mixed-role evidence |
| Claimed At | 2026-12-26 |
| Source Issue | #114 |
| Governance Claim PR | #1525 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [Independent technical, API and security review](https://github.com/wjhuang88/talos/pull/1531#issuecomment-8112231124) and [delegated maintainer decision](https://github.com/wjhuang88/talos/pull/1531#issuecomment-8113029635) for `8e21c8290`. All 22 checks passed. |
| Implementation PR | #1531 |
| Last Updated | 2026-12-27 |
| Handoff / Release Condition | Acceptance verified on main in #1531. Release and personal migration remain separate. |

Effective only on merge of [#1525](https://github.com/wjhuang88/talos/pull/1525) to main.

## Identity / Goal / Value

Prevent assistant, system, and tool transcript entries from becoming new global semantic memories in the production rule-based consolidation path; only original user-authored entries may be admitted.

## Scope

- Change production extractor role eligibility to user-only.
- Add mixed-role, assistant-only, memory-keyword, sensitive-content, duplicate, and evidence-reference regressions.
- Document that existing assistant-derived rows are not silently deleted by this fix.

## Exclusions

- No LLM extractor, scoring redesign, automatic consolidation, existing-row cleanup, sharing scopes, or session-format change.

## Dependencies

MEM-001 foundation; complementary to MEM-011 scope architecture

## Decision Links And Constraints

- Transcript persistence remains unchanged; this is an admission boundary only.
- Evidence for newly inserted memories must resolve to user-authored entries.
- ADD-only, deduplication, limits, sensitivity filtering, and prompt formatting stay unchanged.

## Uncertainty And Validation Path

This is a bounded security correction and can be selected directly after baseline tests confirm the current role gate.

## State / Status Owners

- Story status and acceptance: this file.
- Remote request state and discussion: GitHub Issue #114.
- Current operating view: `docs/BOARD.md`.
- Compact selection view: `docs/backlog/PRODUCT-BACKLOG.md`.

## User-Facing Documentation

Update user or SDK documentation only when observable behavior or a public integration contract changes.
Document the transition and remaining legacy rows under [ADR-161](../../decisions/161-model-managed-notebook.md). Retain test evidence before the extractor is retired.

## Required Reads

- docs/backlog/active/MEM-001-layered-memory-foundation.md
- docs/backlog/active/MEM-011-extensible-memory-scopes.md
- crates/talos-memory/src/consolidation.rs
- crates/talos-cli/src/memory_cli.rs

## Acceptance For Behavior / Technical Work

- User entries remain eligible; assistant/system/tool entries produce no candidates.
- Mixed sessions insert only user-sourced candidates and evidence.
- Sensitive filtering, limits, duplicate handling, prompt retrieval, and TLOG behavior remain unchanged.
- Focused memory and full governance/workspace gates pass.

## Residual Destination

Auditing or deleting existing assistant-derived rows requires a separate migration/inspection Story.

## Local candidate

Commit e010f650c rejects non-user episodes before ranking or deduplication.
The five-role probe and all 72 memory tests passed. Existing databases may
still contain old assistant rows. Keep this open through removal and review.

## Implementation review on 2026-12-27

The final cutover removes the extractor. Model global writes require an
exact current-user passage with a matching or derived heading. The tests
reject scheduled and compatibility submissions, assistant content, unsafe
source material and unsupported summaries. Existing source rows stay in the
MEM-011 review boundary.

## Verified merge

Completion Commit: 6310b9a3cea881b2f7138b2c528f0b715b62f917

The user-only filter in `e010f650c` passed the five-role probe and 72
Memory tests before the old extractor was removed. In the replacement,
a model global write must quote the current user's original text. The
runtime rejects scheduled submissions, assistant text and hidden evidence.
The TLOG remains independent. Historical rows follow [MEM-011](MEM-011-extensible-memory-scopes.md)
and cannot silently become global notes.

See [I421 validation](../../iterations/I421-notebook.md#verified-merge)
for the [implementation](https://github.com/wjhuang88/talos/pull/1531) and
[platform results](https://github.com/wjhuang88/talos/actions/runs/52058942542).
