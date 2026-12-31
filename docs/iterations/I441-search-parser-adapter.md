# I441 Offline Search parser adapter

> Document status: Complete
> Published plan date: 2026-12-30
> Planned objective: Exercise a shared private adapter against independent offline expectations.
> Baseline rule: Preserve this objective. Different work requires a new iteration.
> MVP deliverable: Two runnable Rust conformance targets and a drift report.

[SEARCH-001-M2-G](../backlog/active/SEARCH-001-M2-G-parser-adapter.md) · [#1392](https://github.com/wjhuang88/talos/issues/1392)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | SEARCH-001-M2-G private offline parser adapter design and conformance |
| Claimed At | 2026-12-30 |
| Source Issue | #1392 |
| Governance Claim PR | #1606 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | On 2026-12-30 the maintainer authorized design, claim proposal and independent review only. The maintainer subsequently authorized activation and offline development, then #1625 and I441 closeout on 2026-12-31. |
| Implementation PR | #1625 |
| Last Updated | 2026-12-31 |
| Handoff / Release Condition | Record both consumers' results, mismatches and remaining integration gaps, or release with a blocker. Live delegation stays NO-GO. |

Claim #1606 activated I441 at `ee1c2c9f`.

## Acceptance

- Two test consumers exercise one private adapter against all 39 frozen I414 cases. Preserve independent expected values and the old model. Demonstrate a negative control that fails when correlation or admission is broken.
- Verify negotiated frames, exact typed outcomes, denied calls, per-invocation reservations, single-use IDs and post-call invalidation. Distinguish rejected operation tags from actual external effects.
- Synthetic bytes only. No production dispatch, public ABI, package changes, CI edits, network, syscall auditing, provider assignment or M3. M2, #1392 and #624 remain open.

## Selection and dependencies

I435 closed at 2f77c10d. Its built-in checks do not consume guest frames. Preserve I164 and I404 pauses, I249 deferral, I277/I302/I318 review and I324 block. Keep I363, I424, I440 and other published work under existing owners. No overlapping Search PR identified at talos 2f77c10d or talos-plugins 178b1633. Recheck ownership and shared indexes before merge.

## Execution after authorization

Follow the [required reads](../backlog/active/SEARCH-001-M2-G-parser-adapter.md#required-reads) and [design](../proposals/search-offline-parser-adapter.md). Freeze baselines, implement adapter, exercise each consumer independently, then compare. Record checks and gaps. Require independent technical, API and security review and exact-head CI. No user-facing behavior change. Revert the test-only additions to roll back.

## Offline acceptance on 2026-12-31

Completion Commit: `658ca8c8d592ad52be24c3e116ad0013e338a72f`

[Implementation #1625](https://github.com/wjhuang88/talos/pull/1625) merged after independent technical, API and security review of `0d32d8295814a68091aff0d87790a5c5aae3362a`. [CI #6521](https://github.com/wjhuang88/talos/actions/runs/52785313249) passed all 17 executed jobs. The [Windows workspace log](https://github.com/wjhuang88/talos/actions/runs/52785313249/job/163386048740) confirms four tests across two binaries.

Each consumer checked all 39 frozen cases with a shared driver. Both detected wrong correlation, operation misclassification and merged row boundaries in temporary mutations. See [offline evidence](../reference/SEARCH-001-M2-G-OFFLINE.md). Only I441 / M2-G closes. Production integration, confinement and revocation inside CONNECT remain unverified. M2, #1392 and #624 remain open. Live delegation stays NO-GO.
