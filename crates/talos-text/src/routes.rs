use crate::{
    BuiltinHighlighter, HighlightProvider, HighlightResult, LanguageId, SharedLanguageProvider,
    SourceLocation, SymbolInfo, SymbolProvider,
    symbol_queries::{ImportInfo, SymbolResult},
};
use std::path::Path;

/// Routes canonical language identifiers to a single provider per language.
/// Unassigned languages retain the built-in provider. A stopped assignment
/// stays unavailable until the host constructs a new selection.
pub struct LanguageRoutes {
    explicit: Vec<(LanguageId, String, SharedLanguageProvider)>,
    builtin: BuiltinHighlighter,
}

impl LanguageRoutes {
    /// Compose the selected contexts after checking identifiers and duplicates.
    pub fn new(entries: Vec<(String, String, SharedLanguageProvider)>) -> Result<Self, String> {
        Ok(Self {
            explicit: Self::checked(entries)?,
            builtin: BuiltinHighlighter::default(),
        })
    }

    /// Validate declarations before a managed probe and again with actual providers.
    pub fn checked<T>(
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

    /// Iterate the canonical language and package labels without executing providers.
    pub fn assignments(&self) -> impl Iterator<Item = (&LanguageId, &str)> {
        self.explicit
            .iter()
            .map(|(id, name, _)| (id, name.as_str()))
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
        self.try_find_symbol(language, source, root, path, name)
            .ok()
            .flatten()
    }

    fn try_find_symbol(
        &mut self,
        language: &str,
        source: &str,
        root: &Path,
        path: &Path,
        name: &str,
    ) -> Result<Option<SymbolResult>, String> {
        self.symbols(language, |p| {
            p.try_find_symbol(language, source, root, path, name)
        })
        .ok_or("provider unavailable")?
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
