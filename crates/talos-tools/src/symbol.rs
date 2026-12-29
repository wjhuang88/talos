//! AST-aware symbol query engine using arborium/tree-sitter.
//!
//! Provides structural code exploration at AST precision — find symbols,
//! locate references, list functions/classes, and extract imports.

use std::collections::BTreeMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use async_trait::async_trait;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use talos_core::tool::{AgentTool, ToolFamily, ToolResult};
use talos_core::tool_parameters;

use talos_text::symbol_queries::{ImportInfo, SymbolResult};

const MAX_DEPTH: usize = 64;
const MAX_FILES: usize = 10_000;
const MAX_FILE_BYTES: usize = 2 * 1024 * 1024;
const MAX_TOTAL_BYTES: usize = 50 * 1024 * 1024;

#[derive(Debug, Serialize)]
struct TraversalNotice {
    talos_notice: &'static str,
    reasons: Vec<&'static str>,
    counts: TraversalNoticeCounts,
    admitted_files: usize,
    admitted_bytes: usize,
    /// Failures after file admission. Keys come only from extension detection.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    provider_omissions: BTreeMap<&'static str, usize>,
}

#[derive(Debug, Serialize)]
struct TraversalNoticeCounts {
    symlink_skipped: usize,
    oversized_file: usize,
    depth_limit: usize,
    file_limit: usize,
    aggregate_byte_limit: usize,
}

#[derive(Debug, Serialize)]
#[serde(untagged)]
enum TraversalOutput<T> {
    Result(T),
    Notice(TraversalNotice),
}

#[derive(Default)]
struct TraversalState {
    depth_limit: usize,
    file_limit: usize,
    aggregate_byte_limit: usize,
    symlink_skipped: usize,
    oversized_file: usize,
    depth_limit_hits: usize,
    file_limit_hits: usize,
    aggregate_byte_limit_hits: usize,
    admitted_files: usize,
    admitted_bytes: usize,
    provider_omissions: BTreeMap<&'static str, usize>,
    exhausted: bool,
}

impl TraversalState {
    fn new() -> Self {
        Self {
            depth_limit: MAX_DEPTH,
            file_limit: MAX_FILES,
            aggregate_byte_limit: MAX_TOTAL_BYTES,
            ..Self::default()
        }
    }

    fn omit_provider(&mut self, language: &'static str) {
        *self.provider_omissions.entry(language).or_default() += 1;
    }

    fn notice(&self) -> Option<TraversalNotice> {
        let mut reasons = Vec::new();
        for (key, value) in [
            ("symlink_skipped", self.symlink_skipped),
            ("oversized_file", self.oversized_file),
            ("depth_limit", self.depth_limit_hits),
            ("file_limit", self.file_limit_hits),
            ("aggregate_byte_limit", self.aggregate_byte_limit_hits),
        ] {
            if value != 0 {
                reasons.push(key);
            }
        }
        if !self.provider_omissions.is_empty() {
            reasons.push("provider_unavailable");
        }
        (!reasons.is_empty()).then_some(TraversalNotice {
            talos_notice: "bounded_traversal",
            reasons,
            counts: TraversalNoticeCounts {
                symlink_skipped: self.symlink_skipped,
                oversized_file: self.oversized_file,
                depth_limit: self.depth_limit_hits,
                file_limit: self.file_limit_hits,
                aggregate_byte_limit: self.aggregate_byte_limit_hits,
            },
            admitted_files: self.admitted_files,
            admitted_bytes: self.admitted_bytes,
            provider_omissions: self.provider_omissions.clone(),
        })
    }
}

enum FileAdmission {
    Admitted {
        language: &'static str,
        code: String,
    },
    Unsupported,
    Omitted,
}

fn admit_file(path: &Path, state: &mut TraversalState) -> Result<FileAdmission, String> {
    let Some(language) = detect_language(path) else {
        return Ok(FileAdmission::Unsupported);
    };
    let file = fs::File::open(path).map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    file.take((MAX_FILE_BYTES + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() > MAX_FILE_BYTES {
        state.oversized_file += 1;
        return Ok(FileAdmission::Omitted);
    }
    let code = String::from_utf8(bytes).map_err(|e| e.to_string())?;
    if state.admitted_files >= state.file_limit {
        state.file_limit_hits += 1;
        state.exhausted = true;
        return Ok(FileAdmission::Omitted);
    }
    if state.admitted_bytes.saturating_add(code.len()) > state.aggregate_byte_limit {
        state.aggregate_byte_limit_hits += 1;
        state.exhausted = true;
        return Ok(FileAdmission::Omitted);
    }
    state.admitted_files += 1;
    state.admitted_bytes += code.len();
    Ok(FileAdmission::Admitted { language, code })
}

fn detect_language(path: &Path) -> Option<&'static str> {
    talos_text::language_for_extension(path.extension()?.to_str()?)
}

type SourceLocation = talos_text::SourceLocation;
type SymbolInfo = talos_text::SymbolInfo;

/// Input for find_symbol tool.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct FindSymbolInput {
    pub name: String,
    #[serde(default)]
    pub path: Option<String>,
}

/// Input for find_references tool.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct FindReferencesInput {
    pub name: String,
    pub file: String,
}

/// Input for list_symbols tool.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct ListSymbolsInput {
    pub path: String,
    #[serde(default)]
    pub kind: Option<String>,
}

/// Input for list_imports tool.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct ListImportsInput {
    pub file: String,
}

pub struct FindSymbolTool {
    workspace_root: PathBuf,
    provider: Option<talos_text::SharedLanguageProvider>,
}

pub struct FindReferencesTool {
    workspace_root: PathBuf,
    provider: Option<talos_text::SharedLanguageProvider>,
}

pub struct ListSymbolsTool {
    workspace_root: PathBuf,
    provider: Option<talos_text::SharedLanguageProvider>,
}

pub struct ListImportsTool {
    workspace_root: PathBuf,
    provider: Option<talos_text::SharedLanguageProvider>,
}

impl FindSymbolTool {
    pub fn new(workspace_root: PathBuf) -> Self {
        Self {
            workspace_root,
            provider: None,
        }
    }
    pub fn with_provider(
        workspace_root: PathBuf,
        provider: talos_text::SharedLanguageProvider,
    ) -> Self {
        Self {
            workspace_root,
            provider: Some(provider),
        }
    }
}

impl FindReferencesTool {
    pub fn new(workspace_root: PathBuf) -> Self {
        Self {
            workspace_root,
            provider: None,
        }
    }
    pub fn with_provider(
        workspace_root: PathBuf,
        provider: talos_text::SharedLanguageProvider,
    ) -> Self {
        Self {
            workspace_root,
            provider: Some(provider),
        }
    }
}

impl ListSymbolsTool {
    pub fn new(workspace_root: PathBuf) -> Self {
        Self {
            workspace_root,
            provider: None,
        }
    }
    pub fn with_provider(
        workspace_root: PathBuf,
        provider: talos_text::SharedLanguageProvider,
    ) -> Self {
        Self {
            workspace_root,
            provider: Some(provider),
        }
    }
}

impl ListImportsTool {
    pub fn new(workspace_root: PathBuf) -> Self {
        Self {
            workspace_root,
            provider: None,
        }
    }
    pub fn with_provider(
        workspace_root: PathBuf,
        provider: talos_text::SharedLanguageProvider,
    ) -> Self {
        Self {
            workspace_root,
            provider: Some(provider),
        }
    }
}

macro_rules! impl_read_only_tool {
    ($name:expr, $desc:expr, $struct:ty, $input:ty, $execute:expr, $summary:expr) => {
        #[async_trait]
        impl AgentTool for $struct {
            fn name(&self) -> &str {
                $name
            }
            fn description(&self) -> &str {
                $desc
            }
            fn parameters(&self) -> Value {
                tool_parameters!($input)
            }
            fn is_read_only(&self) -> bool {
                true
            }
            fn family(&self) -> ToolFamily {
                ToolFamily::CodeIntelligence
            }
            fn summary_fields(&self) -> &'static [&'static str] {
                $summary
            }
            async fn execute(&self, input: Value) -> ToolResult {
                // A selected provider can verify a signed installation and compile
                // WASM here. Keep single-threaded hosts responsive to shutdown.
                let (Some(provider), Ok(runtime)) =
                    (&self.provider, tokio::runtime::Handle::try_current())
                else {
                    return $execute(self, input);
                };
                let tool = Self::with_provider(self.workspace_root.clone(), provider.clone());
                let result = runtime.spawn_blocking(move || $execute(&tool, input)).await;
                match result {
                    Ok(value) if provider.is_active() => value,
                    _ => ToolResult::error("provider unavailable"),
                }
            }
        }
    };
}

impl_read_only_tool!(
    "find_symbol",
    "Find a symbol (function, struct, class, etc.) by name across workspace files",
    FindSymbolTool,
    FindSymbolInput,
    execute_find_symbol,
    &["name", "path"]
);

impl_read_only_tool!(
    "find_references",
    "Find all usages of a named symbol within a specific file",
    FindReferencesTool,
    FindReferencesInput,
    execute_find_references,
    &["name", "file"]
);

impl_read_only_tool!(
    "list_symbols",
    "List symbols of a given kind (function, struct, class) in a directory or file",
    ListSymbolsTool,
    ListSymbolsInput,
    execute_list_symbols,
    &["path", "kind"]
);

impl_read_only_tool!(
    "list_imports",
    "List all imports/exports in a file",
    ListImportsTool,
    ListImportsInput,
    execute_list_imports,
    &["file"]
);

fn execute_find_symbol(tool: &FindSymbolTool, input: Value) -> ToolResult {
    let params: FindSymbolInput = match serde_json::from_value(input) {
        Ok(p) => p,
        Err(e) => return ToolResult::error(format!("invalid input: {e}")),
    };

    let search_path = params
        .path
        .map(|p| tool.workspace_root.join(p))
        .unwrap_or_else(|| tool.workspace_root.clone());

    match scan_workspace_with_provider(&search_path, &params.name, tool.provider.as_ref()) {
        Ok(results) => {
            ToolResult::success(serde_json::to_string_pretty(&results).unwrap_or_default())
        }
        Err(e) => ToolResult::error(e),
    }
}

fn execute_find_references(tool: &FindReferencesTool, input: Value) -> ToolResult {
    let params: FindReferencesInput = match serde_json::from_value(input) {
        Ok(p) => p,
        Err(e) => return ToolResult::error(format!("invalid input: {e}")),
    };

    let file_path = tool.workspace_root.join(&params.file);
    match find_refs_in_file_with_provider(&file_path, &params.name, tool.provider.as_ref()) {
        Ok(refs) => ToolResult::success(serde_json::to_string_pretty(&refs).unwrap_or_default()),
        Err(e) => ToolResult::error(e),
    }
}

fn execute_list_symbols(tool: &ListSymbolsTool, input: Value) -> ToolResult {
    let params: ListSymbolsInput = match serde_json::from_value(input) {
        Ok(p) => p,
        Err(e) => return ToolResult::error(format!("invalid input: {e}")),
    };

    let path = tool.workspace_root.join(&params.path);
    match list_symbols_in_path_with_provider(&path, params.kind.as_deref(), tool.provider.as_ref())
    {
        Ok(symbols) => {
            ToolResult::success(serde_json::to_string_pretty(&symbols).unwrap_or_default())
        }
        Err(e) => ToolResult::error(e),
    }
}

fn execute_list_imports(tool: &ListImportsTool, input: Value) -> ToolResult {
    let params: ListImportsInput = match serde_json::from_value(input) {
        Ok(p) => p,
        Err(e) => return ToolResult::error(format!("invalid input: {e}")),
    };

    let file_path = tool.workspace_root.join(&params.file);
    match list_imports_in_file_with_provider(&file_path, tool.provider.as_ref()) {
        Ok(imports) => {
            ToolResult::success(serde_json::to_string_pretty(&imports).unwrap_or_default())
        }
        Err(e) => ToolResult::error(e),
    }
}

#[cfg(test)]
fn scan_workspace(root: &Path, name: &str) -> Result<Vec<TraversalOutput<SymbolResult>>, String> {
    scan_workspace_with_provider(root, name, None)
}

fn scan_workspace_with_provider(
    root: &Path,
    name: &str,
    shared: Option<&talos_text::SharedLanguageProvider>,
) -> Result<Vec<TraversalOutput<SymbolResult>>, String> {
    let mut results = Vec::new();
    let mut state = TraversalState::new();
    scan_dir_with_provider(root, root, name, &mut results, &mut state, 0, shared)?;
    if let Some(notice) = state.notice() {
        results.push(TraversalOutput::Notice(notice));
    }
    Ok(results)
}

#[cfg(test)]
fn scan_dir(
    root: &Path,
    dir: &Path,
    name: &str,
    results: &mut Vec<TraversalOutput<SymbolResult>>,
    state: &mut TraversalState,
    depth: usize,
) -> Result<(), String> {
    scan_dir_with_provider(root, dir, name, results, state, depth, None)
}

fn scan_dir_with_provider(
    root: &Path,
    dir: &Path,
    name: &str,
    results: &mut Vec<TraversalOutput<SymbolResult>>,
    state: &mut TraversalState,
    depth: usize,
    shared: Option<&talos_text::SharedLanguageProvider>,
) -> Result<(), String> {
    for entry in fs::read_dir(dir).map_err(|e| e.to_string())? {
        if state.exhausted {
            break;
        }
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_symlink() {
            state.symlink_skipped += 1;
            continue;
        }
        if file_type.is_dir() {
            if should_skip_dir(&path) {
                continue;
            }
            if depth >= state.depth_limit {
                state.depth_limit_hits += 1;
                continue;
            }
            scan_dir_with_provider(root, &path, name, results, state, depth + 1, shared)?;
        } else if file_type.is_file()
            && let Some(result) =
                find_symbol_in_file_with_provider(&path, root, name, state, shared)
        {
            results.push(TraversalOutput::Result(result));
        }
    }
    Ok(())
}

fn should_skip_dir(path: &Path) -> bool {
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
    name == "target" || name == "node_modules" || name == ".git" || name.starts_with('.')
}

fn find_symbol_in_file_with_provider(
    path: &Path,
    root: &Path,
    name: &str,
    state: &mut TraversalState,
    shared: Option<&talos_text::SharedLanguageProvider>,
) -> Option<SymbolResult> {
    // Preserve the file-read and decoding policy of this walker (AG-9).
    let FileAdmission::Admitted { language, code } = admit_file(path, state).ok()? else {
        return None;
    };
    let lookup = |provider: &mut dyn talos_text::SymbolProvider| {
        find_symbol_with_provider(provider, language, &code, root, path, name)
    };
    let result = match shared {
        Some(provider) => provider
            .with_symbols(lookup)
            .unwrap_or_else(|| Err("provider unavailable".into())),
        None => lookup(&mut talos_text::BuiltinHighlighter::symbol_only()),
    };
    match result {
        Ok(found) => found,
        Err(_) => {
            state.omit_provider(language);
            None
        }
    }
}

/// Query one admitted source file through an explicitly supplied symbol provider.
pub fn find_symbol_with_provider(
    provider: &mut dyn talos_text::SymbolProvider,
    language: &str,
    source: &str,
    root: &Path,
    path: &Path,
    name: &str,
) -> Result<Option<SymbolResult>, String> {
    provider.try_find_symbol(language, source, root, path, name)
}

/// Run reference lookup through an explicitly supplied provider.
pub fn find_references_with_provider(
    provider: &mut dyn talos_text::SymbolProvider,
    language: &str,
    source: &str,
    path: &Path,
    name: &str,
) -> Result<Vec<SourceLocation>, String> {
    provider.find_references(language, source, path, name)
}

/// Run outline lookup through an explicitly supplied provider.
pub fn list_symbols_with_provider(
    provider: &mut dyn talos_text::SymbolProvider,
    language: &str,
    source: &str,
    file: &str,
    kind: Option<&str>,
) -> Result<Vec<talos_text::SymbolInfo>, String> {
    provider.list_symbols(language, source, file, kind)
}

/// Run import lookup through an explicitly supplied provider.
pub fn list_imports_with_provider(
    provider: &mut dyn talos_text::SymbolProvider,
    language: &str,
    source: &str,
    path: &Path,
) -> Result<Vec<ImportInfo>, String> {
    provider.list_imports(language, source, path)
}

fn find_refs_in_file_with_provider(
    path: &Path,
    name: &str,
    shared: Option<&talos_text::SharedLanguageProvider>,
) -> Result<Vec<SourceLocation>, String> {
    let lang = detect_language(path).ok_or_else(|| "unsupported file type".to_string())?;
    let code = fs::read_to_string(path).map_err(|e| e.to_string())?;
    if let Some(shared) = shared {
        return shared
            .with_symbols(|provider| provider.find_references(lang, &code, path, name))
            .unwrap_or_else(|| Err("provider unavailable".into()));
    }
    let mut provider = talos_text::BuiltinHighlighter::symbol_only();
    talos_text::SymbolProvider::find_references(&mut provider, lang, &code, path, name)
}

#[cfg(test)]
fn list_symbols_in_path(
    path: &Path,
    kind_filter: Option<&str>,
) -> Result<Vec<TraversalOutput<SymbolInfo>>, String> {
    list_symbols_in_path_with_provider(path, kind_filter, None)
}

fn list_symbols_in_path_with_provider(
    path: &Path,
    kind_filter: Option<&str>,
    shared: Option<&talos_text::SharedLanguageProvider>,
) -> Result<Vec<TraversalOutput<SymbolInfo>>, String> {
    let mut results = Vec::new();
    if path.is_dir() {
        let mut state = TraversalState::new();
        list_dir_symbols_with_provider(
            path,
            path,
            kind_filter,
            &mut results,
            &mut state,
            0,
            shared,
        )?;
        if let Some(notice) = state.notice() {
            results.push(TraversalOutput::Notice(notice));
        }
    } else if path.is_file() {
        let mut direct_results = Vec::new();
        list_file_symbols_with_provider(path, path, kind_filter, &mut direct_results, shared)?;
        results.extend(direct_results.into_iter().map(TraversalOutput::Result));
    }
    Ok(results)
}

#[cfg(test)]
fn list_dir_symbols(
    root: &Path,
    dir: &Path,
    kind_filter: Option<&str>,
    results: &mut Vec<TraversalOutput<SymbolInfo>>,
    state: &mut TraversalState,
    depth: usize,
) -> Result<(), String> {
    list_dir_symbols_with_provider(root, dir, kind_filter, results, state, depth, None)
}

fn list_dir_symbols_with_provider(
    root: &Path,
    dir: &Path,
    kind_filter: Option<&str>,
    results: &mut Vec<TraversalOutput<SymbolInfo>>,
    state: &mut TraversalState,
    depth: usize,
    shared: Option<&talos_text::SharedLanguageProvider>,
) -> Result<(), String> {
    for entry in fs::read_dir(dir).map_err(|e| e.to_string())? {
        if state.exhausted {
            break;
        }
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_symlink() {
            state.symlink_skipped += 1;
            continue;
        }
        if file_type.is_dir() {
            if should_skip_dir(&path) {
                continue;
            }
            if depth >= state.depth_limit {
                state.depth_limit_hits += 1;
                continue;
            }
            list_dir_symbols_with_provider(
                root,
                &path,
                kind_filter,
                results,
                state,
                depth + 1,
                shared,
            )?;
        } else if file_type.is_file() {
            list_file_symbols_bounded_with_provider(
                root,
                &path,
                kind_filter,
                results,
                state,
                shared,
            )?;
        }
    }
    Ok(())
}

fn list_file_symbols_bounded_with_provider(
    root: &Path,
    path: &Path,
    kind_filter: Option<&str>,
    results: &mut Vec<TraversalOutput<SymbolInfo>>,
    state: &mut TraversalState,
    shared: Option<&talos_text::SharedLanguageProvider>,
) -> Result<(), String> {
    let FileAdmission::Admitted { language, code } = admit_file(path, state)? else {
        return Ok(());
    };
    let mut file_results = Vec::new();
    if collect_file_symbols_with_provider(
        root,
        path,
        kind_filter,
        language,
        &code,
        &mut file_results,
        shared,
    )
    .is_ok()
    {
        results.extend(file_results.into_iter().map(TraversalOutput::Result));
    } else {
        state.omit_provider(language);
    }
    Ok(())
}

fn list_file_symbols_with_provider(
    root: &Path,
    path: &Path,
    kind_filter: Option<&str>,
    results: &mut Vec<SymbolInfo>,
    shared: Option<&talos_text::SharedLanguageProvider>,
) -> Result<(), String> {
    let language = match detect_language(path) {
        Some(l) => l,
        None => return Ok(()),
    };
    let code = fs::read_to_string(path).map_err(|e| e.to_string())?;
    collect_file_symbols_with_provider(root, path, kind_filter, language, &code, results, shared)
}

fn collect_file_symbols_with_provider(
    root: &Path,
    path: &Path,
    kind_filter: Option<&str>,
    language: &str,
    code: &str,
    results: &mut Vec<SymbolInfo>,
    shared: Option<&talos_text::SharedLanguageProvider>,
) -> Result<(), String> {
    let file = path.strip_prefix(root).unwrap_or(path).to_string_lossy();
    if let Some(shared) = shared {
        results.extend(
            shared
                .with_symbols(|provider| provider.list_symbols(language, code, &file, kind_filter))
                .unwrap_or_else(|| Err("provider unavailable".into()))?,
        );
        return Ok(());
    }
    let mut provider = talos_text::BuiltinHighlighter::symbol_only();
    results.extend(talos_text::SymbolProvider::list_symbols(
        &mut provider,
        language,
        code,
        &file,
        kind_filter,
    )?);
    Ok(())
}

fn list_imports_in_file_with_provider(
    path: &Path,
    shared: Option<&talos_text::SharedLanguageProvider>,
) -> Result<Vec<ImportInfo>, String> {
    let lang = detect_language(path).ok_or_else(|| "unsupported file type".to_string())?;
    let code = fs::read_to_string(path).map_err(|e| e.to_string())?;
    if let Some(shared) = shared {
        return shared
            .with_symbols(|provider| provider.list_imports(lang, &code, path))
            .unwrap_or_else(|| Err("provider unavailable".into()));
    }
    let mut provider = talos_text::BuiltinHighlighter::symbol_only();
    talos_text::SymbolProvider::list_imports(&mut provider, lang, &code, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn native(language: &str) -> bool {
        let id = talos_text::LanguageId::parse(language).expect("known language");
        talos_text::BuiltinHighlighter::symbol_only().supports(&id)
    }

    fn assert_one_rust_file<T>(rows: &[TraversalOutput<T>], state: &TraversalState) {
        if native("rust") {
            assert!(matches!(rows, [TraversalOutput::Result(_)]));
            assert!(state.provider_omissions.is_empty());
        } else {
            assert!(rows.is_empty());
            assert_eq!(state.provider_omissions, BTreeMap::from([("rust", 1)]));
        }
    }

    fn write_rust(path: &Path, source: &str) {
        fs::write(path, source).expect("Rust fixture should be writable");
    }

    fn notice_value<T: Serialize>(results: &[TraversalOutput<T>]) -> Value {
        serde_json::to_value(results.last().expect("notice should be present"))
            .expect("notice should serialize")
    }

    #[test]
    fn mixed_directories_keep_results_and_count_unavailable_files_once() {
        use talos_text::{BuiltinHighlighter, LanguageRoutes, SharedLanguageProvider};
        let workspace = tempfile::tempdir().expect("workspace");
        let root = workspace.path();
        let native_ts = native("typescript");
        let has_peer = native_ts || native("python");
        let (peer, source) = if native_ts {
            ("peer.ts", "function needle() {}")
        } else {
            ("peer.py", "def needle(): pass")
        };
        fs::write(root.join(peer), source).expect("peer");
        let provider = SharedLanguageProvider::new(Box::new(BuiltinHighlighter::symbol_only()));
        let routes = LanguageRoutes::new(vec![("rust".into(), "stopped".into(), provider.clone())])
            .expect("routes");
        let shared = SharedLanguageProvider::new(Box::new(routes));
        let find = |name| scan_workspace_with_provider(root, name, Some(&shared)).expect("scan");
        let list = || list_symbols_in_path_with_provider(root, None, Some(&shared)).expect("list");
        let normal = find("needle");
        assert_eq!(normal.len(), 1);
        if has_peer {
            assert!(find("absent").is_empty());
            assert!(
                matches!(&normal[0], TraversalOutput::Result(result) if result.name == "needle")
            );
        } else {
            assert_eq!(
                notice_value(&normal)["provider_omissions"],
                serde_json::json!({"python": 1})
            );
        }
        let rust = "fn needle() {}";
        for name in ["a.rs", "b.rs"] {
            write_rust(&root.join(name), rust);
        }
        let live = find("needle");
        if native("rust") {
            assert_eq!(live.len(), 3);
            assert_eq!(
                live.iter()
                    .filter(|r| matches!(r, TraversalOutput::Result(_)))
                    .count(),
                2 + usize::from(has_peer)
            );
        } else {
            assert_eq!(notice_value(&live)["provider_omissions"]["rust"], 2);
        }
        provider.deactivate();
        // No fallback to the working built-in Rust grammar for a retired binding.
        fs::write(root.join("one.yaml"), "x: 1").expect("recognized");
        fs::write(root.join("ignored.RS"), rust).expect("unsupported");
        fs::write(root.join("big.ts"), vec![b' '; MAX_FILE_BYTES + 1]).expect("big peer");
        let found = find("needle");
        let listed = list();
        assert_eq!(found.len(), 1 + usize::from(has_peer));
        assert_eq!(listed.len(), found.len());
        let mut omissions = serde_json::json!({"rust":2,"yaml":1});
        if has_peer {
            assert!(matches!(&found[0], TraversalOutput::Result(row)
                if row.definition.as_ref().is_some_and(|d| d.file == peer)));
            assert!(matches!(&listed[0], TraversalOutput::Result(row) if row.file == peer));
        } else {
            omissions["python"] = 1.into();
        }
        let expected = serde_json::json!({
            "talos_notice": "bounded_traversal",
            "reasons": ["oversized_file", "provider_unavailable"],
            "counts": {"symlink_skipped":0,"oversized_file":1,"depth_limit":0,"file_limit":0,"aggregate_byte_limit":0},
            "admitted_files": 4,
            "admitted_bytes": source.len()+rust.len()*2+4,
            "provider_omissions":omissions,
        });
        assert_eq!(notice_value(&found), expected);
        assert_eq!(notice_value(&listed), expected);
        let missed = find("absent");
        assert_eq!(missed.len(), 1);
        assert_eq!(notice_value(&missed), expected);
        if !native_ts {
            let missing = root.join("peer.ts");
            fs::write(&missing, "function needle() {}").expect("unavailable peer");
            assert!(list_symbols_in_path_with_provider(&missing, None, Some(&shared)).is_err());
            let partial = find("needle");
            assert_eq!(partial.len(), found.len());
            omissions["typescript"] = 1.into();
            assert_eq!(notice_value(&partial)["provider_omissions"], omissions);
        }
        assert!(
            list_symbols_in_path_with_provider(&root.join("a.rs"), None, Some(&shared)).is_err()
        );
    }

    #[test]
    fn lookup_failures_are_distinct_from_file_errors_and_empty_results() {
        let workspace = tempfile::tempdir().expect("workspace");
        let root = workspace.path();
        let file = root.join("bad.rs");
        fs::write(&file, [0xff]).expect("invalid UTF-8");
        assert!(
            scan_workspace(root, "needle")
                .expect("skip unreadable source")
                .is_empty()
        );
        assert!(list_symbols_in_path(root, None).is_err());
        let mut builtin = talos_text::BuiltinHighlighter::symbol_only();
        let mut lookup = |source: &str| {
            find_symbol_with_provider(&mut builtin, "rust", source, root, &file, "needle")
        };
        let missing = lookup("fn other() {}");
        if native("rust") {
            assert!(missing.expect("valid miss").is_none());
        } else {
            assert_eq!(missing.expect_err("no Rust grammar"), "language not loaded");
        }
        let deep = format!(
            "fn needle() {{ let x = {}0{}; }}",
            "(".repeat(150),
            ")".repeat(150)
        );
        assert!(lookup(&deep).is_err());
        write_rust(&file, &deep);
        for value in [
            notice_value(&scan_workspace(root, "needle").expect("scan")),
            notice_value(&list_symbols_in_path(root, None).expect("list")),
        ] {
            assert_eq!(value["provider_omissions"], serde_json::json!({"rust":1}));
            assert_eq!(
                value["reasons"],
                serde_json::json!(["provider_unavailable"])
            );
        }
    }

    #[test]
    fn symbol_traversal_production_limits_match_reviewed_contract() {
        assert_eq!(MAX_DEPTH, 64);
        assert_eq!(MAX_FILES, 10_000);
        assert_eq!(MAX_FILE_BYTES, 2 * 1024 * 1024);
        assert_eq!(MAX_TOTAL_BYTES, 50 * 1024 * 1024);
    }

    #[test]
    fn symbol_traversal_preserves_normal_tree_json() {
        let workspace = tempfile::tempdir().expect("tempdir should be created");
        write_rust(&workspace.path().join("sample.rs"), "fn needle() {}\n");

        let found = scan_workspace(workspace.path(), "needle").expect("scan should succeed");
        let listed = list_symbols_in_path(workspace.path(), None).expect("listing should succeed");
        let found_json = serde_json::to_string_pretty(&found).expect("result should serialize");
        let listed_json = serde_json::to_string_pretty(&listed).expect("result should serialize");
        if !native("rust") {
            assert_eq!(found_json, listed_json);
            assert_eq!(found.len(), 1);
            let notice = notice_value(&found);
            assert_eq!(
                notice["reasons"],
                serde_json::json!(["provider_unavailable"])
            );
            assert_eq!(notice["provider_omissions"], serde_json::json!({"rust":1}));
            assert_eq!(notice["admitted_files"], 1);
            return;
        }
        assert_eq!(
            found_json,
            r#"[
  {
    "name": "needle",
    "kind": "function_item",
    "definition": {
      "file": "sample.rs",
      "line": 1,
      "column": 0
    },
    "references": []
  }
]"#
        );

        assert_eq!(
            listed_json,
            r#"[
  {
    "name": "needle",
    "kind": "function_item",
    "file": "sample.rs",
    "line": 1
  }
]"#
        );
        assert!(!found_json.contains("talos_notice"));
        assert!(!listed_json.contains("talos_notice"));
    }

    #[test]
    fn symbol_traversal_reports_oversized_file_as_notice_only() {
        let workspace = tempfile::tempdir().expect("tempdir should be created");
        fs::write(
            workspace.path().join("oversized.rs"),
            vec![b' '; MAX_FILE_BYTES + 1],
        )
        .expect("oversized fixture should be writable");

        let listed = list_symbols_in_path(workspace.path(), None).expect("listing should succeed");
        assert_eq!(listed.len(), 1);
        assert_eq!(
            notice_value(&listed),
            serde_json::json!({
                "talos_notice": "bounded_traversal",
                "reasons": ["oversized_file"],
                "counts": {
                    "symlink_skipped": 0,
                    "oversized_file": 1,
                    "depth_limit": 0,
                    "file_limit": 0,
                    "aggregate_byte_limit": 0
                },
                "admitted_files": 0,
                "admitted_bytes": 0
            })
        );

        let found = scan_workspace(workspace.path(), "needle").expect("scan should succeed");
        assert_eq!(found.len(), 1);
        assert_eq!(
            notice_value(&found)["counts"]["oversized_file"],
            serde_json::json!(1)
        );
    }

    #[test]
    fn symbol_traversal_stops_at_file_limit_after_bounded_read() {
        let workspace = tempfile::tempdir().expect("tempdir should be created");
        write_rust(&workspace.path().join("sample.rs"), "fn needle() {}\n");
        write_rust(&workspace.path().join("second.rs"), "fn needle() {}\n");
        let mut state = TraversalState {
            file_limit: 1,
            ..TraversalState::new()
        };
        let mut results = Vec::new();

        list_dir_symbols(
            workspace.path(),
            workspace.path(),
            None,
            &mut results,
            &mut state,
            0,
        )
        .expect("listing should succeed");

        assert_one_rust_file(&results, &state);
        assert!(state.exhausted);
        assert_eq!(state.file_limit_hits, 1);
        assert_eq!(state.aggregate_byte_limit_hits, 0);
        assert_eq!(state.admitted_files, 1);
        assert_eq!(state.admitted_bytes, "fn needle() {}\n".len());

        let mut scan_state = TraversalState {
            file_limit: 1,
            ..TraversalState::new()
        };
        let mut scan_results = Vec::new();
        scan_dir(
            workspace.path(),
            workspace.path(),
            "needle",
            &mut scan_results,
            &mut scan_state,
            0,
        )
        .expect("scan should succeed");
        assert_one_rust_file(&scan_results, &scan_state);
        assert!(scan_state.exhausted);
        assert_eq!(scan_state.file_limit_hits, 1);
        assert_eq!(scan_state.admitted_files, 1);
    }

    #[test]
    fn symbol_traversal_stops_at_aggregate_byte_limit() {
        let workspace = tempfile::tempdir().expect("tempdir should be created");
        let source = "fn needle() {}\n";
        write_rust(&workspace.path().join("sample.rs"), source);
        write_rust(&workspace.path().join("second.rs"), source);
        let mut state = TraversalState {
            aggregate_byte_limit: source.len(),
            ..TraversalState::new()
        };
        let mut results = Vec::new();

        list_dir_symbols(
            workspace.path(),
            workspace.path(),
            None,
            &mut results,
            &mut state,
            0,
        )
        .expect("listing should succeed");

        assert_one_rust_file(&results, &state);
        assert!(state.exhausted);
        assert_eq!(state.file_limit_hits, 0);
        assert_eq!(state.aggregate_byte_limit_hits, 1);
        assert_eq!(state.admitted_files, 1);
        assert_eq!(state.admitted_bytes, source.len());

        let mut scan_state = TraversalState {
            aggregate_byte_limit: source.len(),
            ..TraversalState::new()
        };
        let mut scan_results = Vec::new();
        scan_dir(
            workspace.path(),
            workspace.path(),
            "needle",
            &mut scan_results,
            &mut scan_state,
            0,
        )
        .expect("scan should succeed");
        assert_one_rust_file(&scan_results, &scan_state);
        assert!(scan_state.exhausted);
        assert_eq!(scan_state.aggregate_byte_limit_hits, 1);
        assert_eq!(scan_state.admitted_bytes, source.len());
    }

    #[test]
    fn symbol_traversal_counts_refused_depth() {
        let workspace = tempfile::tempdir().expect("tempdir should be created");
        fs::create_dir(workspace.path().join("child")).expect("child directory should be created");
        let mut state = TraversalState {
            depth_limit: 0,
            file_limit: MAX_FILES,
            aggregate_byte_limit: MAX_TOTAL_BYTES,
            ..TraversalState::default()
        };
        let mut results = Vec::new();

        list_dir_symbols(
            workspace.path(),
            workspace.path(),
            None,
            &mut results,
            &mut state,
            0,
        )
        .expect("listing should succeed");

        assert!(results.is_empty());
        assert_eq!(state.depth_limit_hits, 1);
        assert!(!state.exhausted);

        let mut scan_state = TraversalState {
            depth_limit: 0,
            file_limit: MAX_FILES,
            aggregate_byte_limit: MAX_TOTAL_BYTES,
            ..TraversalState::default()
        };
        let mut scan_results = Vec::new();
        scan_dir(
            workspace.path(),
            workspace.path(),
            "needle",
            &mut scan_results,
            &mut scan_state,
            0,
        )
        .expect("scan should succeed");
        assert!(scan_results.is_empty());
        assert_eq!(scan_state.depth_limit_hits, 1);
    }

    #[test]
    fn symbol_traversal_refuses_production_depth_65() {
        let workspace = tempfile::tempdir().expect("tempdir should be created");
        let mut deepest = workspace.path().to_path_buf();
        for _ in 0..=MAX_DEPTH {
            deepest.push("d");
            fs::create_dir(&deepest).expect("nested directory should be created");
        }

        let listed = list_symbols_in_path(workspace.path(), None).expect("listing should succeed");
        assert_eq!(listed.len(), 1);
        assert_eq!(
            notice_value(&listed)["counts"]["depth_limit"],
            serde_json::json!(1)
        );

        let found = scan_workspace(workspace.path(), "needle").expect("scan should succeed");
        assert_eq!(found.len(), 1);
        assert_eq!(
            notice_value(&found)["counts"]["depth_limit"],
            serde_json::json!(1)
        );
    }

    #[test]
    fn symbol_traversal_reason_order_is_stable() {
        let state = TraversalState {
            symlink_skipped: 2,
            oversized_file: 3,
            depth_limit_hits: 4,
            file_limit_hits: 1,
            aggregate_byte_limit_hits: 1,
            admitted_files: 7,
            admitted_bytes: 2048,
            ..TraversalState::new()
        };
        let notice = state.notice().expect("notice should be present");

        assert_eq!(
            notice.reasons,
            [
                "symlink_skipped",
                "oversized_file",
                "depth_limit",
                "file_limit",
                "aggregate_byte_limit"
            ]
        );
        assert_eq!(notice.admitted_files, 7);
        assert_eq!(notice.admitted_bytes, 2048);
    }

    #[cfg(unix)]
    #[test]
    fn symbol_traversal_follows_root_symlink_but_skips_descendant_symlinks() {
        use std::os::unix::fs::symlink;

        let workspace = tempfile::tempdir().expect("tempdir should be created");
        let outside = tempfile::tempdir().expect("outside tempdir should be created");
        let real_root = workspace.path().join("real");
        fs::create_dir(&real_root).expect("real root should be created");
        write_rust(&real_root.join("sample.rs"), "fn needle() {}\n");
        symlink(&real_root, real_root.join("cycle")).expect("cycle symlink should be created");
        let oversized_target = outside.path().join("oversized.rs");
        fs::write(&oversized_target, vec![b' '; MAX_FILE_BYTES + 1])
            .expect("oversized target should be writable");
        symlink(&oversized_target, real_root.join("sample-link.rs"))
            .expect("file symlink should be created");
        let root_link = workspace.path().join("root-link");
        symlink(&real_root, &root_link).expect("root symlink should be created");

        let listed = list_symbols_in_path(&root_link, None).expect("listing should succeed");
        assert_eq!(listed.len(), 1 + usize::from(native("rust")));
        assert_eq!(
            matches!(listed[0], TraversalOutput::Result(_)),
            native("rust")
        );
        assert_eq!(
            notice_value(&listed)["counts"]["symlink_skipped"],
            serde_json::json!(2)
        );

        let found = scan_workspace(&root_link, "needle").expect("scan should succeed");
        assert_eq!(found.len(), 1 + usize::from(native("rust")));
        assert_eq!(
            matches!(found[0], TraversalOutput::Result(_)),
            native("rust")
        );
        assert_eq!(
            notice_value(&found)["counts"]["symlink_skipped"],
            serde_json::json!(2)
        );
    }

    #[test]
    fn direct_file_symbol_listing_bypasses_traversal_cap_but_retains_parser_budget() {
        let workspace = tempfile::tempdir().expect("tempdir should be created");
        let path = workspace.path().join("large.rs");
        let mut source = format!(
            "fn needle() {{ {} 0; {} }}\n",
            "{".repeat(150),
            "}".repeat(150)
        );
        source.push_str(&" ".repeat(MAX_FILE_BYTES));
        fs::write(&path, source).expect("large direct-file fixture should be writable");

        let error = list_symbols_in_path(&path, None).expect_err("no successful outline");
        if native("rust") {
            assert!(
                error == "parse budget exceeded" || error == "parse failed",
                "unexpected parser failure: {error}"
            );
        } else {
            assert_eq!(error, "language not loaded");
        }
    }
}
