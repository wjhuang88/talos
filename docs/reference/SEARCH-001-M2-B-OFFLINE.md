# I416 offline WASM observations

**NO-GO for live Search delegation.** [ADR-157](../decisions/157-search-provider-boundary.md) requires independent evidence of confinement. These [test-only probes](../../crates/talos-plugin/src/wasm/search_offline.rs) exercise the existing [invocation machinery](../../crates/talos-plugin/src/wasm/language_execution.rs) on fixed, locally authored modules. There is no production Search loader, installed guest, public ABI or grant. Keep both built-in paths unchanged.

## Replay

Use Rust 1.99.0 with locked dependencies already cached. Run in an isolated offline environment with an independent observer and an outer watchdog. On Linux, from the repository root, use the following commands. The archive feature supplies the existing wasmparser dependency. Without both features the probes are absent. Require seven focused tests and four per I414 consumer. A timeout, an external kill or zero selected tests fails the run.

```sh
cargo test --locked --offline -p talos-plugin --features wasm,archive --lib --no-run
timeout -k 5s 60s cargo test --locked --offline -p talos-plugin --features wasm,archive --lib wasm::language_execution::search_offline:: -- --test-threads=1
timeout -k 5s 180s cargo test --locked --offline -p talos-plugin --features wasm,archive --lib
cargo test --locked --offline -p talos-tools -p talos-plugin-testkit --test i414_search_contract
cargo fmt --all -- --check
cargo clippy --locked --offline -p talos-plugin --features wasm,archive --lib --no-deps -- -D warnings
cargo clippy --locked --offline -p talos-plugin --features wasm,archive --lib --tests --no-deps -- -D warnings
```

## Expected and observed on Linux x86_64

| Probe | Required outcome | Observation |
|---|---|---|
| reject_before_instantiation | Refuse WASI, host dispatch, extra export and start before instance creation | The fixture filter returned the intended structural category for all four. The existing invocation code can run a start function. The filter is test-only and assumes the fixed wrapper exports. |
| replay_local_and_invalid_with_fresh_state | Match [I414](SEARCH-001-M2-A-OFFLINE.md) local and invalid bytes and reject the truncated row | The guest copied the request header and returned a fixed row. The host accepted title a at 25 bytes and rejected 24 bytes as malformed. Each module ran twice with distinct IDs and clean memory. The remaining corpus replay uses the model, not the guest. |
| bound_copies_and_memory_growth | Reject excessive output, invalid offsets and growth beyond the store limit | Length 66 exceeded 65. Both out-of-range descriptors failed before copying. Growth from one page by the full 64 MiB allowance trapped and the page count stayed one. |
| separate_fuel_and_absolute_deadline | Classify exhaustion independently of the timer | The loop exhausted 100,000 fuel. With a larger finite budget it entered the guest and hit the 150 ms deadline. |
| cancellation_stops_only_its_own_store_and_releases_worker | Reject pre-cancellation, interrupt a running loop and preserve a sibling on the same engine | Both cancellations were classified separately from timeout. A guest-written byte confirmed entry before interruption. The sibling returned 42. Engine reference counts returned to baseline after drop, consistent with the guard joining its worker. |
| Two shared negative controls | Detect corpus drift and extra terminal payloads | Both passed. |

The plugin library passed 109 tests. Both I414 consumers passed four each. Formatting and strict library Clippy passed. The additional strict test-target command failed on the existing constant assertion in [Computer native tests](../../crates/talos-plugin/src/archive/native/tests.rs) at line 345. Repeating it on the unmodified activation tree edbb8f75 produced the same sole diagnostic. No lint was disabled.

## Observation limits and recovery

An initial cancellation check inferred guest entry from a reduced fuel count. That condition failed after interruption. After review, a bounded handshake replaced a fixed delay. The store callback signals only after observing the guest marker and checking the original limits. The trigger stops issuing ticks before requesting cancellation. Ten serial focused runs completed normally with seven passes each under an external 15-second limit per process. A separate process sampled Linux task names under the child PID every approximately 2 ms and observed deadline workers in all ten runs. This does not prove absence of leaks on other paths.

The environment denied ptrace for strace and denied access to the child file descriptor directory. No independent system-call evidence of filesystem or network effects was obtained. Do not infer zero sends from missing imports, task samples or synthetic counters. No real external operation was requested. A separate controlled observation environment is required before qualifying any carrier. Proxy revocation, installation, withdrawal, production dispatch and M3 remain outside this investigation. Stop on an unexpected effect or runaway guest and revert the isolated tests through review. Keep M2 and [#1392](https://github.com/wjhuang88/talos/issues/1392) open.
