# Iteration I340: Final request authorization and bounded authentication replay

> Document status: Active (proposed; effective only on #1064 merge)
> Published plan date: 2026-11-29
> Baseline: e0074bba5c0ad3ab04700ccd4d357231264b8f35
> Planned objective: implement ADR-108 C at final HTTP inference admission using accepted B lifecycle, with one bounded replay policy and existing route compatibility.
> MVP deliverable: runnable controlled HTTP capture fixtures proving destination and revision binding, zero sends on pre-admission rejection, bounded replay and cancellation, with positive legacy wire controls.
> Baseline rule: preserve this objective; changed targets require a new iteration ID.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | ChatGPT / GPT-6.2 / PROVIDER-003-C execution session |
| Work Slice | PROVIDER-003-C / #1063: sealed inference request authorization, exact destination and lease admission, bounded auth/transport replay and cancellation; no lifecycle reimplementation or vendor acquisition/signing |
| Claimed At | 2026-11-29 |
| Source Issue | #1063 |
| Governance Claim PR | #1064 |
| Authorization Mode | Independent review |
| Authorization Evidence | Claim #1064 merged at `46e286b4f472a1cb7292ac5f987bc30f10bd7af5`; CI4765 attempt 2 passed on `21235320fb5b1e9f93bd8b36c0a9ad1d4ddb5bc6`. Sole maintainer requested single-maintainer workflow; Copilot independent review 6114935306 recommended three corrections. Corrected governance #1088 independently reviewed (Copilot 6125320531), CI4844 passed, scoped sole-maintainer decision 7301263347; merged `745a8fcdb578d695865e754fd021739147bed1ec`. No prior authorization inherited; product review pending. |
| Implementation PR | #1089 |
| Last Updated | 2026-12-01 |
| Handoff / Release Condition | Claim and correction #1088 merged; implementation active in #1089. Product changes require their own exact-head CI, protected review and CAS. |

## Published Baseline

| Story | Parent | Status At Selection | Depends On | Outcome |
|---|---|---|---|---|
| [PROVIDER-003-C](../backlog/active/PROVIDER-003-C-final-request-authorization.md) / #1063 | PROVIDER-003 / #132 | Ready for proposed activation subject to independent review | I336 / ADR-108 Accepted; I338 / #1024 Complete / Closed | Final transport authorization, bounded auth replay, deterministic HTTP and legacy controls |

Scope, exclusions, concrete route inventory, ADR gap disposition and C01–C10 acceptance matrix are in the linked owner. Reuse B APIs; no acquisition/cache reimplementation, vendor-specific login/signing changes, new production dynamic configuration, broad retry or host composition changes. All authorization/activation ineffective until main merge.

## Selection inventory and disposition

At exact base read AGENTS, collaboration/start iteration SOP, roadmap, parent #132 body/comments, parent/B owners, ADR-108, I338 final handoff, Board/backlog/index and directory listings. Parent formal sub_issues returned empty (logical links only); Issue search for PROVIDER-003-C, final request authorization, transport admission, replay found parent and distinct SEARCH/NET/runtime scopes, no C claimant. Open PR inventory #1062 Git, #1061 ARCH-035, #1059 MCP, #1049/#1048 recovery, #1047 Chat sampling (governance-only; coordinate any later code overlap, no sampling work in C). Main directory highest I339; I340 and provider003c branch search empty. #1063 newly created for C, I340 proposed next free ID. Recheck concurrent claims, latest main, index and PRs at merge CAS. Selection is parallel non-overlap explicitly delegated by maintainer; main session owns independent review.

| Iteration / gate | Disposition |
|---|---|
| I324 Active / Claimed #919 / #1062 | Retain Git 2.36 native acceptance; non-overlap. |
| I334 Active / Review #897 / #1061 | Retain CLI/SDK Session composition permission parity; C uses existing host seams, no composition migration. |
| I339 Active / Claimed #1039 / #1059 | Retain bounded hosted MCP search; no supplier admission, no C overlap. |
| I302 Review / Claimed #717 | Retain broader Windows handle residual. |
| I318 Review / Claimed #269/#872 | Retain physical TUI key/IME acceptance. |
| I277 Review / Claimed #29 | Retain deferred human/device validation. |
| I249 Planned / Unclaimed | Defer unchanged dependency-upgrade pilot. |
| I164 Paused | Preserve superseded layout target. |
| I329 T3a Complete / Closed; T3b Blocked / Unclaimed | Keep #957 external rights/region gate; SEARCH admission separate. |
| I300, I330–I333, I335–I338 | Terminal (I334 excluded); no repeat; A/B prerequisites verified. |

Board also lists independent review/active tasks (DEPENDENCY-003-A, history, UI, clipboard, Git snapshot, render performance, recovery and Desktop closeout); preserve owner-defined dispositions. ARCH-035 E3b/E4, STORE-002 F, ServerHost, permission and SEARCH admission remain separately gated. NET-001 #199 intake/unclaimed global resilience is excluded; only provider-local auth replay. No status or claim transfer. Directory/index/Board and prior I338 inventory checked; DNS prevents local exhaustive scan of every historical owner/iteration body. Main-session review/CAS must verify remaining inventory and current main; do not claim full local audit.

## Planned Validation

Pre-activation: both governance validators, whitespace, remote Issue/owner reconciliation and exact finalized head CI; independent technical/security review, separate maintainer decision and merge-time CAS. Local checkout blocked by DNS; no local validation claim. Post-activation: C01–C10 controlled real HTTP fixture matrix, per-path named test mapping and legacy static wire/host controls; pinned cargo fmt/check/clippy/test --locked, applicable native CI, protected review. Documentation and rollback per owner; no config or product edits in claim.

## Actual Activation And Execution

| Date | Type | Record |
|---|---|---|
| 2026-11-29 | Proposed atomic claim + activation | #1064, source #1063; effective ONLY on target-main merge. No implementation. |
| 2026-11-29 | Source inspection | Exact base and accepted B handoff; local DNS blocked, controlled HTTP scenarios planned only. |
| 2026-11-29 | Authorization | Main-session independent review and C-specific separate maintainer exact-head decision required; #1021/#1025/#1034/#1060 authorization not inherited. |

## Review reconciliation and acceptance clarification (2026-12-01)

| Finding | In-scope correction (CHANGE-CONTROL.md) |
|---|---|
| [OpenAI redirect inventory](https://github.com/wjhuang88/talos/pull/1064#discussion_r4741287190) | Ordinary Anthropic, Chat and Responses default/custom clients all need explicit redirect checks in C02; Azure/Copilot builders remain distinct. |
| [Legacy loopback](https://github.com/wjhuang88/talos/pull/1064#discussion_r4741287285) | Preserve existing static configured HTTP-loopback endpoint path with C09 positive wire evidence; dynamic-lease production destinations remain HTTPS-only, with test-only loopback harness. No new transport permission. |
| [Runtime gate](https://github.com/wjhuang88/talos/pull/1064#discussion_r4741287368) | Actual `talos` binary acceptance required for changed legacy behavior, not just library tests; dynamic lease/replay is an explicitly library-only sub-deliverable, with D–G runtime integration residuals and parent #132 Open. |

The linked owner specifies executable CLI fixture commands, positive/redirect-negative wire observations, isolation, exit status and evidence requirements. Use the existing I168 fixture pattern or a Rust integration test driving `CARGO_BIN_EXE_talos`. Record command, exact implementation SHA, named binary fixture, observed stdout/stderr (redacted), exit status and A/B counts in Verification before completion. No binary test executed in this governance correction. Published objective, exclusions and C01–C10 remain unchanged; no dynamic config or vendor activation added. The separate dynamic runtime integration residual belongs to D–G under #132; any newly discovered common host wiring must be tracked in the parent before C closeout.

#1064 merged at `46e286b4f472a1cb7292ac5f987bc30f10bd7af5`; CI4765 attempt 2 exact claim head passed (5 success, 6 docs-only skips, 0 failures; both validators, remote reconciliation and whitespace). Independent Copilot review [6114935306](https://github.com/wjhuang88/talos/pull/1064#pullrequestreview-6114935306) returned changes recommended. No retroactive approval or implementation authorization inferred; corrected governance candidate must pass CI, independent re-review and separate scoped maintainer decision before implementation. No ADR amendment presumed; if policy changes beyond accepted ADR-108/static contract are required, use separate Proposed/Accepted decision.

## Verification Evidence / Residuals

Governance validation and exact-head receipts to be recorded in PR conversation; no product tests run and no Completion Commit. Parent #132 and child #1063 remain open, D–G unselected. Any unresolved architectural/security decision requires proposed ADR amendment/successor and approval before affected implementation.

### Stage 1 implementation evidence (2026-12-01)

Governance correction #1088 merged at `745a8fcdb578d695865e754fd021739147bed1ec`; exact-head Copilot review 6125320531, CI4844 and scoped maintainer decision 7301263347 recorded. Implementation PR #1089 is Draft. Source commit `7b8bb1b0081b45080f4cfde9d56511a6d885eb0c` introduces shared inference HTTP client policy (no redirect or implicit retry), redacted terminal initialization/3xx handling, and three ordinary adapter loopback/redirect wire fixtures plus missing-client regression. No C completion asserted; exact-head CI not yet verified, local checkout DNS and Rust toolchain unavailable. C01/C03 dynamic seal/destination/lease admission, C04–C07 replay/cancellation, remaining C02/C08–C10 adapter/CLI/SDK/Desktop acceptance remain outstanding. No vendor activation or B lifecycle changes.

### Stage 2 candidate — sealed dispatch and dynamic bearer admission (2026-12-02)

Stage 1 exact-head [CI4996](https://github.com/wjhuang88/talos/actions/runs/46843616927) passed 12/12 on `0dae78d3160b9e4103435bad5ebc40a6a1a73979`. Replayed its four commits onto `3be32955a9fdbc4a7d35780e6ca3b024a50fd7f6`, verifying all ten previous changed blobs and the untouched main tree. Stage 2 source `c540b16bfd1eeefb69d516151559751eb6d21ee8`, follow-up `6e7563e0faa3bb8df04b76bdffe1faa689fe672f`: common owned final HTTP handoff for existing Anthropic/Chat/Responses/Gemini/Bedrock send paths (including Azure/Copilot builders). No new dependencies or B lifecycle changes. Dynamic bearer-only private candidate binds an exact B generation/context Binding, method and normalized URL (HTTPS production, test-only literal HTTP loopback), checks serialized body and limited headers, attaches sensitive bearer only via B current lease callback, then rechecks revision/expiry and cancellation/deadline under B gate before transport handoff; no locks across await, no physical recall guarantee. The internally owned client disables proxy, redirects and implicit retry. No vendor/runtime configuration or public API activation; scoped non-test dead-code allowance is explicit for the not-yet-wired library-only D–G integration residual, not workspace-wide lint suppression. Independent review must assess admission ordering and this boundary before completion.

Four named dynamic tests are written, not yet executed: `production_destination_requires_https_and_exact_request_identity`, `dynamic_wire_positive_and_destination_substitution`, `dynamic_rejections_never_send` (nine scenarios including cancellation during final B sample, generation replacement and foreign context), `dynamic_redirect_does_not_forward_bearer_or_read_body`. This is partial C01–C03, not complete acceptance: separate issuer/exchange/tenant authority coverage, complete two-server negative matrix, revision replacement timing, shutdown, signing and full redaction, bounded replay/stream/cancel ledger C04–C07, all route and CLI/Desktop/SDK runtime controls C08–C10 remain outstanding. Exact new-head CI pending; local checkout and Rust toolchain unavailable. No completion/merge or passing new tests claimed.

### Stage 3 candidate — bounded dynamic retry and revision recovery (2026-12-02)

Stage 2 [CI5035](https://github.com/wjhuang88/talos/actions/runs/46920444921), exact head `17ccf54db5df5f9e602912d7609a92cd16d9b6a8`: remote reconciliation, classification, governance/claim and Windows installer checks passed. Linux/Windows Desktop reported the same Clippy `op_ref` in dynamic.rs method comparison (jobs 143602225407 / 143602225518); fixed with the directly compared method in `e5fe6954ae973c655db634fa8f67b30585c74a86`. Windows workspace Format reported failure but job log was unavailable (404 while running); macOS jobs queued at observation. No stage 2 acceptance claimed; formatting adjusted by inspection, not verified with pinned rustfmt.

Stage 3 source `3fb2cb39ab9593440a5cf784b9b5c7b6e7eed8fe`, tests `082942950f1a6c3f4fe2c32389dca3a492c0ac5a`, corrections `e5fe6954ae973c655db634fa8f67b30585c74a86` and `e93279208542f98081711d22db8a9dd47a6701d7`: private dynamic operation uses one initial attempt plus original remaining retry credit, explicit trusted adapter replay permission (Never or AdapterVerified, no production adapter grants it yet), validated unauthenticated serialized request template, fresh seal and B admission each dispatch; 401 permits at most one B revision CAS and reacquisition, Stale consults current lease, Revoked terminates, 403 and second 401 terminal. Retryable transport/status errors consume the same credit; deadline/cancellation bound backoff and acquisition, success response leaves this retry loop permanently. Dynamic errors do not read upstream error bodies. No public API, vendor runtime activation, B changes or dependencies. Three new named tests written: auth_and_transport_share_one_wire_budget (11 real-wire status/budget scenarios), late_401_revision_recovery_preserves_replacement (L2 installed after L1 HTTP response but before recovery; not a delayed-server-response barrier), deadline_during_backoff_prevents_second_dispatch (bounded real-time test, not a deterministic clock barrier). Full C04/C07 delayed response/stream/cancellation/revocation barriers, single-use body acceptance semantics, C01 issuer/exchange policy and C08–C10 host/binary compatibility remain outstanding. No completed tests or product acceptance claimed on this candidate; local pinned toolchain unavailable, exact-head CI and protected review remain mandatory.

### Stage 3 validation repair (2026-12-03)

[CI5039](https://github.com/wjhuang88/talos/actions/runs/46922722083) exact head `000fcb9b607bfcf7ad6ea4620cb7443c3ffc941b` failed remote Issue reconciliation (#1143 missing); all native workspace/desktop jobs skipped, so no stage 3 Rust acceptance evidence. Latest main `e11dd01092ae027f00594f7e57f362588c8ec980` records the open #1143 owner and includes five nonoverlapping upstream commits. AGENT-COLLABORATION.md / ADR-071 make unrelated remote reconciliation advisory; the observed workflow nevertheless gated native validation. To restore mandatory native checks without editing CI or rewriting historical exact-head receipts, merge main into the Draft branch at `e97b918c9f45159b65a258f8058c448478ebd927` (two parents, all twelve prior I340 file blobs/modes and all other main entries verified). This is a validation integration update, not a governance scope expansion or a PR merge into main.

The previously unavailable CI5035 Windows Format log (job 143602225264) is now available and reports six formatting hunks in three files. Applied the remaining five exact rustfmt hunks at `b52e30a357ee7999d279b130d23c071730cd0490`; the sixth was already fixed in the stage 3 candidate. The earlier Clippy method-comparison correction is preserved. No new business logic or weakened test/CI criteria; local pinned Rust tooling remains unavailable. New candidate requires full exact-head CI, including fresh stage 2 and stage 3 tests. Hold further feature expansion until native verification converges; delayed 401 and stream/cancellation barriers and host/CLI evidence remain outstanding. No completion or independent approval claimed.

### Stage 4 candidate — wire concurrency, single-use bodies and response cancellation (2026-12-03)

[CI5052 attempt 2](https://github.com/wjhuang88/talos/actions/runs/47009191926/attempts/2) completed 12/12 successful jobs at exact head `79c1e3f1a86eb477cffcc97501138676285e0942`; seven dynamic tests and prior static redirect/client/Copilot controls passed in macOS and Windows logs (attempt 1 jobs 143923852937 and 143923852980; cancelled Windows rebuilt CLI smoke subsequently passed in attempt 2 job 143985360508). This is full historical stage 2/3 CI evidence, not acceptance of the new candidate or the required actual CLI C09 fixture.

Stage 4 source `9c26d65ab31ba418e8de8981d85a8dbc18909031`, fixture follow-up `49ec06d1aa708d7144ee8b663a3fc5263e9e1fd2`: successful dynamic HTTP response is consumed through a private owned chunk reader with original deadline/cancellation before, during and after chunk acquisition; on cancellation/error/EOF or dropped read future, release response, no replay path. It is a byte-chunk boundary, not proof of native AgentEvent delivery or production vendor integration. Single-use body is consumed once if supplied; no clone means no retry or 401 recovery even with adapter permission. Transport status retry scope narrowed to 429/5xx plus transport errors to match existing common classification; no new retry authorization for 408/409/425. No B API or vendor activation change. Revocation while an admitted response is idle is not an immediate network-recall guarantee; existing B gate has no per-lease revocation notification, so already-admitted response ownership remains bounded by caller cancellation/deadline. Further production stream/host wiring and event-boundary verification remain required.

New named tests written, not yet executed: `single_use_body_is_sent_once_without_auth_recovery` (actual chunked request, body read count, one acquisition and one first send, no replacement credential send); `delayed_401_replay_observes_replacement_or_revocation` (real TCP server reads full L1 request, installs L2 or revokes before releasing 401, checks replacement replay versus no next connection, B source count and L2 identity); `cancellation_after_wire_admission_or_first_chunk_closes_response` (wire admission / partial body observed via explicit ordering and oneshot, typed cancellation, no later chunk, peer closure and no queued second connection). Raw TCP fixtures use bounded joins, exact request assertions, no sleeps for ordering, handle segmentation and connection reset as closure. They do not yet cover cancel during acquisition/backoff with deterministic barriers, all C01 enrollment identity/issuer/exchange substitutions, full error/preview/history redaction or actual binary/SDK/Desktop acceptance. No full C04/C06/C07 completion asserted.

Latest main `a2e4648dd9bb630582ca3e94621f59686efab8d0` integrated via merge `34a12d66bbe04f1d42d67fad816aec06423dac9f` after checking 27 upstream commits, no overlapping changed paths, 13 exact I340 blobs/modes and remaining main tree equality. This substantive new stage requires fresh CI including updated upstream workflow and sandbox code; preserve historical receipts and commit identities. Local pinned Rust tooling unavailable, format/compile/tests not yet executed for stage 4. Keep Draft, no completion or merge authorization.

### Stage 5 candidate — real CLI wire acceptance and redaction (2026-12-03)

[CI5105](https://github.com/wjhuang88/talos/actions/runs/47082245332) attempt 1 completed 12/12 successful jobs at exact head `b01566bb037cc7cb33401569583373c9edf8bcc4`. All ten named dynamic tests, including delayed 401, single-use body and cancellation/peer closure, passed in Windows workspace job 144171753009 and macOS preflight job 144171753015. This is historical stage 4 evidence, not validation of stage 5.

Stage 5 source `e7e81e68144b01f47596dc358e40e81a13050551` adds `crates/talos-cli/tests/i340_provider_admission.rs`, named actual binary test `actual_cli_preserves_static_loopback_and_rejects_redirects`: isolated HOME/USERPROFILE and working directory, synthetic configured key, real `CARGO_BIN_EXE_talos --print --provider fixture --model i340-fixture --no-context ...`, watchdog/child cleanup, two loopback listeners. For Anthropic, Chat, Responses independently, positive output and exit 0, exact wire path/credential/model/stream and A=1/B=0; cross-origin and same-origin wrong-path 307 require exit 1, fixed redirect diagnostic, no success text/secret echo, no second connection. Nine cases; test prints redacted per-case receipts. Execute `cargo build -p talos-cli --locked` and `cargo test -p talos-cli --locked --test i340_provider_admission -- --nocapture` (workspace test also discovers it); record actual receipt on final exact head. Fixture written, no execution claimed yet.

Source `79be76ec021885eab4be7cd186ed73ba058c1b02` adds `enrolled_binding_substitutions_do_not_reach_transport` (independently valid account/audience/source/profile variants in one resolver, exact C binding rejects before HTTP, no additional acquisition, base lease remains valid) and `terminal_dynamic_diagnostics_discard_upstream_echoes` (401/403/429/500 with synthetic echoed response headers/body, fixed Display/Debug errors, exact one request/no refresh). C08 diagnostic coverage remains partial: preview/history/export and signed-wire audit, separate issuer/exchange and tenant semantics, deterministic acquisition/backoff cancellation and SDK/Desktop route matrix outstanding; no vendor activation or new public API. Actual CLI tests are not equivalent to complete C09/C10. Stage 5 changes test code only, no production semantics changed. Latest main `08463bd198dd6d548b19ebaff5bf31cdb25e5f17` integrated via `7051c4a0c9c289c444cf2d03eaa6d6f23a7d3a04`; two upstream commits, nonoverlap, 14 exact I340 blobs/modes and other main entries verified. Local pinned toolchain unavailable; new exact-head CI and protected review pending. Keep Draft.

### Stage 6 candidate — SDK and Desktop static host wire parity (2026-12-03)

[CI5117 attempt 2](https://github.com/wjhuang88/talos/actions/runs/47122663303/attempts/2) completed 12/12 successful jobs at exact head `7d78bb92e4a3a0ab8117c30b2e091ab4f154ae03`. Attempt 1 Windows job 144313081871 passed; prior CI5112 Windows job 144297388587 recorded all nine real CLI cases with A=1/B=0, exits 0/1, exact credentials/output and no secret echo, plus both new identity/diagnostic regressions. Three observed format hunks were corrected at 7d78bb9. CI5117 attempt 1 macOS preflight job 144313081786 passed the I340 CLI/identity/redaction tests before an unrelated Session recovery assertion failed; evidence recorded under #1106 comment 7382136921. Same-head macOS rerun passed (job 144342015806); Session cause remains unconfirmed. No CI or assertion relaxation.

Stage 6 candidate `11d7758c7fa0ce321b24b033fd48bcca437b897e` / `4086b136a098dd613df9cb2abe7dc5e31dd4bbd0`: shared test-only wire fixture `tests/fixtures/i340_provider_wire.rs`, downstream SDK integration test `crates/talos-runtime/tests/i340_provider_admission.rs`, and Desktop configured provider test in `crates/talos-desktop/src/provider.rs`. Three named tests, `sdk_direct_provider_stream_preserves_wire_admission`, `sdk_injected_runtime_turn_preserves_wire_admission`, `configured_static_provider_preserves_wire_admission`, each covers Anthropic/Chat/Responses × successful SSE / cross-origin 307 / same-origin wrong-path 307, 27 cases total. Actual HTTP exact method, route, synthetic credential, model and stream flag, one original request, no subsequent/target connection, successful text or terminal redacted error; direct and Desktop preview redaction checked. SDK injected path uses public RuntimeBuilder, submit, terminal turn event and shutdown; Desktop uses actual configured_provider factory and stream, not full GUI actor acceptance. Shared fixture is workspace-only test source, not an independent published-SDK package proof. No production semantics, dependencies, vendor activation or B API changes. Tests are written but not executed; local pinned Rust toolchain remains unavailable. Remaining C01 separate issuer/exchange policy, C07 deterministic acquisition/backoff cancellation, C08 preview/history/export and signed-wire audit, C09 static source precedence and native family matrix, C10 remaining entry paths and protected review. Do not claim completion or merge.

Latest main `e2ec06a6daa9290d7f48ace6088fde607ff34508` integrated via `aea6d7a540158a7baac55030883f20281d72230f`; 11 upstream commits, no overlapping paths, 17 exact I340 blobs/modes and all other main entries verified. Fresh CI on candidate required.
