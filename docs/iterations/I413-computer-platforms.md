# I413 Computer host on Windows and macOS

Status: Complete

Completion Commit: 83d4262f34b5f5420d242d95e79df95a6f90d1c6

[COMPUTER-003](../backlog/active/COMPUTER-003-platform-host.md) · [#1492](https://github.com/wjhuang88/talos/issues/1492) · [ADR-158](../decisions/158-computer-platforms.md)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | I413 Windows and macOS Computer local package, application identity, supervised session, CLI, TUI and recovery |
| Claimed At | 2026-12-24 |
| Source Issue | #1492 |
| Governance Claim PR | #1493 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [Independent process, API and security reviews](https://github.com/wjhuang88/talos/pull/1494#issuecomment-8020815219) approved `c658b36b`. The [delegated maintainer decision](https://github.com/wjhuang88/talos/pull/1494#issuecomment-8021665966) is separate under the shared account. |
| Implementation PR | #1494 |
| Last Updated | 2026-12-24 |
| Handoff / Release Condition | Verify both native hosts without desktop actions and regress Linux. Supply the host revision and commands to plugin #10 for device checks and publication. |

The [claim and activation](https://github.com/wjhuang88/talos/pull/1493) took effect on main at `977d10e4cf5264739f5b4ce383bb1352e91b11cf`.

## Selection on 2026-12-24

At `22362052d`, the 404 numbered iterations include completed I405, I410, I411 and I412. Keep I164 and I404 paused, I249 deferred Planned and I277, I302 and I318 in Review. Keep I324 blocked on Git policy, I340 and I363 active with their provider and Git owners. No other Blocked header. Open #1089, #1445, #1473 and #1489 have independent scopes. Reserve ADR-157 for Search. The [coordination correction](https://github.com/wjhuang88/talos/issues/1486#issuecomment-8000184566) identifies a distinct host outcome. Select the ready COMPUTER-003 Story without changing #1192 or #1486.

## Execution record

- **Deliverable**. Install a Talos CLI that supports `talos computer session --bundle PATH --sha256 DIGEST --pid PID` and `/computer enable DIGEST PATH` in ordinary chat on Windows x86_64 MSVC and both macOS targets. Preserve Linux GNU and musl selection. Follow the [Story criteria](../backlog/active/COMPUTER-003-platform-host.md#acceptance).
- **Sequence**. Establish the claim and platform decision. Verify schema and target. Reuse the session protocol, add OS identity, process ownership and private recovery, connect CLI and TUI, then verify installation, refusal, interruption and shutdown. Update README, README.zh-CN, COMPUTER, RUNTIME-SDK-CONTRACT, this owner and the Story before their indexes, Board, Issue matrix and the producer handoff.
- **Mode and dependencies**. Standard. Deferred host validation tracker is None. Use the pinned Rust toolchain and existing OS facilities. Reuse [#1483](https://github.com/wjhuang88/talos/pull/1483) and [#1490](https://github.com/wjhuang88/talos/pull/1490). The integrated no-device test uses a locally built peer and a live test process. No installed user app or public package is required. Coordinate the matching candidate with [plugin #10](https://github.com/wjhuang88/talos-plugins/issues/10). Record exact provenance when supplied. Device interaction, grants from OS settings and publication are separate producer work.
- **Checks**. Both governance validators, locked MSVC test cross-check with cargo xwin, native Windows and macOS CI, Linux regressions, installed binary tests, full release preflight, applicable Kit jobs and independent technical, API and security reviews. Require review of the Windows native inventory before refreshing it. Confirm process exit, bounded cancellation, no bypass, no replay and retained restart markers. Keep static checks separate from host and real-device evidence.
- **Limits and recovery**. The maintainer authorizes isolated main-repository work, status synchronization, PRs and verified merges. No changes to the producer repository, actual user desktop or home, trust policy, production keys or releases. Use bounded builds per LOCAL-DEV. Checkpoint in the owner at stage boundaries. Verify the effective claim, staged changes, current base, head, checks, feedback, decision, parents and tree. On failure stop the affected execution, preserve pending work, repair locally and repeat affected checks. Resume from the last verified commit. Disable the optional entry or revert through review if verification fails. Keep missing host behavior open.

## Execution update on 2026-12-24

The claim merged at `977d10e4cf5264739f5b4ce383bb1352e91b11cf`. The producer confirmed the fixed wire contract at [90bbc7d4](https://github.com/wjhuang88/talos-plugins/commit/90bbc7d46f4fea1f3106b3ff2fa732e8df35ba4c). We clarified session loss under acceptance criteria 2 and 3. This in-scope correction covers idle CLI and TUI supervision through a lock or user switch. A console UID alone cannot distinguish a locked screen. ADR-158 records the minimal OS session checks and the additional macOS-only bindings. There is no new desktop operation, trust policy or device acceptance claim.

## Local validation

- Installed the pinned source CLI under a disposable prefix. Its Linux x86_64 GNU build (`277491f3800095c7dc95dca87daee06b72585b17df3f410c6c115bde6d560e1f`) and the Linux musl Kit from [I412](I412-tui-computer.md) independently inspected six packages offline. Both [producer PR](https://github.com/wjhuang88/talos-plugins/actions/runs/51479148017) and [merged source](https://github.com/wjhuang88/talos-plugins/actions/runs/51480671838) have tree `24b797fed0258b8669f35457a48e1f0cce6ffcbf`. The two Apple packages matched across runs. Windows changed from `7caeb6c3` to `27970759`. No downloaded executable ran. The new native CI builds each package afresh from the fixed PR revision and checks that run's own digest.
- With Rust 1.99.0, locked xwin checks including tests and Clippy passed for Windows MSVC. The isolated Computer feature passed separately. Apple Silicon cross-checks covered the Darwin identity and Unix profile modules only. Linux passed eight archive tests, 26 isolated host and inventory tests, eleven CLI unit checks, two entry tests and the TUI, original-invocation and transport regressions. The independent native review required bounded cleanup after suspended creation, checked variable-length SIDs and permanent withdrawal on observed session loss during approval. Verified the corrections before adding the reviewed files to the native source inventory.
- In disposable Linux sessions, verified private download and cache reuse, explicit selection, refusal, target loss, focus withdrawal, interruption, session replacement, one authorized Unicode write with independent GTK readback, consumed references and pending recovery without replay. Tested a three-page 11,115-byte replacement and both textual tool protocols. A late Enter after expiry caused no write or pending record. The x86_64 musl host rejected the GNU package and kept chat usable. Checked the new no-device driver against the installed GNU binary with the local bus and isolated home. Terminal automation belongs only to the CI fixture.
- Remaining gate for this candidate is independent review and checks of the submitted revision. Native jobs install the host, use an owned process, check refusal, capabilities, open, close, stop, teardown, target loss and ordinary TUI selection with no model turn. They perform no window inventory or device action. Do not claim interactive Windows or macOS operation from those runs. Hand off the verified revision to [plugin #10](https://github.com/wjhuang88/talos-plugins/issues/10). Windows logoff remains with [#1267](https://github.com/wjhuang88/talos/issues/1267).

## Native validation follow-up

The first revision of [#1494](https://github.com/wjhuang88/talos/pull/1494), `ccb0b295`, passed local preflight and the [five Test Kit builds](https://github.com/wjhuang88/talos/actions/runs/51488133703). Static verification of all five archives and records passed. In isolation, two Linux hosts and the x86_64 musl Kit agreed on the five targets. They rejected all 105 checks with a different target or damaged bytes. These results did not establish installed native compatibility.

- [Apple Silicon](https://github.com/wjhuang88/talos/actions/runs/51488133713/job/159118574277) stopped before its first prompt with EINVAL. [ADR-158](../decisions/158-computer-platforms.md#controlling-terminal-on-macos) records the change to cancellable, nonblocking terminal reads. Exercised a timeout, refusal, acceptance and a fresh line in an isolated pseudo-terminal on Linux. Cross-checked the terminal code separately with Apple Silicon Clippy. The native jobs must still exercise the installed CLI.
- [Windows](https://github.com/wjhuang88/talos/actions/runs/51488133713/job/159118574261) stopped when the producer checked its license inventory. Reproduced 21 observed entries for 20 dependencies with forced Cargo color. Only the duplicate marker for windows-core differed. With color disabled for this build step, all 20 Windows and 16 macOS entries match their respective lists. The producer source, inventories and exact comparisons stay unchanged.

Repeat the full candidate gates, independent reviews and handoff. Neither a static inspection nor a successful direct exchange substitutes for the installed session.

The second revision, `e14d236aa`, passed the [Windows installed session](https://github.com/wjhuang88/talos/actions/runs/51494866022/job/159140969662) with local producer digest `f9647791` and all [five Kit checks](https://github.com/wjhuang88/talos/actions/runs/51494866027). [Apple Silicon](https://github.com/wjhuang88/talos/actions/runs/51494866022/job/159140969651) and [Intel](https://github.com/wjhuang88/talos/actions/runs/51494866022/job/159140969591) passed setup and refusal. Both then reported Unsupported after confirmation of the first capabilities request. Those logs cannot establish the failing startup step. Keep the same producer and protocol. [ADR-158](../decisions/158-computer-platforms.md#startup-and-private-descriptors-on-macos) covers private startup diagnostics and isolation in the child. An isolated regression verifies that the live child retains no test writer and that the parent keeps its flags and connection. With protection deliberately omitted from the separate test harness, the same EOF assertion failed. The Unix acceptance terminal now drains redraws and answers split cursor queries before Enter, following [the existing PTY checks](../../scripts/accept_auto_locale_tui.py). Verify the revised installation on every target before handoff.

### Terminal teardown

On `04651e0c7`, [Windows](https://github.com/wjhuang88/talos/actions/runs/51502151768/job/159164852524) passed. [Apple Silicon](https://github.com/wjhuang88/talos/actions/runs/51502151768/job/159164852471) and [Intel](https://github.com/wjhuang88/talos/actions/runs/51502151768/job/159164852480) passed both installed CLI scenarios. Both reached the wait after TUI selection, enable, disable and `/quit`, then exceeded ten seconds. All [five Kits](https://github.com/wjhuang88/talos/actions/runs/51502151780) matched their qualification records. The Kit and two Linux hosts agreed on 15 accepted and 105 refused offline checks.

The driver stopped reading after Enter. Darwin [closes the PTY line discipline](https://github.com/apple-oss-distributions/xnu/blob/f6217f891ac0bb64f3d375211650a4c1ff8ca1ea/bsd/kern/tty_dev.c#L325-L366), which can [wait for pending output](https://github.com/apple-oss-distributions/xnu/blob/f6217f891ac0bb64f3d375211650a4c1ff8ca1ea/bsd/kern/tty.c#L1745-L1796). The previous waiter also timed out on Linux with a test child writing 256 KiB to a private PTY. Keep draining the nonblocking master during the original ten-second wait. EOF or EIO ends only the drain. Require an actual exit code of zero for normal shutdown or one for the expected target loss. The regression rejected a stalled child, unexpected exit codes and signal termination. Six isolated Linux TUI runs (three GNU and three musl) each emitted 1,395 bytes and restored the screen once after the last input. Recheck on both Macs. This correction changes only the acceptance driver and records.

## Verified merge

[#1494](https://github.com/wjhuang88/talos/pull/1494) merged `c658b36b8d2a7ed8a85815f71bd7bfddc12a1414` onto `cf1dc6dbcd20d3d1965e8969b48dcc18ab6de4a3` at [`83d4262f`](https://github.com/wjhuang88/talos/commit/83d4262f34b5f5420d242d95e79df95a6f90d1c6). Both parents and the combined tree matched the merge rehearsal. [Independent reviews](https://github.com/wjhuang88/talos/pull/1494#issuecomment-8020815219) checked native resource ownership, permissions, failure paths and API compatibility. The [maintainer decision](https://github.com/wjhuang88/talos/pull/1494#issuecomment-8021665966) followed verification of all 20 checks.

The [installed sessions](https://github.com/wjhuang88/talos/actions/runs/51511297429) used Rust 1.99.0 and [fixed producer source](https://github.com/wjhuang88/talos-plugins/commit/90bbc7d46f4fea1f3106b3ff2fa732e8df35ba4c). Each runner built and checked its own package before invoking it. The table gives whole-file SHA-256 values.

| Native job | Installed debug Talos | Local Computer TBND |
|---|---|---|
| [aarch64-apple-darwin](https://github.com/wjhuang88/talos/actions/runs/51511297429/job/159194525141) | `88029cc9eb5c3892b851c5915ace8ad7389b4151d146c3657aa79474884ffbb5` | `2555984ecab9752d50b14cd731be8821a2842cd51acb99d18821afc4715fddd8` |
| [x86_64-apple-darwin](https://github.com/wjhuang88/talos/actions/runs/51511297429/job/159194525079) | `f40cf3845fb40b81d83db20609c656008be6900de456544027ed5003a6676e53` | `148c7e7c8751b1d45eb8a58476c3bb98844e070bad9c168ae230914dd26dcb52` |
| [x86_64-pc-windows-msvc](https://github.com/wjhuang88/talos/actions/runs/51511297429/job/159194525168) | `8fc1648678779f8e6dd7b550ec479b34c8ce57a8f868d51709d7dbece901e7c2` | `ac79de5a23b27d0cb7c86bb5614b21d939a05c9eb36490f499fb8c025856b0dd` |

Each CLI declined the first operation, then completed capabilities, open, close, stop and cleanup. A separate target exit withdrew authority. The ordinary TUI selected a live process, confirmed setup, disabled Computer and exited. No window query, UIA or AX action occurred. The [combined evidence](https://github.com/wjhuang88/talos/pull/1494#issuecomment-8021648099) distinguishes these checks from static package inspection and device validation.

The [local preflight and regressions](https://github.com/wjhuang88/talos/pull/1494#issuecomment-8020816141) included both governance validators, 6,336 unfiltered passes, locked MSVC cross-checks and an isolated Linux test desktop. All [five Test Kit archives](https://github.com/wjhuang88/talos/actions/runs/51511297432) matched their records. The x86_64 musl Kit (`4615f9365e13993efc9f9c36f1e6cc1e72727509fc50005ead90efdf5d6f9c5e`) and both local builds agreed on 15 accepted and 105 rejected static checks. Reinstalling from the verified merge reproduced the GNU binary. Rechecked the standalone CLI and TUI in isolation. No downloaded helper ran.

The producer session received the merged host revision and instructions. Keep interactive UIA and AX qualification and package publication with [plugin #10](https://github.com/wjhuang88/talos-plugins/issues/10). [#1267](https://github.com/wjhuang88/talos/issues/1267) retains real Windows logoff. No version was published.
