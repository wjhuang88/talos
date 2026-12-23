# ARCH-035: Behavior-Preserving Domain Persistence And Host Composition Decoupling

| Field | Value |
|---|---|
| Story ID | ARCH-035 |
| Source Issue | [#897](https://github.com/wjhuang88/talos/issues/897) |
| Status | Complete / Closed — I409 E4 |
| Priority | P1 — blocking architectural prerequisite for SERVER-001 / SERVER-001-C implementation |
| Type | Architecture / Runtime Composition / Equivalence Migration |
| Selected Iteration | [I409](../../iterations/I409-arch-035-e4-cross-host-acceptance.md) — cross-host acceptance |
| Parent / consumer | [SERVER-001](SERVER-001-serve-connect-protocol-adapters.md) / #142; [SERVER-001-C](SERVER-001-C-standalone-server-host-composition.md) / #361 |
| Depends On | [STORE-002](STORE-002-storage-capability-contracts.md) / #670: accepted capability/domain seam; RUNTIME-001 SDK compatibility |
| Coordinates | SESSION-009 / #46; SESSION-011 / #612; DATA-002 / #141; SERVER-002 / #360 |
| Long-task planning | [SERVER-MVP-001](../../tasks/2026-11-10-server-mvp-storage-decoupled.md) proposed in draft PR #896 |
| E1 review artifact | [ADR-104](../../decisions/104-host-composition-ownership-boundary.md) — Accepted **placement/ownership only** via #936; [E1 proposal](../../proposals/arch-035-host-composition-boundary.md) remains historical evidence |
| E0 audit artifact | [Code-truth and regression inventory](../../reference/ARCH-035-I320-E0-CODE-TRUTH-2026-11-10.md) — published/accepted as documentary inventory via #906; runtime regression tests not rerun |

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | ARCH-035 E4 only. Cross-host conformance tests, dependency audit, public contract documentation and acceptance evidence for #897. |
| Claimed At | 2026-12-22 |
| Source Issue | #897 |
| Governance Claim PR | #1466 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | #1466 activated E4 at `a4e9ac0d`. Maintainer decisions and exact-head evidence are recorded in #1467, #1471 and #1474. |
| Implementation PR | #1467 grant lifetime, #1471 integrated replay, #1474 dependency and storage checks |
| Last Updated | 2026-12-23 |
| Handoff / Release Condition | E4 delivered. Synchronize #897 after merge. Separate decisions remain required for Server and Desktop extraction. |

## I409 E4 acceptance — 2026-12-23

Completion Commit: dd6813099600c525086cf223555e174a80cd5d43

The [final matrix](../../iterations/I409-arch-035-e4-cross-host-acceptance.md#final-acceptance-matrix-for-897--2026-12-23) maps all eleven Issue gates to evidence and limitations. CI #6133 passed after a same-head macOS retry. Earlier partial handoffs are historical.

I409 E4 and ARCH-035 Complete / Closed at `dd681309` (#1474). No dependent activation or Desktop extraction. The [I409 plan](../../iterations/I409-arch-035-e4-cross-host-acceptance.md) governs final verification. STORE-002 A–F closed under #1207. Historical references to pending #670 work are superseded. I408 closed #1463. No production migration, Server activation or Desktop split.

## I407 Desktop acceptance — 2026-12-22

I407 E3b Complete / Closed under #1456 at `4de38c6a`. At E3b handoff #897 was released for a separate E4 claim. No Desktop extraction.

I407 Completion Commit: 4de38c6ac9b059f78394716db1f3193d76489952

Retain Desktop RuntimeBuilder composition under ADR-104. The linked I407 record covers Create, Existing, unbound, display history, task-scoped hooks and Todo, failure and shutdown. #1462 closes the test gaps. CI #6100 passed 12/12. STORE-002 F and ServerHost remain separate. Earlier handoffs below are historical.

The [I334 record](../../iterations/I334-arch-035-e3a-cli-sdk-host-parity.md) retains prior #995 authorization and implementation evidence.

## Requirement and value

Talos has several host/product surfaces (CLI/TUI, Desktop, embedded SDK, planned Server) but still exposes concrete storage construction through product and domain implementation paths. A Server-specific `StorageProvider` would introduce a second architecture; moving SQLite construction into `talos-tui` would confuse rendering with application composition.

**Required outcome:** Existing products and a future `talos-server` consume the **same authoritative Session/Agent/permission/domain contracts**, while host composition chooses a concrete local implementation. The initial migration is **behaviorally equivalent**: the original local SQLite + TLOG/JSONL/FTS5 implementation remains the only production storage implementation and its external behavior remains unchanged. New database adapters and Server runtime functionality are **subsequent, separately claimed** changes.

This is a cross-host architecture integration Story, not a new storage engine and not the parent of #670.

## Existing-code baseline to characterize, not silently change

- `talos-session::SessionStore` is a path/file-format trait for TLOG/JSONL, not an independent relational backend contract.
- `SessionManager` currently composes local directory, SQLite index, TLOG/JSONL. `talos-session` itself depends on `rusqlite`.
- `talos-runtime` depends directly on `talos-session`, provides `RuntimeBuilder`/`RuntimeHandle` and optional shared composition.
- `talos-cli` is a product composition root; `talos-tui` is a renderer, not a DB factory.
- TLOG settlement, pending-submission custody, generation fencing, privacy and recovery are domain/runtime authorities, not database choice or transport-specific rules.

These are starting observations to verify again on the exact implementation base.

## Hard design invariants

1. **Equivalent transformation precedes extension.** Move dependency/constructor selection and extract small forwarding seams without changing any observable existing behavior. Any behavior change needs a separate Owner and review.
2. **Domain contracts are owned by their domains**; `talos-core` stays minimal. No generic CRUD, mega-Storage trait, SQL dialect, file path or transaction handle in shared domain or public host APIs.
3. **#670 owns storage capability taxonomy/contracts and implementation adaptation:** Log, Relational, Object, Lexical Search, Vector Search, Embedding, Rerank; semantic retrieval is composition. No duplicate capability trait, domain port or local adapter invented by this Story. Consume the already accepted #670 seams and evidence.
4. **ARCH-035 owns host integration:** where concrete defaults are selected, supported builder/SDK injection and compatibility, existing CLI/TUI/Desktop composition migration, and cross-host conformance. Reuse #670 work directly; if it already covers a specific path, record it as satisfied instead of rewriting.
5. **One runtime authority:** the host selects local capabilities; `talos-runtime` and domain libraries keep Agent/Session/permission/settlement/recovery semantics. No server-private session manager, actor or event bus.
6. **Physical dependency decoupling is a separate question:** source-level trait injection does not remove the compiled `talos-runtime -> talos-session -> rusqlite` chain. This requirement does not claim an SQLite-free binary.
7. **No false cross-resource atomicity:** SQLite index/journal and TLOG filesystem operations retain their current order, crash behavior and reconciliation. The port specifies observed semantics, not a fictional cross-file ACID transaction.

## Equivalent transformation plan / required evidence

| Gate | Deliverable | Evidence / completion condition |
|---|---|---|
| E0 | Inventory actual storage construction, imports, runtime/session/permission and host ownership paths; record accepted baselines | Source-path dependency matrix + regression/failure/restart characterization; no implementation |
| E1 | ADR for placement and scope of host-facing composition boundary; map accepted #670 contracts and default local profile | Reviewed decision, no-duplication matrix, public API/source-compatibility plan |
| E2 | Introduce minimal host-facing injection/selection by **direct delegation** to existing local constructors; preserve source-compatible RuntimeBuilder/CLI entrypoints | Old and new paths share one concrete implementation; no storage format/schema/SQL/transaction/FS behavior changes |
| E3 | Converge actually supported CLI/TUI/embedded SDK/eligible Desktop host paths on equivalent composition, without dragging renderer into storage logic | Deterministic multi-host conformance including error/permission/ID/order/cancellation and default config parity |
| E4 | Finalize equivalence audit, public API docs, independent review, exact-head CI and owner-first governance closeout | Existing implementation commit SHA, no unresolved equivalence failures; Server prerequisite acceptance recorded |

The E0/E1 architecture slice may be separately accepted while #670 implementation progresses, but **E2/E3 must not reimplement or pre-empt a claimed #670 seam**. No X-series/new-server-backend implementation starts merely because E0/E1 exists.

## Acceptance criteria

- [x] Source-path matrix states what is core/domain semantics, what is capability contract, what is local implementation, and what is host composition.
- [x] Accepted ADR defines API/trait placement and keeps `talos-core` lightweight.
- [x] Full #670 capability contract coverage is consumed via its owner; no second storage provider hierarchy or duplicated local implementation.
- [x] Existing CLI/TUI and supported embedded SDK behavior is unchanged; eligible Desktop integrations are characterized and migrated only within their existing authority/compatibility limits.
- [x] `RuntimeBuilder::durable_session` remains source compatible or an independently reviewed migration is recorded; injected profiles use the same domain execution path.
- [x] No storage-specific code moves into `talos-tui`, no independent `talos-server` persistence/Agent/Session engine.
- [x] Existing SQLite schema/SQL/FTS5 ranking, TLOG/JSONL format/paths, migration, transaction and recovery ordering are unchanged.
- [x] Idempotent submission, terminal settlement, lost-ack, generation fencing, Session ownership and permissions are not weakened or converted to generic CRUD.
- [x] Error, cancellation, privacy/redaction, unsupported capability, concurrency and restart behaviors have explicit before/after tests.
- [x] Current local adapter remains default and requires no external DB; no unproven SQLite-free compiled dependency closure claim.
- [x] Code/review/CI tests pass at an exact commit head, and Completion Commit references an already-existing implementation SHA; owner/Board/Issues synchronized.

## Explicit exclusions

No PostgreSQL/MySQL/Zvec/S3 implementation, no new server binary or protocol endpoint, no AG-UI/ACP/A2A integration, no distributed DB/active-active, no independent persistent task runtime, no generic ORM, no full domain rewrite or relocation of every trait into `talos-core`.

## Server dependency / completion rule

**ARCH-035 is a hard pre-implementation prerequisite** for the SERVER-001 / SERVER-001-C `talos-server` production runtime composition and for the Server MVP functional integration. Related architecture research/ADR and isolated non-production experiments may continue without this prerequisite being Complete, but a Server feature/implementation PR must not pretend the required boundary already exists.

SERVER-002 / #360's future remote persistence implementation must also consume the same domain contract rather than inventing parallel Session truth; it remains a distinct unclaimed requirement.

Record acceptance on this Story with exact evidence and update #142/#361/#360 before dependent implementation activation. **Intake registration alone does not authorize code, claim ownership or satisfy the prerequisite.**

## Required reads / next governing action

- `docs/sop/AGENT-COLLABORATION.md`, `docs/sop/LONG-RUNNING-TASK.md`, `docs/sop/START-ITERATION.md`
- `docs/backlog/active/STORE-002-storage-capability-contracts.md`
- `docs/backlog/active/SERVER-001-serve-connect-protocol-adapters.md`
- `docs/backlog/active/SERVER-001-C-standalone-server-host-composition.md`
- `docs/reference/RUNTIME-SDK-CONTRACT.md`
- `crates/talos-runtime/src/lib.rs`, `crates/talos-session/src/store.rs`, `crates/talos-session/src/manager.rs`

## E1 contract-dependency reconciliation — 2026-11-13 (review candidate only)

This is a continuation of the **existing effective I320 E0/E1 documentation claim #905**, not an E2/E3 implementation claim or a new architecture decision. It preserves the Story's **Review / Claimed** status and leaves all acceptance checkboxes unclosed.

- STORE-002 / #670 I321 A/B capability *metadata* foundation is accepted via implementation PR #909 (`a9914b7a62b0873027997c69d9966d17f3fd48ba`). The metadata registry is **not** evidence of a bound operational backend.
- I322 C domain-owned contracts and existing-store direct forwarding are accepted via implementation PR #912 (**`3df409ef9ed707756350f2c7d4b2c8819f157222`**), with bounded closeout PR #930 merged (`a07b466d5aa2a03fb841cdcb918cd4968c778942`). These contracts are available for architecture review but have **not** rewired current production host constructors.
- I325 D *claim/activation*, not D implementation, became effective on governance PR #932 merge (`e49ccde70556403a9d7b66551565e2b6c81ad32d`). D owns proof of local operational delegation; #670 E owns local default composition; F owns broad storage equivalence. ARCH-035 must not absorb those slices.
- **Historical 2026-11-13 pre-ADR-104 dependency-reconciliation checkpoint:** the [E1 proposal](../../proposals/arch-035-host-composition-boundary.md) carried a contract-aware no-duplication review matrix and explicit acceptance conditions. **At that earlier point**, no ADR had yet been allocated and the proposal was non-binding. **Subsequently ADR-104 was allocated in #936**; even if its placement-only rule is accepted on reviewed merge, no concrete public runtime injection signature, production change or E2/E3 implementation is accepted.

**Next ARCH-035 gate:** independently review E1 ownership/API placement against I322 C and the eventual accepted I325 D / STORE-002 E host-facing composition, then record a defensible accepted decision or no-op integration disposition. E2/E3 require their own effective claim after usable accepted upstream integration evidence. No `talos-server` behavior or SQLite-free binary is implied by this checkpoint.

## E1 ownership decision candidate — 2026-11-13 (historical, before accepted #936 merge)

[ADR-104](../../decisions/104-host-composition-ownership-boundary.md) is proposed under the **existing effective I320 E0/E1 claim #905** to give the reviewed host-vs-domain placement an explicit authoritative ADR. This is **not yet Accepted** and does not alter the existing E1 proposed status or authorize E2/E3. It adds no public RuntimeBuilder signature, new provider, altered local default, production change or Completion Commit. The prior E0 inventory and E1 [proposal](../../proposals/arch-035-host-composition-boundary.md) remain evidence, not a substitute for exact-head independent ADR review, docs CI and guarded merge. Upstream D implementation and E/F acceptance remain separately owned by #670; the Story stays **Open / Review**.

### E1 decision acceptance gate — PR #936 (historical pre-merge checkpoint)

ADR-104's **host/domain ownership and composition-layer placement only** may be accepted on reviewed #936 merge after independent technical no-blocker review of the final head, exact-head documentation CI, both governance validators, single-maintainer authorization and merge-time CAS. The prior Copilot [initial review](https://github.com/wjhuang88/talos/pull/936#issuecomment-6843456241) found the placement decision supportable but requested correction of the 2026-11-13 historical E1 proposal sentence; this was corrected in the candidate and must be revalidated. The proposed ADR says **no shared callable runtime factory already exists**, no accepted public builder signature, no completed D/E provider binding or conformance results. Even if ADR-104 is accepted, this ARCH-035 owner remains **Review / Claimed**, E2/E3 stay **blocked/unclaimed**, and #897 stays **Open**; no Completion Commit for #897 is asserted.

## I320 E0/E1 bounded closeout — 2026-11-13 (parent #897 NOT complete)

**Delivery accepted: E0 source-truth inventory and E1 host/domain ownership placement only.** The previously existing evidence is:

- I320 governance/activation [#905](https://github.com/wjhuang88/talos/pull/905) merged `b211e590f6b1180af0679be8b1b03d77b0a19615`; bounded E0 inventory and non-binding E1 proposal [#906](https://github.com/wjhuang88/talos/pull/906) merged `70c0f7cd28d092cbd6ac0d310918fb97410b0cc4`.
- Accepted STORE-002 C trait boundary reviewed in E1 update [#934](https://github.com/wjhuang88/talos/pull/934) merged `d92aabaad4570d799c6e04d75c87abbb36a2b004`; no duplicate storage capability/provider or implementation.
- **ADR-104 placement-only acceptance** [#936](https://github.com/wjhuang88/talos/pull/936) merged **`07c99a8c2aeff615caeb62d38318cc2ca3c7bb3b`**. Its exact review head `3fd1b7176901832717b692202512dadb7364391f` has [CI #4173](https://github.com/wjhuang88/talos/actions/runs/43365335816) overall success, **reduced documentation validation** and both project/collaboration validators with 0 warnings. Its independent [read-only technical review](https://github.com/wjhuang88/talos/pull/936#issuecomment-6843928194) found no blockers; [single-maintainer authorization and CAS](https://github.com/wjhuang88/talos/pull/936#issuecomment-6852726331) recorded scope, lack of separate human reviewer and exact-head merge gate.
- A separate **remote Issue/owner reconciliation job failed** on that head because new *unrelated* SEARCH-001-D3 Issue #937 was missing from the global matrix; it is NOT counted as passed. #937's canonical registration and remote reconciliation subsequently merged through separately owned [#938](https://github.com/wjhuang88/talos/pull/938) as `8e32fcadb5698e8a5cf35affd0a064ba8d02daf4`, with that PR's exact-head remote owner job passing. This historical unrelated failure is preserved, not converted to a green check on #936.
- **I320 documentation slice Completion Commit: `07c99a8c2aeff615caeb62d38318cc2ca3c7bb3b`** (pre-existing merged evidence for architecture decisions, *not a production implementation or #897 Completion Commit*).

**Residual and next gate:** #670 I325 D [#935](https://github.com/wjhuang88/talos/pull/935) remains independently owned/open at this checkpoint despite an exact-head CI result; #670 E default local composition and F behavior parity are not delivered. No runtime host factory, new `RuntimeBuilder` injection signature, SQLite-free binary or E2/E3/E4 regression result was shipped. **No production E2/E3 work may start** until accepted usable STORE-002 integration evidence, new effective bounded ARCH-035 claim, SDK compatibility review and native before/after baseline. Keep #897 Open / Blocked, #142/#361 ServerHost production blocked; the completed I320 documentation claimant is explicitly **Released**.

## I330 E2 atomic claim+activation proposal — 2026-11-18

- **Owner-first selection:** [I330](../../iterations/I330-arch-035-e2-host-storage-selection.md) proposes only ARCH-035 **E2**. [Governance draft #975](https://github.com/wjhuang88/talos/pull/975) contains the same-branch `Claim State: Claimed` + `Active / Claimed` proposal with complete Work Slice, claimant and actual PR number; **no ownership or activation is effective until its authorized target-branch merge**. The claim PR carries no implementation code, tests, Cargo/API changes or new SQL.
- **Upstream acceptance**: STORE-002 C/D accepted; E feature-gated `LocalStorageProfile` accepted via #956 implementation Completion Commit `a28c1cccebad71eb5785d149129a640ceec3d098`, I328 owner-first closure #972 `bc4a37eeafff5e0e172764e861fac6cb6341fd86`. Parent STORE-002 #670 remains Open for unclaimed F broader recovery/conformance. ADR-104 #936 is placement only; no E2 injection method has been approved.
- **Historical claimant:** I320 E0/E1 governance #905 authorized documentary E0/E1 only; I320 docs and [ADR-104](../../decisions/104-host-composition-ownership-boundary.md) accepted via #906/#934/#936, then the old claim **Released** on 2026-11-13 and documented in #945. This prior `Claim State: Released` is historical, **not** a second current effective claim or an E2 implementation authorization.
- **Source-grounded non-overlap inventory:** CLI `AppServerSession::set_persistence`, `SessionManager::new` startup reconciliation vs `with_dir`, lazy cached Memory first query, Todo provider closure; Desktop/SDK optional `RuntimeBuilder::durable_session(DurableSession)` and in-memory unbound mode. E2 requires **one real opt-in functional Host selection/delegation** and targeted API+negative-path fixtures, without rewiring production defaults or migrating all Hosts. E3 multi-host migration and E4 overall equivalence remain separate, as do STORE-002 F and ServerHost. Concurrent SEARCH/TUI/Session/Provider/Git owners keep existing claims and protected source boundaries.
- **Historical claim gate now satisfied:** #975 merged as `799e3c35e6a5f9b2adb8ce2346762b148be940c0` after exact-head docs CI #4377, independent scope review and guarded CAS. E2 is effective for **only** the approved bounded implementation; it does not accept the new #979 public method. E3/E4, F and ServerHost stay separately gated; #897 and #670 OPEN.

## I330 E2 implementation review checkpoint — 2026-11-18 (#979)

- **Effective E2 claim:** governance #975 merged `799e3c35e6a5f9b2adb8ce2346762b148be940c0`; source owner and I330 claim `@wjhuang88`, E2 only. [Implementation #979](https://github.com/wjhuang88/talos/pull/979) is **Review / Claimed**, not accepted, with no Completion Commit or Host migration.
- **Implementation scope:** additive `#[cfg(feature = "local-storage")]` `RuntimeBuilder::durable_session_from_custom_local_profile(&LocalStorageProfile, &str) -> Result<RuntimeBuilder, SessionError>`, calls accepted `profile.custom_session_manager().create_or_open_session(external_id)` and existing `durable_session`. Unbound in-memory/old builder API remain intact; no default SessionManager reconciliation, optional DB eager opening, CLI/TUI/Desktop/SDK/ServerHost call-site rewire, new SQL or storage engine.
- **First native [CI #4383](https://github.com/wjhuang88/talos/actions/runs/44253925717) FAILED** on macOS explicit `local-storage` feature regression: new test incorrectly expected UUID TLOG under `sessions/` rather than the existing `sessions/durable/` subtree. This is a **test oracle error**, confirmed by `talos-session::durable::create_or_open`, while `durable-bindings.sqlite` remains at `sessions/`. The other seven native jobs succeeded. Source-only test fix was pushed on #979; first failure is retained and no CI green claim is made for its newer head.
- **Next gates:** exact-head macOS/Windows locked fmt/check/Clippy/tests and explicit feature tests, both governance validators and independent technical review of public builder API, source-compatible SDK and error/no-create semantics, plus owner/no-overlap merge-time CAS. E2 is not Complete. E3/E4, #670 F, ServerHost and entire #897 remain separately open.

## I330 E2 owner-first bounded completion — 2026-11-19 (parent #897 remains OPEN)

- **Completion Commit: `21589346d99263c5675ad0b648df684801d2e861`** — the actual pre-existing implementation merge of [PR #979](https://github.com/wjhuang88/talos/pull/979) on main, preceding this documentary closeout. Governance claim #975 `799e3c35` was the authorization, **not** an implementation completion commit.
- **Exact-head evidence:** final implementation HEAD `99d6ecf303a6ebb0d54f700de6613f857360ccc3` passed [native CI #4412](https://github.com/wjhuang88/talos/actions/runs/44457476055) **SUCCESS 8/8**. macOS locked release preflight, fmt/check/Clippy/workspace test and feature-on `talos-runtime --features local-storage`, Windows workspace/Rust and Desktop, Linux Desktop, installer and remote owner checks all passed. Project governance validator **0 warnings**, collaboration claim validator **PASSED with one unrelated SEARCH-001-D3 unclaimed intake warning**; the warning remains independently owned. Earlier [CI #4383](https://github.com/wjhuang88/talos/actions/runs/44253925717) FAILED one new mislocated TLOG assertion (95/96 passed); narrowed test-only repair led to old-head CI #4402 success 8/8 and final #4412 success, not a rewritten historical result.
- **Independent/authorization:** read-only [Copilot APPROVE on the final exact head](https://github.com/wjhuang88/talos/pull/979#issuecomment-6999596024) confirmed source-compatible opt-in API, with_dir vs new() startup distinction, typed invalid-ID/no-create and unchanged Session TLOG path, optional-store laziness and current SDK behavior. [Final single-maintainer authorization + CAS](https://github.com/wjhuang88/talos/pull/979#issuecomment-7002828221) recorded no overlapping E2 owner, mergeable branch, full validation, and unrelated Provider/Azure main movement per ADR-071. No separate human approval is claimed.
- **Accepted E2 only:** feature-gated `RuntimeBuilder::durable_session_from_custom_local_profile` delegates to accepted STORE-002 E `LocalStorageProfile::custom_session_manager().create_or_open_session` and unchanged `durable_session`. Tests compare Session ID/path with the direct constructor, validate the `sessions/durable/` transcript and `durable-bindings.sqlite` index, absence of eager Memory/Exploration/Todo DBs, typed invalid identity without creating root directories, and legacy unbound/bound API. Existing CLI/TUI/Desktop/SDK production callers, Session reconciliation, permissions, cancellation, SQL/schema, format and defaults remain unchanged; there is no SQLite-free binary or completed global Host equivalence claim.
- **Residual and release:** bounded I330 E2 is **Complete / Closed** and this parent's former E2 claim is **Released**. The parent ARCH-035 / #897 remains **Open / Blocked / Released** until separately authorized E3 product-host composition and E4 equivalence evidence and acceptance. STORE-002 F remains independently unclaimed under #670; ServerHost #361 cannot treat E2 as full architecture acceptance.

## I334 E3a effective claim and accepted partial source — 2026-11-23

- **Effective on main:** atomic E3a claim [#995](https://github.com/wjhuang88/talos/pull/995) merged `08f2a41c5f83ad7a87e310370df83d140c39e889`; historical proposal below is superseded for effective status.
- **Accepted bounded source:** [#996](https://github.com/wjhuang88/talos/pull/996) `51b6e548e26e98444459ce93340149aa7bfc4578` covers CLI/SDK positive conformance, and [#998](https://github.com/wjhuang88/talos/pull/998) `ce6c56d2290d11c058ec33b9876d546ac9dce056` covers independently locked SDK default/coding/local-storage external fixture. #998 [CI #4561](https://github.com/wjhuang88/talos/actions/runs/45144165793) 8/8 and independent review APPROVE; only partial E3a evidence, not completion.
- **Accepted startup evidence:** [#1010](https://github.com/wjhuang88/talos/pull/1010) merged `d1b565e75634887ad5af7f332784bc92a0bba406`; [CI #4641](https://github.com/wjhuang88/talos/actions/runs/45424783612) 8/8 SUCCESS, [independent APPROVE](https://github.com/wjhuang88/talos/pull/1010#issuecomment-7135994551). Real default-vs-custom stale/missing index reconciliation; no product behavior change.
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
- **Parent scope:** ARCH-035 [#897](https://github.com/wjhuang88/talos/issues/897) is **OPEN** (premature automatic closure from #998 corrected). STORE-002 [#670](https://github.com/wjhuang88/talos/issues/670) is OPEN for F. E3b, E4 and ServerHost remain separately governed.

## I334 E3a atomic claim and activation proposal — 2026-11-20 (ineffective until #995 merge)

- **Accepted prior boundary:** I330 E2 owner-first [#987](https://github.com/wjhuang88/talos/pull/987) merged `9f07fc6b8975939a4b54ddd40ba688fb9efa9f22`; underlying [#979](https://github.com/wjhuang88/talos/pull/979) E2 Completion Commit `21589346d99263c5675ad0b648df684801d2e861`. Historical I330 claim is Closed and must not be reopened.
- **Separate proposed claim:** [I334](../../iterations/I334-arch-035-e3a-cli-sdk-host-parity.md) / governance [#995](https://github.com/wjhuang88/talos/pull/995) proposes E3a only. Its `Claimed` and `Active` values are **ineffective until a reviewed and authorized main merge**. This PR does not implement E3a or approve a public API.
- **Source-backed non-overlap:** CLI `AppServerSession::new` / `set_persistence` retains Session/Agent authority; `SessionManager::new()` startup reconciliation must not be replaced with E2's custom `with_dir`. Memory lookup is query-time lazy; Todo prompt open is callback-time. Embedded `RuntimeBuilder::new` / `durable_session(DurableSession)` / unbound mode remain source-compatible. Desktop Create/Existing/unbound is inventoried but **not migrated** (E3b separately gated). E4, STORE-002 F, ServerHost and the parent #897 remain Open.
- **Next gate:** independent read-only Host/SDK and non-overlap review, exact-head docs CI, both governance validators, single-maintainer authorization and merge-time CAS, then an independent E3a implementation branch; no permission/SQL/schema/default behavior changes in this claim.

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

## I334 E3a closeout — 2026-12-22

Completion Commit: 41b8d25f5408f9d7166505935de935d597870bc7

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
