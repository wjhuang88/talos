//! Run on a disposable profile populated by the real CLI. No publisher setup.
use super::*;
use crate::language_routing::{LanguageRoutes, SessionHighlighter, SessionLanguages};
use crate::session_transition::{
    SessionPlugins, attach_session_plugins, register_generation_bound_sender,
};
use sha2::{Digest, Sha256};
use std::sync::Arc;
use talos_text::{HighlightProvider, LanguageId};
use tokio::sync::{mpsc, watch};

// Adapt only the checked module to the older host fixture format. Never use
// archive input to choose paths. Production operates on the TBND directly.
fn fixture(root: &Path, language: Language, wasm: &[u8]) -> Result<()> {
    let name = language.name();
    let dir = root.join(name);
    fs::create_dir(&dir)?;
    let id = language.id();
    let identity = format!(
        "name = \"{id}\"\nversion = \"{VERSION}\"\ncarrier = \"wasm\"\nartifact = \"provider.wasm\"\n"
    );
    let provider =
        format!("\n[language_provider]\nlanguage = \"{name}\"\nartifact = \"provider.wasm\"\n");
    let digest = hex::encode(Sha256::digest(wasm));
    fs::write(
        dir.join("manifest.toml"),
        format!(
            "schema_version = 1\n\n[bundle]\n{identity}digest = \"sha256:{digest}\"\n{provider}"
        ),
    )?;
    fs::write(
        dir.join("talos-plugin.toml"),
        format!("[plugin]\n{identity}{provider}"),
    )?;
    fs::write(dir.join("provider.wasm"), wasm)?;
    Ok(())
}

fn exercise(dir: &Path, versions: [&str; 2]) -> Result<()> {
    let mut bindings = vec![];
    let mut entries = vec![];
    for (language, version) in [Language::Rust, Language::Python].into_iter().zip(versions) {
        enabled(dir, language)?;
        let package = read(dir, language, version)?.context("missing expected TBND")?;
        let binding = Binding::new(language, package);
        entries.push((
            language.name().into(),
            language.id().into(),
            binding.context.clone(),
        ));
        bindings.push(binding);
    }
    let routes = LanguageRoutes::new(entries).map_err(anyhow::Error::msg)?;
    let session =
        Arc::new(SessionLanguages::new(routes, vec![]).with_selections(vec![], bindings, None));
    let (sender, _receiver) = mpsc::channel(1);
    register_generation_bound_sender(&sender, 1);
    attach_session_plugins(
        &sender,
        SessionPlugins {
            #[cfg(any(target_os = "linux", target_os = "macos", windows))]
            computer: None,
            retired: Default::default(),
            languages: Some(session.clone()),
            sources: Arc::from([]),
            loaded: Arc::from([]),
        },
    );
    let (tx, _rx) = watch::channel(sender);
    let mut tui = SessionHighlighter(tx);
    assert!(tui.saved_routes().is_empty());
    session.publish();
    assert_eq!(tui.saved_routes().len(), 2);
    for (i, source) in ["// 注释\nfn sample() {}", "# 注释\ndef sample():\n    pass"]
        .iter()
        .enumerate()
    {
        let binding = &session.direct[i];
        let name = binding.language.name();
        let lang = LanguageId::parse(name).expect("known");
        assert!(tui.supports(&lang));
        assert!(!binding.is_initialized());
        assert!(
            !tui.highlight(&lang, source)
                .validated_spans(source)
                .expect("valid spans")
                .is_empty()
        );
        assert!(binding.is_initialized());
        let result = session
            .context
            .with_symbols(|p| p.list_symbols(name, source, "example", None))
            .context("unpublished")?
            .map_err(anyhow::Error::msg)?;
        assert_eq!(result[0].name, "sample");
        assert_eq!(result[0].file, "example");
    }
    session.retire();
    assert!(tui.saved_routes().is_empty());
    assert!(session.direct.iter().all(|b| !b.context.is_active()));
    Ok(())
}

#[test]
fn public_languages_drive_cli_and_tui() -> Result<()> {
    let root = PathBuf::from(
        std::env::var_os("TALOS_DIRECT_TEST_ROOT")
            .context("use scripts/validate_language_plugins.sh")?,
    );
    let dir = root.join(".talos/release-languages");
    let fixtures = root.join("fixtures");
    fs::create_dir(&fixtures)?;
    assert!(!root.join(".talos/bundles").exists());
    exercise(&dir, [VERSION; 2])?;
    for lang in [Language::Rust, Language::Python] {
        fixture(
            &fixtures,
            lang,
            &read(&dir, lang, VERSION)?.context("missing release")?.wasm,
        )?;
    }
    // Optional migration rehearsal with the independent 0.3.2 build. Never
    // offer an unpublished build through the user's download command.
    if let Some(next) = std::env::var_os("TALOS_DIRECT_TEST_SUCCESSOR") {
        let mut versions = [VERSION; 2];
        let mut originals = vec![];
        for (i, lang) in [Language::Rust, Language::Python].into_iter().enumerate() {
            originals.push(fs::read(path(&dir, lang))?);
            let file = Path::new(&next).join(format!("{}-0.3.2-portable.tbnd", lang.id()));
            versions[i] = "0.3.2";
            install(&dir, lang, versions[i], || Ok(fs::read(file)?), || Ok(()))?;
            exercise(&dir, versions)?;
        }
        for (i, lang) in [Language::Rust, Language::Python].into_iter().enumerate() {
            versions[i] = VERSION;
            install(&dir, lang, VERSION, || Ok(originals[i].clone()), || Ok(()))?;
            assert_eq!(fs::read(path(&dir, lang))?, originals[i]);
            exercise(&dir, versions)?;
        }
    }
    Ok(())
}
