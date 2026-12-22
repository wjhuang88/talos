# I407 ARCH-035 E3b Desktop host parity

Status: Active

[ARCH-035](../backlog/active/ARCH-035-behavior-preserving-host-composition.md) / [#897](https://github.com/wjhuang88/talos/issues/897). I407 E3b Active / Claimed under #1456 on merge only. Desktop host parity within #897. E4 remains unclaimed. No repository split.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | ARCH-035 E3b only. Characterize existing Desktop RuntimeBuilder composition and verify local durable and unbound behavior with deterministic tests. |
| Claimed At | 2026-12-22 |
| Source Issue | #897 |
| Governance Claim PR | #1456 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1456](https://github.com/wjhuang88/talos/pull/1456) proposes atomic claim and activation after #1455. Effective only upon maintainer merge to main following independent review, successful CI and CAS. |
| Implementation PR | None |
| Last Updated | 2026-12-22 |
| Handoff / Release Condition | Require accepted Desktop fixtures, Host/API review and owner-first closeout. Stop for new authority, public API or migration decisions. E4 and Desktop extraction excluded. |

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
