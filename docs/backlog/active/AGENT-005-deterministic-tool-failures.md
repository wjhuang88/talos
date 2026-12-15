# AGENT-005 Repeated deterministic tool failures

Status: Review / Claimed

[Issue #1346](https://github.com/wjhuang88/talos/issues/1346) reports that repeated Windows process startup failures consumed the turn's tool budget. [TOOL-029](TOOL-029-windows-child-environment.md) covers the specific environment error. This separate request concerns the shared agent loop across hosts and tools.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | AGENT-005 report consecutive equivalent tool failures in the threshold result and support recovery in the same turn |
| Claimed At | 2026-12-15 |
| Source Issue | #1346 |
| Governance Claim PR | #1348 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1348](https://github.com/wjhuang88/talos/pull/1348) merged at `e890466eb203a078b068f6d69229492ca9e8c295` after [CI](https://github.com/wjhuang88/talos/actions/runs/49493571474) and the [maintainer decision](https://github.com/wjhuang88/talos/pull/1348#issuecomment-7728083517). Implementation review is separate. |
| Implementation PR | Not started |
| Last Updated | 2026-12-15 |
| Handoff / Release Condition | Demonstrate feedback at the threshold and recovery within the same turn. |

## Scope

[Issue #1346](https://github.com/wjhuang88/talos/issues/1346) requires a tool result on the failure that reaches the host threshold. The model can continue immediately. [I381](../../iterations/I381-tool-failure-feedback.md) implements [ADR-130](../../decisions/130-tool-failure-feedback.md). Keep the existing checks for repeated successful calls, authorization, cancellation and provider limits. Coordinate with [AGENT-004](AGENT-004-turn-tool-count.md) and #1342 on the shared loop. That work owns the cumulative budget.

## Acceptance

1. With a threshold of three, return the failure count, a concise cause and a suggestion to change strategy in the third failed result. Verify the next model request sees that result. Use structured categories where available and keep raw arguments out of diagnostics.
2. Return feedback with the correct call ID for every suppressed duplicate. Repeated failures and suppressed requests must never make this guard pause or end the turn. Preserve earlier results and let the model decide what to do next.
3. Demonstrate successful corrected arguments and an independent tool in the same turn. Reset on success and at a new turn. Permit bounded retries of transient failures. Verify a nondefault host threshold, streaming and nonstreaming delivery, batch behavior and the independent repeated-call guard.

## Required Reads

Read [ADR-128](../../decisions/128-turn-tool-count.md), the [agent loop](../../../crates/talos-agent/src/lib.rs), [tool dispatch](../../../crates/talos-agent/src/tool_execution.rs), [protection tests](../../../crates/talos-agent/src/tests/protection_stop.rs), the [runtime builder](../../../crates/talos-runtime/src/lib.rs) and [testing procedure](../../sop/TESTING.md).

## Candidate on 2026-12-15

The third equivalent failure tells the model what happened and how to change course. The default is configurable through `Agent::with_tool_failure_threshold` and `RuntimeBuilder::tool_failure_threshold`. Repeated requests receive a result under their own ID. A changed request can execute immediately. See [I381](../../iterations/I381-tool-failure-feedback.md#execution-on-2026-12-15) for evidence and remaining gates.
