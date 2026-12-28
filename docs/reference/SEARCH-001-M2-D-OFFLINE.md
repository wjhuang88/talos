# I423 offline Search dispatch model

[Plan](../iterations/I423-search-offline-dispatch.md) · [Acceptance](../backlog/active/SEARCH-001-M2-D-offline-dispatch.md) · [Test](../../crates/talos-tools/tests/i423_search_dispatch.rs)

The host chooses synthetic route and method pairs. Each attempt reserves one slot before simulated resolution. Resolution, optional proxy CONNECT and application send each recheck the current revision, cancellation and absolute deadline. A failed attempt never restores its slot. The fixed clock advances only at explicit test boundaries.

| Scenario | Expected observation |
|---|---|
| Allowed direct request | One reservation, one resolution and one application send |
| Missing, stale, cancelled, expired or revoked grant | Initial check only |
| Stop before resolution, CONNECT or send | Exact event prefix through the rejecting check. After CONNECT, no application send |
| Retry or new peer | Shared two-slot limit and unchanged deadline. Check destination and method again |
| Unapproved method or paid route | No second resolution |
| Malformed, mismatched, operation or failure reply | One parser call after the original hop. No new hop |
| Repeated request ID | No second dispatch or parser call |
| Valid reply replayed under a fresh ID | Reject correlation mismatch after the second parse. No third send |
| Paid destination appended to operation tag | Reject malformed payload without another resolution |
| Synthetic credential control | Exactly one query marker for an authorized keyed send. None if revoked before send |

The parser uses I414 synthetic bytes. Parser reservations and hop reservations are distinct. No credential store, DNS resolver, real peers, sockets, secrets or production transport are present. The model cannot prove production fallback behavior, isolation or revocation inside reqwest. [Transport](../../crates/talos-tools/src/search_backend/transport.rs) checks before client execution and cannot interpose after proxy CONNECT. Live delegation remains NO-GO.

## Repository replay

```sh
cargo test --locked --offline -p talos-tools --test i423_search_dispatch
cargo test --locked --offline -p talos-tools --test i414_search_contract
cargo test --locked --offline -p talos-plugin-testkit --test i414_search_contract
```

Use a checkout with locked dependencies already available. Revert only the I423 test and reference and reconcile its owner records if the model becomes inaccurate.
