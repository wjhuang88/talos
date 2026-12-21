//! A recording is static evidence. Never run the helper or print its data.
use std::{fs, process::Command};

#[test]
fn checks_complete_recording_and_redacts_incomplete_reply() -> anyhow::Result<()> {
    let root = tempfile::tempdir()?;
    let input = root.path().join("exchange.bin");
    let run = || {
        Command::new(env!("CARGO_BIN_EXE_talos-plugin-testkit"))
            .current_dir(root.path())
            .env("PATH", "")
            .env("RUST_LIB_BACKTRACE", "1")
            .args(["check-protocol", "--capability", "test.computer"])
            .arg(&input)
            .output()
    };
    let mut bytes = Vec::new();
    for fields in [
        r#""type":"hello","major":1,"minor":0,"capability":"test.computer","max_frame":2048"#,
        r#""type":"ready","major":1,"minor":0,"capability":"test.computer","max_frame":1024"#,
        r#""type":"request","id":1,"timeout_ms":1000,"payload":"private data""#,
        r#""type":"error","id":1,"payload":"\"stale_target\"""#,
        r#""type":"stop""#,
        r#""type":"stopped""#,
    ] {
        let body = format!(r#"{{{fields},"session":"0123456789abcdef0123456789abcdef"}}"#);
        bytes.extend(u32::try_from(body.len())?.to_be_bytes());
        bytes.extend(body.as_bytes());
        if fields.contains("request") {
            fs::write(&input, &bytes)?;
            let lost = run()?;
            assert_eq!(lost.status.code(), Some(1));
            assert!(lost.stdout.is_empty());
            assert_eq!(
                String::from_utf8(lost.stderr)?.trim(),
                "Error: helper reply indeterminate"
            );
        }
    }
    fs::write(&input, &bytes)?;
    let output = run()?;
    assert!(output.status.success(), "{output:?}");
    assert!(output.stderr.is_empty());
    assert_eq!(
        String::from_utf8(output.stdout)?,
        "offline-only protocol=1.0 requests=1 results=0 errors=1\n"
    );
    assert_eq!(fs::read_dir(root.path())?.count(), 1);
    assert_eq!(fs::read(input)?, bytes);
    Ok(())
}
