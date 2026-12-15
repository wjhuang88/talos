# ADR-130 Immediate feedback on repeated tool failures

Status: Accepted in [#1348](https://github.com/wjhuang88/talos/pull/1348) on 2026-12-15. Implemented in [#1352](https://github.com/wjhuang88/talos/pull/1352).

## Decision

The shared agent can pause before a third identical call even when previous attempts failed. [#1346](https://github.com/wjhuang88/talos/issues/1346) needs the model to see the threshold failure and continue. Track consecutive equivalent failed outcomes within one turn. Give hosts a positive threshold through additive Agent and RuntimeBuilder APIs, defaulting to three. Preserve existing configuration and tool result formats.

On the threshold failure include a count, concise cause and a suggested alternative in that result. For a suppressed repeat return feedback under its own call ID. Suppression adds no executed failure. Allow a corrected input, another tool and bounded transient retries. Prefer structured causes where available and compare relevant inputs privately. Clear the streak on success and start fresh each turn. Do not copy raw arguments into diagnostics.

## Consequences

Repeated failures alone cannot pause the turn. The model can spend more provider requests if it ignores the feedback. Operators can still cancel. Preserve the independent checks on identical successful calls, permissions and context admission. [ADR-128](128-turn-tool-count.md) owns the cumulative budget. No storage migration is needed. [I381](../iterations/I381-tool-failure-feedback.md) defines validation and rollback.
