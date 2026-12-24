# I414 Verify the offline Search parser contract

> Document status: Complete
> Published plan date: 2026-12-24
> Planned objective: Verify a private parser contract offline using synthetic responses.
> Baseline rule: Preserve the published target. A changed objective requires a new iteration.
> MVP deliverable: Host and Test Kit test targets replay the same named cases and detect disagreements.

[SEARCH-001-M2-A](../backlog/active/SEARCH-001-M2-A-offline-contract.md) · [#1392](https://github.com/wjhuang88/talos/issues/1392) · [ADR-157](../decisions/157-search-provider-boundary.md)

Completion Commit: b2d32c2f91670e846bf674210d7534d61d061499

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | SEARCH-001-M2-A verify the private parser contract with shared offline host and Test Kit vectors |
| Claimed At | 2026-12-24 |
| Source Issue | #1392 |
| Governance Claim PR | #1495 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Sole maintainer, no second merge approver. The maintainer authorized [#1495](https://github.com/wjhuang88/talos/pull/1495), document corrections and parallel activation with I324, I340, I363 and I413 while active, conditional on independent technical, security and API review, exact-head CI and final ownership and head checks. The maintainer separately authorized [#1499](https://github.com/wjhuang88/talos/pull/1499) and review corrections within the offline scope. |
| Implementation PR | #1499 |
| Last Updated | 2026-12-24 |
| Handoff / Release Condition | Record shared case results for both consumers, limitations and review evidence. Leave runtime integration, carrier qualification and receiving work unassigned. |

Claim and activation take effect together only when the finalized governance record reaches main.

## Selection and dependencies

At [b3037d8e](https://github.com/wjhuang88/talos/commit/b3037d8e8895532cf289cd3b0174c73b467b9ebc), 405 numbered iterations include completed I405 and I409 through I412. Keep I164 and I404 paused, I249 planned and deferred, I277, I302 and I318 in Review. Retain I324 with its Git policy decision blocked. Keep I340 inference, I363 Git and I413 Computer independent. No separate Blocked header. The maintainer approved concurrent activation with these owners subject to the gates above. The open PRs #1089, #1445, #1473 and #1494 do not own this contract. The [receiving repository](https://github.com/wjhuang88/talos-plugins/commit/c7aa8e6b5cf288c6205e527b017ac567037db739) had no open PR. No cross-repository change is selected.

[Design acceptance](https://github.com/wjhuang88/talos/pull/1476) and [decision #1489](https://github.com/wjhuang88/talos/pull/1489) are on main. Authorization for those changes does not activate this Story. This is a test-only infrastructure iteration with no user-facing behavior.

## Execution after activation

1. Start from the effective claim or later main. Define the private message limits and expected outcomes, then add shared fixtures and separate host and Kit test entry points. Keep test machinery out of shipped binaries.
2. Run both consumers under the pinned toolchain with locked dependencies. Require named, nonzero test execution in each package, compare case IDs and expected results, and verify negative controls fail on corpus drift. Repeat the [Story matrix](../backlog/active/SEARCH-001-M2-A-offline-contract.md#acceptance) without real network services. Run affected package regressions, formatting, strict Clippy, both governance validators and applicable CI. Track the exact commands and results.
3. Document replay instructions for maintainers and the limits of synthetic evidence. No user guide or configuration change. Obtain independent technical, security and API review. Record remaining risks, commits and checks in both owners and #1392. If isolation or agreement fails, stop the affected path and retain the existing built-ins. Never infer production permission from passing tests.


## Candidate review on 2026-12-24

[Claim #1495](https://github.com/wjhuang88/talos/pull/1495) merged at cf1dc6db. The [replay guide](../reference/SEARCH-001-M2-A-OFFLINE.md) describes the 39-case corpus, the independent expected outcomes and the two package test targets. Local standalone Rust tests passed four tests per binary, including drift controls and malformed terminal frames. Require locked package checks, independent technical, security and API review and exact-head CI before acceptance. No real guest or network operation is exercised. Keep M2 open after this slice.

## Acceptance and handoff

[Implementation #1499](https://github.com/wjhuang88/talos/pull/1499) merged at b2d32c2f after [independent technical, API and security review](https://github.com/wjhuang88/talos/pull/1499#pullrequestreview-6492557214) of 975a4b6c821c8f79c37adde9573f3d276c875e87. The merged tree matched the verified candidate. Both consumers reject trailing bytes on tag 2 and concatenated frames.

The locked offline package runs for talos-tools and talos-plugin-testkit passed 89 tests with none ignored. Each target passed four focused tests including drift controls and replayed the same 39 synthetic cases against independent expected outcomes. Formatting, targeted strict Clippy and both governance validators passed. See the replay guide above and [issue evidence](https://github.com/wjhuang88/talos/issues/1392#issuecomment-8025864736).

[Windows Desktop timed out](https://github.com/wjhuang88/talos/actions/runs/51532926059/attempts/1) waiting for a result after allow_once. The [same-head retry](https://github.com/wjhuang88/talos/actions/runs/51532926059/attempts/2) passed without assertion changes. The timeout cause remains unconfirmed. [Standalone Kit](https://github.com/wjhuang88/talos/actions/runs/51532926026) passed all five targets.

Only M2-A and I414 close when this record merges. M2 and #1392 remain open. Synthetic replay cannot demonstrate guest confinement or interruption, live egress control, revocation between proxy sends or withdrawal of installed plugins. No runtime wiring, receiving repository assignment, network operation or M3 admission follows from this result.
