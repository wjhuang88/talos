//! One selection per CLI or TUI runtime. Only a missing assignment
//! permits a built-in. An unavailable assignment still owns its language.

#[cfg(test)]
use std::path::Path;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use talos_core::session::SessionOp;
use talos_plugin::lifecycle::PluginLifecycle;
pub(crate) use talos_text::LanguageRoutes;
#[cfg(test)]
use talos_text::{
    BuiltinHighlighter, SourceLocation, SymbolInfo, SymbolProvider,
    symbol_queries::{ImportInfo, SymbolResult},
};
use talos_text::{HighlightProvider, HighlightResult, LanguageId, SharedLanguageProvider};
use tokio::sync::{mpsc, watch};

/// Both consumers receive the same handle. Preparation cannot admit a call.
pub(crate) struct SessionLanguages {
    pub(crate) context: SharedLanguageProvider,
    published: Arc<AtomicBool>,
    owners: Vec<PluginLifecycle>,
    bindings: Vec<(LanguageId, String)>,
    pub(crate) managed: Vec<talos_plugin::signed::session::Binding>,
    pub(crate) direct: Vec<crate::bundle::direct::Binding>,
    pub(crate) store: Option<std::path::PathBuf>,
}

impl SessionLanguages {
    pub(crate) fn new(routes: LanguageRoutes, owners: Vec<PluginLifecycle>) -> Self {
        let published = Arc::new(AtomicBool::new(false));
        let bindings = routes
            .assignments()
            .map(|(id, name)| (id.clone(), name.to_owned()))
            .collect();
        let context = SharedLanguageProvider::new_with_gate(Box::new(routes), published.clone());
        Self {
            context,
            published,
            owners,
            bindings,
            managed: Vec::new(),
            direct: Vec::new(),
            store: None,
        }
    }

    pub(crate) fn with_selections(
        mut self,
        managed: Vec<talos_plugin::signed::session::Binding>,
        direct: Vec<crate::bundle::direct::Binding>,
        store: Option<std::path::PathBuf>,
    ) -> Self {
        self.managed = managed;
        self.direct = direct;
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
        !self.bindings.is_empty()
    }

    pub(crate) fn publish(&self) {
        self.published.store(true, Ordering::Release);
    }

    pub(crate) fn retire(&self) {
        self.context.deactivate();
        for binding in &self.direct {
            binding.context.deactivate();
        }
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
            .chain(routes.direct.iter().filter_map(|binding| {
                Some((
                    LanguageId::parse(binding.language.name())?,
                    binding.context.clone(),
                ))
            }))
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
        let python = routes
            .list_symbols("python", "def demo():\n    pass", "file.py", None)
            .expect("unrelated selection");
        assert!(python.iter().any(|s| s.name == "demo"));
        // Cargo can unify features with an embedding host in a workspace build.
        let native = BuiltinHighlighter::symbol_only();
        for (language, file, input) in [
            ("go", "file.go", "package demo\nfunc demo() {}"),
            ("javascript", "file.js", "function demo() {}"),
            ("typescript", "file.ts", "function demo() {}"),
        ] {
            let id = LanguageId::parse(language).expect("known language");
            let symbols = routes.list_symbols(language, input, file, None);
            assert_eq!(routes.supports(&id), native.supports(&id), "{language}");
            if native.supports(&id) {
                assert!(symbols.expect("native").iter().any(|s| s.name == "demo"));
            } else {
                assert!(symbols.is_err());
                assert_eq!(routes.highlight(&id, input), HighlightResult::PlainText);
                assert!(
                    routes
                        .try_find_symbol(language, input, Path::new(""), Path::new(file), "demo")
                        .is_err()
                );
            }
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
