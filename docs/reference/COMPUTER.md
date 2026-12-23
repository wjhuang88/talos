# Use a local Computer session on Linux

This source build can replace the contents of an editable control in one application through Linux AT-SPI. The ordinary CLI, TUI, Desktop and SDK defaults leave Computer disabled. The public v0.12.0-preview.4 predates this command. Build the CLI with `cargo build --locked -p talos-cli --bin talos` and use that binary for the commands below.

## Select the application and package

1. Use a trusted local Linux desktop with a working Unix session bus and an accessible application owned by your user. Start with an isolated, disposable application that has a single identifiable window and control. Obtain its PID yourself. Multiprocess applications or multiple possible accessibility owners may be rejected.
2. Build and review the [Computer package](https://github.com/wjhuang88/talos-plugins/blob/main/computer/README.md#use-a-local-linux-session) for your Talos target. The local session accepts only `talos-computer` 0.1.0, protocol 1, capability `computer` 1.0.0 and ABI 1. Linux x86_64 GNU has interactive evidence. The Linux x86_64 and aarch64 musl packaging targets require their own device checks. The simulator and the macOS and Windows probes cannot serve this session.
3. Check the entire local file against the lowercase SHA-256 from your trusted build. The digest binds the selected bytes. It cannot establish the publisher's identity. Only run code you trust with your user privileges. The helper process provides lifetime control and shares your OS permissions. Keep your home directory, OS, terminal, desktop bus, application and libraries under trusted control. Use the same canonical, private local profile throughout. It must support locking, durable writes and execution.
4. In a local terminal, set `bundle` to the absolute path of the regular `.tbnd` file, `digest` to the independently checked digest and `pid` to the application PID. For the GNU x86_64 build, run

```sh
talos diagnostics computer
talos bundle inspect-native --target x86_64-unknown-linux-gnu "$bundle"
talos computer session --bundle "$bundle" --sha256 "$digest" --pid "$pid"
```

The first two commands never start a helper. [Inactive storage](OFFLINE-BUNDLES.md#store-a-native-bundle) also grants no permission. The third command checks the local bytes once. It asks you to confirm the build and PID, then asks separately before each operation. Enter the fresh code on your controlling terminal to allow one request. Press Enter to decline. There is no automatic approval or piped input. No interpreter, shell tool or desktop daemon supplied by Talos is required.

## Operate the session

The first admitted operation starts the selected helper on private pipes. In manual mode no provider is contacted. A minimal session looks like this, with each line entered separately after the preceding response.

```text
caps
open
windows
observe 1
set 1 "Hello, 世界"
close
```

- `caps` lists the supported operations. `open` creates a new session. `windows` returns opaque window references. `observe N` returns editable control references. An empty list is a valid result. Numbers start at 1 in the latest list.
- `set N "text"` replaces the entire value with a JSON string. Always inspect the exact target and literal before approving. Numbers are positions, not labels or focus indicators. If the target is ambiguous, decline and use `quit`. Avoid sensitive values. Your terminal may retain displayed text. An accepted write consumes the selection. Observe again for another change.
- `close` ends the session. `quit` exits locally. Ctrl+C interrupts an active session. A caller familiar with [Computer v1](../decisions/111-computer-executor-domain-contract.md) can enter a single original request object instead of a shortcut. Capture, global input, focus and clipboard access are unavailable. The tool never reads back text or screenshots for the model.
- The protocol permits up to 32 sequential requests including close. References expire after three minutes or earlier on changes. Prompts expire after two minutes, idle commands after 150 seconds. An operation grant lasts at most 20 seconds within the original deadline. The helper exchange has a ten-second limit. A stale reference, peer failure or missing receipt can end the session. There is no automatic retry.

To request one model turn, append `--agent` to the session command. Verify the displayed provider and model before consenting. This mode uses your configured provider, may incur costs and sends your instruction and projected tool results to that provider. Use a provider supporting original tool argument integrity. Only Computer is offered. Each proposed operation still requires a fresh human decision. The turn runs in memory for at most ten minutes. Top-level flags such as `--mock` or `--provider` are rejected. Use the manual mode for offline work.

## Recover after interruption

If a write could have taken effect, stop. Check that the old helper has exited and inspect the actual application independently. Resolve any partial effect outside Talos. Once you know the outcome, run

```sh
talos computer recover
```

Confirm only after that inspection. This clears one pending marker without replaying input. Declining preserves it. A new session needs fresh selection, inventory, observation and approval. Never delete the marker or switch homes to bypass recovery. The exclusive file `~/.talos/computer/pending` is empty when clear and contains one zero byte while a write is unresolved. It stores no command, target or value. A concurrent session or recovery is refused. If the file is invalid, storage fails, or cleanup is uncertain, stop and check the trusted profile and application before continuing.

See [ADR-155](../decisions/155-computer-session.md) for the security boundary and the [SDK guide](RUNTIME-SDK-CONTRACT.md#local-computer-sessions-on-linux) for embedding. [Plugin #10](https://github.com/wjhuang88/talos-plugins/issues/10) tracks public release, rollback and additional platform qualification.
