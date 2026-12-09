# Desktop helper fixture

This standalone Rust workspace exercises the v1 window inventory and focus contracts against
a deterministic in-process desktop. It requires no display server or desktop
permission. Run these commands from this directory or an exported copy.

```sh
cargo build --locked
cargo test --locked
cargo run --locked --quiet < v1/request.json
```

The fixture recognizes session UUID 1 and window UUID 2 (in full UUID form).
The sample prints `{"completed":{}}`. An unknown window prints `"stale_target"`.
Malformed input exits unsuccessfully before dispatch.

To enumerate the fixture window, focus its returned token, and check stale-target refusal with the Talos SDK, run from the Talos repository root:

```sh
cargo build --locked --manifest-path plugins/computer/Cargo.toml
cargo run --locked -p talos-core --example computer_helper_interop -- plugins/computer/target/debug/talos-computer-helper
```

The example serializes SDK requests, starts the fixture and decodes its output
with the public success and failure types. Successful validation exits zero.
The stdin/stdout interface is a development harness. Production transport,
installation and signing belong to PLUGIN-002.
