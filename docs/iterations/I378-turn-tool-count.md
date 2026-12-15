# I378 Continue a turn past 50 tool calls

Status: Active upon merge of #1337

[AGENT-004](../backlog/active/AGENT-004-turn-tool-count.md) / [#1336](https://github.com/wjhuang88/talos/issues/1336) delivers one runnable outcome. A Talos CLI turn completes more than 50 distinct tool calls and returns the provider's final answer. The assignment, activation and [ADR-128](../decisions/128-turn-tool-count.md) take effect only on merge to main.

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

## Selection and dependencies

Inventory at `f494972fbf1f7c1723a345d00aa6f41a0fc986e4` on 2026-12-15 retained I164 paused and I249 Planned and deferred. Keep I277, I302 and I318 in Review for visual, Windows and physical evidence. Keep I324 blocked on its Git production decision. No other Blocked header was present. Retain I334 for CLI and SDK parity, I340 for provider authorization under #1089, I359, I360 and I362 for Computer, I363 for Git and I364 for hosted MCP under #1330. I376 retains managed language revocation under #1189, with local validation in progress. Keep #1324, #1327 and #1328 with delivery. The separate I377 proposal in #1335 owns session lease release.

This is a new objective under [change control](../sop/CHANGE-CONTROL.md). Preserve I003 and the existing plugin scope. The agent loop has no dependency on either migration or lease changes. The maintainer decides on this separate assignment before work starts. Recheck any changes to the same agent loop before merge.

## Execution and acceptance

1. Verify the merged assignment and read the [owner](../backlog/active/AGENT-004-turn-tool-count.md#required-reads). Capture a failing regression against the original count check.
2. Remove count enforcement alone. Verify [every acceptance row](../backlog/active/AGENT-004-turn-tool-count.md#acceptance) with bounded tests for one large batch, repeated batches, session snapshots, repeated calls, real edits and interruption. Keep the public compatibility types and all independent limits. Do not modify permissions, the sandbox, providers or the release.
3. Update the [README](../../README.md), [Chinese README](../../README.zh-CN.md), agent API documentation, owner and derived indexes. Record actual results and the impact on long runs. Interrupt a runaway turn. A regression warrants reverting the implementation and rerunning the original and new cases without changing persisted history.

Use pinned Rust and locked checks. Run the focused agent tests, strict Clippy, formatting, both governance validators and `./scripts/release_preflight.sh`. Exercise the CLI through a local provider and confirm exact tool results. Require independent technical review including API and resource implications, applicable CI and a separate maintainer decision on the implementation. Track remaining verification here until the implementation is on main.
