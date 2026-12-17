# I386 Count consecutive identical tool calls

Status: Complete

Completion Commit: 50d8a79c85518463b5404fbb7faeaa6b6954c86c

[AGENT-006](../backlog/active/AGENT-006-repeated-tool-calls.md) delivers a CLI turn that runs twenty identical checks and starts a fresh count after a different request. The claim and [ADR-135](../decisions/135-consecutive-tool-calls.md) require a finalized governance PR on main before implementation.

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

## Selection and dependencies

At `4175582024f80c38d0de94694a6c115e71fcaf8b` on 2026-12-16, keep I164 paused and I249 Planned and deferred. Retain I277, I302, I318 and I384 in Review for visual, Windows, keyboard and console evidence. I324 remains blocked on the Git decision. No other Blocked header was present. Leave I334 with host parity (#1354), I340 with provider authorization (#1089), I359, I360 and I362 with Computer, I363 with Git, I364 with MCP (#1330) and I385 with interactive language demand (#1372).

This [new objective](../sop/CHANGE-CONTROL.md) follows completed I378 and I381. I383 subsequently merged in #1373 at `93b45517`. Its closure precedes this assignment. The maintainer authorized parallel activation. Verify the combined agent loop before submission. Leave #1336 closed and #1363 open.

## Execution and verification

1. Confirm effective ownership and the [required reading](../backlog/active/AGENT-006-repeated-tool-calls.md#required-reads). Reproduce the old pause in an isolated workspace with a loopback model and unique call IDs.
2. Verify each [acceptance case](../backlog/active/AGENT-006-repeated-tool-calls.md#acceptance). Use two small Rust files with distinct symbols and request `list_symbols` once per response. Inspect every result ID and symbol in the next request. Also check 65 distinct calls and a repeated sequence after a long prefix.
3. Update the [README](../../README.md), [Chinese README](../../README.zh-CN.md), agent API documentation, owner and indexes. Use pinned Rust, locked agent tests, strict Clippy, formatting, both governance checks and `./scripts/release_preflight.sh`. Require independent review including privacy, replay and API compatibility, applicable CI and a separate implementation decision.
4. Record the mainline commit before closure. If the guard regresses, revert the implementation and repeat the comparison. No persistent data migration is necessary.

## Candidate verification

The finalized #1376 claim reached main at `c5b31b51`. Three guard tests failed on the original implementation. The old CLI paused before the third identical request and returned only four results for A, B, A, B, A. A further test showed that hashing raw desktop bytes alone would reset on JSON formatting. Compare validated desktop requests in a stable representation and retain original bytes for tool admission.

All 22 focused tests passed with locked dependencies. They cover ordered batches, failed and successful intervening requests, hook activity, same-ID replay, duplicates, checkpoints, private input identity, failure feedback, live explanations and durable replay. File checks performed 26 real edits and 26 calls in a single turn. A batch starting with a twenty-first identical command left the file untouched.

The Linux CLI used a local OpenAI Chat model in an isolated workspace. Each request used a fresh ID and checked the symbol returned by the previous call.

| Sequence | Results | Outcome |
|---|---:|---|
| A × 20 | 20 | Final answer |
| A × 21 | 20 | Paused |
| A × 20, B, A × 20 | 41 | Final answer |
| A × 20, B, A × 21 | 41 | Paused |
| A, B repeated 32 times | 64 | Final answer |
| 65 distinct requests | 65 | Final answer |
| 54 distinct requests followed by 21 calls on a new file | 74 | Paused |

The 64 alternating requests required 65 model exchanges. Monitor time, context use and provider cost. Press Esc in the TUI to interrupt.

## Mainline evidence

On 2026-12-17, [#1377](https://github.com/wjhuang88/talos/pull/1377) merged at [50d8a79c](https://github.com/wjhuang88/talos/commit/50d8a79c85518463b5404fbb7faeaa6b6954c86c). Its parents were `57338cda` and `567af241`. The tree matched the local merge preview. Changes on main since the review affected only documentation. The earlier selection note about leaving #1363 open was superseded by the [Windows acceptance decision](I384-windows-console-visibility.md#accepted-windows-evidence-2026-12-17) in #1379.

The locked workspace preflight passed on `567af241`, including all 802 agent tests. All 12 [CI checks](https://github.com/wjhuang88/talos/actions/runs/49945856477) passed. The [Windows run](https://github.com/wjhuang88/talos/actions/runs/49945856477/job/153946945261) covered the limit, interleaving, batch order, duplicate suppression and durable replay. Both local governance checks passed on the candidate and the combined tree.

The Linux CLI passed all seven sequences above on the integrated candidate. All crates on main matched that build. We reran all 22 focused tests on `50d8a79c` with Rust 1.99.0 and locked dependencies. All passed, including the failed intervening request, single pause message and durable session history.
