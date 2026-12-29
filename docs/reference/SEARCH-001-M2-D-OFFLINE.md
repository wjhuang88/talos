# I423 offline Search dispatch model

[Plan](../iterations/I423-search-offline-dispatch.md) · [Acceptance](../backlog/active/SEARCH-001-M2-D-offline-dispatch.md) · [Test](../../crates/talos-tools/tests/i423_search_dispatch.rs)

The host chooses synthetic route and method pairs. Before simulated resolution a direct attempt reserves one unit. A proxied HTTPS attempt atomically reserves two units for CONNECT and application send. Resolution, optional proxy CONNECT and application send each recheck the current revision, cancellation and absolute deadline. A failed attempt never restores reserved units. The fixed clock advances only at explicit test boundaries.

| Scenario | Expected observation |
|---|---|
| Allowed direct request | One reservation, one resolution and one application send |
| Missing, stale, cancelled, expired or revoked grant | Initial check only |
| Stop before resolution, CONNECT or send | Exact event prefix through the rejecting check. After CONNECT, no application send |
| Proxy retry with one unit left | Initial check only. A direct redirect can still spend the last unit |
| Direct retry or new peer | Shared two-unit limit and unchanged deadline. Check destination and method again |
| Unapproved method or paid route | No second resolution |
| Malformed, mismatched, operation or failure reply | One parser call after the original hop. No new hop |
| Repeated request ID | No second dispatch or parser call |
| Valid reply replayed under a fresh ID | Reject correlation mismatch after the second parse. No third send |
| Paid destination appended to operation tag | Reject malformed payload without another resolution |
| Synthetic credential control | Exactly one query marker for an authorized keyed send. None if revoked before send |

The parser uses I414 synthetic bytes. Parser reservations and hop reservations are distinct. No credential store, DNS resolver, real peers, sockets, secrets or production transport are present. The model cannot prove production fallback behavior, isolation or revocation inside reqwest. [Transport](../../crates/talos-tools/src/search_backend/transport.rs) checks before client execution and cannot interpose after proxy CONNECT. Live delegation remains NO-GO.

## I428 production reservation regression

The [transport test](../../crates/talos-tools/src/search_backend/transport/proxy_snapshot_tests.rs) exercises the real reservation path under a frozen proxy snapshot. Its injected resolver always returns a DNS error before socket creation. A single invocation has three units.

| Attempt | Result | Units spent so far | Resolver calls so far |
|---|---|---:|---:|
| Proxied HTTPS | DNS failure at proxy | 2 | 1 |
| Proxy retry | Request limit | 2 | 1 |
| Direct destination via NO_PROXY | DNS failure at destination | 3 | 2 |
| Direct retry | Request limit | 3 | 2 |

The separate model checks interruption before resolution, CONNECT and send without refund. Neither test establishes actual revocation between CONNECT and send. Live delegation remains NO-GO.

On 2026-12-29 a focused Rust 1.99 offline harness using sources from the [I428 activation](../iterations/I428-search-proxy-budget.md) passed two transport snapshot tests, 14 dispatch tests and four tests each for the host and Kit. Changing only the temporary transport copy to charge one proxy unit failed the first spent-unit assertion (1 versus 2). Restoring the original cost passed. The harness used cached dependency versions and selected modules. [Repository CI #6396](https://github.com/wjhuang88/talos/actions/runs/52333539898) subsequently passed all 12 executed jobs for #1573.

## Repository replay

```sh
cargo test --locked --offline -p talos-tools --lib i428_proxy_reservation
cargo test --locked --offline -p talos-tools --test i423_search_dispatch
cargo test --locked --offline -p talos-tools --test i414_search_contract
cargo test --locked --offline -p talos-plugin-testkit --test i414_search_contract
```

Use a checkout with locked dependencies already available. Revert only the I423 test and reference and reconcile its owner records if the model becomes inaccurate.
