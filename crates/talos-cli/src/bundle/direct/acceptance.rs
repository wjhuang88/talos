//! Run on a disposable profile populated by the real CLI. No publisher setup.
use super::*;
use crate::language_routing::{LanguageRoutes, SessionHighlighter, SessionLanguages};
use crate::session_transition::{
    SessionPlugins, attach_session_plugins, register_generation_bound_sender,
};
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
    let version = language.version();
    let identity = format!(
        "name = \"{id}\"\nversion = \"{version}\"\ncarrier = \"wasm\"\nartifact = \"provider.wasm\"\n"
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

// Counts come from the native fixtures. Empty results for recognized
// source are intentional and distinct from an unavailable operation.
fn check_direct_releases(session: &SessionLanguages, tui: &mut SessionHighlighter) -> Result<()> {
    for (language, file, source, expected) in [
        (
            Language::C,
            "sample.c",
            "#include <stdio.h>\nvoid Probe(void) { puts(\"ok\"); }\nint main(void) { Probe(); return 0; }\n",
            [0, 0, 2, 0],
        ),
        (
            Language::Cpp,
            "sample.cpp",
            "#include <iostream>\nvoid Probe() { std::cout << \"ok\"; }\nint main() { Probe(); }\n",
            [0, 0, 2, 0],
        ),
        (
            Language::Java,
            "sample.java",
            "import java.util.List;\nclass Box { void Probe() { List.of(); } void other() { Probe(); } }\n",
            [3, 1, 2, 1],
        ),
        (
            Language::Kotlin,
            "sample.kt",
            "import kotlin.math.abs\nfun Probe() = abs(-1)\nfun main() { Probe() }\n",
            [0, 0, 0, 2],
        ),
        (
            Language::CSharp,
            "sample.cs",
            "using System;\nclass Box { void Probe() { Console.WriteLine(\"ok\"); } void Other() { Probe(); } }\n",
            [3, 1, 2, 0],
        ),
        (
            Language::Dart,
            "sample.dart",
            "import 'dart:math';\nvoid Probe() { max(2, 1); }\nvoid main() { Probe(); }\n",
            [0, 0, 2, 3],
        ),
        (
            Language::Swift,
            "sample.swift",
            "import Foundation\nfunc Probe() { print(\"ok\") }\nProbe()\n",
            [1, 0, 0, 1],
        ),
        (
            Language::Bash,
            "sample.sh",
            "#!/bin/sh\nProbe() { echo ok; }\nProbe\n",
            [0, 0, 0, 0],
        ),
        (
            Language::PowerShell,
            "sample.ps1",
            "function Probe { Write-Output 'ok' }\nProbe\n",
            [0, 0, 0, 0],
        ),
        (
            Language::Lua,
            "sample.lua",
            "local m = require('ref')\nfunction Probe() return m end\nProbe()\n",
            [1, 1, 2, 0],
        ),
        (
            Language::Php,
            "sample.php",
            "<?php\nuse Foo\\Bar;\nfunction Probe() { return 42; }\nProbe();\n",
            [1, 1, 2, 1],
        ),
        (
            Language::Ruby,
            "sample.rb",
            "require 'json'\ndef probe\n  JSON.generate(42)\nend\nprobe\n",
            [0, 0, 2, 0],
        ),
    ] {
        let binding = session
            .direct
            .iter()
            .find(|b| b.language == language)
            .context("missing selection")?;
        let name = language.name();
        let symbol = if language == Language::Ruby {
            "probe"
        } else {
            "Probe"
        };
        let id = LanguageId::parse(name).context("canonical ID")?;
        assert_eq!(session.bound_package(name), Some(language.id()));
        assert!(tui.supports(&id) && !binding.is_initialized(), "{name}");
        let highlighted = tui.highlight(&id, source);
        let spans = highlighted
            .validated_spans(source)
            .context("invalid highlight")?;
        assert!(!spans.is_empty() && binding.is_initialized(), "{name}");
        let path = Path::new(file);
        let counts = session
            .context
            .with_symbols(|p| -> Result<_, String> {
                Ok([
                    p.list_symbols(name, source, file, None)?.len(),
                    usize::from(
                        p.try_find_symbol(name, source, Path::new(""), path, symbol)?
                            .is_some(),
                    ),
                    p.find_references(name, source, path, symbol)?.len(),
                    p.list_imports(name, source, path)?.len(),
                ])
            })
            .context("unpublished")?
            .map_err(anyhow::Error::msg)?;
        assert_eq!(counts, expected, "{name}");
        binding.context.deactivate();
        assert_eq!(
            tui.highlight(&id, source),
            talos_text::HighlightResult::PlainText
        );
        assert!(
            session
                .context
                .with_symbols(|p| p.try_find_symbol(name, source, Path::new(""), path, symbol))
                .context("unpublished")?
                .is_err(),
            "{name}"
        );
    }
    Ok(())
}

fn exercise(dir: &Path, versions: [&str; 2]) -> Result<()> {
    let mut bindings = vec![];
    let mut entries = vec![];
    for &language in Language::ALL {
        let version = match language {
            Language::Rust => versions[0],
            Language::Python => versions[1],
            _ => language.version(),
        };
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
    assert_eq!(tui.saved_routes().len(), Language::ALL.len());
    check_direct_releases(&session, &mut tui)?;
    let go = "package main\nimport \"fmt\"\nfunc sample() { fmt.Println(\"ok\") }\nfunc other() { sample() }\n";
    for (i, source) in [
        "// 注释\nfn sample() {}",
        "# 注释\ndef sample():\n    pass",
        go,
    ]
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
    let file = Path::new("example.go");
    let lang = LanguageId::parse("go").expect("go");
    let symbols = &session.context;
    let definition = symbols
        .with_symbols(|p| p.find_symbol("go", go, Path::new(""), file, "sample"))
        .flatten()
        .context("missing definition")?;
    assert_eq!(definition.name, "sample");
    assert_eq!(
        symbols
            .with_symbols(|p| p.find_references("go", go, file, "sample"))
            .context("inactive")?
            .map_err(anyhow::Error::msg)?
            .len(),
        2
    );
    assert!(
        symbols
            .with_symbols(|p| p.list_imports("go", go, file))
            .context("inactive")?
            .map_err(anyhow::Error::msg)?
            .iter()
            .any(|row| row.symbols.iter().any(|s| s == "fmt"))
    );
    let find = |source: &str, name: &str| {
        symbols
            .with_symbols(|p| p.try_find_symbol("go", source, Path::new(""), file, name))
            .expect("published route")
    };
    assert!(find(go, "missing").expect("normal miss").is_none());
    assert!(find(&" ".repeat(256 * 1024 + 1), "sample").is_err());
    assert!(find(go, "sample").expect("subsequent request").is_some());
    session.direct[2].context.deactivate();
    assert!(find(go, "sample").is_err());
    assert_eq!(
        tui.highlight(&lang, go),
        talos_text::HighlightResult::PlainText
    );
    assert!(
        symbols
            .with_symbols(|p| p.list_symbols("go", go, "example", None))
            .context("inactive")?
            .is_err()
    );
    assert!(
        symbols
            .with_symbols(|p| p.list_symbols("typescript", "function sample() {}", "peer", None))
            .context("inactive")?
            .is_ok()
    );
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
    for &lang in Language::ALL {
        fixture(
            &fixtures,
            lang,
            &read(&dir, lang, lang.version())?
                .context("missing release")?
                .wasm,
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
