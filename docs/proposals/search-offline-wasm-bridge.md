# Offline Search WASM bridge

> Document status: Proposed

[I446](../iterations/I446-search-wasm-bridge.md) · [ADR-157](../decisions/157-search-provider-boundary.md) · [I441 closeout](https://github.com/wjhuang88/talos/issues/1392#issuecomment-8241913771)

## Decision requested

Exercise the [I441 adapter](../../tests/fixtures/search-contract/adapter/mod.rs) with a guest executed by the [I416 test harness](../../crates/talos-plugin/src/wasm/search_offline.rs). Keep the existing Wasmtime runtime and its protections unchanged. Only compile the bridge in talos-plugin library tests with wasm and archive enabled. Use locally authored, fixed synthetic fixtures and no ambient imports. Do not load an installed package, expose a provider or send real input.

## One invocation

1. Use the existing test filter for fixed modules. Reject imports, start sections and unexpected exports. Verify memory and probe signatures before instantiation. A compiled module may be reused. Count instantiation attempts separately from probe calls and successful results.
2. Factor the private adapter around one fallible callback path. Preserve the current parse interface for both I441 consumers by wrapping their infallible callback. Use a generic failure type so the adapter depends on neither Wasmtime nor talos-plugin. Negotiate and check the gate, input, ID and remaining steps before the callback. Consume one ID and one step immediately before entry. Only the callback may construct an instance.
3. Create a fresh store and instance per admitted request. Use the original absolute deadline and cancellation token. Pass only remaining time to an API accepting a duration. Never extend the deadline across retries. Keep the fixture tick gate distinct from runtime time and fuel. Validate and copy at most 36 request bytes. Check a guest marker for actual entry and a clean state on the next invocation.
4. Call the typed probe. Reuse bounded range validation and copy at most 65 returned bytes before decoding. Reject invalid ranges and oversized lengths before allocation. Check execution limits after return and recheck host state before admission. Preserve typed host, execution and frame errors. A stopped host takes precedence over any reply. Retain the execution category separately when both fail. Never encode a trap as an empty reply. Never retry automatically, refund or reuse the ID.
5. Drop every store and join every test worker, including on error. Synchronize in-flight cancellation with a guest entry marker using the existing bounded I416 mechanism. Verify an independent sibling still runs and retained engine references return to baseline. Stop on any hang, unexplained effect or required production change.

## Verification

| Probe | Expected observation |
|---|---|
| Conflict, incompatible version, denied or stopped gate, oversized input, replay, exhausted allowance | No new instance or probe. No additional reservation |
| Valid row, two distinct IDs | Fresh instances, exact header and correlation, one admitted synthetic row each |
| Truncation, wrong ID, prohibited operation | Typed rejection, no accepted output or follow-up. A rejected operation is not a send |
| Out-of-range pointer, length 66, memory growth refusal, trap | No partial acceptance. Distinguish failed growth from a trap and prove cleanup |
| Fuel exhaustion, absolute timeout, cancellation after entry | Confirm entry, classify each cause independently, release worker and preserve sibling |
| Revocation after return | Discard valid bytes. A fresh ID still fails while revoked |

Run with cached locked dependencies under the existing [I416 procedure](../reference/SEARCH-001-M2-B-OFFLINE.md). Compare selected counts with the test list. A zero selection, watchdog kill or missing required feature is inconclusive. Preserve the existing controls. Do not change CI to manufacture coverage.

```sh
cargo test --locked --offline -p talos-plugin --features wasm,archive --lib --no-run
timeout -k 5s 60s cargo test --locked --offline -p talos-plugin --features wasm,archive --lib -- search_offline --test-threads=1
cargo test --locked --offline -p talos-tools --test i414_search_contract --test i423_search_dispatch --test i441_search_adapter
cargo test --locked --offline -p talos-plugin-testkit --test i414_search_contract --test i441_search_adapter
```

Record only case identifiers, outcome categories, counts, toolchain, features and evidence gaps. Negative control: temporarily admit a mismatched reply ID and require the integration test to fail. Restore before submission. Do not claim that all 39 vectors crossed WASM. Internal counters cannot prove confinement. Independent observation remains unresolved outside SEARCH. Production integration, proxy revocation and any public contract remain separate decisions. Live delegation stays NO-GO.
