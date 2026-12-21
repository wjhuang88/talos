# I378 Continue a turn past 50 tool calls

Status: Complete

Completion Commit: 3e0e06f5c5296cd632fa322d4982689e3c1086ab

[AGENT-004](../backlog/active/AGENT-004-turn-tool-count.md) / [#1336](https://github.com/wjhuang88/talos/issues/1336) delivers one runnable outcome. A Talos CLI turn completes more than 50 distinct tool calls and returns the provider's final answer. The assignment, activation and [ADR-128](../decisions/128-turn-tool-count.md) took effect at `e3b612b0`.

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

## Selection and dependencies

Inventory at `f494972fbf1f7c1723a345d00aa6f41a0fc986e4` on 2026-12-15 retained I164 paused and I249 Planned and deferred. Keep I277, I302 and I318 in Review for visual, Windows and physical evidence. Keep I324 blocked on its Git production decision. No other Blocked header was present. Retain I334 for CLI and SDK parity, I340 for provider authorization under #1089, I359, I360 and I362 for Computer, I363 for Git and I364 for hosted MCP under #1330. I376 retains managed language revocation under #1189, with local validation in progress. Keep #1324, #1327 and #1328 with delivery. The separate I377 proposal in #1335 owns session lease release.

This is a new objective under [change control](../sop/CHANGE-CONTROL.md). Preserve I003 and the existing plugin scope. The agent loop has no dependency on either migration or lease changes. The maintainer decides on this separate assignment before work starts. Recheck any changes to the same agent loop before merge.

## Execution and acceptance

1. Verify the merged assignment and read the [owner](../backlog/active/AGENT-004-turn-tool-count.md#required-reads). Capture a failing regression against the original count check.
2. Remove count enforcement alone. Verify [every acceptance row](../backlog/active/AGENT-004-turn-tool-count.md#acceptance) with bounded tests for one large batch, repeated batches, session snapshots, repeated calls, real edits and interruption. Keep the public compatibility types and all independent limits. Do not modify permissions, the sandbox, providers or the release.
3. Update the [README](../../README.md), [Chinese README](../../README.zh-CN.md), agent API documentation, owner and derived indexes. Record actual results and the impact on long runs. Interrupt a runaway turn. A regression warrants reverting the implementation and rerunning the original and new cases without changing persisted history.

Use pinned Rust and locked checks. Run the focused agent tests, strict Clippy, formatting, both governance validators and `./scripts/release_preflight.sh`. Exercise the CLI through a local provider and confirm exact tool results. Require independent technical review including API and resource implications, applicable CI and a separate maintainer decision on the implementation. Track remaining verification here until the implementation is on main.

## Verification on 2026-12-15

The [candidate](../backlog/active/AGENT-004-turn-tool-count.md#implementation-candidate-on-2026-12-15) passed 31 focused checks and 821 top-level tests in `cargo test --locked -p talos-agent` including doctests. Formatting and strict all-target agent Clippy passed. The initial interruption fixture still expected one receipt for 51 completed calls. It now verifies the original single-call case and each of the 51 receipts separately. The Linux x86_64 debug executable had SHA-256 `e0cd4464acf06e044777e864ae5c2f561d7613bb77ad1602d5dd7acb94473d83`. Both the normal loopback case and the repeat control passed. The nine read controls from [#1338](../backlog/active/TOOL-028-tool-output-continuation.md) still reproduced the separate preview issue.

With one short symbol result per request, 25, 50, 100 and 200 distinct calls finished in a single turn. One Linux process per size reported peak resident memory of 164,520, 164,676, 174,180 and 198,520 KiB respectively using child `ru_maxrss`. These observations are machine-specific. Watch long turns for cost and memory growth. The [session](../../crates/talos-agent/src/session/turn.rs) retains successive complete snapshots until termination. With one new result per batch, the queued prefixes alone can contain a quadratic number of result copies. Evaluate retaining only the latest complete snapshot separately before changing session internals. Do not lose recovery evidence on cancellation, failure or success. No storage format change in this candidate.

The pinned, locked `./scripts/release_preflight.sh` passed 6,093 top-level tests and both governance validators. [PR #1342](https://github.com/wjhuang88/talos/pull/1342) merged `c667d050` into `e890466e` on 2026-12-15. The remote and local merge parents and tree `88d26718204d849178ea7d847f84c7cd4565e397` matched the pre-merge checks. The full implementation commit is recorded above. [TOOL-028](../backlog/active/TOOL-028-tool-output-continuation.md) remains open for preview limits. The snapshot cost described above remains a separate concern.
