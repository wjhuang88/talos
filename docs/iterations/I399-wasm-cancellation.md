# I399 Cancel a WASM language probe

Status: Active on merge of #1430

[PLUGIN-002-Z](../backlog/active/PLUGIN-002-Z-wasm-cancellation.md) under [#1189](https://github.com/wjhuang88/talos/issues/1189) covers [ADR-148](../decisions/148-wasm-cancellation.md). This proposal gives plugin authors a runnable cancellation check. The assignment and decision take effect together on merge.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-Z cancel a WASM language probe and verify isolation in the host and standalone Kit |
| Claimed At | 2026-12-19 |
| Source Issue | #1189 |
| Governance Claim PR | #1430 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1430](https://github.com/wjhuang88/talos/pull/1430) proposes the claim and activation. Require independent technical, security and API review, both governance validators, applicable CI and a separate maintainer decision on the reviewed change. |
| Implementation PR | Not started |
| Last Updated | 2026-12-19 |
| Handoff / Release Condition | Verify a cancelled probe, concurrent isolation, cleanup and subsequent success with the standalone Kit and production execution boundary. |

## Inventory and dependencies

At `a789d2ba` the inventory covered 390 numbered iterations. Keep I164 paused and I249 deferred in Planned. I277, I302 and I318 stay in Review for visual, Windows and keyboard evidence. Retain the blocked Git decision in active I324. No separate Blocked header was present. Preserve SDK I334 (#1381), provider I340 (#1089), Computer I359, I360 and I362 and Git I363 with their current owners. I398 closed in #1426. External #1429 addresses a provider stream issue. None covers this check.

Follow the [roadmap](../roadmap/IMPLEMENTATION-ROADMAP.md) and [required reads](../backlog/active/PLUGIN-002-Z-wasm-cancellation.md#required-reads). The standalone Kit and bounded language provider are available. A production signing root is unnecessary for these development fixtures. Verify both target-branch claims before creating an implementation branch.

## Delivery and verification

1. Add a failing cancellation case for the standalone Kit. Exercise the [shared language boundary](../../crates/talos-plugin/src/wasm.rs) with a pre-cancelled input and an in-flight interruption. Use a synchronization point to prove a live guest, guard against a hang and verify a healthy peer on the same engine. Preserve the original timeout and fuel tests.
2. Document the option, limits and expected failures in [the Kit guide](../../crates/talos-plugin-testkit/README.md). Exercise directory and TBND paths, error identity, zero success output, argument rejection, unchanged inputs and normal completion. Qualify the packaged executable on all five Kit targets. Recheck the dependency tree, SDK lockfile, both guest packages and the local offline path.
3. Run the pinned format, locked targeted tests, strict Clippy, [MSVC cross-check](../sop/LOCAL-DEV.md) including tests, both validators and `./scripts/release_preflight.sh`. Require independent security, technical and API review, native CI, downloaded artifact verification and a final merge check. Record the evidence here and in the Story.

On regression withdraw the opt-in path and its qualification before publication. Preserve the existing bounded entry points. Production cancellation integration, live helper supervision and the next release stay with their respective owners under #1189.
