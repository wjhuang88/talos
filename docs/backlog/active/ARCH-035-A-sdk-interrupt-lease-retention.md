# ARCH-035-A SDK standalone interrupt lease retention

Status: Active upon merge of #1335

Source: [GitHub Issue #1305](https://github.com/wjhuang88/talos/issues/1305)

Parent: [ARCH-035 / #897](ARCH-035-behavior-preserving-host-composition.md), [I334](../../iterations/I334-arch-035-e3a-cli-sdk-host-parity.md). Independent [I377](../../iterations/I377-session-lease-release.md) work takes effect only on main after #1335. Existing I334 E3a claim #995 remains unchanged.

## Evidence

[CI #5699 attempt 1](https://github.com/wjhuang88/talos/actions/runs/49103462198/attempts/1), macOS job 151047376120, exact head `4ec4254d066957ab6fb9012db3e95008a5fd5c23`: `i334_sdk_durable_standalone_interrupt` failed immediate lease reacquisition after successful shutdown at lib.rs:5267 (WouldBlock). Attempts 2 and 3 passed 12/12; root cause not established. [#1303](https://github.com/wjhuang88/talos/pull/1303) independently accepted CLI sibling receipt isolation, not a fix for this defect.

## Investigation and acceptance

- Distinguish direct durable and explicit local-profile bindings; collect bounded native macOS evidence in isolated and parallel runs.
- Investigate surviving lease holders and transient descriptor inheritance as hypotheses only. Preserve original failure and avoid logging secrets or transcript contents.
- Preserve immediate lease reacquisition, exclusive runtime custody and cancellation/terminal persistence. No sleeps, retry masking or weakened assertions.
- Require the I377 regression, implementation and native acceptance gates before closure. Any production implementation requires separate applicable authorization, independent technical/security review, exact-head native CI and CAS.
- Keep I334 open until reviewed disposition. No Completion Commit or production authority is asserted.

[Native investigation](https://github.com/wjhuang88/talos/issues/1305#issuecomment-7723412867) on e9b6d7cfc524cdd0c7b7057096521aa052e51136 remains REPRODUCED BUT UNRESOLVED. See I377 for evidence, release contract, validation and documentation targets. Implementation starts from the claim merge or later. Independent review and maintainer authorization remain outstanding.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | ARCH-035-A / I377 final Session runtime lease release and immediate reacquisition across both SDK interrupt paths |
| Claimed At | 2026-12-15 |
| Source Issue | #1305 |
| Governance Claim PR | #1335 |
| Authorization Mode | Independent review |
| Authorization Evidence | #1335 requires independent technical and security review, exact-head CI and maintainer authorization before merge |
| Implementation PR | Not started |
| Last Updated | 2026-12-15 |
| Handoff / Release Condition | Reviewed implementation on main with native three-platform evidence, owner closure and I334 handoff |
