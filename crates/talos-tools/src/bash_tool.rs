//! Bash tool for shell command execution.

#[cfg(any(windows, test))]
pub(crate) mod native_text;

#[cfg(windows)]
use native_text::{NativeText, PythonIo};
use std::path::PathBuf;
#[cfg(not(any(unix, windows)))]
use std::process::Stdio;
use std::time::Duration;
use std::{
    collections::hash_map::DefaultHasher,
    hash::{Hash, Hasher},
};

use async_trait::async_trait;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;
#[cfg(any(unix, windows))]
use talos_core::background_job::BackgroundJobRequest;
use talos_core::background_job::{BackgroundJobPermit, ToolExecutionAdmission};
use talos_core::tool::{
    AgentTool, ToolExecutionAuthorization, ToolExecutionOutput, ToolFamily, ToolNature,
    ToolPermissionFacet, ToolResourceKind, ToolResult,
};
use thiserror::Error;
#[cfg(not(any(unix, windows)))]
use tokio::io::{AsyncBufReadExt, BufReader};
#[cfg(not(windows))]
use tokio::process::Command;

/// Errors that can occur during bash tool execution.
#[derive(Debug, Error)]
pub enum BashError {
    /// The input does not conform to the expected schema.
    #[error("invalid bash input: {0}")]
    InvalidInput(String),
}

/// Input parameters for the [`BashTool`].
#[derive(Debug, Deserialize, JsonSchema)]
pub struct BashInput {
    /// The shell command to execute.
    pub command: String,
    /// Per-process memory policy in MiB (64..=65536); omission uses 2048 MiB.
    #[serde(default, deserialize_with = "crate::process_memory::deserialize_limit")]
    #[schemars(with = "u64", range(min = 64, max = 65536))]
    pub memory_limit_mib: Option<u64>,
    /// Optional timeout in seconds. Clamped to [1, 600]. Defaults to 120 if omitted.
    #[serde(default)]
    #[schemars(range(min = 1, max = 600))]
    pub timeout_secs: Option<u64>,
    /// Starts one supervised live-session job instead of waiting for completion.
    #[serde(default)]
    pub background: bool,
}

/// A tool that executes commands via PowerShell on Windows and `sh -c` elsewhere.
///
/// Commands are run with a configurable timeout and working directory.
/// Output is captured from both stdout and stderr.
pub struct BashTool {
    #[cfg(feature = "git")]
    worktrees: Option<std::sync::Arc<crate::session_worktrees::SessionWorktrees>>,
    working_dir: PathBuf,
    working_dir_identity: Option<String>,
    timeout: Duration,
    #[cfg(unix)]
    executor: talos_sandbox::OwnedCommandExecutor,
    #[cfg(windows)]
    python_io: PythonIo,
    #[cfg(windows)]
    executor: crate::process_boundary::windows_foreground::OwnedCommandExecutor,
}

// Each pipe has its own incomplete line so UTF-8 sequences cannot be split by
// a chunk boundary or by output arriving from the other pipe.
#[derive(Default)]
struct ShellOutputLine {
    pending: Vec<u8>,
}

impl ShellOutputLine {
    fn push(&mut self, bytes: &[u8], output: &mut String) {
        for segment in bytes.split_inclusive(|byte| *byte == b'\n') {
            self.pending.extend_from_slice(segment);
            if self.pending.last() == Some(&b'\n') {
                self.pending.pop();
                if self.pending.last() == Some(&b'\r') {
                    self.pending.pop();
                }
                self.finish(output);
            }
        }
    }

    fn finish(&mut self, output: &mut String) {
        output.push_str(&String::from_utf8_lossy(&self.pending));
        output.push('\n');
        self.pending.clear();
    }

    fn flush(&mut self, output: &mut String) {
        if !self.pending.is_empty() {
            self.finish(output);
        }
    }
}

#[cfg(any(unix, windows))]
fn append_stream(output: &mut String, name: &str, stream: &talos_sandbox::CapturedStream) -> usize {
    let mut lines = ShellOutputLine::default();
    append_parts(
        output,
        name,
        stream.bytes().len(),
        stream.text_parts(),
        |text, bytes| {
            lines.push(bytes, text);
            lines.flush(text);
        },
    )
}

#[cfg(any(unix, windows))]
fn append_parts(
    output: &mut String,
    name: &str,
    retained: usize,
    (head, tail, lost): (&[u8], &[u8], usize),
    mut append: impl FnMut(&mut String, &[u8]),
) -> usize {
    append(output, head);
    if lost > 0 {
        output.push_str(&format!(
            "[{name} truncated at {retained} bytes] [{lost} bytes lost during capture]\n"
        ));
        append(output, tail);
    }
    lost
}

#[cfg(any(unix, windows))]
fn render_shell(
    command: &str,
    evidence: &str,
    captured: talos_sandbox::CapturedCommand,
    #[cfg(windows)] gbk: [Option<native_text::gbk::Trim>; 2],
    memory: crate::process_memory::ProcessMemoryPolicy,
) -> ToolResult {
    let timed_out = captured.timed_out;
    let mut output = format!("$ {command}\n{evidence}\n");
    let label_streams =
        output.len() + captured.stdout.bytes().len() + captured.stderr.bytes().len() > 3000;
    // The shell adds its memory annotation before the two streams. Use the
    // actual annotation size so multiline commands cannot affect our ranges.
    let offset = memory.describe().len() + 1;
    let mut append = |name: &str, stream: &talos_sandbox::CapturedStream| {
        if label_streams {
            output.push_str(&format!("\n{name} ({} bytes):\n", stream.total_bytes()));
        }
        let start = output.len();
        #[cfg(windows)]
        let lost = if let Some(trim) = gbk[usize::from(name == "stderr")] {
            trim.append(&mut output, name, stream)
        } else {
            append_stream(&mut output, name, stream)
        };
        #[cfg(not(windows))]
        let lost = append_stream(&mut output, name, stream);
        ((start + offset)..(output.len() + offset), lost)
    };
    let (stdout, out_lost) = append("stdout", &captured.stdout);
    let (stderr, err_lost) = append("stderr", &captured.stderr);
    let code = captured.status.code().unwrap_or(-1);
    talos_sandbox::record_command_steps(vec![talos_sandbox::CommandStep {
        pipe: None,
        index: 0,
        exit_code: (!timed_out).then_some(code),
        timed_out,
        stdout,
        stderr,
        lost: [out_lost, err_lost],
    }]);
    #[cfg(windows)]
    output.push_str("PowerShell (native exit: unknown) ");
    if timed_out {
        output.push_str("[timeout]");
        return ToolResult::error(output);
    }
    output.push_str(&format!("[exit {code}]"));
    if is_expected_exit_code(command, code) {
        ToolResult::success(output)
    } else {
        ToolResult::error(output)
    }
}

fn directory_identity(path: &std::path::Path) -> Option<String> {
    let canonical = path.canonicalize().ok()?;
    let metadata = std::fs::metadata(&canonical).ok()?;
    if !metadata.is_dir() {
        return None;
    }
    #[cfg(unix)]
    let mut value = canonical.to_string_lossy().into_owned();
    #[cfg(not(unix))]
    let value = canonical.to_string_lossy().into_owned();
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        value.push_str(&format!(":{}:{}", metadata.dev(), metadata.ino()));
    }
    Some(value)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BashCommandClass {
    ReadOnlyInspection,
    ValidationBuild,
    PackageManagerOrNetwork,
    WriteOrMutating,
    ComplexShell,
}

#[cfg(windows)]
const SHELL_TOOL_NAME: &str = "powershell";
#[cfg(not(windows))]
const SHELL_TOOL_NAME: &str = "bash";

#[cfg(not(windows))]
fn platform_shell_command(command: &str) -> Command {
    #[cfg(windows)]
    let mut cmd = {
        let mut cmd = Command::new("powershell.exe");
        cmd.args(["-NoLogo", "-NoProfile", "-NonInteractive", "-Command"])
            .arg(command);
        cmd
    };

    #[cfg(not(windows))]
    let mut cmd = {
        let mut cmd = Command::new("sh");
        cmd.arg("-c").arg(command);
        cmd
    };

    for name in talos_sandbox::hardening::ProcessHardening::dangerous_env_var_names() {
        cmd.env_remove(name);
    }
    cmd
}

impl BashCommandClass {
    fn as_str(self) -> &'static str {
        match self {
            Self::ReadOnlyInspection => "read_only_inspection",
            Self::ValidationBuild => "validation_build",
            Self::PackageManagerOrNetwork => "package_manager_or_network",
            Self::WriteOrMutating => "write_or_mutating",
            Self::ComplexShell => "complex_shell",
        }
    }
}

impl BashTool {
    /// Creates a new `BashTool` with the given working directory.
    ///
    /// The default timeout is 120 seconds.
    pub fn new(working_dir: PathBuf) -> Self {
        Self {
            #[cfg(feature = "git")]
            worktrees: None,
            working_dir_identity: directory_identity(&working_dir),
            working_dir,
            timeout: Duration::from_secs(120),
            #[cfg(unix)]
            executor: talos_sandbox::OwnedCommandExecutor::default(),
            #[cfg(windows)]
            python_io: PythonIo::from_env(std::env::var_os("PYTHONIOENCODING").as_deref()),
            #[cfg(windows)]
            executor: crate::process_boundary::windows_foreground::OwnedCommandExecutor::default(),
        }
    }

    /// Binds verified worktree creation to the host's current logical Session.
    #[cfg(feature = "git")]
    #[must_use]
    pub fn with_session_worktrees(
        mut self,
        host: std::sync::Arc<crate::session_worktrees::SessionWorktrees>,
    ) -> Self {
        self.worktrees = Some(host);
        self
    }

    /// Sets a custom timeout for command execution.
    #[must_use]
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Returns the working directory for this tool.
    pub fn working_dir(&self) -> &PathBuf {
        &self.working_dir
    }

    /// Returns the timeout duration for this tool.
    pub fn timeout(&self) -> Duration {
        self.timeout
    }

    fn permission_resource_for_command(&self, command: &str) -> String {
        bash_permission_resource(command, &self.working_dir)
    }

    // Keep the decision stable across approval, execution and continuation.
    // The launcher checks it against the final child environment snapshot.
    #[cfg(windows)]
    fn native_text(&self, input: &Value) -> NativeText {
        if input.get("background").and_then(Value::as_bool) == Some(true) {
            return NativeText::System;
        }
        #[cfg(feature = "git")]
        if self
            .worktrees
            .as_ref()
            .is_some_and(|host| host.destination(input).is_some())
        {
            return NativeText::System;
        }
        NativeText::select(
            input
                .get("command")
                .and_then(Value::as_str)
                .unwrap_or_default(),
            self.python_io,
            input.get("native_output_encoding").is_some(),
        )
    }

    // Keep the additive Windows wire option out of the public BashInput
    // struct. Validate before dispatch, including the direct Git route.
    fn check_native_output(&self, input: &Value) -> Result<(), String> {
        let Some(value) = input.get("native_output_encoding") else {
            return Ok(());
        };
        if !cfg!(windows)
            || value.as_str() != Some("utf-8")
            || input
                .get("background")
                .is_some_and(|v| v.as_bool() != Some(false))
        {
            return Err(
                "native_output_encoding accepts only \"utf-8\" for foreground Windows PowerShell"
                    .into(),
            );
        }
        #[cfg(feature = "git")]
        if self
            .worktrees
            .as_ref()
            .is_some_and(|host| host.destination(input).is_some())
        {
            return Err(
                "native_output_encoding does not apply to direct Git worktree creation".into(),
            );
        }
        Ok(())
    }

    async fn run_command(
        &self,
        command: &str,
        #[cfg(windows)] native_text: NativeText,
        timeout_duration: Duration,
        memory: crate::process_memory::ProcessMemoryPolicy,
    ) -> ToolResult {
        if self.working_dir_identity.is_none()
            || directory_identity(&self.working_dir) != self.working_dir_identity
        {
            return ToolResult::error(
                "working directory changed or is unavailable; refusing to execute",
            );
        }
        #[cfg(windows)]
        {
            self.run_command_windows(command, native_text, timeout_duration, memory)
                .await
        }
        #[cfg(not(windows))]
        self.run_command_unix(command, timeout_duration, memory)
            .await
    }

    #[cfg(unix)]
    async fn run_command_unix(
        &self,
        command: &str,
        timeout_duration: Duration,
        memory: crate::process_memory::ProcessMemoryPolicy,
    ) -> ToolResult {
        // Reuse the supervisor's session, cancellation and aggregate cleanup owner.
        // Retain at most 1 MiB per stream while continuing to drain both pipes.
        const STREAM_LIMIT: usize = 1024 * 1024;
        let mut cmd = platform_shell_command(command);
        cmd.current_dir(&self.working_dir);
        let evidence =
            match crate::process_boundary::apply_memory_hardening_with_evidence(&mut cmd, memory) {
                Ok(evidence) => evidence,
                Err(error) => {
                    return ToolResult::error(format!(
                        "memory evidence channel setup failed: {error}"
                    ));
                }
            };
        let result = self
            .executor
            .operation()
            .execute_diagnostic_streams(
                cmd.into_std(),
                timeout_duration,
                STREAM_LIMIT,
                None,
                Default::default(),
                false,
            )
            .await;
        let result = match result {
            Ok(result) => result,
            Err(error) => return ToolResult::error(format!("failed to execute shell: {error}")),
        };
        render_shell(command, &evidence.describe(), result, memory)
    }

    #[cfg(not(any(unix, windows)))]
    async fn run_command_unix(
        &self,
        command: &str,
        timeout_duration: Duration,
        memory: crate::process_memory::ProcessMemoryPolicy,
    ) -> ToolResult {
        let mut cmd = platform_shell_command(command);
        cmd.current_dir(&self.working_dir)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        crate::process_boundary::isolate_terminal_input(&mut cmd, false);
        #[cfg(unix)]
        let evidence =
            match crate::process_boundary::apply_memory_hardening_with_evidence(&mut cmd, memory) {
                Ok(evidence) => evidence,
                Err(error) => {
                    return ToolResult::error(format!(
                        "memory evidence channel setup failed: {error}"
                    ));
                }
            };

        let mut child = match cmd.spawn() {
            Ok(c) => c,
            Err(e) => return ToolResult::error(format!("failed to spawn shell: {e}")),
        };
        #[cfg(unix)]
        let memory_evidence = evidence.describe();
        drop(cmd);

        let stdout_pipe = child.stdout.take().expect("stdout is piped");
        let stderr_pipe = child.stderr.take().expect("stderr is piped");

        let mut stdout_reader = BufReader::new(stdout_pipe).lines();
        let mut stderr_reader = BufReader::new(stderr_pipe).lines();

        let mut output = String::new();
        output.push_str(&format!("$ {command}\n"));
        #[cfg(unix)]
        output.push_str(&format!("{memory_evidence}\n"));

        let deadline = tokio::time::sleep(timeout_duration);
        tokio::pin!(deadline);
        let mut stdout_open = true;
        let mut stderr_open = true;

        let mut completed_status = None;
        let exit_status = loop {
            if completed_status.as_ref().is_some_and(Result::is_err)
                || (completed_status.is_some() && !stdout_open && !stderr_open)
            {
                break completed_status
                    .take()
                    .expect("completed status checked above");
            }

            tokio::select! {
                line_result = stdout_reader.next_line(), if stdout_open => {
                    match line_result {
                        Ok(Some(line)) => {
                            output.push_str(&line);
                            output.push('\n');
                        }
                        Ok(None) => stdout_open = false,
                        Err(e) => {
                            output.push_str(&format!("[stdout error: {e}]\n"));
                            stdout_open = false;
                        }
                    }
                }
                line_result = stderr_reader.next_line(), if stderr_open => {
                    match line_result {
                        Ok(Some(line)) => {
                            output.push_str(&line);
                            output.push('\n');
                        }
                        Ok(None) => stderr_open = false,
                        Err(e) => {
                            output.push_str(&format!("[stderr error: {e}]\n"));
                            stderr_open = false;
                        }
                    }
                }
                status = child.wait(), if completed_status.is_none() => {
                    completed_status = Some(status);
                }
                _ = &mut deadline => {
                    if completed_status.is_none() {
                        let _ = child.kill().await;
                        let _ = tokio::time::timeout(
                            Duration::from_millis(100),
                            child.wait(),
                        )
                        .await;
                    }
                    // Preserve output already received before the absolute deadline. Descendants
                    // can inherit stdout/stderr handles and outlive the direct shell child, so
                    // waiting for EOF here would defeat the operation timeout.
                    output.push_str("[timeout]");
                    return ToolResult::error(output);
                }
            }
        };

        let exit_status = match exit_status {
            Ok(s) => s,
            Err(e) => return ToolResult::error(format!("failed to wait for child: {e}")),
        };

        let exit_code = exit_status.code().unwrap_or(-1);
        output.push_str(&format!("[exit {exit_code}]"));

        let is_error = if is_expected_exit_code(command, exit_code) {
            false
        } else {
            !exit_status.success()
        };

        ToolResult {
            content: output,
            is_error,
            continuations: Vec::new(),
            todo_presentation: None,
        }
    }

    /// Runs the Windows foreground shell inside a Job Object so timeout cleanup
    /// terminates descendants that inherited the output pipes as well.
    #[cfg(windows)]
    async fn run_command_windows(
        &self,
        command: &str,
        native_text: NativeText,
        timeout_duration: Duration,
        memory: crate::process_memory::ProcessMemoryPolicy,
    ) -> ToolResult {
        const STREAM_LIMIT: usize = 1024 * 1024;
        let result = self
            .executor
            .operation()
            .execute_powershell(
                command,
                native_text,
                &self.working_dir,
                timeout_duration,
                STREAM_LIMIT,
                memory,
            )
            .await;
        let result = match result {
            Ok(result) => result,
            Err(error) => {
                return ToolResult::error(format!(
                    "process start: {:?}; {}",
                    error.start_state, error.message
                ));
            }
        };
        render_shell(
            command,
            "memory child evidence: Windows Job configured before resume",
            result.command,
            result.gbk,
            memory,
        )
    }
}

#[async_trait]
impl AgentTool for BashTool {
    #[cfg(any(unix, windows))]
    fn cleanup_receipt(&self) -> Option<std::sync::Arc<dyn talos_core::tool::ToolCleanupOwner>> {
        let shell: std::sync::Arc<dyn talos_core::tool::ToolCleanupOwner> =
            std::sync::Arc::new(self.executor.clone());
        #[cfg(feature = "git")]
        if let Some(worktrees) = self
            .worktrees
            .as_ref()
            .and_then(|host| host.cleanup_receipt())
        {
            return Some(std::sync::Arc::new(CombinedCleanup(shell, worktrees)));
        }
        Some(shell)
    }

    fn activate_session_workspace(&self) -> Result<(), String> {
        #[cfg(feature = "git")]
        if let Some(host) = &self.worktrees {
            host.activate()?;
        }
        Ok(())
    }

    fn invocation_review_configuration(&self) -> Option<Value> {
        let configuration = serde_json::json!({
            "backend": if cfg!(windows) { "powershell.exe" } else { "sh -c" },
            "working_directory": self.working_dir.to_str()?,
            "constructor_directory_identity": self.working_dir_identity,
            "default_timeout_ms": self.timeout.as_millis(),
            "environment": if cfg!(windows) {
                "filtered inheritance, private PYTHONIOENCODING=utf-8 only for separately approved Python text defaults"
            } else {
                "inherited"
            },
        });
        #[cfg(feature = "git")]
        let mut configuration = configuration;
        #[cfg(feature = "git")]
        if let Some(host) = &self.worktrees {
            configuration["worktree_creation"] = host.review_configuration();
        }
        Some(configuration)
    }

    fn execution_working_directory(&self) -> Option<PathBuf> {
        Some(self.working_dir.clone())
    }

    fn name(&self) -> &str {
        SHELL_TOOL_NAME
    }

    fn description(&self) -> &str {
        #[cfg(windows)]
        return "Run shell commands directly in PowerShell (fallback). Prefer dedicated tools or direct exec for native argv and exit codes. Foreground handles simple Python and Node text calls automatically. Only override native_output_encoding for known UTF-8 output. PowerShell reports shell status. Use read_command_output for retained output without repeating commands. Background only for independent concurrency or service coordination. Optional memory_limit_mib limits committed memory per process (64..65536, default 2048 MiB). Setup failure prevents startup.";
        #[cfg(not(windows))]
        "Run shell commands (fallback); prefer dedicated tools. Call directly, not via exec/nested shell. Foreground by default; background only for independent concurrency or service/client coordination. Optional memory_limit_mib: integer 64..65536, default 2048 MiB per process; not RSS or a process-tree quota. Explicit setup failure refuses startup; omitted Unix limits are best-effort."
    }

    fn parameters(&self) -> Value {
        let schema = talos_core::tool_parameters!(BashInput);
        #[cfg(windows)]
        let schema = {
            let mut schema = schema;
            schema["properties"]["native_output_encoding"] = serde_json::json!({
                "type": "string",
                "enum": ["utf-8"],
                "description": "Foreground PowerShell only. Omit for automatic Python and Node text handling or the system default for other commands. Force UTF-8 only if every native producer already emits UTF-8."
            });
            schema
        };
        schema
    }

    fn is_read_only(&self) -> bool {
        false
    }

    fn nature(&self) -> talos_core::tool::ToolNature {
        talos_core::tool::ToolNature::Execute
    }

    fn family(&self) -> ToolFamily {
        ToolFamily::Shell
    }

    fn permission_profile(&self, input: &Value) -> Vec<ToolPermissionFacet> {
        let command = input
            .get("command")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let class = classify_bash_command(command);
        let foreground = ToolPermissionFacet::with_resource(
            ToolNature::Execute,
            self.permission_resource_for_command(command),
            ToolResourceKind::Command,
        )
        .with_description(format!("{} {}", self.name(), class.as_str()));
        if input.get("background").and_then(Value::as_bool) == Some(true) {
            let background_resource = format!(
                "background:{}:{}",
                self.name(),
                self.permission_resource_for_command(command)
            );
            vec![
                foreground,
                ToolPermissionFacet::with_resource(
                    ToolNature::Execute,
                    background_resource,
                    ToolResourceKind::Command,
                )
                .with_description(format!("{} supervised background", self.name())),
            ]
        } else {
            let profile = vec![foreground];
            #[cfg(any(windows, feature = "git"))]
            let mut profile = profile;
            #[cfg(windows)]
            if let Some(scope) = self.native_text(input).scope() {
                // Keep existing denials. A normal template alone must not
                // authorize a change to the child console and native decoder.
                let mut hasher = DefaultHasher::new();
                self.working_dir.hash(&mut hasher);
                command.hash(&mut hasher);
                profile.push(
                    ToolPermissionFacet::with_resource(
                        ToolNature::Execute,
                        format!("powershell:{scope}:exact:{:016x}", hasher.finish()),
                        ToolResourceKind::Command,
                    )
                    .with_description(format!("PowerShell private console ({scope})")),
                );
            }
            #[cfg(feature = "git")]
            if let Some(target) = self
                .worktrees
                .as_ref()
                .and_then(|host| host.destination(input))
            {
                profile.push(
                    ToolPermissionFacet::with_resource(
                        ToolNature::Write,
                        target.to_string_lossy(),
                        ToolResourceKind::Path,
                    )
                    .with_description("create Git worktree and register it in this Session"),
                );
            }
            profile
        }
    }

    fn summary_fields(&self) -> &'static [&'static str] {
        #[cfg(windows)]
        return &[
            "command",
            "native_output_encoding",
            "background",
            "memory_limit_mib",
        ];
        #[cfg(not(windows))]
        &["command", "background", "memory_limit_mib"]
    }

    fn execution_admission(&self, input: &Value) -> Result<ToolExecutionAdmission, String> {
        self.check_native_output(input)?;
        let parsed = parse_input(input.clone()).map_err(|error| error.to_string())?;
        if !parsed.background {
            return Ok(ToolExecutionAdmission::Foreground);
        }
        #[cfg(windows)]
        {
            if has_detached_process_shape(&parsed.command) {
                return Err("unsupported_background_shape: detached command".to_owned());
            }
            let timeout = parsed
                .timeout_secs
                .map(|seconds| Duration::from_secs(seconds.clamp(1, 600)))
                .unwrap_or(self.timeout);
            Ok(ToolExecutionAdmission::Background(BackgroundJobRequest {
                tool_name: self.name().to_owned(),
                timeout,
            }))
        }
        #[cfg(unix)]
        {
            if has_detached_process_shape(&parsed.command) {
                return Err("unsupported_background_shape: detached command".to_owned());
            }
            let timeout = parsed
                .timeout_secs
                .map(|seconds| Duration::from_secs(seconds.clamp(1, 600)))
                .unwrap_or(self.timeout);
            Ok(ToolExecutionAdmission::Background(BackgroundJobRequest {
                tool_name: self.name().to_owned(),
                timeout,
            }))
        }
    }

    async fn execute_background_authorized_with_output(
        &self,
        input: Value,
        permit: Box<dyn BackgroundJobPermit>,
        _authorizations: &[ToolExecutionAuthorization],
    ) -> ToolExecutionOutput {
        if let Err(error) = self.check_native_output(&input) {
            return ToolExecutionOutput::error(error);
        }
        #[cfg(windows)]
        {
            let parsed = match parse_input(input) {
                Ok(parsed) if parsed.background => parsed,
                Ok(_) => return ToolExecutionOutput::error("background intent is missing"),
                Err(error) => return ToolExecutionOutput::error(error.to_string()),
            };
            let memory = match crate::process_memory::ProcessMemoryPolicy::resolve(
                parsed.memory_limit_mib,
                Default::default(),
            ) {
                Ok(memory) => memory,
                Err(error) => return ToolExecutionOutput::error(error),
            };
            let launcher = crate::process_boundary::WindowsBackgroundLauncher::new(
                "powershell.exe".to_owned(),
                vec![
                    "-NoLogo".to_owned(),
                    "-NoProfile".to_owned(),
                    "-NonInteractive".to_owned(),
                    "-Command".to_owned(),
                    parsed.command,
                ],
                self.working_dir.clone(),
                std::collections::BTreeMap::new(),
            );
            ToolExecutionOutput::from_result(
                memory.annotate_background(
                    permit
                        .launch(Box::new(launcher.with_memory_policy(memory)))
                        .await,
                    None,
                ),
            )
        }
        #[cfg(unix)]
        {
            let parsed = match parse_input(input) {
                Ok(parsed) if parsed.background => parsed,
                Ok(_) => return ToolExecutionOutput::error("background intent is missing"),
                Err(error) => return ToolExecutionOutput::error(error.to_string()),
            };
            let mut command = platform_shell_command(&parsed.command);
            command.current_dir(&self.working_dir);
            let memory = match crate::process_memory::ProcessMemoryPolicy::resolve(
                parsed.memory_limit_mib,
                Default::default(),
            ) {
                Ok(memory) => memory,
                Err(error) => return ToolExecutionOutput::error(error),
            };
            let launcher = crate::process_boundary::UnixBackgroundLauncher::new(command)
                .with_memory_policy(memory);
            let evidence = launcher.memory_evidence();
            let result = permit.launch(Box::new(launcher)).await;
            let evidence = evidence
                .lock()
                .unwrap_or_else(|error| error.into_inner())
                .take();
            ToolExecutionOutput::from_result(memory.annotate_background(result, evidence))
        }
    }

    async fn execute(&self, input: Value) -> ToolResult {
        if let Err(error) = self.check_native_output(&input) {
            return ToolResult::error(error);
        }
        #[cfg(windows)]
        let native_text = self.native_text(&input);
        #[cfg(feature = "git")]
        if let Some(host) = &self.worktrees
            && let Some(result) = host.execute(&input).await
        {
            return result;
        }
        let bash_input = match parse_input(input) {
            Ok(i) => i,
            Err(e) => return ToolResult::error(e.to_string()),
        };

        const MAX_TIMEOUT_SECS: u64 = 600;
        let timeout_duration = bash_input
            .timeout_secs
            .map(|s| Duration::from_secs(s.clamp(1, MAX_TIMEOUT_SECS)))
            .unwrap_or(self.timeout);

        let memory = match crate::process_memory::ProcessMemoryPolicy::resolve(
            bash_input.memory_limit_mib,
            Default::default(),
        ) {
            Ok(memory) => memory,
            Err(error) => return ToolResult::error(error),
        };
        memory.annotate(
            self.run_command(
                &bash_input.command,
                #[cfg(windows)]
                native_text,
                timeout_duration,
                memory,
            )
            .await,
            Some(&bash_input.command),
        )
    }
}

/// Parses a JSON [`Value`] into a [`BashInput`].
fn parse_input(input: Value) -> Result<BashInput, BashError> {
    let obj = input
        .as_object()
        .ok_or_else(|| BashError::InvalidInput("expected a JSON object".to_owned()))?;

    let command = obj
        .get("command")
        .and_then(Value::as_str)
        .ok_or_else(|| BashError::InvalidInput("missing required field 'command'".to_owned()))?;

    let timeout_secs = obj.get("timeout_secs").and_then(Value::as_u64);

    Ok(BashInput {
        command: command.to_owned(),
        memory_limit_mib: obj
            .get("memory_limit_mib")
            .map(|value| crate::process_memory::deserialize_limit(value.clone()))
            .transpose()
            .map_err(|error| BashError::InvalidInput(error.to_string()))?
            .flatten(),
        timeout_secs,
        background: obj
            .get("background")
            .and_then(Value::as_bool)
            .unwrap_or(false),
    })
}

#[cfg(any(unix, windows))]
fn has_detached_process_shape(command: &str) -> bool {
    let normalized = command.trim();
    normalized.ends_with('&')
        || normalized.split_whitespace().any(|token| {
            matches!(
                token,
                "nohup" | "disown" | "daemon" | "daemonize" | "setsid"
            )
        })
}

fn bash_permission_resource(command: &str, cwd: &PathBuf) -> String {
    let normalized = normalize_bash_command(command);
    let class = classify_bash_command(&normalized);
    if let Some(template) = bash_permission_template(&normalized, cwd, class) {
        return template;
    }

    let mut hasher = DefaultHasher::new();
    cwd.hash(&mut hasher);
    normalized.hash(&mut hasher);
    format!(
        "{}:{}:exact:{:016x}",
        SHELL_TOOL_NAME,
        class.as_str(),
        hasher.finish()
    )
}

fn normalize_bash_command(command: &str) -> String {
    command.trim().to_string()
}

fn classify_bash_command(command: &str) -> BashCommandClass {
    let normalized = normalize_bash_command(command);
    if normalized.is_empty() || has_shell_control_syntax(&normalized) {
        return BashCommandClass::ComplexShell;
    }

    let mut parts = normalized.split_whitespace();
    let Some(program) = parts.next() else {
        return BashCommandClass::ComplexShell;
    };
    let args: Vec<&str> = parts.collect();

    if is_env_assignment(program) {
        return BashCommandClass::ComplexShell;
    }

    match program {
        "ls" | "pwd" | "cat" | "head" | "tail" | "wc" | "grep" | "rg" | "find" | "stat"
        | "file" | "diff" | "sed" | "awk" => BashCommandClass::ReadOnlyInspection,
        "cargo" => classify_cargo(&args),
        "npm" | "pnpm" | "yarn" | "bun" => classify_javascript_tool(program, &args),
        "go" => classify_go(&args),
        "pytest" | "mvn" | "gradle" => BashCommandClass::ValidationBuild,
        "curl" | "wget" | "ssh" | "scp" | "rsync" => BashCommandClass::PackageManagerOrNetwork,
        "rm" | "mv" | "cp" | "mkdir" | "rmdir" | "touch" | "tee" | "chmod" | "chown" | "ln" => {
            BashCommandClass::WriteOrMutating
        }
        "git" => classify_git(&args),
        _ => BashCommandClass::ComplexShell,
    }
}

fn bash_permission_template(
    command: &str,
    cwd: &PathBuf,
    class: BashCommandClass,
) -> Option<String> {
    if command.is_empty() || has_shell_control_syntax(command) {
        return None;
    }

    let mut parts = command.split_whitespace();
    let program = parts.next()?;
    let args: Vec<&str> = parts.collect();

    if is_env_assignment(program) || args.iter().any(|arg| !is_simple_shell_token(arg)) {
        return None;
    }

    let template = match class {
        BashCommandClass::ReadOnlyInspection => read_only_template_key(program, &args)?,
        BashCommandClass::ValidationBuild => validation_template_key(program, &args)?,
        BashCommandClass::PackageManagerOrNetwork
        | BashCommandClass::WriteOrMutating
        | BashCommandClass::ComplexShell => return None,
    };

    let mut hasher = DefaultHasher::new();
    cwd.hash(&mut hasher);
    Some(format!(
        "{}:{}:template:{:016x}:{}",
        SHELL_TOOL_NAME,
        class.as_str(),
        hasher.finish(),
        template
    ))
}

fn is_simple_shell_token(token: &str) -> bool {
    if token.is_empty() {
        return false;
    }

    #[cfg(windows)]
    {
        // PowerShell has many expression and invocation forms that are unsafe to approximate with
        // a denylist. Reusable cwd-scoped templates therefore accept only inert path/option token
        // characters; grouping, call operators, arrays, variables and member expressions become
        // exact resources until a reviewed PowerShell lexer/parser exists.
        token
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.' | '/' | '='))
    }

    #[cfg(not(windows))]
    {
        !token.contains('*')
            && !token.contains('?')
            && !token.contains('[')
            && !token.contains(']')
            && !token.contains('{')
            && !token.contains('}')
            && !token.contains('\'')
            && !token.contains('"')
            && !token.contains('\\')
            // Shell/provider expansion must never inherit a reusable cwd-scoped grant.
            && !token.contains('$')
            && !token.contains(':')
            && !token.starts_with('~')
    }
}

fn read_only_template_key(program: &str, args: &[&str]) -> Option<String> {
    let policy = BashPermissionPolicy::get();
    match program {
        _ if policy.contains_read_only_no_arg_program(program) => {
            args.is_empty().then(|| program.to_string())
        }
        _ if policy.contains_read_only_program(program) => {
            args_are_template_safe_paths_or_options(args).then(|| program.to_string())
        }
        "git" => match args.first().copied() {
            Some(subcommand)
                if policy.contains_read_only_git_subcommand(subcommand)
                    && args_are_template_safe_paths_or_options(&args[1..]) =>
            {
                Some(format!("git:{subcommand}"))
            }
            _ => None,
        },
        "find" => find_args_are_template_safe(args, policy).then(|| "find".to_string()),
        // `sed -i` writes files and awk programs can call system(); keep both exact.
        _ => None,
    }
}

fn validation_template_key(program: &str, args: &[&str]) -> Option<String> {
    let policy = BashPermissionPolicy::get();
    match program {
        "cargo" => match args.first().copied() {
            Some(subcommand)
                if policy.contains_validation_cargo_subcommand(subcommand)
                    && args_are_template_safe_paths_or_options(&args[1..]) =>
            {
                Some(format!("cargo:{subcommand}"))
            }
            _ => None,
        },
        "go" => match args.first().copied() {
            Some(subcommand)
                if policy.contains_validation_go_subcommand(subcommand)
                    && args_are_template_safe_paths_or_options(&args[1..]) =>
            {
                Some(format!("go:{subcommand}"))
            }
            _ => None,
        },
        _ if policy.contains_validation_program(program)
            && args_are_template_safe_paths_or_options(args) =>
        {
            Some(program.to_string())
        }
        // npm/pnpm/yarn/bun scripts can run arbitrary project-defined actions. Keep exact.
        _ => None,
    }
}

fn args_are_template_safe_paths_or_options(args: &[&str]) -> bool {
    args.iter().all(|arg| {
        if arg.starts_with('/') || arg == &".." || arg.starts_with("../") || arg.contains("/../") {
            return false;
        }
        true
    })
}

fn find_args_are_template_safe(args: &[&str], policy: &BashPermissionPolicy) -> bool {
    args_are_template_safe_paths_or_options(args)
        && !args
            .iter()
            .any(|arg| policy.contains_read_only_find_denied_arg(arg))
}

#[derive(Debug)]
pub(crate) struct BashPermissionPolicy {
    read_only_programs: Vec<String>,
    read_only_no_arg_programs: Vec<String>,
    read_only_git_subcommands: Vec<String>,
    read_only_find_denied_args: Vec<String>,
    validation_cargo_subcommands: Vec<String>,
    validation_go_subcommands: Vec<String>,
    validation_programs: Vec<String>,
}

impl BashPermissionPolicy {
    fn get() -> &'static Self {
        static POLICY: std::sync::OnceLock<BashPermissionPolicy> = std::sync::OnceLock::new();
        POLICY.get_or_init(|| include!(concat!(env!("OUT_DIR"), "/bash_permission_policy_data.rs")))
    }

    fn contains_read_only_program(&self, value: &str) -> bool {
        self.read_only_programs.iter().any(|item| item == value)
    }

    fn contains_read_only_no_arg_program(&self, value: &str) -> bool {
        self.read_only_no_arg_programs
            .iter()
            .any(|item| item == value)
    }

    fn contains_read_only_git_subcommand(&self, value: &str) -> bool {
        self.read_only_git_subcommands
            .iter()
            .any(|item| item == value)
    }

    fn contains_read_only_find_denied_arg(&self, value: &str) -> bool {
        self.read_only_find_denied_args
            .iter()
            .any(|item| item == value)
    }

    fn contains_validation_cargo_subcommand(&self, value: &str) -> bool {
        self.validation_cargo_subcommands
            .iter()
            .any(|item| item == value)
    }

    fn contains_validation_go_subcommand(&self, value: &str) -> bool {
        self.validation_go_subcommands
            .iter()
            .any(|item| item == value)
    }

    fn contains_validation_program(&self, value: &str) -> bool {
        self.validation_programs.iter().any(|item| item == value)
    }
}

/// Returns true if the exit code represents an expected negative result for the given command
/// (e.g., no matches, differences found), as opposed to a genuine execution failure.
///
/// Only classifies documented exit-code semantics for low-risk read-only/validation commands.
/// Unknown commands and unexpected exit codes are treated as errors.
fn is_expected_exit_code(command: &str, exit_code: i32) -> bool {
    if exit_code == 0 {
        return true;
    }
    // PowerShell collapses different native failures to 1 and can resolve
    // names such as diff to cmdlets. Only trust its own exit on Windows.
    if cfg!(windows) || command.is_empty() || has_shell_control_syntax(command) {
        return false;
    }

    let mut parts = command.split_whitespace();
    let Some(program) = parts.next() else {
        return false;
    };
    let args: Vec<&str> = parts.collect();

    match program {
        // grep: exit 1 = no match found (exit 2+ = error — file not found, etc.)
        "grep" => exit_code == 1,
        // rg (ripgrep): exit 1 = no match found (exit 2+ = error)
        "rg" => exit_code == 1,
        // diff: exit 1 = differences found (exit 2+ = trouble — missing file, etc.)
        "diff" => exit_code == 1,
        // cargo fmt --check: exit 1 = formatting differences found
        "cargo" => {
            args.first().copied() == Some("fmt") && args.contains(&"--check") && exit_code == 1
        }
        _ => false,
    }
}

fn has_shell_control_syntax(command: &str) -> bool {
    command.contains('|')
        || command.contains(';')
        || command.contains('\n')
        || command.contains("&&")
        || command.contains("||")
        || command.contains("$(")
        || command.contains('`')
        || command.contains('>')
        || command.contains('<')
        || command.ends_with('&')
}

fn is_env_assignment(token: &str) -> bool {
    let Some((name, _)) = token.split_once('=') else {
        return false;
    };
    !name.is_empty()
        && name
            .chars()
            .all(|ch| ch == '_' || ch.is_ascii_alphanumeric())
        && !name.as_bytes()[0].is_ascii_digit()
}

fn classify_cargo(args: &[&str]) -> BashCommandClass {
    match args.first().copied() {
        Some("test" | "check" | "build" | "clippy") => BashCommandClass::ValidationBuild,
        Some("fmt" | "fix") => BashCommandClass::WriteOrMutating,
        Some("install" | "publish" | "search" | "update") => {
            BashCommandClass::PackageManagerOrNetwork
        }
        _ => BashCommandClass::ComplexShell,
    }
}

fn classify_javascript_tool(program: &str, args: &[&str]) -> BashCommandClass {
    match (program, args.first().copied()) {
        ("bun", Some("test")) => BashCommandClass::ValidationBuild,
        ("bun", Some("install" | "add" | "remove" | "update" | "publish")) => {
            BashCommandClass::PackageManagerOrNetwork
        }
        ("npm" | "pnpm" | "yarn", Some("test" | "run")) => BashCommandClass::ValidationBuild,
        ("npm" | "pnpm" | "yarn", Some("install" | "add" | "remove" | "update" | "publish")) => {
            BashCommandClass::PackageManagerOrNetwork
        }
        _ => BashCommandClass::ComplexShell,
    }
}

fn classify_go(args: &[&str]) -> BashCommandClass {
    match args.first().copied() {
        Some("test" | "build" | "vet") => BashCommandClass::ValidationBuild,
        Some("get" | "install") => BashCommandClass::PackageManagerOrNetwork,
        _ => BashCommandClass::ComplexShell,
    }
}

fn classify_git(args: &[&str]) -> BashCommandClass {
    match args.first().copied() {
        Some("status" | "log" | "show" | "diff" | "branch") => BashCommandClass::ReadOnlyInspection,
        Some("fetch" | "pull" | "push" | "clone") => BashCommandClass::PackageManagerOrNetwork,
        Some(
            "add" | "commit" | "checkout" | "switch" | "merge" | "rebase" | "reset" | "restore"
            | "rm" | "mv" | "tag",
        ) => BashCommandClass::WriteOrMutating,
        _ => BashCommandClass::ComplexShell,
    }
}

#[cfg(test)]
#[allow(warnings)]
mod tests {
    #[cfg(windows)]
    #[tokio::test]
    async fn cancelled_windows_shell_is_owned_until_cleanup_confirmation() {
        check_windows_cancellation(serde_json::json!({})).await;
        check_windows_cancellation(serde_json::json!({"native_output_encoding":"utf-8"})).await;
        check_windows_cancellation(serde_json::json!({"command":
            "python -B -S -c 'import time; open(''started'',''w'').close(); time.sleep(3); open(''escaped'',''w'').close()'"
        })).await;
    }

    #[cfg(windows)]
    async fn check_windows_cancellation(mut input: Value) {
        let directory = tempfile::tempdir().expect("workspace");
        let tool = std::sync::Arc::new(BashTool::new(directory.path().to_path_buf()));
        let receipt = tool.cleanup_receipt().expect("aggregate owner");
        let running = tool.clone();
        if input.get("command").is_none() {
            input["command"] = serde_json::json!(
                "[IO.File]::WriteAllText('started','yes'); Start-Sleep -Seconds 3; [IO.File]::WriteAllText('escaped','bad')"
            );
        }
        let task = tokio::spawn(async move { running.execute(input).await });
        let started = tokio::time::timeout(Duration::from_secs(15), async {
            while !directory.path().join("started").exists() {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await;
        task.abort();
        let _ = task.await;
        receipt.seal();
        receipt
            .wait(Duration::from_secs(5))
            .await
            .expect("Job and IO cleanup");
        assert!(started.is_ok(), "payload started before cancellation");
        tokio::time::sleep(Duration::from_millis(3200)).await;
        assert!(!directory.path().join("escaped").exists());
        let refused = tool
            .execute(serde_json::json!({"command":
            "[IO.File]::WriteAllText('forbidden','bad')"}))
            .await;
        assert!(refused.is_error);
        assert!(!directory.path().join("forbidden").exists());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn shell_output_is_bounded_and_timeout_cleans_descendants() {
        let directory = tempfile::tempdir().expect("workspace");
        let tool = BashTool::new(directory.path().to_path_buf());
        let result = tool
            .execute(serde_json::json!({"command":
            "head -c 1100000 /dev/zero | tr '\\000' x"}))
            .await;
        assert!(!result.is_error, "{}", result.content);
        assert!(
            result
                .content
                .contains("[stdout truncated at 1048576 bytes]")
        );
        assert!(result.content.len() < 1048576 + 2048);
        let timed_out = tool
            .execute(serde_json::json!({"command":
            "(sleep 2; printf escaped > escaped) & printf ready; wait", "timeout_secs":1}))
            .await;
        assert!(timed_out.is_error);
        assert!(timed_out.content.contains("ready"));
        assert!(timed_out.content.contains("[timeout]"));
        let receipt = tool.cleanup_receipt().expect("aggregate owner");
        receipt.seal();
        receipt
            .wait(Duration::from_secs(3))
            .await
            .expect("timeout cleanup");
        tokio::time::sleep(Duration::from_millis(1200)).await;
        assert!(!directory.path().join("escaped").exists());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn cancelled_shell_confirms_cleanup_and_prevents_late_descendant_effect() {
        let directory = tempfile::tempdir().expect("workspace");
        let tool = std::sync::Arc::new(BashTool::new(directory.path().to_path_buf()));
        let receipt = tool.cleanup_receipt().expect("aggregate cleanup owner");
        let running = tool.clone();
        let task = tokio::spawn(async move {
            running
                .execute(serde_json::json!({"command":
                "printf started > started; (sleep 1; printf escaped > escaped) & wait"}))
                .await
        });
        let started = tokio::time::timeout(Duration::from_secs(3), async {
            while !directory.path().join("started").exists() {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await;
        task.abort();
        let _ = task.await;
        receipt.seal();
        receipt
            .wait(Duration::from_secs(3))
            .await
            .expect("confirmed group cleanup");
        assert!(started.is_ok(), "payload started before cancellation");
        tokio::time::sleep(Duration::from_millis(1200)).await;
        assert!(!directory.path().join("escaped").exists());
        let refused = tool
            .execute(serde_json::json!({"command":"touch forbidden"}))
            .await;
        assert!(refused.is_error);
        assert!(!directory.path().join("forbidden").exists());
    }

    #[tokio::test]
    async fn native_output_encoding_requires_an_explicit_supported_foreground_call() {
        use serde_json::json;
        let directory = tempfile::tempdir().expect("workspace");
        let tool = BashTool::new(directory.path().into());
        let mut invalid = vec![
            json!(null),
            json!(true),
            json!("gbk"),
            json!(65001),
            json!(""),
        ];
        #[cfg(not(windows))]
        invalid.push(json!("utf-8"));
        for encoding in invalid {
            let request = json!({"command":"echo wrong > ran", "native_output_encoding":encoding});
            assert!(tool.execution_admission(&request).is_err());
            let result = tool.execute(request).await;
            assert!(result.is_error && result.content.contains("native_output_encoding"));
        }
        for background in [json!(true), json!("false"), json!(null)] {
            let request = json!({"command":"echo wrong > ran", "native_output_encoding":"utf-8","background":background});
            assert!(tool.execution_admission(&request).is_err());
            assert!(tool.execute(request).await.is_error);
        }
        assert!(!directory.path().join("ran").exists());
        let schema = tool.parameters();
        let field = schema["properties"].get("native_output_encoding");
        assert_eq!(field.is_some(), cfg!(windows));
        #[cfg(windows)]
        {
            assert_eq!(field.expect("Windows option")["enum"], json!(["utf-8"]));
            assert!(tool.summary_fields().contains(&"native_output_encoding"));
            let plain = tool.permission_profile(&json!({"command":"cat a"}));
            let explicit = json!({"command":"cat a", "native_output_encoding":"utf-8"});
            assert!(matches!(
                tool.execution_admission(&explicit),
                Ok(ToolExecutionAdmission::Foreground)
            ));
            let profile = tool.permission_profile(&explicit);
            assert_eq!(profile.len(), 2);
            assert_eq!(profile[0], plain[0]);
            assert!(
                profile[1]
                    .resource
                    .as_deref()
                    .expect("encoding grant")
                    .contains(":exact:")
            );
            let other = tool
                .permission_profile(&json!({"command":"cat b", "native_output_encoding":"utf-8"}));
            assert_eq!(profile[0], other[0]);
            assert_ne!(profile[1].resource, other[1].resource);
        }
    }

    #[cfg(windows)]
    #[tokio::test]
    async fn powershell_owns_only_the_outer_exit() {
        use serde_json::json;
        let root = tempfile::tempdir().expect("workspace");
        let tool = BashTool::new(root.path().into());
        for (source, exit) in [
            ("cmd.exe /d /c exit 7\nWrite-Output 'done'", 0),
            ("cmd.exe /d /c exit 0; Write-Error 'later failure'", 1),
            ("$LASTEXITCODE = 42; Write-Output 'native exit: 42'", 0),
            ("[Console]::Error.WriteLine('note')", 0),
            ("cmd.exe /d /c exit 7 | Select-Object -Last 6", 1),
            ("cmd.exe /d /c exit 7; exit 17", 17),
            ("[IO.File]::AppendAllText('ran','x'); (", 1),
            ("throw 'stop'", 1),
            ("diff -NoSuchParameter", 1),
            ("grep missing file-that-does-not-exist", 1),
        ] {
            let (result, steps) = talos_sandbox::observe_command_steps(
                tool.execute(json!({"command":source,"native_output_encoding":"utf-8"})),
            )
            .await;
            assert_eq!(result.is_error, exit != 0, "{}", result.content);
            assert!(
                result.content.starts_with(&format!("$ {source}\n")),
                "{}",
                result.content
            );
            assert_eq!(steps.len(), 1);
            assert_eq!(steps[0].exit_code, Some(exit));
            assert_eq!(
                &result.content[steps[0].stderr.end..],
                format!("PowerShell (native exit: unknown) [exit {exit}]")
            );
        }
        assert!(!root.path().join("ran").exists());
        let (result, steps) = talos_sandbox::observe_command_steps(tool.execute(
            json!({"command":"Start-Sleep -Seconds 30","native_output_encoding":"utf-8","timeout_secs":1}),
        )).await;
        assert!(
            result.is_error
                && result
                    .content
                    .ends_with("PowerShell (native exit: unknown) [timeout]")
        );
        assert!(steps[0].timed_out && steps[0].exit_code.is_none());
        let owner = tool.cleanup_receipt().expect("cleanup receipt");
        owner.seal();
        owner
            .wait(Duration::from_secs(5))
            .await
            .expect("confirmed cleanup");
    }

    #[test]
    fn memory_policy_parser_rejects_present_invalid_values() {
        for value in [
            serde_json::json!(null),
            serde_json::json!(63),
            serde_json::json!(65537),
            serde_json::json!(64.5),
        ] {
            assert!(
                super::parse_input(
                    serde_json::json!({"command":"echo marker", "memory_limit_mib":value})
                )
                .is_err()
            );
        }
        assert_eq!(
            super::parse_input(serde_json::json!({"command":"echo marker"}))
                .unwrap()
                .memory_limit_mib,
            None
        );
        assert_eq!(
            super::parse_input(
                serde_json::json!({"command":"echo marker", "memory_limit_mib":65536})
            )
            .unwrap()
            .memory_limit_mib,
            Some(65536)
        );
    }

    #[cfg(any(unix, windows))]
    #[test]
    fn shell_truncation_drops_only_split_scalars_and_preserves_bad_bytes() {
        let source = "中".repeat(400_000);
        for limit in [source.len(), 1_048_576] {
            let mut stream = talos_sandbox::CommandStream::new(limit, false);
            for chunk in source.as_bytes().chunks(4193) {
                stream.push(chunk);
            }
            let mut text = String::new();
            let lost = append_stream(&mut text, "stdout", &stream.finish());
            assert!(!text.contains('�'));
            if limit == source.len() {
                assert_eq!(lost, 0);
                assert_eq!(text.trim_end(), source);
            } else {
                let part = "中".repeat(174_762);
                assert_eq!(lost, 151_428);
                assert_eq!(
                    text,
                    format!(
                        "{part}\n[stdout truncated at 1048576 bytes] [151428 bytes lost during capture]\n{part}\n"
                    )
                );
            }
        }
        let mut stream = talos_sandbox::CommandStream::new(8, false);
        stream.push(b"x\r\n\xe4!gap!\xadE\r\n");
        let mut text = String::new();
        assert_eq!(append_stream(&mut text, "stderr", &stream.finish()), 5);
        assert_eq!(
            text,
            "x\n�\n[stderr truncated at 8 bytes] [5 bytes lost during capture]\n�E\n"
        );
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn shell_step_ranges_follow_normalized_lines_and_utf8_loss() {
        let dir = tempfile::tempdir().expect("workspace");
        std::fs::write(dir.path().join("out"), "中".repeat(400_000)).expect("stdout");
        let tool = BashTool::new(dir.path().to_owned());
        let (result, steps) = talos_sandbox::observe_command_steps(tool.execute(
            serde_json::json!({"command":"cat out\nprintf '错误\\r\\n结束' >&2; exit 7"}),
        ))
        .await;
        assert!(result.is_error);
        assert_eq!(steps.len(), 1);
        let step = &steps[0];
        assert_eq!(step.lost, [151_428, 0]);
        assert_eq!(step.exit_code, Some(7));
        let out = &result.content[step.stdout.clone()];
        assert_eq!(out.matches('中').count(), 349_524);
        assert!(out.starts_with('中') && out.ends_with("中\n"));
        assert!(out.contains("[151428 bytes lost during capture]"));
        assert_eq!(&result.content[step.stderr.clone()], "错误\n结束\n");
        assert!(!result.content.contains('�'));
    }

    #[test]
    fn output_lines_preserve_split_utf8_and_independent_streams() {
        let mut stdout = super::ShellOutputLine::default();
        let mut stderr = super::ShellOutputLine::default();
        let mut output = String::new();
        let bytes = "中文\r\n尾行".as_bytes();
        stdout.push(&bytes[..1], &mut output);
        stderr.push(b"error\n\n", &mut output);
        stdout.push(&bytes[1..], &mut output);
        stdout.flush(&mut output);
        stderr.flush(&mut output);
        assert_eq!(output, "error\n\n中文\n尾行\n");
    }

    use super::*;

    fn test_dir() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    }

    #[test]
    fn execution_working_directory_is_tool_owned() {
        let directory = test_dir();
        let tool: Box<dyn AgentTool> = Box::new(BashTool::new(directory.clone()));
        assert_eq!(tool.execution_working_directory(), Some(directory));
    }

    fn resource_prefix(class: &str, kind: &str) -> String {
        format!("{SHELL_TOOL_NAME}:{class}:{kind}:")
    }

    #[tokio::test]
    async fn test_echo_returns_stdout() {
        let tool = BashTool::new(test_dir());
        let result = tool
            .execute(serde_json::json!({ "command": "echo hello" }))
            .await;

        assert!(!result.is_error);
        assert!(result.content.contains("hello"));
        assert!(result.content.starts_with("$ echo hello\n"));
        assert!(result.content.ends_with("[exit 0]"));
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn child_stdin_is_closed_and_controlling_terminal_is_detached() {
        let tool = BashTool::new(test_dir());
        let result = tool
            .execute(serde_json::json!({
                "command": "if IFS= read -r value; then echo inherited; else echo eof; fi; if sh -c 'exec 3</dev/tty' 2>/dev/null; then echo attached; else echo detached; fi"
            }))
            .await;

        assert!(!result.is_error, "{}", result.content);
        let lines: Vec<_> = result.content.lines().collect();
        assert!(lines.contains(&"eof"), "{}", result.content);
        assert!(lines.contains(&"detached"), "{}", result.content);
        assert!(!lines.contains(&"inherited"));
        assert!(!lines.contains(&"attached"));
    }

    #[tokio::test]
    async fn test_invalid_command_returns_error() {
        let tool = BashTool::new(test_dir());
        let result = tool
            .execute(serde_json::json!({ "command": "nonexistent_command_xyz_123" }))
            .await;

        assert!(result.is_error);
        assert!(
            result
                .content
                .starts_with("$ nonexistent_command_xyz_123\n")
        );
    }

    #[tokio::test]
    async fn test_timeout_works() {
        let tool = BashTool::new(test_dir()).with_timeout(Duration::from_millis(100));
        let result = tool
            .execute(serde_json::json!({ "command": "sleep 10" }))
            .await;

        assert!(result.is_error);
        assert!(result.content.contains("[timeout]"));
    }

    #[tokio::test]
    async fn test_shell_metacharacters_pipe() {
        let tool = BashTool::new(test_dir());
        #[cfg(windows)]
        let command = "'hello' | ForEach-Object { $_.ToUpperInvariant() }";
        #[cfg(not(windows))]
        let command = "echo hello | tr a-z A-Z";
        let result = tool
            .execute(serde_json::json!({ "command": command }))
            .await;

        assert!(!result.is_error);
        assert!(result.content.contains("HELLO"));
        assert!(result.content.starts_with(&format!("$ {command}\n")));
        assert!(result.content.ends_with("[exit 0]"));
    }

    #[tokio::test]
    async fn test_shell_metacharacters_redirect() {
        let workspace = tempfile::tempdir().expect("isolated shell workspace");
        let tool = BashTool::new(workspace.path().to_path_buf());
        #[cfg(windows)]
        let command = "$p = 'talos_shell_test.txt'; 'test123' | Set-Content $p; Get-Content $p; Remove-Item $p";
        #[cfg(not(windows))]
        let command = "echo test123 > talos_bash_test.txt && cat talos_bash_test.txt && rm talos_bash_test.txt";
        let result = tool
            .execute(serde_json::json!({ "command": command }))
            .await;

        assert!(!result.is_error);
        assert!(result.content.contains("test123"));
        assert!(result.content.ends_with("[exit 0]"));
    }

    #[tokio::test]
    async fn test_working_directory_restriction() {
        let tool = BashTool::new(test_dir());
        #[cfg(windows)]
        let command = "(Get-Location).Path | Split-Path -Leaf";
        #[cfg(not(windows))]
        let command = "basename $(pwd)";
        let result = tool
            .execute(serde_json::json!({ "command": command }))
            .await;

        assert!(!result.is_error);
        assert!(result.content.contains("talos-tools"));
        assert!(result.content.ends_with("[exit 0]"));
    }

    #[tokio::test]
    async fn test_missing_command_field() {
        let tool = BashTool::new(test_dir());
        let result = tool.execute(serde_json::json!({})).await;

        assert!(result.is_error);
        assert!(result.content.contains("missing required field 'command'"));
    }

    #[tokio::test]
    async fn test_non_object_input() {
        let tool = BashTool::new(test_dir());
        let result = tool.execute(serde_json::json!("not an object")).await;

        assert!(result.is_error);
        assert!(result.content.contains("expected a JSON object"));
    }

    #[test]
    fn test_bash_tool_name() {
        let tool = BashTool::new(test_dir());
        assert_eq!(tool.name(), SHELL_TOOL_NAME);
    }

    #[test]
    #[cfg(not(windows))]
    fn platform_command_removes_dangerous_environment_variables() {
        let command = platform_shell_command("echo safe");
        let removed: Vec<_> = command
            .as_std()
            .get_envs()
            .filter_map(|(name, value)| {
                value
                    .is_none()
                    .then_some(name.to_string_lossy().to_string())
            })
            .collect();

        for name in talos_sandbox::hardening::ProcessHardening::dangerous_env_var_names() {
            assert!(removed.iter().any(|removed_name| removed_name == &name));
        }
    }

    #[test]
    fn test_bash_tool_description() {
        let tool = BashTool::new(test_dir());
        assert!(tool.description().contains("shell command"));
        assert!(tool.description().contains("fallback"));
    }

    #[test]
    fn test_bash_tool_not_read_only() {
        let tool = BashTool::new(test_dir());
        assert!(!tool.is_read_only());
    }

    #[test]
    fn test_bash_permission_profile_uses_stable_exact_resource() {
        let tool = BashTool::new(test_dir());
        let input = serde_json::json!({ "command": "git status" });

        let first = tool.permission_profile(&input);
        let second = tool.permission_profile(&input);

        assert_eq!(first, second);
        assert_eq!(first[0].nature, ToolNature::Execute);
        assert_eq!(first[0].resource_kind, Some(ToolResourceKind::Command));
        assert!(
            first[0]
                .resource
                .as_deref()
                .expect("operation should succeed")
                .starts_with(&format!("{SHELL_TOOL_NAME}:read_only_inspection:"))
        );
    }

    #[test]
    fn test_bash_permission_profile_repeated_command_shares_resource() {
        let tool = BashTool::new(test_dir());

        let status = tool.permission_profile(&serde_json::json!({ "command": "git status" }));
        let repeated = tool.permission_profile(&serde_json::json!({ "command": " git status " }));

        assert_eq!(status[0].resource, repeated[0].resource);
    }

    #[test]
    fn test_bash_permission_policy_toml_parses() {
        let policy = BashPermissionPolicy::get();

        assert!(policy.contains_read_only_program("cat"));
        assert!(policy.contains_read_only_git_subcommand("status"));
        assert!(policy.contains_validation_cargo_subcommand("test"));
        assert!(policy.contains_read_only_find_denied_arg("-exec"));
    }

    #[test]
    fn test_bash_permission_policy_fixture_counts() {
        let policy = BashPermissionPolicy::get();

        // Exact fixture counts from bash_permission_policy.toml (SB120 baseline).
        // These assertions protect against accidental policy changes during
        // build-time materialization (SB121/PERF-001).
        assert_eq!(policy.read_only_programs.len(), 10);
        assert_eq!(policy.read_only_no_arg_programs.len(), 1);
        assert_eq!(policy.read_only_git_subcommands.len(), 5);
        assert_eq!(policy.read_only_find_denied_args.len(), 5);
        assert_eq!(policy.validation_cargo_subcommands.len(), 4);
        assert_eq!(policy.validation_go_subcommands.len(), 3);
        assert_eq!(policy.validation_programs.len(), 3);
    }

    #[test]
    fn test_bash_read_only_template_shares_across_objects_in_same_cwd() {
        let tool = BashTool::new(test_dir());

        let first = tool.permission_profile(&serde_json::json!({ "command": "cat src/lib.rs" }));
        let second = tool.permission_profile(&serde_json::json!({ "command": "cat Cargo.toml" }));

        assert_eq!(first[0].resource, second[0].resource);
        assert!(
            first[0]
                .resource
                .as_deref()
                .expect("operation should succeed")
                .starts_with(&resource_prefix("read_only_inspection", "template"))
        );
        assert!(
            first[0]
                .resource
                .as_deref()
                .expect("operation should succeed")
                .ends_with(":cat")
        );
    }

    #[test]
    fn test_shell_template_rejects_cross_platform_path_expansion() {
        let tool = BashTool::new(test_dir());
        let commands = [
            "cat $HOME/secret",
            "cat ~/secret",
            "cat C:/Windows/System32/drivers/etc/hosts",
            "cat Env:PATH",
        ];

        for command in commands {
            let profile = tool.permission_profile(&serde_json::json!({ "command": command }));
            assert!(
                profile[0]
                    .resource
                    .as_deref()
                    .expect("operation should succeed")
                    .starts_with(&resource_prefix("read_only_inspection", "exact")),
                "{command} unexpectedly received a reusable template grant"
            );
        }
    }

    #[cfg(windows)]
    #[test]
    fn test_windows_shell_template_rejects_computed_powershell_expressions() {
        let tool = BashTool::new(test_dir());
        let commands = [
            "cat (Join-Path (Get-Item ..).FullName secret.txt)",
            "cat (& { Join-Path (Get-Item ..).FullName secret.txt })",
            "cat @((Join-Path (Get-Item ..).FullName secret.txt))",
            "cat (Get-Item ..).FullName",
            "cat $items[0]",
            "cat ('..' + '/secret.txt')",
        ];

        for command in commands {
            let profile = tool.permission_profile(&serde_json::json!({ "command": command }));
            let resource = profile[0]
                .resource
                .as_deref()
                .expect("operation should succeed");
            assert!(
                resource.contains(":exact:"),
                "{command} unexpectedly received a reusable template grant: {resource}"
            );
            assert!(
                !resource.contains(":template:"),
                "{command} unexpectedly received a reusable template grant: {resource}"
            );
        }
    }

    #[test]
    fn test_bash_read_only_template_rejects_parent_and_absolute_paths() {
        let tool = BashTool::new(test_dir());

        let normal = tool.permission_profile(&serde_json::json!({ "command": "cat src/lib.rs" }));
        let parent = tool.permission_profile(&serde_json::json!({ "command": "cat ../secret" }));
        let absolute =
            tool.permission_profile(&serde_json::json!({ "command": "cat /etc/passwd" }));

        assert_ne!(normal[0].resource, parent[0].resource);
        assert_ne!(normal[0].resource, absolute[0].resource);
        assert!(
            parent[0]
                .resource
                .as_deref()
                .expect("operation should succeed")
                .starts_with(&resource_prefix("read_only_inspection", "exact"))
        );
        assert!(
            absolute[0]
                .resource
                .as_deref()
                .expect("operation should succeed")
                .starts_with(&resource_prefix("read_only_inspection", "exact"))
        );
    }

    #[test]
    fn test_bash_validation_template_shares_cargo_test_filters() {
        let tool = BashTool::new(test_dir());

        let first =
            tool.permission_profile(&serde_json::json!({ "command": "cargo test -p talos-tools" }));
        let second =
            tool.permission_profile(&serde_json::json!({ "command": "cargo test exec_tool" }));

        assert_eq!(first[0].resource, second[0].resource);
        assert!(
            first[0]
                .resource
                .as_deref()
                .expect("operation should succeed")
                .starts_with(&resource_prefix("validation_build", "template"))
        );
        assert!(
            first[0]
                .resource
                .as_deref()
                .expect("operation should succeed")
                .ends_with(":cargo:test")
        );
    }

    #[test]
    fn test_bash_template_rejects_find_exec_complex_shell_and_writes() {
        let tool = BashTool::new(test_dir());

        let find_exec = tool.permission_profile(&serde_json::json!({
            "command": "find src -name main.rs -exec cat {} +"
        }));
        let complex = tool.permission_profile(&serde_json::json!({
            "command": "cat src/lib.rs | wc -l"
        }));
        let write =
            tool.permission_profile(&serde_json::json!({ "command": "touch generated.txt" }));

        assert!(
            find_exec[0]
                .resource
                .as_deref()
                .expect("operation should succeed")
                .starts_with(&resource_prefix("read_only_inspection", "exact"))
        );
        assert!(
            complex[0]
                .resource
                .as_deref()
                .expect("operation should succeed")
                .starts_with(&resource_prefix("complex_shell", "exact"))
        );
        assert!(
            write[0]
                .resource
                .as_deref()
                .expect("operation should succeed")
                .starts_with(&resource_prefix("write_or_mutating", "exact"))
        );
    }

    #[test]
    fn test_bash_permission_profile_different_subcommands_do_not_share_resource() {
        let tool = BashTool::new(test_dir());

        let search =
            tool.permission_profile(&serde_json::json!({ "command": "cargo search serde" }));
        let publish = tool.permission_profile(&serde_json::json!({ "command": "cargo publish" }));
        let add = tool.permission_profile(&serde_json::json!({ "command": "git add ." }));
        let reset = tool.permission_profile(&serde_json::json!({ "command": "git reset --hard" }));

        assert_ne!(search[0].resource, publish[0].resource);
        assert_ne!(add[0].resource, reset[0].resource);
    }

    #[test]
    fn test_bash_permission_profile_same_command_across_directories_is_distinct() {
        let first_tool = BashTool::new(PathBuf::from("/tmp/project-a"));
        let second_tool = BashTool::new(PathBuf::from("/tmp/project-b"));
        let input = serde_json::json!({ "command": "git status" });

        let first = first_tool.permission_profile(&input);
        let second = second_tool.permission_profile(&input);

        assert_ne!(first[0].resource, second[0].resource);
    }

    #[test]
    fn test_bash_command_with_shell_operator_is_complex() {
        let tool = BashTool::new(test_dir());
        let profile =
            tool.permission_profile(&serde_json::json!({ "command": "git status && git log" }));

        assert!(
            profile[0]
                .resource
                .as_deref()
                .expect("operation should succeed")
                .starts_with(&format!("{SHELL_TOOL_NAME}:complex_shell:"))
        );
    }

    #[test]
    fn test_bash_tool_parameters_schema() {
        let tool = BashTool::new(test_dir());
        let schema = tool.parameters();

        assert!(schema.is_object());
        let obj = schema.as_object().expect("operation should succeed");
        assert!(obj.contains_key("properties"));
    }

    #[test]
    fn test_bash_tool_default_timeout() {
        let tool = BashTool::new(test_dir());
        assert_eq!(tool.timeout(), Duration::from_secs(120));
    }

    #[test]
    fn test_bash_tool_custom_timeout() {
        let tool = BashTool::new(test_dir()).with_timeout(Duration::from_secs(30));
        assert_eq!(tool.timeout(), Duration::from_secs(30));
    }

    #[tokio::test]
    async fn test_streaming_command_header() {
        let tool = BashTool::new(test_dir());
        let result = tool
            .execute(serde_json::json!({ "command": "echo test" }))
            .await;

        assert!(result.content.starts_with("$ echo test\n"));
    }

    #[tokio::test]
    async fn test_streaming_exit_code_success() {
        let tool = BashTool::new(test_dir());
        #[cfg(windows)]
        let command = "$null";
        #[cfg(not(windows))]
        let command = "true";
        let result = tool
            .execute(serde_json::json!({ "command": command }))
            .await;

        assert!(!result.is_error);
        assert!(result.content.ends_with("[exit 0]"));
    }

    #[tokio::test]
    async fn test_streaming_exit_code_failure() {
        let tool = BashTool::new(test_dir());
        let result = tool
            .execute(serde_json::json!({ "command": "false" }))
            .await;

        assert!(result.is_error);
        assert!(result.content.ends_with("[exit 1]"));
    }

    #[tokio::test]
    async fn test_streaming_multiline_output() {
        let tool = BashTool::new(test_dir());
        #[cfg(windows)]
        let command = "Write-Output 'line1','line2','line3'";
        #[cfg(not(windows))]
        let command = "printf 'line1\nline2\nline3\n'";
        let result = tool
            .execute(serde_json::json!({ "command": command }))
            .await;

        assert!(!result.is_error);
        assert!(result.content.contains("line1"));
        assert!(result.content.contains("line2"));
        assert!(result.content.contains("line3"));
    }

    #[tokio::test]
    async fn test_streaming_stderr_captured() {
        let tool = BashTool::new(test_dir());
        #[cfg(windows)]
        let command = "[Console]::Error.WriteLine('stderr_msg')";
        #[cfg(not(windows))]
        let command = "echo stderr_msg >&2";
        let result = tool
            .execute(serde_json::json!({ "command": command }))
            .await;

        assert!(!result.is_error);
        assert!(result.content.contains("stderr_msg"));
    }

    #[tokio::test]
    async fn test_streaming_timeout_preserves_partial_output() {
        let tool = BashTool::new(test_dir()).with_timeout(Duration::from_millis(500));
        #[cfg(windows)]
        let command =
            "Write-Output before_sleep; Start-Sleep -Seconds 10; Write-Output after_sleep";
        #[cfg(not(windows))]
        let command = "echo before_sleep && sleep 10 && echo after_sleep";
        let result = tool
            .execute(serde_json::json!({ "command": command }))
            .await;

        assert!(result.is_error);
        assert!(result.content.contains("before_sleep"));
        assert!(result.content.contains("[timeout]"));
    }

    #[tokio::test]
    async fn continuous_output_does_not_reset_timeout_deadline() {
        let tool = BashTool::new(test_dir()).with_timeout(Duration::from_millis(300));
        #[cfg(windows)]
        let command = "1..100 | ForEach-Object { Write-Output tick; Start-Sleep -Milliseconds 50 }";
        #[cfg(not(windows))]
        let command = "i=0; while [ $i -lt 100 ]; do echo tick; sleep 0.05; i=$((i+1)); done";
        let started = std::time::Instant::now();

        let result = tool
            .execute(serde_json::json!({ "command": command }))
            .await;

        assert!(result.is_error);
        assert!(result.content.contains("tick"));
        assert!(result.content.contains("[timeout]"));
        assert!(
            started.elapsed() < Duration::from_secs(2),
            "continuous output reset the timeout deadline"
        );
    }

    #[tokio::test]
    async fn timeout_does_not_wait_for_descendant_pipe_eof() {
        let tool = BashTool::new(test_dir()).with_timeout(Duration::from_millis(300));
        #[cfg(windows)]
        let command = "$child = Start-Process powershell.exe -ArgumentList '-NoLogo','-NoProfile','-NonInteractive','-Command','Start-Sleep -Seconds 10' -NoNewWindow -PassThru; Start-Sleep -Seconds 10";
        #[cfg(not(windows))]
        let command = "sleep 10 &";
        let started = std::time::Instant::now();

        let result = tool
            .execute(serde_json::json!({ "command": command }))
            .await;

        assert!(result.is_error);
        assert!(result.content.contains("[timeout]"));
        assert!(
            started.elapsed() < Duration::from_secs(5),
            "absolute deadline waited for descendant-held pipe EOF"
        );
    }

    #[cfg(windows)]
    #[tokio::test]
    async fn windows_timeout_preserves_unterminated_stdout_and_stderr() {
        let tool = BashTool::new(test_dir()).with_timeout(Duration::from_secs(3));
        let result = tokio::time::timeout(Duration::from_secs(10), tool.execute(
            serde_json::json!({"command": "[Console]::Out.Write('stdout-without-newline'); [Console]::Out.Flush(); [Console]::Error.Write('stderr-without-newline'); [Console]::Error.Flush(); Start-Sleep -Seconds 30"})
        )).await.expect("command timeout must return");
        let (_, captured) = result.content.split_once('\n').expect("command header");
        assert!(result.is_error);
        assert!(captured.contains("[timeout]"));
        assert!(
            captured.contains("stdout-without-newline"),
            "{}",
            result.content
        );
        assert!(
            captured.contains("stderr-without-newline"),
            "{}",
            result.content
        );
    }

    #[tokio::test]
    async fn test_streaming_empty_output() {
        let tool = BashTool::new(test_dir());
        #[cfg(windows)]
        let command = "$null";
        #[cfg(not(windows))]
        let command = "true";
        let result = tool
            .execute(serde_json::json!({ "command": command }))
            .await;

        assert!(!result.is_error);
        assert!(result.content.starts_with(&format!("$ {command}\n")));
        assert!(result.content.ends_with("[exit 0]"));
    }

    #[tokio::test]
    async fn test_streaming_timeout_input_clamped() {
        let tool = BashTool::new(test_dir());
        let result = tool
            .execute(serde_json::json!({ "command": "sleep 10", "timeout_secs": 0 }))
            .await;

        assert!(result.is_error);
        assert!(result.content.contains("[timeout]"));
    }

    // --- TOOL-019: Expected exit code classification ---

    #[tokio::test]
    async fn grep_no_match_uses_platform_status() {
        let tool = BashTool::new(test_dir());
        // grep a pattern that cannot appear in any file — predictable "no match"
        let result = tool
            .execute(serde_json::json!({
                "command": "grep XYZZY_NONEXISTENT_PATTERN_42 Cargo.toml"
            }))
            .await;
        // Unix sh forwards grep status. PowerShell can also map a real failure to 1.
        assert_eq!(result.is_error, cfg!(windows), "{}", result.content);
        assert!(result.content.ends_with("[exit 1]"));
    }

    #[tokio::test]
    async fn rg_no_match_uses_platform_status() {
        // rg (ripgrep) is not pre-installed on all CI runners (macOS 14+).
        // Skip the test when rg is unavailable rather than failing on exit 127.
        if std::process::Command::new("rg")
            .arg("--version")
            .output()
            .is_err()
        {
            eprintln!("rg not found in PATH; skipping rg_no_match_uses_platform_status");
            return;
        }

        let tool = BashTool::new(test_dir());
        let result = tool
            .execute(serde_json::json!({
                "command": "rg XYZZY_NONEXISTENT_PATTERN_42 Cargo.toml"
            }))
            .await;
        assert_eq!(result.is_error, cfg!(windows), "{}", result.content);
        assert!(result.content.ends_with("[exit 1]"));
    }

    #[cfg(not(windows))]
    #[tokio::test]
    async fn test_diff_difference_is_not_error() {
        let tool = BashTool::new(test_dir());
        // diff between two different files — exit 1 = differences found
        let result = tool
            .execute(serde_json::json!({
                "command": "diff Cargo.toml src/bash_tool.rs"
            }))
            .await;
        assert!(!result.is_error);
        assert!(result.content.ends_with("[exit 1]"));
    }

    #[tokio::test]
    async fn cargo_fmt_check_difference_uses_platform_status() {
        let dir = tempfile::tempdir().expect("temp dir");
        std::fs::write(
            dir.path().join("Cargo.toml"),
            "[package]\nname = \"fmt_check_fixture\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
        )
        .expect("write Cargo.toml");
        std::fs::create_dir(dir.path().join("src")).expect("create src");
        std::fs::write(
            dir.path().join("src/main.rs"),
            "fn main(){println!(\"hi\");}\n",
        )
        .expect("write unformatted main");

        let tool = BashTool::new(dir.path().to_path_buf());
        let result = tool
            .execute(serde_json::json!({
                "command": "cargo fmt --check"
            }))
            .await;

        assert_eq!(result.is_error, cfg!(windows), "{}", result.content);
        assert!(result.content.contains("[exit 1]"));
    }

    #[tokio::test]
    async fn test_false_command_still_error() {
        let tool = BashTool::new(test_dir());
        let result = tool
            .execute(serde_json::json!({ "command": "false" }))
            .await;
        // `false` is not in the expected list — exit 1 should be treated as error
        assert!(result.is_error);
        assert!(result.content.ends_with("[exit 1]"));
    }

    #[cfg(not(windows))]
    #[tokio::test]
    async fn test_diff_trouble_exit_2_is_error() {
        let tool = BashTool::new(test_dir());
        // diff nonexistent → exit 2 (trouble), should remain error
        let result = tool
            .execute(serde_json::json!({
                "command": "diff /nonexistent_file_a /nonexistent_file_b"
            }))
            .await;
        // exit 2 from diff = trouble, not "differences found"
        assert!(result.is_error);
    }

    #[cfg(not(windows))]
    #[tokio::test]
    async fn test_grep_exit_2_is_error() {
        let tool = BashTool::new(test_dir());
        // grep with nonexistent file → exit 2
        let result = tool
            .execute(serde_json::json!({
                "command": "grep something /nonexistent_file_xyz_123"
            }))
            .await;
        // exit 2 = file not found, should remain error
        assert!(result.is_error);
    }

    #[test]
    fn test_is_expected_exit_code_unit() {
        // Exit 0 is always expected
        assert!(is_expected_exit_code("grep foo file", 0));
        for command in [
            "grep foo file",
            "rg foo file",
            "diff a b",
            "cargo fmt --check",
        ] {
            assert_eq!(is_expected_exit_code(command, 1), !cfg!(windows));
        }
        // Exit 2 is not expected for grep/rg/diff
        assert!(!is_expected_exit_code("grep foo file", 2));
        assert!(!is_expected_exit_code("rg foo file", 2));
        assert!(!is_expected_exit_code("diff a b", 2));
        // Unknown command exits are not expected
        assert!(!is_expected_exit_code("false", 1));
        assert!(!is_expected_exit_code("unknown_cmd", 1));
        // Shell operators bypass classification
        assert!(!is_expected_exit_code("grep foo | wc -l", 1));
        // cargo fmt without --check is not expected
        assert!(!is_expected_exit_code("cargo fmt", 1));
    }
}

#[cfg(all(feature = "git", any(unix, windows)))]
struct CombinedCleanup(
    std::sync::Arc<dyn talos_core::tool::ToolCleanupOwner>,
    std::sync::Arc<dyn talos_core::tool::ToolCleanupOwner>,
);
#[cfg(all(feature = "git", any(unix, windows)))]
#[async_trait]
impl talos_core::tool::ToolCleanupReceipt for CombinedCleanup {
    async fn wait(&self, timeout: Duration) -> Result<(), talos_core::tool::ToolCleanupError> {
        let started = std::time::Instant::now();
        self.0.wait(timeout).await?;
        self.1.wait(timeout.saturating_sub(started.elapsed())).await
    }
}
#[cfg(all(feature = "git", any(unix, windows)))]
impl talos_core::tool::ToolCleanupOwner for CombinedCleanup {
    fn seal(&self) {
        self.0.seal();
        self.1.seal();
    }
}
