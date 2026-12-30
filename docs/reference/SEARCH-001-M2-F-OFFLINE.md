# I435 Offline host applicability

[Plan](../iterations/I435-search-host-parity.md) · [I414 corpus](../../tests/fixtures/search-contract/cases.txt)

These groups compare observable behavior. Built-ins do not accept guest frames. The tests do not replay guest bytes through a production loader.

| I414 cases | Prepared router | Guarded BingDual plan |
|---|---|---|
| `local`, `authorized` | No authorized top-level call with system DNS | Injected resolver fails at WWW and CN without yielding addresses |
| `minor`, `absent`, `off`, `collision`, `pin`, `major`, `overlap`, `inverted`, `capability` | No guest discovery or negotiation | No guest discovery or negotiation |
| `ungranted` | Existing rejection test reports candidate failures | Deny WWW before resolver entry |
| `withdrawn` | Invalidated grant before execution | Initial rejection only |
| `stopped` | Existing pre-cancel check | No independent cancellation channel on the plan |
| `expired` | Exact deadline precedes cancellation | No clock assertion here |
| `withdraw-during` | No mid-flight assertion | Invalidate authority after WWW resolver entry. CN must not resolve |
| `cancel-during`, `expire-during` | No in-flight guest interruption | No in-flight guest interruption |
| `step-limit`, `step-over`, `no-budget` | Elapsed budget only. Parser steps are distinct | One attempt blocks CN, two allow it. No parser-step equivalence |
| `reused` | No guest correlation ID | No guest correlation ID |
| `input-limit`, `input-over`, `output-limit`, `output-over`, `row-limit`, `row-over`, `title-limit`, `title-over` | Guest frame bounds only | Guest frame bounds only |
| `empty`, `invalid`, `bad-text`, `bad-url`, `wrong-version`, `wrong-id`, `two-terminals`, `next-step`, `typed-error` | Guest response semantics outside this test | DNS errors do not exercise guest replies |

Run `cargo test --locked --offline -p talos-tools --lib i435` and the existing prepared router tests. The injected resolver records hostnames and returns a DNS error without opening sockets. No assertion here establishes confinement, actual proxy revocation or live delegation. Live delegation stays NO-GO.

## Verified execution

[CI #6436](https://github.com/wjhuang88/talos/actions/runs/52519272487) passed on `50c3e6ad`. [Windows workspace validation](https://github.com/wjhuang88/talos/actions/runs/52519272487/job/162486088872) recorded two prepared router tests and one guarded BingDual test passing. The 39 identifiers above describe applicability, not 39 executable host tests.
