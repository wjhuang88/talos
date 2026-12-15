# AGENT-004 Continue a turn past 50 tool calls

Status: In Progress upon merge of #1337

[Issue #1336](https://github.com/wjhuang88/talos/issues/1336) asks Talos to finish a long turn without requiring a continuation solely because it has used 50 tool calls. This standalone product story changes the shared agent loop. It is independent of plugin delivery.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-5 |
| Work Slice | AGENT-004 remove the cumulative count stop in the shared agent loop while preserving independent controls |
| Claimed At | 2026-12-15 |
| Source Issue | #1336 |
| Governance Claim PR | #1337 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1337](https://github.com/wjhuang88/talos/pull/1337) requires independent technical review, applicable CI and a separate maintainer decision. Implementation needs its own review and decision. |
| Implementation PR | Not started |
| Last Updated | 2026-12-15 |
| Handoff / Release Condition | Demonstrate long turns, repeated-call protection, cancellation and complete result history. |

## Scope and constraints

The [historical I003 result](../../iterations/I003-tool-user.md#i003-s4-turn-loop-with-tool-execution) set a cumulative cap of 50. On main `f494972f`, the agent adds each effective batch after the pre-batch hook and stops before executing a batch that would cross the cap. With a loopback model requesting 55 different `list_symbols` operations, the Linux CLI returned 50 tool results and the limit text with exit status zero.

Remove this count-based stop in `talos-agent`. Keep public error and hook types compatible under [ADR-128](../../decisions/128-turn-tool-count.md). Preserve the repeated-call check, cancellation, permission decisions, hook order, serial writes, read concurrency, request context, output limits, tool timeouts and provider constraints. Do not introduce a replacement threshold, a configuration option, dependencies, storage changes or any plugin repository changes.

## Acceptance

1. Given distinct permitted calls, when a single batch contains more than 50 or several batches cross 50, execute every call once and deliver the model's final answer. Check actual invocations, ordered result IDs, streamed output, session messages and the final durable snapshot. Do not emit a count-budget hook or a synthetic continuation message.
2. Given repeated commands with intervening completed edits, when the work crosses 50 calls, verify the final file and response. Keep detection of unchanged calls, repeated edits, reads and proposed-only changes. After 50 distinct calls, an identical unproductive sequence must still stop once and preserve completed results.
3. Given a long turn, when the user interrupts, stop further execution using the existing cancellation path. Retain full permission checks and context rejection. Confirm the normal CLI path with an isolated home, loopback model and more than 50 checked results. No live provider or real user data.
4. Explain the additional cost and how to interrupt a turn in both READMEs. Keep the scope and recovery in [I378](../../iterations/I378-turn-tool-count.md). Require the reviewed implementation on main before closing this story.

## Required Reads

Read the [decision](../../decisions/128-turn-tool-count.md), [shared agent loop](../../../crates/talos-agent/src/lib.rs), [guard tests](../../../crates/talos-agent/src/tests/protection_stop.rs), [tool scheduling tests](../../../crates/talos-agent/src/tests.rs), [hook types](../../../crates/talos-plugin/src/event.rs) and [testing procedure](../../sop/TESTING.md). The main repository owns the implementation, validation and any regression.
