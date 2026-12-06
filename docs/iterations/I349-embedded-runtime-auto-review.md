# I349: Embedded Runtime Auto review

Status: Complete.

Completion Commit: 4096be765c85bf535af95d72e76b4fbc6f661932

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex |
| Work Slice | #623 / I349 host-configured embedded Auto review under ADR-109 |
| Claimed At | 2026-12-02 |
| Source Issue | #623 |
| Governance Claim PR | #1141 |
| Authorization Mode | Independent review |
| Authorization Evidence | Independent API/security review passed on 765c1ceafdd1f1ea2b619b23329221c3d4001339; CI #5116 passed all 12 jobs. |
| Implementation PR | #1142 (merged) |
| Last Updated | 2026-12-05 |
| Handoff / Release Condition | Implementation merged at 4096be765c85bf535af95d72e76b4fbc6f661932. Published SDK verified: talos-runtime 0.11.5. Issue closure follows closeout merge. |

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

## SDK publication evidence (2026-12-05)

The maintainer supplied terminal evidence from direct crates.io archive downloads: 0.11.3 and 0.11.4 returned HTTP 404; 0.11.5 downloaded and extracted successfully. Its src/lib.rs contains `pub struct RuntimeAutoEvaluator` at line 700 and `pub fn auto_evaluator` at line 1526. This is maintainer-observed evidence, not an Agent-executed download or consumer build. 0.11.5 is the first confirmed published version in the checked range. Use `talos-runtime = "=0.11.5"`; downstream product integration remains separate. [Published crate](https://crates.io/crates/talos-runtime/0.11.5).
