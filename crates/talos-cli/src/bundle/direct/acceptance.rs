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
        (
            Language::Json,
            "sample.json",
            "{\"Probe\": 42, \"enabled\": true}\n",
            [0, 0, 0, 0],
        ),
        (
            Language::Toml,
            "sample.toml",
            "[fixture]\nProbe = 42\n",
            [0, 0, 0, 0],
        ),
        (
            Language::Sql,
            "sample.sql",
            "CREATE TABLE Probe (id INTEGER);\nSELECT id FROM Probe;\n",
            [1, 0, 2, 0],
        ),
        (
            Language::Html,
            "sample.html",
            "<!DOCTYPE html><html><body><p id=\"Probe\">Prüfung</p></body></html>\n",
            [0, 0, 0, 0],
        ),
        (
            Language::Css,
            "sample.css",
            "@import url(\"layout.css\");\n@media screen { .Probe { color: teal; } }\n",
            [0, 0, 1, 2],
        ),
        (
            Language::Markdown,
            "sample.md",
            "# Probe\n\nSome **bold** text.\n",
            [0, 0, 0, 0],
        ),
        (
            Language::JavaScript,
            "sample.js",
            "import ref from './ref.js';\nfunction Probe() { return ref(); }\nProbe();\n",
            [1, 1, 2, 2],
        ),
        (
            Language::TypeScript,
            "sample.ts",
            "import {ref} from './ref';\nfunction Probe(): number { return ref(); }\nProbe();\n",
            [1, 1, 2, 4],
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

fn exercise(dir: &Path) -> Result<()> {
    let mut bindings = vec![];
    let mut entries = vec![];
    for &language in Language::ALL {
        enabled(dir, language)?;
        let package = read(dir, language)?.context("missing expected TBND")?;
        assert_eq!(package.version, language.version());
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
    // The selected TypeScript guest was stopped in check_direct_releases.
    // Even a compatible native grammar must not take over. Python remains live.
    assert!(
        symbols
            .with_symbols(|p| p.list_symbols("typescript", "function sample() {}", "peer", None))
            .context("inactive")?
            .is_err()
    );
    let peer = symbols
        .with_symbols(|p| p.list_symbols("python", "def sample(): pass", "peer", None))
        .context("inactive")?
        .map_err(anyhow::Error::msg)?;
    assert_eq!(peer[0].name, "sample");
    session.retire();
    assert!(tui.saved_routes().is_empty());
    assert!(session.direct.iter().all(|b| !b.context.is_active()));
    Ok(())
}

fn test_root() -> Result<PathBuf> {
    std::env::var_os("TALOS_DIRECT_TEST_ROOT")
        .map(PathBuf::from)
        .context("use scripts/validate_language_plugins.sh")
}

// Derive the install list from the CLI under test. Only emit canonical names
// from the pinned releases, never arbitrary paths from a diagnostic report.
#[test]
fn standalone_language_targets() -> Result<()> {
    let root = test_root()?;
    let report: serde_json::Value = serde_json::from_slice(&fs::read(root.join("build.json"))?)?;
    assert_eq!(report["schema_version"], 1);
    assert_eq!(report["scope"], "build");
    assert_eq!(report["operation_semantics"], "attempt_only");
    let rows = report["languages"]
        .as_array()
        .context("language inventory")?;
    assert_eq!(rows.len(), talos_text::KNOWN_LANGUAGES.len());
    assert_eq!(rows.len(), 24);
    let mut targets = Vec::new();
    for (row, info) in rows.iter().zip(talos_text::KNOWN_LANGUAGES) {
        assert_eq!(row["id"], info.id);
        assert_eq!(row["capability"], format!("language.{}", info.id));
        assert_eq!(row["grammar_available"], false, "{}", info.id);
        assert_eq!(row["builtin_operations"], serde_json::json!([]));
        if info.id == "yaml" {
            assert_eq!(row.get("download_id"), Some(&serde_json::Value::Null));
            continue;
        }
        let language = Language::from_name(info.id)
            .with_context(|| format!("missing direct offer for {}", info.id))?;
        assert_eq!(row["download_id"], language.id());
        assert!(!targets.contains(&language.name()), "duplicate {}", info.id);
        targets.push(language.name());
    }
    assert_eq!(targets.len(), 23);
    assert_eq!(targets.len(), Language::ALL.len());
    writeln!(
        File::create_new(root.join("targets.txt"))?,
        "{}",
        targets.join(" ")
    )?;
    Ok(())
}

#[test]
fn public_languages_drive_cli_and_tui() -> Result<()> {
    let root = test_root()?;
    let dir = root.join(".talos/release-languages");
    let fixtures = root.join("fixtures");
    fs::create_dir(&fixtures)?;
    assert!(!root.join(".talos/bundles").exists());
    // A clean install keeps one archive and one empty lock per language.
    assert!(check_dir(&dir, false)?);
    assert_eq!(fs::read_dir(&dir)?.count(), 2 * Language::ALL.len());
    let mut installed = 0;
    let mut modules = 0;
    println!("language version installed_tbnd_bytes decoded_wasm_bytes");
    for &lang in Language::ALL {
        let name = lang.name();
        let version = lang.version();
        let file = path(&dir, lang);
        let lock = metadata(&file.with_extension("lock"))?.context("missing language lock")?;
        assert!(lock.is_file() && lock.len() == 0, "{name}");
        let info = metadata(&file)?.with_context(|| format!("missing {name} archive"))?;
        let bytes = read_bytes(&file, info, lang.asset().1)?;
        // Local restore also accepts old previews. Verify the current set before first use.
        let package = decode(lang, &bytes, Some(Install::Download))
            .with_context(|| format!("expected {name} {version}"))?;
        let wasm = package.wasm.len();
        println!("{name} {version} {} {wasm}", bytes.len());
        installed += bytes.len();
        modules += wasm;
        fixture(&fixtures, lang, &package.wasm)?;
    }
    println!("total {} {installed} {modules}", Language::ALL.len());
    exercise(&dir)?;
    // These two published previews differ from the corresponding 0.3.2
    // archives in one manifest byte. Require the original public digests.
    for lang in [Language::Rust, Language::Python] {
        let file = path(&dir, lang);
        let current = fs::read(&file)?;
        let mut preview = current.clone();
        let marker = b"version = \"0.3.2\"";
        let offset = preview
            .windows(marker.len())
            .position(|s| s == marker)
            .context("expected 0.3.2 manifest")?;
        preview[offset + marker.len() - 2] = b'0';
        assert_eq!(lang.pinned_version(&preview), Some("0.3.0"));
        let live = Binding::new(lang, read(&dir, lang)?.context("missing current file")?);
        let copy = root.join("rollback.tbnd");
        fs::write(&copy, &preview)?;
        // A valid preview supplied for an online 0.3.2 offer is a mismatch.
        assert!(
            install(
                &dir,
                lang,
                Install::Download,
                || Ok(preview.clone()),
                || Ok(())
            )
            .is_err()
        );
        assert_eq!(fs::read(&file)?, current);
        let restored = restore(&dir, lang, &copy, &CancellationToken::new())?;
        assert_eq!(restored, "0.3.0");
        let saved = read(&dir, lang)?.context("missing restored file")?;
        assert_eq!(saved.version, restored);
        assert_eq!(fs::read(&file)?, preview);
        assert_eq!(live.version, "0.3.2");
        let id = LanguageId::parse(lang.name()).context("canonical ID")?;
        let source = if lang == Language::Rust {
            "fn sample() {}"
        } else {
            "def sample():\n    pass"
        };
        let restarted = Binding::new(lang, saved);
        for binding in [&live, &restarted] {
            assert!(!binding.is_initialized());
            assert!(
                !binding
                    .context
                    .highlight(&id, source)
                    .validated_spans(source)
                    .context("invalid spans")?
                    .is_empty()
            );
            assert!(binding.is_initialized());
            binding.context.deactivate();
        }

        // Reach the last cancellation check with real checked bytes.
        let entries = fs::read_dir(&dir)?.count();
        let cancelled = install(
            &dir,
            lang,
            Install::Download,
            || Ok(current.clone()),
            || -> Result<()> { anyhow::bail!("cancelled at commit") },
        )
        .expect_err("cancel");
        assert_eq!(cancelled.to_string(), "cancelled at commit");
        assert_eq!(fs::read_dir(&dir)?.count(), entries);
        assert_eq!(fs::read(&file)?, preview);
        fs::write(&copy, &current)?;
        let stop = CancellationToken::new();
        stop.cancel();
        assert!(restore(&dir, lang, &copy, &stop).is_err());
        assert_eq!(fs::read(&file)?, preview);
        // A new exclusion during the download must stop publication.
        let store = dir.with_file_name("bundles");
        fs::create_dir(&store)?;
        let policy = store.join("discovery.json");
        let excluded = install(
            &dir,
            lang,
            Install::Download,
            || {
                fs::write(
                    &policy,
                    format!(
                        r#"{{"schema_version":1,"exclusions":{{"{}":"disabled"}}}}"#,
                        lang.id()
                    ),
                )?;
                Ok(current.clone())
            },
            || -> Result<()> { panic!("must check final exclusion") },
        )
        .expect_err("excluded");
        assert!(excluded.to_string().contains("excluded by local policy"));
        assert_eq!(fs::read_dir(&dir)?.count(), entries);
        assert_eq!(fs::read(&file)?, preview);
        fs::remove_file(policy)?;
        fs::remove_dir(store)?;
        assert_eq!(
            restore(&dir, lang, &copy, &CancellationToken::new())?,
            lang.version()
        );
        assert_eq!(fs::read(&file)?, current);
    }
    Ok(())
}
