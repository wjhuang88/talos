//! One selection per CLI or TUI runtime. Only a missing assignment
//! permits a built-in. An unavailable assignment still owns its language.

use std::path::Path;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use talos_core::session::SessionOp;
use talos_plugin::lifecycle::PluginLifecycle;
use talos_text::{
    BuiltinHighlighter, HighlightProvider, HighlightResult, LanguageId, SharedLanguageProvider,
    SourceLocation, SymbolInfo, SymbolProvider,
    symbol_queries::{ImportInfo, SymbolResult},
};
use tokio::sync::{mpsc, watch};

/// Both consumers receive the same handle. Preparation cannot admit a call.
pub(crate) struct SessionLanguages {
    pub(crate) context: SharedLanguageProvider,
    published: Arc<AtomicBool>,
    owners: Vec<PluginLifecycle>,
    bindings: Vec<(LanguageId, String)>,
    pub(crate) managed: Vec<talos_plugin::signed::session::Binding>,
    pub(crate) store: Option<std::path::PathBuf>,
}

impl SessionLanguages {
    pub(crate) fn new(routes: LanguageRoutes, owners: Vec<PluginLifecycle>) -> Self {
        let published = Arc::new(AtomicBool::new(false));
        let bindings = routes
            .explicit
            .iter()
            .map(|(id, name, _)| (id.clone(), name.clone()))
            .collect();
        let context = SharedLanguageProvider::new_with_gate(Box::new(routes), published.clone());
        Self {
            context,
            published,
            owners,
            bindings,
            managed: Vec::new(),
            store: None,
        }
    }

    pub(crate) fn with_managed(
        mut self,
        managed: Vec<talos_plugin::signed::session::Binding>,
        store: Option<std::path::PathBuf>,
    ) -> Self {
        self.managed = managed;
        self.store = store;
        self
    }

    /// A stopped provider still owns its route. This lookup never calls the guest.
    pub(crate) fn bound_package(&self, name: &str) -> Option<&str> {
        self.bindings
            .iter()
            .find(|(id, _)| id.as_str() == name)
            .map(|(_, package)| package.as_str())
    }

    pub(crate) fn is_published(&self) -> bool {
        self.published.load(Ordering::Acquire)
    }

    pub(crate) fn has_explicit_language(&self) -> bool {
        !self.owners.is_empty() || !self.managed.is_empty()
    }

    pub(crate) fn publish(&self) {
        self.published.store(true, Ordering::Release);
    }

    pub(crate) fn retire(&self) {
        self.context.deactivate();
        for binding in &self.managed {
            binding.stop();
        }
        for plugin in &self.owners {
            if let Err(error) = plugin.stop() {
                tracing::warn!(%error, "failed to withdraw a retired language provider");
            }
        }
    }
}

/// Follow the same command route as /plugins, including same-generation
/// replacements. Only the conversation loop can receive a new route. Keeping
/// a receiver here would let publication succeed after that loop has exited.
pub(crate) struct SessionHighlighter(pub(crate) watch::Sender<mpsc::Sender<SessionOp>>);

impl SessionHighlighter {
    pub(crate) fn saved_routes(&self) -> Vec<(LanguageId, SharedLanguageProvider)> {
        let Some(routes) = self.current().filter(|r| r.is_published()) else {
            return Vec::new();
        };
        routes
            .managed
            .iter()
            .filter(|binding| binding.from_saved_choice())
            .filter_map(|binding| {
                Some((
                    LanguageId::parse(binding.language().name())?,
                    binding.context(),
                ))
            })
            .collect()
    }

    fn current(&self) -> Option<Arc<SessionLanguages>> {
        if self.0.is_closed() {
            return None;
        }
        let sender = self.0.borrow().clone();
        crate::session_transition::session_plugins(&sender)?.languages
    }
}

impl HighlightProvider for SessionHighlighter {
    fn supports(&self, language: &LanguageId) -> bool {
        self.current().is_some_and(|s| s.context.supports(language))
    }

    fn highlight(&mut self, language: &LanguageId, source: &str) -> HighlightResult {
        self.current()
            .map(|s| s.context.highlight(language, source))
            .unwrap_or(HighlightResult::PlainText)
    }
}

pub(crate) struct LanguageRoutes {
    explicit: Vec<(LanguageId, String, SharedLanguageProvider)>,
    builtin: BuiltinHighlighter,
}

impl LanguageRoutes {
    pub(crate) fn new(
        entries: Vec<(String, String, SharedLanguageProvider)>,
    ) -> Result<Self, String> {
        Ok(Self {
            explicit: Self::checked(entries)?,
            builtin: BuiltinHighlighter::default(),
        })
    }

    /// Validate declarations before a managed probe and again with actual providers.
    pub(crate) fn checked<T>(
        mut entries: Vec<(String, String, T)>,
    ) -> Result<Vec<(LanguageId, String, T)>, String> {
        entries.sort_by(|(a, x, _), (b, y, _)| (a, x).cmp(&(b, y)));
        let mut explicit = Vec::with_capacity(entries.len());
        let mut previous = None;
        for (declared, package, provider) in entries {
            let id = LanguageId::parse(&declared)
                .ok_or_else(|| format!("missing language identifier in {package:?}"))?;
            if declared != id.as_str() {
                return Err(format!(
                    "noncanonical language {declared:?} in {package:?}, rebuild the package with {:?}",
                    id.as_str()
                ));
            }
            if let Some((last, name)) = previous
                && last == declared
            {
                return Err(format!(
                    "duplicate explicit language {declared:?} in {name:?} and {package:?}, select only one provider"
                ));
            }
            previous = Some((declared, package.clone()));
            explicit.push((id, package, provider));
        }
        Ok(explicit)
    }

    fn selected(&self, language: &LanguageId) -> Option<&SharedLanguageProvider> {
        self.explicit
            .binary_search_by(|(id, _, _)| id.as_str().cmp(language.as_str()))
            .ok()
            .map(|index| &self.explicit[index].2)
    }

    fn symbols<T>(
        &mut self,
        language: &str,
        operation: impl FnOnce(&mut dyn SymbolProvider) -> T,
    ) -> Option<T> {
        let id = LanguageId::parse(language).filter(|id| id.as_str() == language)?;
        match self.selected(&id) {
            Some(provider) => provider.with_symbols(operation),
            None => Some(operation(&mut self.builtin)),
        }
    }
}

impl HighlightProvider for LanguageRoutes {
    fn supports(&self, language: &LanguageId) -> bool {
        match self.selected(language) {
            Some(provider) => provider.supports(language),
            None => self.builtin.supports(language),
        }
    }

    fn highlight(&mut self, language: &LanguageId, source: &str) -> HighlightResult {
        match self.selected(language) {
            Some(provider) => provider.highlight(language, source),
            None => self.builtin.highlight(language, source),
        }
    }
}

impl SymbolProvider for LanguageRoutes {
    fn find_symbol(
        &mut self,
        language: &str,
        source: &str,
        root: &Path,
        path: &Path,
        name: &str,
    ) -> Option<SymbolResult> {
        self.symbols(language, |p| {
            p.find_symbol(language, source, root, path, name)
        })
        .flatten()
    }

    fn find_references(
        &mut self,
        language: &str,
        source: &str,
        path: &Path,
        name: &str,
    ) -> Result<Vec<SourceLocation>, String> {
        self.symbols(language, |p| {
            p.find_references(language, source, path, name)
        })
        .ok_or("provider unavailable")?
    }

    fn list_symbols(
        &mut self,
        language: &str,
        source: &str,
        file: &str,
        kind: Option<&str>,
    ) -> Result<Vec<SymbolInfo>, String> {
        self.symbols(language, |p| p.list_symbols(language, source, file, kind))
            .ok_or("provider unavailable")?
    }

    fn list_imports(
        &mut self,
        language: &str,
        source: &str,
        path: &Path,
    ) -> Result<Vec<ImportInfo>, String> {
        self.symbols(language, |p| p.list_imports(language, source, path))
            .ok_or("provider unavailable")?
    }
}

#[cfg(test)]
pub(crate) mod integration;

#[cfg(test)]
mod tests {
    use super::*;

    fn builtin() -> SharedLanguageProvider {
        SharedLanguageProvider::new(Box::new(BuiltinHighlighter::default()))
    }

    #[test]
    fn assignments_must_be_canonical_and_unique_in_any_order() {
        for alias in ["rs", "py", ".rs", " Rust", "PYTHON", ""] {
            assert!(LanguageRoutes::new(vec![(alias.into(), "a".into(), builtin())]).is_err());
        }
        for (first, second) in [("b", "a"), ("a", "b")] {
            let error = LanguageRoutes::new(vec![
                ("rust".into(), first.into(), builtin()),
                ("rust".into(), second.into(), builtin()),
            ])
            .err()
            .expect("duplicate language");
            assert_eq!(
                error,
                r#"duplicate explicit language "rust" in "a" and "b", select only one provider"#
            );
        }
    }

    #[test]
    fn stopping_one_language_cannot_fall_through_or_affect_other_languages() {
        let rust = builtin();
        let python = builtin();
        let mut routes = LanguageRoutes::new(vec![
            ("rust".into(), "rust-dev".into(), rust.clone()),
            ("python".into(), "python-dev".into(), python),
        ])
        .expect("routes");
        let id = LanguageId::parse("rust").expect("id");
        let source = "fn demo() {}";
        let path = Path::new("file.rs");
        assert!(routes.supports(&id));
        assert!(
            routes
                .find_symbol("rust", source, Path::new(""), path, "demo")
                .is_some()
        );
        rust.deactivate();
        assert!(!routes.supports(&id));
        assert_eq!(routes.highlight(&id, source), HighlightResult::PlainText);
        assert!(
            routes
                .find_symbol("rust", source, Path::new(""), path, "demo")
                .is_none()
        );
        assert!(
            routes
                .find_references("rust", source, path, "demo")
                .is_err()
        );
        assert!(
            routes
                .list_symbols("rust", source, "file.rs", None)
                .is_err()
        );
        assert!(routes.list_imports("rust", source, path).is_err());
        assert!(routes.list_symbols("rs", source, "file.rs", None).is_err());
        for (language, input) in [
            ("python", "def demo():\n    pass"),
            ("typescript", "function demo() {}"),
            ("go", "package demo\nfunc demo() {}"),
        ] {
            let symbols = routes
                .list_symbols(language, input, "file", None)
                .expect("unrelated");
            assert!(symbols.iter().any(|s| s.name == "demo"), "{language}");
        }
        let unknown = LanguageId::parse("unrecognized").expect("nonempty");
        assert!(!routes.supports(&unknown));
        assert_eq!(
            routes.highlight(&unknown, source),
            HighlightResult::PlainText
        );
        assert!(
            routes
                .list_symbols("unrecognized", source, "file", None)
                .is_err()
        );
    }
}
