//! Known file languages. These spellings do not restrict custom provider IDs.

/// One language known to this build, independent of any installed provider.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct LanguageInfo {
    /// Canonical language identifier.
    pub id: &'static str,
    /// Case-sensitive file extensions without leading dots.
    pub extensions: &'static [&'static str],
    /// Additional spellings normalized by [`crate::LanguageId::parse`].
    pub aliases: &'static [&'static str],
}

const fn language(
    id: &'static str,
    extensions: &'static [&'static str],
    aliases: &'static [&'static str],
) -> LanguageInfo {
    LanguageInfo {
        id,
        extensions,
        aliases,
    }
}

/// Stable ID order. An extension such as `h` need not be an alias for its file language.
pub const KNOWN_LANGUAGES: &[LanguageInfo] = &[
    language("bash", &["bash", "sh", "zsh"], &["sh", "zsh"]),
    language("c", &["c", "h"], &[]),
    language("c-sharp", &["cs"], &["c#", "cs"]),
    language("cpp", &["cc", "cpp", "cxx", "hpp"], &["c++", "cc", "cxx"]),
    language("css", &["css"], &[]),
    language("dart", &["dart"], &[]),
    language("go", &["go"], &[]),
    language("html", &["html"], &[]),
    language("java", &["java"], &[]),
    language("javascript", &["js", "jsx", "mjs"], &["js", "jsx"]),
    language("json", &["json"], &[]),
    language("kotlin", &["kt", "kts"], &[]),
    language("lua", &["lua"], &[]),
    language("markdown", &["md"], &["md"]),
    language("php", &["php"], &[]),
    language("powershell", &["ps1"], &[]),
    language("python", &["py"], &["py"]),
    language("ruby", &["rb"], &[]),
    language("rust", &["rs"], &["rs"]),
    language("sql", &["sql"], &[]),
    language("swift", &["swift"], &[]),
    language("toml", &["toml"], &[]),
    language("typescript", &["ts", "tsx"], &["ts", "tsx"]),
    language("yaml", &["yaml", "yml"], &["yml"]),
];

/// Resolve an exact file extension. A grammar or neutral alias alone is insufficient.
pub fn language_for_extension(extension: &str) -> Option<&'static str> {
    KNOWN_LANGUAGES
        .iter()
        .find(|info| info.extensions.contains(&extension))
        .map(|info| info.id)
}

/// Built-in paths that may be attempted, without testing source or selecting a provider.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct BuiltinSupport {
    /// The direct grammar lookup succeeded in this build.
    pub grammar_available: bool,
    /// Potential operations. Rendering can fall back and syntax queries may return no matches.
    pub operations: &'static [&'static str],
}

impl LanguageInfo {
    /// Query the built-in grammar registry without constructing a highlighter or parsing source.
    pub fn builtin_support(&self) -> BuiltinSupport {
        let grammar_available = has_grammar(self.id);
        // The highlighter and all four syntax operations currently share the grammar gate.
        let operations: &[&str] = if grammar_available {
            &[
                "highlight",
                "find_symbol",
                "find_references",
                "list_symbols",
                "list_imports",
            ]
        } else {
            &[]
        };
        BuiltinSupport {
            grammar_available,
            operations,
        }
    }
}

#[cfg(feature = "code-intelligence")]
pub(super) fn has_grammar(id: &str) -> bool {
    std::panic::catch_unwind(|| arborium::get_language(id).is_some()).unwrap_or(false)
}

#[cfg(not(feature = "code-intelligence"))]
fn has_grammar(_: &str) -> bool {
    false
}
