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
| Authorization Evidence | Maintainer delegated C and parallel governance-only claim preparation; main session owns independent technical/security review and separate maintainer decision on the exact finalized head required; no approval yet and no prior authorization inherited. |
| Implementation PR | Not started |
| Last Updated | 2026-11-29 |
| Handoff / Release Condition | No implementation before effective main claim; execution session stops at independent review, with exact-head CI and CAS before merge. |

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

## Verification Evidence / Residuals

Governance validation and exact-head receipts to be recorded in PR conversation; no product tests run and no Completion Commit. Parent #132 and child #1063 remain open, D–G unselected. Any unresolved architectural/security decision requires proposed ADR amendment/successor and approval before affected implementation.
