# Iteration I334: ARCH-035 E3a — CLI Actor And Embedded SDK Host Composition Parity

> Document status: Complete / Closed — E3a only
> Published plan date: 2026-11-20
> Parent: [ARCH-035](../backlog/active/ARCH-035-behavior-preserving-host-composition.md) / [Issue #897](https://github.com/wjhuang88/talos/issues/897)
> Objective: verify and minimally converge the actually supported CLI/TUI canonical Session actor path and embedded SDK RuntimeBuilder opt-in local binding on accepted STORE-002 E + ARCH-035 E2 concrete delegates without changing host defaults, startup/recovery, Session/permission authority, SDK source compatibility or storage paths/formats
> MVP: deterministic runnable CLI + embedded SDK conformance and justified no-op/delegate/migration disposition for those host paths; explicit Desktop Create/Existing inventory for a later separately claimed E3b
> Baseline rule: preserve this bounded objective; E3b, E4 and other scopes need separate owner decisions

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | ChatGPT / GPT-6 |
| Work Slice | ARCH-035 E3a only: deterministic CLI/TUI canonical AppServerSession and embedded SDK RuntimeBuilder local host-composition parity and justified no-op/direct-delegate decisions; preserve startup reconciliation, existing Session identity/path, lazy Memory/Todo/Exploration opens, typed errors, permission/settlement/cancellation and source-compatible feature-on/off SDK. Inventory Desktop Create/Existing/unbound read-only, no Desktop migration. Excludes E3b, E4, STORE-002 F, ServerHost, providers/SQL/schema/default behavior and protected authority changes. |
| Claimed At | 2026-11-20 |
| Source Issue | #897 |
| Governance Claim PR | #995 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | I320 E0/E1/ADR-104 #936 accepted; STORE-002 E #956 Completion Commit `a28c1cccebad71eb5785d149129a640ceec3d098`; E2 #979 Completion Commit `21589346d99263c5675ad0b648df684801d2e861` with native CI #4412 8/8 and independent API/SDK review; I330 owner-first #987 merged `9f07fc6b8975939a4b54ddd40ba688fb9efa9f22` with docs CI #4455, independent review and CAS. #995 is governance-only: no E3a code/acceptance. Claim/activation require exact-head docs CI, both validators, independent Host/API/non-overlap review, single-maintainer authorization and merge-time CAS. |
| Implementation PR | #996 merged source `51b6e548e26e98444459ce93340149aa7bfc4578`; #998 merged source `ce6c56d2290d11c058ec33b9876d546ac9dce056`; #1010 merged source `d1b565e75634887ad5af7f332784bc92a0bba406`; #1029 merged `3393ca2994a63613d81906743ec87a5e0cab09aa`; #1035 merged `1158b61b` Memory first-query evidence; #1057 merged `801e70df` default-host/interactive evidence; #1061 merged `1febce83` SDK permission evidence; #1082 merged `7503314e` CLI actor permission/rebind evidence; #1381 SDK integration and #1452 Todo timing (see acceptance record below) |
| Last Updated | 2026-12-22 |
| Handoff / Release Condition | I334 E3a Complete / Closed under #995. CLI/TUI and embedded SDK acceptance ends at `41b8d25f` (#1452). Parent #897 remains Open / Blocked / Released. E3b Desktop and E4 require separate claims. STORE-002 F and ServerHost remain separately gated. |

## Published Baseline

### Accepted prerequisites and source truth

- I320 E0/E1 architecture inventory and accepted placement-only ADR-104 (#936): CLI/TUI creates `AppServerSession::new` then `actor.set_persistence`; Desktop/embedders use `RuntimeBuilder`; `talos-tui` is only presentation. Do not fake a single existing Host runtime constructor.
- STORE-002 E #956 accepted opt-in `LocalStorageProfile`; E2 #979 accepted additive `#[cfg(feature = "local-storage")]` `RuntimeBuilder::durable_session_from_custom_local_profile` calling existing `custom_session_manager().create_or_open_session` and `durable_session`, preserving old unbound/default SDK API.
- `SessionManager::new` performs default startup reconciliation that `with_dir` does not; CLI session selection and `AppServerSession::set_persistence` remain authoritative. CLI `maybe_set_memory_provider` opens only on first query if DB exists and caches; Todo prompt callback opens on demand. No eager optional DB.
- Desktop `DurableOpenMode::Create` vs `Existing` (open-or-create vs open-existing), transcript restore, hooks, session Todo and unbound mode cannot be replaced by the E2 custom-profile path without a separate exact-parity proof.
- Concurrent claimed/Review/Blocked owners remain unaffected: independent I332 Bedrock, I333 Search T4; I318 TUI-054 native keyboard, I302 Windows native lifetime, I277 Desktop device acceptance, session recovery emergency and Provider/Search owners retain their own scopes. STORE-002 F remains open/unclaimed; ServerHost #361 blocked. E2 I330 is Complete/Closed, not an E3a implementation.

### Selected bounded Work Slice

1. Refresh exact current CLI, TUI-renderer, embedded SDK and Desktop construction paths on the E3a implementation base; publish a host-by-host `retain/no-op`, `delegate` or `separately gated` decision with source references and before/after observables. A no-op disposition is valid where the existing Host already delegates to the same concrete domain store and any migration would alter authority.
2. Add deterministic runtime and CLI integration fixtures proving local Session identity/path, default-versus-custom startup index reconciliation, legacy unbound and explicit durable builder compatibility, storage error/no-create behavior, permission/cancellation/settlement ordering, Memory first-query laziness and Todo callback timing against unchanged current CLI actor authority. Use accepted domain constructors; do not introduce a fake second Host Session/Agent engine.
3. Where source-grounded equivalence supports it, allow only additive, explicit opt-in selection/conformance at the runtime-facing composition boundary; do not make E2 custom manager the default CLI manager or treat its `with_dir` behavior as equivalent to `new()`. An already equivalent CLI call site may be retained unchanged with an executable regression proof.
4. Exercise supported external SDK source-compatibility fixture with both feature-off legacy builder and feature-on opt-in path. Inventory Desktop Create/Existing/unbound and restore semantics, but defer Desktop source migration and all device/native acceptance to independently governed E3b.
5. Record any observed gaps honestly as E3b or E4 residuals; the E3a closeout cannot mark full E3, E4, parent #897, #670 F or ServerHost complete.

### Explicit Non-Goals

- No mass CLI/TUI/Desktop/SDK rewrite, TUI persistence factory, ServerHost/protocol, remote providers, SQL/schema/TLOG/JSONL/FTS5/index migration, new storage capability taxonomy, generic CRUD/ORM, compiled SQLite-free binary.
- No default or permission/sandbox/approval/lock/lease/recovery/actor policy change, hidden eager Memory/Todo/Exploration open, cross-resource ACID claim or change to protected Session custody/settlement behavior.
- E3b Desktop call-site migration and broader cross-host native parity; E4 final equivalence/cancellation/privacy/recovery matrix and #897 closure; STORE-002 F crash/fault parity.

### Acceptance And Validation Plan

- Source-grounded matrix names each CLI/TUI/SDK/Desktop constructor, default profile, storage root, error identity, OpenMode and preserved actor/permission owner, plus exact no-op/migrate decisions.
- Focused deterministic tests demonstrate default vs custom startup behavior, same Session ID/TLOG/index binding for selected and direct path, typed invalid ID without directory creation, no eager Memory/Todo/Exploration, and unchanged CLI actor ordering/receipt/interrupt semantics.
- External SDK fixture compiles with `RuntimeBuilder::new()`, `durable_session(DurableSession)` and unbound mode without local-storage; explicit opt-in feature path compiles and runs separately; no public breaking signature.
- Required local stage: `cargo fmt --all -- --check`, `cargo check --workspace --locked`, `cargo clippy --workspace --locked -- -D warnings`, `cargo test --workspace --locked`, `cargo check/test -p talos-runtime --features local-storage --locked`, focused CLI tests/external SDK fixtures, `scripts/validate_project_governance.sh .`, `scripts/validate_collaboration_claims.sh .`, exact-head macOS/Windows CI and applicable independent public API/host integration review.
- No completion without pre-existing implementation/evidence commit SHA and later owner-first status closeout. Final merge CAS must check exact head, no overlapping claim, native CI and review. Parent #897 remains Open after E3a.

### Risk, Rollback And Handoff

- Risk: invalidly substituting E2's custom `with_dir` for CLI default reconciliation or Desktop Existing/open-only; eagerly opening lazy stores; changing Session ownership/cancellation/permission; expanding scope into another active owner.
- Rollback: remove E3a additive opt-in/tests while retaining accepted E2 and all original Host constructors. Any semantic change needs a different reviewed claim.
- Handoff: do not start E3a implementation until this iteration's finalized atomic claim+activation is independently reviewed, passes docs CI/both validators and is merged to main.

## Actual Activation And Execution

The atomic E3a Claim [#995](https://github.com/wjhuang88/talos/pull/995) **merged** to main as `08f2a41c5f83ad7a87e310370df83d140c39e889` on 2026-11-20, activating the bounded I334 work slice; the original proposed-status wording above is historical, not current activation status.

- [#996](https://github.com/wjhuang88/talos/pull/996): accepted **partial E3a** CLI actor/Todo lazy-registration and SDK public integration fixtures; main source `51b6e548e26e98444459ce93340149aa7bfc4578`. Native CI #4496 had 8/8 applicable jobs successful and independent read-only code review. This preserves production CLI/Session actor constructor, permission and cancellation ownership.
- [#998](https://github.com/wjhuang88/talos/pull/998): accepted **partial E3a** independent Cargo-root SDK fixture with explicit `local-storage` and one direct Talos dependency, authentic Cargo v4 lock with optional Memory/Evolution/Exploration closure, feature-off `default`/`coding` and opt-in `local-storage` `--locked` coverage, typed invalid-ID/no-create, lazy optional stores and durable TLOG reopen. Main source **`ce6c56d2290d11c058ec33b9876d546ac9dce056`**; exact-head [CI #4561](https://github.com/wjhuang88/talos/actions/runs/45144165793) **8/8 SUCCESS**; [independent code-only APPROVE](https://github.com/wjhuang88/talos/pull/998#issuecomment-7096365502) and [single-maintainer CAS](https://github.com/wjhuang88/talos/pull/998#issuecomment-7097798160). Final source diff comprises only five SDK fixture/validator paths, no production Host/Agent/Session or CI workflow behavior.
- **Accepted startup evidence:** [#1010](https://github.com/wjhuang88/talos/pull/1010) merged `d1b565e75634887ad5af7f332784bc92a0bba406`; [CI #4641](https://github.com/wjhuang88/talos/actions/runs/45424783612) 8/8 SUCCESS, [independent APPROVE](https://github.com/wjhuang88/talos/pull/1010#issuecomment-7135994551). `i334_default_custom_startup.rs` proves isolated default vs custom index reconciliation for stale and missing rows.
- **Accepted CLI selection evidence:** [#1029](https://github.com/wjhuang88/talos/pull/1029) merged `3393ca2994a63613d81906743ec87a5e0cab09aa`; [CI #4657](https://github.com/wjhuang88/talos/actions/runs/45653152919) attempt 2 8/8 SUCCESS, [independent APPROVE](https://github.com/wjhuang88/talos/pull/1029#issuecomment-7168178118). Both selector fixtures passed on Linux, macOS and Windows. Attempt 1 Git discovery failure remains historical evidence, not a proven root-cause fix.
- **Accepted Memory first-query evidence:** [#1035](https://github.com/wjhuang88/talos/pull/1035) merged `1158b61b9ed6804d3eeb3ed1208a9645d30ade60`; exact-head [CI #4731](https://github.com/wjhuang88/talos/actions/runs/46120474576) 11/11 SUCCESS and [independent code APPROVE](https://github.com/wjhuang88/talos/pull/1035#issuecomment-7235891232). The actual cached MemoryStore is checked before independent seeding: cache empty at registration and absent-path query, existing empty file unchanged at registration, first-query schema/FTS/status checks and subsequent persisted-memory preview. No ambient HOME change, public API or storage schema change. Default-home lookup and cache reopen count are not directly measured. Permission/fencing, receipt/cancel and bounded fault evidence remain open. No E3a Completion Commit.
- **Accepted default-host/interactive evidence:** [#1057](https://github.com/wjhuang88/talos/pull/1057) merged `801e70df208ff05e282c6a60e5b64ab033b3af77`; exact-head [CI #4755](https://github.com/wjhuang88/talos/actions/runs/46164337854) 11/11 SUCCESS, [independent APPROVE](https://github.com/wjhuang88/talos/pull/1057#issuecomment-7242215438). Actual macOS/Windows logs and Linux focused tests confirm both named tests. Six isolated default startup/interactive cases cover stale/missing index repair, displayed row/UUID mapping, workspace isolation, invalid/EOF rejection and no new transcript; deliberate timeout proves normal kill/reap. Timeout/error diagnostic output after reap remains a nonblocking limitation. #4751 historical fmt failure retained (Windows Test workspace ran successfully; check/Clippy skipped).
- **Accepted SDK permission evidence:** [#1061](https://github.com/wjhuang88/talos/pull/1061) merged `1febce83571e2a18834afd855fc5fc9e6a6715fb`; exact-head [CI #4787](https://github.com/wjhuang88/talos/actions/runs/46282020376) latest attempt 12/12 SUCCESS; [independent code APPROVE](https://github.com/wjhuang88/talos/pull/1061#issuecomment-7258684734). Six loop cases compare actual legacy direct and explicit local profile RuntimeBuilder bindings under default denial, explicit denial and approve-once; exact persisted error projection, approval/execution counts, result correlation, stable ID/path and absent optional-store paths after completion. Transient opens are not instrumented. Historical #4760/#4766/#4768 and #4787 first-attempt failure retained; same-head Windows receipt test retry passed, no root-cause fix claimed; [TEST-005-A evidence](https://github.com/wjhuang88/talos/issues/1070#issuecomment-7265438010). No production or policy change.
- **Accepted CLI actor permission evidence:** [#1082](https://github.com/wjhuang88/talos/pull/1082) merged `7503314e2ba1663e5f464580bc2408de5679aa8e`; exact accepted head `2607508225deca50f59d0b84ddfb747aeaf02925`, [CI #5111](https://github.com/wjhuang88/talos/actions/runs/47118121309) 12/12 SUCCESS and [independent code APPROVE](https://github.com/wjhuang88/talos/pull/1082#issuecomment-7380369397). Actual named CLI fixture passed Windows/macOS and independent pinned Linux. Four cases preserve deny, approve-once, stale legacy rebind and typed invalidation with held responder. Counts, completion-message correlation, reopened final response, foreign transcript and lease exclusion/release checked. Not persisted tool-result correlation, full startup or human keypress. Historical #4827/#4913/#5103 failures retained; later passes on changed heads not root-cause proof. No production or authority change.
- **Accepted SDK lease regression:** [#1160](https://github.com/wjhuang88/talos/pull/1160) merged `e500fc1fbba5bcd3465e1e861ac08bed6ad5d6ca`. Reviewed head `c1495126dd6e4882d7183789cfaae52444f42db0` passed [CI #5206](https://github.com/wjhuang88/talos/actions/runs/47472252711). Both SDK bindings reject execution while the selected lease is held and persist the correlated tool call/result after release. [Technical review](https://github.com/wjhuang88/talos/pull/1160#issuecomment-7431000659) and [maintainer authorization](https://github.com/wjhuang88/talos/pull/1160#issuecomment-7431698369).
- **Accepted CLI startup and persisted approval evidence:** [#1185](https://github.com/wjhuang88/talos/pull/1185) merged `336e76da14c5a2300ff1ee9272e36961c7b1c1a1` after [CI #5214](https://github.com/wjhuang88/talos/actions/runs/47519275554) and [technical review](https://github.com/wjhuang88/talos/pull/1185#issuecomment-7440445518). Coverage includes owned history restore, production builder and Actor lease adoption, plus reopened call/result correlation in four separate CLI approval cases.
- **Accepted SDK interrupt-mode shutdown:** [#1186](https://github.com/wjhuang88/talos/pull/1186) merged `b15a15245b31b0a25aab67ca089e25e79e735713` after independent technical review and [CI #5291](https://github.com/wjhuang88/talos/actions/runs/47964745335). Both durable bindings interrupt and finalize the active turn, close admission and release the selected lease.
- **Accepted standalone SDK interrupt:** [#1208](https://github.com/wjhuang88/talos/pull/1208) merged at `878ab75579b04c4cec0124f91dcbeca481b72fe3` after [CI #5345](https://github.com/wjhuang88/talos/actions/runs/48098158633) and [Copilot review](https://github.com/wjhuang88/talos/pull/1208#pullrequestreview-6257643411). Both bindings report cancelled completion before shutdown and retain the lease until shutdown.
- **Accepted selected-turn receipts:** [#1240](https://github.com/wjhuang88/talos/pull/1240) merged as `65b24e6808e2f98ac5aa37878f2ddf6d67cfbcec` after [CI #5570](https://github.com/wjhuang88/talos/actions/runs/48829778729) (12/12) and [Copilot review](https://github.com/wjhuang88/talos/pull/1240#pullrequestreview-6302762612) on `75606a75aa08abc8ef00bdc677fec87675d307ba`. Direct durable and explicit local-profile SDK tests cover pending admission, retry identity, sibling and conflicting-target rejection, terminal cancellation, explicit resume and restart reconciliation.
- **Accepted CLI interrupt:** [#1274](https://github.com/wjhuang88/talos/pull/1274) merged `d9f8ae3d87350fe03f0faf478a962e8f2c1ad88c` after [CI #5603](https://github.com/wjhuang88/talos/actions/runs/48929985926) (12/12) and [Copilot re-review](https://github.com/wjhuang88/talos/pull/1274#pullrequestreview-6310571590) on `2695d678e9496bbb2e92ae22e3bd5a67a2f2ac41`. Selected generation/turn cancellation, persisted outcome, foreign transcript isolation and lease release accepted; not a keyboard-path test.
- **Accepted CLI receipt settlement:** [#1294](https://github.com/wjhuang88/talos/pull/1294) merged `d100ff3dabe4da933810acfd5880d2f8810833dd` after [CI #5667](https://github.com/wjhuang88/talos/actions/runs/49062659099) 12/12 and [Copilot review](https://github.com/wjhuang88/talos/pull/1294#pullrequestreview-6317369831) on `ca3e459894134bec8883061cc802091077e72f39`. Duplicate receipt identity/disposition, changed-target rejection, terminal cancellation, lease release and reopened history exclusion accepted.
- **Accepted CLI explicit resume:** [#1298](https://github.com/wjhuang88/talos/pull/1298) merged `2ba74aedfed37c90f027e8d6222fddb9b353e970` after [CI #5683](https://github.com/wjhuang88/talos/actions/runs/49085004775) 12/12 and [Copilot review](https://github.com/wjhuang88/talos/pull/1298#pullrequestreview-6318728898) on `4787e52b51e38dc7abebd134e5bd7391f083dc1a`. Fresh tracked user turn, correlated completion and exactly one persisted resume user message accepted.
- **Accepted CLI sibling receipt isolation:** [#1303](https://github.com/wjhuang88/talos/pull/1303) merged `ef804f0a9780f052b2346c3e2c4515694e8fc648` after [CI #5699 attempt 3](https://github.com/wjhuang88/talos/actions/runs/49103462198/attempts/3) 12/12 and exact-head Copilot review. Historical macOS SDK lease retention remains open in [#1305](https://github.com/wjhuang88/talos/issues/1305); maintainer accepted separate CLI evidence, not a defect fix.
- **Historical I334 residual #1305 (2026-12-13; closed by I377, see reconciliation below):** [macOS standalone SDK interrupt lease retention](https://github.com/wjhuang88/talos/issues/1305) is Open, registered as ARCH-035-A / Intake / Unclaimed, related to existing ARCH-035 E3a claim #995 without a new active claim. [CI #5699 attempt 1](https://github.com/wjhuang88/talos/actions/runs/49103462198/attempts/1) failed immediate lease reacquisition after successful shutdown; attempts 2/3 passed 12/12, not a root-cause fix. [#1303](https://github.com/wjhuang88/talos/pull/1303) merged `ef804f0a9780f052b2346c3e2c4515694e8fc648` with explicit separate CLI evidence acceptance. No new claim, production authority, assertion relaxation or Completion Commit. I334 remains Active / Review; #897 and #1305 Open pending reviewed defect disposition.
- **Accepted CLI restart receipt:** [#1306](https://github.com/wjhuang88/talos/pull/1306) merged `62a7d7cb00a1d5a5cc43fd853bce7d8ed91b4b54` after [CI #5708](https://github.com/wjhuang88/talos/actions/runs/49132113115) 12/12 and exact-head Copilot review; same Session and receipt identity, terminal cancellation, no provider entry or turn events, unchanged transcript and released lease.
- **Accepted CLI provider fault:** [#1319](https://github.com/wjhuang88/talos/pull/1319) merged `f19d5125fc15c42a24a5992dce2f10d62bb91513` after [CI #5758](https://github.com/wjhuang88/talos/actions/runs/49321191730) 12/12, Copilot re-review and [maintainer acceptance](https://github.com/wjhuang88/talos/pull/1319#issuecomment-7705123609) on `e4718d4318da64de349000299f4fccdf3f03e199`. Windows and macOS passed the named CLI fault and explicit recovery test. The standalone SDK interrupt risk remains open in #1305.
- **Historical SDK provider fault candidate (superseded by accepted #1322 below):** `i334_sdk_provider_fault_allows_explicit_recovery` runs direct durable and explicit custom local-profile bindings. Each requires one failed dispatch, a separate explicit recovery turn on the same runtime, persisted Error and Success by turn ID, one recovery prompt, unchanged foreign transcript, lease exclusion and immediate release after shutdown. This covers a provider error only. Process crashes, STORE-002 F and the standalone interrupt defect #1305 remain separate. I334 stays Active / Review.
- **Integration residual (I334 owner):** #1082 accepted source above; historical green #4973/#4994/#5034/#5056/#5064 preserved, #5103 failure distinct. Under AGENT-COLLABORATION / ADR-071, shared Board, Product Backlog, iteration index and rolling Issue-status mirror reconciliation remains I334-owned and deferred to a dedicated owner-first governance batch before E3a closeout. Mirrors may retain earlier candidate wording; Active/Review and effective #995 unchanged. No Completion Commit or gate waiver.

### Historical default-host/interactive selection plan (accepted bounded source #1057)

Use an isolated child test process with nonempty HOME directed to a temporary fixture, the actual `SessionManager::new()` constructor and `resolve_session_for_workspace` with real Clap `--resume` and `ResumeSelection::Prompt`. Run exactly one named test in each child, assert the default sessions and index paths resolve within the fixture on each platform, and never mutate the parent's environment. Seed two local sessions (one stale indexed transcript and one missing index row) and a foreign-workspace session. Verify repaired index counts and unchanged original transcript bytes.

- **Order-independent selection:** `list_workspace_sessions` returns directory enumeration order, not timestamp order. For each valid case, feed a fixed valid row number (1 or 2), capture the actual displayed row-number/UUID mapping from that same invocation (strip ANSI styling), and compare the child's reported selected UUID with the displayed row for that number. Require exactly the two expected local UUIDs, unique rows and no foreign UUID. Check the selected UUID, TLOG path, entry identity and bytes against the seeded fixture. Run the two valid indices as separate cases; do not assume the same enumeration order across children. No production sorting or selector change.
- **Bounded process harness:** replace the proposed interactive pipe exchange with per-case temporary files for stdin, stdout and stderr. Write and rewind the complete input before spawn; an empty input file exercises EOF. Redirect the child's actual standard handles to those files, so neither a full output pipe nor a blocked parent write can deadlock the harness. Use a parent-side monotonic 30-second deadline per child, poll `try_wait` with short sleeps, and maintain an ownership guard from spawn to successful reap. On deadline or post-spawn error, explicitly kill the child and wait/reap it before returning or panicking (handle the already-exited race and report cleanup errors, never claim success without confirmed reap). Capture diagnostics only after reap, with bounded reads; keep fixture files alive until handles are closed and the child is reaped. No external helpers or grandchildren are needed. Add a deliberate timeout/cleanup harness regression before relying on this mechanism; do not extend existing product deadlines.
- **Negative cases:** invalid text, out-of-range row (0 and above the two displayed rows), and EOF must fail with the actual selector error, without creating or falling back to another Session. Assert fixture Session identities, transcript bytes, file inventory and repaired index counts after every case. Child reports a distinct test result for selector errors rather than treating an arbitrary child failure as expected rejection.

No ambient HOME mutation, new production selection path, timeout weakening or permission changes. Candidate source adds `i334_default_host_interactive_selection` (six independently seeded input cases) and `i334_selector_child_timeout_reaps_process` in the existing CLI test module, without changing production code. Maintainer directed CI-based validation because local Rust tooling is unavailable; no local compilation, format or test result is claimed. Pinned fmt, locked workspace/native tests, both validators and exact-head independent review remain mandatory before source acceptance. The design review was not implementation acceptance; subsequent source acceptance is recorded above.

## Completion Evidence

Completion Commit: 41b8d25f5408f9d7166505935de935d597870bc7

See the final closeout below for scope and verification.

## Variance And Residuals

- **Historical outstanding E3a acceptance:** permission denial and identity fencing, receipt settlement, interrupt/cancellation ordering and bounded fault scenarios. No waiver from prior Agent/Session test failures.
- **Separately governed:** E3b Desktop Create/Existing/unbound source migration, E4 broad cross-host equivalence, STORE-002 F/#670 crash/fault provider conformance and ServerHost/#361. Parent [#897](https://github.com/wjhuang88/talos/issues/897) **stays OPEN** after #998; automatic closure caused by the partial fixture PR was corrected via explicit reopen.

## I334 evidence reconciliation — 2026-12-15

Current reviewed inventory baseline: `c74e40946442a1bab416aeb9acd2d0b15a43af7c`. Effective E3a claim #995 remains Claimed; I334 Active / Review; parent #897 Open. Earlier candidate/open statements above are historical where superseded below.

- [#1322](https://github.com/wjhuang88/talos/pull/1322) merged `0cf859fcec2742462d08ffeb66a6b3350983fe90`; accepted head `1bdb9bca69d11b28c7f29ddae7adc5cdae60f0aa`, [CI #5771](https://github.com/wjhuang88/talos/actions/runs/49432242586) 12/12, named Windows/macOS standalone interrupt and provider recovery tests passed, [bounded acceptance](https://github.com/wjhuang88/talos/pull/1322#issuecomment-7719804866). SDK fault candidate is now accepted bounded evidence.
- #1305 is Closed after independently governed I377: #1335 claim, #1349 implementation `7a2f79fdb59771ea8a0ba4e684e8bb6f88cd5f4f`, #1353 owner-first closeout. [CI #5817](https://github.com/wjhuang88/talos/actions/runs/49497371504) 12/12; [native evidence](https://github.com/wjhuang88/talos/issues/1305#issuecomment-7729966787) Linux 9/9, Windows/macOS 10/10. Historical attribution remains REPRODUCED BUT UNRESOLVED; controlled descriptor inheritance establishes sufficiency, not historical holder identity. I377 repair is accepted dependency evidence, not I334 Completion Commit.

| Original E3a gate | Accepted bounded evidence | Remaining disposition |
|---|---|---|
| CLI canonical actor, default/custom startup and selection | #996 #1010 #1029 #1057 #1185 | Refresh current constructor and feature graph; retain no-op |
| External SDK feature-off/on, identity and typed no-create | #998 | Revalidate locked external fixture on final integration head |
| Optional store laziness | #996 #998 #1035 | Check current Memory/Todo/Exploration paths; distinguish absent files from transient opens |
| Permission and selected identity | #1061 #1082 #1160 #1185 | Revalidate named fixtures; no policy changes |
| Cancellation, settlement and restart | #1186 #1208 #1240 #1274 #1294 #1298 #1303 #1306 | Revalidate both hosts and SDK bindings after I377 |
| Bounded provider fault and explicit recovery | #1319 #1322 | Revalidate named fixtures; not process-crash parity |
| Lease release | #1349 #1353 | Accepted separate dependency; preserve first-attempt assertions |
| Desktop Create/Existing/unbound | Existing source inventory | Refresh inventory only; E3b separately claimed |

Final gate: inspect current sources and test selection, verify exact-head locked workspace and external fixture, native named CLI/SDK tests, both validators and independent Host/API review. Explicitly resolve any remaining bounded E3a gap before assigning a pre-existing Completion Commit. No new production changes, scope transfer, gate waiver or completion in this evidence-only batch. Shared mirror reconciliation remains a separate owner-first closeout step. E3b/E4/STORE-002 F/ServerHost and parent #897 remain open.

## Final E3a integration evidence — 2026-12-22

At the #1449 checkpoint review remained open under #995. [#1381](https://github.com/wjhuang88/talos/pull/1381)
merged as `b9f9182b68abb7adf65c96a29f6c964960335bc4` (test and CI only).
[CI #6060](https://github.com/wjhuang88/talos/actions/runs/50771597206) tested
`27d6aed1c0ceac7d35a1f27e295c5297d3bd6f54` on base
`287fde6970686a4eeb80f052f7631abde9c69bc9`. All 12 jobs passed, including
both governance validators and locked workspace validation.

| Native job | Observed results |
|---|---|
| [Linux](https://github.com/wjhuang88/talos/actions/runs/50771597206/job/156677017656) | Nine named SDK passes |
| [Windows](https://github.com/wjhuang88/talos/actions/runs/50771597206/job/156677017747) | Nine SDK, ten CLI selection/actor/startup, Memory timing and Todo registration no-create |
| [macOS](https://github.com/wjhuang88/talos/actions/runs/50771597206/job/156677017648) | Same named coverage as Windows, independent SDK Cargo root and five fixture passes |

The locked external matrix in `scripts/validate_runtime_sdk_fixture.py` runs default,
coding, local-storage, bundle-discovery and managed-languages separately.
`scripts/validate_i334_sdk_acceptance.py` requires one passing line per exact name.
It covers selected receipts, permission, shutdown and standalone interruption,
explicit provider recovery, lease exclusion, both cleanup regressions and local binding.
Retain the first-attempt release requirement and the incomplete result for a live worker.
Provider recovery evidence is bounded to the tested fault, excluding process crashes.

### Owner source inspection at `f0fd1fd558a40d90edd90353f80d148c1d75c35f`

- Retain CLI selection and default reconciliation. In `crates/talos-cli/src`,
  `mode_interactive.rs:237` and `mode_inline.rs:169` bind the selected persistence
  to AppServerSession. Retain canonical TUI startup in `mode_runners.rs:295–308,402–432`.
  The default manager selects the session, its lease guards the history read, and
  `PreparedTuiRuntime::finish` (`tui_runtime_builder.rs:81–94`) constructs and binds
  the actor. The actor adopts that lease and SessionTransition attaches permission
  state and approval binding. See `i334_cli_startup_binds_history_and_actor_to_selected_lease`
  in `registry/observed_approval_tests.rs`. Keep print (`mode_print.rs:154`) and
  unbound RPC (`mode_runners.rs:217`) distinct. Moving ownership to the renderer
  or substituting a custom directory would change startup authority.
- Retain the opt-in SDK delegate in `crates/talos-runtime/src/lib.rs:1642`.
  Custom manager creation stays explicit. At line 2086 the actor receives durable
  persistence only for a bound session. Keep the legacy unbound builder available.
  Check shutdown failure reporting in `shutdown.rs:666` against #1349.
- In CLI `mode_runtime.rs:303–360`, missing Memory DB skips opening, first query
  populates the cache and Todo obtains its repository inside the prompt callback.
  The Todo test at `mode_runtime.rs:826–854` checks registration leaves no DB,
  then calls the manager directly. Callback timing is supported by source inspection
  only. Executing the installed callback remains a test gap for E3a disposition.
  Exploration opens in explicit command handlers (`exploration_cli.rs:64,111`).
  Missing files alone cannot exclude transient opens. No syscall trace is claimed.
- Inventory only for Desktop. In `crates/talos-desktop/src/runtime_host.rs:1191–1306`,
  Create opens or creates, Existing fails on absence, only the HistoryRestored
  presentation event requests up to 200 entries. RuntimeBuilder restores the full
  model history separately (`crates/talos-runtime/src/lib.rs:1757–1801,2061–2075`,
  prepare_history and read_history_snapshot). Keep unbound mode unbound. Preserve session Todo wiring.
  The E2 create-or-open helper cannot replace Existing without changing behavior.

Copilot reviewed the test patch only. Independent Host/API review must compare the
source paths above with the selected tests, including permission, cancellation,
restart, optional-store timing and SDK compatibility. Resolve any gaps before
recording implementation completion and synchronizing the owner and mirrors.
E3b and E4 require separate claims. Keep #897 open. No Desktop extraction here.

## I334 E3a closeout — 2026-12-22

I334 E3a Complete / Closed under #995. CLI/TUI and embedded SDK acceptance ends at `41b8d25f` (#1452). Parent #897 remains Open / Blocked / Released. E3b Desktop and E4 require separate claims. STORE-002 F and ServerHost remain separately gated.

This decision supersedes earlier partial and pending assessments. Retain existing
host composition under ADR-104. CLI/TUI selection and lease adoption, SDK binding
and history semantics, permission fencing, cancellation, restart receipts and
bounded provider recovery are covered by the evidence above. I377 supplies the
lease-release prerequisite. No process-crash guarantee or production API change.

[Host review and evidence](https://github.com/wjhuang88/talos/pull/1449) clarified
canonical TUI startup and SDK history. The maintainer [confirmed the CLI log evidence](https://github.com/wjhuang88/talos/pull/1449#issuecomment-7919646757).
[#1452](https://github.com/wjhuang88/talos/pull/1452) addressed the remaining Todo
timing gap with an offline first prompt through Agent.run and a database check
before direct repository access. Copilot reviewed that test separately.
[CI #6079](https://github.com/wjhuang88/talos/actions/runs/50939413442) passed 12/12
on `b2766d138c5dcd3858b61cb79124fd8e95396293`. Both
[Windows](https://github.com/wjhuang88/talos/actions/runs/50939413442/job/157253556139)
and [macOS](https://github.com/wjhuang88/talos/actions/runs/50939413442/job/157253556101)
passed ten CLI actor/selection/startup tests, nine named SDK checks and
`e3a_cli_todo_registration_preserves_callback_time_local_open`.
