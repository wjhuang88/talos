# Replaying the I414 private Search contract

[ADR-157](../decisions/157-search-provider-boundary.md) limits this exercise to synthetic input. The [host test](../../crates/talos-tools/tests/i414_search_contract.rs) and [Kit test](../../crates/talos-plugin-testkit/tests/i414_search_contract.rs) compile the same [test model](../../tests/fixtures/search-contract/model.rs). There is no production parser registration, shipping Kit command, guest, public wire format or runtime authority.

## Replay

From a repository checkout with the pinned toolchain and cached locked dependencies:

```sh
cargo test --offline --locked -p talos-tools -p talos-plugin-testkit --test i414_search_contract
cargo clippy --offline --locked -p talos-tools -p talos-plugin-testkit --test i414_search_contract --no-deps -- -D warnings
```

Require four passing tests in **each** binary, including host_search_contract and kit_search_contract. Both consume [cases.txt](../../tests/fixtures/search-contract/cases.txt) with 39 stable IDs. Host also checks the exact request bytes over two admissions under one allowance. Kit independently checks the normal reply against golden bytes and rejects every truncated prefix and all 256 possible single-byte suffixes. No wall-clock sleeps or live endpoints.

Each line has nine space-separated fields. The first five are case ID, offer preset, control preset, fake reply selector and decimal input body size (3–33). The independent last four specify outcome, parser dispatches, parser step reservations and rejected external-operation requests. Only the operation case produces a prohibited request. The host rejects it without a transport. These are model counters, not physical send telemetry. The [reader](../../tests/fixtures/search-contract/mod.rs) checks an independent ID inventory. A missing or duplicate ID, bad selector, wrong expected row or disagreeing fake fails the suite. The drift test deliberately injects each defect. To extend coverage, add the ID to the inventory and the case file with an independently calculated outcome. Never derive the oracle by recording parser output.

## Private fixture encoding

All integer fields are required unsigned single bytes (0–255). Lengths count bytes. No padding outside the input body. Use an exact slice and reject incomplete or excess data.

- The host selects one enabled fixture for the synthetic DDG identity. Pin 17 stands in for digest equality, without authenticating anything. Reject missing, conflicting, disabled or mismatched offers. Require major 1 and intersect the inclusive minor range with 0–2. Choose the highest minor whose bit in the row feature mask is set. A reversed or disjoint interval fails before dispatch. The default offer spans 1–3 with bits 1 and 2 set. The lower offer has only bit 1 set.
- Request bytes are major, negotiated minor, single-use correlation ID, body length and body. A synthetic body contains ASCII DDG and spaces to the requested length. Refuse bodies above 32 before reserving a step. No real query, headers or vendor response. IDs live for one Host instance. A reserved ID cannot be retried even if its result was discarded.
- Response bytes are major, minor, echoed ID and terminal tag. Tag 0 carries one row count byte and zero to two rows. A row is title length, 1–16 visible non-space ASCII title bytes, URL length and the exact 17 bytes of the synthetic HTTPS URL used by the fixture. This allowlist is stricter than production. Tag 1 alone denotes a typed parse failure. Tag 2 alone represents a prohibited operation. Either bare tag with trailing data is malformed and does not increment the operation counter. No additional frames are allowed. The host checks the 65-byte total reply limit before decoding rows. The fake constructs bounded test buffers in memory. This does not prove pre-allocation limits for a real guest.
- Success in the corpus is minor followed by a colon and ordered titles. Errors use the private categories in the model. Empty results map to NoResults. Deadline and Cancelled mirror [router outcomes](../../crates/talos-tools/src/search_backend/router.rs). Invalid rows and provider or protocol errors are rejected locally. These tests neither call the real router nor grant fallback eligibility.

## Authority and limits

Fixture mode accepts local bytes without a Network grant. Simulated production mode requires a grant before dispatch. Tick 4 is live and 5 expires the deadline. A deterministic hook changes the state after the fake returns bytes but before the host admits them. Cancellation, revocation and expiry discard those bytes. A second ID with spare capacity still fails with no new work. This models a race at a controlled point, not concurrent guest interruption. A one-step budget refuses the next distinct request. The replay test instead leaves a spare step to isolate correlation refusal.

No socket, DNS, discovery, credential, payment or provider operation exists in the test boundary. This cannot prove runtime confinement, hostile guest interruption, fuel or memory limits, credential isolation, actual egress accounting, proxy revocation between CONNECT and application bytes, or installed withdrawal. Keep these separately gated. Do not activate M3 or use these fixtures as evidence for production delegation.
