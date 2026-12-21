# Check recorded helper messages offline

This command is available in current source builds of Talos and the [Plugin Test Kit](../../crates/talos-plugin-testkit/README.md). The published v0.12.0-preview.2 binaries predate it. Either program can check the file on its own. Use synthetic data and a private, stable directory on a trusted local filesystem. The checker reads one regular file, rejects a final symlink or special file, and uses a cooperative 30-second deadline. Individual filesystem calls can block.

Create a small example with the Rust standard library. Save the following as `example.rs` in an empty directory. Only the example generator needs a compiler.

```rust
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut file = std::fs::File::create_new("exchange.bin")?;
    for fields in [
        r#""type":"hello","major":1,"minor":0,"capability":"test.computer","max_frame":4096"#,
        r#""type":"ready","major":1,"minor":0,"capability":"test.computer","max_frame":1024"#,
        r#""type":"request","id":1,"timeout_ms":500,"payload":"sample request""#,
        r#""type":"result","id":1,"payload":"sample reply""#,
        r#""type":"stop""#,
        r#""type":"stopped""#,
    ] {
        let body = format!(r#"{{{fields},"session":"0123456789abcdef0123456789abcdef"}}"#);
        file.write_all(&(body.len() as u32).to_be_bytes())?;
        file.write_all(body.as_bytes())?;
    }
    Ok(())
}
```

```sh
rustc --edition 2024 example.rs
./example
talos-plugin-testkit check-protocol --capability test.computer exchange.bin
talos bundle check-protocol --capability test.computer exchange.bin
```

Each command prints `offline-only protocol=1.0 requests=1 results=1 errors=0`. Change the expected capability to `test.other` to check rejection. Remove the reply and regenerate in a fresh directory to see `helper reply indeterminate`. The sample text exercises framing only. Use [domain fixtures](../../crates/talos-core/tests/fixtures/computer/v1) for real domain messages.

Follow [ADR-146](../decisions/146-helper-protocol.md#recording-format-for-the-trial) for all fields. Write the frames in time order, at most 1 MiB including prefixes. Each four-byte big-endian length counts the following UTF-8 JSON body in bytes. Use one object per frame with unique fields. Keep each handshake body within 1,024 bytes and negotiate a maximum of 1,024 through 65,536 bytes. Match the [native capability](../decisions/136-native-tbnd-inspection.md#manifest) and one nonzero session of 32 lowercase hexadecimal characters throughout.

Send 1 to 32 sequential requests starting at ID 1. Each timeout must be 1 to 60,000 milliseconds. Reply once per request with the matching ID and a result or error. Use nonempty payload strings up to 16 KiB after unescaping. Finish with `stop` and `stopped`. A well-formed error reply counts as an error and can pass this check. The domain parser owns the meaning of the decoded payload.

On failure both commands return nonzero with no success output.

| Diagnostic | Next step |
|---|---|
| `expected a regular local recording of at most 1 MiB` | Check the file, size, location and read access. |
| `invalid helper protocol recording` | Check the capability, lengths, fields, order and shutdown. |
| `helper reply indeterminate` | A request lacks a usable reply. Preserve the evidence. Never replay on the strength of this recording. A subsequent reply after cancellation cannot resolve it. |
| `helper protocol check interrupted` | The checker itself stopped. Review local conditions before repeating the offline check. |

The commands do not start programs or use configuration, an installed store, a network or a device. A recording cannot prove elapsed time, peer identity, authorization or an external effect.
