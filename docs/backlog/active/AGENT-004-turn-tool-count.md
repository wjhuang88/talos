# AGENT-004 Continue a turn past 50 tool calls

**Status**: Complete

Completion Commit: 3e0e06f5c5296cd632fa322d4982689e3c1086ab

[Issue #1336](https://github.com/wjhuang88/talos/issues/1336) asks Talos to finish a long turn without requiring a continuation solely because it has used 50 tool calls. This standalone product story changes the shared agent loop. It is independent of plugin delivery.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | AGENT-004 remove the cumulative count stop in the shared agent loop while preserving independent controls |
| Claimed At | 2026-12-15 |
| Source Issue | #1336 |
| Governance Claim PR | #1337 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1337](https://github.com/wjhuang88/talos/pull/1337) merged at [e3b612b0](https://github.com/wjhuang88/talos/commit/e3b612b094c8d0699b1175fced6f77965fef9a68) after [technical review](https://github.com/wjhuang88/talos/pull/1337#issuecomment-7725207685) and a [maintainer decision](https://github.com/wjhuang88/talos/pull/1337#issuecomment-7725296736). [Implementation #1342](https://github.com/wjhuang88/talos/pull/1342) passed [independent technical review](https://github.com/wjhuang88/talos/pull/1342#issuecomment-7727499754) and [12 CI checks](https://github.com/wjhuang88/talos/actions/runs/49490153122). The [separate maintainer decision](https://github.com/wjhuang88/talos/pull/1342#issuecomment-7728824041) covers `c667d050`. |
| Implementation PR | #1342 |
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

## Implementation candidate on 2026-12-15

The shared loop no longer checks cumulative call count after the pre-batch hook. The repeated-call pause still reports the completed prefix. No budget event or automatic continuation message is sent for passing 50. Compatibility types remain available. [TOOL-028](TOOL-028-tool-output-continuation.md) separately tracks usable output after truncation. The current preview limits remain in effect.

Four regression cases failed against the original stop. The candidate passed the [ordered calls and final snapshot test](../../../crates/talos-agent/src/tests.rs), the [edit and repeat guards](../../../crates/talos-agent/src/tests/protection_stop.rs) and the [session tests](../../../crates/talos-agent/src/session/tests.rs). A single batch of 65 calls and batches of 49, 3 and 13 all delivered each result in order. The command check following each of 26 real file edits finished. Repeating a request after 52 distinct calls paused once. Interrupting at a closed boundary preserved and verified all recovery receipts for one and 51 calls. Reopening a successful session retained all 55 results and the final answer.

Repeat the Linux CLI check in an isolated home against a loopback OpenAI-compatible model. In a new workspace create 65 Rust files `unit0.rs` through `unit64.rs`, each with a distinct function `name0` through `name64`. Run `talos --no-context --print probe`. Request one `list_symbols` call per response, checking the returned name and using a fresh call ID each time. On request 66 return final text. A control with 54 distinct queries followed by three identical calls for a new file must deliver 56 results then pause on repetition. The old executable returned 50 of 55 results, exit code zero. The candidate produced both expected outcomes. See [I378](../../iterations/I378-turn-tool-count.md#verification-on-2026-12-15) for the cost measurements and merge verification.

[The implementation](https://github.com/wjhuang88/talos/commit/3e0e06f5c5296cd632fa322d4982689e3c1086ab) reached main on 2026-12-15. A Linux CLI turn completed all 65 distinct calls and returned the final answer. The repeat control paused before executing call 57. Recovery retained all 51 completed results after interruption. Long turns still need monitoring for memory and provider cost.
