# Offline Search parser adapter

> Document status: Proposed

[I441](../iterations/I441-search-parser-adapter.md) · [ADR-157](../decisions/157-search-provider-boundary.md) · [Source](https://github.com/wjhuang88/talos/issues/1392#issuecomment-8208180362)

## Decision requested

Evaluate a private byte adapter in two test binaries. I414 currently runs a shared model. I435 tests built-in control paths separately. A shared adapter can demonstrate byte-level compatibility on fixtures without changing either production path. No guest loader, release, published ABI or new capability follows from this proposal.

## Ownership and separation

Place a pure Rust module under tests/fixtures/search-contract/adapter, included only by the proposed i441_search_adapter integration targets in talos-tools and talos-plugin-testkit. Keep the adapter independent of the I414 model, fake parser and case labels. Give it immutable offers, bounded synthetic input, invocation-local state and a single synchronous parser callback over bytes. No host handles, credentials, real queries, real bodies, ambient configuration or I/O. Fixture format is fixed by this test profile. Unknown formats fail before dispatch.

The tools driver owns admission, control changes and callback counts. The Kit driver independently inspects the exact request and supplies canned replies. Each runs all [39 cases](../../tests/fixtures/search-contract/cases.txt) against frozen outcomes, without calling model::Host or model::decode for the candidate path. Keep the old targets unchanged as controls. Share case data, never derive expected values from candidate output. Additional probes must not silently change the original inventory.

## Private profile

All scalar fields are unsigned single bytes. Lengths count bytes. Reject truncation and trailing bytes. No padding or implicit extensions.

1. Require exactly one enabled offer, checking cardinality before enablement. Missing, Conflict, Disabled and Digest are distinct. Pin 17 is a symbolic test value with no authenticity guarantee. Require major 1 and intersect the inclusive offered range with minors 0 through 2. Reject inverted or disjoint ranges as Version. Choose the highest common minor with its row feature bit set, otherwise Feature.
2. Check denial, revocation, cancellation and the absolute tick limit (tick >= 5) before calling and again before admitting a reply. Fixture permission applies only to synthetic bytes. Reject input over 32 bytes, reused ID or insufficient parser budget in that order. Reserve one step and consume the ID before calling. Never refund, recycle IDs or reset the deadline during an invocation. Parser steps are separate from transport units.
3. Request fields are major, selected minor, ID, body length and body. Reply fields are major, selected minor, matching ID, tag and payload. Reject replies over 65 bytes before parsing, then check complete header, version and correlation. Caller bounds apply to fixture decoding only. They do not prove guest memory isolation.
4. Tags 1 and 2 require empty payloads and yield Parse and Operation respectively. Operation records a rejected request only. Never execute it. Unknown tags or extra terminal data yield Malformed. Tag 0 carries a count and up to two rows. Each row contains a length-prefixed nonempty ASCII graphic title (at most 16 bytes) and a length-prefixed exact synthetic URL `https://ddg.test/`. Enforce Rows, StringLimit, Malformed and UnsafeUrl separately. An exact zero-row frame yields NoResults. No partial results or fallback.
5. Keep errors typed and free of input bytes. Publish only case IDs, expected and actual outcomes, invocation counts and reservations in the test report. Cancellation during a synchronous callback discards its result on return. It does not prove preemption.

## Verification and stop conditions

Run from a checkout with cached locked dependencies.

```sh
cargo test --locked --offline -p talos-tools --test i441_search_adapter
cargo test --locked --offline -p talos-plugin-testkit --test i441_search_adapter
cargo test --locked --offline -p talos-tools --test i414_search_contract --test i423_search_dispatch
cargo test --locked --offline -p talos-plugin-testkit --test i414_search_contract
```

Require both drivers to detect a mismatched ID and a prohibited operation. A temporary mutation accepting a wrong ID must fail the frozen comparison. Restore it before submission. Stop on any discrepancy, unintended external effect, need for production wiring or change to a public schema. Preserve the failure for review. Remove the new targets and module to roll back.

Even a complete pass leaves formal host integration, independent confinement evidence and actual transport revocation unresolved. M2 remains open. A separately reviewed decision is required before widening ADR-157. No receiving repository work, CI change, M3 or live delegation.
