# ADR-148 Interrupt an individual WASM language probe

Status: Proposed for [I399](../iterations/I399-wasm-cancellation.md) under [#1189](https://github.com/wjhuang88/talos/issues/1189). Effective on merge of [#1430](https://github.com/wjhuang88/talos/pull/1430).

## Context

The [standalone Kit](../../crates/talos-plugin-testkit/README.md) already checks a slow module against [the production time and fuel limits](079-rust-language-plugin-guest-buffer-boundary.md). Authors need a separate negative case for withdrawal of an in-flight request. Killing the test process would lose the component diagnostic and the evidence of cleanup.

## Decision

Accept `test --cancel-after-ms N PATH` for a development directory or portable language TBND. Require an ASCII decimal delay from 0 through 499 milliseconds, below the default 500 ms execution limit. Validate the entire input statically first. Zero requests cancellation before guest admission. For a positive value start a separate test cancellation clock immediately before each provider request, after successful admission. Cancel only a request still running. A fast guest can finish first. Stop at the first failure, identify the component on stderr, exit 1 and emit no success report. Keep existing command shapes and release metadata compatible.

Add an opt-in request method to the production `WasmLanguageProvider` accepting a [CancellationToken](https://docs.rs/tokio-util/0.7.19/tokio_util/sync/struct.CancellationToken.html). Return a distinct cancellation outcome without extending the public exhaustive `WasmError` enum. Limit the dependency to WASM support and the Kit. Use the workspace's locked version. The API is synchronous. No signal listener, external tool or async runtime is needed for the check.

Keep the deadline worker and [Wasmtime 48 store callback](https://docs.rs/wasmtime/48.0.1/wasmtime/struct.Store.html#method.epoch_deadline_callback) local to each invocation. Wake the engine on cancellation and keep ticking until the worker can exit. A shared tick may interrupt a store only when its own cancellation or deadline applies. Retain the absolute deadline, fuel, import restrictions, memory limits and panic boundary from before guest start. Avoid periodic wakes for callers without a token. Check cancellation before dispatch and before returning a successful result. Preserve failures that have already completed. Never replay a cancelled call. Wake and join workers even on early exits.

## Limits and recovery

The exercise covers guest execution. File access, compilation, initial ABI admission for positive delays and native helpers are outside that clock. Epoch checks and scheduling give no real-time guarantee. Exercise a looping fixture and a successful control in release qualification. Require explicit readiness in the shared runtime test and verify cleanup, isolation and normal errors. Keep application activation and user cancellation policies separate. On regression withdraw the option before shipment and keep the original API.
