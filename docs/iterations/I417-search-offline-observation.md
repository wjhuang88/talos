# I417 Observe offline Search WASM external effects independently

> Document status: Cancelled
> Published plan date: 2026-12-25
> Planned objective: Establish reproducible independent observation of the bounded I416 synthetic guests, or identify a reproducible observation blocker.
> Baseline rule: Preserve the published target. A different objective requires a new iteration.
> MVP deliverable: A bounded observer replay and sanitized event/control matrix identifying directly observed effects and remaining gaps.

[SEARCH-001-M2-C](../backlog/active/SEARCH-001-M2-C-offline-observation.md) · [#1392](https://github.com/wjhuang88/talos/issues/1392) · [ADR-157](../decisions/157-search-provider-boundary.md)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Dot / GPT-6 |
| Work Slice | SEARCH-001-M2-C independently observe external effects of bounded offline Search WASM probes |
| Claimed At | 2026-12-25 |
| Source Issue | #1392 |
| Governance Claim PR | #1509 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Sole maintainer, no second human approver. On 2026-12-25 at 10:16 UTC+08 the maintainer authorized #1509, claim-document and necessary review corrections, and parallel activation with I324, I340 and I363, conditional on exact-head CI, independent technical, API and security review and final ownership and head verification. Implementation merge requires a separate decision. |
| Implementation PR | #1510 (excluded from delivery) |
| Last Updated | 2026-12-27 |
| Handoff / Release Condition | Reproducible observation receipts, positive and negative controls, explicit limits and a disposition. Keep live delegation NO-GO. |

Ownership and activation take effect only on merge of [#1509](https://github.com/wjhuang88/talos/pull/1509) to main.

## Selection and dependencies

At [da995e66](https://github.com/wjhuang88/talos/commit/da995e661135e8fc292a8c4f10b55b894edd8197) the 408 numbered iteration files include complete I414, I416 and I409. Preserve I164 and I404 paused, I249 planned and deferred, I277/I302/I318 in Review, I324 active/decision-blocked, I340 and I363 active independently. No separate Blocked owner header. No overlapping Search claim was found; open #1505 (release), #1473 (Git), #1445 (paused locks) and #1089 (Provider) retain their individual scope. #1505 and #1445 touch shared derived views; #1445 also touches general CI, so avoid its lock scope and broad workflow edits, reconcile view conflicts before merge. The receiving repository at [7e99951d](https://github.com/wjhuang88/talos-plugins/commit/7e99951d3e5672e045f1d1d9b473d01d0372d1b6) had no open PR. No receiving work is assigned. The maintainer authorized this non-overlapping parallel activation with I324, I340 and I363 on 2026-12-25, subject to final gates.

I416 completed its bounded synthetic guest evaluation with a live-delegation NO-GO: ptrace and child descriptor observation were denied. A fresh benign local `strace /bin/true` observer-only preflight also failed with PTRACE_TRACEME/SETOPTIONS permission errors; no guest ran. Use a suitable isolated Linux runner with observer preflight rather than assuming local tracing works. I414 remains the private contract corpus. Neither #1189 nor #1192 authorizes Search installation.

## Execution after activation

1. Recheck main, owner, pinned toolchain, existing test binary/filter and isolation/observer availability. Prepare a minimal test-only replay with no guest execution until positive/negative control and containment preconditions hold.
2. Run the [acceptance matrix](../backlog/active/SEARCH-001-M2-C-offline-observation.md#acceptance) with locked dependencies, explicit seven-test inventory, independent observer, synthetic controls and outer watchdog. Validate the I414 host and Kit consumers and existing applicable CI gates. If the independent observation cannot run safely, report the failed precondition; do not substitute synthetic counters or assume no effects.
3. Publish sanitized receipts, instructions and limitations for maintainers, not user-facing product configuration. Require exact-head CI, independent API, technical and security review, separate implementation decision and CAS. Retain the existing NO-GO, M2, #1392 and #624 open regardless of the result. No M3 or real-provider work.

## Scope reduction on 2026-12-27

The maintainer removed general syscall auditing from SEARCH. This cancels the I417 plan above and closes only its claim. Preserve the published acceptance baseline for historical review. The [#1510 experiment](https://github.com/wjhuang88/talos/pull/1510) is excluded from delivery. Commit `a7a474e7` removed the proposed job from that branch.

[Run #6282](https://github.com/wjhuang88/talos/actions/runs/51984999257/job/160731701296) at `0c79adc4` passed the controls and first observation. The second assertion passed but 12 events remained unresolved (two creations, two writes, four descriptor controls and four private mappings). The labels did not prove object continuity. Five cases did not run. Independent isolation evidence remains inconclusive.

I416 stays intact. SEARCH retains authorization, request and response contracts, budgets and cancellation. Any general confinement audit needs separate runtime or sandbox ownership. No receiving team is assigned here. M2, #1392 and #624 remain open. Live delegation stays NO-GO, Auto is unchanged and M3 is not activated.
