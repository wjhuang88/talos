# ARCH-035-A SDK standalone interrupt lease retention

Status: Intake / Unclaimed

Source: [GitHub Issue #1305](https://github.com/wjhuang88/talos/issues/1305)

Parent: [ARCH-035 / #897](ARCH-035-behavior-preserving-host-composition.md), [I334](../../iterations/I334-arch-035-e3a-cli-sdk-host-parity.md). Separate documentary owner for the defect, not a new active claim. Existing I334 E3a claim #995 remains unchanged.

## Evidence

[CI #5699 attempt 1](https://github.com/wjhuang88/talos/actions/runs/49103462198/attempts/1), macOS job 151047376120, exact head `4ec4254d066957ab6fb9012db3e95008a5fd5c23`: `i334_sdk_durable_standalone_interrupt` failed immediate lease reacquisition after successful shutdown at lib.rs:5267 (WouldBlock). Attempts 2 and 3 passed 12/12; root cause not established. [#1303](https://github.com/wjhuang88/talos/pull/1303) independently accepted CLI sibling receipt isolation, not a fix for this defect.

## Investigation and acceptance

- Distinguish direct durable and explicit local-profile bindings; collect bounded native macOS evidence in isolated and parallel runs.
- Investigate surviving lease holders and transient descriptor inheritance as hypotheses only. Preserve original failure and avoid logging secrets or transcript contents.
- Preserve immediate lease reacquisition, exclusive runtime custody and cancellation/terminal persistence. No sleeps, retry masking or weakened assertions.
- Establish causal evidence or document bounded investigation and explicit maintainer disposition. Any production implementation requires separate applicable authorization, independent technical/security review, exact-head native CI and CAS.
- Keep I334 open until reviewed disposition. No Completion Commit or production authority is asserted.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Unclaimed |
| Responsible Actor | Not assigned |
| Executing Agent | Not assigned |
| Work Slice | Investigate intermittent macOS SDK lease retention after standalone interrupt; no overlapping implementation claim |
| Claimed At | Not applicable |
| Source Issue | #1305 |
| Governance Claim PR | Not applicable |
| Authorization Mode | Not applicable |
| Authorization Evidence | Not applicable |
| Implementation PR | Not started |
| Last Updated | 2026-12-14 |
| Handoff / Release Condition | Reviewed causal evidence or explicit bounded-investigation disposition; separate implementation authorization if required. |
