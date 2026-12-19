# PLUGIN-002-Z Interrupt a language probe in the standalone Test Kit

Status: Complete

Completion Commit: 336ff24ce0bef5598b92e6215f4032054a12f2ca

[Official delivery](PLUGIN-002-official-bundle-delivery.md#stage-0-test-kit-and-language-extraction-baseline) under [#1189](https://github.com/wjhuang88/talos/issues/1189) requires a reproducible WASM cancellation case shared with the host. [Existing qualification](PLUGIN-002-B-testkit-distribution.md#development-directory-qualification-on-2026-12-14) proves the fuel and time bounds. Authors also need to distinguish a cancelled request from a failed or slow plugin.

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

## Deliverable and acceptance

[ADR-148](../../decisions/148-wasm-cancellation.md) and [I399](../../iterations/I399-wasm-cancellation.md) cover opt-in cancellation during WASM language execution. The claim took effect in #1430.

| Given | When | Expected outcome |
|---|---|---|
| A verified directory or portable TBND | An author runs `test --cancel-after-ms 0 PATH` | Cancel before the first guest call. Report the affected component on stderr, exit 1 and print no success record. Static errors still take precedence. |
| A guest looping in the language request | The author requests cancellation after admission with a short positive delay | Stop the pending probe with the same cancellation diagnostic. A fuel error, timeout or killed process fails this check. Skip any remaining components. |
| A cancelled invocation shares an engine with a healthy one | The second invocation runs and a fresh request follows | Only the selected invocation is cancelled. Use the same fixture through the library and Kit. Verify worker cleanup and the next successful request. |
| A normal or malformed input | A caller uses existing commands or supplies a malformed cancellation option | Preserve existing reports and limits. Reject invalid arguments before file access. |

Keep the Kit offline. Preserve existing public signatures, error variants, guest ABI and release record. Exclude native processes, user profiles, signal handling, changes to production callers, automatic activation and publication. [Plugin #4](https://github.com/wjhuang88/talos-plugins/issues/4) retains the guest builds.

## Required Reads

Read [the Test Kit contract](../../proposals/PLUGIN-002-official-delivery-contract.md#test-kit-and-release-acceptance), [ADR-079](../../decisions/079-rust-language-plugin-guest-buffer-boundary.md), [the execution boundary](../../../crates/talos-plugin/src/wasm/language_execution.rs) and [the author guide](../../../crates/talos-plugin-testkit/README.md).

## Candidate on 2026-12-19

The [Kit guide](../../../crates/talos-plugin-testkit/README.md#cancel-a-language-probe) describes the option. The [archive tests](../../../crates/talos-plugin-testkit/tests/archive.rs) exercise the same looping module through the public provider and the Kit. The command returns 1 with a component diagnostic and empty stdout. Damage in the second component still takes priority over zero-delay cancellation. A fast probe returns the same report as `verify`.

The [shared runtime tests](../../../crates/talos-plugin/src/wasm/language_execution.rs) cover a running guest, an unaffected store on its engine, timer cleanup and deadline priority. [I399](../../iterations/I399-wasm-cancellation.md#candidate-on-2026-12-19) records local validation. Keep #1189 open for delivery and the other carriers.

## Acceptance on 2026-12-19

[Implementation #1431](https://github.com/wjhuang88/talos/pull/1431) merged [`eaee073b`](https://github.com/wjhuang88/talos/commit/eaee073b98f3e92a0c1299cffc286e5582ebf1a9) at [`336ff24c`](https://github.com/wjhuang88/talos/commit/336ff24ce0bef5598b92e6215f4032054a12f2ca). [I399](../../iterations/I399-wasm-cancellation.md#acceptance-on-2026-12-19) records the concurrent cancellation, all 17 checks, downloaded Kit files and offline controls. This option is available in source builds. Delivery of a new binary remains with the release owner.
