# ADR-128 Remove the fixed tool count stop

Status: Accepted in [#1337](https://github.com/wjhuang88/talos/pull/1337). Implemented in [#1342](https://github.com/wjhuang88/talos/pull/1342).

## Decision

[AGENT-004](../backlog/active/AGENT-004-turn-tool-count.md) changes the shared turn loop for [#1336](https://github.com/wjhuang88/talos/issues/1336). A response requesting more work can still be useful at call 51. The old counter also discards an entire proposed batch when just one call would cross the threshold. Remove the cumulative check and its automatic budget notification. This supersedes only the count limit in [I003](../iterations/I003-tool-user.md). No larger constant or optional setting is needed.

Retain `AgentError::TurnBudgetExceeded`, `BudgetKind::ToolCalls`, `HookEvent::OnBudgetExceeded` and `TurnStatus::BudgetExceeded` for source compatibility. The default agent stops producing the old count-based message, hook and status. Hosts relying on that notification must use explicit cancellation or their own existing policy. Tool authorization, repeats, cancellation, request admission, output size and provider limits continue to apply independently.

## Consequences

A long sequence of distinct calls can use more provider requests, time, memory and money. Repetition detection cannot bound every such sequence. Operators should monitor long turns and interrupt unwanted work. Preserve normal tool and assistant history on completion and the existing handling of partial turns. No stored data migration or public type removal. Roll back by reverting the agent behavior change if long turns regress. Validate both the earlier stop and continued execution through [I378](../iterations/I378-turn-tool-count.md).
