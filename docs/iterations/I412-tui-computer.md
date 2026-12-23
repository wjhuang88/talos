# I412 Computer in ordinary TUI chat

Status: Active

[COMPUTER-002](../backlog/active/COMPUTER-002-tui-session.md) · [#1486](https://github.com/wjhuang88/talos/issues/1486) · [ADR-156](../decisions/156-tui-computer.md)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | I412 opt-in Computer in ordinary TUI chat, exact GitHub asset and cache, application selection, one-use grants and lifecycle |
| Claimed At | 2026-12-23 |
| Source Issue | #1486 |
| Governance Claim PR | #1488 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The maintainer requested ordinary TUI integration and authorized verified merges. Require independent technical, security and API review, exact candidate checks and a separate recorded decision under the shared account. |
| Implementation PR | Not started |
| Last Updated | 2026-12-23 |
| Handoff / Release Condition | Verify the installed TUI and recovery on isolated Linux. Keep publication and additional devices with the producer. |

The proposed claim and activation take effect only when the final governance record reaches main.

## Selection on 2026-12-23

At `0cc37b187`, 403 numbered iterations include completed I410 and I411. Keep I164 and I404 paused, I249 deferred Planned, I277, I302, I318 and I405 in Review. I324 stays blocked on Git policy. I340 and I363 retain their independent provider and Git owners. No further Blocked header or overlapping work in open #1089, #1445, #1473 and #1476. Producer #152 covers notices only. The operator requested a new TUI outcome after I411, so retain that baseline and select the ready COMPUTER-002 Story separately.

The base advanced to `0435da23d` during review. #1476 closed I405. Keep its decision and all other assignments unchanged.

## Execution record

- **Outcome and order**. Establish this claim, verify the [existing producer](https://github.com/wjhuang88/talos-plugins/pull/149) against I411, implement the release consumer and local reuse, then connect the application picker, normal chat tool and private approvals. Test interruption and teardown. Record installed evidence and reconcile the Story, iteration, Board, indexes, operator guide, README and Issue.
- **Work mode**. Standard. Deferred validation tracker is None. The [Story criteria](../backlog/active/COMPUTER-002-tui-session.md#acceptance) govern this host. Use Linux x86_64 GNU as the interactive baseline. At intake only language assets are public. Test the actual acquisition client against a controlled release origin and a real local TBND. Record public availability separately and leave publication to [plugin #10](https://github.com/wjhuang88/talos-plugins/issues/10). Do not infer interactive coverage from static platform checks.
- **Dependencies and boundaries**. Reuse the current Rust TUI, CLI composition, original invocation, session supervisor and TBND validator. Keep permission and process checks. Only extend shared crates where necessary. Preserve #1192, #1267, #1447 and the producer work. No release, paid model, real user desktop or profile change, new trust service, production credentials or destructive migration.
- **Verification**. Exercise first use, exact hashes, no background requests, bad packages, approvals, rendering, stale responses, cancellation, persistence, switch, shutdown and recovery. Run pinned locked checks, both governance validators, MSVC test cross-check, full release preflight, native CI, applicable Kit checks and independent API, security and technical reviews. Verify actual merge parents and trees.
- **Execution limits**. Use the designated main repository with an isolated worktree. The maintainer authorizes implementation, PRs, status updates and verified merges. Use bounded local builds per LOCAL-DEV within this cycle. Require staged diff review, an effective claim and current head, base, checks, feedback and decision at each merge. Checkpoint locally and in the owner at stage boundaries. On failure stop the affected action, preserve pending writes, correct locally and repeat affected validation. Resume from the last verified commit. Revert a failed host change through review. Leave incomplete host behavior open here.
