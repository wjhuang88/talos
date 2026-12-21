# AGENT-006 Count consecutive identical tool calls

**Status**: Complete

Completion Commit: 50d8a79c85518463b5404fbb7faeaa6b6954c86c

A user running repeated checks wants to allow twenty successive calls. Another tool or different arguments should start a new count, even when the agent later returns to a previous request. [I386](../../iterations/I386-repeated-tool-calls.md) tracks the shared agent behavior.

[Source issue #1375](https://github.com/wjhuang88/talos/issues/1375)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | AGENT-006 count consecutive identical calls in the agent loop and pause before the twenty-first |
| Claimed At | 2026-12-16 |
| Source Issue | #1375 |
| Governance Claim PR | #1376 |
| Authorization Mode | Independent review |
| Authorization Evidence | [Claim #1376](https://github.com/wjhuang88/talos/pull/1376) took effect at [c5b31b51](https://github.com/wjhuang88/talos/commit/c5b31b5101ff8a17b0f082b52f335d36a9f27170) after [independent review](https://github.com/wjhuang88/talos/pull/1376#issuecomment-7772531030) and the [maintainer decision](https://github.com/wjhuang88/talos/pull/1376#issuecomment-7772540400). [#1377](https://github.com/wjhuang88/talos/pull/1377) passed [independent review](https://github.com/wjhuang88/talos/pull/1377#issuecomment-7791148563) and [CI](https://github.com/wjhuang88/talos/actions/runs/49945856477). The [maintainer decision](https://github.com/wjhuang88/talos/pull/1377#issuecomment-7791862281) applies to `567af241`. |
| Implementation PR | #1377 |
| Last Updated | 2026-12-17 |
| Handoff / Release Condition | Verified the twenty-call limit, interleaving, replay, failure feedback and durable history. |

## Scope

The old guard checks a map of every tool and argument combination seen in the turn. With a local model asking for symbols in files A, B, A, B, A under different IDs, the Linux CLI returned four results and paused before the fifth request. An uninterrupted run returned only two results. A higher threshold alone would still stop alternating calls.

Apply [ADR-135](../../decisions/135-consecutive-tool-calls.md) to the shared loop. Keep [AGENT-004](AGENT-004-turn-tool-count.md) complete for the cumulative limit and preserve [AGENT-005](AGENT-005-deterministic-tool-failures.md) for failed calls. Do not change tool permissions, provider limits, command output, storage formats, plugins, dependencies or public API signatures. No configurable limit.

## Acceptance

1. Run twenty consecutive identical successful requests with fresh IDs in one turn. Allow the final answer. If the model requests a twenty-first, pause before dispatch. Retain all twenty results and show the explanation once in live output and once in history, including durable replay.
2. Run twenty A calls, one B and another twenty A calls. All 41 must finish. A further A must pause. Cover a different tool with identical arguments and the same tool with different arguments. Verify alternating calls beyond 50 and a fresh turn.
3. Check dispatch order within batches. After twenty A calls, a batch beginning with B can proceed to A. A batch beginning with A must pause before any writes. Suppressed duplicates retain their result IDs and neither increment nor reset the counter. Keep the existing replay refusal and deterministic failure feedback.
4. Exercise real edits, streaming and nonstreaming execution, interruption, checkpoints and private tool arguments. Keep arguments and private identifiers out of diagnostics. Update both READMEs with the boundary, the independent failure rule, the cost of alternating calls and cancellation.

## Required Reads

Read [ADR-128](../../decisions/128-turn-tool-count.md), [ADR-130](../../decisions/130-tool-failure-feedback.md), the [turn loop](../../../crates/talos-agent/src/lib.rs), [dispatch](../../../crates/talos-agent/src/tool_execution.rs), [ledger](../../../crates/talos-agent/src/execution_ledger.rs), [suppression](../../../crates/talos-agent/src/tool_failures.rs), [guard tests](../../../crates/talos-agent/src/tests/protection_stop.rs) and [testing procedure](../../sop/TESTING.md).

## Implementation

The [guard](../../../crates/talos-agent/src/repetition.rs) tracks the current run in request order. It checks a proposed batch before execution and updates the count from the ordered results. A changed request ends the old run, even if the new operation fails. Suppressed duplicates do not contribute. A refused replay of the last successful ID preserves the run. Repeated delivery of that ID can pause separately.

The [verification record](../../iterations/I386-repeated-tool-calls.md#candidate-verification) covers both sides of the limit and changes of arguments and tools. The implementation reached main in #1377 at `50d8a79c`. The locked workspace preflight passed. See the [mainline evidence](../../iterations/I386-repeated-tool-calls.md#mainline-evidence).
