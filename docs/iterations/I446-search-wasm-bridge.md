# I446 Offline Search WASM bridge

> Document status: Complete
> Published plan date: 2026-12-31
> Planned objective: Verify the private parser contract across the existing offline WASM test boundary.
> Baseline rule: Preserve this objective. Different work requires a new iteration.
> MVP deliverable: A feature-gated Rust test suite and a sanitized observation matrix.

[SEARCH-001-M2-H](../backlog/active/SEARCH-001-M2-H-wasm-bridge.md) · [#1392](https://github.com/wjhuang88/talos/issues/1392)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | SEARCH-001-M2-H private offline Search adapter and WASM invocation tests |
| Claimed At | 2026-12-31 |
| Source Issue | #1392 |
| Governance Claim PR | #1637 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | On 2026-12-31 the maintainer authorized the design, claim proposal and independent review. The maintainer subsequently authorized activation, offline development, publication and independent review, then #1642 merge and I446 closeout on 2027-01-01. |
| Implementation PR | #1642 |
| Last Updated | 2027-01-01 |
| Handoff / Release Condition | Record bounded offline results and remaining gaps, or document the blocker and release the claim. Keep live delegation NO-GO. |

Activated by [#1637](https://github.com/wjhuang88/talos/pull/1637).

## Acceptance

- Connect the existing I441 private adapter to actual I416 test invocations. Prove that denied, revoked, cancelled, expired and over-budget requests create no instance and make no guest call. Include a valid fresh-instance control.
- Separate execution failures from invalid replies. Exercise bounded copies, correlation, forbidden operations, fuel, memory, deadline, in-flight cancellation, trap cleanup and sibling isolation. Reject late success and never refund a consumed ID or reservation.
- Keep I414, I416, I423 and I441 controls. Report actual executed counts and unsupported cases. No production wiring, new dependency, manifest, public ABI, CI edit, syscall audit, credentials, provider request, network or M3. M2, #1392 and #624 stay open.

## Selection and dependencies

At talos f041f86a, I441 closed in #1634. I416 uses I414 for its guest replay. I441 checks a byte callback without creating a guest. Preserve I164 and I404 pauses, I249 deferral, I277/I302/I318 review and I324 block. Leave I363 and I445 with their owners. Retain other published plans. No competing Search PR identified in talos or talos-plugins (6646b787). No receiving assignment. Recheck ownership and shared indexes before merge.

## Execution after authorization

Read the [owner references](../backlog/active/SEARCH-001-M2-H-wasm-bridge.md#required-reads). Establish control counts, implement the test-only bridge and run the [verification plan](../proposals/search-offline-wasm-bridge.md#verification). Record failures and gaps before independent technical, API and security review and exact-head CI. No user-facing behavior change. Revert the test-only changes to roll back.

## Offline acceptance on 2027-01-01

Completion Commit: `02948dafdc4b138f2a837b86898ca27a6a3af91a`

[CI #6572](https://github.com/wjhuang88/talos/actions/runs/52964736509) passed all 17 executed jobs at `738613343f0511b6b956ddc9b817882d0b38266c`. The [Windows workspace log](https://github.com/wjhuang88/talos/actions/runs/52964736509/job/163987278255) confirms all seven I446 bridge tests ran and passed. Independent technical, API and security review found no blockers. Recheck the memory growth error classification when upgrading Wasmtime because it depends on diagnostic text.

[Offline evidence](../reference/SEARCH-001-M2-H-OFFLINE.md) covers admission, bounded replies, interruption and cleanup with synthetic guests. Only M2-H / I446 closes. M2, #1392 and #624 stay open. Independent confinement and production integration remain unverified. Live delegation stays NO-GO.
