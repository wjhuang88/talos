# I381 Immediate feedback on repeated tool failures

Status: Complete
Completion Commit: 121567a2f0c3828a6cd4f99aed1f6bc482593836

[AGENT-005](../backlog/active/AGENT-005-deterministic-tool-failures.md) / [#1346](https://github.com/wjhuang88/talos/issues/1346) lets the model recover from repeated tool failures in one turn. The claim, activation and [ADR-130](../decisions/130-tool-failure-feedback.md) took effect together in #1348.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | AGENT-005 report consecutive equivalent tool failures in the threshold result and support recovery in the same turn |
| Claimed At | 2026-12-15 |
| Source Issue | #1346 |
| Governance Claim PR | #1348 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1348](https://github.com/wjhuang88/talos/pull/1348) merged at `e890466eb203a078b068f6d69229492ca9e8c295` after [CI](https://github.com/wjhuang88/talos/actions/runs/49493571474) and the [maintainer decision](https://github.com/wjhuang88/talos/pull/1348#issuecomment-7728083517). [#1352](https://github.com/wjhuang88/talos/pull/1352) passed [independent review](https://github.com/wjhuang88/talos/pull/1352#issuecomment-7729388251), [integration review](https://github.com/wjhuang88/talos/pull/1352#issuecomment-7730520085) and [CI](https://github.com/wjhuang88/talos/actions/runs/49503323348). The [maintainer decision](https://github.com/wjhuang88/talos/pull/1352#issuecomment-7731264437) applied to `a2ea1059`. |
| Implementation PR | #1352 |
| Last Updated | 2026-12-15 |
| Handoff / Release Condition | Threshold feedback, duplicate pairing and recovery passed in the same turn. |

## Selection and dependencies

Inventory on 2026-12-15 at `1fbfe4c176ea73a96ee09bb5e10f3c2d1f36f21d` retains I164 paused, I249 Planned and deferred, I277, I302 and I318 in Review for visual, Windows and device evidence, and I324 blocked on the Git decision. No other Blocked header was present. Keep I334 on CLI and SDK parity, I340 on provider authorization (#1089), I359/I360/I362 on Computer, I363 on native Git, I364 on hosted MCP (#1330), I377 on session leases and I380 on the language mirror. I376 closed in #1344. I379 covers the separate Windows repair in #1347.

Under [change control](../sop/CHANGE-CONTROL.md), this new outcome preserves I378 and its cumulative count change in #1342. Both touch the shared loop. Compare the latest target and #1342 before integrating, preserve completed edits and repeated successful call protection, and run both sets of regressions on the combined code when available. Leave all permission and process boundaries with their current owners.

## Execution and acceptance

1. Verify the claim on main, read the [story](../backlog/active/AGENT-005-deterministic-tool-failures.md#required-reads) and demonstrate the old third-call stop with a failing regression. Exercise the shared agent with a scripted provider and a counted tool.
2. Demonstrate [every acceptance case](../backlog/active/AGENT-005-deterministic-tool-failures.md#acceptance). Verify tool IDs, the next provider request, history, a final answer after repeated suppression, transient retries and cancellation. Document the default, host controls and provider cost in the [README](../../README.md) and [Chinese README](../../README.zh-CN.md).
3. Use the pinned toolchain, locked focused tests, formatting, strict Clippy, both governance validators and `./scripts/release_preflight.sh`. Require applicable CI, API and behavioral review and a separate merge decision. If recovery or unrelated protection regresses, revert the change and repeat both sets of tests. Record the implementation commit before closure.

## Execution on 2026-12-15

The scripted provider reproduced the old pause before the third attempt at `e890466e`. The new test inspects the request immediately following that failure. A further 52 requests receive feedback without another execution. A correction succeeds in the same turn and a further attempt starts fresh. Both streaming and nonstreaming tests check result identity. The other cases exercise a mixed batch, a timeout followed by success, a new turn, changed input and a shared Windows environment error across commands. A durable runtime with a threshold of one keeps both denied results and the final answer with zero writes.

The streak stores a digest of the input and uses a recognized cause, structured code or digest of an unstructured error. Suppression requires the same tool and input. The browser and desktop protocols keep their closed result format and protected original argument path. Generic placeholder arguments cannot establish equivalence.

After #1342 merged, three regressions reproduced the independent review findings. PowerShell startup errors include the Windows memory policy. Single-command exec reports a duration and status ahead of child output. The tests vary durations, exit codes and timeouts and include misleading status lines in both output streams. Streaming and nonstreaming paths now finalize guidance before recording the model result. Checkpoint projection accepts the third failure with its guidance and excludes tampered content and unexecuted repeats. The 20 focused Agent tests and one durable Runtime test passed together on the I378 baseline.

All seven Agent regressions and the denied-write Runtime case passed on [Windows](https://github.com/wjhuang88/talos/actions/runs/49503323348/job/152400966114) and [macOS](https://github.com/wjhuang88/talos/actions/runs/49503323348/job/152400966092) at `a2ea1059`. Pinned Linux preflight passed with 6,104 test passes. A separate local-storage run against #1349 passed seven Agent and five Runtime tests, including both lease checks and two interrupt cases. Unrecognized multi-step and free-text errors use exact digests. Changes in that text can split a streak. Repeated model requests still consume time and tokens.
