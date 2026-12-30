//! Freeze the two public lookup policies independently of the inventory.

use talos_text::{LanguageId, language_for_extension};

#[test]
fn file_spellings_do_not_expand_the_neutral_alias_set() {
    let files = [
        ("rust", "rs"),
        ("python", "py"),
        ("typescript", "ts tsx"),
        ("javascript", "js jsx mjs"),
        ("go", "go"),
        ("java", "java"),
        ("c", "c h"),
        ("cpp", "cpp cc cxx hpp"),
        ("c-sharp", "cs"),
        ("bash", "sh bash zsh"),
        ("sql", "sql"),
        ("powershell", "ps1"),
        ("lua", "lua"),
        ("dart", "dart"),
        ("html", "html"),
        ("css", "css"),
        ("json", "json"),
        ("yaml", "yaml yml"),
        ("toml", "toml"),
        ("markdown", "md"),
        ("ruby", "rb"),
        ("php", "php"),
        ("kotlin", "kt kts"),
        ("swift", "swift"),
    ];
    for (id, extensions) in files {
        assert_eq!(LanguageId::parse(id).expect("canonical").as_str(), id);
        for ext in extensions.split_whitespace() {
            assert_eq!(language_for_extension(ext), Some(id));
            let uppercase = ext.to_ascii_uppercase();
            assert_eq!(language_for_extension(&uppercase), None);
            assert_eq!(language_for_extension(&format!(".{ext}")), None);
            let neutral = match ext {
                "mjs" | "h" | "hpp" | "ps1" | "rb" | "kt" | "kts" => ext,
                _ => id,
            };
            for input in [ext, &format!(" ..{uppercase} ")] {
                assert_eq!(
                    LanguageId::parse(input).expect("spelling").as_str(),
                    neutral
                );
            }
        }
    }
    for (input, expected) in [
        ("c++", "cpp"),
        ("C#", "c-sharp"),
        (" .My-Lang ", "my-lang"),
        ("rust", "rust"),
    ] {
        assert_eq!(language_for_extension(input), None);
        assert_eq!(LanguageId::parse(input).expect("id").as_str(), expected);
    }
    for input in ["", "  ", " ... "] {
        assert!(LanguageId::parse(input).is_none());
        assert_eq!(language_for_extension(input), None);
    }
}

#[cfg(feature = "code-intelligence")]
fn expects_grammar(id: &str) -> bool {
    match id {
        "yaml" => false,
        "rust" => cfg!(feature = "builtin-rust"),
        "python" => cfg!(feature = "builtin-python"),
        "go" => cfg!(feature = "builtin-go"),
        "c" => cfg!(feature = "builtin-c"),
        "cpp" => cfg!(feature = "builtin-cpp"),
        "java" => cfg!(feature = "builtin-java"),
        "kotlin" => cfg!(feature = "builtin-kotlin"),
        "c-sharp" => cfg!(feature = "builtin-c-sharp"),
        "dart" => cfg!(feature = "builtin-dart"),
        "swift" => cfg!(feature = "builtin-swift"),
        "bash" => cfg!(feature = "builtin-bash"),
        "powershell" => cfg!(feature = "builtin-powershell"),
        "lua" => cfg!(feature = "builtin-lua"),
        "php" => cfg!(feature = "builtin-php"),
        "ruby" => cfg!(feature = "builtin-ruby"),
        "json" => cfg!(feature = "builtin-json"),
        "toml" => cfg!(feature = "builtin-toml"),
        "sql" => cfg!(feature = "builtin-sql"),
        "html" => cfg!(feature = "builtin-html"),
        "css" => cfg!(feature = "builtin-css"),
        "markdown" => cfg!(feature = "builtin-markdown"),
        "javascript" => cfg!(feature = "builtin-javascript"),
        "typescript" => cfg!(feature = "builtin-typescript"),
        _ => panic!("missing grammar expectation for {id}"),
    }
}

#[test]
fn inventory_is_unique_and_consistent_with_lookups() {
    let mut extensions = std::collections::BTreeSet::new();
    let mut neutral = std::collections::BTreeSet::new();
    let languages = talos_text::KNOWN_LANGUAGES;
    assert_eq!(languages.len(), 24);
    assert!(languages.windows(2).all(|pair| pair[0].id < pair[1].id));
    for info in languages {
        assert!(neutral.insert(info.id));
        for &ext in info.extensions {
            assert!(extensions.insert(ext));
            assert_eq!(language_for_extension(ext), Some(info.id));
        }
        for &alias in info.aliases {
            assert!(neutral.insert(alias));
            assert_eq!(LanguageId::parse(alias).expect("alias").as_str(), info.id);
        }
        let support = info.builtin_support();
        #[cfg(not(feature = "code-intelligence"))]
        assert!(!support.grammar_available && support.operations.is_empty());
        #[cfg(feature = "code-intelligence")]
        {
            let provider = talos_text::BuiltinHighlighter::symbol_only();
            let id = LanguageId::parse(info.id).expect("canonical");
            assert_eq!(support.grammar_available, provider.supports(&id));
            assert_eq!(
                support.grammar_available,
                expects_grammar(info.id),
                "{}",
                info.id
            );
            if support.grammar_available {
                assert_eq!(
                    support.operations,
                    [
                        "highlight",
                        "find_symbol",
                        "find_references",
                        "list_symbols",
                        "list_imports",
                    ]
                );
            } else {
                assert!(support.operations.is_empty());
            }
        }
    }
    assert_eq!(extensions.len(), 35);
}

#[cfg(feature = "code-intelligence")]
#[test]
fn builtin_paths_include_empty_results_and_unavailable_grammars() {
    use std::path::Path;
    use talos_text::{BuiltinHighlighter, HighlightResult, SymbolProvider};

    let mut provider = BuiltinHighlighter::default();
    for (id, source) in [
        ("rust", "fn sample() {}"),
        ("python", "import sys\ndef sample(): pass\nsample()\n"),
        ("typescript", "function sample() {}"),
        ("javascript", "function sample() {}"),
        ("go", "package demo\nfunc sample() {}"),
        ("c", "void sample(void) {}"),
        ("cpp", "void sample() {}"),
        ("java", "class Test { void sample() {} }"),
        ("kotlin", "fun sample() {}"),
        ("c-sharp", "class Test { void sample() {} }"),
        ("dart", "void sample() {}"),
        ("swift", "func sample() {}"),
        ("bash", "sample() { echo ok; }\nsample\n"),
        ("powershell", "function sample { Write-Output 1 }\nsample\n"),
        ("lua", "function sample() return 42 end\nsample()\n"),
        ("php", "<?php function sample() { return 42; }\nsample();\n"),
        ("ruby", "def sample\n  42\nend\nsample\n"),
        ("json", r#"{"sample":true}"#),
        ("toml", "sample = 42\n"),
        ("sql", "CREATE TABLE items (sample INT);\n"),
        ("html", "<p>sample</p>"),
        ("css", ".sample { color: teal; }"),
        ("markdown", "# sample\n"),
        ("yaml", "sample: true\n"),
    ] {
        let lang = LanguageId::parse(id).expect("language");
        let highlights = provider.highlight(&lang, source);
        let path = Path::new("virtual");
        let symbols = provider.list_symbols(id, source, "virtual", None);
        let imports = provider.list_imports(id, source, path);
        let refs = provider.find_references(id, source, path, "sample");
        let def = provider.find_symbol(id, source, Path::new(""), path, "sample");
        let lookup = provider.try_find_symbol(id, source, Path::new(""), path, "sample");
        if !expects_grammar(id) {
            assert!(lookup.is_err());
            assert_eq!(highlights, HighlightResult::PlainText);
            assert!(symbols.is_err() && imports.is_err() && refs.is_err() && def.is_none());
            continue;
        }
        assert_eq!(lookup.expect("available").is_some(), def.is_some());
        assert!(
            highlights
                .validated_spans(source)
                .is_some_and(|spans| spans.iter().any(|s| s.start < s.end)),
            "{id}: {highlights:?}"
        );
        let outline = symbols.expect("outline");
        assert!(imports.is_ok() && refs.is_ok());
        if id == "sql" {
            assert_eq!(outline.len(), 1);
            assert_eq!(outline[0].name, "sample");
        } else if matches!(
            id,
            "json"
                | "toml"
                | "html"
                | "css"
                | "markdown"
                | "c"
                | "cpp"
                | "kotlin"
                | "dart"
                | "swift"
                | "bash"
                | "powershell"
                | "ruby"
        ) {
            assert!(outline.is_empty() && def.is_none(), "{id}");
        } else {
            assert!(outline.iter().any(|s| s.name == "sample"), "{id}");
            assert!(def.is_some(), "{id}");
        }
    }
}
