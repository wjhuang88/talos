use std::path::PathBuf;

use async_trait::async_trait;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use talos_core::tool::{AgentTool, ToolExecutionAuthorization, ToolFamily, ToolNature, ToolResult};
use talos_core::tool_parameters;

use super::{FileSnapshotRegistry, FileToolError, is_binary_file, resolve_authorized_path};

/// Extra model parameters live outside the public Rust ReadInput.
#[derive(Deserialize, JsonSchema)]
struct PageRequest {
    #[serde(flatten)]
    range: ReadInput,
    /// Revision from the previous page. Supply with the returned offset.
    #[serde(default)]
    revision: Option<String>,
    /// Zero-based UTF-8 byte position in the line at offset, for long lines only.
    #[serde(default)]
    byte_offset: Option<usize>,
}

const PAGE_BYTES: usize = 4000;
const NOTICE_BYTES: usize = 384;

fn continuation(remaining: usize, offset: usize, byte_offset: usize, revision: &str) -> String {
    let mut args = serde_json::json!({"offset":offset, "revision":revision});
    if byte_offset != 0 {
        args["byte_offset"] = byte_offset.into();
    }
    format!(
        "\n... ({remaining} more lines, use offset={offset} with the same path)\n[continue read {args}]"
    )
}

fn fragment(
    line: &str,
    index: usize,
    start: usize,
    count: usize,
    revision: &str,
) -> Result<String, FileToolError> {
    if start >= line.len() || !line.is_char_boundary(start) {
        return Err(FileToolError::InvalidInput(
            "Invalid continuation byte position".into(),
        ));
    }
    let end = line.floor_char_boundary(
        start
            .saturating_add(PAGE_BYTES - NOTICE_BYTES)
            .min(line.len()),
    );
    let mut result = format!(
        "[fragment of line {}, UTF-8 bytes {start}..{end} of {}, no edit anchor]\n{}\n",
        index + 1,
        line.len(),
        &line[start..end]
    );
    let (next, byte) = if end == line.len() {
        (index + 1, 0)
    } else {
        (index, end)
    };
    if next < count {
        result.push_str(&continuation(count - next, next, byte, revision));
    }
    Ok(result)
}

/// Input parameters for the [`ReadTool`].
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ReadInput {
    pub path: String,
    /// Starting line number (1-based). Prefer `offset` for new code.
    #[serde(default)]
    #[schemars(range(min = 1))]
    pub start_line: Option<u32>,
    /// Ending line number (1-based, inclusive). Prefer `limit` for new code.
    #[serde(default)]
    #[schemars(range(min = 1))]
    pub end_line: Option<u32>,
    /// 0-based line offset for pagination. `offset=0` starts at line 1.
    /// Takes precedence over `start_line`/`end_line` when specified.
    #[serde(default)]
    #[schemars(range(min = 0))]
    pub offset: Option<u32>,
    /// Maximum number of lines to return. Defaults to 2000 when `offset` is set.
    /// Takes precedence over `start_line`/`end_line` when specified.
    #[serde(default)]
    #[schemars(range(min = 1))]
    pub limit: Option<u32>,
}

/// A tool that reads file content with optional line range support.
pub struct ReadTool {
    workspace_root: PathBuf,
    snapshots: Option<FileSnapshotRegistry>,
}

impl ReadTool {
    pub fn new(workspace_root: PathBuf) -> Self {
        Self {
            workspace_root,
            snapshots: None,
        }
    }

    /// Creates a read tool that emits compact model-private line anchors.
    #[must_use]
    pub fn with_snapshot_registry(
        workspace_root: PathBuf,
        snapshots: FileSnapshotRegistry,
    ) -> Self {
        Self {
            workspace_root,
            snapshots: Some(snapshots),
        }
    }

    async fn execute_inner(
        &self,
        input: Value,
        authorizations: &[ToolExecutionAuthorization],
    ) -> Result<String, FileToolError> {
        let request: PageRequest = serde_json::from_value(input)
            .map_err(|e| FileToolError::InvalidInput(e.to_string()))?;

        let PageRequest {
            range: read_input,
            revision,
            byte_offset,
        } = request;
        if revision.is_some() && read_input.offset.is_none()
            || read_input.limit == Some(0)
            || (byte_offset.is_some() && (revision.is_none() || read_input.offset.is_none()))
        {
            return Err(FileToolError::InvalidInput(
                "Use a positive limit and continue fragments with offset and revision".into(),
            ));
        }
        let path = resolve_authorized_path(
            &self.workspace_root,
            &read_input.path,
            "read",
            ToolNature::Read,
            authorizations,
        )?;

        if !path.exists() {
            return Err(FileToolError::FileNotFound(read_input.path));
        }

        let content = if let Some(bytes) = super::workspace_read(&path, authorizations, u64::MAX)? {
            if bytes.iter().take(8192).any(|byte| *byte == 0) {
                return Err(FileToolError::BinaryFile(read_input.path));
            }
            String::from_utf8(bytes)
                .map_err(|_| FileToolError::BinaryFile(read_input.path.clone()))?
        } else {
            if is_binary_file(&path)? {
                return Err(FileToolError::BinaryFile(read_input.path));
            }
            tokio::fs::read_to_string(&path).await?
        };
        let current = std::cell::LazyCell::new(|| {
            use sha2::{Digest, Sha256};
            let mut hash = Sha256::new();
            hash.update(path.as_os_str().as_encoded_bytes());
            hash.update([0]);
            hash.update(content.as_bytes());
            hash.finalize()
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect::<String>()
        });
        if revision.as_ref().is_some_and(|prior| prior != &*current) {
            return Err(FileToolError::FileRevisionMismatch);
        }
        let lines: Vec<_> = content.lines().collect();
        let total_lines = lines.len();

        let (start, max_lines) = if read_input.offset.is_some() || read_input.limit.is_some() {
            let offset = read_input.offset.unwrap_or(0) as usize;
            let limit = read_input.limit.unwrap_or(2000) as usize;
            (offset, limit)
        } else if read_input.start_line.is_some() || read_input.end_line.is_some() {
            let start = read_input.start_line.unwrap_or(1).saturating_sub(1) as usize;
            let end = match read_input.end_line {
                Some(e) => e as usize,
                None => lines.len(),
            };
            if start > end {
                return Err(FileToolError::InvalidLineRange {
                    start: read_input.start_line.unwrap_or(1),
                    end: read_input.end_line.unwrap_or(lines.len() as u32),
                });
            }
            (start, end.saturating_sub(start))
        } else {
            (0, lines.len())
        };

        let start = start.min(total_lines);
        let end = start.saturating_add(max_lines).min(total_lines);
        if let Some(byte) = byte_offset {
            let line = lines
                .get(start)
                .ok_or_else(|| FileToolError::InvalidInput("Invalid continuation line".into()))?;
            return fragment(line, start, byte, total_lines, &current);
        }
        let numbered = total_lines > 50
            || read_input.offset.is_some()
            || read_input.limit.is_some()
            || read_input.start_line.is_some()
            || read_input.end_line.is_some();
        let snapshot = match &self.snapshots {
            Some(registry) => match registry.capture(&path, content.as_bytes()) {
                Ok(snapshot) => Some(snapshot),
                Err(FileToolError::SnapshotLimit(_)) => None,
                Err(error) => return Err(error),
            },
            None => None,
        };
        let mut output = String::new();
        if let Some((id, _)) = &snapshot {
            output.push_str(&format!("[snapshot:{id}]\n"));
        }
        for (i, line) in lines.iter().enumerate().take(end).skip(start) {
            let prefix = if let Some((_, codes)) = &snapshot {
                format!("{}:{}|", i + 1, codes[i])
            } else if numbered {
                format!("{}: ", i + 1)
            } else {
                String::new()
            };
            let needed = output.len() + prefix.len() + line.len() + 1;
            if needed > PAGE_BYTES
                || (i + 1 < total_lines
                    && needed > PAGE_BYTES - NOTICE_BYTES
                    && needed + continuation(total_lines - i - 1, i + 1, 0, &current).len()
                        > PAGE_BYTES)
            {
                if i == start {
                    return fragment(line, i, 0, total_lines, &current);
                }
                output.push_str(&continuation(total_lines - i, i, 0, &current));
                return Ok(output);
            }
            output.push_str(&prefix);
            output.push_str(line);
            output.push('\n');
        }
        if end < total_lines {
            output.push_str(&continuation(total_lines - end, end, 0, &current));
        }
        Ok(output)
    }
}

#[async_trait]
impl AgentTool for ReadTool {
    fn name(&self) -> &str {
        "read"
    }

    fn description(&self) -> &str {
        if self.snapshots.is_some() {
            "Read file content with compact line:hh anchors and a transient snapshot id for precise edit calls. Anchors work for a one-line file without a trailing newline; replacing that line preserves the absence of a final newline. Follow [continue read] with the same path and returned fields. Fragments have no edit anchors."
        } else {
            "Read file content with optional line range or offset/limit pagination. Follow [continue read] with the same path and returned fields."
        }
    }

    fn parameters(&self) -> Value {
        tool_parameters!(PageRequest)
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
        ToolFamily::File
    }
    fn is_always_on(&self) -> bool {
        true
    }
    fn summary_fields(&self) -> &'static [&'static str] {
        &["path"]
    }

    fn recovery_projection(&self, result: &talos_core::tool::ToolResult) -> Option<String> {
        // Snapshot IDs and anchors are transient edit capabilities. Recovery may
        // expose only the same ordinary numbered text allowed in the transcript.
        Some(self.project_result(result).persistence_content)
    }

    fn project_result(
        &self,
        result: &talos_core::tool::ToolResult,
    ) -> talos_core::tool::ToolResultProjection {
        if !result.is_error && result.content.starts_with("[snapshot:") {
            let mut sanitized = String::new();
            for line in result.content.lines().skip(1) {
                let ordinary = line
                    .split_once('|')
                    .and_then(|(reference, content)| {
                        reference.split_once(':').and_then(|(number, code)| {
                            (number.bytes().all(|byte| byte.is_ascii_digit())
                                && code.len() == 2
                                && code.bytes().all(|byte| byte.is_ascii_hexdigit()))
                            .then(|| format!("{number}: {content}"))
                        })
                    })
                    .unwrap_or_else(|| line.to_string());
                sanitized.push_str(&ordinary);
                sanitized.push('\n');
            }
            talos_core::tool::ToolResultProjection {
                model_content: result.content.clone(),
                display_content: sanitized.clone(),
                persistence_content: sanitized,
            }
        } else {
            talos_core::tool::ToolResultProjection::shared(result.content.clone())
        }
    }

    fn model_private_tokens(&self, result: &talos_core::tool::ToolResult) -> Vec<String> {
        if self.snapshots.is_none() || result.is_error {
            return Vec::new();
        }
        let mut lines = result.content.lines();
        let Some(id) = lines
            .next()
            .and_then(|header| {
                header
                    .strip_prefix("[snapshot:")
                    .and_then(|value| value.strip_suffix(']'))
            })
            .filter(|id| !id.is_empty() && id.bytes().all(|byte| byte.is_ascii_alphanumeric()))
        else {
            return Vec::new();
        };
        // The handle itself is private as well as its display header. Restrict
        // the bare-token form to the registry's `s<8-hex><base36>` shape so
        // ordinary prose is never treated as a snapshot identifier.
        let handle_is_valid = id.len() >= 10
            && id.starts_with('s')
            && id[1..9].bytes().all(|byte| byte.is_ascii_hexdigit())
            && id[9..].bytes().all(|byte| byte.is_ascii_alphanumeric());
        let mut tokens = vec![format!("[snapshot:{id}]")];
        if handle_is_valid {
            tokens.push(id.to_owned());
        }
        for line in lines {
            if let Some((anchor, _)) = line.split_once('|')
                && let Some((number, code)) = anchor.split_once(':')
                && !number.is_empty()
                && number.bytes().all(|byte| byte.is_ascii_digit())
                && code.len() == 2
                && code.bytes().all(|byte| byte.is_ascii_hexdigit())
            {
                tokens.push(anchor.to_owned());
                tokens.push(format!("{anchor}|"));
            }
        }
        tokens
    }
}

#[cfg(test)]
mod continuation_tests {
    use super::*;
    use serde_json::json;

    // Consume only the next argument string seen by the model.
    fn next(text: &str) -> Option<Value> {
        text.lines()
            .last()?
            .strip_prefix("[continue read ")?
            .strip_suffix(']')
            .map(|s| serde_json::from_str(s).expect("cursor JSON"))
    }

    #[tokio::test]
    async fn page_samples() {
        for suffix in ["example", "示例文本"] {
            let dir = tempfile::tempdir().expect("workspace");
            let tool =
                ReadTool::with_snapshot_registry(dir.path().into(), FileSnapshotRegistry::new());
            let expected: Vec<_> = (0..2500)
                .map(|i| format!("ROW{i:04} {}", suffix.repeat(4)))
                .collect();
            std::fs::write(dir.path().join("input"), expected.join("\r\n")).expect("fixture");
            let mut input = json!({"path":"input","offset":0,"limit":2000});
            let mut done = 0;
            for _ in 0..100 {
                let result = tool.execute(input).await;
                assert!(!result.is_error, "{}", result.content);
                assert!(
                    result.content.len() <= 4000,
                    "oversize {}",
                    result.content.len()
                );
                let previous = done;
                for (refno, text) in result.content.lines().filter_map(|s| s.split_once('|')) {
                    assert_eq!(
                        refno.split_once(':').expect("anchor").0,
                        (done + 1).to_string()
                    );
                    assert_eq!(text, expected[done]);
                    done += 1;
                }
                assert!(done > previous);
                let Some(mut args) = next(&result.content) else {
                    break;
                };
                assert_eq!(args["offset"], done);
                args["path"] = json!("input");
                input = args;
            }
            assert_eq!(done, expected.len());
        }
    }

    #[tokio::test]
    async fn long_line_changed_and_invalid_cursor() {
        let dir = tempfile::tempdir().expect("workspace");
        let tool = ReadTool::with_snapshot_registry(dir.path().into(), FileSnapshotRegistry::new());
        let path = dir.path().join("file");
        let data = "A😃中".repeat(1600) + "FINAL_MARKER";
        std::fs::write(&path, &data).expect("fixture");
        let mut all = String::new();
        let mut input = json!({"path":"file","limit":1});
        let mut cursor = None;
        for _ in 0..8 {
            let result = tool.execute(input).await;
            assert!(!result.is_error, "{}", result.content);
            assert!(!result.content.contains("[snapshot:"));
            assert!(result.content.len() <= 4000);
            assert!(result.content.starts_with("[fragment "));
            all.push_str(result.content.lines().nth(1).expect("data"));
            let Some(mut args) = next(&result.content) else {
                break;
            };
            assert_eq!(args["byte_offset"], all.len());
            args["path"] = json!("file");
            cursor = Some(args.clone());
            input = args;
        }
        assert_eq!(data, all);
        let mut input = cursor.expect("first page cut");
        std::fs::write(dir.path().join("copy"), &data).expect("same text elsewhere");
        let mut other = input.clone();
        other["path"] = json!("copy");
        assert!(
            tool.execute(other)
                .await
                .content
                .contains("FILE_REV_MISMATCH")
        );
        input["byte_offset"] = json!(2);
        assert!(tool.execute(input.clone()).await.is_error);
        input["byte_offset"] = json!(1);
        std::fs::write(&path, data + "!").expect("change");
        assert!(
            tool.execute(input)
                .await
                .content
                .contains("FILE_REV_MISMATCH")
        );
    }

    #[tokio::test]
    async fn boundaries_and_legacy_queries() {
        let dir = tempfile::tempdir().expect("workspace");
        let path = dir.path().join("file");
        let tool = ReadTool::new(dir.path().into());
        assert!(tool.parameters()["properties"]["revision"].is_object());
        for size in [0, 3998, 3999, 4000] {
            let data = "x".repeat(size);
            std::fs::write(&path, &data).expect("fixture");
            let res = tool.execute(json!({"path":"file"})).await;
            assert!(!res.is_error);
            assert!(res.content.len() <= 4000);
            if size < 4000 {
                assert_eq!(res.content.trim_end(), data);
            } else {
                assert_eq!(next(&res.content).expect("cursor")["offset"], 0);
            }
        }
        std::fs::write(&path, "a\r\n\r\nb\nc").expect("fixture");
        let res = tool
            .execute(json!({"path":"file","start_line":2,"end_line":3}))
            .await;
        assert!(res.content.starts_with("2: \n3: b\n"));
        assert_eq!(next(&res.content).expect("cursor")["offset"], 3);
        let last = tool
            .execute(json!({"path":"file","offset":3,"limit":1}))
            .await;
        assert_eq!(last.content, "4: c\n");
        let invalid = tool
            .execute(json!({"path":"file","offset":0,"byte_offset":3}))
            .await;
        assert!(invalid.is_error);
    }
}
