//! Feed the same explicit archive to the production library and author binary.

use anyhow::Result;
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{Cursor, Write},
    process::Command,
};
use talos_plugin::archive::PortableArchive;
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

const HEADER: &str = r#"schema_version = 2
[bundle]
id = "languages"
version = "1.0.0"
host_protocol_min = 1
host_protocol_max = 1
"#;

fn module(version_body: &str) -> Result<Vec<u8>> {
    Ok(wat::parse_str(format!(
        r#"(module
        (memory (export "memory") 1)
        (data (i32.const 2048) "\22PlainText\22")
        (func (export "talos_language_abi_version") (result i32) {version_body})
        (func (export "talos_language_alloc") (param i32) (result i32) i32.const 1024)
        (func (export "talos_language_run") (param i32 i32) (result i64) i64.const {}))"#,
        (2048_u64 << 32) | 11,
    ))?)
}

fn component(name: &str, abi: u32, bytes: &[u8]) -> String {
    format!(
        r#"
[[components]]
id = "{name}"
capability = "language.{name}"
capability_version = "1.0.0"
carrier = "wasm"
abi = {abi}
target = "portable"
entry = "plugins/{name}/provider.wasm"
digest = "sha256:{:x}"
"#,
        Sha256::digest(bytes)
    )
}

fn zip(manifest: &str, files: &[(&str, &[u8])]) -> Result<Vec<u8>> {
    let mut archive = ZipWriter::new(Cursor::new(Vec::new()));
    archive.start_file(
        "manifest.toml",
        SimpleFileOptions::default().compression_method(CompressionMethod::Stored),
    )?;
    archive.write_all(manifest.as_bytes())?;
    for (name, bytes) in files {
        archive.start_file(
            *name,
            SimpleFileOptions::default().compression_method(CompressionMethod::Deflated),
        )?;
        archive.write_all(bytes)?;
    }
    Ok(archive.finish()?.into_inner())
}

fn outcome(bytes: &[u8], action: &str, success: bool) -> Result<String> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("languages.zip");
    fs::write(&path, bytes)?;
    let result = Command::new(env!("CARGO_BIN_EXE_talos-plugin-testkit"))
        .current_dir(dir.path())
        .env("HOME", dir.path())
        .args([action, "languages.zip"])
        .output()?;
    assert_eq!(result.status.success(), success, "{result:?}");
    assert_eq!(fs::read_dir(dir.path())?.count(), 1);
    assert_eq!(fs::read(path)?, bytes);
    Ok(String::from_utf8(if success {
        result.stdout
    } else {
        result.stderr
    })?)
}

#[test]
fn release_fixtures_match_the_language_probes() -> Result<()> {
    let mut fixtures = include_str!("fixtures/portable-providers.hex").lines();
    for abi in [1, 2] {
        let bytes = module(&format!("i32.const {abi}"))?;
        let expected = fixtures.next().expect("one module per ABI");
        assert_eq!(expected.len(), bytes.len() * 2);
        for (pair, byte) in expected.as_bytes().as_chunks::<2>().0.iter().zip(bytes) {
            assert_eq!(u8::from_str_radix(std::str::from_utf8(pair)?, 16)?, byte);
        }
    }
    assert_eq!(fixtures.next(), None);
    Ok(())
}

#[test]
fn both_languages_and_assets_work_in_either_order() -> Result<()> {
    let rust = module("i32.const 2")?;
    let python = module("i32.const 1")?;
    let a = component("rust", 2, &rust);
    let b = component("python", 1, &python);
    let license = b"fixture";
    for (first, second) in [(&a, &b), (&b, &a)] {
        let manifest = format!(
            "{HEADER}{first}{second}\n[[assets]]\nentry = \"assets/license\"\ndigest = \"sha256:{:x}\"\n",
            Sha256::digest(license)
        );
        let bytes = zip(
            &manifest,
            &[
                ("assets/license", license),
                ("plugins/rust/provider.wasm", &rust),
                ("plugins/python/provider.wasm", &python),
            ],
        )?;
        let validated = PortableArchive::read(&bytes)?;
        assert_eq!(validated.id(), "languages");
        assert_eq!(validated.version(), "1.0.0");
        assert_eq!(validated.components().count(), 2);
        assert_eq!(
            validated.assets().collect::<Vec<_>>(),
            [("assets/license", license.as_slice())]
        );
        for action in ["validate", "test", "verify"] {
            let report = outcome(&bytes, action, true)?;
            assert!(
                report.contains("rust") && report.contains("python"),
                "{report}"
            );
        }
    }
    Ok(())
}

#[test]
fn static_validation_never_executes_and_integrity_precedes_all_probes() -> Result<()> {
    let trap = module("unreachable")?;
    let python = module("i32.const 2")?;
    let first = format!("{HEADER}{}", component("rust", 1, &trap));
    let bytes = zip(&first, &[("plugins/rust/provider.wasm", &trap)])?;
    PortableArchive::read(&bytes)?;
    outcome(&bytes, "validate", true)?;
    assert!(outcome(&bytes, "test", false)?.contains("rust"));
    let combined = format!("{first}{}", component("python", 2, &python));
    let bytes = zip(
        &combined,
        &[
            ("plugins/rust/provider.wasm", &trap),
            ("plugins/python/provider.wasm", &trap),
        ],
    )?;
    assert!(PortableArchive::read(&bytes).is_err());
    let failure = outcome(&bytes, "verify", false)?;
    assert!(
        failure.contains("python") && failure.contains("digest"),
        "{failure}"
    );
    Ok(())
}

#[test]
fn declared_and_executed_abi_must_agree() -> Result<()> {
    let guest = module("i32.const 2")?;
    let manifest = format!("{HEADER}{}", component("rust", 1, &guest));
    let bytes = zip(&manifest, &[("plugins/rust/provider.wasm", &guest)])?;
    outcome(&bytes, "validate", true)?;
    let failure = outcome(&bytes, "verify", false)?;
    assert!(
        failure.contains("rust") && failure.contains("ABI"),
        "{failure}"
    );
    Ok(())
}

#[test]
fn shared_rejection_vectors_cover_schema_and_entry_binding() -> Result<()> {
    let rust = module("i32.const 1")?;
    let part = component("rust", 1, &rust);
    let valid = format!("{HEADER}{part}");
    let path = "plugins/rust/provider.wasm";
    let duplicate = component("python", 1, &rust).replace("language.python", "language.rust");
    for manifest in [
        valid.replace("schema_version = 2", "schema_version = 1"),
        valid.replace(
            "schema_version = 2",
            "schema_version = 2\nschema_version = 2",
        ),
        format!("{valid}\n[plugin]\nname = \"other\"\n"),
        format!("{valid}\nunknown = true\n"),
        format!("{valid}{part}"),
        format!("{valid}{duplicate}"),
        valid.replace("1.0.0", "01.0.0"),
        valid.replace("1.0.0", "1.0.18446744073709551616"),
        valid.replace("languages", "../bad"),
        valid.replace("host_protocol_min = 1", "host_protocol_min = 0"),
        valid.replace("host_protocol_min = 1", "host_protocol_min = 2"),
        valid.replace("host_protocol_max = 1", "host_protocol_max = 0"),
        valid.replace("language.rust", "language.rs"),
        valid.replace("language.rust", "tool.rust"),
        valid.replace(
            "capability_version = \"1.0.0\"",
            "capability_version = \"2.0.0\"",
        ),
        valid.replace("abi = 1", "abi = 3"),
        valid.replace("portable", "x86_64-unknown-linux-musl"),
        valid.replace("\"wasm\"", "\"helper\""),
        valid.replace(path, "plugins/python/provider.wasm"),
        valid.replace("sha256:", "sha512:"),
        format!(
            "{valid}\n[[assets]]\nentry = \"{path}\"\ndigest = \"sha256:{:x}\"",
            Sha256::digest(&rust)
        ),
        HEADER.to_owned(),
    ] {
        let bytes = zip(&manifest, &[(path, &rust)])?;
        assert!(PortableArchive::read(&bytes).is_err(), "{manifest}");
        outcome(&bytes, "validate", false)?;
    }
    for extra in [
        "talos-plugin.toml",
        "plugins/rust/extra.wasm",
        "assets/unlisted",
    ] {
        let bytes = zip(&valid, &[(path, &rust), (extra, b"extra")])?;
        assert!(PortableArchive::read(&bytes).is_err());
        outcome(&bytes, "validate", false)?;
    }
    for guest in [
        b"(module)".to_vec(),
        wat::parse_str("(module)")?,
        wat::parse_str("(module (import \"env\" \"host\" (func)))")?,
        wat::parse_str("(component)")?,
        vec![0, 97, 115, 109, 1, 0, 0, 0, 1],
    ] {
        let manifest = format!("{HEADER}{}", component("rust", 1, &guest));
        let bytes = zip(&manifest, &[(path, &guest)])?;
        assert!(PortableArchive::read(&bytes).is_err());
        assert!(outcome(&bytes, "validate", false)?.contains("rust"));
    }
    Ok(())
}
