//! Search tools: grep and glob.

use std::path::PathBuf;

use async_trait::async_trait;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use talos_core::tool::{AgentTool, ToolExecutionAuthorization, ToolFamily, ToolResult};
use talos_core::tool_parameters;

use crate::file_tools::{FileToolError, resolve_authorized_path};
use crate::search_engine::{RipgrepSearchEngine, SearchError as EngineError};

/// Input parameters for the [`GrepTool`].
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct GrepInput {
    /// Regular expression pattern to search for.
    pub pattern: String,
    /// File or directory to search in. Defaults to workspace root.
    #[serde(default)]
    pub path: Option<String>,
    /// Glob pattern to filter files (e.g. `*.rs`). Only matching files are searched.
    #[serde(default)]
    pub include: Option<String>,
    /// Maximum number of matches to return. Default 50.
    #[serde(default)]
    #[schemars(range(min = 1))]
    pub max_results: Option<u32>,
}

/// A tool that searches file contents by regex across the workspace.
pub struct GrepTool {
    workspace_root: PathBuf,
}

impl GrepTool {
    pub fn new(workspace_root: PathBuf) -> Self {
        Self { workspace_root }
    }

    async fn execute_inner(
        &self,
        input: Value,
        authorizations: &[ToolExecutionAuthorization],
    ) -> Result<String, FileToolError> {
        let grep_input: GrepInput = serde_json::from_value(input)
            .map_err(|e| FileToolError::InvalidInput(e.to_string()))?;

        let canonical_root = self
            .workspace_root
            .canonicalize()
            .unwrap_or_else(|_| self.workspace_root.clone());

        let search_path = match &grep_input.path {
            Some(p) => resolve_authorized_path(
                &self.workspace_root,
                p,
                "grep",
                talos_core::tool::ToolNature::Read,
                authorizations,
            )?,
            None => canonical_root.clone(),
        };

        if !search_path.exists() {
            return Err(FileToolError::FileNotFound(
                grep_input.path.unwrap_or_default(),
            ));
        }

        let include_pattern = grep_input
            .include
            .as_deref()
            .map(glob::Pattern::new)
            .transpose()
            .map_err(|e| FileToolError::InvalidInput(format!("invalid include glob: {e}")))?;

        let max_results = grep_input.max_results.unwrap_or(50) as usize;

        let engine = RipgrepSearchEngine;
        let output = engine
            .search_with_workspace(
                &grep_input.pattern,
                &search_path,
                include_pattern.as_ref(),
                max_results,
                crate::file_tools::workspace_guard(&search_path, authorizations),
            )
            .map_err(|e| match e {
                EngineError::InvalidRegex(msg) => {
                    FileToolError::InvalidInput(format!("invalid regex: {msg}"))
                }
                EngineError::Io(e) => FileToolError::Io(e),
                EngineError::Timeout(duration) => FileToolError::InvalidInput(format!(
                    "search timed out after {}ms",
                    duration.as_millis()
                )),
                EngineError::SearchPanic(msg) => FileToolError::InvalidInput(msg),
            })?;

        format_output(&grep_input.pattern, &output, max_results)
    }
}

#[async_trait]
impl AgentTool for GrepTool {
    fn name(&self) -> &str {
        "grep"
    }

    fn description(&self) -> &str {
        "Search file contents by regex across the workspace"
    }

    fn parameters(&self) -> Value {
        tool_parameters!(GrepInput)
    }

    async fn execute(&self, input: Value) -> ToolResult {
        match self.execute_inner(input, &[]).await {
            Ok(content) => ToolResult::success(content),
            Err(e) => ToolResult::error(e.to_string()),
        }
    }

    async fn execute_authorized(
        &self,
        input: Value,
        authorizations: &[ToolExecutionAuthorization],
    ) -> ToolResult {
        match self.execute_inner(input, authorizations).await {
            Ok(content) => ToolResult::success(content),
            Err(e) => ToolResult::error(e.to_string()),
        }
    }

    fn is_read_only(&self) -> bool {
        true
    }
    fn family(&self) -> ToolFamily {
        ToolFamily::Search
    }
    fn is_always_on(&self) -> bool {
        true
    }
    fn summary_fields(&self) -> &'static [&'static str] {
        &["pattern", "path", "include"]
    }
}

fn format_output(
    pattern: &str,
    output: &crate::search_engine::SearchOutput,
    max_results: usize,
) -> Result<String, FileToolError> {
    let matches = &output.matches;
    let total: usize = matches.iter().map(|m| m.lines.len()).sum();

    if total == 0 {
        let mut text = format!("no matches found for pattern '{pattern}'");
        if output.truncated {
            text.push_str("\n[Search limit reached. Narrow the path or pattern before concluding there are no matches.]");
        }
        append_search_summary(&mut text, output);
        return Ok(text);
    }

    let mut text = String::new();
    for fm in matches {
        if fm.lines.is_empty() {
            continue;
        }
        text.push_str(&format!("{}:\n", fm.path));
        for (line_num, line) in &fm.lines {
            text.push_str(&format!("  {line_num}: {line}\n"));
        }
    }

    if output.truncated || total >= max_results {
        text.push_str(&format!(
            "\n... (showing first {total} matches, refine pattern for more or narrow the path)"
        ));
    }

    append_search_summary(&mut text, output);

    Ok(text)
}

fn append_search_summary(text: &mut String, output: &crate::search_engine::SearchOutput) {
    let stats = &output.stats;
    if stats.files_seen == 0
        && stats.files_searched == 0
        && stats.input_bytes == 0
        && stats.output_bytes == 0
        && stats.skipped_oversized == 0
        && stats.skipped_binary == 0
        && stats.skipped_budget == 0
        && stats.skipped_errors == 0
    {
        return;
    }

    text.push_str(&format!(
        "\n\nsearch summary: files_seen={}, files_searched={}, input_bytes={}, output_bytes={}, elapsed_ms={}",
        stats.files_seen,
        stats.files_searched,
        stats.input_bytes,
        stats.output_bytes,
        stats.elapsed_ms
    ));
    if stats.skipped_oversized > 0
        || stats.skipped_binary > 0
        || stats.skipped_budget > 0
        || stats.skipped_errors > 0
    {
        text.push_str(&format!(
            ", skipped_oversized={}, skipped_binary={}, skipped_budget={}, skipped_errors={}",
            stats.skipped_oversized,
            stats.skipped_binary,
            stats.skipped_budget,
            stats.skipped_errors
        ));
    }
}

/// Input parameters for the [`GlobTool`].
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct GlobInput {
    /// Glob pattern (e.g. `**/*.rs`, `src/**/*.ts`, `*.toml`).
    pub pattern: String,
    /// Base directory for the search. Defaults to workspace root.
    #[serde(default)]
    pub path: Option<String>,
}

/// A tool that finds files by name pattern using glob matching.
pub struct GlobTool {
    workspace_root: PathBuf,
}

impl GlobTool {
    pub fn new(workspace_root: PathBuf) -> Self {
        Self { workspace_root }
    }

    async fn execute_inner(
        &self,
        input: Value,
        authorizations: &[ToolExecutionAuthorization],
    ) -> Result<String, FileToolError> {
        let glob_input: GlobInput = serde_json::from_value(input)
            .map_err(|e| FileToolError::InvalidInput(e.to_string()))?;

        let canonical_root = self
            .workspace_root
            .canonicalize()
            .unwrap_or_else(|_| self.workspace_root.clone());

        let base_path = match &glob_input.path {
            Some(p) => resolve_authorized_path(
                &self.workspace_root,
                p,
                "glob",
                talos_core::tool::ToolNature::Read,
                authorizations,
            )?,
            None => canonical_root.clone(),
        };

        let full_pattern = base_path.join(&glob_input.pattern);
        let pattern_str = full_pattern.to_string_lossy().to_string();

        let opts = glob::MatchOptions {
            case_sensitive: true,
            require_literal_separator: false,
            require_literal_leading_dot: false,
        };

        let mut paths: Vec<String> = Vec::new();
        if let Some(root) = crate::file_tools::workspace_guard(&base_path, authorizations) {
            let pattern = glob::Pattern::new(&glob_input.pattern)
                .map_err(|e| FileToolError::InvalidInput(e.to_string()))?;
            let relative = base_path
                .strip_prefix(root.root())
                .map_err(|_| FileToolError::PathIdentityChanged)?;
            let max_depth = (!glob_input.pattern.contains("**")).then(|| {
                std::path::Path::new(&glob_input.pattern)
                    .components()
                    .count()
                    .max(1)
            });
            for file in root.files(relative, 10_000, true, max_depth)? {
                let path = root.root().join(&file);
                if pattern.matches_path_with(
                    path.strip_prefix(&base_path)
                        .map_err(|_| FileToolError::PathIdentityChanged)?,
                    opts,
                ) {
                    paths.push(crate::workspace_relative_display(&path, &canonical_root));
                }
            }
        } else {
            for entry in glob::glob_with(&pattern_str, opts)
                .map_err(|e| FileToolError::InvalidInput(format!("invalid glob pattern: {e}")))?
            {
                let path =
                    entry.map_err(|e| FileToolError::InvalidInput(format!("glob error: {e}")))?;
                let display_path = crate::workspace_relative_display(&path, &canonical_root);
                paths.push(display_path);
            }
        }

        if paths.is_empty() {
            return Ok(format!("no files matched pattern '{}'", glob_input.pattern));
        }

        paths.sort();

        let mut output = String::new();
        for p in &paths {
            output.push_str(p);
            output.push('\n');
        }
        output.push_str(&format!("\n{} file(s) matched", paths.len()));

        Ok(output)
    }
}

#[async_trait]
impl AgentTool for GlobTool {
    fn name(&self) -> &str {
        "glob"
    }

    fn description(&self) -> &str {
        "Find files by glob pattern (e.g. **/*.rs)"
    }

    fn parameters(&self) -> Value {
        tool_parameters!(GlobInput)
    }

    async fn execute(&self, input: Value) -> ToolResult {
        match self.execute_inner(input, &[]).await {
            Ok(content) => ToolResult::success(content),
            Err(e) => ToolResult::error(e.to_string()),
        }
    }

    async fn execute_authorized(
        &self,
        input: Value,
        authorizations: &[ToolExecutionAuthorization],
    ) -> ToolResult {
        match self.execute_inner(input, authorizations).await {
            Ok(content) => ToolResult::success(content),
            Err(e) => ToolResult::error(e.to_string()),
        }
    }

    fn is_read_only(&self) -> bool {
        true
    }
    fn family(&self) -> ToolFamily {
        ToolFamily::Search
    }
    fn is_always_on(&self) -> bool {
        true
    }
    fn summary_fields(&self) -> &'static [&'static str] {
        &["pattern", "path"]
    }
}

#[cfg(test)]
#[allow(warnings)]
mod grep_tool_tests {
    use super::*;
    use serde_json::json;
    use std::fs;

    fn make_workspace() -> tempfile::TempDir {
        let dir = tempfile::tempdir().expect("operation should succeed");
        fs::write(dir.path().join("a.rs"), "fn hello() {}\nfn world() {}\n")
            .expect("operation should succeed");
        fs::write(dir.path().join("b.txt"), "hello world\nfoo bar\n")
            .expect("operation should succeed");
        fs::create_dir_all(dir.path().join("sub")).expect("operation should succeed");
        fs::write(
            dir.path().join("sub/c.rs"),
            "hello from sub\nanother line\n",
        )
        .expect("operation should succeed");
        dir
    }

    #[tokio::test]
    async fn test_grep_basic_match() {
        let dir = make_workspace();
        let tool = GrepTool::new(dir.path().to_path_buf());
        let result = tool.execute(json!({ "pattern": "hello" })).await;

        assert!(!result.is_error);
        assert!(result.content.contains("a.rs:"));
        assert!(result.content.contains("b.txt:"));
        assert!(result.content.contains("sub/c.rs:"));
        assert!(result.content.contains("  1:"));
    }

    #[tokio::test]
    async fn test_grep_regex_pattern() {
        let dir = make_workspace();
        let tool = GrepTool::new(dir.path().to_path_buf());
        let result = tool.execute(json!({ "pattern": "fn \\w+\\(\\)" })).await;

        assert!(!result.is_error);
        assert!(result.content.contains("a.rs:"));
        assert!(result.content.contains("  1: fn hello()"));
        assert!(result.content.contains("  2: fn world()"));
        assert!(!result.content.contains("b.txt"));
    }

    #[tokio::test]
    async fn test_grep_include_filter() {
        let dir = make_workspace();
        let tool = GrepTool::new(dir.path().to_path_buf());
        let result = tool
            .execute(json!({ "pattern": "hello", "include": "*.rs" }))
            .await;

        assert!(!result.is_error);
        assert!(result.content.contains("a.rs:"));
        assert!(result.content.contains("sub/c.rs:"));
        assert!(!result.content.contains("b.txt"));
    }

    #[tokio::test]
    async fn test_grep_single_file() {
        let dir = make_workspace();
        let tool = GrepTool::new(dir.path().to_path_buf());
        let result = tool
            .execute(json!({ "pattern": "foo", "path": "b.txt" }))
            .await;

        assert!(!result.is_error);
        assert!(result.content.contains("b.txt:"));
        assert!(result.content.contains("2: foo bar"));
    }

    #[tokio::test]
    async fn test_grep_no_match() {
        let dir = make_workspace();
        let tool = GrepTool::new(dir.path().to_path_buf());
        let result = tool
            .execute(json!({ "pattern": "nonexistent_pattern_xyz" }))
            .await;

        assert!(!result.is_error);
        assert!(result.content.contains("no matches"));
    }

    #[tokio::test]
    async fn test_grep_max_results() {
        let dir = make_workspace();
        let tool = GrepTool::new(dir.path().to_path_buf());
        let result = tool
            .execute(json!({ "pattern": "hello", "max_results": 1 }))
            .await;

        assert!(!result.is_error);
        let match_count = result
            .content
            .lines()
            .filter(|l| l.trim_start().starts_with("1: "))
            .count();
        assert_eq!(match_count, 1);
        assert!(result.content.contains("showing first 1"));
        assert!(result.content.contains("narrow the path"));
    }

    #[tokio::test]
    async fn test_grep_invalid_regex() {
        let dir = make_workspace();
        let tool = GrepTool::new(dir.path().to_path_buf());
        let result = tool.execute(json!({ "pattern": "[invalid" })).await;

        assert!(result.is_error);
        assert!(result.content.contains("invalid regex"));
    }

    #[tokio::test]
    async fn test_grep_skips_hidden_dirs() {
        let dir = tempfile::tempdir().expect("operation should succeed");
        fs::write(dir.path().join("visible.txt"), "target_text\n")
            .expect("operation should succeed");
        fs::create_dir_all(dir.path().join(".hidden")).expect("operation should succeed");
        fs::write(dir.path().join(".hidden/secret.txt"), "target_text\n")
            .expect("operation should succeed");

        let tool = GrepTool::new(dir.path().to_path_buf());
        let result = tool.execute(json!({ "pattern": "target_text" })).await;

        assert!(!result.is_error);
        assert!(result.content.contains("visible.txt"));
        assert!(!result.content.contains(".hidden"));
    }

    #[tokio::test]
    async fn test_grep_path_not_found() {
        let dir = make_workspace();
        let tool = GrepTool::new(dir.path().to_path_buf());
        let result = tool
            .execute(json!({ "pattern": "hello", "path": "nonexistent_dir" }))
            .await;

        assert!(result.is_error);
    }

    #[tokio::test]
    async fn test_grep_path_escape_rejected() {
        let dir = make_workspace();
        let outside = tempfile::NamedTempFile::new().expect("operation should succeed");
        fs::write(outside.path(), "hello outside\n").expect("operation should succeed");
        let outside_name = outside
            .path()
            .file_name()
            .expect("operation should succeed")
            .to_string_lossy()
            .to_string();
        let tool = GrepTool::new(dir.path().to_path_buf());
        let result = tool
            .execute(json!({ "pattern": "hello", "path": format!("../{outside_name}") }))
            .await;

        assert!(result.is_error);
        assert!(result.content.contains("path escapes workspace root"));
    }

    #[tokio::test]
    async fn test_grep_reports_oversized_skip_summary() {
        let dir = tempfile::tempdir().expect("operation should succeed");
        fs::write(
            dir.path().join("large.txt"),
            vec![b'x'; 10 * 1024 * 1024 + 1],
        )
        .expect("operation should succeed");

        let tool = GrepTool::new(dir.path().to_path_buf());
        let result = tool.execute(json!({ "pattern": "needle" })).await;

        assert!(!result.is_error);
        assert!(result.content.contains("no matches"));
        assert!(result.content.contains("search summary:"));
        assert!(result.content.contains("skipped_oversized=1"));
    }

    #[tokio::test]
    async fn test_grep_reports_binary_skip_summary() {
        let dir = tempfile::tempdir().expect("operation should succeed");
        fs::write(dir.path().join("binary.txt"), b"before\0needle after\n")
            .expect("operation should succeed");

        let tool = GrepTool::new(dir.path().to_path_buf());
        let result = tool.execute(json!({ "pattern": "needle" })).await;

        assert!(!result.is_error);
        assert!(result.content.contains("no matches"));
        assert!(result.content.contains("search summary:"));
        assert!(result.content.contains("skipped_binary=1"));
    }

    #[test]
    fn test_grep_tool_is_read_only() {
        let tool = GrepTool::new(PathBuf::from("."));
        assert!(tool.is_read_only());
    }
}

#[cfg(test)]
#[allow(warnings)]
mod glob_tool_tests {
    use super::*;
    use serde_json::json;
    use std::fs;

    fn make_workspace() -> tempfile::TempDir {
        let dir = tempfile::tempdir().expect("operation should succeed");
        fs::write(dir.path().join("main.rs"), "fn main() {}\n").expect("operation should succeed");
        fs::write(dir.path().join("lib.rs"), "pub fn lib() {}\n")
            .expect("operation should succeed");
        fs::write(dir.path().join("Cargo.toml"), "[package]\n").expect("operation should succeed");
        fs::create_dir_all(dir.path().join("src")).expect("operation should succeed");
        fs::write(dir.path().join("src/mod.rs"), "pub mod sub;\n")
            .expect("operation should succeed");
        fs::create_dir_all(dir.path().join("tests")).expect("operation should succeed");
        fs::write(
            dir.path().join("tests/integration.rs"),
            "#[test]\nfn test() {}\n",
        )
        .expect("operation should succeed");
        dir
    }

    #[tokio::test]
    async fn test_glob_recursive_rs() {
        let dir = make_workspace();
        let tool = GlobTool::new(dir.path().to_path_buf());
        let result = tool.execute(json!({ "pattern": "**/*.rs" })).await;

        assert!(!result.is_error);
        assert!(result.content.contains("main.rs"));
        assert!(result.content.contains("lib.rs"));
        assert!(result.content.contains("src/mod.rs"));
        assert!(result.content.contains("tests/integration.rs"));
        assert!(!result.content.contains("Cargo.toml"));
    }

    #[tokio::test]
    async fn test_glob_top_level_pattern() {
        let dir = make_workspace();
        let tool = GlobTool::new(dir.path().to_path_buf());
        let result = tool.execute(json!({ "pattern": "*.rs" })).await;

        assert!(!result.is_error);
        assert!(result.content.contains("main.rs"));
        assert!(result.content.contains("lib.rs"));
        assert!(!result.content.contains("src/mod.rs"));
    }

    #[tokio::test]
    async fn test_glob_toml_files() {
        let dir = make_workspace();
        let tool = GlobTool::new(dir.path().to_path_buf());
        let result = tool.execute(json!({ "pattern": "*.toml" })).await;

        assert!(!result.is_error);
        assert!(result.content.contains("Cargo.toml"));
        assert!(!result.content.contains(".rs"));
    }

    #[tokio::test]
    async fn test_glob_specific_dir() {
        let dir = make_workspace();
        let tool = GlobTool::new(dir.path().to_path_buf());
        let result = tool.execute(json!({ "pattern": "src/**/*.rs" })).await;

        assert!(!result.is_error);
        assert!(result.content.contains("src/mod.rs"));
        assert!(!result.content.contains("main.rs"));
    }

    #[tokio::test]
    async fn test_glob_no_match() {
        let dir = make_workspace();
        let tool = GlobTool::new(dir.path().to_path_buf());
        let result = tool.execute(json!({ "pattern": "**/*.py" })).await;

        assert!(!result.is_error);
        assert!(result.content.contains("no files matched"));
    }

    #[tokio::test]
    async fn test_glob_with_path_param() {
        let dir = make_workspace();
        let tool = GlobTool::new(dir.path().to_path_buf());
        let result = tool
            .execute(json!({ "pattern": "*.rs", "path": "src" }))
            .await;

        assert!(!result.is_error);
        assert!(result.content.contains("mod.rs"));
        assert!(!result.content.contains("main.rs"));
    }

    #[tokio::test]
    async fn test_glob_file_count() {
        let dir = make_workspace();
        let tool = GlobTool::new(dir.path().to_path_buf());
        let result = tool.execute(json!({ "pattern": "**/*.rs" })).await;

        assert!(!result.is_error);
        assert!(result.content.contains("4 file(s) matched"));
    }

    #[test]
    fn test_glob_tool_is_read_only() {
        let tool = GlobTool::new(PathBuf::from("."));
        assert!(tool.is_read_only());
    }
}
