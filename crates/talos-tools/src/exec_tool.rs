//! Direct argv-style subprocess execution tool.

use std::collections::BTreeMap;
use std::path::PathBuf;
#[cfg(not(any(unix, windows)))]
use std::process::Stdio;
use std::time::{Duration, Instant};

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
use tokio::io::{AsyncReadExt, AsyncWriteExt};
#[cfg(not(windows))]
use tokio::process::Command;
use tokio::task::JoinSet;

use crate::file_tools::{FileToolError, resolve_workspace_path};
#[cfg(windows)]
use crate::process_boundary::windows_foreground::{OwnedCommandExecutor, OwnedCommandOperation};
#[cfg(unix)]
use talos_sandbox::{OwnedCommandExecutor, OwnedCommandOperation};

const DEFAULT_TIMEOUT_SECS: u64 = 120;
const MAX_TIMEOUT_SECS: u64 = 600;
const MAX_STREAM_BYTES: usize = 32 * 1024;

/// Errors that can occur during direct exec execution.
#[derive(Debug, Error)]
pub enum ExecError {
    /// The input does not conform to the expected schema.
    #[error("invalid exec input: {0}")]
    InvalidInput(String),
    /// The command field is empty.
    #[error("command must not be empty")]
    EmptyCommand,
    /// Single-command and multi-step fields were mixed.
    #[error("command and steps are mutually exclusive")]
    MixedCommandAndSteps,
    /// Step and pipe fields were mixed.
    #[error("steps and pipes are mutually exclusive")]
    MixedStepsAndPipes,
    /// The requested execution mode is not supported by this slice.
    #[error("unsupported exec mode: {0}")]
    UnsupportedMode(String),
    /// A provided environment variable name is not allowed.
    #[error("sensitive env var names are not allowed: {0}")]
    SensitiveEnv(String),
    /// The requested working directory is invalid.
    #[error("invalid cwd: {0}")]
    InvalidCwd(String),
}

/// Input parameters for [`ExecTool`].
#[derive(Debug, Deserialize, JsonSchema)]
pub struct ExecInput {
    /// Per-process memory policy in MiB (64..=65536); omission uses 2048 MiB.
    #[serde(default, deserialize_with = "crate::process_memory::deserialize_limit")]
    #[schemars(with = "u64", range(min = 64, max = 65536))]
    pub memory_limit_mib: Option<u64>,
    /// Program name or path to execute directly in single-command mode.
    #[serde(default)]
    pub command: Option<String>,
    /// Arguments passed as argv elements. No shell parsing is performed.
    #[serde(default)]
    pub args: Vec<String>,
    /// Optional working directory, resolved inside the workspace root.
    #[serde(default)]
    pub cwd: Option<String>,
    /// Optional environment additions or overrides. Sensitive names are denied.
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    /// Optional timeout in seconds. Clamped to [1, 600]. Defaults to 120.
    #[serde(default)]
    #[schemars(range(min = 1, max = 600))]
    pub timeout_secs: Option<u64>,
    /// Starts one supervised live-session job instead of waiting for completion.
    #[serde(default)]
    pub background: bool,
    /// Sequential execution steps. When provided, top-level command fields must be omitted.
    #[serde(default)]
    pub steps: Vec<ExecStep>,
    /// Pipe chains. Each chain connects step stdout to the next step stdin.
    #[serde(default)]
    pub pipes: Vec<PipeSpec>,
    /// Execution mode for steps or pipe chains.
    #[serde(default)]
    pub mode: ExecMode,
}

/// One direct argv-style execution step.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct ExecStep {
    /// Per-process memory policy in MiB; omission inherits the request policy.
    #[serde(default, deserialize_with = "crate::process_memory::deserialize_limit")]
    #[schemars(with = "u64", range(min = 64, max = 65536))]
    pub memory_limit_mib: Option<u64>,
    /// Program name or path to execute directly.
    pub command: String,
    /// Arguments passed as argv elements. No shell parsing is performed.
    #[serde(default)]
    pub args: Vec<String>,
    /// Optional working directory, resolved inside the workspace root.
    #[serde(default)]
    pub cwd: Option<String>,
    /// Optional environment additions or overrides. Sensitive names are denied.
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    /// Optional timeout in seconds. Clamped to [1, 600]. Defaults to the request timeout.
    #[serde(default)]
    #[schemars(range(min = 1, max = 600))]
    pub timeout_secs: Option<u64>,
}

/// One direct argv-style pipe chain.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct PipeSpec {
    /// Ordered steps forming stdout-to-stdin pipes.
    #[serde(default)]
    pub steps: Vec<ExecStep>,
}

/// Multi-step execution mode.
#[derive(Debug, Default, Clone, Copy, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ExecMode {
    /// Run steps one after another, stopping on the first failure.
    #[default]
    Sequential,
    /// Run independent steps or pipe chains concurrently.
    Parallel,
}

/// A direct subprocess tool that executes one program with argv arguments.
pub struct ExecTool {
    #[cfg(any(unix, windows))]
    executor: OwnedCommandExecutor,
    workspace_root: PathBuf,
    timeout: Duration,
    max_stream_bytes: usize,
}

impl ExecTool {
    /// Creates a new `ExecTool` rooted at the given workspace.
    pub fn new(workspace_root: PathBuf) -> Self {
        Self {
            #[cfg(any(unix, windows))]
            executor: Default::default(),
            workspace_root,
            timeout: Duration::from_secs(DEFAULT_TIMEOUT_SECS),
            max_stream_bytes: MAX_STREAM_BYTES,
        }
    }

    /// Sets a custom default timeout for command execution.
    #[must_use]
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Sets the maximum retained bytes for stdout and stderr.
    #[must_use]
    pub fn with_max_stream_bytes(mut self, max_stream_bytes: usize) -> Self {
        self.max_stream_bytes = max_stream_bytes;
        self
    }

    fn parse_input(&self, input: Value) -> Result<ExecInput, ExecError> {
        let mut parsed: ExecInput =
            serde_json::from_value(input).map_err(|e| ExecError::InvalidInput(e.to_string()))?;

        // Resolve inheritance before splitting into sequential/parallel/pipeline tasks.
        // An inherited explicit request remains Some, preserving fail-closed semantics.
        for step in parsed
            .steps
            .iter_mut()
            .chain(parsed.pipes.iter_mut().flat_map(|pipe| &mut pipe.steps))
        {
            step.memory_limit_mib = step.memory_limit_mib.or(parsed.memory_limit_mib);
        }

        let has_command = parsed
            .command
            .as_deref()
            .is_some_and(|command| !command.trim().is_empty());
        if parsed.steps.is_empty() {
            if parsed.pipes.is_empty() && !has_command {
                return Err(ExecError::EmptyCommand);
            }
        } else {
            if has_command
                || !parsed.args.is_empty()
                || parsed.cwd.is_some()
                || !parsed.env.is_empty()
                || !parsed.pipes.is_empty()
            {
                if !parsed.pipes.is_empty() {
                    return Err(ExecError::MixedStepsAndPipes);
                }
                return Err(ExecError::MixedCommandAndSteps);
            }
            if parsed
                .steps
                .iter()
                .any(|step| step.command.trim().is_empty())
            {
                return Err(ExecError::EmptyCommand);
            }
        }
        if !parsed.pipes.is_empty() {
            if has_command
                || !parsed.args.is_empty()
                || parsed.cwd.is_some()
                || !parsed.env.is_empty()
            {
                return Err(ExecError::MixedCommandAndSteps);
            }
            if parsed.pipes.iter().any(|pipe| {
                pipe.steps.len() < 2 || pipe.steps.iter().any(|step| step.command.trim().is_empty())
            }) {
                return Err(ExecError::EmptyCommand);
            }
        }
        if let Some(name) = parsed.env.keys().find(|name| is_sensitive_env_name(name)) {
            return Err(ExecError::SensitiveEnv(name.clone()));
        }
        for step in &parsed.steps {
            if let Some(name) = step.env.keys().find(|name| is_sensitive_env_name(name)) {
                return Err(ExecError::SensitiveEnv(name.clone()));
            }
        }
        for pipe in &parsed.pipes {
            for step in &pipe.steps {
                if let Some(name) = step.env.keys().find(|name| is_sensitive_env_name(name)) {
                    return Err(ExecError::SensitiveEnv(name.clone()));
                }
            }
        }
        Ok(parsed)
    }

    fn resolve_cwd(&self, cwd: Option<&str>) -> Result<PathBuf, ExecError> {
        let cwd = cwd.unwrap_or(".");
        let resolved = resolve_workspace_path(&self.workspace_root, cwd)
            .map_err(|e| ExecError::InvalidCwd(e.to_string()))?;
        if !resolved.is_dir() {
            return Err(ExecError::InvalidCwd(
                FileToolError::FileNotFound(cwd.to_string()).to_string(),
            ));
        }
        Ok(resolved)
    }

    async fn run(&self, input: ExecInput) -> ToolResult {
        if !input.steps.is_empty() {
            return self.run_steps(input).await;
        }
        if !input.pipes.is_empty() {
            return self.run_pipes(input).await;
        }

        let step = ExecStep {
            memory_limit_mib: input.memory_limit_mib,
            command: input.command.clone().unwrap_or_default(),
            args: input.args.clone(),
            cwd: input.cwd.clone(),
            env: input.env.clone(),
            timeout_secs: input.timeout_secs,
        };
        let result = match self
            .run_step(&step, input.timeout_secs, Instant::now())
            .await
        {
            Ok(result) => result,
            Err(result) => return result,
        };

        let mut content = String::new();
        let step = append_step_output(&mut content, &step, &result, None, 0);
        talos_sandbox::record_command_steps(vec![step]);
        ToolResult {
            content,
            is_error: !result.success,
            continuations: Vec::new(),
            todo_presentation: None,
        }
    }

    async fn run_steps(&self, input: ExecInput) -> ToolResult {
        match input.mode {
            ExecMode::Sequential => self.run_sequential_steps(input).await,
            ExecMode::Parallel => self.run_parallel_steps(input).await,
        }
    }

    async fn run_sequential_steps(&self, input: ExecInput) -> ToolResult {
        let started = Instant::now();
        let mut content = String::new();
        content.push_str("mode: sequential\n");
        content.push_str(&format!("steps: {}\n", input.steps.len()));
        let mut is_error = false;
        let mut steps = Vec::new();

        for (index, step) in input.steps.iter().enumerate() {
            let step_started = Instant::now();
            let result = match self.run_step(step, input.timeout_secs, step_started).await {
                Ok(result) => result,
                Err(result) => return result,
            };
            content.push_str(&format!("\nstep[{index}]\n"));
            content.push_str("-------\n");
            steps.push(append_step_output(&mut content, step, &result, None, index));
            content.push('\n');
            if !result.success {
                is_error = true;
                content.push_str(&format!(
                    "\n[stopped after failed step {index}; later steps were not executed]\n"
                ));
                break;
            }
        }
        let duration = format!("duration_ms: {}\n", started.elapsed().as_millis());
        prepend_duration(&mut content, &mut steps, &duration);

        talos_sandbox::record_command_steps(steps);
        ToolResult {
            content,
            is_error,
            continuations: Vec::new(),
            todo_presentation: None,
        }
    }

    async fn run_parallel_steps(&self, input: ExecInput) -> ToolResult {
        let started = Instant::now();
        let mut set = JoinSet::new();

        for (index, step) in input.steps.iter().cloned().enumerate() {
            let workspace_root = self.workspace_root.clone();
            let default_timeout = self.timeout;
            let max_stream_bytes = self.max_stream_bytes;
            let request_timeout_secs = input.timeout_secs;
            #[cfg(any(unix, windows))]
            let operation = self.executor.operation();
            set.spawn(async move {
                let step_started = Instant::now();
                let result = run_step_inner(
                    workspace_root,
                    StepLimits {
                        default_timeout,
                        max_stream_bytes,
                        timeout_cap: None,
                        pipe_stdout: false,
                    },
                    step,
                    request_timeout_secs,
                    step_started,
                    None,
                    #[cfg(any(unix, windows))]
                    operation,
                )
                .await;
                (index, result)
            });
        }

        let mut results: Vec<Option<(ExecStep, Result<StepExecution, ToolResult>)>> =
            (0..input.steps.len()).map(|_| None).collect();
        while let Some(joined) = set.join_next().await {
            match joined {
                Ok((index, result)) => {
                    results[index] = Some((input.steps[index].clone(), result));
                }
                Err(e) => {
                    return ToolResult::error(format!("parallel step task failed: {e}"));
                }
            }
        }

        let mut content = String::new();
        content.push_str(&format!("duration_ms: {}\n", started.elapsed().as_millis()));
        content.push_str("mode: parallel\n");
        content.push_str(&format!("steps: {}\n", input.steps.len()));
        let mut is_error = false;
        let mut steps = Vec::new();

        for (index, result) in results.into_iter().enumerate() {
            let Some((step, result)) = result else {
                return ToolResult::error(format!("parallel step {index} did not report a result"));
            };
            let result = match result {
                Ok(result) => result,
                Err(result) => return result,
            };
            content.push_str(&format!("\nstep[{index}]\n"));
            content.push_str("-------\n");
            steps.push(append_step_output(
                &mut content,
                &step,
                &result,
                None,
                index,
            ));
            content.push('\n');
            is_error |= !result.success;
        }

        talos_sandbox::record_command_steps(steps);
        ToolResult {
            content,
            is_error,
            continuations: Vec::new(),
            todo_presentation: None,
        }
    }

    async fn run_pipes(&self, input: ExecInput) -> ToolResult {
        match input.mode {
            ExecMode::Sequential => self.run_sequential_pipes(input).await,
            ExecMode::Parallel => self.run_parallel_pipes(input).await,
        }
    }

    async fn run_sequential_pipes(&self, input: ExecInput) -> ToolResult {
        let started = Instant::now();
        let mut content = String::new();
        content.push_str("mode: pipes\n");
        content.push_str("pipe_mode: sequential\n");
        content.push_str(&format!("pipes: {}\n", input.pipes.len()));
        let mut is_error = false;
        let mut steps = Vec::new();

        for (index, pipe) in input.pipes.iter().enumerate() {
            let result = match self.run_pipe(pipe, input.timeout_secs).await {
                Ok(result) => result,
                Err(result) => return result,
            };
            content.push_str(&format!("\npipe[{index}]\n"));
            content.push_str("-------\n");
            append_pipe_output(&mut content, &mut steps, pipe, &result, index);
            content.push('\n');
            is_error |= !result.success;
            if !result.success {
                content.push_str(&format!(
                    "\n[stopped after failed pipe {index}; later pipes were not executed]\n"
                ));
                break;
            }
        }
        let duration = format!("duration_ms: {}\n", started.elapsed().as_millis());
        prepend_duration(&mut content, &mut steps, &duration);

        talos_sandbox::record_command_steps(steps);
        ToolResult {
            content,
            is_error,
            continuations: Vec::new(),
            todo_presentation: None,
        }
    }

    async fn run_parallel_pipes(&self, input: ExecInput) -> ToolResult {
        let started = Instant::now();
        let mut set = JoinSet::new();

        for (index, pipe) in input.pipes.iter().cloned().enumerate() {
            let tool = self.clone_for_task();
            let request_timeout_secs = input.timeout_secs;
            set.spawn(async move {
                let result = tool.run_pipe(&pipe, request_timeout_secs).await;
                (index, pipe, result)
            });
        }

        let mut results: Vec<Option<(PipeSpec, Result<PipeExecution, ToolResult>)>> =
            (0..input.pipes.len()).map(|_| None).collect();
        while let Some(joined) = set.join_next().await {
            match joined {
                Ok((index, pipe, result)) => {
                    results[index] = Some((pipe, result));
                }
                Err(e) => return ToolResult::error(format!("parallel pipe task failed: {e}")),
            }
        }

        let mut content = String::new();
        content.push_str(&format!("duration_ms: {}\n", started.elapsed().as_millis()));
        content.push_str("mode: pipes\n");
        content.push_str("pipe_mode: parallel\n");
        content.push_str(&format!("pipes: {}\n", input.pipes.len()));
        let mut is_error = false;
        let mut steps = Vec::new();

        for (index, result) in results.into_iter().enumerate() {
            let Some((pipe, result)) = result else {
                return ToolResult::error(format!("parallel pipe {index} did not report a result"));
            };
            let result = match result {
                Ok(result) => result,
                Err(result) => return result,
            };
            content.push_str(&format!("\npipe[{index}]\n"));
            content.push_str("-------\n");
            append_pipe_output(&mut content, &mut steps, &pipe, &result, index);
            content.push('\n');
            is_error |= !result.success;
        }

        talos_sandbox::record_command_steps(steps);
        ToolResult {
            content,
            is_error,
            continuations: Vec::new(),
            todo_presentation: None,
        }
    }

    async fn run_step(
        &self,
        step: &ExecStep,
        request_timeout_secs: Option<u64>,
        started: Instant,
    ) -> Result<StepExecution, ToolResult> {
        run_step_inner(
            self.workspace_root.clone(),
            StepLimits {
                default_timeout: self.timeout,
                max_stream_bytes: self.max_stream_bytes,
                timeout_cap: None,
                pipe_stdout: false,
            },
            step.clone(),
            request_timeout_secs,
            started,
            None,
            #[cfg(any(unix, windows))]
            self.executor.operation(),
        )
        .await
    }

    fn clone_for_task(&self) -> Self {
        Self {
            #[cfg(any(unix, windows))]
            executor: self.executor.clone(),
            workspace_root: self.workspace_root.clone(),
            timeout: self.timeout,
            max_stream_bytes: self.max_stream_bytes,
        }
    }

    async fn run_pipe(
        &self,
        pipe: &PipeSpec,
        request_timeout_secs: Option<u64>,
    ) -> Result<PipeExecution, ToolResult> {
        let started = Instant::now();
        let mut previous_stdout = None;
        let mut step_results = Vec::new();

        for (index, step) in pipe.steps.iter().enumerate() {
            let pipe_stdout = index + 1 < pipe.steps.len();
            let result = self
                .run_step_with_stdin(
                    step,
                    request_timeout_secs,
                    previous_stdout.take(),
                    pipe_stdout,
                )
                .await?;
            previous_stdout = pipe_stdout.then(|| result.stdout.content.clone());
            let success = result.success;
            step_results.push(result);
            if !success {
                break;
            }
        }

        let timed_out = step_results
            .iter()
            .any(|result| result.marker == Some("timeout"));
        let success = !timed_out
            && step_results.len() == pipe.steps.len()
            && step_results.iter().all(|result| result.success);
        Ok(PipeExecution {
            duration_ms: started.elapsed().as_millis(),
            success,
            timed_out,
            steps: step_results,
        })
    }

    async fn run_step_with_stdin(
        &self,
        step: &ExecStep,
        request_timeout_secs: Option<u64>,
        stdin_data: Option<Vec<u8>>,
        pipe_stdout: bool,
    ) -> Result<StepExecution, ToolResult> {
        run_step_inner(
            self.workspace_root.clone(),
            StepLimits {
                default_timeout: self.timeout,
                max_stream_bytes: self.max_stream_bytes,
                pipe_stdout,
                timeout_cap: Some(
                    request_timeout_secs
                        .map(|secs| Duration::from_secs(secs.clamp(1, MAX_TIMEOUT_SECS)))
                        .unwrap_or(self.timeout),
                ),
            },
            step.clone(),
            request_timeout_secs,
            Instant::now(),
            stdin_data,
            #[cfg(any(unix, windows))]
            self.executor.operation(),
        )
        .await
    }
}

#[async_trait]
impl AgentTool for ExecTool {
    #[cfg(any(unix, windows))]
    fn cleanup_receipt(&self) -> Option<std::sync::Arc<dyn talos_core::tool::ToolCleanupOwner>> {
        Some(std::sync::Arc::new(self.executor.clone()))
    }

    fn execution_working_directory(&self) -> Option<PathBuf> {
        Some(self.workspace_root.clone())
    }

    fn invocation_execution_directories(&self, input: &Value) -> Option<Vec<PathBuf>> {
        let parsed = self.parse_input(input.clone()).ok()?;
        if !parsed.steps.is_empty() {
            parsed
                .steps
                .iter()
                .map(|step| self.resolve_cwd(step.cwd.as_deref()).ok())
                .collect()
        } else if !parsed.pipes.is_empty() {
            parsed
                .pipes
                .iter()
                .flat_map(|pipe| &pipe.steps)
                .map(|step| self.resolve_cwd(step.cwd.as_deref()).ok())
                .collect()
        } else {
            Some(vec![self.resolve_cwd(parsed.cwd.as_deref()).ok()?])
        }
    }

    fn invocation_review_configuration(&self) -> Option<Value> {
        Some(serde_json::json!({
            "backend": "direct-argv",
            "workspace_root": self.workspace_root.to_str()?,
            "default_timeout_ms": self.timeout.as_millis(),
            "maximum_timeout_secs": MAX_TIMEOUT_SECS,
            "maximum_stream_bytes": self.max_stream_bytes,
            "environment": "inherited with validated per-step overrides",
        }))
    }

    fn name(&self) -> &str {
        "exec"
    }

    fn description(&self) -> &str {
        "Literal argv, steps or pipes; no shell parsing/redirection/globbing. Prefer dedicated tools; call available shell tools directly for shell syntax. Foreground by default; single-command background only for independent concurrency or service/client coordination. Optional memory_limit_mib: integer 64..65536, default 2048 MiB per process; steps inherit the request unless overridden. Not RSS or a process-tree quota. Explicit setup failure refuses startup; omitted Unix limits are best-effort."
    }

    fn parameters(&self) -> Value {
        talos_core::tool_parameters!(ExecInput)
    }

    fn is_read_only(&self) -> bool {
        false
    }

    fn nature(&self) -> ToolNature {
        ToolNature::Execute
    }

    fn family(&self) -> ToolFamily {
        ToolFamily::Shell
    }

    fn permission_profile(&self, input: &Value) -> Vec<ToolPermissionFacet> {
        let mut profile = Vec::new();
        if let Some(steps) = input.get("steps").and_then(Value::as_array) {
            for step in steps {
                push_step_permission_profile(&mut profile, step);
            }
        } else if let Some(pipes) = input.get("pipes").and_then(Value::as_array) {
            for pipe in pipes {
                if let Some(steps) = pipe.get("steps").and_then(Value::as_array) {
                    for step in steps {
                        push_step_permission_profile(&mut profile, step);
                    }
                }
            }
        } else {
            push_step_permission_profile(&mut profile, input);
        }
        if input.get("background").and_then(Value::as_bool) == Some(true)
            && let Some(foreground_resource) =
                profile.first().and_then(|facet| facet.resource.as_deref())
        {
            profile.push(
                ToolPermissionFacet::with_resource(
                    ToolNature::Execute,
                    format!("background:{}:{foreground_resource}", self.name()),
                    ToolResourceKind::Command,
                )
                .with_description("exec supervised background"),
            );
        }
        profile
    }

    fn summary_fields(&self) -> &'static [&'static str] {
        &["command", "steps", "cwd", "background", "memory_limit_mib"]
    }

    fn execution_admission(&self, input: &Value) -> Result<ToolExecutionAdmission, String> {
        let parsed = self
            .parse_input(input.clone())
            .map_err(|error| error.to_string())?;
        if !parsed.background {
            return Ok(ToolExecutionAdmission::Foreground);
        }
        #[cfg(windows)]
        {
            if !parsed.steps.is_empty()
                || !parsed.pipes.is_empty()
                || parsed.mode == ExecMode::Parallel
            {
                return Err(
                    "unsupported_background_shape: exec requires one top-level command".to_owned(),
                );
            }
            let command = parsed.command.as_deref().unwrap_or_default();
            if has_detached_exec_shape(command, &parsed.args) {
                return Err("unsupported_background_shape: detached command".to_owned());
            }
            let timeout = parsed
                .timeout_secs
                .map(|seconds| Duration::from_secs(seconds.clamp(1, MAX_TIMEOUT_SECS)))
                .unwrap_or(self.timeout);
            Ok(ToolExecutionAdmission::Background(BackgroundJobRequest {
                tool_name: self.name().to_owned(),
                timeout,
            }))
        }
        #[cfg(unix)]
        {
            if !parsed.steps.is_empty()
                || !parsed.pipes.is_empty()
                || parsed.mode == ExecMode::Parallel
            {
                return Err(
                    "unsupported_background_shape: exec requires one top-level command".to_owned(),
                );
            }
            let command = parsed.command.as_deref().unwrap_or_default();
            if has_detached_exec_shape(command, &parsed.args) {
                return Err("unsupported_background_shape: detached command".to_owned());
            }
            let timeout = parsed
                .timeout_secs
                .map(|seconds| Duration::from_secs(seconds.clamp(1, MAX_TIMEOUT_SECS)))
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
        #[cfg(windows)]
        {
            let parsed = match self.parse_input(input) {
                Ok(parsed) if parsed.background => parsed,
                Ok(_) => return ToolExecutionOutput::error("background intent is missing"),
                Err(error) => return ToolExecutionOutput::error(error.to_string()),
            };
            let command_name = parsed.command.as_deref().unwrap_or_default();
            let cwd = match self.resolve_cwd(parsed.cwd.as_deref()) {
                Ok(cwd) => cwd,
                Err(error) => return ToolExecutionOutput::error(error.to_string()),
            };
            let launcher = crate::process_boundary::WindowsBackgroundLauncher::new(
                command_name.to_owned(),
                parsed.args,
                cwd,
                parsed.env,
            );
            let memory = match crate::process_memory::ProcessMemoryPolicy::resolve(
                parsed.memory_limit_mib,
                Default::default(),
            ) {
                Ok(memory) => memory,
                Err(error) => return ToolExecutionOutput::error(error),
            };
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
            let parsed = match self.parse_input(input) {
                Ok(parsed) if parsed.background => parsed,
                Ok(_) => return ToolExecutionOutput::error("background intent is missing"),
                Err(error) => return ToolExecutionOutput::error(error.to_string()),
            };
            let command_name = parsed.command.as_deref().unwrap_or_default();
            let cwd = match self.resolve_cwd(parsed.cwd.as_deref()) {
                Ok(cwd) => cwd,
                Err(error) => return ToolExecutionOutput::error(error.to_string()),
            };
            let mut command = Command::new(command_name);
            command.args(&parsed.args).current_dir(cwd);
            scrub_and_apply_env(&mut command, &parsed.env);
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
        let parsed = match self.parse_input(input) {
            Ok(parsed) => parsed,
            Err(e) => return ToolResult::error(e.to_string()),
        };
        self.run(parsed).await
    }
}

#[cfg(any(unix, windows))]
fn has_detached_exec_shape(command: &str, args: &[String]) -> bool {
    let program = std::path::Path::new(command)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(command);
    matches!(program, "nohup" | "daemon" | "daemonize" | "setsid")
        || args.iter().any(|arg| {
            matches!(
                arg.as_str(),
                "--daemon" | "--daemonize" | "--detach" | "--background" | "-d"
            )
        })
}

struct StepExecution {
    memory_evidence: Option<String>,
    cwd: PathBuf,
    duration_ms: u128,
    exit_code: Option<i32>,
    success: bool,
    marker: Option<&'static str>,
    pipe_stdout: bool,
    stdout: BoundedOutput,
    stderr: BoundedOutput,
}

struct PipeExecution {
    duration_ms: u128,
    success: bool,
    timed_out: bool,
    steps: Vec<StepExecution>,
}

#[derive(Clone)]
struct BoundedOutput {
    content: Vec<u8>,
    total_bytes: usize,
}

impl BoundedOutput {
    #[cfg(not(any(unix, windows)))]
    fn from_error(message: String) -> Self {
        Self {
            content: message.into_bytes(),
            total_bytes: 0,
        }
    }

    fn as_text(&self, prefix_only: bool) -> String {
        if !self.truncated() {
            return String::from_utf8_lossy(&self.content).into_owned();
        }
        let split = if prefix_only {
            self.content.len()
        } else {
            self.content.len().div_ceil(2)
        };
        let (head, tail) = self.content.split_at(split);
        format!(
            "{}\n[{} bytes lost during capture]\n{}",
            String::from_utf8_lossy(head),
            self.total_bytes - self.content.len(),
            String::from_utf8_lossy(tail)
        )
    }

    fn truncated(&self) -> bool {
        self.total_bytes > self.content.len()
    }
}

struct StepLimits {
    default_timeout: Duration,
    max_stream_bytes: usize,
    timeout_cap: Option<Duration>,
    pipe_stdout: bool,
}

async fn run_step_inner(
    workspace_root: PathBuf,
    limits: StepLimits,
    step: ExecStep,
    request_timeout_secs: Option<u64>,
    started: Instant,
    stdin_data: Option<Vec<u8>>,
    #[cfg(any(unix, windows))] operation: OwnedCommandOperation,
) -> Result<StepExecution, ToolResult> {
    let StepLimits {
        default_timeout,
        max_stream_bytes,
        timeout_cap,
        pipe_stdout,
    } = limits;
    let cwd = match resolve_exec_cwd(&workspace_root, step.cwd.as_deref()) {
        Ok(cwd) => cwd,
        Err(e) => return Err(ToolResult::error(e.to_string())),
    };
    let timeout = step
        .timeout_secs
        .or(request_timeout_secs)
        .map(|secs| Duration::from_secs(secs.clamp(1, MAX_TIMEOUT_SECS)))
        .unwrap_or(default_timeout);
    // Pipeline request budgets constrain step overrides inside the owner so
    // timeout output is returned only after that operation confirms cleanup.
    let timeout = timeout_cap.map_or(timeout, |cap| timeout.min(cap));

    #[cfg(windows)]
    {
        let memory = crate::process_memory::ProcessMemoryPolicy::resolve(
            step.memory_limit_mib,
            Default::default(),
        )
        .map_err(ToolResult::error)?;
        let output = operation
            .execute_tool_command(
                &step.command,
                &step.args,
                &cwd,
                &step.env,
                stdin_data,
                timeout,
                max_stream_bytes,
                pipe_stdout,
                memory,
            )
            .await
            .map_err(|failure| {
                ToolResult::error(format!(
                    "process start: {:?}; {}",
                    failure.start_state, failure.message
                ))
            })?;
        let bounded = |bytes: Vec<u8>, total_bytes| BoundedOutput {
            content: bytes.into_iter().take(max_stream_bytes).collect(),
            total_bytes,
        };
        Ok(StepExecution {
            pipe_stdout,
            memory_evidence: Some(
                "memory child evidence: Windows Job configured before resume".to_owned(),
            ),
            cwd,
            duration_ms: started.elapsed().as_millis(),
            exit_code: if output.timed_out {
                None
            } else {
                output.output.status.code()
            },
            success: !output.timed_out && output.output.status.success(),
            marker: output.timed_out.then_some("timeout"),
            stdout: bounded(output.output.stdout, output.stdout_total),
            stderr: bounded(output.output.stderr, output.stderr_total),
        })
    }

    #[cfg(unix)]
    {
        let memory = crate::process_memory::ProcessMemoryPolicy::resolve(
            step.memory_limit_mib,
            Default::default(),
        )
        .map_err(ToolResult::error)?;
        let mut command = Command::new(&step.command);
        command.args(&step.args).current_dir(&cwd);
        scrub_and_apply_env(&mut command, &step.env);
        // The supervisor owns setsid; do not install the terminal hook twice.
        let evidence =
            crate::process_boundary::apply_memory_hardening_with_evidence(&mut command, memory)
                .map_err(|error| {
                    ToolResult::error(format!("memory channel setup failed: {error}"))
                })?;
        let capture = std::sync::Arc::new(talos_sandbox::CommandCapture::default());
        let output = operation
            .execute_diagnostic(
                command.into_std(),
                timeout,
                max_stream_bytes,
                stdin_data,
                capture.clone(),
                pipe_stdout,
            )
            .await
            .map_err(|error| ToolResult::error(error.to_string()))?;
        let timed_out = capture.timed_out.load(std::sync::atomic::Ordering::SeqCst);
        Ok(StepExecution {
            pipe_stdout,
            memory_evidence: Some(evidence.describe()),
            cwd,
            duration_ms: started.elapsed().as_millis(),
            exit_code: if timed_out {
                None
            } else {
                output.status.code()
            },
            success: !timed_out && output.status.success(),
            marker: timed_out.then_some("timeout"),
            stdout: BoundedOutput {
                content: output.stdout,
                total_bytes: capture
                    .stdout_bytes
                    .load(std::sync::atomic::Ordering::SeqCst),
            },
            stderr: BoundedOutput {
                content: output.stderr,
                total_bytes: capture
                    .stderr_bytes
                    .load(std::sync::atomic::Ordering::SeqCst),
            },
        })
    }
    #[cfg(not(any(unix, windows)))]
    {
        let mut cmd = Command::new(&step.command);
        cmd.args(&step.args)
            .current_dir(&cwd)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        crate::process_boundary::isolate_terminal_input(&mut cmd, stdin_data.is_some());
        scrub_and_apply_env(&mut cmd, &step.env);

        let memory = crate::process_memory::ProcessMemoryPolicy::resolve(
            step.memory_limit_mib,
            Default::default(),
        )
        .map_err(ToolResult::error)?;
        #[cfg(unix)]
        let evidence =
            crate::process_boundary::apply_memory_hardening_with_evidence(&mut cmd, memory)
                .map_err(|error| {
                    ToolResult::error(format!("memory evidence channel setup failed: {error}"))
                })?;

        let mut child = match cmd.spawn() {
            Ok(child) => child,
            Err(e) => {
                return Err(ToolResult::error(format!(
                    "failed to spawn '{}': {e}",
                    step.command
                )));
            }
        };
        #[cfg(unix)]
        let memory_evidence = Some(evidence.describe());
        #[cfg(not(unix))]
        let memory_evidence = None;
        drop(cmd);

        let stdout = child.stdout.take().expect("stdout is piped");
        let stderr = child.stderr.take().expect("stderr is piped");
        let stdin_task = stdin_data.map(|data| {
            let mut stdin = child.stdin.take().expect("stdin is piped");
            tokio::spawn(async move {
                let _ = stdin.write_all(&data).await;
            })
        });
        let stdout_task = tokio::spawn(read_bounded(stdout, max_stream_bytes, pipe_stdout));
        let stderr_task = tokio::spawn(read_bounded(stderr, max_stream_bytes, false));
        #[cfg(unix)]
        let process_group = child
            .id()
            .and_then(|pid| i32::try_from(pid).ok())
            .filter(|pid| *pid > 0)
            .ok_or_else(|| ToolResult::error("child process group identity unavailable"))?;

        let wait_status = tokio::select! {
            status = child.wait() => {
                match status {
                    Ok(status) => Some(status),
                    Err(e) => return Err(ToolResult::error(format!("failed to wait for child: {e}"))),
                }
            }
            _ = tokio::time::sleep(timeout) => {
                #[cfg(unix)]
                crate::process_boundary::signal_process_group(process_group, libc::SIGKILL)
                    .map_err(ToolResult::error)?;
                let _ = child.kill().await;
                let _ = child.wait().await;
                None
            }
        };

        let stdout = stdout_task
            .await
            .unwrap_or_else(|e| BoundedOutput::from_error(format!("stdout reader failed: {e}")));
        let stderr = stderr_task
            .await
            .unwrap_or_else(|e| BoundedOutput::from_error(format!("stderr reader failed: {e}")));
        if let Some(task) = stdin_task {
            let _ = task.await;
        }
        let duration_ms = started.elapsed().as_millis();

        let Some(status) = wait_status else {
            return Ok(StepExecution {
                pipe_stdout,
                memory_evidence,
                cwd,
                duration_ms,
                exit_code: None,
                success: false,
                marker: Some("timeout"),
                stdout,
                stderr,
            });
        };
        let exit_code = status.code().unwrap_or(-1);
        Ok(StepExecution {
            pipe_stdout,
            memory_evidence,
            cwd,
            duration_ms,
            exit_code: Some(exit_code),
            success: status.success(),
            marker: None,
            stdout,
            stderr,
        })
    }
}

fn resolve_exec_cwd(
    workspace_root: &std::path::Path,
    cwd: Option<&str>,
) -> Result<PathBuf, ExecError> {
    let cwd = cwd.unwrap_or(".");
    let resolved = resolve_workspace_path(workspace_root, cwd)
        .map_err(|e| ExecError::InvalidCwd(e.to_string()))?;
    if !resolved.is_dir() {
        return Err(ExecError::InvalidCwd(
            FileToolError::FileNotFound(cwd.to_string()).to_string(),
        ));
    }
    Ok(resolved)
}

#[cfg(not(windows))]
fn scrub_and_apply_env(cmd: &mut Command, env: &BTreeMap<String, String>) {
    for name in talos_sandbox::hardening::ProcessHardening::dangerous_env_var_names() {
        cmd.env_remove(name);
    }
    for (name, value) in env {
        cmd.env(name, value);
    }
}

#[cfg(not(any(unix, windows)))]
async fn read_bounded<R>(mut reader: R, limit: usize, pipe_stdout: bool) -> BoundedOutput
where
    R: tokio::io::AsyncRead + Unpin,
{
    let mut retained = talos_sandbox::CommandStream::new(limit, pipe_stdout);
    let mut total = 0usize;
    let mut buffer = [0u8; 8192];
    loop {
        match reader.read(&mut buffer).await {
            Ok(0) => break,
            Ok(n) => {
                total += n;
                retained.push(&buffer[..n]);
            }
            Err(e) => {
                let message = format!("[read error: {e}]");
                total += message.len();
                retained.push(message.as_bytes());
                break;
            }
        }
    }
    BoundedOutput {
        content: retained.into_bytes(),
        total_bytes: total,
    }
}

fn prepend_duration(
    content: &mut String,
    steps: &mut [talos_sandbox::CommandStep],
    duration: &str,
) {
    content.insert_str(0, duration);
    for step in steps {
        for range in [&mut step.stdout, &mut step.stderr] {
            range.start += duration.len();
            range.end += duration.len();
        }
    }
}

fn append_step_output(
    output: &mut String,
    step: &ExecStep,
    result: &StepExecution,
    pipe: Option<usize>,
    index: usize,
) -> talos_sandbox::CommandStep {
    if let Some(evidence) = &result.memory_evidence {
        output.push_str(evidence);
        output.push('\n');
    }
    if let Ok(memory) = crate::process_memory::ProcessMemoryPolicy::resolve(
        step.memory_limit_mib,
        Default::default(),
    ) {
        output.push_str(&memory.describe());
        output.push('\n');
    }
    output.push_str(&format!("command: {}\n", step.command));
    output.push_str(&format!("args: {}\n", step.args.len()));
    output.push_str(&format!("cwd: {}\n", result.cwd.display()));
    if !step.env.is_empty() {
        let names = step.env.keys().cloned().collect::<Vec<_>>().join(", ");
        output.push_str(&format!("env: {names} (values redacted)\n"));
    }
    output.push_str(&format!("duration_ms: {}\n", result.duration_ms));
    if let Some(exit_code) = result.exit_code {
        output.push_str(&format!("exit_code: {exit_code}\n"));
    }
    if let Some(marker) = result.marker {
        output.push_str(&format!("[{marker}]\n"));
    } else if result.exit_code.is_none() {
        output.push_str("[no exit code]\n");
    }
    output.push_str(&format!(
        "\nstdout ({} bytes):\n",
        result.stdout.total_bytes
    ));
    let start = output.len();
    output.push_str(&result.stdout.as_text(result.pipe_stdout));
    let stdout = start..output.len();
    if result.stdout.truncated() {
        output.push_str(&format!(
            "\n[stdout truncated at {} bytes]",
            result.stdout.content.len()
        ));
    }
    output.push_str(&format!(
        "\n\nstderr ({} bytes):\n",
        result.stderr.total_bytes
    ));
    let start = output.len();
    output.push_str(&result.stderr.as_text(false));
    let stderr = start..output.len();
    if result.stderr.truncated() {
        output.push_str(&format!(
            "\n[stderr truncated at {} bytes]",
            result.stderr.content.len()
        ));
    }
    talos_sandbox::CommandStep {
        pipe,
        index,
        exit_code: result.exit_code,
        timed_out: result.marker == Some("timeout"),
        stdout,
        stderr,
        lost: [
            result
                .stdout
                .total_bytes
                .saturating_sub(result.stdout.content.len()),
            result
                .stderr
                .total_bytes
                .saturating_sub(result.stderr.content.len()),
        ],
    }
}

fn append_pipe_output(
    output: &mut String,
    steps: &mut Vec<talos_sandbox::CommandStep>,
    pipe: &PipeSpec,
    result: &PipeExecution,
    pipe_index: usize,
) {
    output.push_str(&format!("steps: {}\n", pipe.steps.len()));
    output.push_str(&format!("duration_ms: {}\n", result.duration_ms));
    if result.timed_out {
        output.push_str("[timeout]\n");
    }
    for (index, (step, step_result)) in pipe.steps.iter().zip(&result.steps).enumerate() {
        output.push_str(&format!("\npipe_step[{index}]\n"));
        output.push_str("------------\n");
        steps.push(append_step_output(
            output,
            step,
            step_result,
            Some(pipe_index),
            index,
        ));
        output.push('\n');
    }
}

fn push_step_permission_profile(profile: &mut Vec<ToolPermissionFacet>, input: &Value) {
    let command = input
        .get("command")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    profile.push(
        ToolPermissionFacet::with_resource(ToolNature::Execute, command, ToolResourceKind::Command)
            .with_description("direct process execution"),
    );
    if let Some(cwd) = input.get("cwd").and_then(Value::as_str) {
        profile.push(
            ToolPermissionFacet::with_resource(
                ToolNature::Read,
                cwd.to_string(),
                ToolResourceKind::Path,
            )
            .with_description("working directory"),
        );
    }
}

fn is_sensitive_env_name(name: &str) -> bool {
    let name = name.to_ascii_uppercase();
    name.contains("KEY")
        || name.contains("TOKEN")
        || name.contains("SECRET")
        || name.contains("PASSWORD")
        || name.contains("CREDENTIAL")
        || name.contains("COOKIE")
        || name.contains("AUTH")
}

#[cfg(test)]
mod tests {
    #[cfg(windows)]
    #[test]
    fn windows_memory_step_probe() {
        let Some(expected) = std::env::var_os("TALOS_MEMORY_STEP_ALLOCATION") else {
            return;
        };
        // Pipeline consumers must drain the preceding test harness output.
        let mut input = String::new();
        std::io::Read::read_to_string(&mut std::io::stdin(), &mut input).expect("pipeline input");
        let mut allocation = Vec::<u8>::new();
        let allowed = allocation.try_reserve_exact(192 * 1024 * 1024).is_ok();
        assert_eq!(allowed, expected == "allowed");
        println!(
            "memory-step-allocation={}",
            if allowed { "allowed" } else { "denied" }
        );
    }

    #[cfg(windows)]
    #[tokio::test]
    async fn windows_memory_inheritance_and_override_reach_composed_children() {
        let (tool, _temp) = tool_with_temp_workspace();
        let executable = std::env::current_exe().expect("test executable");
        let inherited = serde_json::json!({
            "command":executable,
            "args":["--exact","exec_tool::tests::windows_memory_step_probe","--nocapture","--test-threads=1"],
            "env":{"TALOS_MEMORY_STEP_ALLOCATION":"denied"}
        });
        let mut overridden = inherited.clone();
        overridden["memory_limit_mib"] = serde_json::json!(256);
        overridden["env"]["TALOS_MEMORY_STEP_ALLOCATION"] = serde_json::json!("allowed");
        for mode in ["sequential", "parallel"] {
            for pipes in [false, true] {
                let mut request = serde_json::json!({"mode":mode,"memory_limit_mib":128});
                if pipes {
                    request["pipes"] = serde_json::json!([
                        {"steps":[inherited.clone(),overridden.clone()]},
                        {"steps":[overridden.clone(),inherited.clone()]}
                    ]);
                } else {
                    request["steps"] = serde_json::json!([inherited.clone(), overridden.clone()]);
                }
                let result = tool.execute(request).await;
                assert!(!result.is_error, "{mode} pipes={pipes}: {}", result.content);
                assert!(result.content.contains("memory-step-allocation=allowed"));
                assert!(result.content.contains("memory-step-allocation=denied"));
            }
        }
        let receipt = tool.cleanup_receipt().expect("aggregate owner");
        receipt.seal();
        receipt
            .wait(Duration::from_secs(5))
            .await
            .expect("all composed children cleaned");
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn pipeline_timeout_retains_output_and_confirms_cleanup_before_return() {
        let (tool, temp) = tool_with_temp_workspace();
        let result = tool.execute(serde_json::json!({"timeout_secs":1,"pipes":[{"steps":[
            {"command":"sh","args":["-c","printf retained; (sleep 2; touch escaped) & wait"],"timeout_secs":30},
            {"command":"touch","args":["forbidden"]}
        ]}]})).await;
        assert!(result.is_error);
        assert!(result.content.contains("retained"), "{}", result.content);
        assert!(result.content.contains("[timeout]"), "{}", result.content);
        let receipt = tool.cleanup_receipt().expect("aggregate owner");
        receipt.seal();
        receipt
            .wait(Duration::from_millis(100))
            .await
            .expect("cleanup already confirmed before result");
        tokio::time::sleep(Duration::from_millis(1200)).await;
        assert!(!temp.path().join("escaped").exists());
        assert!(!temp.path().join("forbidden").exists());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn cancelled_foreground_exec_prevents_late_descendant_effect() {
        let (tool, temp) = tool_with_temp_workspace();
        let receipt = tool.cleanup_receipt().expect("aggregate cleanup owner");
        let task = tokio::spawn(async move {
            tool.execute(serde_json::json!({"command":"sh", "args":["-c",
                "printf started > started; (sleep 1; printf escaped > escaped) & wait"]}))
                .await
        });
        let started = tokio::time::timeout(Duration::from_secs(3), async {
            while !temp.path().join("started").exists() {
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
        assert!(started.is_ok(), "payload must start before cancellation");
        tokio::time::sleep(Duration::from_millis(1200)).await;
        assert!(
            !temp.path().join("escaped").exists(),
            "cancelled operation left a live descendant"
        );
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn foreground_timeout_does_not_wait_for_descendant_pipe_eof() {
        let (tool, _temp) = tool_with_temp_workspace();
        let result = tokio::time::timeout(
            Duration::from_millis(1800),
            tool.execute(serde_json::json!({
                "command":"sh", "args":["-c", "sleep 3 & wait"], "timeout_secs":1
            })),
        )
        .await
        .expect("one-second timeout must not wait for descendant pipe EOF");
        assert!(result.is_error);
        assert!(result.content.contains("[timeout]"));
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn memory_child_evidence_is_metadata_not_pipeline_input() {
        let (tool, _temp) = tool_with_temp_workspace();
        let result = tool
            .execute(serde_json::json!({"pipes":[{"steps":[
                {"command":"printf", "args":["payload-only"]},
                {"command":"cat"}
            ]}]}))
            .await;
        assert!(!result.is_error, "{}", result.content);
        assert_eq!(result.content.matches("memory child evidence:").count(), 2);
        assert!(
            result.content.contains("effective_soft_bytes="),
            "{}",
            result.content
        );
        assert!(
            result.content.contains("effective_hard_bytes="),
            "{}",
            result.content
        );
        assert_eq!(result.content.matches("payload-only").count(), 2);
    }

    #[cfg(windows)]
    #[tokio::test]
    async fn cancelled_foreground_memory_command_remains_owned_by_tool_cleanup() {
        let (tool, temp) = tool_with_temp_workspace();
        let tool = std::sync::Arc::new(tool);
        let receipt = tool.cleanup_receipt().expect("aggregate cleanup owner");
        let running = tool.clone();
        let task = tokio::spawn(async move {
            running.execute(serde_json::json!({
                "command":"powershell.exe",
                "args":["-NoLogo", "-NoProfile", "-NonInteractive", "-Command",
                    "[IO.File]::WriteAllText('started', 'yes'); Start-Sleep -Seconds 30; [IO.File]::WriteAllText('escaped', 'bad')"],
                "memory_limit_mib":2048
            })).await
        });
        let started = tokio::time::timeout(Duration::from_secs(15), async {
            while !temp.path().join("started").exists() {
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
            .expect("Job and IO cleanup must finish after caller cancellation");
        assert!(
            started.is_ok(),
            "child must start before testing cancellation"
        );
        assert!(!temp.path().join("escaped").exists());
        let refused = tool.execute(serde_json::json!({"command":"powershell.exe", "args":["-Command", "'must not launch'"]})).await;
        assert!(refused.is_error, "sealed host must refuse another command");
    }

    #[cfg(target_os = "linux")]
    #[tokio::test]
    async fn memory_inheritance_reaches_real_sequential_parallel_and_pipeline_children() {
        let (tool, _temp) = tool_with_temp_workspace();
        let inherited = serde_json::json!({"command":"sh", "args":["-c", "cat >/dev/null; printf 'observed='; ulimit -v"]});
        let overridden = serde_json::json!({"command":"sh", "args":["-c", "cat >/dev/null; printf 'observed='; ulimit -v"], "memory_limit_mib":128});
        for mode in ["sequential", "parallel"] {
            for pipes in [false, true] {
                let mut request = serde_json::json!({"mode":mode, "memory_limit_mib":256});
                if pipes {
                    request["pipes"] = serde_json::json!([
                        {"steps":[inherited.clone(), overridden.clone()]},
                        {"steps":[overridden.clone(), inherited.clone()]},
                    ]);
                } else {
                    request["steps"] = serde_json::json!([inherited.clone(), overridden.clone()]);
                }
                let result = tool.execute(request).await;
                assert!(!result.is_error, "{mode} pipes={pipes}: {}", result.content);
                assert!(
                    result.content.contains("observed=262144"),
                    "{}",
                    result.content
                );
                assert!(
                    result.content.contains("observed=131072"),
                    "{}",
                    result.content
                );
            }
        }
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn invalid_memory_value_never_launches_an_earlier_valid_step() {
        let (tool, temp) = tool_with_temp_workspace();
        let marker = temp.path().join("must-not-exist");
        let result = tool
            .execute(serde_json::json!({"steps":[
                {"command":"sh", "args":["-c", "touch must-not-exist"]},
                {"command":"sh", "args":["-c", "true"], "memory_limit_mib":null}
            ]}))
            .await;
        assert!(result.is_error);
        assert!(
            !marker.exists(),
            "whole request must validate before any step launch"
        );
    }

    #[test]
    fn memory_policy_parser_checks_request_step_and_pipeline_fields() {
        let (tool, _temp) = tool_with_temp_workspace();
        for value in [
            serde_json::json!(null),
            serde_json::json!(63),
            serde_json::json!(65537),
            serde_json::json!(64.5),
        ] {
            for input in [
                serde_json::json!({"command":"echo", "memory_limit_mib":value}),
                serde_json::json!({"steps":[{"command":"echo", "memory_limit_mib":value}]}),
                serde_json::json!({"pipes":[{"steps":[{"command":"echo"},{"command":"echo", "memory_limit_mib":value}]}]}),
            ] {
                assert!(tool.parse_input(input).is_err());
            }
        }
        let input = tool.parse_input(serde_json::json!({"memory_limit_mib":4096, "steps":[{"command":"echo"},{"command":"echo", "memory_limit_mib":64}]})).expect("valid request and step policies");
        assert_eq!(input.memory_limit_mib, Some(4096));
        assert_eq!(input.steps[0].memory_limit_mib, Some(4096));
        assert_eq!(input.steps[1].memory_limit_mib, Some(64));
    }

    use super::*;
    use talos_core::tool::ToolResourceKind;
    use tempfile::TempDir;

    fn tool_with_temp_workspace() -> (ExecTool, TempDir) {
        let temp = TempDir::new().expect("tempdir");
        (ExecTool::new(temp.path().to_path_buf()), temp)
    }

    #[test]
    fn invocation_directories_follow_actual_single_step_and_pipe_resolution() {
        let (tool, temp) = tool_with_temp_workspace();
        std::fs::create_dir(temp.path().join("nested")).expect("nested");
        let root = tool.resolve_cwd(None).expect("root");
        let nested = tool.resolve_cwd(Some("nested")).expect("nested");
        for input in [
            serde_json::json!({"command":"echo", "cwd":"nested"}),
            serde_json::json!({"steps":[{"command":"echo", "cwd":"nested"}]}),
        ] {
            assert_eq!(
                tool.invocation_execution_directories(&input),
                Some(vec![nested.clone()])
            );
        }
        for input in [
            serde_json::json!({"steps":[{"command":"echo"},{"command":"echo", "cwd":"nested"}]}),
            serde_json::json!({"pipes":[{"steps":[{"command":"echo"},{"command":"echo", "cwd":"nested"}]}]}),
        ] {
            assert_eq!(
                tool.invocation_execution_directories(&input),
                Some(vec![root.clone(), nested.clone()])
            );
        }
        for cwd in ["missing", "../outside"] {
            assert!(
                tool.invocation_execution_directories(
                    &serde_json::json!({"command":"echo", "cwd":cwd})
                )
                .is_none()
            );
        }
        assert!(
            tool.invocation_execution_directories(&serde_json::json!({}))
                .is_none()
        );
        assert_eq!(
            tool.with_max_stream_bytes(123)
                .invocation_review_configuration()
                .expect("config")["maximum_stream_bytes"],
            123
        );
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn sequential_steps_can_create_a_later_execution_directory() {
        let (tool, temp) = tool_with_temp_workspace();
        let input = serde_json::json!({"steps":[
            {"command":"mkdir", "args":["nested"]},
            {"command":"pwd", "cwd":"nested"}
        ]});
        assert!(tool.invocation_execution_directories(&input).is_none());
        let result = tool.execute(input).await;
        assert!(!result.is_error, "{}", result.content);
        assert!(temp.path().join("nested").is_dir());
        assert!(result.content.contains("nested"));
    }

    #[test]
    fn metadata_matches_policy() {
        let (tool, _temp) = tool_with_temp_workspace();
        assert_eq!(tool.name(), "exec");
        assert_eq!(tool.nature(), ToolNature::Execute);
        assert_eq!(tool.family(), ToolFamily::Shell);
        assert!(!tool.is_read_only());
    }

    #[test]
    fn permission_profile_exposes_command_and_cwd_facets() {
        let (tool, _temp) = tool_with_temp_workspace();
        let profile = tool.permission_profile(&serde_json::json!({
            "command": "printf",
            "args": ["hello"],
            "cwd": "."
        }));

        assert_eq!(profile.len(), 2);
        assert_eq!(profile[0].nature, ToolNature::Execute);
        assert_eq!(profile[0].resource.as_deref(), Some("printf"));
        assert_eq!(profile[0].resource_kind, Some(ToolResourceKind::Command));
        assert_eq!(profile[1].nature, ToolNature::Read);
        assert_eq!(profile[1].resource.as_deref(), Some("."));
        assert_eq!(profile[1].resource_kind, Some(ToolResourceKind::Path));
    }

    #[test]
    fn permission_profile_exposes_each_sequential_step() {
        let (tool, _temp) = tool_with_temp_workspace();
        let profile = tool.permission_profile(&serde_json::json!({
            "steps": [
                {"command": "printf", "args": ["hello"], "cwd": "."},
                {"command": "cargo", "args": ["check"], "cwd": "crates/talos-tools"}
            ]
        }));

        assert_eq!(profile.len(), 4);
        assert_eq!(profile[0].nature, ToolNature::Execute);
        assert_eq!(profile[0].resource.as_deref(), Some("printf"));
        assert_eq!(profile[1].nature, ToolNature::Read);
        assert_eq!(profile[1].resource.as_deref(), Some("."));
        assert_eq!(profile[2].nature, ToolNature::Execute);
        assert_eq!(profile[2].resource.as_deref(), Some("cargo"));
        assert_eq!(profile[3].nature, ToolNature::Read);
        assert_eq!(profile[3].resource.as_deref(), Some("crates/talos-tools"));
    }

    #[test]
    fn permission_profile_exposes_each_pipe_step() {
        let (tool, _temp) = tool_with_temp_workspace();
        let profile = tool.permission_profile(&serde_json::json!({
            "pipes": [
                {
                    "steps": [
                        {"command": "printf", "args": ["hello"], "cwd": "."},
                        {"command": "wc", "args": ["-c"], "cwd": "."}
                    ]
                }
            ]
        }));

        assert_eq!(profile.len(), 4);
        assert_eq!(profile[0].nature, ToolNature::Execute);
        assert_eq!(profile[0].resource.as_deref(), Some("printf"));
        assert_eq!(profile[1].nature, ToolNature::Read);
        assert_eq!(profile[1].resource.as_deref(), Some("."));
        assert_eq!(profile[2].nature, ToolNature::Execute);
        assert_eq!(profile[2].resource.as_deref(), Some("wc"));
        assert_eq!(profile[3].nature, ToolNature::Read);
        assert_eq!(profile[3].resource.as_deref(), Some("."));
    }

    #[tokio::test]
    async fn sensitive_env_names_are_denied_before_spawn() {
        let (tool, _temp) = tool_with_temp_workspace();
        let result = tool
            .execute(serde_json::json!({
                "command": "definitely-not-spawned",
                "env": {"API_KEY": "sk-live"}
            }))
            .await;

        assert!(result.is_error);
        assert!(result.content.contains("sensitive env var names"));
        assert!(!result.content.contains("sk-live"));
    }

    #[tokio::test]
    async fn sensitive_env_names_are_denied_in_steps_before_spawn() {
        let (tool, _temp) = tool_with_temp_workspace();
        let result = tool
            .execute(serde_json::json!({
                "steps": [
                    {
                        "command": "definitely-not-spawned",
                        "env": {"API_TOKEN": "secret-token"}
                    }
                ]
            }))
            .await;

        assert!(result.is_error);
        assert!(result.content.contains("sensitive env var names"));
        assert!(!result.content.contains("secret-token"));
    }

    #[tokio::test]
    async fn command_and_steps_are_mutually_exclusive() {
        let (tool, _temp) = tool_with_temp_workspace();
        let result = tool
            .execute(serde_json::json!({
                "command": "printf",
                "steps": [{"command": "printf"}]
            }))
            .await;

        assert!(result.is_error);
        assert!(
            result
                .content
                .contains("command and steps are mutually exclusive")
        );
    }

    #[tokio::test]
    async fn steps_and_pipes_are_mutually_exclusive() {
        let (tool, _temp) = tool_with_temp_workspace();
        let result = tool
            .execute(serde_json::json!({
                "steps": [{"command": "printf"}],
                "pipes": [{"steps": [{"command": "printf"}, {"command": "wc"}]}]
            }))
            .await;

        assert!(result.is_error);
        assert!(
            result
                .content
                .contains("steps and pipes are mutually exclusive")
        );
    }

    #[tokio::test]
    async fn cwd_must_stay_in_workspace() {
        let (tool, _temp) = tool_with_temp_workspace();
        let result = tool
            .execute(serde_json::json!({
                "command": "printf",
                "cwd": "/"
            }))
            .await;

        assert!(result.is_error);
        assert!(result.content.contains("path escapes workspace root"));
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn executes_successfully_without_shell() {
        let (tool, _temp) = tool_with_temp_workspace();
        let result = tool
            .execute(serde_json::json!({
                "command": "printf",
                "args": ["%s", "hello"]
            }))
            .await;

        assert!(!result.is_error, "{}", result.content);
        assert!(result.content.contains("exit_code: 0"));
        assert!(result.content.contains("hello"));
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn default_stdin_is_closed_and_controlling_terminal_is_detached() {
        let (tool, _temp) = tool_with_temp_workspace();
        let result = tool
            .execute(serde_json::json!({
                "command": "sh",
                "args": ["-c", "if IFS= read -r value; then echo inherited; else echo eof; fi; if sh -c 'exec 3</dev/tty' 2>/dev/null; then echo attached; else echo detached; fi"]
            }))
            .await;

        assert!(!result.is_error, "{}", result.content);
        let lines: Vec<_> = result.content.lines().map(str::trim).collect();
        assert!(lines.contains(&"eof"), "{}", result.content);
        assert!(lines.contains(&"detached"), "{}", result.content);
        assert!(!lines.contains(&"inherited"));
        assert!(!lines.contains(&"attached"));
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn non_zero_exit_is_error() {
        let (tool, _temp) = tool_with_temp_workspace();
        let result = tool
            .execute(serde_json::json!({
                "command": "false"
            }))
            .await;

        assert!(result.is_error);
        assert!(result.content.contains("exit_code: 1"));
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn shell_metacharacters_are_literal_args() {
        let (tool, _temp) = tool_with_temp_workspace();
        let result = tool
            .execute(serde_json::json!({
                "command": "printf",
                "args": ["%s", "hello; echo injected"]
            }))
            .await;

        assert!(!result.is_error, "{}", result.content);
        assert!(result.content.contains("hello; echo injected"));
        assert!(!result.content.contains("\ninjected"));
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn sequential_steps_run_in_order_without_shell() {
        let (tool, _temp) = tool_with_temp_workspace();
        let result = tool
            .execute(serde_json::json!({
                "steps": [
                    {"command": "printf", "args": ["%s", "first"]},
                    {"command": "printf", "args": ["%s", "second"]}
                ]
            }))
            .await;

        assert!(!result.is_error, "{}", result.content);
        assert!(result.content.contains("mode: sequential"));
        assert!(result.content.contains("step[0]"));
        assert!(result.content.contains("first"));
        assert!(result.content.contains("step[1]"));
        assert!(result.content.contains("second"));
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn parallel_steps_run_without_shell() {
        let (tool, _temp) = tool_with_temp_workspace();
        let result = tool
            .execute(serde_json::json!({
                "mode": "parallel",
                "steps": [
                    {"command": "printf", "args": ["%s", "alpha"]},
                    {"command": "printf", "args": ["%s", "beta"]}
                ]
            }))
            .await;

        assert!(!result.is_error, "{}", result.content);
        assert!(result.content.contains("mode: parallel"));
        assert!(result.content.contains("step[0]"));
        assert!(result.content.contains("alpha"));
        assert!(result.content.contains("step[1]"));
        assert!(result.content.contains("beta"));
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn pipe_chain_passes_stdout_to_next_step_without_shell() {
        let (tool, _temp) = tool_with_temp_workspace();
        let result = tool
            .execute(serde_json::json!({
                "pipes": [
                    {
                        "steps": [
                            {"command": "printf", "args": ["%s", "hello"]},
                            {"command": "tr", "args": ["a-z", "A-Z"]}
                        ]
                    }
                ]
            }))
            .await;

        assert!(!result.is_error, "{}", result.content);
        assert!(result.content.contains("mode: pipes"));
        assert!(result.content.contains("pipe_step[0]"));
        assert!(result.content.contains("pipe_step[1]"));
        assert!(result.content.contains("HELLO"));
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn parallel_pipes_run_without_shell() {
        let (tool, _temp) = tool_with_temp_workspace();
        let result = tool
            .execute(serde_json::json!({
                "mode": "parallel",
                "pipes": [
                    {
                        "steps": [
                            {"command": "printf", "args": ["%s", "a"]},
                            {"command": "wc", "args": ["-c"]}
                        ]
                    },
                    {
                        "steps": [
                            {"command": "printf", "args": ["%s", "abcd"]},
                            {"command": "wc", "args": ["-c"]}
                        ]
                    }
                ]
            }))
            .await;

        assert!(!result.is_error, "{}", result.content);
        assert!(result.content.contains("pipe_mode: parallel"));
        assert!(result.content.contains("pipe[0]"));
        assert!(result.content.contains("pipe[1]"));
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn sequential_steps_stop_after_first_failure() {
        let (tool, temp) = tool_with_temp_workspace();
        let marker = temp.path().join("should-not-exist");
        let result = tool
            .execute(serde_json::json!({
                "steps": [
                    {"command": "false"},
                    {"command": "touch", "args": ["should-not-exist"]}
                ]
            }))
            .await;

        assert!(result.is_error);
        assert!(result.content.contains("step[0]"));
        assert!(!result.content.contains("step[1]"));
        assert!(result.content.contains("later steps were not executed"));
        assert!(!marker.exists());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn timeout_kills_child() {
        let temp = TempDir::new().expect("operation should succeed");
        let tool = ExecTool::new(temp.path().to_path_buf()).with_timeout(Duration::from_secs(30));
        let result = tool
            .execute(serde_json::json!({
                "command": "sh",
                "args": ["-c", "sleep 2"],
                "timeout_secs": 1
            }))
            .await;

        assert!(result.is_error);
        assert!(result.content.contains("[timeout]"));
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn stdout_is_bounded() {
        let (tool, _temp) = tool_with_temp_workspace();
        let tool = tool.with_max_stream_bytes(8);
        let result = tool
            .execute(serde_json::json!({
                "command": "printf",
                "args": ["%s", "abcdefghijklmnop"]
            }))
            .await;

        assert!(!result.is_error, "{}", result.content);
        assert!(result.content.contains("[stdout truncated at 8 bytes]"));
        assert!(
            result
                .content
                .contains("abcd\n[8 bytes lost during capture]\nmnop")
        );
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn pipe_forwards_original_prefix_and_preserves_stderr_tail() {
        let (tool, _dir) = tool_with_temp_workspace();
        let result = tool.with_max_stream_bytes(8).execute(serde_json::json!({
            "pipes": [{"steps":[
                {"command":"sh","args":["-c","printf abcdefghijklmnop; printf AAAA0123456789ZZZZ >&2"]},
                {"command":"sh","args":["-c","test \"$(cat)\" = abcdefgh && printf pipe-ok"]}
            ]}]
        })).await;
        assert!(!result.is_error, "{}", result.content);
        assert!(result.content.contains("pipe-ok"));
        assert!(
            result
                .content
                .contains("AAAA\n[10 bytes lost during capture]\nZZZZ")
        );
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn env_values_are_not_echoed_in_metadata() {
        let (tool, _temp) = tool_with_temp_workspace();
        let result = tool
            .execute(serde_json::json!({
                "command": "printf",
                "args": ["%s", "ok"],
                "env": {"TALOS_EXEC_TEST": "visible-secret-value"}
            }))
            .await;

        assert!(!result.is_error, "{}", result.content);
        assert!(result.content.contains("TALOS_EXEC_TEST"));
        assert!(!result.content.contains("visible-secret-value"));
    }
}
