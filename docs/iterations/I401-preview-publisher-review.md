# I401 Review developer applications for the first language previews

Status: Complete

Completion Commit: a4846cdefc5c868303d6ef8d26e0b049cd864cd7

[PLUGIN-002-AB](../backlog/active/PLUGIN-002-AB-preview-publisher-review.md) and [ADR-150](../decisions/150-preview-publisher-review.md) take effect only on #1436 merge. Deliver a runnable offline maintainer command for the two initial applications. This is release infrastructure only. The installed Talos CLI and its trust table do not consume these decisions.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-AB review initial language developer preview applications and record local decisions |
| Claimed At | 2026-12-20 |
| Source Issue | #1189 |
| Governance Claim PR | #1436 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1436](https://github.com/wjhuang88/talos/pull/1436) took effect at `1490235f`. [#1437](https://github.com/wjhuang88/talos/pull/1437) records independent technical, security and API review of `71f4db10` and the sole maintainer’s authorization to merge after all 17 checks and final review. |
| Implementation PR | #1437 |
| Last Updated | 2026-12-21 |
| Handoff / Release Condition | Verify both IDs with isolated public proofs, concurrent use, rejection, grant and revocation tests and record the operator procedure. Leave host trust empty. |

## Inventory and scope

At `1835ec99` the 392 numbered iteration documents retain paused I164, planned and deferred I249, I277, I302 and I318 in Review for visual, Windows and keyboard evidence, and active I324 with its Git decision blocked. Keep I334 (#1381), I340 (#1089), I359, I360, I362 and I363 with the SDK, provider, Computer and Git owners. No separate Blocked header. I400 is complete. Provider #1429 remains separate. No other active work or open PR owns this review command.

Use the [roadmap](../roadmap/IMPLEMENTATION-ROADMAP.md) and [required reads](../backlog/active/PLUGIN-002-AB-preview-publisher-review.md#required-reads). The maintainer selected a trusted developer workstation. Independent device recovery remains outstanding. The operator must authenticate the applicant and origin and check the root fingerprint separately. Work mode is Standard. Use a separate worktree from the effective claim merge and run isolated fixtures only. Never send signing secrets, publisher history or private review records to GitHub. Keep public evidence and status with #1189. The plugin repository owns signing and its independent deployment approval.

## Verification

1. Implement the opt-in Rust reviewer and `review_language_publisher` example. Run the executable with Rust and Python roots and separately prepared external signatures. Verify the exact signed message, time window, key separation, concurrent submissions, changed root, threshold, replay, partial writes, decision conflicts, expiration and revocation. Confirm no grant from proof alone.
2. Document the commands, evidence and limits in [offline Bundles](../reference/OFFLINE-BUNDLES.md). Run locked focused tests, strict Clippy, [Windows cross-check](../sop/LOCAL-DEV.md) including tests, pinned workspace preflight, both governance checks and applicable native CI. Require independent technical, security and API review. Check the published Talos CLI still reports no recognized publisher under disposable roots.
3. On failure preserve the review directory and suspend new approvals. Keep production recognition, online services, future rotations and distribution of revocations with #1189. No real grant or publication is authorized by this assignment.

## Review evidence on 2026-12-20

[Claim #1436](https://github.com/wjhuang88/talos/pull/1436) took effect at [1490235f](https://github.com/wjhuang88/talos/commit/1490235f6005a0561873b83465cd102d92f19f99). The [maintainer command](../reference/OFFLINE-BUNDLES.md#review-a-preview-publisher-offline) now checks the first two applications with a single private journal, independent head and separate grant and revocation decisions. It has no connection to the installed trust table.

On Linux x86_64 the opt-in package suite passed 191 tests, including seven new reviewer cases. Strict Clippy and the locked Windows MSVC cross-check included tests and examples. In two network-isolated runs with an empty executable search path, an independent external signer reconstructed both challenges. Each language order produced eight records. Wrong pins, an extra signed newline, reused proofs, stale decisions and repeat grants failed. Revoking one grant preserved the other. These used disposable keys, simulated decisions and temporary stores only.

Require the workspace preflight, both governance validators, applicable native CI, independent technical, security and API review, and final merge checks. Record the implementation PR and acceptance in the closure. Keep real grants, production recognition and publication separate under #1189 and [plugin #80](https://github.com/wjhuang88/talos-plugins/issues/80).

## Acceptance on 2026-12-21

[Implementation #1437](https://github.com/wjhuang88/talos/pull/1437) merged [71f4db10](https://github.com/wjhuang88/talos/commit/71f4db1067420aaa94f2823736841a3c8f271188) at [a4846cde](https://github.com/wjhuang88/talos/commit/a4846cdefc5c868303d6ef8d26e0b049cd864cd7). The reviewed tree `59badffdafc9e33f4e769105e4a9b92e5825b545` matched the merge. The locked preflight passed 6,260 tests and both governance validators. Independent technical, security and API review covered the challenge, thresholds, expiration, locked decisions, tests and empty installed table. The sole maintainer authorized the merge separately.

All 12 [workspace checks](https://github.com/wjhuang88/talos/actions/runs/50635920130) and five [Test Kit builds](https://github.com/wjhuang88/talos/actions/runs/50635920340) passed. The five downloaded archives matched the reported digests, executables, platforms and source records. Offline with an empty PATH, the Linux x86_64 musl Kit verified nine [plugin build inputs](https://github.com/wjhuang88/talos-plugins/actions/runs/50598062168) and reproduced the published Kit’s validate, test and verify outputs for both 0.3.0 candidates. [Main CI](https://github.com/wjhuang88/talos/actions/runs/50642734144) passed its six applicable jobs.

Under separate maintainer decisions the operator rechecked the GitHub identities and full fingerprints for the [Rust](https://github.com/wjhuang88/talos/issues/1189#issuecomment-7888428801) and [Python](https://github.com/wjhuang88/talos/issues/1189#issuecomment-7888429650) applications. For each ID two distinct targets keys signed a locally reconstructed, single-use challenge. The reviewer rejected replay and reported verified before the separate grant. The operator read both grants back against the same latest independently retained journal digest. Keep that history private.

The [host handoff](../backlog/active/PLUGIN-002-official-bundle-delivery.md#independent-publisher-intake) records the later deployed previews. The installed publisher table remains empty. This closes I401 only.
