use anyhow::Result;
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

fn setup(root: &Path, bytes: &[u8]) -> Result<()> {
    fs::write(root.join("provider.wasm"), bytes)?;
    fs::write(
        root.join("manifest.toml"),
        format!(
            r#"
schema_version = 1
[bundle]
name = "fixture"
version = "1.0.0"
carrier = "wasm"
artifact = "provider.wasm"
digest = "sha256:{:x}"
[language_provider]
language = "fixture"
artifact = "provider.wasm"
"#,
            Sha256::digest(bytes)
        ),
    )?;
    Ok(())
}

fn run(command: &str, directory: &Path) -> Result<Output> {
    Ok(Command::new(env!("CARGO_BIN_EXE_talos-plugin-testkit"))
        .arg(command)
        .arg(directory)
        .output()?)
}

#[test]
fn static_check_and_dynamic_probe_are_distinct() -> Result<()> {
    let root = tempfile::tempdir()?;
    let empty_response = wat::parse_str(include_str!(
        "../../talos-plugin/tests/fixtures/language-provider/provider.wat"
    ))?;
    setup(root.path(), &empty_response)?;
    assert!(run("validate", root.path())?.status.success());
    let result = run("test", root.path())?;
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("fixture: language probe"));
    Ok(())
}

#[test]
fn digest_mismatch_is_reported_with_component_identity() -> Result<()> {
    let root = tempfile::tempdir()?;
    setup(root.path(), b"original")?;
    fs::write(root.path().join("provider.wasm"), b"changed")?;
    let result = run("verify", root.path())?;
    assert!(!result.status.success());
    assert!(
        String::from_utf8_lossy(&result.stderr)
            .contains("fixture: missing or mismatched artifact digest")
    );
    Ok(())
}

#[test]
fn unsupported_schema_fails_before_artifact_access() -> Result<()> {
    let root = tempfile::tempdir()?;
    setup(root.path(), b"")?;
    let path = root.path().join("manifest.toml");
    fs::write(
        &path,
        fs::read_to_string(&path)?.replace("schema_version = 1", "schema_version = 42"),
    )?;
    fs::remove_file(root.path().join("provider.wasm"))?;
    let result = run("validate", root.path())?;
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("unsupported bundle schema version"));
    Ok(())
}

#[test]
fn probe_accepts_plain_text_and_rejects_unsupported_abi() -> Result<()> {
    let root = tempfile::tempdir()?;
    // ABI v1 returns the response pointer in the upper half and length in the lower half.
    let packed = (2048_u64 << 32) | 11;
    for (version, accepted) in [(1, true), (99, false)] {
        let guest = format!(
            r#"(module
          (memory (export "memory") 1)
          (data (i32.const 2048) "\22PlainText\22")
          (func (export "talos_language_abi_version") (result i32) i32.const {version})
          (func (export "talos_language_run") (param i32 i32) (result i64) i64.const {packed})
        )"#
        );
        setup(root.path(), guest.as_bytes())?;
        fs::rename(
            root.path().join("provider.wasm"),
            root.path().join("provider.wat"),
        )?;
        let manifest = root.path().join("manifest.toml");
        fs::write(
            &manifest,
            fs::read_to_string(&manifest)?.replace("provider.wasm", "provider.wat"),
        )?;
        let result = run("verify", root.path())?;
        assert_eq!(
            result.status.success(),
            accepted,
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
    }
    Ok(())
}

#[test]
fn mismatched_language_entry_is_rejected_before_probe() -> Result<()> {
    let root = tempfile::tempdir()?;
    setup(root.path(), b"original")?;
    let path = root.path().join("manifest.toml");
    let text = fs::read_to_string(&path)?;
    fs::write(
        path,
        text.replace(
            "language = \"fixture\"\nartifact = \"provider.wasm\"",
            "language = \"fixture\"\nartifact = \"other.wasm\"",
        ),
    )?;
    let result = run("test", root.path())?;
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("provider entry differs"));
    Ok(())
}

#[test]
fn cancellation_checks_static_input_before_guest_admission() -> Result<()> {
    let root = tempfile::tempdir()?;
    let module = wat::parse_str(r#"(module (func $init unreachable) (start $init))"#)?;
    setup(root.path(), &module)?;
    let cancel = || {
        Command::new(env!("CARGO_BIN_EXE_talos-plugin-testkit"))
            .args(["test", "--cancel-after-ms", "0"])
            .arg(root.path())
            .output()
    };
    let result = cancel()?;
    assert_eq!(result.status.code(), Some(1));
    assert!(result.stdout.is_empty());
    let err = String::from_utf8(result.stderr)?;
    assert!(
        err.contains("fixture: language probe") && err.contains("language probe cancelled"),
        "{err}"
    );
    fs::write(root.path().join("provider.wasm"), b"changed")?;
    let bad = cancel()?;
    assert_eq!(bad.status.code(), Some(1));
    assert!(bad.stdout.is_empty());
    let err = String::from_utf8(bad.stderr)?;
    assert!(
        err.contains("fixture: missing or mismatched artifact digest"),
        "{err}"
    );
    assert!(!err.contains("cancelled"));
    Ok(())
}

#[test]
fn cancellation_option_rejects_invalid_invocations_before_opening_input() -> Result<()> {
    for args in [
        ["verify", "--cancel-after-ms", "5"],
        ["validate", "--cancel-after-ms", "0"],
        ["test", "--cancel-after-ms", "500"],
        ["test", "--cancel-after-ms", "+1"],
        ["test", "--cancel-after-ms", "-1"],
        ["test", "--cancel-after-ms", ""],
        ["test", "--cancel-after-ms", "18446744073709551616"],
    ] {
        let result = Command::new(env!("CARGO_BIN_EXE_talos-plugin-testkit"))
            .args(args)
            .arg("missing-input")
            .output()?;
        assert_eq!(result.status.code(), Some(1));
        assert!(result.stdout.is_empty());
        let err = String::from_utf8(result.stderr)?;
        assert!(
            err.contains("usage:") && !err.contains("missing-input"),
            "{err}"
        );
    }
    Ok(())
}
