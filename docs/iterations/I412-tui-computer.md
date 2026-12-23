# I412 Computer in ordinary TUI chat

Status: Review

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

The [claim and activation](https://github.com/wjhuang88/talos/pull/1488) took effect on main at `06e2b1ca0af94d88f7daad27addc3783e5683afc`. The implementation number will be recorded at closeout.

## Selection on 2026-12-23

At `0cc37b187`, 403 numbered iterations include completed I410 and I411. Keep I164 and I404 paused, I249 deferred Planned, I277, I302, I318 and I405 in Review. I324 stays blocked on Git policy. I340 and I363 retain their independent provider and Git owners. No further Blocked header or overlapping work in open #1089, #1445, #1473 and #1476. Producer #152 covers notices only. The operator requested a new TUI outcome after I411, so retain that baseline and select the ready COMPUTER-002 Story separately.

The base advanced to `0435da23d` during review. #1476 closed I405. Keep its decision and all other assignments unchanged.

## Execution record

- **Outcome and order**. Establish this claim, verify the [existing producer](https://github.com/wjhuang88/talos-plugins/pull/149) against I411, implement the release consumer and local reuse, then connect the application picker, normal chat tool and private approvals. Test interruption and teardown. Record installed evidence and reconcile the Story, iteration, Board, indexes, operator guide, README and Issue.
- **Work mode**. Standard. Deferred validation tracker is None. The [Story criteria](../backlog/active/COMPUTER-002-tui-session.md#acceptance) govern this host. Use Linux x86_64 GNU as the interactive baseline. At intake only language assets are public. Test the actual acquisition client against a controlled release origin and a real local TBND. Record public availability separately and leave publication to [plugin #10](https://github.com/wjhuang88/talos-plugins/issues/10). Do not infer interactive coverage from static platform checks.
- **Dependencies and boundaries**. Reuse the current Rust TUI, CLI composition, original invocation, session supervisor and TBND validator. Keep permission and process checks. Only extend shared crates where necessary. Preserve #1192, #1267, #1447 and the producer work. No release, paid model, real user desktop or profile change, new trust service, production credentials or destructive migration.
- **Verification**. Exercise first use, exact hashes, no background requests, bad packages, approvals, rendering, stale responses, cancellation, persistence, switch, shutdown and recovery. Run pinned locked checks, both governance validators, MSVC test cross-check, full release preflight, native CI, applicable Kit checks and independent API, security and technical reviews. Verify actual merge parents and trees.
- **Execution limits**. Use the designated main repository with an isolated worktree. The maintainer authorizes implementation, PRs, status updates and verified merges. Use bounded local builds per LOCAL-DEV within this cycle. Require staged diff review, an effective claim and current head, base, checks, feedback and decision at each merge. Checkpoint locally and in the owner at stage boundaries. On failure stop the affected action, preserve pending writes, correct locally and repeat affected validation. Resume from the last verified commit. Revert a failed host change through review. Leave incomplete host behavior open here.

## Linux acceptance

Use a disposable Linux x86_64 GNU terminal, a fresh HOME and a private bus. Keep the operator's actual desktop, profile, credentials and model endpoints out of the test. The [operator procedure](../reference/COMPUTER.md#use-computer-in-chat) and [SDK lifecycle](../reference/RUNTIME-SDK-CONTRACT.md#local-computer-sessions-on-linux) apply.

1. The [public attachment](https://github.com/wjhuang88/talos-plugins/releases/tag/bundle-talos-computer-v0.1.0) became available during implementation. Its 1,423,576 bytes matched the independent local rebuild from `b25ec752b83fbeebf54c22969db43bae1d92fbe9` byte for byte. Talos and the standalone Kit returned identical static reports for SHA-256 `398a8cf50d447df3942d0489f644a71a9d92b066f18bcfc9ddc8b2472b7fb687` and helper `142795fe793318947b7cbc4d55165e6eca6d7c720615348f034e638102203483`. A musl target rejected the GNU package. The hash fixes bytes only.
2. Start `talos --tui --no-init` without a desktop bus or model service. Check status, decline the download, then approve just the exact GitHub asset. The real downloader reached the picker and produced a mode 0600 copy. Re-entering left the inode and modification time unchanged. No helper ran. In the controlled TLS suite, exercise a single redirect, invalid destinations, a missing or corrupt asset, cancellation, symlinks and offline reuse with `TALOS_TEST_COMPUTER_TBND` set to the independent archive and `cargo test --locked -p talos-cli --features plugin-acceptance --bin talos bundle::transport::tests::github::computer`.
3. Separately, isolate the network, Xvfb, D-Bus and the [GTK fixture](https://github.com/wjhuang88/talos-plugins/tree/b25ec752b83fbeebf54c22969db43bae1d92fbe9/computer/qualification/linux/atspi). Use only the local rebuild, a pseudoterminal and a loopback Chat Completions fixture. Keep the Talos executable search path empty. In Native mode the model saw 47 tools before selection, 48 during use and 47 on the next turn after close. Compat and TalosStrict used text descriptions. Each protocol completed open, inventory, semantic observation, replacement and close with five distinct confirmations and exactly one bus write. Check the Unicode preview and escaped request, then read both controls independently. Verify no selection path, native identity, digest, private prompt or raw replacement appears in the saved profile or subsequent model requests.
4. Verify rejection of a lost process before final confirmation and of corrupt cache bytes. Reuse a valid cache without network. Refusing open or replacement added no writes. Disable, new session, resume, fork and exit left no live helper. The restored and forked conversations retained their history without the selection. SIGINT reached the replacement Actor during approval. Kill the helper after independent readback of a second write but before its reply. Check the local warning, retained marker, restart refusal, declined recovery and explicit reconciliation. The bus write count stayed at two. Never retry the uncertain request.
5. Install into a disposable prefix with `cargo install --locked --offline --path crates/talos-cli --root "$prefix" --debug --bin talos` using Rust 1.99.0 on x86_64 GNU. The installed binary with SHA-256 `323b70d7648ad1a6545b639bb4d403a93737f09b057fe42b7a9368114263a24d` passed steps 1–4 and all seven [standalone and embedding checks](I411-computer-session.md#local-acceptance-on-2026-12-23). Test drivers remain development dependencies.
6. The separate `cargo test --locked -p talos-tools --features computer-helper` run passed 100 tests. This includes explicit release of the profile lock with a duplicate descriptor and three outcomes after a successful helper receipt. Only an authorized, durably settled write keeps the binding. Revocation or failed settlement must end it and preserve the marker. The Agent tests also checked that a later disclosure of unrelated tools cannot change the Computer selection for a turn.

This execution modifies the host only. The producer retains ownership of native implementation, packaging and additional device qualification. The Linux release workflow for Talos uses musl. Only a matching GNU build consumes this public asset.
