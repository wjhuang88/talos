# I446 Offline Search WASM bridge

> Document status: Active
> Published plan date: 2026-12-31
> Planned objective: Verify the private parser contract across the existing offline WASM test boundary.
> Baseline rule: Preserve this objective. Different work requires a new iteration.
> MVP deliverable: A feature-gated Rust test suite and a sanitized observation matrix.

[SEARCH-001-M2-H](../backlog/active/SEARCH-001-M2-H-wasm-bridge.md) · [#1392](https://github.com/wjhuang88/talos/issues/1392)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | SEARCH-001-M2-H private offline Search adapter and WASM invocation tests |
| Claimed At | 2026-12-31 |
| Source Issue | #1392 |
| Governance Claim PR | #1637 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | On 2026-12-31 the maintainer authorized the design, claim proposal and independent review. Governance merge and implementation require separate authorization. |
| Implementation PR | Not started |
| Last Updated | 2026-12-31 |
| Handoff / Release Condition | Record bounded offline results and remaining gaps, or document the blocker and release the claim. Keep live delegation NO-GO. |

Activation requires merge of [#1637](https://github.com/wjhuang88/talos/pull/1637). No implementation before activation and authorization.

## Acceptance

- Connect the existing I441 private adapter to actual I416 test invocations. Prove that denied, revoked, cancelled, expired and over-budget requests create no instance and make no guest call. Include a valid fresh-instance control.
- Separate execution failures from invalid replies. Exercise bounded copies, correlation, forbidden operations, fuel, memory, deadline, in-flight cancellation, trap cleanup and sibling isolation. Reject late success and never refund a consumed ID or reservation.
- Keep I414, I416, I423 and I441 controls. Report actual executed counts and unsupported cases. No production wiring, new dependency, manifest, public ABI, CI edit, syscall audit, credentials, provider request, network or M3. M2, #1392 and #624 stay open.

## Selection and dependencies

At talos f041f86a, I441 closed in #1634. I416 uses I414 for its guest replay. I441 checks a byte callback without creating a guest. Preserve I164 and I404 pauses, I249 deferral, I277/I302/I318 review and I324 block. Leave I363 and I445 with their owners. Retain other published plans. No competing Search PR identified in talos or talos-plugins (6646b787). No receiving assignment. Recheck ownership and shared indexes before merge.

## Execution after authorization

Read the [owner references](../backlog/active/SEARCH-001-M2-H-wasm-bridge.md#required-reads). Establish control counts, implement the test-only bridge and run the [verification plan](../proposals/search-offline-wasm-bridge.md#verification). Record failures and gaps before independent technical, API and security review and exact-head CI. No user-facing behavior change. Revert the test-only changes to roll back.
