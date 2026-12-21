# I399 Cancel a WASM language probe

Status: Complete

Completion Commit: 336ff24ce0bef5598b92e6215f4032054a12f2ca

[PLUGIN-002-Z](../backlog/active/PLUGIN-002-Z-wasm-cancellation.md) under [#1189](https://github.com/wjhuang88/talos/issues/1189) covers [ADR-148](../decisions/148-wasm-cancellation.md). The claim and decision took effect in #1430.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-Z cancel a WASM language probe and verify isolation in the host and standalone Kit |
| Claimed At | 2026-12-19 |
| Source Issue | #1189 |
| Governance Claim PR | #1430 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1430](https://github.com/wjhuang88/talos/pull/1430) established the claim and activation at `63544113`. [#1431](https://github.com/wjhuang88/talos/pull/1431) records independent technical, security and API review of `eaee073b` and the separate maintainer decision after all 17 checks passed. |
| Implementation PR | #1431 |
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

## Candidate on 2026-12-19

The original Kit printed usage for the cancellation case. The new command uses a separate timer after admission and the host checks only the current request token. The runtime test waits for a real Wasmtime callback before cancellation and checks that the worker released the shared engine. A completed allocator trap keeps its identity. The public `WasmError` and existing calls retain their signatures and behavior.

The locked plugin and Kit test run passed 133 tests. Strict Clippy, the MSVC cross-check including tests and 12 release script tests passed. The Kit's normal Talos dependencies remain core, permission, plugin and text. The new dependency edges reuse locked `tokio-util` 0.7.19. The SDK fixture lockfile tracks the optional WASM edge.

With networking disabled, an empty PATH and a disposable home, the Linux development Kit validated, cancelled at zero and then verified four unchanged TBND files from [plugin CI](https://github.com/wjhuang88/talos-plugins/actions/runs/50448802505). The Rust and Python inputs each cover 0.3.0 and 0.3.1. The build record SHA-256 is `006ca970f3bb55616fff8fb0e71e1c8af320a611aacc4013edc9888a48c61e48`. Require full preflight, independent review, native CI and downloaded Kit checks before closure.

## Acceptance on 2026-12-19

[Implementation #1431](https://github.com/wjhuang88/talos/pull/1431) merged [`eaee073b`](https://github.com/wjhuang88/talos/commit/eaee073b98f3e92a0c1299cffc286e5582ebf1a9) at [`336ff24c`](https://github.com/wjhuang88/talos/commit/336ff24ce0bef5598b92e6215f4032054a12f2ca). The reviewed tree `6d2eecad7b68698a5d4d24b0606da77387576cd8` matched the actual merge. [Workspace CI](https://github.com/wjhuang88/talos/actions/runs/50452949486) passed all 12 jobs. Both governance checks passed with two pre-existing Search warnings. The local locked preflight passed 6,245 tests with one existing ignored test. The independent review confirmed per-store cancellation, deadline priority, worker cleanup and compatibility of the existing API.

All five [standalone Kit jobs](https://github.com/wjhuang88/talos/actions/runs/50452949493) passed. The debug executable exceeded the native fixture size limit. The optimized Linux build qualified with that limit intact. Each downloaded ZIP matched its GitHub digest. All five binary and JSON pairs matched the candidate commit. The Linux x86_64 musl executable with SHA-256 `69fb9e4dd74e4f7f933e01489f3aae2bce61ac0799f51ccd3d0d10124bdaa7e3` passed validation, zero-delay cancellation and subsequent verification of the four [candidate inputs](#candidate-on-2026-12-19) offline with an empty PATH. The files stayed byte-identical. The published preview predates this option.
