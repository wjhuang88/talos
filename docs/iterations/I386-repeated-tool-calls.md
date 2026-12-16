# I386 Count consecutive identical tool calls

Status: Active on merge of #1376

[AGENT-006](../backlog/active/AGENT-006-repeated-tool-calls.md) delivers a CLI turn that runs twenty identical checks and starts a fresh count after a different request. The claim and [ADR-135](../decisions/135-consecutive-tool-calls.md) require a finalized governance PR on main before implementation.

[Source issue #1375](https://github.com/wjhuang88/talos/issues/1375)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | AGENT-006 count consecutive identical calls in the agent loop and pause before the twenty-first |
| Claimed At | 2026-12-16 |
| Source Issue | #1375 |
| Governance Claim PR | #1376 |
| Authorization Mode | Independent review |
| Authorization Evidence | The maintainer authorized the claim subject to independent review, validation and final checks on [#1376](https://github.com/wjhuang88/talos/pull/1376). Effective only after merge. Separate implementation approval required. |
| Implementation PR | Not started |
| Last Updated | 2026-12-16 |
| Handoff / Release Condition | Verify the boundary, interleaving, replay, failure recovery and durable history on main. |

## Selection and dependencies

At `4175582024f80c38d0de94694a6c115e71fcaf8b` on 2026-12-16, keep I164 paused and I249 Planned and deferred. Retain I277, I302, I318 and I384 in Review for visual, Windows, keyboard and console evidence. I324 remains blocked on the Git decision. No other Blocked header was present. Leave I334 with host parity (#1354), I340 with provider authorization (#1089), I359, I360 and I362 with Computer, I363 with Git, I364 with MCP (#1330) and I385 with interactive language demand (#1372).

This [new objective](../sop/CHANGE-CONTROL.md) follows completed I378 and I381. I383 subsequently merged in #1373 at `93b45517`. Its closure precedes this assignment. The maintainer authorized parallel activation. Verify the combined agent loop before submission. Leave #1336 closed and #1363 open.

## Execution and verification

1. Confirm effective ownership and the [required reading](../backlog/active/AGENT-006-repeated-tool-calls.md#required-reads). Reproduce the old pause in an isolated workspace with a loopback model and unique call IDs.
2. Verify each [acceptance case](../backlog/active/AGENT-006-repeated-tool-calls.md#acceptance). Use two small Rust files with distinct symbols and request `list_symbols` once per response. Inspect every result ID and symbol in the next request. Also check 65 distinct calls and a repeated sequence after a long prefix.
3. Update the [README](../../README.md), [Chinese README](../../README.zh-CN.md), agent API documentation, owner and indexes. Use pinned Rust, locked agent tests, strict Clippy, formatting, both governance checks and `./scripts/release_preflight.sh`. Require independent review including privacy, replay and API compatibility, applicable CI and a separate implementation decision.
4. Record the mainline commit before closure. If the guard regresses, revert the implementation and repeat the comparison. No persistent data migration is necessary.
