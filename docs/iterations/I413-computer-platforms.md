# I413 Computer host on Windows and macOS

Status: Planned

[COMPUTER-003](../backlog/active/COMPUTER-003-platform-host.md) · [#1492](https://github.com/wjhuang88/talos/issues/1492) · [ADR-158](../decisions/158-computer-platforms.md)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Unclaimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | I413 Windows and macOS Computer local package, application identity, supervised session, CLI, TUI and recovery |
| Claimed At | 2026-12-24 |
| Source Issue | #1492 |
| Governance Claim PR | Pending |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The maintainer requested this host implementation and coordinated handoff and delegated verified merges. Require independent security, technical and API reviews, current checks and a separate decision under the shared account. |
| Implementation PR | Not started |
| Last Updated | 2026-12-24 |
| Handoff / Release Condition | Verify both native hosts without desktop actions and regress Linux. Supply the host revision and commands to plugin #10 for device checks and publication. |

The proposed claim and activation take effect only when the final record reaches main.

## Selection on 2026-12-24

At `22362052d`, the 404 numbered iterations include completed I405, I410, I411 and I412. Keep I164 and I404 paused, I249 deferred Planned and I277, I302 and I318 in Review. Keep I324 blocked on Git policy, I340 and I363 active with their provider and Git owners. No other Blocked header. Open #1089, #1445, #1473 and #1489 have independent scopes. Reserve ADR-157 for Search. The [coordination correction](https://github.com/wjhuang88/talos/issues/1486#issuecomment-8000184566) identifies a distinct host outcome. Select the ready COMPUTER-003 Story without changing #1192 or #1486.

## Execution record

- **Deliverable**. Install a Talos CLI that supports `talos computer session --bundle PATH --sha256 DIGEST --pid PID` and `/computer enable DIGEST PATH` in ordinary chat on Windows x86_64 MSVC and both macOS targets. Preserve Linux GNU and musl selection. Follow the [Story criteria](../backlog/active/COMPUTER-003-platform-host.md#acceptance).
- **Sequence**. Establish the claim and platform decision. Verify schema and target. Reuse the session protocol, add OS identity, process ownership and private recovery, connect CLI and TUI, then verify installation, refusal, interruption and shutdown. Update README, README.zh-CN, COMPUTER, RUNTIME-SDK-CONTRACT, this owner and the Story before their indexes, Board, Issue matrix and the producer handoff.
- **Mode and dependencies**. Standard. Deferred host validation tracker is None. Use the pinned Rust toolchain and existing OS facilities. Reuse [#1483](https://github.com/wjhuang88/talos/pull/1483) and [#1490](https://github.com/wjhuang88/talos/pull/1490). The integrated no-device test uses a locally built peer and a live test process. No installed user app or public package is required. Coordinate the matching candidate with [plugin #10](https://github.com/wjhuang88/talos-plugins/issues/10). Record exact provenance when supplied. Device interaction, grants from OS settings and publication are separate producer work.
- **Checks**. Both governance validators, locked MSVC test cross-check with cargo xwin, native Windows and macOS CI, Linux regressions, installed binary tests, full release preflight, applicable Kit jobs and independent technical, API and security reviews. Require review of the Windows native inventory before refreshing it. Confirm process exit, bounded cancellation, no bypass, no replay and retained restart markers. Keep static checks separate from host and real-device evidence.
- **Limits and recovery**. The maintainer authorizes isolated main-repository work, status synchronization, PRs and verified merges. No changes to the producer repository, actual user desktop or home, trust policy, production keys or releases. Use bounded builds per LOCAL-DEV. Checkpoint in the owner at stage boundaries. Verify the effective claim, staged changes, current base, head, checks, feedback, decision, parents and tree. On failure stop the affected execution, preserve pending work, repair locally and repeat affected checks. Resume from the last verified commit. Disable the optional entry or revert through review if verification fails. Keep missing host behavior open.
