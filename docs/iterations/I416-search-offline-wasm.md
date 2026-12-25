# I416 Evaluate offline WASM isolation for Search

> Document status: Complete
> Published plan date: 2026-12-24
> Planned objective: Measure enforcement of the offline parser boundary against synthetic guest behavior.
> Baseline rule: Preserve the published target. A changed objective requires a new iteration.
> MVP deliverable: Bounded test probes and an observation matrix recording enforced limits and gaps.

[SEARCH-001-M2-B](../backlog/active/SEARCH-001-M2-B-offline-wasm.md) · [#1392](https://github.com/wjhuang88/talos/issues/1392) · [ADR-157](../decisions/157-search-provider-boundary.md)

Completion Commit: 56daabf23374aa1b6618625de523a00161b9b524

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | SEARCH-001-M2-B evaluate offline WASM isolation with synthetic Search frames |
| Claimed At | 2026-12-24 |
| Source Issue | #1392 |
| Governance Claim PR | #1502 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Sole maintainer, no second human approver. The maintainer authorized #1502, necessary documentation corrections and parallel activation with I324, I340 and I363 while active, subject to exact-head CI, independent technical, API and security review and final ownership and head verification. The maintainer separately authorized [#1503](https://github.com/wjhuang88/talos/pull/1503) and review corrections within the offline test and documentation scope. |
| Implementation PR | #1503 |
| Last Updated | 2026-12-25 |
| Handoff / Release Condition | Record reproducible observations, missing controls and a decision for each case. Keep live delegation blocked. |

Ownership and activation take effect only on merge of [#1502](https://github.com/wjhuang88/talos/pull/1502) to main.

## Selection and dependencies

At [5acf3b11](https://github.com/wjhuang88/talos/commit/5acf3b11f99ec8c78294b5d5ef860ffea877ffc5), the 407 numbered iterations include completed I413, I414 and I415. Keep I164 and I404 paused, I249 planned and deferred, I277, I302 and I318 in Review. Retain the I324 Git decision blocker. No separate Blocked header. Continue I340 inference and I363 Git independently. The open PRs #1089, #1445 and #1473 have no overlapping claim. The [receiving repository](https://github.com/wjhuang88/talos-plugins/commit/99e648a37b7b83495009c655fddfba6791390994) had no open PR. Completed #1189 and #1192 do not grant Search capabilities.

[M2-A](I414-search-offline-contract.md) supplies synthetic frames and expectations. It did not execute a guest. This investigation measures runtime behavior without changing the host or assigning work to the receiving repository.

## Execution after activation

1. Recheck ownership, pin the existing toolchain and identify reusable test entry points. Establish safe outer limits and independent observation before running any guest. Keep shared code unchanged outside test configuration.
2. Run the [acceptance matrix](../backlog/active/SEARCH-001-M2-B-offline-wasm.md#acceptance) with locked offline talos-plugin tests and the existing wasm feature. Record named tests, inputs by ID, expected and observed outcomes, cleanup and unproven controls. Recheck existing language behavior and both M2-A consumers. Require nonzero test counts, formatting, strict targeted Clippy, governance checks and exact-head CI.
3. Publish replay instructions and limitations for maintainers. No end-user configuration or guide change. Require independent technical, API and security review and separate implementation authorization. Record the decision in both owners and #1392. On any unsafe gap follow the Story stop and recovery rules. Leave M2 open regardless of outcome.

## Candidate review

[Claim #1502](https://github.com/wjhuang88/talos/pull/1502) activated this slice at edbb8f75. The [replay and observation matrix](../reference/SEARCH-001-M2-B-OFFLINE.md) records 109 plugin library passes, eight I414 consumer passes and ten repeated focused runs. The additional strict test-target lint reproduces an unrelated Computer assertion diagnostic on the activation baseline. Independent external effect observation is unavailable. Recommend NO-GO for live delegation. Require independent technical, API and security review, exact-head CI and separate authorization before implementation merge. Keep M2 open.

## Acceptance on 2026-12-25

[PR #1503](https://github.com/wjhuang88/talos/pull/1503) merged at `56daabf23374aa1b6618625de523a00161b9b524` from exact head `ebfba0d3635dce669ee5431a26c1525fd79def02`. [CI #6201](https://github.com/wjhuang88/talos/actions/runs/51550490462) passed all 12 applicable jobs (two unrelated Computer job groups skipped); [supplemental CI #76](https://github.com/wjhuang88/talos/actions/runs/51550490556) passed. Copilot's [second independent review](https://github.com/wjhuang88/talos/pull/1503#pullrequestreview-6493815090) recommended approval with the cancellation readiness finding resolved. Maintainer authorization, final ownership, no overlapping candidate files, and expected-head merge were confirmed. All five reviewed file blobs matched the proposed merge and the merged main. The five intervening main commits did not change those files or the WASM invocation boundary.

The synthetic test matrix establishes bounded parsing, structural rejection, resource limits, fresh guest state, interruption and cleanup only within the recorded observations. The [offline evidence](../reference/SEARCH-001-M2-B-OFFLINE.md) retains the pre-existing Computer test-target Clippy finding without a CI waiver. Independent external-effect observation was not available, so the decision is **NO-GO for live delegation**. Complete this investigation and release its claim on publication of the closeout. Keep M2, #1392 and #624 open; no real provider, production wiring, receiving assignment or Auto change.
