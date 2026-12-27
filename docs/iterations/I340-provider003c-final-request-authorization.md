# Iteration I340: Final request authorization and bounded authentication replay

> Document status: Complete / Closed
> Published plan date: 2026-11-29
> Baseline: e0074bba5c0ad3ab04700ccd4d357231264b8f35
> Planned objective: implement ADR-108 C at final HTTP inference admission using accepted B lifecycle, with one bounded replay policy and existing route compatibility.
> MVP deliverable: runnable controlled HTTP capture fixtures proving destination and revision binding, zero sends on pre-admission rejection, bounded replay and cancellation, with positive legacy wire controls.
> Baseline rule: preserve this objective; changed targets require a new iteration ID.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | ChatGPT / GPT-6.2 / PROVIDER-003-C execution session |
| Work Slice | PROVIDER-003-C / #1063: sealed inference request authorization, exact destination and lease admission, bounded auth/transport replay and cancellation; no lifecycle reimplementation or vendor acquisition/signing |
| Claimed At | 2026-11-29 |
| Source Issue | #1063 |
| Governance Claim PR | #1064 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Claim #1064 merged at `46e286b4f472a1cb7292ac5f987bc30f10bd7af5`; CI4765 attempt 2 passed on `21235320fb5b1e9f93bd8b36c0a9ad1d4ddb5bc6`. Sole maintainer requested single-maintainer workflow; Copilot independent review 6114935306 recommended three corrections. Corrected governance #1088 independently reviewed (Copilot 6125320531), CI4844 passed, scoped sole-maintainer decision 7301263347; merged `745a8fcdb578d695865e754fd021739147bed1ec`. On 2026-12-27 the sole maintainer separately authorized #1089 at 56148af905cc28a223fed0ecfb6ff5b695817d38 after independent technical and security review. GitHub accepted the expected head and squash-merged at 7f7e123afe7287866a775318cbda1f04de6e7c68. |
| Implementation PR | #1089 |
| Last Updated | 2026-12-27 |
| Handoff / Release Condition | Released after #1089 merged. D–G remain unselected. Parent #132 remains open. |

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

At claim time, governance validation and exact-head receipts were to be recorded in PR conversation; no product tests run and no Completion Commit. Parent #132 and child #1063 remain open, D–G unselected. Any unresolved architectural/security decision requires proposed ADR amendment/successor and approval before affected implementation.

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

### Stage 6 validation repair (2026-12-04)

CI5125 format/useless_concat corrections at `cef1160f9929443352c325cac9fa772753a31f2b`. [CI5129](https://github.com/wjhuang88/talos/actions/runs/47141822174) attempt 1 failed at that exact head: macOS preflight 144381321621 and Windows format reported the shared Chat string match-arm rustfmt wrapping; all three Desktop jobs 144381321572/144381321814/144381321920 timed out in `configured_static_provider_preserves_wire_admission`, Windows workspace job 144381321650 passed `sdk_injected_runtime_turn_preserves_wire_admission` (nine scenarios) but timed out in `sdk_direct_provider_stream_preserves_wire_admission`. Old fixture selected the inline client future only while accepting a connection, then awaited the entire request/response in that branch without polling the client; this is a concrete fixture scheduling defect consistent with observed direct vs independently spawned runtime outcomes, not yet a confirmed sole cause of all timeouts. Windows also failed two Agent history tests outside I340.

Repair `a84ad0225b8908e35c4c00fba00a9ad64f096b48`: apply exact rustfmt wrapping, concurrently poll the complete wire-server future and inline caller, retain original 20s watchdog and exact request/response/no-extra-connection assertions, add family/mode/phase timeout diagnostic and redacted wire receipts, add raw inline TCP regression `wire_fixture_polls_inline_client_during_request_capture` exercising client progress after accept. No production changes or weaker assertions. New tests and fixes not yet executed; require exact-head CI. Latest main `63eb1eef38451384156689a8bdc399c67663152f` integrated at `d647aed2a0041f57bbe5d7642502d4bdcaff60ad` after verifying 38 upstream commits, no overlapping paths, 17 I340 exact blobs/modes and all other main entries. Relevant changes include Runtime/Agent and CI routing, so fresh integration validation required. Local pinned toolchain unavailable. No completion or merge claim.

### Stage 7 candidate — cancellation during recovery and retry backoff (2026-12-04)

[CI5167](https://github.com/wjhuang88/talos/actions/runs/47281185297) completed 12/12 successful jobs at exact head `5fb5e4577edd1efa1d8003e84b0ef647f6cd1bb2`. Windows workspace job 144868100980 and macOS preflight job 144868101016 each passed all twelve dynamic admission/replay tests, real CLI wire test, raw inline TCP regression and both SDK host tests. All three Desktop configured-provider wire tests passed (macOS 144868100960, Windows 144868101003, Linux 144868101103). The prior fixture timeout is resolved in these tested paths. This is historical exact-head evidence, not full C01–C10 acceptance or approval of stage 7.

Stage 7 source `7c16fd6dba024e2db35af249686aa7ac50816c7d` adds two named C07 regressions: `cancel_during_auth_recovery_preserves_other_waiter_without_resend` and `cancel_during_transport_backoff_prevents_second_dispatch`. Actual loopback HTTP capture verifies the original L1 request before 401 or 429; explicit recovery-source and test-only backoff-entry notifications establish cancellation ordering without timing sleeps. The 401 case attaches an independent B waiter to the same blocked flight before cancelling inference, then releases the producer and validates L2, exactly two source acquisitions, bounded context shutdown and no subsequent connection to either listener. The 429 case retains original lease and one acquisition, returns typed cancellation during retry backoff and rejects a second connection. The notification is compiled only under cfg(test); no production admission/retry semantics, source API, dependency or acceptance limits changed. New tests are written and not yet executed; local checkout DNS and pinned toolchain unavailable.

Integrated main `73667070001ba3e1f7c651306925ae84146282b2` via `d341e80e4d30a0f805aae958b5f57072da7c3947`: nine upstream commits, 22 changed paths without I340 overlap, all 17 I340 blobs/modes and 2,866 non-tree entries verified against expected main-plus-I340 tree. New Runtime structured steering and Agent/Session changes require fresh integration CI. Remaining C01 issuer/exchange policy, C08 signed-wire and diagnostic surfaces, C09 static precedence/native protocol routes, C10 remaining entry paths and protected product review are still open. Keep Draft; no completion or merge authorization.

### Stage 8 candidate — independent inference authority identities (2026-12-04)

[CI5184](https://github.com/wjhuang88/talos/actions/runs/47314509187) completed 12/12 successful jobs at exact head `cd8124e76b60766a5929fb2e986b6c3bce8172a2`. Windows workspace job 144979599184 and macOS preflight 144979599604 each passed all 14 dynamic admission tests, including both new C07 cancellation tests. Prior CI5183 failed only the observed rustfmt hunk in concurrency.rs and dependent aggregates; exact correction retained all behavior. Stage 7 converged on this historical head.

Stage 8 source `dcaeaf36c0b8473a8c4ecc578f2d667bbad706fe` introduces private C Authority/SelectedRequest types: retain generation-bound B Binding and separately compare tenant identity, issuer URL and exchange URL with trusted enrollment; request method and exact inference URL remain mandatory. Selected authority is carried through the initial admission and every replay, rather than inferred from the destination grant. Production enrollment rejects non-HTTPS, userinfo and fragments on acquisition and inference URLs, and inference equal to issuer or exchange endpoint. Loopback exception remains test-only. No public B/API, provider acquisition, OAuth, secret persistence, static route or dependency changes. Trusted composition must still establish a unique reviewed authority for each B enrollment and replace the generation when it changes; these private types do not implement vendor enrollment or cryptographic token claims.

Two new tests written: `independent_tenant_issuer_and_exchange_substitutions_never_send` (vary each field independently while keeping the same valid B lease, reject attempted exchange route, zero matching POSTs at both capture servers, positive exact inference request, unchanged acquisition count) and `production_enrollment_rejects_untrusted_acquisition_urls` (production HTTPS/userinfo/fragment and endpoint separation checks). Existing dynamic tests now explicitly carry selected authority. No execution claim; local Git DNS and pinned Rust toolchain unavailable. Full C01 matrix, including project/catalog provenance and payload/resource controls, plus C08 diagnostics/signed wire, C09 native/static controls, C10 entry paths and protected review remain open.

Integrated main `dd159d58145f61d14c34ba22f745d6d3855a4178` via `507a7fd5a2a4c720bd1b7c4c25213cfc9e46d1b9`: one upstream commit, eight paths, no overlap, all 17 I340 blobs/modes and 2,867 non-tree entries verified. Fresh exact-head CI required. Keep Draft; no completion or merge authorization.

### Bedrock signed requests and static CLI credential tests (2026-12-07)

The Windows workspace log records a pass for `temporary_credentials_sign_the_final_request_sent_to_fixture` at `f54f9504c4ee3ba628b05af2649749396b15c838`. The fixture compares the signed Authorization value with the value received after the shared HTTP handoff, and checks the method, URI, body and signed headers. [CI #5251, all 12 jobs passed](https://github.com/wjhuang88/talos/actions/runs/47736578264).

The CLI fixture now covers static 401 and 403 responses and positive `api_key_env` requests for Anthropic Messages, OpenAI Chat and OpenAI Responses. Each environment-key case sets the synthetic credential on its own child process and checks the captured header, CLI output and request counts. Execution evidence for these CLI additions is pending.

### Static credential precedence candidate (2026-12-08)

[CI5290 attempt 2](https://github.com/wjhuang88/talos/actions/runs/47963590613/attempts/2) passed all 12 jobs on `7679223cc60dad430d5caaf0cf89760dbab677a6`. Windows job 147277330216 and macOS job 147277332878 confirm all three named CLI tests (18 cases) and the Bedrock signed-wire test. First-attempt Windows workspace failure did not recur; root cause remains unconfirmed.

New test `actual_cli_preserves_static_key_precedence_and_missing_key` exercises inline over stored and environment, stored over environment, and missing configured environment variable across all three ordinary protocols. Expected wire credential is distinct from the unselected canary; missing key requires zero connections and exit 1. No production changes. New tests pending exact-head CI; no local pinned toolchain verification or completion claim.


### Stage 10 — content authorization and configured route candidate (2026-12-12)

[CI5575](https://github.com/wjhuang88/talos/actions/runs/48832316144) passed 12/12 jobs at exact integrated head `4913c3f70bdaff4fb7916ddabc3efa55e6b02da3`. Windows workspace 150151645813 and macOS preflight 150151645908 logs confirm `buffered_selection_rejects_payload_and_header_substitution`, `request_route_and_forbidden_header_substitutions_never_send`, `single_use_body_is_sent_once_without_auth_recovery`, `actual_cli_preserves_static_key_precedence_and_missing_key`, `actual_cli_preserves_static_loopback_and_rejects_redirects`, and `temporary_credentials_sign_the_final_request_sent_to_fixture`. macOS additionally confirms the independent tenant/resource/issuer/exchange test. Content selection source `c4fddfd79bbb3a6b1178e57e8367573609984a6d` compares independently approved buffered bytes and headers before selection, transfers one-use bodies without exposing mutable access, and explicitly requires reproducibility for replay. Trusted adapter approval itself is not proven by comparing a caller-controlled snapshot. No host/vendor activation or new credential source.

New candidate `configured_endpoint_selection_cannot_expand_dynamic_enrollment` uses actual Config endpoint resolution for provider-level and model-level overrides, then presents the selected route to the private dynamic sender with a fixed trusted grant and current B lease. Both mismatches require zero capture requests, unchanged acquisition count and a valid lease; restoring the enrolled route requires exactly one correct request. This is a library fixture linking real configuration resolution to final admission, not production host enrollment, actual project file loading, or catalog provenance acceptance. New test pending exact-head CI; local pinned toolchain unavailable. C01 catalog/discovery and trusted composition residuals, C06/C08/C09/C10 remaining coverage and protected product review remain open. Keep Draft; no completion claim.

### Stage 11 — catalog path authorization (2026-12-12)

[CI #5584](https://github.com/wjhuang88/talos/actions/runs/48924668596) passed 12/12 at `5572b68d4fb040ec4539306610944f54dfa60821` after the #5581 formatting failure. New C01 test `catalog_route_requires_independent_path_enrollment` takes the packaged ZenMux adapter preview URL through the production destination seal. It checks rejection under a same-origin grant for another path and acceptance under exact enrollment. This offline test covers URL selection and sealing only. Discovery, project loading, wire evidence, remaining matrix coverage and independent review stay open. Pending exact-head CI.

### Stage 12 — single-use retryable responses (2026-12-12)

[CI #5595](https://github.com/wjhuang88/talos/actions/runs/48929267123) stopped before Rust checks because the issue index lacked #1277. Integrated main `58c26fd9024629b9fc8f4e750be638ab9c57b588` via `cba3b181fce3d1ad0c17bf155d1d1aff4575f2f4` without overlapping I340 paths. Stage 11 remains unverified.

C06 candidate `single_use_body_is_not_replayed_on_retryable_status` shares the 401 fixture and checks 429 and 500 independently with two retries available. Each requires the original terminal error, one body read, one matching POST, one acquisition and no replacement POST. This covers retryable HTTP statuses only. Pending exact-head CI and independent review.

### Stage 13 — transport failure after delivery (2026-12-12)

[CI #5600](https://github.com/wjhuang88/talos/actions/runs/48929803757) passed 12/12 at `c25d6284b579138a1d56b813021d1983717ac807`. Windows job 150489943632 and macOS job 150489943647 both report passes for `catalog_route_requires_independent_path_enrollment` and `single_use_body_is_not_replayed_on_retryable_status`. Integrated main `1c5c08666b0ba2937e72c0c4ffc2c216ad2bf0b7` via `3c6feaaf70238ea06ec2ada5d241f025511f0404`.

C06 candidate `truncated_response_after_delivery_is_terminal_without_replay` waits for consumer acknowledgment before closing a short HTTP 200 body. With two retries available it requires a terminal transport error, no subsequent bytes or queued connection, one acquisition and a current lease. This exercises the dynamic byte stream, not an adapter event parser. Exact-head CI and independent review pending.

### Stage 14 — nested diagnostic isolation (2026-12-13)

[CI5654](https://github.com/wjhuang88/talos/actions/runs/48989374173) passed 12/12 at `b90f46a41c47979a45b07f0d5295ad07c4a69524`; Windows 150681100718 and macOS 150681100794 confirm the Stage 13 truncation regression. Extend `terminal_dynamic_diagnostics_discard_upstream_echoes` with nested JSON credential echoes and assert that terminal HTTP errors expose no underlying error source. This tests the private admission error boundary, not history/export or host diagnostics. No production changes. Exact-head CI and protected review pending.

### Stage 15 — Copilot native redirect matrix (2026-12-13)

[CI5660](https://github.com/wjhuang88/talos/actions/runs/48994960943) passed 12/12 at `fe1c5fdd251df3b790e48c15cd237584b8123106`; macOS 150698869571 and Windows 150698869627 confirm `terminal_dynamic_diagnostics_discard_upstream_echoes`. Extend the existing real-adapter Copilot refusal fixture across Anthropic, Chat and Responses: 301/302/307/308 cross-origin and same-origin wrong-path, plus 401/403 (30 cases). Assert one original POST, zero target POST/GET, fixed redirect diagnostic and no credential echo. This is controlled test-only connection relocation after native origin validation, not a live vendor call. No production changes. Exact-head CI and protected review pending; Azure and remaining native/entry-point coverage stay open.

### Stage 16 — Azure native redirect and authentication refusal matrix (2026-12-13)

[CI5668](https://github.com/wjhuang88/talos/actions/runs/49064344627) passed 12/12 at `923503c4c1cf538e540f761b709a17b6d5cb72a4`. Jobs 150923930645 and 150923930658 confirm the Copilot matrix. The initial Azure API key matrix passed locally but the Entra child exceeded 30 seconds. Reuse one provider per route and reset both mock servers between cases while retaining the child deadline. Run `cargo test --locked -p talos-provider --test azure_inference_http` for Azure v1 Responses, v1 Chat and deployment Chat with both API key and a supplied Entra token isolated in a child process. Each combination covers 301/302/307/308 to a different origin and a different path on the same origin, plus 401/403 (60 cases). Check the expected credential header and absence of the alternative, one original POST with retries enabled, zero target GET/POST and fixed redacted errors. Controlled loopback only. No production changes. Local Rust 1.99.0 passed both matrix tests (60 cases) and the existing Azure Responses redirect regression. Exact-head CI and protected review pending. This covers part of C02/C09, leaving other native and entry-point obligations open.

### Stage 17 — Gemini and Bedrock native refusal tests (2026-12-13)

Stage 16 baseline [CI5680](https://github.com/wjhuang88/talos/actions/runs/49084269931) at `7c82600da88bf61ade8289e1f2aa13c9dbd32557`. All 12 jobs passed. Windows 150986760031 and macOS 150986759961 both passed the two Azure matrix tests.

Run `cargo test --locked -p talos-provider --lib inference_http::native_tests`. Exercise the provider stream entry point with retries enabled for Gemini AI Studio, Gemini with an injected Vertex source and signed Bedrock ConverseStream. Each profile covers four redirect codes across origins and within one origin at a different path, plus 401/403 (30 cases). Require one matching original POST, zero capture GET/POST, fixed terminal diagnostics and one cached Vertex token exchange across ten calls. The fixtures use synthetic credentials and local HTTP only. No live ADC or AWS environment, production changes or independent signature verification. Local Rust 1.99.0 passed both new tests and all 10 tests matching `redirect`, including the two new tests. This extends C02/C09 coverage. Exact-head CI, other entry points and protected review remain open.

### Stage 18 — Static authentication refusal diagnostics (2026-12-13)

[CI5691](https://github.com/wjhuang88/talos/actions/runs/49089102171) passed 12/12 on `c617d2066a78f6b5f56d4d63e2ea9526522ed4e8`. macOS 151002121894 and Windows 151002121941 confirmed the two Stage 17 native refusal tests.

Red/green on Rust 1.99.0 with `cargo test --locked -p talos-provider --lib inference_redirect_tests`: introducing a synthetic credential in the challenge header and nested error JSON exposed a credential echo on 401 at all three ordinary endpoints. All three tests passed after discarding 401/403 bodies before decoding them, retaining the status in AuthenticationFailed. The same paths serve Copilot. Azure keeps its existing fixed diagnostic. No changes to retry classification, budgets or successful streams. Other HTTP statuses, stream events and history/export remain outside this fix.

I340 CLI, direct SDK, injected Runtime and Desktop fixtures now exercise both refusals across Messages, Chat and Responses with credential echoes and the original request-count and timeout assertions. Local Rust 1.99.0 passed the CLI auth refusal test (six cases) and all three Runtime i340_provider_admission tests. Desktop requires desktop-ui and is pending CI. Exact-head CI and independent security review pending.

### Stage 18 follow-up — Copilot refusal diagnostics (2026-12-14)

After main synchronization through #1307, [CI5709](https://github.com/wjhuang88/talos/actions/runs/49132337992) passed remote owner reconciliation and all three Desktop jobs on `91fcfbe1b75e9aad17ddf2bdc63d1952c1cf8148`. macOS 151139043186 and Windows 151139043215 failed the Copilot refusal matrix. The old 401/403 expectation required upstream text after credential substitution. Stage 18 discards that body. Check the exact authentication failure and HTTP status, and reject the upstream marker, bearer prefix and fixture credential in both Display and Debug for all 30 cases. Preserve request counts, target checks and retry settings. Test-only correction pending exact-head CI and independent review.

### Stage 19 — Static inference error diagnostics (2026-12-14)

[CI5719](https://github.com/wjhuang88/talos/actions/runs/49205201308) passed 12/12 on `c4e36c1dc16c01c97b86426bb21075c683c801b5`. Windows 151372840860 and macOS 151372840884 passed the corrected Copilot matrix. Synced main through #1311 and #1310 (`d48d7c44`).

C08 regression on Rust 1.99.0 confirmed an HTTP 400 synthetic credential echo in all three ordinary adapters. Messages, Chat and Responses now expose only trusted diagnostics and status. Authentication refusals still skip body reads. Other errors discard chunks under the existing deadline, preserving stalled-body cancellation and retry timing. Azure retains its fixed message. No change to success streams, retry budgets or vendor activation.

Local `cargo test --locked -p talos-provider --tests` passed 379 unit and 50 integration tests, including the stalled-body deadline and error classification checks. The loopback matrix asserts one POST for 400 and six for 429/503 with five retries. The CLI fixture checks one and two respectively with one retry, no target requests and no upstream echo. Stream events, history/export, exact-head CI and independent security review remain open. Keep #1089 in draft.

### Stage 20 — Streaming error diagnostics and durable exports (2026-12-14)

[CI5727](https://github.com/wjhuang88/talos/actions/runs/49211731113) on `d1e75894ac2b7ca32b489fa7d2d4737881960f8e` passed Stage 19 CLI error coverage on Windows. Attempt 1 failed waiting for the configured Git hook in I300 native pull cancellation (Windows job 151393984831). The Windows aggregate inherited that failure. Requested a failed-job rerun without changing any Git fixture or timeout. Integrated main through #1315 (`725841d7`).

C08 red/green on Rust 1.99.0: seven of eight filtered stream-error and unknown-reason checks failed before the fix, then all eight passed. Messages, Chat and Responses now report local error labels. Arbitrary messages, Chat error types and unsupported terminal values are excluded. Preserve recognized policy categories and max-token completion. I168 keeps partial output and checks the unsupported category with a fixed unknown label. No changes to successful model content, retry credit, credentials or live vendor configuration.

Loopback coverage includes actual CLI, direct SDK, injected Runtime and the Desktop configured provider. Inject the synthetic key in HTTP 200 SSE failures. Require one request, no target contact, no success and no upstream echo. Check progress and Debug output, reopen the durable session and examine stored entries, model history, transcript, JSON and Markdown with a public positive control. These checks concern new inference diagnostics, not historical data migration or filtering arbitrary generated content. Independent security review and CI on the new head remain required. Keep #1089 in draft.

Stage 20 verification on the source tree of `f549ef5000e29b8b1490b86cd1486fbacfb9b3bb` (tested before commit, with HEAD still at `d1e75894`). Rust 1.99.0 `cargo test --locked -p talos-provider --tests` passed 382 unit and 50 integration tests. `cargo test --locked -p talos-runtime -p talos-cli --test i340_provider_admission -- --nocapture` passed five Runtime and six CLI tests (39 CLI cases). For each protocol, `actual_cli_stream_errors_are_terminal_and_redacted` observed exit 1, A=1, B=0, no success text, a local error on stderr and no credential in either output. The progress and durable export checks passed on all three protocols. Default debug tracing broke the I168 empty-stderr control. The script now isolates tracing with RUST_LOG=error and retains its output assertions. `bash scripts/verify_i168_provider_terminal.sh /tmp/i340host20/debug/talos` passed including both tool continuations. I340 tests independently use the default CLI log filter. Desktop verification remains with CI.

### Stage 21–22 — C08 and C10 verification (2026-12-14)

CI #5751 passed 12/12 at `97e5287867b5218fa3a6aa26b2e82fbad2512d29`. The [owner](../backlog/active/PROVIDER-003-C-final-request-authorization.md) records request header sensitivity, Bedrock dispatch signature comparison, the per-sender review and 27 additional direct public adapter calls. The scoped non-Desktop workspace passed 384 Provider unit tests, 51 integration tests and 2 doc tests. Pending full CI on the updated candidate and independent technical/security review. No completion or merge authorization claimed.

### Stage 23 — B/C admission race verification (2026-12-15)

CI #5759 passed 12/12 on retry for the prior head. See the [owner](../backlog/active/PROVIDER-003-C-final-request-authorization.md) for the seven post-attachment C03 cases, the missing-check negative control and the C04 delayed 401 generation replacement. No production behavior change. Independent security review remains open.

## Implementation closure (2026-12-27)

Completion Commit: 7f7e123afe7287866a775318cbda1f04de6e7c68

[Implementation #1089](https://github.com/wjhuang88/talos/pull/1089) delivered sealed HTTP request admission, revision-scoped recovery and bounded replay. [CI #6124](https://github.com/wjhuang88/talos/actions/runs/51102725520) passed 12/12 on `56148af905cc28a223fed0ecfb6ff5b695817d38` after retry. The first Windows Desktop run timed out after process start in the automatic approval test. The same job passed 128/128 on retry without a timeout change. The cause remains unconfirmed.

Copilot left no open findings. Independent read-only review recommended acceptance of admission, revocation, revision CAS, replay and cancellation. CI supplied native execution evidence. Cancellation stops local work and cannot recall transmitted bytes. Dynamic credentials remain disabled by default. Vendor enrollment and integration remain with D–G under #132. Earlier stage notes preserve the evidence available at each checkpoint.
