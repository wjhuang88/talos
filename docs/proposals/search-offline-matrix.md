# SEARCH-001-M2-I offline conformance design

Proposed for [I451](../iterations/I451-search-matrix.md). No new public contract. Compare the private test adapter in tools and Test Kit with that adapter calling real local Wasmtime probes. These consumers share code. Agreement alone cannot validate the oracle.

## Frozen expectations

Use [cases.txt](../../tests/fixtures/search-contract/cases.txt) unchanged and preserve the independent ordered ID list in [corpus.rs](../../tests/fixtures/search-contract/adapter/corpus.rs). Reject omissions, duplicates, unknown selectors, trailing fields and count drift. Never derive guest bytes from expected outcomes or from the adapter request. Validate exact request bytes against the independent fixture profile, body and ID before invoking the guest. Keep minor 1 and 2 distinct.

| Case IDs | Cases | WASM entries per case | Required result |
|---|---:|---:|---|
| absent, off, collision, pin, major, overlap, inverted, capability, ungranted, withdrawn, stopped, expired, no-budget, input-over | 14 | 0 | Exact preflight error, no reservation, instance attempt or guest call |
| local, authorized, minor, step-limit, input-limit, output-limit, row-limit, title-limit | 8 | 1 | Exact minor and ordered, separately bounded titles |
| withdraw-during, cancel-during, expire-during | 3 | 1 | Stop after return before acceptance, reject fresh ID with same cause |
| step-over, reused | 2 | 1 | First result valid, second rejected for budget or replay respectively |
| output-over | 1 | 1 | Guest length 66 blocked before copying reply bytes |
| row-over, title-over, empty, invalid, bad-text, bad-url, wrong-version, wrong-id, two-terminals, next-step, typed-error | 11 | 1 | Exact typed rejection, only next-step increments rejected operations |

Each consumer must account for 39 cases, 44 adapter attempts, 25 callbacks and reservations, and one rejected operation. The WASM lane additionally requires exactly 25 fresh instance attempts, calls and entry markers. Assert per attempt and per case before totals. Each of the five blocked follow-ups increments only the attempt count. Callback, reservation, rejected-operation and WASM counters must stay unchanged. Assert the first result in both two-call success controls and preserve consumed IDs and reservations. A rejected operation never dispatches a follow-up.

## Test boundary

Keep the existing replay entry point for both byte consumers. Share fixture selection and ledger assertions through a test-only fallible runner, with explicit module paths usable inside the nested plugin test module. Preserve existing controls. Instantiate only inside an admitted callback. Reuse the [I446 bridge](../../crates/talos-plugin/src/wasm/search_bridge.rs), bounded copy and fresh stores under the existing wasm and archive test gates. Use only locally authored import-free modules. Check guest memory against the exact request before entry. Keep entry marker and reply region separate. Return independently encoded fixture bytes from guest memory. Avoid the I446 row helper because it echoes request header bytes and could hide a framing error. No fallback to host replies on guest failure.

Record raw cause and comparison outcome separately. Only output-over may pair bridge execution Stop::Output with byte decoder Error::Output. Assert the descriptor length and zero copied reply bytes. Require output-limit (65 bytes) to succeed. Never widen the cap or classify a range failure, trap or deadline as a decoder error. Keep the original in-flight interruption probes separate from post-return gate transitions.

## Verification and rollback

Run the [locked offline commands](search-offline-wasm-bridge.md#verification) after authorization. Inventory selected tests in each binary, compare IDs against the frozen list and fail on missing features, zero selection or watchdog termination. In a disposable copy corrupt a guest reply ID for a valid case and separately omit a case. Require the intended assertions to fail, restore and rerun clean. Record case IDs, stage, typed outcomes, counts, toolchain, feature selection and gaps without payloads or credentials. Revert only this test slice for rollback.

No production wiring, new dependency, public ABI, provider contact, network, CI change, syscall audit or receiving-repository assignment. Internal counts cannot establish confinement or transport revocation. M2, #1392 and #624 remain open. Live delegation stays NO-GO. Any M2 exit decision or M3 trial requires separate review.
