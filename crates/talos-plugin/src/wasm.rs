//! WASM plugin runtime adapter (T46, ADR-032).
//!
//! Loads and executes a WASM module with deterministic resource limits (fuel)
//! and a wall-clock timeout guard (epoch interruption). No host calls are
//! provided — the module runs in full sandbox isolation. All failures degrade
//! to recoverable errors; none may panic the host process (Hard Constraint #9).

use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use serde_json::{Value, json};
use talos_core::tool::{
    AgentTool, ToolFamily, ToolNature, ToolPermissionFacet, ToolProvenance, ToolRegistry,
    ToolResourceKind, ToolResult,
};
use thiserror::Error;
use tokio_util::sync::CancellationToken;

use crate::manifest::LanguageProviderDeclaration;
use crate::manifest::parse_manifest;
use crate::{PluginManifest, PluginTool};
use talos_text::wasm_provider::{
    ProviderRequest, SymbolRequest, SymbolResponse, WASM_LANGUAGE_RUN_EXPORT, WasmProviderLimits,
    decode_highlight, decode_symbol_response, encode_request, encode_symbol_request,
    validate_memory_range,
};
use talos_text::wasm_provider::{WASM_LANGUAGE_ABI_EXPORT, validate_abi_version};
use talos_text::wasm_provider::{WASM_LANGUAGE_ALLOC_EXPORT, WASM_LANGUAGE_ALLOCATED_ABI_VERSION};

mod language_execution;
use language_execution::Invocation;

const MAX_PLUGIN_TOOL_OUTPUT: usize = 2_000;
/// Manifest filename for an explicitly selected local plugin package.
pub const PLUGIN_MANIFEST_FILE: &str = "talos-plugin.toml";

/// Typed runtime state for one successfully loaded plugin package.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadedPluginPackage {
    /// Stable manifest package name.
    pub name: String,
    /// Manifest package version.
    pub version: String,
    /// Runtime carrier, currently `wasm`.
    pub carrier: String,
    /// Namespaced tool capabilities registered by the package.
    pub capabilities: Vec<String>,
}

#[derive(Debug, Error)]
pub enum WasmError {
    /// The conventional package manifest could not be read or validated.
    #[error("plugin manifest failed: {0}")]
    Manifest(String),
    #[error("module compilation failed: {0}")]
    Compile(String),
    #[error("module instantiation failed: {0}")]
    Instantiate(String),
    #[error("exported function 'run' not found or has wrong signature")]
    MissingExport,
    #[error("language provider export not found or has wrong signature")]
    MissingLanguageProviderExport,
    #[error("execution trapped: {0}")]
    Trap(String),
    #[error("execution timed out after {timeout_ms}ms")]
    Timeout { timeout_ms: u64 },
    #[error("plugin path escapes package root: {0}")]
    PathEscape(String),
    #[error("plugin artifact I/O failed: {0}")]
    Io(String),
    #[error("plugin tool name collides with registered tool: {0}")]
    ToolCollision(String),
}

/// Outcome of a failed, explicitly cancellable language request.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum WasmRequestError {
    /// Cancellation was observed before the request returned a result.
    #[error("language probe cancelled")]
    Cancelled,
    /// The request failed an ordinary provider check or execution limit.
    #[error(transparent)]
    Execution(#[from] WasmError),
}

impl WasmRequestError {
    // Callers of the original API never supply a token.
    fn into_wasm(self) -> WasmError {
        match self {
            Self::Execution(error) => error,
            Self::Cancelled => WasmError::Trap(self.to_string()),
        }
    }

    fn from_guest(error: wasmtime::Error, timeout: Duration) -> Self {
        if matches!(error.downcast_ref::<Self>(), Some(Self::Cancelled)) {
            Self::Cancelled
        } else {
            classify_execution_error(error, timeout).into()
        }
    }
}

pub struct WasmRuntime {
    engine: Arc<wasmtime::Engine>,
    fuel: u64,
    timeout: Duration,
}

/// UI-neutral adapter for bounded language-provider wire payloads.
pub struct WasmLanguageProvider {
    limits: WasmProviderLimits,
}

/// An explicitly loaded, admitted language provider with its stable language identity.
pub struct LoadedLanguageProvider {
    /// Canonical language identifier from the package declaration.
    pub language: String,
    /// Bounded provider adapter.
    pub provider: WasmLanguageProvider,
    /// Validated WASM module retained for invocation.
    pub module: WasmModule,
}

impl talos_text::HighlightProvider for LoadedLanguageProvider {
    fn highlight(
        &mut self,
        language: &talos_text::LanguageId,
        source: &str,
    ) -> talos_text::HighlightResult {
        if !self.supports(language) {
            return talos_text::HighlightResult::PlainText;
        }
        let request = ProviderRequest {
            language: self.language.clone(),
            source: source.to_owned(),
        };
        self.trace_operation("highlight");
        self.provider
            .execute_highlight(&self.module, &request)
            .unwrap_or(talos_text::HighlightResult::PlainText)
    }

    fn supports(&self, language: &talos_text::LanguageId) -> bool {
        language.as_str() == self.language
    }
}

impl LoadedLanguageProvider {
    // Observe dispatch at the admitted instance without recording source,
    // query arguments, filesystem paths or guest results.
    fn trace_operation(&self, operation: &'static str) {
        tracing::trace!(target: "talos_plugin::language", provider = ?self.language, operation, "language dispatch");
    }
}

#[cfg(all(feature = "wasm", feature = "code-intelligence"))]
impl LoadedLanguageProvider {
    /// Move this loaded provider into the host's shared consumer context.
    pub fn into_shared_context(self) -> talos_text::SharedLanguageProvider {
        talos_text::SharedLanguageProvider::new(Box::new(self))
    }

    /// Move this provider into a context governed by its lifecycle.
    pub fn into_shared_context_with_gate(
        self,
        gate: std::sync::Arc<std::sync::atomic::AtomicBool>,
    ) -> talos_text::SharedLanguageProvider {
        talos_text::SharedLanguageProvider::new_with_gate(Box::new(self), gate)
    }
}

#[cfg(all(feature = "wasm", feature = "code-intelligence"))]
impl talos_text::SymbolProvider for LoadedLanguageProvider {
    fn find_symbol(
        &mut self,
        language: &str,
        source: &str,
        root: &std::path::Path,
        path: &std::path::Path,
        name: &str,
    ) -> Option<talos_text::symbol_queries::SymbolResult> {
        self.try_find_symbol(language, source, root, path, name)
            .ok()
            .flatten()
    }
    fn try_find_symbol(
        &mut self,
        language: &str,
        source: &str,
        root: &std::path::Path,
        path: &std::path::Path,
        name: &str,
    ) -> Result<Option<talos_text::symbol_queries::SymbolResult>, String> {
        let request = SymbolRequest {
            abi_version: talos_text::wasm_provider::WASM_LANGUAGE_SYMBOL_ABI_VERSION,
            language: language.to_owned(),
            source: source.to_owned(),
            operation: talos_text::wasm_provider::SymbolOperation::FindSymbol {
                name: name.to_owned(),
            },
        };
        self.trace_operation("find_symbol");
        let response = self
            .provider
            .execute_symbol(&self.module, &request)
            .map_err(|e| e.to_string())?;
        // A guest can return a successful null. Never replay the source to
        // infer why it did not supply a definition.
        let mut result: Option<talos_text::symbol_queries::SymbolResult> =
            talos_text::decode_symbol_value(response)?;
        if let Some(symbol) = &mut result {
            let file = path.strip_prefix(root).unwrap_or(path).to_string_lossy();
            if let Some(definition) = &mut symbol.definition {
                definition.file = file.to_string();
            }
            for reference in &mut symbol.references {
                reference.file = file.to_string();
            }
        }
        Ok(result)
    }
    fn find_references(
        &mut self,
        language: &str,
        source: &str,
        path: &std::path::Path,
        name: &str,
    ) -> Result<Vec<talos_text::SourceLocation>, String> {
        let request = SymbolRequest {
            abi_version: talos_text::wasm_provider::WASM_LANGUAGE_SYMBOL_ABI_VERSION,
            language: language.to_owned(),
            source: source.to_owned(),
            operation: talos_text::wasm_provider::SymbolOperation::FindReferences {
                name: name.to_owned(),
            },
        };
        self.trace_operation("find_references");
        self.provider
            .execute_symbol(&self.module, &request)
            .map_err(|e| e.to_string())
            .and_then(|r| talos_text::decode_symbol_value(r).map_err(str::to_owned))
            .map(|mut v: Vec<_>| {
                v.iter_mut().for_each(|l: &mut talos_text::SourceLocation| {
                    l.file = path.to_string_lossy().into_owned();
                });
                v
            })
    }
    fn list_symbols(
        &mut self,
        language: &str,
        source: &str,
        file: &str,
        kind: Option<&str>,
    ) -> Result<Vec<talos_text::SymbolInfo>, String> {
        let request = SymbolRequest {
            abi_version: talos_text::wasm_provider::WASM_LANGUAGE_SYMBOL_ABI_VERSION,
            language: language.to_owned(),
            source: source.to_owned(),
            operation: talos_text::wasm_provider::SymbolOperation::ListSymbols {
                kind: kind.map(str::to_owned),
            },
        };
        self.trace_operation("list_symbols");
        self.provider
            .execute_symbol(&self.module, &request)
            .map_err(|e| e.to_string())
            .and_then(|r| talos_text::decode_symbol_value(r).map_err(str::to_owned))
            .map(|mut symbols: Vec<talos_text::SymbolInfo>| {
                for symbol in &mut symbols {
                    symbol.file = file.to_owned();
                }
                symbols
            })
    }
    fn list_imports(
        &mut self,
        language: &str,
        source: &str,
        path: &std::path::Path,
    ) -> Result<Vec<talos_text::symbol_queries::ImportInfo>, String> {
        let request = SymbolRequest {
            abi_version: talos_text::wasm_provider::WASM_LANGUAGE_SYMBOL_ABI_VERSION,
            language: language.to_owned(),
            source: source.to_owned(),
            operation: talos_text::wasm_provider::SymbolOperation::ListImports,
        };
        self.trace_operation("list_imports");
        self.provider
            .execute_symbol(&self.module, &request)
            .map_err(|e| e.to_string())
            .and_then(|r| talos_text::decode_symbol_value(r).map_err(str::to_owned))
            .map(|mut v: Vec<_>| {
                v.iter_mut()
                    .for_each(|i: &mut talos_text::symbol_queries::ImportInfo| {
                        i.file = path.to_string_lossy().into_owned();
                    });
                v
            })
    }
}

/// Load a declared language provider from an explicitly selected package.
pub fn load_declared_language_provider(
    runtime: Arc<WasmRuntime>,
    package_root: &Path,
    declaration: &LanguageProviderDeclaration,
    limits: WasmProviderLimits,
) -> Result<LoadedLanguageProvider, WasmError> {
    let (provider, module) =
        WasmLanguageProvider::load_from_path(runtime, package_root, &declaration.artifact, limits)?;
    Ok(LoadedLanguageProvider {
        language: declaration.language.clone(),
        provider,
        module,
    })
}

impl WasmLanguageProvider {
    /// Construct with explicit provider limits.
    pub fn new(limits: WasmProviderLimits) -> Self {
        Self { limits }
    }

    /// Validate that a module exposes the complete language-provider boundary
    /// before it is registered or invoked.
    pub fn validate_module(&self, module: &WasmModule) -> Result<(), WasmError> {
        self.validated_abi(module).map(|_| ())
    }

    /// Run the existing bounded admission probe and return the module's actual ABI.
    /// This instantiates the guest and must never run during static discovery.
    pub fn validated_abi(&self, module: &WasmModule) -> Result<u32, WasmError> {
        if module.module.imports().next().is_some() {
            return Err(WasmError::Instantiate(
                "language providers cannot import host functions".into(),
            ));
        }
        let version = probe_language_provider_abi(module, self.limits)?;
        if version == WASM_LANGUAGE_ALLOCATED_ABI_VERSION {
            validate_allocator_export(module)?;
        }
        if !matches!(
            module.module.get_export("memory"),
            Some(wasmtime::ExternType::Memory(_))
        ) {
            return Err(WasmError::Instantiate(
                "language provider must export memory".into(),
            ));
        }
        let Some(wasmtime::ExternType::Func(function)) =
            module.module.get_export(WASM_LANGUAGE_RUN_EXPORT)
        else {
            return Err(WasmError::MissingLanguageProviderExport);
        };
        if function.params().len() != 2
            || !matches!(
                function.params().collect::<Vec<_>>().as_slice(),
                [wasmtime::ValType::I32, wasmtime::ValType::I32]
            )
            || !matches!(
                function.results().collect::<Vec<_>>().as_slice(),
                [wasmtime::ValType::I64]
            )
        {
            return Err(WasmError::MissingLanguageProviderExport);
        }
        Ok(version)
    }

    /// Load and admit an explicitly selected provider artifact from a package root.
    /// The path is confined to the package and no provider is loaded implicitly.
    pub fn load_from_path(
        runtime: Arc<WasmRuntime>,
        package_root: &Path,
        artifact: &str,
        limits: WasmProviderLimits,
    ) -> Result<(Self, WasmModule), WasmError> {
        let path = confined_package_path(package_root, artifact)?;
        let bytes = std::fs::read(&path).map_err(|error| WasmError::Io(error.to_string()))?;
        let module = WasmModule::from_artifact(runtime, &path, &bytes)?;
        let provider = Self::new(limits);
        provider.validate_module(&module)?;
        Ok((provider, module))
    }
    /// Encode a validated request for a guest transport.
    pub fn encode_request(&self, request: &ProviderRequest) -> Result<Vec<u8>, &'static str> {
        encode_request(request, self.limits)
    }
    /// Encode a bounded source-only symbol request.
    pub fn encode_symbol_request(&self, request: &SymbolRequest) -> Result<Vec<u8>, &'static str> {
        encode_symbol_request(request, self.limits)
    }
    /// Decode a bounded symbol response from an admitted guest.
    pub fn decode_symbol_response(&self, payload: &[u8]) -> Result<SymbolResponse, &'static str> {
        decode_symbol_response(payload, self.limits.max_source_bytes)
    }

    /// Decode a provider response into a typed symbol result.
    pub fn decode_symbol_response_as<T: serde::de::DeserializeOwned>(
        &self,
        payload: &[u8],
    ) -> Result<T, WasmError> {
        let response = self
            .decode_symbol_response(payload)
            .map_err(|error| WasmError::Instantiate(error.into()))?;
        talos_text::decode_symbol_value(response)
            .map_err(|error| WasmError::Instantiate(error.into()))
    }
    /// Decode a guest highlight payload, falling back on malformed output.
    pub fn decode_highlight(
        &self,
        payload: &[u8],
        source_len: usize,
    ) -> talos_text::HighlightResult {
        decode_highlight(payload, self.limits.max_source_bytes, source_len)
    }

    /// Execute one bounded language-provider request against a validated module.
    ///
    /// The request uses legacy offset zero or a version-two guest-owned buffer and returns a packed
    /// `(pointer, length)` pair in the upper and lower 32 bits of its `i64` result.
    /// No imports are admitted, and every memory range is checked before access.
    pub fn execute_highlight(
        &self,
        module: &WasmModule,
        request: &ProviderRequest,
    ) -> Result<talos_text::HighlightResult, WasmError> {
        let request_bytes = encode_request(request, self.limits)
            .map_err(|error| WasmError::Instantiate(error.to_owned()))?;
        if request_bytes.len() > i32::MAX as usize {
            return Err(WasmError::Instantiate(
                "language provider request exceeds ABI address space".into(),
            ));
        }
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            self.execute_highlight_inner(module, &request_bytes, &request.source)
        }));
        match result {
            Ok(result) => result,
            Err(_) => Err(WasmError::Trap(
                "host panic during language provider execution".into(),
            )),
        }
    }

    fn execute_highlight_inner(
        &self,
        module: &WasmModule,
        request_bytes: &[u8],
        source: &str,
    ) -> Result<talos_text::HighlightResult, WasmError> {
        let response = self.execute_payload(module, request_bytes)?;
        let highlight = decode_highlight(&response, self.limits.max_source_bytes, source.len());
        if let talos_text::HighlightResult::Spans(spans) = &highlight
            && spans.iter().any(|span| {
                !source.is_char_boundary(span.start) || !source.is_char_boundary(span.end)
            })
        {
            return Ok(talos_text::HighlightResult::PlainText);
        }
        Ok(highlight)
    }

    /// Execute a bounded guest request and return its validated response bytes.
    pub fn execute_payload(
        &self,
        module: &WasmModule,
        request_bytes: &[u8],
    ) -> Result<Vec<u8>, WasmError> {
        self.execute_guarded(module, request_bytes, None)
            .map_err(WasmRequestError::into_wasm)
    }

    /// Execute one encoded language request with cooperative cancellation.
    ///
    /// A cancelled token prevents dispatch. During guest execution only this
    /// invocation checks the supplied token. An expired execution deadline
    /// takes precedence when both conditions are observed at the same check.
    /// A finished guest failure is never replaced by a later cancellation.
    /// This synchronous call joins its deadline worker before returning.
    pub fn execute_payload_with_cancellation(
        &self,
        module: &WasmModule,
        request_bytes: &[u8],
        token: &CancellationToken,
    ) -> Result<Vec<u8>, WasmRequestError> {
        self.execute_guarded(module, request_bytes, Some(token))
    }

    fn execute_guarded(
        &self,
        module: &WasmModule,
        request_bytes: &[u8],
        cancellation: Option<&CancellationToken>,
    ) -> Result<Vec<u8>, WasmRequestError> {
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            self.execute_payload_inner(module, request_bytes, cancellation)
        }))
        .unwrap_or_else(|_| {
            Err(WasmError::Trap("host panic during language execution".into()).into())
        })
    }

    fn execute_payload_inner(
        &self,
        module: &WasmModule,
        request_bytes: &[u8],
        cancellation: Option<&CancellationToken>,
    ) -> Result<Vec<u8>, WasmRequestError> {
        if cancellation.is_some_and(CancellationToken::is_cancelled) {
            return Err(WasmRequestError::Cancelled);
        }
        // JSON escaping can expand a source byte sixfold. Bound the entire encoded envelope
        // (including language and query names), independently from the source-only limit.
        let encoded_limit = self
            .limits
            .max_source_bytes
            .saturating_mul(6)
            .saturating_add(4096);
        if request_bytes.len() > encoded_limit || request_bytes.len() > i32::MAX as usize {
            return Err(
                WasmError::Instantiate("encoded provider request exceeds limit".into()).into(),
            );
        }
        if module.module.imports().next().is_some() {
            return Err(WasmError::Instantiate(
                "language providers cannot import host functions".into(),
            )
            .into());
        }
        let Some(wasmtime::ExternType::Func(function)) =
            module.module.get_export(WASM_LANGUAGE_RUN_EXPORT)
        else {
            return Err(WasmError::MissingLanguageProviderExport.into());
        };
        if function.params().len() != 2
            || !matches!(
                function.params().collect::<Vec<_>>().as_slice(),
                [wasmtime::ValType::I32, wasmtime::ValType::I32]
            )
            || !matches!(
                function.results().collect::<Vec<_>>().as_slice(),
                [wasmtime::ValType::I64]
            )
        {
            return Err(WasmError::MissingLanguageProviderExport.into());
        }

        let mut invocation =
            Invocation::new(module, self.limits.fuel, self.limits.timeout, cancellation)?;
        let memory = invocation
            .instance
            .get_memory(&mut invocation.store, "memory")
            .ok_or_else(|| WasmError::Instantiate("language provider must export memory".into()))?;
        let version = invocation.version()?;
        let request_offset = if version == WASM_LANGUAGE_ALLOCATED_ABI_VERSION {
            validate_allocator_export(module)?;
            let allocate = invocation
                .instance
                .get_typed_func::<i32, i32>(&mut invocation.store, WASM_LANGUAGE_ALLOC_EXPORT)
                .map_err(|_| WasmError::MissingLanguageProviderExport)?;
            invocation.check_limits()?;
            let offset = allocate
                .call(&mut invocation.store, request_bytes.len() as i32)
                .map_err(|error| WasmRequestError::from_guest(error, self.limits.timeout))?
                as u32;
            if offset == 0 {
                return Err(
                    WasmError::Instantiate("provider allocator returned null".into()).into(),
                );
            }
            offset
        } else {
            0
        };
        invocation.check_limits()?;
        let request_range = validate_memory_range(
            request_offset,
            request_bytes.len() as u32,
            memory.data_size(&invocation.store),
        )
        .map_err(|error| WasmError::Instantiate(error.into()))?;
        memory.data_mut(&mut invocation.store)[request_range].copy_from_slice(request_bytes);
        invocation.check_limits()?;
        let run = invocation
            .instance
            .get_typed_func::<(i32, i32), i64>(&mut invocation.store, WASM_LANGUAGE_RUN_EXPORT)
            .map_err(|_| WasmError::MissingLanguageProviderExport)?;
        let packed = run
            .call(
                &mut invocation.store,
                (request_offset as i32, request_bytes.len() as i32),
            )
            .map_err(|error| WasmRequestError::from_guest(error, self.limits.timeout))?;
        invocation.check_limits()?;

        let response_offset = (packed as u64 >> 32) as u32;
        let response_len = packed as u32;
        if response_len as usize > self.limits.max_source_bytes {
            return Err(WasmError::Instantiate("provider response exceeds limit".into()).into());
        }
        let response_range = validate_memory_range(
            response_offset,
            response_len,
            memory.data_size(&invocation.store),
        )
        .map_err(|error| WasmError::Instantiate(error.into()))?;
        let response = memory.data(&invocation.store)[response_range].to_vec();
        tracing::debug!(
            fuel_used = self
                .limits
                .fuel
                .saturating_sub(invocation.store.get_fuel().unwrap_or(0)),
            request_bytes = request_bytes.len(),
            response_bytes = response.len(),
            "language provider invocation completed"
        );
        invocation.check_limits()?;
        Ok(response)
    }

    /// Execute a bounded symbol request through the shared guest transport.
    pub fn execute_symbol(
        &self,
        module: &WasmModule,
        request: &SymbolRequest,
    ) -> Result<SymbolResponse, WasmError> {
        let bytes = self
            .encode_symbol_request(request)
            .map_err(|error| WasmError::Instantiate(error.into()))?;
        let payload = self.execute_payload(module, &bytes)?;
        self.decode_symbol_response(&payload)
            .map_err(|error| WasmError::Instantiate(error.into()))
    }
}

fn classify_execution_error(error: wasmtime::Error, timeout: Duration) -> WasmError {
    let message = format!("{error:#}");
    if message.contains("epoch")
        || message.contains("interrupt")
        || message.contains("deadline exceeded")
    {
        WasmError::Timeout {
            timeout_ms: timeout.as_millis() as u64,
        }
    } else if message.contains("fuel") {
        WasmError::Trap("plugin fuel exhausted".into())
    } else {
        WasmError::Trap(message)
    }
}

impl WasmRuntime {
    pub fn new(fuel: u64, timeout_ms: u64) -> Result<Self, WasmError> {
        let mut config = wasmtime::Config::new();
        config.consume_fuel(true);
        config.epoch_interruption(true);
        let engine = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            wasmtime::Engine::new(&config)
        }))
        .map_err(|_| WasmError::Compile("host panic during engine initialization".into()))?
        .map_err(|e| WasmError::Compile(e.to_string()))?;
        Ok(Self {
            engine: Arc::new(engine),
            fuel,
            timeout: Duration::from_millis(timeout_ms),
        })
    }

    pub fn engine(&self) -> &wasmtime::Engine {
        &self.engine
    }
}

pub struct WasmModule {
    module: wasmtime::Module,
    runtime: Arc<WasmRuntime>,
}

impl WasmModule {
    /// Compile already-read artifact bytes using the host's declared path format.
    pub fn from_artifact(
        runtime: Arc<WasmRuntime>,
        path: &Path,
        bytes: &[u8],
    ) -> Result<Self, WasmError> {
        if path.extension().is_some_and(|extension| extension == "wat") {
            let text = std::str::from_utf8(bytes)
                .map_err(|error| WasmError::Compile(error.to_string()))?;
            Self::from_wat(runtime, text)
        } else {
            Self::from_bytes(runtime, bytes)
        }
    }

    pub fn from_wat(runtime: Arc<WasmRuntime>, wat: &str) -> Result<Self, WasmError> {
        let module = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            wasmtime::Module::new(&runtime.engine, wat)
        }))
        .map_err(|_| WasmError::Compile("host panic during module compilation".into()))?
        .map_err(|e| WasmError::Compile(e.to_string()))?;
        Ok(Self { module, runtime })
    }

    pub fn from_bytes(runtime: Arc<WasmRuntime>, bytes: &[u8]) -> Result<Self, WasmError> {
        let module = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            wasmtime::Module::from_binary(&runtime.engine, bytes)
        }))
        .map_err(|_| WasmError::Compile("host panic during module compilation".into()))?
        .map_err(|e| WasmError::Compile(e.to_string()))?;
        Ok(Self { module, runtime })
    }

    pub fn execute(&self) -> Result<i32, WasmError> {
        let result =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.execute_inner()));
        match result {
            Ok(inner) => inner,
            Err(_) => Err(WasmError::Trap("host panic during execution".into())),
        }
    }

    fn execute_inner(&self) -> Result<i32, WasmError> {
        // Tools can share an engine with language providers. Use the same per-store deadline
        // custody so another provider's epoch tick cannot cancel an unrelated tool invocation.
        let mut invocation = Invocation::new(self, self.runtime.fuel, self.runtime.timeout, None)
            .map_err(WasmRequestError::into_wasm)?;
        let func = invocation
            .instance
            .get_typed_func::<(), i32>(&mut invocation.store, "run")
            .map_err(|_| WasmError::MissingExport)?;
        let value = func.call(&mut invocation.store, ()).map_err(|error| {
            // Preserve the existing public generic-tool fuel error category.
            if error.downcast_ref::<wasmtime::Trap>() == Some(&wasmtime::Trap::OutOfFuel) {
                WasmError::Timeout {
                    timeout_ms: self.runtime.timeout.as_millis() as u64,
                }
            } else {
                classify_execution_error(error, self.runtime.timeout)
            }
        })?;
        invocation
            .check_limits()
            .map_err(WasmRequestError::into_wasm)?;
        Ok(value)
    }
}

/// Read-only `AgentTool` adapter for one explicitly loaded local WASM plugin tool.
///
/// This adapter is intentionally narrow: it loads a handler from a package-confined path, exposes
/// no host calls, reports plugin provenance, and stays out of runtime-default model presentation.
pub struct WasmPluginTool {
    name: String,
    description: String,
    module: WasmModule,
    provenance: ToolProvenance,
    package_root: String,
}

impl WasmPluginTool {
    /// Validate the no-import, `run: () -> i32` binding without instantiation.
    /// A guest start function is not executed by this check.
    pub fn validate_binding(&self) -> Result<(), WasmError> {
        if self.module.module.imports().next().is_some() {
            return Err(WasmError::Instantiate(
                "plugin imports are not permitted".into(),
            ));
        }
        let Some(wasmtime::ExternType::Func(function)) = self.module.module.get_export("run")
        else {
            return Err(WasmError::MissingExport);
        };
        let results: Vec<_> = function.results().collect();
        if function.params().len() != 0 || !matches!(results.as_slice(), [wasmtime::ValType::I32]) {
            return Err(WasmError::MissingExport);
        }
        Ok(())
    }

    /// Builds a read-only plugin tool from one validated manifest tool entry.
    pub fn from_manifest_tool(
        runtime: Arc<WasmRuntime>,
        package_root: &Path,
        manifest: &PluginManifest,
        tool: &PluginTool,
    ) -> Result<Self, WasmError> {
        let _plugin_artifact = confined_package_path(package_root, &manifest.plugin.artifact)?;
        let handler = confined_package_path(package_root, &tool.handler)?;
        let bytes = std::fs::read(&handler).map_err(|e| WasmError::Io(e.to_string()))?;
        let module = if handler
            .extension()
            .is_some_and(|extension| extension == "wat")
        {
            let text = std::str::from_utf8(&bytes)
                .map_err(|error| WasmError::Compile(error.to_string()))?;
            WasmModule::from_wat(runtime, text)?
        } else {
            WasmModule::from_bytes(runtime, &bytes)?
        };
        let name = plugin_tool_name(&manifest.plugin.name, &tool.name);
        Ok(Self {
            description: format!(
                "Run read-only WASM plugin tool '{}' from plugin '{}'",
                tool.name, manifest.plugin.name
            ),
            name,
            module,
            provenance: ToolProvenance::Plugin {
                name: manifest.plugin.name.clone(),
                version: manifest.plugin.version.clone(),
                carrier: manifest.plugin.carrier.clone(),
            },
            package_root: package_root.display().to_string(),
        })
    }
}

/// Validate the language-provider version in a resource-bounded, isolated invocation.
/// This executes guest start/version code; discovery must not call it implicitly.
pub fn validate_language_provider_abi(module: &WasmModule) -> Result<(), WasmError> {
    let defaults = WasmProviderLimits::default();
    probe_language_provider_abi(
        module,
        WasmProviderLimits {
            fuel: module.runtime.fuel.min(defaults.fuel),
            timeout: module.runtime.timeout.min(defaults.timeout),
            ..defaults
        },
    )
    .map(|_| ())
}

fn probe_language_provider_abi(
    module: &WasmModule,
    limits: WasmProviderLimits,
) -> Result<u32, WasmError> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut invocation = Invocation::new(module, limits.fuel, limits.timeout, None)
            .map_err(WasmRequestError::into_wasm)?;
        let version = invocation.version().map_err(WasmRequestError::into_wasm)?;
        if version == WASM_LANGUAGE_ALLOCATED_ABI_VERSION {
            validate_allocator_export(module)?;
        }
        Ok(version)
    }))
    .unwrap_or_else(|_| {
        Err(WasmError::Trap(
            "host panic during language admission".into(),
        ))
    })
}

fn validate_allocator_export(module: &WasmModule) -> Result<(), WasmError> {
    let Some(wasmtime::ExternType::Func(function)) =
        module.module.get_export(WASM_LANGUAGE_ALLOC_EXPORT)
    else {
        return Err(WasmError::MissingLanguageProviderExport);
    };
    if !matches!(
        function.params().collect::<Vec<_>>().as_slice(),
        [wasmtime::ValType::I32]
    ) || !matches!(
        function.results().collect::<Vec<_>>().as_slice(),
        [wasmtime::ValType::I32]
    ) {
        return Err(WasmError::MissingLanguageProviderExport);
    }
    Ok(())
}

#[async_trait]
impl AgentTool for WasmPluginTool {
    fn name(&self) -> &str {
        &self.name
    }

    fn description(&self) -> &str {
        &self.description
    }

    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {},
            "additionalProperties": false
        })
    }

    async fn execute(&self, _input: Value) -> ToolResult {
        match self.module.execute() {
            Ok(value) => {
                let output = format!("plugin tool '{}' returned {value}", self.name);
                ToolResult::success(bound_plugin_output(&output))
            }
            Err(e) => ToolResult::error(bound_plugin_output(&e.to_string())),
        }
    }

    fn is_read_only(&self) -> bool {
        true
    }

    fn family(&self) -> ToolFamily {
        ToolFamily::Plugin
    }

    fn permission_profile(&self, _input: &Value) -> Vec<ToolPermissionFacet> {
        vec![
            ToolPermissionFacet::with_resource(
                ToolNature::Read,
                self.package_root.clone(),
                ToolResourceKind::Path,
            )
            .with_description("read-only local plugin package"),
        ]
    }

    fn provenance(&self) -> ToolProvenance {
        self.provenance.clone()
    }
}

/// Registers all read-only WASM tools declared by a local explicit plugin manifest.
///
/// Tool names are namespaced as `{plugin}.{tool}`. Existing registry entries with the same name
/// are rejected before any new tool is registered.
pub fn register_read_only_wasm_tools(
    registry: &mut ToolRegistry,
    runtime: Arc<WasmRuntime>,
    package_root: &Path,
    manifest: &PluginManifest,
) -> Result<usize, WasmError> {
    let (tools, _) = build_read_only_wasm_tools(runtime, package_root, manifest)?;
    let mut registered = 0;
    for plugin_tool in tools {
        let name = plugin_tool.name().to_string();
        if registry.get(&name).is_some() {
            return Err(WasmError::ToolCollision(name));
        }
        registry.register(plugin_tool);
        registered += 1;
    }
    Ok(registered)
}

/// Builds the tools and typed package state for one validated local manifest.
///
/// The returned tools are not registered automatically, allowing a host to
/// wrap them in its normal permission adapter before exposure.
pub fn build_read_only_wasm_tools(
    runtime: Arc<WasmRuntime>,
    package_root: &Path,
    manifest: &PluginManifest,
) -> Result<(Vec<Arc<dyn AgentTool>>, LoadedPluginPackage), WasmError> {
    let mut tools: Vec<Arc<dyn AgentTool>> = Vec::with_capacity(manifest.tools.len());
    let mut capabilities = Vec::with_capacity(manifest.tools.len());
    for tool in &manifest.tools {
        let plugin_tool =
            WasmPluginTool::from_manifest_tool(runtime.clone(), package_root, manifest, tool)?;
        capabilities.push(plugin_tool.name().to_string());
        tools.push(Arc::new(plugin_tool));
    }
    Ok((
        tools,
        LoadedPluginPackage {
            name: manifest.plugin.name.clone(),
            version: manifest.plugin.version.clone(),
            carrier: manifest.plugin.carrier.clone(),
            capabilities,
        },
    ))
}

/// Loads the conventional manifest from an explicitly selected local package
/// directory and builds its read-only WASM tools.
///
/// This legacy entrypoint has no capability registry or stop controller. Packages
/// declaring `capability_provider` must use [`crate::lifecycle::PluginLifecycle`]
/// instead; declarations are never silently ignored.
pub fn load_read_only_wasm_package(
    runtime: Arc<WasmRuntime>,
    package_root: &Path,
) -> Result<(Vec<Arc<dyn AgentTool>>, LoadedPluginPackage), WasmError> {
    let manifest_path = package_root.join(PLUGIN_MANIFEST_FILE);
    let text = std::fs::read_to_string(&manifest_path)
        .map_err(|error| WasmError::Io(error.to_string()))?;
    let envelope: toml::Value =
        toml::from_str(&text).map_err(|error| WasmError::Manifest(error.to_string()))?;
    if envelope.get("capability_provider").is_some() {
        return Err(WasmError::Manifest(
            "capability_provider requires PluginLifecycle with a shared CapabilityRegistry".into(),
        ));
    }
    let manifest = parse_manifest(&text).map_err(|error| WasmError::Manifest(error.to_string()))?;
    build_read_only_wasm_tools(runtime, package_root, &manifest)
}

fn plugin_tool_name(plugin_name: &str, tool_name: &str) -> String {
    format!("{plugin_name}.{tool_name}")
}

fn confined_package_path(package_root: &Path, relative: &str) -> Result<PathBuf, WasmError> {
    let path = Path::new(relative);
    if path.is_absolute() {
        return Err(WasmError::PathEscape(relative.to_string()));
    }
    for component in path.components() {
        match component {
            Component::Normal(_) | Component::CurDir => {}
            _ => return Err(WasmError::PathEscape(relative.to_string())),
        }
    }
    let candidate = package_root.join(path);
    if candidate.exists() {
        let root = package_root
            .canonicalize()
            .map_err(|e| WasmError::Io(e.to_string()))?;
        let real = candidate
            .canonicalize()
            .map_err(|e| WasmError::Io(e.to_string()))?;
        if !real.starts_with(root) {
            return Err(WasmError::PathEscape(relative.to_string()));
        }
    }
    Ok(candidate)
}

fn bound_plugin_output(output: &str) -> String {
    if output.len() <= MAX_PLUGIN_TOOL_OUTPUT {
        return output.to_string();
    }
    const MARKER: &str = "...[truncated]";
    let mut end = MAX_PLUGIN_TOOL_OUTPUT.saturating_sub(MARKER.len());
    while !output.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}{}", &output[..end], MARKER)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::parse_manifest;
    use serde_json::json;
    use std::fs;
    use std::time::Instant;

    const FUEL: u64 = 100_000;
    const TIMEOUT_MS: u64 = 3_000;

    fn runtime() -> Arc<WasmRuntime> {
        Arc::new(WasmRuntime::new(FUEL, TIMEOUT_MS).expect("runtime"))
    }

    #[test]
    fn language_provider_abi_probe_accepts_version_one() {
        let module = WasmModule::from_wat(
            runtime(),
            r#"(module (func (export "talos_language_abi_version") (result i32) i32.const 1))"#,
        )
        .expect("compile");
        assert!(validate_language_provider_abi(&module).is_ok());
    }

    #[test]
    fn language_provider_admission_accepts_complete_boundary() {
        let module = WasmModule::from_wat(
            runtime(),
            r#"(module
                (memory (export "memory") 1)
                (func (export "talos_language_abi_version") (result i32) i32.const 1)
                (func (export "talos_language_run") (param i32 i32) (result i64)
                    i64.const 0))"#,
        )
        .expect("compile");
        assert!(
            WasmLanguageProvider::new(WasmProviderLimits::default())
                .validate_module(&module)
                .is_ok()
        );
    }

    #[test]
    fn language_provider_admission_rejects_host_imports() {
        let module = WasmModule::from_wat(
            runtime(),
            r#"(module
                (import "host" "clock" (func))
                (memory (export "memory") 1)
                (func (export "talos_language_abi_version") (result i32) i32.const 1)
                (func (export "talos_language_run") (param i32 i32) (result i64)
                    i64.const 0))"#,
        )
        .expect("compile");
        let error = WasmLanguageProvider::new(WasmProviderLimits::default())
            .validate_module(&module)
            .expect_err("host imports must be rejected");
        assert!(error.to_string().contains("cannot import host functions"));
    }

    #[test]
    fn declared_language_provider_loader_confines_artifact_path() {
        let declaration = crate::manifest::LanguageProviderDeclaration {
            language: "rust".into(),
            artifact: "../escape.wasm".into(),
        };
        let result = load_declared_language_provider(
            runtime(),
            Path::new("/tmp/provider-package"),
            &declaration,
            WasmProviderLimits::default(),
        );
        assert!(matches!(result, Err(WasmError::PathEscape(_))));
    }

    #[test]
    fn symbol_response_decode_rejects_malformed_payload() {
        let provider = WasmLanguageProvider::new(WasmProviderLimits::default());
        let result = provider.decode_symbol_response(b"not-json");
        assert_eq!(result, Err("symbol response decode failed"));
    }

    #[test]
    fn language_provider_abi_probe_rejects_incompatible_version() {
        let module = WasmModule::from_wat(
            runtime(),
            r#"(module (func (export "talos_language_abi_version") (result i32) i32.const 99))"#,
        )
        .expect("compile");
        assert!(validate_language_provider_abi(&module).is_err());
    }

    #[test]
    fn language_provider_requires_memory_and_run_export() {
        let module = WasmModule::from_wat(
            runtime(),
            r#"(module
                (func (export "talos_language_run") (param i32 i32) (result i64)
                    i64.const 0))"#,
        )
        .expect("compile");
        let provider = WasmLanguageProvider::new(WasmProviderLimits::default());
        let request = ProviderRequest {
            language: "rust".into(),
            source: "fn main() {}".into(),
        };
        let error = provider
            .execute_highlight(&module, &request)
            .expect_err("missing guest memory must fail closed");
        assert!(error.to_string().contains("must export memory"));
    }

    #[test]
    fn language_provider_rejects_out_of_bounds_response_range() {
        let module = WasmModule::from_wat(
            runtime(),
            r#"(module
                (memory (export "memory") 1)
                (func (export "talos_language_abi_version") (result i32) i32.const 1)
                (func (export "talos_language_run") (param i32 i32) (result i64)
                    ;; Offset 65536 is one byte past the one-page memory.
                    i64.const 281474976710657))"#,
        )
        .expect("compile");
        let provider = WasmLanguageProvider::new(WasmProviderLimits::default());
        let request = ProviderRequest {
            language: "rust".into(),
            source: "x".into(),
        };
        let error = provider
            .execute_highlight(&module, &request)
            .expect_err("out-of-bounds response must fail closed");
        assert!(error.to_string().contains("out of bounds"));
    }

    #[test]
    fn language_provider_rejects_wrong_run_signature() {
        let module = WasmModule::from_wat(
            runtime(),
            r#"(module
                (memory (export "memory") 1)
                (func (export "talos_language_run") (param i32) (result i64)
                    i64.const 0))"#,
        )
        .expect("compile");
        let provider = WasmLanguageProvider::new(WasmProviderLimits::default());
        let request = ProviderRequest {
            language: "rust".into(),
            source: "x".into(),
        };
        assert!(matches!(
            provider.execute_highlight(&module, &request),
            Err(WasmError::MissingLanguageProviderExport)
        ));
    }

    #[test]
    fn language_provider_decodes_guest_highlight_spans() {
        let payload = r#"{"Spans":[[0,2,"keyword"]]}"#;
        let offset = 64u32;
        let packed = ((offset as u64) << 32) | payload.len() as u64;
        let wat_payload = payload.replace('"', r#"\22"#);
        let module = WasmModule::from_wat(
            runtime(),
            &format!(
                r#"(module (memory (export "memory") 1)
                    (func (export "talos_language_abi_version") (result i32) i32.const 1)
                    (data (i32.const {offset}) "{wat_payload}")
                    (func (export "talos_language_run") (param i32 i32) (result i64)
                        i64.const {packed}))"#,
            ),
        )
        .expect("compile");
        let provider = WasmLanguageProvider::new(WasmProviderLimits::default());
        let request = ProviderRequest {
            language: "rust".into(),
            source: "fn".into(),
        };
        assert!(matches!(
            provider.execute_highlight(&module, &request),
            Ok(talos_text::HighlightResult::Spans(ref spans))
                if spans.len() == 1 && spans[0].start == 0 && spans[0].end == 2
        ));
    }

    #[test]
    fn language_provider_executes_with_bounded_memory_transport() {
        let module = WasmModule::from_wat(
            runtime(),
            r#"(module
                (memory (export "memory") 1)
                (func (export "talos_language_abi_version") (result i32) i32.const 1)
                (func (export "talos_language_run") (param i32 i32) (result i64)
                    ;; A zero-length response is intentionally decoded as safe plain text.
                    i64.const 0))"#,
        )
        .expect("compile");
        let provider = WasmLanguageProvider::new(WasmProviderLimits::default());
        let request = ProviderRequest {
            language: "rust".into(),
            source: "fn main() {}".into(),
        };
        assert!(matches!(
            provider.execute_highlight(&module, &request),
            Ok(talos_text::HighlightResult::PlainText)
        ));
    }

    #[test]
    fn language_provider_decodes_non_empty_guest_response() {
        let module = WasmModule::from_wat(
            runtime(),
            r#"(module
                (memory (export "memory") 1)
                (func (export "talos_language_abi_version") (result i32) i32.const 1)
                (data (i32.const 64) "PlainText")
                (func (export "talos_language_run") (param i32 i32) (result i64)
                    i64.const 274877906953))"#,
        )
        .expect("compile");
        let provider = WasmLanguageProvider::new(WasmProviderLimits::default());
        let request = ProviderRequest {
            language: "rust".into(),
            source: "fn main() {}".into(),
        };
        assert!(matches!(
            provider.execute_highlight(&module, &request),
            Ok(talos_text::HighlightResult::PlainText)
        ));
    }

    #[test]
    fn typed_symbol_response_decodes_source_location() {
        let provider = WasmLanguageProvider::new(WasmProviderLimits::default());
        let payload = serde_json::to_vec(&SymbolResponse::Result(serde_json::json!([
            {"file":"src/lib.rs","line":3,"column":1}
        ])))
        .expect("encode");
        let locations: Vec<talos_text::SourceLocation> = provider
            .decode_symbol_response_as(&payload)
            .expect("typed response");
        assert_eq!(locations[0].file, "src/lib.rs");
    }

    #[tokio::test]
    async fn checked_in_package_loads_with_typed_capabilities_and_executes_offline() {
        let package =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/read-only-demo");
        let (tools, loaded) =
            load_read_only_wasm_package(runtime(), &package).expect("fixture loads");

        assert_eq!(loaded.name, "read-only-demo");
        assert_eq!(loaded.version, "0.1.0");
        assert_eq!(loaded.carrier, "wasm");
        assert_eq!(loaded.capabilities, vec!["read-only-demo.answer"]);
        assert_eq!(tools.len(), 1);
        let result = tools[0].execute(json!({})).await;
        assert!(!result.is_error, "{}", result.content);
        assert!(result.content.contains("returned 7"));
        assert!(matches!(
            tools[0].provenance(),
            ToolProvenance::Plugin { ref name, .. } if name == "read-only-demo"
        ));
    }

    fn wasm_i32_const(value: u8) -> Vec<u8> {
        vec![
            0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, 0x01, 0x05, 0x01, 0x60, 0x00, 0x01,
            0x7f, 0x03, 0x02, 0x01, 0x00, 0x07, 0x07, 0x01, 0x03, b'r', b'u', b'n', 0x00, 0x00,
            0x0a, 0x06, 0x01, 0x04, 0x00, 0x41, value, 0x0b,
        ]
    }

    fn temp_package() -> PathBuf {
        let mut path = std::env::temp_dir();
        path.push(format!(
            "talos-plugin-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("time")
                .as_nanos()
        ));
        fs::create_dir_all(&path).expect("temp package");
        path
    }

    fn manifest_with_handler(handler: &str) -> PluginManifest {
        parse_manifest(&format!(
            r#"
[plugin]
name = "demo"
version = "0.1.0"
carrier = "wasm"
artifact = "plugin.wasm"

[[tools]]
name = "answer"
handler = "{handler}"
"#
        ))
        .expect("manifest")
    }

    #[test]
    fn success_fixture() {
        let wat = r#"
            (module
              (func (export "run") (result i32)
                i32.const 42))
        "#;
        let module = WasmModule::from_wat(runtime(), wat).expect("compile");
        assert_eq!(module.execute().expect("operation should succeed"), 42);
    }

    #[test]
    fn success_fixture_does_not_wait_for_timeout() {
        let wat = r#"
            (module
              (func (export "run") (result i32)
                i32.const 7))
        "#;
        let slow_timeout_runtime = Arc::new(WasmRuntime::new(FUEL, 1_000).expect("runtime"));
        let module = WasmModule::from_wat(slow_timeout_runtime, wat).expect("compile");
        let started = Instant::now();

        assert_eq!(module.execute().expect("operation should succeed"), 7);
        assert!(
            started.elapsed() < Duration::from_millis(500),
            "successful WASM execution should not wait for the timeout watchdog"
        );
    }

    #[test]
    fn invalid_module_rejected() {
        let result = WasmModule::from_bytes(runtime(), b"not a wasm module");
        assert!(result.is_err());
        assert!(matches!(result, Err(WasmError::Compile(_))));
    }

    #[test]
    fn trap_handled_gracefully() {
        let wat = r#"
            (module
              (func (export "run") (result i32)
                unreachable))
        "#;
        let module = WasmModule::from_wat(runtime(), wat).expect("compile");
        let result = module.execute();
        assert!(matches!(result, Err(WasmError::Trap(_))));
    }

    #[test]
    fn fuel_exhaustion_handled() {
        let wat = r#"
            (module
              (func (export "run") (result i32)
                (loop $forever
                  (br $forever))
                (i32.const 0)))
        "#;
        let low_fuel_runtime = Arc::new(WasmRuntime::new(100, TIMEOUT_MS).expect("runtime"));
        let module = WasmModule::from_wat(low_fuel_runtime, wat).expect("compile");
        let result = module.execute();
        assert!(result.is_err());
    }

    #[test]
    fn timeout_handled() {
        let wat = r#"
            (module
              (func (export "run") (result i32)
                (loop $forever
                  (br $forever))
                (i32.const 0)))
        "#;
        let fast_timeout_runtime = Arc::new(WasmRuntime::new(1_000_000_000, 200).expect("runtime"));
        let module = WasmModule::from_wat(fast_timeout_runtime, wat).expect("compile");
        let result = module.execute();
        assert!(result.is_err());
    }

    #[test]
    fn memory_access_bounds_enforced() {
        let wat = r#"
            (module
              (memory (export "memory") 1)
              (func (export "run") (result i32)
                (i32.load (i32.const 0xFFFFFF00))))
        "#;
        let module = WasmModule::from_wat(runtime(), wat).expect("compile");
        let result = module.execute();
        assert!(matches!(result, Err(WasmError::Trap(_))));
    }

    #[test]
    fn missing_export_rejected() {
        let wat = r#"
            (module
              (func (export "other") (result i32)
                i32.const 0))
        "#;
        let module = WasmModule::from_wat(runtime(), wat).expect("compile");
        let result = module.execute();
        assert!(matches!(result, Err(WasmError::MissingExport)));
    }

    #[test]
    fn no_host_imports_available() {
        let wat = r#"
            (module
              (import "env" "read_file" (func $read_file (param i32) (result i32)))
              (func (export "run") (result i32)
                (call $read_file (i32.const 0))))
        "#;
        let result = WasmModule::from_wat(runtime(), wat);
        assert!(result.is_err() || result.expect("operation should succeed").execute().is_err());
    }

    #[tokio::test]
    async fn register_valid_local_package_registers_read_only_plugin_tool() {
        let package = temp_package();
        fs::write(package.join("plugin.wasm"), wasm_i32_const(7)).expect("artifact");
        fs::write(package.join("tool.wasm"), wasm_i32_const(42)).expect("handler");
        let manifest = manifest_with_handler("tool.wasm");
        let mut registry = ToolRegistry::new();

        let count = register_read_only_wasm_tools(&mut registry, runtime(), &package, &manifest)
            .expect("operation should succeed");

        assert_eq!(count, 1);
        let tool = registry.get("demo.answer").expect("tool registered");
        assert!(tool.is_read_only());
        assert_eq!(tool.family(), ToolFamily::Plugin);
        assert_eq!(
            tool.provenance(),
            ToolProvenance::Plugin {
                name: "demo".to_string(),
                version: "0.1.0".to_string(),
                carrier: "wasm".to_string(),
            }
        );
        let profile = tool.permission_profile(&json!({}));
        assert_eq!(profile[0].nature, ToolNature::Read);

        let result = tool.execute(json!({})).await;
        assert!(!result.is_error);
        assert!(result.content.contains("returned 42"));
    }

    #[test]
    fn absolute_handler_path_is_rejected_before_loading() {
        let package = temp_package();
        fs::write(package.join("plugin.wasm"), wasm_i32_const(7)).expect("artifact");
        let manifest = manifest_with_handler("/tmp/tool.wasm");

        let result =
            WasmPluginTool::from_manifest_tool(runtime(), &package, &manifest, &manifest.tools[0]);

        assert!(matches!(result, Err(WasmError::PathEscape(_))));
    }

    #[test]
    fn parent_dir_handler_path_is_rejected_before_loading() {
        let package = temp_package();
        fs::write(package.join("plugin.wasm"), wasm_i32_const(7)).expect("artifact");
        let manifest = manifest_with_handler("../tool.wasm");

        let result =
            WasmPluginTool::from_manifest_tool(runtime(), &package, &manifest, &manifest.tools[0]);

        assert!(matches!(result, Err(WasmError::PathEscape(_))));
    }

    #[test]
    fn tool_name_collision_is_rejected() {
        let package = temp_package();
        fs::write(package.join("plugin.wasm"), wasm_i32_const(7)).expect("artifact");
        fs::write(package.join("tool.wasm"), wasm_i32_const(42)).expect("handler");
        let manifest = manifest_with_handler("tool.wasm");
        let mut registry = ToolRegistry::new();
        register_read_only_wasm_tools(&mut registry, runtime(), &package, &manifest)
            .expect("operation should succeed");

        let result = register_read_only_wasm_tools(&mut registry, runtime(), &package, &manifest);

        assert!(matches!(result, Err(WasmError::ToolCollision(name)) if name == "demo.answer"));
    }

    #[test]
    fn plugin_output_is_bounded_on_utf8_boundary() {
        let output = "a".repeat(MAX_PLUGIN_TOOL_OUTPUT + 10);

        let bounded = bound_plugin_output(&output);

        assert!(bounded.len() <= MAX_PLUGIN_TOOL_OUTPUT);
        assert!(bounded.ends_with("...[truncated]"));
    }

    #[test]
    fn runtime_default_does_not_present_registered_plugin_tool() {
        let package = temp_package();
        fs::write(package.join("plugin.wasm"), wasm_i32_const(7)).expect("artifact");
        fs::write(package.join("tool.wasm"), wasm_i32_const(42)).expect("handler");
        let manifest = manifest_with_handler("tool.wasm");
        let mut registry = ToolRegistry::new();
        register_read_only_wasm_tools(&mut registry, runtime(), &package, &manifest)
            .expect("operation should succeed");
        let tool = registry.get("demo.answer").expect("tool registered");

        assert!(!talos_core::tool::ToolPresentationPolicy::runtime_default().allows_tool(tool));
        assert!(
            talos_core::tool::ToolPresentationPolicy::with_tool("demo.answer").allows_tool(tool)
        );
    }
}
