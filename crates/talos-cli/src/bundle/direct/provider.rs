//! Pin checked bytes to the session. Compile only on the first matching call.

use super::{Language, Package};
use std::{
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};
use talos_plugin::{
    LoadedLanguageProvider, WasmLanguageProvider,
    wasm::{WasmModule, WasmRuntime},
};
use talos_text::{
    HighlightProvider, HighlightResult, LanguageId, SharedLanguageProvider, SourceLocation,
    SymbolInfo, SymbolProvider,
    symbol_queries::{ImportInfo, SymbolResult},
};

pub(crate) struct Binding {
    initialized: Arc<AtomicBool>,
    pub(crate) language: Language,
    pub(crate) version: String,
    pub(crate) context: SharedLanguageProvider,
}

impl Binding {
    pub(crate) fn new(language: Language, package: Package) -> Self {
        let live = Arc::new(AtomicBool::new(true));
        let initialized = Arc::new(AtomicBool::new(false));
        let provider = Provider {
            initialized: initialized.clone(),
            live: live.clone(),
            language,
            wasm: Some(package.wasm),
            guest: None,
        };
        Self {
            initialized,
            language,
            version: package.version,
            context: SharedLanguageProvider::new_with_gate(Box::new(provider), live),
        }
    }

    pub(crate) fn is_initialized(&self) -> bool {
        self.initialized.load(Ordering::Acquire)
    }
}

struct Provider {
    initialized: Arc<AtomicBool>,
    live: Arc<AtomicBool>,
    language: Language,
    wasm: Option<Vec<u8>>,
    guest: Option<LoadedLanguageProvider>,
}

impl Provider {
    fn initialize(&self, name: &str, bytes: &[u8]) -> Result<LoadedLanguageProvider, String> {
        let runtime = WasmRuntime::new(100_000, 250).map_err(|_| "WASM runtime unavailable")?;
        let module =
            WasmModule::from_bytes(Arc::new(runtime), bytes).map_err(|_| "invalid WASM guest")?;
        let provider = WasmLanguageProvider::new(Default::default());
        if !self.live.load(Ordering::Acquire) || provider.validated_abi(&module).ok() != Some(2) {
            return Err("language ABI mismatch".into());
        }
        Ok(LoadedLanguageProvider {
            language: name.to_owned(),
            provider,
            module,
        })
    }

    // SharedLanguageProvider serializes operations, contains dependency panics
    // and discards late results on retirement. Never retry a failed admission.
    fn guest(&mut self, name: &str) -> Result<&mut LoadedLanguageProvider, String> {
        if !self.live.load(Ordering::Acquire) {
            return Err("language retired".into());
        }
        if name != self.language.name() {
            return Err("wrong language".into());
        }
        if let Some(bytes) = self.wasm.take() {
            let guest = self.initialize(name, &bytes).inspect_err(|_| {
                self.live.store(false, Ordering::Release);
            })?;
            self.guest = Some(guest);
            self.initialized.store(true, Ordering::Release);
        }
        if !self.live.load(Ordering::Acquire) {
            return Err("language retired".into());
        }
        self.guest
            .as_mut()
            .ok_or_else(|| "language guest unavailable".into())
    }
}

impl HighlightProvider for Provider {
    fn supports(&self, language: &LanguageId) -> bool {
        language.as_str() == self.language.name() && (self.wasm.is_some() || self.guest.is_some())
    }

    fn highlight(&mut self, language: &LanguageId, source: &str) -> HighlightResult {
        self.guest(language.as_str())
            .map(|guest| guest.highlight(language, source))
            .unwrap_or(HighlightResult::PlainText)
    }
}

impl SymbolProvider for Provider {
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
        self.guest(language)?
            .try_find_symbol(language, source, root, path, name)
    }

    fn find_references(
        &mut self,
        language: &str,
        source: &str,
        path: &Path,
        name: &str,
    ) -> Result<Vec<SourceLocation>, String> {
        self.guest(language)?
            .find_references(language, source, path, name)
    }

    fn list_symbols(
        &mut self,
        language: &str,
        source: &str,
        file: &str,
        kind: Option<&str>,
    ) -> Result<Vec<SymbolInfo>, String> {
        self.guest(language)?
            .list_symbols(language, source, file, kind)
    }

    fn list_imports(
        &mut self,
        language: &str,
        source: &str,
        path: &Path,
    ) -> Result<Vec<ImportInfo>, String> {
        self.guest(language)?.list_imports(language, source, path)
    }
}
