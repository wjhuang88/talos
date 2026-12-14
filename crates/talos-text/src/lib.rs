//! UI-neutral text and language contracts.

/// Shared streaming Markdown semantics without renderer or parser dependencies.
pub mod stream;

/// Minimal renderer-neutral highlighting capability for optional providers.
pub trait HighlightProvider {
    /// Highlight source, returning plain text when unavailable.
    fn highlight(&mut self, language: &LanguageId, source: &str) -> HighlightResult;
    /// Whether this provider can serve the language.
    fn supports(&self, language: &LanguageId) -> bool;
}

/// Combined provider contract for hosts that share one provider across consumers.
#[cfg(feature = "code-intelligence")]
pub trait LanguageProviderBundle: HighlightProvider + SymbolProvider + Send {}

#[cfg(feature = "code-intelligence")]
impl<T> LanguageProviderBundle for T where T: HighlightProvider + SymbolProvider + Send {}

/// Host-owned shared provider context for TUI and symbol consumers.
#[cfg(feature = "code-intelligence")]
pub struct SharedLanguageProvider {
    inner: std::sync::Arc<std::sync::Mutex<Box<dyn LanguageProviderBundle>>>,
    active: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

#[cfg(feature = "code-intelligence")]
impl Clone for SharedLanguageProvider {
    fn clone(&self) -> Self {
        Self {
            inner: self.inner.clone(),
            active: self.active.clone(),
        }
    }
}

#[cfg(feature = "code-intelligence")]
impl SharedLanguageProvider {
    /// Create a context from one provider instance.
    pub fn new(provider: Box<dyn LanguageProviderBundle>) -> Self {
        Self::new_with_gate(
            provider,
            std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true)),
        )
    }

    /// Create a provider context controlled by a shared lifecycle gate.
    pub fn new_with_gate(
        provider: Box<dyn LanguageProviderBundle>,
        active: std::sync::Arc<std::sync::atomic::AtomicBool>,
    ) -> Self {
        Self {
            inner: std::sync::Arc::new(std::sync::Mutex::new(provider)),
            active,
        }
    }

    /// Revoke access for all cloned contexts retained by consumers.
    pub fn deactivate(&self) {
        self.active
            .store(false, std::sync::atomic::Ordering::Release);
    }

    fn with_active<R>(
        &self,
        operation: impl FnOnce(&mut dyn LanguageProviderBundle) -> R,
    ) -> Option<R> {
        if !self.active.load(std::sync::atomic::Ordering::Acquire) {
            return None;
        }
        self.with_locked_provider(operation)
    }

    fn with_locked_provider<R>(
        &self,
        operation: impl FnOnce(&mut dyn LanguageProviderBundle) -> R,
    ) -> Option<R> {
        use std::sync::atomic::Ordering::Acquire;
        // Waiting for another consumer does not reserve admission. Discard late
        // output if the runtime retired while a bounded operation was running.
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut provider = self.inner.lock().ok()?;
            if !self.active.load(Acquire) {
                return None;
            }
            let value = operation(&mut **provider);
            self.active.load(Acquire).then_some(value)
        }))
        .ok()
        .flatten()
    }

    /// Run a highlighting operation through the shared provider.
    pub fn highlight(&self, language: &LanguageId, source: &str) -> HighlightResult {
        self.with_active(|p| p.highlight(language, source))
            .unwrap_or(HighlightResult::PlainText)
    }

    /// Run a symbol operation while preserving provider ownership.
    pub fn with_symbols<R>(
        &self,
        operation: impl FnOnce(&mut dyn SymbolProvider) -> R,
    ) -> Option<R> {
        self.with_active(|p| operation(p))
    }
}

#[cfg(feature = "code-intelligence")]
impl HighlightProvider for SharedLanguageProvider {
    fn highlight(&mut self, language: &LanguageId, source: &str) -> HighlightResult {
        SharedLanguageProvider::highlight(self, language, source)
    }
    fn supports(&self, language: &LanguageId) -> bool {
        self.with_active(|p| p.supports(language)).unwrap_or(false)
    }
}

/// Source-only symbol capability that can be supplied by built-in or WASM providers.
#[cfg(feature = "code-intelligence")]
pub trait SymbolProvider {
    /// Find a definition and references.
    fn find_symbol(
        &mut self,
        language: &str,
        source: &str,
        root: &std::path::Path,
        path: &std::path::Path,
        name: &str,
    ) -> Option<symbol_queries::SymbolResult>;
    /// Find all references.
    fn find_references(
        &mut self,
        language: &str,
        source: &str,
        path: &std::path::Path,
        name: &str,
    ) -> Result<Vec<SourceLocation>, String>;
    /// List symbols.
    fn list_symbols(
        &mut self,
        language: &str,
        source: &str,
        file: &str,
        kind: Option<&str>,
    ) -> Result<Vec<SymbolInfo>, String>;
    /// List imports.
    fn list_imports(
        &mut self,
        language: &str,
        source: &str,
        path: &std::path::Path,
    ) -> Result<Vec<symbol_queries::ImportInfo>, String>;
}

#[cfg(feature = "wasm-provider")]
pub mod wasm_provider;
#[cfg(feature = "wasm-provider")]
pub use wasm_provider::decode_symbol_value;

/// Renderer-neutral language operations shared by text consumers.
#[cfg(feature = "code-intelligence")]
pub trait LanguageProvider {
    /// Return highlighted semantic spans, or plain text when unavailable.
    fn highlight(&mut self, language: &LanguageId, source: &str) -> HighlightResult;
    /// Whether a grammar is available for the language.
    fn supports(&self, language: &LanguageId) -> bool;

    /// Find a named definition and its references in caller-provided source.
    fn find_symbol(
        &self,
        language: &str,
        source: &str,
        root: &std::path::Path,
        path: &std::path::Path,
        name: &str,
    ) -> Option<symbol_queries::SymbolResult>;
    /// Find references in caller-provided source.
    fn find_references(
        &self,
        language: &str,
        source: &str,
        path: &std::path::Path,
        name: &str,
    ) -> Result<Vec<SourceLocation>, String>;
    /// List symbols in caller-provided source.
    fn list_symbols(
        &self,
        language: &str,
        source: &str,
        file: &str,
        kind: Option<&str>,
    ) -> Result<Vec<SymbolInfo>, String>;
    /// List imports in caller-provided source.
    fn list_imports(
        &self,
        language: &str,
        source: &str,
        path: &std::path::Path,
    ) -> Result<Vec<symbol_queries::ImportInfo>, String>;
}

use serde::{Deserialize, Serialize};

#[cfg(feature = "code-intelligence")]
/// Built-in source-only symbol operations; no filesystem access is performed.
pub mod symbol;

/// Source-only built-in definition, reference, and import operations.
#[cfg(feature = "code-intelligence")]
pub mod symbol_queries;

#[cfg(feature = "code-intelligence")]
fn parse_builtin(language: &str, source: &str) -> Result<arborium::tree_sitter::Tree, String> {
    use arborium::tree_sitter::{ParseOptions, ParseState, Parser};
    use std::ops::ControlFlow;
    let start = std::time::Instant::now();
    let language = LanguageId::parse(language).ok_or("language not loaded")?;
    let mut parser = Parser::new();
    let grammar = arborium::get_language(language.as_str()).ok_or("language not loaded")?;
    parser.set_language(&grammar).map_err(|e| e.to_string())?;
    let mut progress = |_: &ParseState| {
        if start.elapsed().as_millis() > 500 {
            ControlFlow::Break(())
        } else {
            ControlFlow::Continue(())
        }
    };
    let tree = parser
        .parse_with_options(
            &mut |offset, _| &source.as_bytes()[offset..],
            None,
            Some(ParseOptions::new().progress_callback(&mut progress)),
        )
        .ok_or_else(|| "parse failed".to_owned())?;
    // Validate before recursive compatibility visitors run. TreeCursor traversal itself
    // uses no Rust recursion, so an adversarial tree cannot exhaust the visitor stack.
    let mut cursor = tree.walk();
    let mut depth = 0usize;
    let mut nodes = 0usize;
    loop {
        nodes += 1;
        if depth > 128 || nodes > 1_000_000 || start.elapsed().as_millis() > 500 {
            return Err("parse budget exceeded".to_owned());
        }
        if cursor.goto_first_child() {
            depth += 1;
            continue;
        }
        loop {
            if cursor.goto_next_sibling() {
                break;
            }
            if !cursor.goto_parent() {
                drop(cursor);
                return Ok(tree);
            }
            depth -= 1;
        }
    }
}

#[cfg(feature = "code-intelligence")]
fn guarded<T>(operation: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(operation))
        .unwrap_or_else(|_| Err("parse failed".to_owned()))
}

/// Built-in, renderer-independent highlighting adapter.
#[cfg(feature = "code-intelligence")]
pub struct BuiltinHighlighter(Option<arborium::Highlighter>);

#[cfg(feature = "code-intelligence")]
impl Default for BuiltinHighlighter {
    fn default() -> Self {
        Self(std::panic::catch_unwind(arborium::Highlighter::new).ok())
    }
}

#[cfg(feature = "code-intelligence")]
impl BuiltinHighlighter {
    /// Construct a provider for source-only symbol queries without allocating
    /// the arborium highlighter bundle.
    pub fn symbol_only() -> Self {
        Self(None)
    }
    /// Highlight a source using the existing built-in grammars, falling back on failure.
    pub fn highlight(&mut self, language: &LanguageId, source: &str) -> HighlightResult {
        let Some(highlighter) = self.0.as_mut() else {
            return HighlightResult::PlainText;
        };
        let start = std::time::Instant::now();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            highlighter.highlight_spans(language.as_str(), source)
        }));
        match result {
            Ok(Ok(spans)) if start.elapsed().as_millis() <= 500 => HighlightResult::Spans(
                spans
                    .into_iter()
                    .map(|s| HighlightSpan {
                        start: s.start as usize,
                        end: s.end as usize,
                        capture: s.capture,
                    })
                    .collect(),
            ),
            _ => HighlightResult::PlainText,
        }
    }

    /// Whether the built-in grammar bundle contains this language.
    pub fn supports(&self, language: &LanguageId) -> bool {
        std::panic::catch_unwind(|| arborium::get_language(language.as_str()).is_some())
            .unwrap_or(false)
    }
}

#[cfg(feature = "code-intelligence")]
impl HighlightProvider for BuiltinHighlighter {
    fn highlight(&mut self, language: &LanguageId, source: &str) -> HighlightResult {
        Self::highlight(self, language, source)
    }

    fn supports(&self, language: &LanguageId) -> bool {
        Self::supports(self, language)
    }
}

#[cfg(feature = "code-intelligence")]
impl SymbolProvider for BuiltinHighlighter {
    fn find_symbol(
        &mut self,
        l: &str,
        s: &str,
        r: &std::path::Path,
        p: &std::path::Path,
        n: &str,
    ) -> Option<symbol_queries::SymbolResult> {
        <Self as LanguageProvider>::find_symbol(self, l, s, r, p, n)
    }
    fn find_references(
        &mut self,
        l: &str,
        s: &str,
        p: &std::path::Path,
        n: &str,
    ) -> Result<Vec<SourceLocation>, String> {
        <Self as LanguageProvider>::find_references(self, l, s, p, n)
    }
    fn list_symbols(
        &mut self,
        l: &str,
        s: &str,
        f: &str,
        k: Option<&str>,
    ) -> Result<Vec<SymbolInfo>, String> {
        <Self as LanguageProvider>::list_symbols(self, l, s, f, k)
    }
    fn list_imports(
        &mut self,
        l: &str,
        s: &str,
        p: &std::path::Path,
    ) -> Result<Vec<symbol_queries::ImportInfo>, String> {
        <Self as LanguageProvider>::list_imports(self, l, s, p)
    }
}

#[cfg(feature = "code-intelligence")]
impl LanguageProvider for BuiltinHighlighter {
    fn highlight(&mut self, language: &LanguageId, source: &str) -> HighlightResult {
        Self::highlight(self, language, source)
    }

    fn supports(&self, language: &LanguageId) -> bool {
        Self::supports(self, language)
    }

    fn find_symbol(
        &self,
        language: &str,
        source: &str,
        root: &std::path::Path,
        path: &std::path::Path,
        name: &str,
    ) -> Option<symbol_queries::SymbolResult> {
        symbol_queries::find_symbol(language, source, root, path, name)
    }
    fn find_references(
        &self,
        language: &str,
        source: &str,
        path: &std::path::Path,
        name: &str,
    ) -> Result<Vec<SourceLocation>, String> {
        symbol_queries::find_references(language, source, path, name)
    }
    fn list_symbols(
        &self,
        language: &str,
        source: &str,
        file: &str,
        kind: Option<&str>,
    ) -> Result<Vec<SymbolInfo>, String> {
        symbol::list_symbols(language, source, file, kind)
    }
    fn list_imports(
        &self,
        language: &str,
        source: &str,
        path: &std::path::Path,
    ) -> Result<Vec<symbol_queries::ImportInfo>, String> {
        symbol_queries::list_imports(language, source, path)
    }
}

/// Resolve the existing symbol-tool extension policy, including case sensitivity.
/// Unknown extensions remain unsupported even when a similarly named grammar exists.
pub fn language_for_extension(extension: &str) -> Option<&'static str> {
    match Some(extension) {
        Some("rs") => Some("rust"),
        Some("py") => Some("python"),
        Some("ts") | Some("tsx") => Some("typescript"),
        Some("js") | Some("jsx") | Some("mjs") => Some("javascript"),
        Some("go") => Some("go"),
        Some("java") => Some("java"),
        Some("c") | Some("h") => Some("c"),
        Some("cpp") | Some("cc") | Some("cxx") | Some("hpp") => Some("cpp"),
        Some("cs") => Some("c-sharp"),
        Some("sh") | Some("bash") | Some("zsh") => Some("bash"),
        Some("sql") => Some("sql"),
        Some("ps1") => Some("powershell"),
        Some("lua") => Some("lua"),
        Some("dart") => Some("dart"),
        Some("html") => Some("html"),
        Some("css") => Some("css"),
        Some("json") => Some("json"),
        Some("yaml") | Some("yml") => Some("yaml"),
        Some("toml") => Some("toml"),
        Some("md") => Some("markdown"),
        Some("rb") => Some("ruby"),
        Some("php") => Some("php"),
        Some("kt") | Some("kts") => Some("kotlin"),
        Some("swift") => Some("swift"),
        _ => None,
    }
}

/// Canonical language identifier used by text consumers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LanguageId(String);

impl LanguageId {
    /// Normalize a user or file-extension alias into a canonical identifier.
    pub fn parse(value: &str) -> Option<Self> {
        let normalized = value.trim().trim_start_matches('.').to_ascii_lowercase();
        let canonical = match normalized.as_str() {
            "rs" | "rust" => "rust",
            "py" | "python" => "python",
            "js" | "jsx" | "javascript" => "javascript",
            "ts" | "tsx" | "typescript" => "typescript",
            "sh" | "bash" | "zsh" => "bash",
            "yml" | "yaml" => "yaml",
            "md" | "markdown" => "markdown",
            "c++" | "cpp" | "cc" | "cxx" => "cpp",
            "c#" | "cs" | "c-sharp" => "c-sharp",
            other if !other.is_empty() => other,
            _ => return None,
        };
        Some(Self(canonical.to_owned()))
    }

    /// Return the canonical identifier string.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A source range with a semantic highlight capture.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HighlightSpan {
    /// Byte offset of the first source byte.
    pub start: usize,
    /// Byte offset immediately after the final source byte.
    pub end: usize,
    /// Stable capture name, independent of any renderer.
    pub capture: String,
}

/// Renderer-independent highlight result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum HighlightResult {
    /// Parsed spans are available.
    Spans(Vec<HighlightSpan>),
    /// No provider is available; consumers should render plain text.
    PlainText,
}

impl HighlightResult {
    /// Return spans only when the entire result is valid for this UTF-8 source.
    ///
    /// Absent or malformed results return `None`: render the original source as
    /// plain text rather than clamping, reordering or partially accepting spans.
    /// Empty spans are valid. This check does not change serialized forms.
    pub fn validated_spans<'a>(&'a self, source: &str) -> Option<&'a [HighlightSpan]> {
        let Self::Spans(spans) = self else {
            return None;
        };
        let mut previous_end = 0;
        for span in spans {
            if span.start < previous_end
                || span.end < span.start
                || span.end > source.len()
                || !source.is_char_boundary(span.start)
                || !source.is_char_boundary(span.end)
            {
                return None;
            }
            previous_end = span.end;
        }
        Some(spans)
    }
}

/// Provider-independent source request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextRequest {
    /// Language selected by the caller.
    pub language: LanguageId,
    /// UTF-8 source text.
    pub source: String,
}

/// Renderer-neutral source location used by outline and symbol consumers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceLocation {
    /// File path supplied by the symbol consumer (relative or absolute).
    pub file: String,
    /// One-based line number.
    pub line: usize,
    /// One-based column number, or zero when only the line is known.
    pub column: usize,
}

/// A renderer-neutral symbol description.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SymbolInfo {
    /// Symbol name.
    pub name: String,
    /// Stable semantic kind.
    pub kind: String,
    /// Workspace-relative file path.
    pub file: String,
    /// One-based line number.
    pub line: usize,
}

#[cfg(test)]
mod tests {
    use super::{HighlightResult, HighlightSpan, LanguageId};

    #[cfg(feature = "code-intelligence")]
    struct TestProvider;
    #[cfg(feature = "code-intelligence")]
    impl super::HighlightProvider for TestProvider {
        fn highlight(&mut self, _: &LanguageId, _: &str) -> HighlightResult {
            HighlightResult::PlainText
        }
        fn supports(&self, _: &LanguageId) -> bool {
            true
        }
    }
    #[cfg(feature = "code-intelligence")]
    impl super::SymbolProvider for TestProvider {
        fn find_symbol(
            &mut self,
            _: &str,
            _: &str,
            _: &std::path::Path,
            _: &std::path::Path,
            _: &str,
        ) -> Option<super::symbol_queries::SymbolResult> {
            None
        }
        fn find_references(
            &mut self,
            _: &str,
            _: &str,
            _: &std::path::Path,
            _: &str,
        ) -> Result<Vec<super::SourceLocation>, String> {
            Ok(Vec::new())
        }
        fn list_symbols(
            &mut self,
            _: &str,
            _: &str,
            _: &str,
            _: Option<&str>,
        ) -> Result<Vec<super::SymbolInfo>, String> {
            Ok(Vec::new())
        }
        fn list_imports(
            &mut self,
            _: &str,
            _: &str,
            _: &std::path::Path,
        ) -> Result<Vec<super::symbol_queries::ImportInfo>, String> {
            Ok(Vec::new())
        }
    }

    #[cfg(feature = "code-intelligence")]
    #[test]
    fn shared_provider_context_routes_both_consumer_families() {
        let context = super::SharedLanguageProvider::new(Box::new(TestProvider));
        let language = LanguageId::parse("rust").expect("language");
        assert!(matches!(
            context.highlight(&language, "fn main() {}"),
            HighlightResult::PlainText
        ));
        assert!(
            context
                .with_symbols(|p| p.find_references("rust", "", std::path::Path::new("x"), "main"))
                .is_some()
        );
    }

    #[cfg(feature = "code-intelligence")]
    #[test]
    fn stop_rejects_queued_and_retained_calls_and_discards_late_results() {
        use super::{HighlightProvider, SharedLanguageProvider};
        use std::sync::mpsc;

        let provider = SharedLanguageProvider::new(Box::new(TestProvider));
        let retained = provider.clone();
        let language = LanguageId::parse("rust").expect("language");
        let (entered, running) = mpsc::sync_channel(0);
        let (release, finish) = mpsc::sync_channel(0);
        let (started, waiting) = mpsc::sync_channel(0);
        std::thread::scope(|scope| {
            let in_flight = scope.spawn(move || {
                retained.with_symbols(|_| {
                    entered.send(()).expect("entered");
                    finish.recv().expect("finish");
                    "late"
                })
            });
            running.recv().expect("in flight");
            let queued = provider.clone();
            let invoked = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
            let flag = invoked.clone();
            let waiting_call = scope.spawn(move || {
                // Pause after the fast check while the first call holds the lock.
                assert!(queued.active.load(std::sync::atomic::Ordering::Acquire));
                assert!(matches!(
                    queued.inner.try_lock(),
                    Err(std::sync::TryLockError::WouldBlock)
                ));
                started.send(()).expect("queued");
                queued.with_locked_provider(|_| {
                    flag.store(true, std::sync::atomic::Ordering::Release)
                })
            });
            waiting.recv().expect("started");
            provider.deactivate();
            release.send(()).expect("release");
            assert_eq!(in_flight.join().expect("joined"), None);
            assert_eq!(waiting_call.join().expect("queued result"), None);
            assert!(!invoked.load(std::sync::atomic::Ordering::Acquire));
        });
        assert!(!provider.supports(&language));
        assert_eq!(
            provider.highlight(&language, "fn f() {}"),
            HighlightResult::PlainText
        );
        assert!(provider.with_symbols(|_| ()).is_none());
    }

    #[cfg(feature = "code-intelligence")]
    #[test]
    fn a_panicking_provider_is_unavailable_to_its_clones_only() {
        use super::{HighlightProvider, SharedLanguageProvider};
        let provider = SharedLanguageProvider::new(Box::new(TestProvider));
        let other = SharedLanguageProvider::new(Box::new(TestProvider));
        let language = LanguageId::parse("rust").expect("language");
        let retained = provider.clone();
        assert!(
            provider
                .with_symbols::<()>(|_| panic!("provider failed"))
                .is_none()
        );
        assert!(!retained.supports(&language));
        assert!(retained.with_symbols(|_| ()).is_none());
        assert!(other.supports(&language));
    }

    #[test]
    fn aliases_normalize_to_one_identifier() {
        assert_eq!(
            LanguageId::parse("TSX").expect("TSX should parse").as_str(),
            "typescript"
        );
        assert_eq!(
            LanguageId::parse(".rs").expect(".rs should parse").as_str(),
            "rust"
        );
    }

    #[test]
    fn highlight_result_is_renderer_neutral_and_serializable() {
        let result = HighlightResult::Spans(vec![HighlightSpan {
            start: 0,
            end: 3,
            capture: "keyword".into(),
        }]);
        let encoded = serde_json::to_string(&result).expect("language result should serialize");
        assert!(encoded.contains("keyword"));
    }

    #[test]
    fn language_ids_trim_extensions_and_reject_empty_values() {
        assert_eq!(
            LanguageId::parse(" .PY ")
                .expect(".PY should parse")
                .as_str(),
            "python"
        );
        assert!(LanguageId::parse("   ").is_none());
    }
}
