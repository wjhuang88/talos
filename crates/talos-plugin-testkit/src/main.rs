//! Standalone language checks and offline native TBND and protocol inspection.

use anyhow::{Context, Result, bail, ensure};
use sha2::{Digest, Sha256};
use std::io::Read;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;
use talos_plugin::archive::{MAX_ARCHIVE_BYTES, PortableArchive};
use talos_plugin::wasm::{WasmLanguageProvider, WasmModule, WasmRequestError, WasmRuntime};
use talos_plugin::{CompatibleManifest, parse_compatible_manifest};
use talos_text::wasm_provider::{
    ProviderRequest, ProviderResponse, WasmProviderLimits, decode_response, validate_spans,
};
use tokio_util::sync::CancellationToken;

const USAGE: &str = "usage: talos-plugin-testkit <validate|test|verify> BUNDLE_DIRECTORY_OR_TBND\n       talos-plugin-testkit test --cancel-after-ms 0..499 BUNDLE_DIRECTORY_OR_TBND\n       talos-plugin-testkit inspect-native --target TRIPLE FILE.tbnd\n       talos-plugin-testkit check-protocol --capability NAME FILE\n       talos-plugin-testkit --version";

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

fn check(root: &Path, execute: bool, cancel_after: Option<Duration>) -> Result<()> {
    let resolved = root.canonicalize()?;
    if resolved.is_file() {
        ensure!(
            [root, &resolved]
                .iter()
                .all(|p| p.extension().is_some_and(|s| s == "tbnd")),
            "expected a .tbnd file"
        );
        return check_archive(&resolved, execute, cancel_after);
    }
    let root = resolved;
    ensure!(root.is_dir(), "expected a directory or regular TBND file");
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
            None,
            cancel_after,
        )
        .with_context(|| format!("{name}: language probe"))?;
    }
    println!("{name} {} {actual}", manifest.bundle.version);
    Ok(())
}

fn check_archive(path: &Path, execute: bool, cancel_after: Option<Duration>) -> Result<()> {
    let mut bytes = Vec::new();
    std::fs::File::open(path)?
        .take(MAX_ARCHIVE_BYTES as u64 + 1)
        .read_to_end(&mut bytes)?;
    let archive = PortableArchive::read(&bytes)?;
    let digest = Sha256::digest(&bytes);
    drop(bytes);
    if execute {
        for c in archive.components() {
            probe(
                Path::new(c.entry),
                c.bytes,
                c.language.to_owned(),
                Some(c.abi),
                cancel_after,
            )
            .with_context(|| format!("{}: language probe", c.id))?;
        }
    }
    println!("{} {} sha256:{digest:x}", archive.id(), archive.version());
    for c in archive.components() {
        println!(
            "{} language.{} ABI {} {}",
            c.id, c.language, c.abi, c.digest
        );
    }
    Ok(())
}

fn execute_probe(
    provider: &WasmLanguageProvider,
    module: &WasmModule,
    encoded: &[u8],
    delay: Duration,
) -> Result<Vec<u8>> {
    let token = CancellationToken::new();
    let trigger = token.clone();
    std::thread::scope(|scope| {
        let (done, completed) = std::sync::mpsc::channel();
        let deadline = std::time::Instant::now() + delay;
        let timer = std::thread::Builder::new()
            .name("kit-probe-cancellation".into())
            .spawn_scoped(scope, move || {
                let remaining = deadline.saturating_duration_since(std::time::Instant::now());
                if matches!(
                    completed.recv_timeout(remaining),
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout)
                ) {
                    trigger.cancel();
                }
            })
            .context("starting cancellation timer")?;
        let result = provider.execute_payload_with_cancellation(module, encoded, &token);
        let _ = done.send(());
        timer
            .join()
            .map_err(|_| anyhow::anyhow!("cancellation timer failed"))?;
        Ok(result?)
    })
}

fn probe(
    path: &Path,
    bytes: &[u8],
    language: String,
    declared: Option<u32>,
    cancel_after: Option<Duration>,
) -> Result<()> {
    if cancel_after == Some(Duration::ZERO) {
        return Err(WasmRequestError::Cancelled.into());
    }
    let limits = WasmProviderLimits::default();
    let runtime = Arc::new(WasmRuntime::new(limits.fuel, 500)?);
    let module = WasmModule::from_artifact(runtime, path, bytes)?;
    let provider = WasmLanguageProvider::new(limits);
    let actual = provider.validated_abi(&module)?;
    if let Some(expected) = declared {
        ensure!(
            actual == expected,
            "language ABI mismatch: declared {expected}, reported {actual}"
        );
    }
    let request = ProviderRequest {
        language,
        source: "42".into(),
    };
    let encoded = provider
        .encode_request(&request)
        .map_err(anyhow::Error::msg)?;
    let response = match cancel_after {
        None => provider.execute_payload(&module, &encoded)?,
        Some(delay) => execute_probe(&provider, &module, &encoded, delay)?,
    };
    match decode_response(&response, limits.max_source_bytes).map_err(anyhow::Error::msg)? {
        ProviderResponse::PlainText => {}
        ProviderResponse::Spans(spans) => {
            validate_spans(&spans, request.source.len()).map_err(anyhow::Error::msg)?
        }
        ProviderResponse::Unavailable(reason) => bail!("probe unavailable: {reason}"),
    }
    Ok(())
}

fn main() -> std::process::ExitCode {
    use std::io::Write;
    use std::process::{ExitCode, Termination};

    // Keep recording diagnostics bounded even when anyhow captures a backtrace.
    match run_kit() {
        Err(error) if error.is::<talos_plugin::archive::ProtocolError>() => {
            let _ = writeln!(std::io::stderr().lock(), "Error: {error}");
            ExitCode::FAILURE
        }
        other => other.report(),
    }
}

fn run_kit() -> Result<()> {
    let mut args = std::env::args_os().skip(1);
    let command = args.next().context(USAGE)?;
    let execute = match command.to_str() {
        Some("inspect-native") => {
            ensure!(args.next().is_some_and(|flag| flag == "--target"), USAGE);
            let target = args.next().context(USAGE)?;
            let path = args.next().context(USAGE)?;
            ensure!(args.next().is_none(), USAGE);
            let report = talos_plugin::archive::inspect_native(
                Path::new(&path),
                target.to_str().context(USAGE)?,
                || false,
            )?;
            std::io::Write::write_all(&mut std::io::stdout().lock(), report.as_bytes())?;
            return Ok(());
        }
        Some("check-protocol") => {
            ensure!(
                args.next().is_some_and(|flag| flag == "--capability"),
                USAGE
            );
            let capability = args.next().context(USAGE)?;
            let path = args.next().context(USAGE)?;
            ensure!(args.next().is_none(), USAGE);
            let report = talos_plugin::archive::check_protocol(
                Path::new(&path),
                capability.to_str().context(USAGE)?,
                || false,
            )?;
            std::io::Write::write_all(&mut std::io::stdout().lock(), report.as_bytes())?;
            return Ok(());
        }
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
    let mut root = args.next().context(USAGE)?;
    let mut cancel_after = None;
    if root == "--cancel-after-ms" {
        ensure!(command == "test", USAGE);
        let delay = args.next().context(USAGE)?;
        let value = delay.to_str().context(USAGE)?;
        ensure!(value.bytes().all(|c| c.is_ascii_digit()), USAGE);
        let ms = value
            .parse::<u64>()
            .ok()
            .filter(|&n| n < 500)
            .context(USAGE)?;
        cancel_after = Some(Duration::from_millis(ms));
        root = args.next().context(USAGE)?;
    }
    ensure!(args.next().is_none(), USAGE);
    check(Path::new(&root), execute, cancel_after)
        .with_context(|| Path::new(&root).display().to_string())
}
