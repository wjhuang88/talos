# ADR-135 Count consecutive identical tool calls

Status: Accepted with [#1376](https://github.com/wjhuang88/talos/pull/1376) at `c5b31b51`.

## Decision

[AGENT-006](../backlog/active/AGENT-006-repeated-tool-calls.md) allows twenty consecutive successful calls to one tool with identical arguments in a turn. Pause before the twenty-first. Compare requests in effective dispatch order across responses. A different tool or different arguments starts a new run. A return to the earlier request starts at one. This replaces the per-input history and its special file-change reset.

Preflight the entire batch before dispatch. Commit counts from ordered outcomes. Exclude suppressed duplicates. Preserve the execution ledger and protection against repeatedly submitting an already completed ID. Keep the separate [failure feedback](130-tool-failure-feedback.md) and the applied-checkpoint discovery reset. Compare private inputs inside the turn without exposing arguments or digests in events, history or errors.

## Consequences

A higher limit on a per-input map would still pause interleaved work. A single run counter lets alternating work continue and retains only the last successful request identity across batches. This can increase time, memory, model requests and fees. Preserve cancellation, authorization, timeouts and context admission. [ADR-128](128-turn-tool-count.md) continues to govern total call count. Keep existing public types and persisted data. See [I386](../iterations/I386-repeated-tool-calls.md) for tests and rollback.
