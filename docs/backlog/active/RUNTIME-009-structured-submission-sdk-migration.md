# RUNTIME-009: Structured Submission SDK Migration

> Document status: Complete / Closed

Completion Commit: 1f7cf730c713373933dd60114ce31be17b1a6696

| Field | Value |
|---|---|
| Story ID | RUNTIME-009 |
| Type | Runtime SDK / Control-Path Migration |
| Priority | P1 |
| Status | Complete / Closed |
| Source | [GitHub Issue #614](https://github.com/wjhuang88/talos/issues/614) |
| Selected Iteration | I353 |
| Depends On | SESSION-011; ADR-056; ADR-058; RUNTIME-006; Issue #234 |

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex |
| Work Slice | Migrate convenience submit to canonical structured admission and verify SDK receipt, restart and failure behavior for #614. |
| Claimed At | 2026-12-06 |
| Source Issue | #614 |
| Governance Claim PR | #1196 |
| Authorization Mode | Independent review |
| Authorization Evidence | Maintainer requested work on #612 and #614 on 2026-12-06 |
| Implementation PR | [#1197](https://github.com/wjhuang88/talos/pull/1197) |
| Last Updated | 2026-12-07 |
| Handoff / Release Condition | SDK migration delivered in #1197. |

## Scope

- Expose reviewed tracked submission and bounded reconciliation semantics through talos-runtime.
- Converge convenience submit and structured callers onto one canonical admission/custody implementation.
- Preserve stable identity, same-ID payload-conflict behavior, generation fencing and admission-vs-completion separation.

## Exclusions

No pending-journal redesign, TLOG merge, automatic replay of ambiguous work, multi-client policy, permission/sandbox change or removal of submit(String) is authorized.

## Acceptance

- Reliable callers can submit idempotently and reconcile uncertain delivery.
- Convenience and tracked APIs share one canonical implementation path.
- Retry/restart/generation tests prove no duplicate transcript entries or side effects.

## Bounded child iteration

I351 / #1170 — host-selected turn steering delivered in #1175; Completion Commit `025669f3c3453d81c7b390348d61b2ad4ea15773`.

Child [I351](../../iterations/I351-turn-scoped-steering.md) / #1170 is Complete / Closed upon owner-first closeout publication. Claim [#1172](https://github.com/wjhuang88/talos/pull/1172) and implementation [#1175](https://github.com/wjhuang88/talos/pull/1175) are merged. Reuse the tracked SDK API and selected-turn fixtures; remaining #614 work includes convenience-submit canonicalization, legacy path disposition, migration-wide verification and documentation, and additional targeted custody write-failure coverage. The parent fields above describe the remaining #614 migration.

## Current work slice

Reuse the tracked submit and reconciliation API delivered in #1175. Inventory convenience submit callers and document send, receipt and completion guarantees. Scope the shared admission path, uncertain delivery, conflicting payload, stale generation, restart and custody write-failure acceptance in the external SDK fixture.

Use I351 and the public SDK at bed95dc35 as the baseline. Convenience submit currently returns after sending the command. Tracked submit waits for an admission receipt and reconciliation queries custody. Check callers that rely on these distinct return points, generation fencing, and duplicate or conflicting submissions before proposing an implementation change.

## Implementation boundary at 36923e758

Desktop sends typed user input through RuntimeHandle::submit in runtime_host.rs. The external runtime SDK fixture also uses submit for ordinary turns, resume after reopen, storage, tool approval and offline network scenarios. Preserve command-send acknowledgement for those callers. Tracked clients retain their immutable submission and await an admission receipt. They can query that submission after an uncertain acknowledgement.

The actor currently constructs compatibility batch and item IDs from a local sequence for SessionOp::Submit and calls accept_submission. SubmitStructured and SubmitStructuredTracked already use accept_durable_submission with an optional receipt sender. Before moving convenience submissions to that path, verify source eligibility, identifier uniqueness across reopen, in-memory session behavior, and shutdown fencing. Use the external fixture to verify the ordinary caller can still observe completion independently. Exercise a lost receipt, a same-ID conflicting payload, an obsolete generation and an interrupted journal write followed by reopen. Count transcript entries and tool executions across retry.


## Implementation evidence

PR #1197 merged into main at `1f7cf730c713373933dd60114ce31be17b1a6696`. Independent review and [CI run 47756787443](https://github.com/wjhuang88/talos/actions/runs/47756787443/attempts/2) passed on `a42c2eebfd35970c26cd51758b03cbdcd80d003d`.

The external SDK fixture discarded the first admission acknowledgement, reconciled the committed turn, retried before and after reopening the durable session, and checked the original receipt. The fixture counted one tool execution, one persisted user message and one result for the original tool call. The journal regression test injected an insert failure and verified rollback and retry after reopening. The public SDK contract documents send acknowledgement, tracked admission and restart behavior.

### Compatibility operations after #1197

| Operation | Production use and disposition |
|---|---|
| `Submit` and `SubmitMultimodal` | Retain deserialization and actor handling for existing command producers. The actor adapts both shapes to structured user turns. Print and inline CLI assign identity before sending so they can correlate admission rejection. New SDK and RPC code constructs structured submissions directly. |
| `PreviewRequest` | Retain the CLI request-preview operation and its preview-specific item kind. It has no user-turn execution receipt. |
| `SubmitStructuredReconcile` and `SubmitStructuredReconcileTracked` | Retain the serialized compatibility variants. Actor dispatch shares the query path with `ReconcileStructured` and `ReconcileStructuredTracked`. New callers use the canonical query operations. |

RUNTIME-009 owns the submission compatibility boundary. Removal of public command variants requires downstream migration evidence and the public API change process. SESSION-011 delegates the separate event projection migration to #613.

A Linux CLI subprocess check exercised the merged admission code with a mock
provider in an empty workspace. A 65,537-byte ASCII prompt exceeded the
64 KiB item limit. Print mode reported `Request not started: LimitExceeded.`
on stderr, produced empty stdout and exited 1. Inline mode reported the
same rejection, returned to its prompt, accepted `/quit` and exited 0.
