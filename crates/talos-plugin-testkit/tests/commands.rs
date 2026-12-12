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
