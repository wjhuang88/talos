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
