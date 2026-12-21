//! Feed the same explicit archive to the production library and author binary.

use anyhow::Result;
use sha2::{Digest, Sha256};
use std::{fs, path::Path, process::Command, sync::Arc};
use talos_plugin::archive::PortableArchive;
use talos_plugin::wasm::{WasmLanguageProvider, WasmModule, WasmRequestError, WasmRuntime};
use talos_text::wasm_provider::{
    ProviderRequest, ProviderResponse, WasmProviderLimits, decode_response,
};
use tokio_util::sync::CancellationToken;

const HEADER: &str = r#"schema_version = 3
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
    language_component(name, name, abi, bytes)
}

fn language_component(name: &str, language: &str, abi: u32, bytes: &[u8]) -> String {
    format!(
        r#"
[[components]]
id = "{name}"
capability = "language.{language}"
capability_version = "1.0.0"
carrier = "wasm"
abi = {abi}
target = "portable"
entry = "plugins/{name}/provider.wasm"
size = {}
digest = "sha256:{:x}"
"#,
        bytes.len(),
        Sha256::digest(bytes)
    )
}

fn tbnd(manifest: &str, files: &[(&str, &[u8])]) -> Result<Vec<u8>> {
    let mut files = files.to_vec();
    files.sort_unstable_by_key(|&(path, _)| path);
    let bytes: Vec<u8> = files
        .iter()
        .flat_map(|(_, bytes)| bytes.iter().copied())
        .collect();
    // A single-segment Zstandard frame with a raw block for tiny test modules.
    let size = u32::try_from(bytes.len())?;
    let mut frame = vec![0x28, 0xb5, 0x2f, 0xfd, 0xa0];
    frame.extend_from_slice(&size.to_le_bytes());
    frame.extend_from_slice(&((size << 3) | 1).to_le_bytes()[..3]);
    frame.extend_from_slice(&bytes);
    let mut file = b"TBND".to_vec();
    for n in [
        1,
        u32::try_from(manifest.len())?,
        u32::try_from(frame.len())?,
    ] {
        file.extend_from_slice(&n.to_le_bytes());
    }
    file.extend_from_slice(manifest.as_bytes());
    file.extend_from_slice(&frame);
    Ok(file)
}

fn outcome(bytes: &[u8], action: &str, success: bool) -> Result<String> {
    invoke(bytes, &[action], success)
}

fn invoke(bytes: &[u8], args: &[&str], success: bool) -> Result<String> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("languages.tbnd");
    fs::write(&path, bytes)?;
    let result = Command::new(env!("CARGO_BIN_EXE_talos-plugin-testkit"))
        .current_dir(dir.path())
        .env("HOME", dir.path())
        .args(args)
        .arg("languages.tbnd")
        .output()?;
    assert_eq!(
        result.status.code(),
        Some(i32::from(!success)),
        "{result:?}"
    );
    if !success {
        assert!(result.stdout.is_empty(), "{result:?}");
    }
    assert_eq!(fs::read_dir(dir.path())?.count(), 1);
    assert_eq!(fs::read(path)?, bytes);
    Ok(String::from_utf8(if success {
        result.stdout
    } else {
        result.stderr
    })?)
}

fn check_fixture(expected: &str, bytes: &[u8]) -> Result<()> {
    assert_eq!(expected.len(), bytes.len() * 2);
    for (pair, byte) in expected.as_bytes().as_chunks::<2>().0.iter().zip(bytes) {
        assert_eq!(u8::from_str_radix(std::str::from_utf8(pair)?, 16)?, *byte);
    }
    Ok(())
}

#[test]
fn release_fixtures_match_the_language_probes() -> Result<()> {
    let mut fixtures = include_str!("fixtures/portable-providers.hex").lines();
    for abi in [1, 2] {
        let bytes = module(&format!("i32.const {abi}"))?;
        check_fixture(fixtures.next().expect("one module per ABI"), &bytes)?;
    }
    assert_eq!(fixtures.next(), None);
    Ok(())
}

#[test]
fn single_provider_language_matches_the_host_and_packaged_kit() -> Result<()> {
    let guest = wat::parse_str(include_str!("fixtures/rust-probe.wat"))?;
    check_fixture(include_str!("fixtures/rust-probe.hex").trim(), &guest)?;
    let limits = WasmProviderLimits::default();
    let runtime = Arc::new(WasmRuntime::new(limits.fuel, 500)?);
    let provider = WasmLanguageProvider::new(limits);
    for language in ["rust", "python"] {
        let id = format!("talos-language-{language}");
        let path = format!("plugins/{id}/provider.wasm");
        let header = HEADER.replace("languages", &id);
        let declaration = language_component(&id, language, 2, &guest);
        let bytes = tbnd(&format!("{header}{declaration}"), &[(&path, &guest)])?;
        let archive = PortableArchive::read(&bytes)?;
        let mut components = archive.components();
        let c = components.next().expect("one language component");
        assert!(components.next().is_none());
        assert_eq!(
            (archive.id(), c.id, c.language),
            (id.as_str(), id.as_str(), language)
        );
        let module = WasmModule::from_artifact(runtime.clone(), Path::new(c.entry), c.bytes)?;
        assert_eq!(provider.validated_abi(&module)?, c.abi);
        let request = provider
            .encode_request(&ProviderRequest {
                language: c.language.into(),
                source: "42".into(),
            })
            .map_err(anyhow::Error::msg)?;
        let payload = provider.execute_payload(&module, &request)?;
        let response =
            decode_response(&payload, limits.max_source_bytes).map_err(anyhow::Error::msg)?;
        let matches = language == "rust";
        if matches {
            assert_eq!(response, ProviderResponse::PlainText);
        } else {
            assert_eq!(
                response,
                ProviderResponse::Unavailable("wrong language".into())
            );
        }
        let report = outcome(&bytes, "validate", true)?;
        assert_eq!(report.lines().count(), 2);
        for action in ["test", "verify"] {
            let output = outcome(&bytes, action, matches)?;
            if matches {
                assert_eq!(output, report);
            } else {
                assert!(
                    output.contains("talos-language-python: language probe")
                        && output.contains("wrong language"),
                    "{output}"
                );
            }
        }
    }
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
            "{HEADER}{first}{second}\n[[assets]]\nentry = \"assets/license\"\nsize = 7\ndigest = \"sha256:{:x}\"\n",
            Sha256::digest(license)
        );
        let bytes = tbnd(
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
    let bytes = tbnd(&first, &[("plugins/rust/provider.wasm", &trap)])?;
    PortableArchive::read(&bytes)?;
    outcome(&bytes, "validate", true)?;
    assert!(outcome(&bytes, "test", false)?.contains("rust"));
    let mut corrupt = python.clone();
    corrupt[0] ^= 1;
    let combined = format!("{first}{}", component("python", 2, &python));
    let bytes = tbnd(
        &combined,
        &[
            ("plugins/rust/provider.wasm", &trap),
            ("plugins/python/provider.wasm", &corrupt),
        ],
    )?;
    assert!(PortableArchive::read(&bytes).is_err());
    let failure = outcome(&bytes, "verify", false)?;
    let early = invoke(&bytes, &["test", "--cancel-after-ms", "0"], false)?;
    assert!(
        early.contains("python") && early.contains("digest") && !early.contains("cancelled"),
        "{early}"
    );
    assert!(
        failure.contains("python") && failure.contains("digest"),
        "{failure}"
    );
    Ok(())
}

#[test]
fn cancellation_stops_the_first_looping_component_and_preserves_the_archive() -> Result<()> {
    let looping = wat::parse_str(
        r#"(module
        (memory (export "memory") 1)
        (func (export "talos_language_abi_version") (result i32) i32.const 1)
        (func (export "talos_language_run") (param i32 i32) (result i64)
            (loop br 0) i64.const 0))"#,
    )?;
    let trap = module("unreachable")?;
    let manifest = format!(
        "{HEADER}{}{}",
        component("rust", 1, &looping),
        component("python", 2, &trap)
    );
    let bytes = tbnd(
        &manifest,
        &[
            ("plugins/rust/provider.wasm", &looping),
            ("plugins/python/provider.wasm", &trap),
        ],
    )?;
    let limits = WasmProviderLimits::default();
    let runtime = Arc::new(WasmRuntime::new(limits.fuel, 500)?);
    let provider = WasmLanguageProvider::new(limits);
    let archive = PortableArchive::read(&bytes)?;
    let first = archive.components().next().expect("first component");
    let guest = WasmModule::from_artifact(runtime.clone(), Path::new(first.entry), first.bytes)?;
    assert_eq!(provider.validated_abi(&guest)?, 1);
    let token = CancellationToken::new();
    let result = std::thread::scope(|scope| {
        scope.spawn(|| {
            std::thread::sleep(std::time::Duration::from_millis(10));
            token.cancel();
        });
        provider.execute_payload_with_cancellation(&guest, b"{}", &token)
    });
    assert!(
        matches!(result, Err(WasmRequestError::Cancelled)),
        "{result:?}"
    );
    for delay in ["0", "10"] {
        let failure = invoke(&bytes, &["test", "--cancel-after-ms", delay], false)?;
        assert!(
            failure.contains("rust: language probe")
                && failure.contains("language probe cancelled"),
            "{failure}"
        );
        assert!(!failure.contains("python: language probe"), "{failure}");
    }

    let fast = module("i32.const 2")?;
    let path = "plugins/rust/provider.wasm";
    let guest = WasmModule::from_artifact(runtime, Path::new(path), &fast)?;
    assert_eq!(
        provider.execute_payload_with_cancellation(&guest, b"{}", &CancellationToken::new())?,
        br#""PlainText""#
    );
    let bytes = tbnd(
        &format!("{HEADER}{}", component("rust", 2, &fast)),
        &[(path, &fast)],
    )?;
    assert_eq!(
        invoke(&bytes, &["test", "--cancel-after-ms", "499"], true)?,
        outcome(&bytes, "verify", true)?
    );
    Ok(())
}

#[test]
fn declared_and_executed_abi_must_agree() -> Result<()> {
    let guest = module("i32.const 2")?;
    let manifest = format!("{HEADER}{}", component("rust", 1, &guest));
    let bytes = tbnd(&manifest, &[("plugins/rust/provider.wasm", &guest)])?;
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
        valid.replace("schema_version = 3", "schema_version = 1"),
        valid.replace("schema_version = 3", "schema_version = 2"),
        valid.replace(&format!("size = {}\n", rust.len()), ""),
        valid.replace(&format!("size = {}", rust.len()), "size = -1"),
        valid.replace(&format!("size = {}", rust.len()), "size = 0"),
        valid.replace(&format!("size = {}", rust.len()), "size = true"),
        valid.replace(&format!("size = {}", rust.len()), "size = 67108865"),
        valid.replace(
            "schema_version = 3",
            "schema_version = 3\nschema_version = 3",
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
            "{valid}\n[[assets]]\nentry = \"{path}\"\nsize = 0\ndigest = \"sha256:{:x}\"",
            Sha256::digest(&rust)
        ),
        HEADER.to_owned(),
    ] {
        let bytes = tbnd(&manifest, &[(path, &rust)])?;
        assert!(PortableArchive::read(&bytes).is_err(), "{manifest}");
        outcome(&bytes, "validate", false)?;
    }
    for extra in [
        "talos-plugin.toml",
        "plugins/rust/extra.wasm",
        "assets/unlisted",
    ] {
        let bytes = tbnd(&valid, &[(path, &rust), (extra, b"extra")])?;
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
        let bytes = tbnd(&manifest, &[(path, &guest)])?;
        assert!(PortableArchive::read(&bytes).is_err());
        assert!(outcome(&bytes, "validate", false)?.contains("rust"));
    }
    Ok(())
}

#[test]
fn rejects_retired_suffix_renamed_zip_and_appended_frames() -> Result<()> {
    let guest = module("i32.const 2")?;
    let manifest = format!("{HEADER}{}", component("rust", 2, &guest));
    let mut file = tbnd(&manifest, &[("plugins/rust/provider.wasm", &guest)])?;
    let dir = tempfile::tempdir()?;
    let old = dir.path().join("retired.zip");
    fs::write(&old, &file)?;
    for action in ["validate", "test", "verify"] {
        let run = Command::new(env!("CARGO_BIN_EXE_talos-plugin-testkit"))
            .arg(action)
            .arg(&old)
            .output()?;
        assert!(!run.status.success());
        assert!(String::from_utf8(run.stderr)?.contains(".tbnd"));
        outcome(b"PK\x03\x04legacy", action, false)?;
    }
    let start = 16 + manifest.len();
    file.extend_from_within(start..);
    let length = u32::try_from(file.len() - start)?;
    file[12..16].copy_from_slice(&length.to_le_bytes());
    assert!(PortableArchive::read(&file).is_err());
    outcome(&file, "verify", false)?;
    Ok(())
}
