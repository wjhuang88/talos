//! Standalone checks for explicitly supplied schema 1 language bundles.

use anyhow::{Context, Result, bail, ensure};
use sha2::{Digest, Sha256};
use std::io::Read;
use std::path::Path;
use std::sync::Arc;
use talos_plugin::wasm::{WasmLanguageProvider, WasmModule, WasmRuntime};
use talos_plugin::{CompatibleManifest, parse_compatible_manifest};
use talos_text::wasm_provider::{
    ProviderRequest, ProviderResponse, WasmProviderLimits, decode_response, validate_spans,
};

const USAGE: &str = "usage: talos-plugin-testkit <validate|test|verify> BUNDLE_DIRECTORY\n       talos-plugin-testkit --version";

fn read_entry(root: &Path, entry: &Path, limit: u64) -> Result<Vec<u8>> {
    let path = root.join(entry);
    let resolved = path
        .canonicalize()
        .with_context(|| path.display().to_string())?;
    ensure!(
        resolved.starts_with(root) && resolved == path,
        "linked or external entry: {}",
        entry.display()
    );
    let meta = resolved.metadata()?;
    ensure!(
        meta.is_file() && meta.len() <= limit,
        "invalid or oversized entry: {}",
        entry.display()
    );
    let mut bytes = Vec::new();
    std::fs::File::open(resolved)?
        .take(limit + 1)
        .read_to_end(&mut bytes)?;
    ensure!(bytes.len() as u64 <= limit, "entry exceeds size limit");
    Ok(bytes)
}

fn check(root: &Path, execute: bool) -> Result<()> {
    let root = root.canonicalize()?;
    let text = read_entry(&root, Path::new("manifest.toml"), 1024 * 1024)?;
    let CompatibleManifest::Bundle(manifest) =
        parse_compatible_manifest(std::str::from_utf8(&text)?)?
    else {
        bail!("expected a versioned Bundle manifest");
    };
    let name = &manifest.bundle.name;
    let declaration = manifest
        .language_provider
        .context("missing language_provider")?;
    ensure!(
        declaration.artifact == manifest.bundle.artifact,
        "{name}: provider entry differs from verified artifact"
    );
    let bytes = read_entry(&root, Path::new(&declaration.artifact), 64 * 1024 * 1024)
        .with_context(|| format!("{name}: reading provider"))?;
    let digest_error = || format!("{name}: missing or mismatched artifact digest");
    let actual = manifest
        .bundle
        .digest
        .as_deref()
        .with_context(digest_error)?;
    talos_plugin::install::verify_artifact_digest(Sha256::new_with_prefix(&bytes), actual)
        .with_context(digest_error)?;
    if execute {
        probe(
            Path::new(&declaration.artifact),
            &bytes,
            declaration.language,
        )
        .with_context(|| format!("{name}: language probe"))?;
    }
    println!("{name} {} {actual}", manifest.bundle.version);
    Ok(())
}

fn probe(path: &Path, bytes: &[u8], language: String) -> Result<()> {
    let limits = WasmProviderLimits::default();
    let runtime = Arc::new(WasmRuntime::new(limits.fuel, 500)?);
    let module = WasmModule::from_artifact(runtime, path, bytes)?;
    let provider = WasmLanguageProvider::new(limits);
    provider.validate_module(&module)?;
    let request = ProviderRequest {
        language,
        source: "42".into(),
    };
    let encoded = provider
        .encode_request(&request)
        .map_err(anyhow::Error::msg)?;
    let response = provider.execute_payload(&module, &encoded)?;
    match decode_response(&response, limits.max_source_bytes).map_err(anyhow::Error::msg)? {
        ProviderResponse::PlainText => {}
        ProviderResponse::Spans(spans) => {
            validate_spans(&spans, request.source.len()).map_err(anyhow::Error::msg)?
        }
        ProviderResponse::Unavailable(reason) => bail!("probe unavailable: {reason}"),
    }
    Ok(())
}

fn main() -> Result<()> {
    let mut args = std::env::args_os().skip(1);
    let command = args.next().context(USAGE)?;
    let execute = match command.to_str() {
        Some("validate") => false,
        Some("test" | "verify") => true,
        Some("--version" | "-V") => {
            ensure!(args.next().is_none(), USAGE);
            println!("talos-plugin-testkit {}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        Some("--help" | "-h") => {
            println!("{USAGE}");
            return Ok(());
        }
        _ => bail!(USAGE),
    };
    let root = args.next().context(USAGE)?;
    ensure!(args.next().is_none(), USAGE);
    check(Path::new(&root), execute).with_context(|| Path::new(&root).display().to_string())
}
