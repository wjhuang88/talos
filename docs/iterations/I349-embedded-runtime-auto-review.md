# I349: Embedded Runtime Auto review

Status: Active; implementation merged, SDK publication pending.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex |
| Work Slice | #623 / I349 host-configured embedded Auto review under ADR-109 |
| Claimed At | 2026-12-02 |
| Source Issue | #623 |
| Governance Claim PR | #1141 |
| Authorization Mode | Independent review |
| Authorization Evidence | Independent API/security review passed on 765c1ceafdd1f1ea2b619b23329221c3d4001339; CI #5116 passed all 12 jobs. |
| Implementation PR | #1142 (merged) |
| Last Updated | 2026-12-03 |
| Handoff / Release Condition | Implementation merged at 4096be765c85bf535af95d72e76b4fbc6f661932. Record and verify the first crates.io talos-runtime version containing this commit before closing #623. |

## Selection and acceptance

Retain active I324, I334, I339, I340 and I346, review I277, I302 and I318,
planned I249, blocked I329 T3b and paused I164. I342–I345 and I347–I348
are complete. These iterations retain their existing owners.

Deliver the public builder and session controls in talos-runtime and reuse the
shared assessor and final permission admission. Exercise an SDK consumer with
a fake model and counting tool. Verify timeout, budget, invalid output and
manual fallback, zero execution on stale identity or denial, single execution
under duplicate delivery and both revocation orderings. Compare interactive and
embedded semantics and check redaction. Ship a runnable example and update
docs/reference/RUNTIME-SDK-CONTRACT.md with migration and release evidence.

## Implementation evidence

[PR #1142](https://github.com/wjhuang88/talos/pull/1142) merged after independent API/security review and [CI #5116](https://github.com/wjhuang88/talos/actions/runs/47120128350). The named CLI parity test and both embedded SDK integration tests passed with Rust 1.99.0. The SDK contract and approval example on main describe the host configuration and fallback behavior.
