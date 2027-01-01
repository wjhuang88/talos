# SEARCH-001-M2-H offline observations

[I446](../iterations/I446-search-wasm-bridge.md) · [Verification plan](../proposals/search-offline-wasm-bridge.md#verification)

## Local scope

Rust 1.99.0, Wasmtime 48.0.1, local synthetic modules only. The focused
offline crate compiled the Search tests with the extracted invocation,
memory-range and runtime code, Wasmtime enabled directly and archive enabled.
The test list and serial run selected 14 tests (7 existing and 7 bridge).
All 14 passed within the 60-second watchdog.

Standalone Rust test binaries passed 28 tests with warnings denied.
The tools suite ran I414 (4), I423 (14) and I441 (4). The testkit suite
ran I414 (4) and I441 (2). These counts include shared controls.

## Bridge observations

| Case | Observed outcome |
|---|---|
| Wrong exports | Signature rejection before any instance attempt or call |
| Admission | 8 rejected cases, 0 reservations, 0 instance attempts, 0 calls |
| Fresh stores and revocation | 3 entries, 2 accepted rows, 1 late result discarded, next ID blocked |
| Guest replies | Truncated, mismatched and prohibited replies rejected separately, 1 rejected operation |
| Copy and execution | Length 66, invalid range, refused growth and trap classified separately |
| Interruption | Fuel, deadline and cancellation observed after entry. Sibling completed after cancellation |
| Concurrent stop | Host cancellation retained the underlying trap |

For each copy, execution and interruption failure the same ID was rejected
as replay and a new ID hit the exhausted allowance. One reservation and
one guest entry remained recorded. Engine reference counts returned to baseline.

Negative control in a separate copy allowed a mismatched ID. The reply
test failed at the correlation assertion as expected. The unchanged
source passed all 14 tests again.

## Evidence limits

The full locked workspace run with wasm,archive was blocked by missing
cached ahash 0.8.12. The focused crate used its own lockfile. The focused crate also passed
Clippy with warnings denied. Full workspace verification used CI.
No claim that all 39 vectors crossed WASM. Internal counters cannot prove
system confinement. No syscall audit, credentials, provider traffic or live
delegation. Production integration, proxy revocation and public ABI remain
out of scope. M2, #1392 and #624 remain open. Live delegation stays NO-GO.

## Implementation verification

[CI #6572](https://github.com/wjhuang88/talos/actions/runs/52964736509) passed all 17 executed jobs at `738613343f0511b6b956ddc9b817882d0b38266c`. The [Windows workspace log](https://github.com/wjhuang88/talos/actions/runs/52964736509/job/163987278255) confirms all seven I446 bridge tests ran and passed. Independent technical, API and security review found no blockers. Recheck the memory growth error classification when upgrading Wasmtime because it depends on diagnostic text.
