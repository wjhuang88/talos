# ARCH-035-A SDK standalone interrupt lease retention

Status: Complete

Completion Commit: 7a2f79fdb59771ea8a0ba4e684e8bb6f88cd5f4f

Source: [GitHub Issue #1305](https://github.com/wjhuang88/talos/issues/1305)

Parent: [ARCH-035 / #897](ARCH-035-behavior-preserving-host-composition.md), [I334](../../iterations/I334-arch-035-e3a-cli-sdk-host-parity.md). Independent [I377](../../iterations/I377-session-lease-release.md) became effective on main through [#1335](https://github.com/wjhuang88/talos/pull/1335). Existing I334 E3a claim #995 remains unchanged.

## Evidence

[CI #5699 attempt 1](https://github.com/wjhuang88/talos/actions/runs/49103462198/attempts/1), macOS job 151047376120, exact head `4ec4254d066957ab6fb9012db3e95008a5fd5c23`: `i334_sdk_durable_standalone_interrupt` failed immediate lease reacquisition after successful shutdown at lib.rs:5267 (WouldBlock). Attempts 2 and 3 passed 12/12; root cause not established. [#1303](https://github.com/wjhuang88/talos/pull/1303) independently accepted CLI sibling receipt isolation, not a fix for this defect.

A [second macOS failure](https://github.com/wjhuang88/talos/actions/runs/49280020945/job/151622023640) on main `b5faf6b01f289053fde60251b55d2d40d34fc516` hit the same assertion. [CI #5771](https://github.com/wjhuang88/talos/actions/runs/49432242586) passed on `1bdb9bca69d11b28c7f29ddae7adc5cdae60f0aa`. Both interrupt paths subsequently failed in native macOS experiments. No observation identifies the holder in either historical CI job.

## Investigation and acceptance

- Distinguish direct durable and explicit local-profile bindings; collect bounded native macOS evidence in isolated and parallel runs.
- Investigate surviving lease holders and transient descriptor inheritance as hypotheses only. Preserve original failure and avoid logging secrets or transcript contents.
- Preserve immediate lease reacquisition, exclusive runtime custody and cancellation/terminal persistence. No sleeps, retry masking or weakened assertions.
- Require the I377 regression, implementation and native acceptance gates before closure. Any production implementation requires separate applicable authorization, independent technical/security review, exact-head native CI and CAS.
- Keep parent disposition with the I334 owner under #995.

[Native investigation](https://github.com/wjhuang88/talos/issues/1305#issuecomment-7723412867) on e9b6d7cfc524cdd0c7b7057096521aa052e51136 remains REPRODUCED BUT UNRESOLVED for historical CI. The [controlled SDK experiment](https://github.com/wjhuang88/talos/issues/1305#issuecomment-7725537983) reproduced the failure across both interrupt paths and both bindings while a real child held the inherited descriptor. See [I377](../../iterations/I377-session-lease-release.md) for the release decision, verification and residuals.

## Delivery

[#1349](https://github.com/wjhuang88/talos/pull/1349) merged on 2026-12-15. ARCH-035-A is Complete / Closed on publication of this record. Both standalone interrupt and interrupt-mode shutdown retain exclusive custody during terminal persistence and ordered cleanup. Successful shutdown verifies release by the final legitimate owner. A surviving worker or unconfirmed unlock yields an incomplete report. A new owner can win the race after release.

The [native results](https://github.com/wjhuang88/talos/issues/1305#issuecomment-7729966787) verify both original interrupt tests on Linux, Windows and macOS with direct durable and explicit custom local-profile bindings. The [controlled comparison](https://github.com/wjhuang88/talos/issues/1305#issuecomment-7727568567) changed all four pre-exec first attempts on macOS from WouldBlock to success. All 200 pressure observations succeeded on the first attempt. Historical holder attribution remains unresolved. Parent #897 stays open under I334.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | ARCH-035-A / I377 final Session runtime lease release and immediate reacquisition across both SDK interrupt paths |
| Claimed At | 2026-12-15 |
| Source Issue | #1305 |
| Governance Claim PR | #1335 |
| Authorization Mode | Independent review |
| Authorization Evidence | #1335 merged at 86897df43bcc06c97c2ba76fe6b9b46b6e3910f1 after review 7726564951, CI 49468066905, decision 7724699923 and CAS 7726716656. [#1349](https://github.com/wjhuang88/talos/pull/1349) passed [I334 technical and security review](https://github.com/wjhuang88/talos/pull/1349#issuecomment-7729640652), [target review](https://github.com/wjhuang88/talos/pull/1349#issuecomment-7729645450) and [CI #5817](https://github.com/wjhuang88/talos/actions/runs/49497371504). The [maintainer decision](https://github.com/wjhuang88/talos/pull/1349#issuecomment-7730198223) covered only the implementation head. [Final CAS](https://github.com/wjhuang88/talos/pull/1349#issuecomment-7730219298) passed. |
| Implementation PR | #1349 |
| Last Updated | 2026-12-15 |
| Handoff / Release Condition | I377 delivered the lease fix on main. I334 retains #897 and parent acceptance under #995. |
