# I407 ARCH-035 E3b Desktop host parity

Status: Complete

Completion Commit: 4de38c6ac9b059f78394716db1f3193d76489952

[ARCH-035](../backlog/active/ARCH-035-behavior-preserving-host-composition.md) / [#897](https://github.com/wjhuang88/talos/issues/897). I407 E3b Complete / Closed under #1456 at `4de38c6a`. Parent #897 remains Open / Blocked / Released. E4 requires a separate claim. No Desktop extraction.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | ARCH-035 E3b only. Characterize existing Desktop RuntimeBuilder composition and verify local durable and unbound behavior with deterministic tests. |
| Claimed At | 2026-12-22 |
| Source Issue | #897 |
| Governance Claim PR | #1456 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | #1456 activated E3b at `e62642eb`. Single-maintainer acceptance after Copilot review and native verification is recorded in the #1462 merge commit. |
| Implementation PR | #1458 isolation, #1459 history, #1460 cancellation and restore failure, #1462 hook isolation and tool scope |
| Last Updated | 2026-12-22 |
| Handoff / Release Condition | E3b delivered. Release the bounded claim. E4, STORE-002 F, ServerHost and Desktop extraction remain separately gated. |

## Selection and dependencies

Baseline [d423deca](https://github.com/wjhuang88/talos/commit/d423deca7a671c17e58cbcdfa4c92a328ceebdbd) includes I320 ADR-104 (#936), STORE-002 E (#956), I330 E2 (#979), I377 lease release (#1353) and I334 CLI/SDK closeout (#1455). Start implementation from the claim merge or later. Recheck main, concurrent claims and host paths first.

Carry forward the [I406 inventory](I406-direct-releases.md) with I334 and I406 complete. Keep I164 paused, I249 deferred, I277 visual acceptance, I302 Windows lifetime and I318 keyboard review separate. Preserve I324 blocked Git evidence, I340 provider authorization (#1089), I363 Git (#1450), I359/I360/I362 Computer work, I404 plugin work (#1445) and I405 Search proposal (#1446). None grants authority over those owners. Coordinate before touching shared Desktop composition. I407 adds a new acceptance target without reopening I334.

## Deliverable and acceptance

Desktop users must be able to resume the selected task without creating a replacement, changing history or crossing task boundaries. Exercise the real host path in `crates/talos-desktop/src/runtime_host.rs` with temporary roots, an offline provider and bounded shutdown. Use the supported RuntimeBuilder path under [ADR-104](../decisions/104-host-composition-ownership-boundary.md).

| Case | Required observable result |
|---|---|
| Create | Open or create the requested identity. Reopening preserves the original transcript and workspace. |
| Existing | Resume an existing task. Missing identity fails without creating a session or falling back to Create. Check durable state after failure. |
| Unbound | Run without durable binding or session-specific Todo state. No implicit durable session. |
| Restore | Seed more than 200 eligible entries. Distinguish the bounded HistoryRestored display from the full model history snapshot before provider limits. Verify order and isolation. |
| Hooks and Todo | Exercise the installed durable hooks and task-scoped Todo wiring. Observe effects on the selected task and absence on a second task. |
| Failure and restart | Check lock contention, restore failure and cancellation without silent fallback. Verify successful shutdown releases the lease on first reopen and preserves committed state. |

Record the disposition for each path. Retain existing composition when equivalent. The E2 create-or-open helper cannot enforce Existing on absence. Do not introduce a second session engine, change storage defaults or schemas, expand permissions, or alter public APIs. Escalate uncovered behavior before changing production semantics.

## Verification and handoff

Run `cargo test --locked -p talos-desktop --features desktop-ui i407` with explicit named pass counts and reject zero matches. Exercise existing Desktop regressions, locked workspace checks, native Desktop CI, both governance validators and independent Host/API review on the final implementation. Document platform gaps and keep incomplete cases open.

Review Desktop task creation and resume instructions in user documentation against observed behavior. No user-visible change is intended. Record any discrepancy and affected guide before closeout. Preserve CLI/SDK acceptance. E4 cross-host verification, STORE-002 F, ServerHost, CI migration and Desktop extraction require separate decisions. Keep #897 open.

## E3b acceptance on 2026-12-22

Retain [Desktop host composition](../../crates/talos-desktop/src/runtime_host.rs) under ADR-104. The implementation adds tests only. No change to storage defaults, production APIs, permissions or persisted data.

| Path | Evidence and decision |
|---|---|
| Create and Existing | Preserve open_or_create for Create and open_existing for Existing. The E2 helper would create missing tasks. The existing fixtures cover workspace listing, selected identity, persisted transcript and restart without write replay. #1458 also checks a missing task in a populated root. |
| Unbound | Keep durable binding optional. No work_source means no session_todo_tools registration. #1458 verifies workspace state and #1462 observes read but no todo_ definitions at dispatch. |
| History | #1459 compares the first 200 displayed entries with 202 short user messages plus the new prompt at the provider. Preserve separate display and model paths. This does not establish compaction or parallel tool replay behavior. I408 owns the latter. |
| Hooks and Todo | #1462 verifies the approved writer’s session, turn, call, operation and path. A live sibling in the same workspace receives no artifact event through shutdown. The Todo regression checks distinct IDs and one expected item per task. This covers events and repositories, not filesystem isolation. |
| Failure and restart | #1460 observes an explicit read error with a directory at the transcript path and the original binding after fault removal. A competing lease fails during a paused turn. After cancellation, disconnect and Stopped, first acquisition succeeds with the host retained. Prior history survives. No process-crash guarantee. |

The [Desktop guide](../../crates/talos-desktop/README.md) directs users to select the original workspace before resuming a recent task. Resume restores history without replaying tools. The observed behavior is consistent with these instructions. No guide change or visual acceptance is claimed.

### Verification

Earlier runs [#6092](https://github.com/wjhuang88/talos/actions/runs/50971894709), [#6095](https://github.com/wjhuang88/talos/actions/runs/50983715478) and [#6097](https://github.com/wjhuang88/talos/actions/runs/50990996098) covered #1458, #1459 and #1460 respectively.

[CI #6100](https://github.com/wjhuang88/talos/actions/runs/51005968360) passed 12/12 on `2751ca9094725ef39313cda8734c29d9be663f95`, including governance, claims and locked workspace validation. The native desktop-ui suite ran the five named I407 tests and seven selected regressions below once each on [Windows](https://github.com/wjhuang88/talos/actions/runs/51005968360/job/157471951098), [macOS](https://github.com/wjhuang88/talos/actions/runs/51005968360/job/157471951070) and [Linux](https://github.com/wjhuang88/talos/actions/runs/51005968360/job/157471951006). The full suite supplied the named results in place of a separate filtered command. Copilot requested human confirmation. The maintainer accepted all 36 results in the [merge record](https://github.com/wjhuang88/talos/commit/4de38c6ac9b059f78394716db1f3193d76489952). Only documentation changed on main between the tested base and merge.

- `i407_existing_missing_task_never_binds_a_sibling`
- `i407_unbound_turn_leaves_workspace_task_untouched`
- `i407_restore_caps_display_but_preserves_model_history`
- `i407_cancelled_durable_host_releases_lease_on_first_attempt`
- `i407_failed_transcript_restore_preserves_existing_binding`
- `successful_durable_write_emits_execution_bound_artifact_evidence`
- `durable_runtime_host_dispatches_todo_into_bound_session`
- `interrupted_durable_task_resume_restores_history_without_replaying_write`
- `configured_host_persists_transcript_to_workspace_session`
- `opening_a_missing_existing_session_does_not_create_a_binding`
- `task_identity_listing_is_workspace_scoped_and_read_only`
- `provider_observes_only_the_bound_sessions_computer`
