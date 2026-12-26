//! Platform-specific sandboxing for bash command execution.
//!
//! This crate provides a unified [`SandboxProvider`] trait with platform-specific
//! implementations:
//!
//! - **Linux**: [`BubblewrapSandbox`] using `bwrap` (Bubblewrap)
//! - **macOS**: [`SeatbeltSandbox`] using `sandbox-exec` with Seatbelt profiles
//!
//! Both implementations restrict filesystem write access to the workspace root
//! and block network access by default.
//!
//! # Graceful Fallback
//!
//! The sandbox is optional. If the required tool is not installed,
//! [`SandboxProvider::is_available`] returns `false` and [`SandboxProvider::execute`]
//! returns [`SandboxError::NotAvailable`]. Callers should decide whether to fall
//! back to unsandboxed execution or reject the command.
//!
//! # Example
//!
//! ```no_run
//! use talos_sandbox::{create_sandbox, SandboxConfig};
//! use std::path::PathBuf;
//!
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! let sandbox = create_sandbox();
//! let config = SandboxConfig {
//!     workspace_root: PathBuf::from("/tmp/workspace"),
//!     allow_network: false,
//!     extra_read_paths: vec![],
//! };
//!
//! if sandbox.is_available() {
//!     let result = sandbox.execute("echo hello", &config).await?;
//!     println!("stdout: {}", result.stdout);
//! }
//! # Ok(())
//! # }
//! ```

use std::path::PathBuf;

use async_trait::async_trait;
use thiserror::Error;

mod command_stream;
pub use command_stream::{
    CapturedCommand, CapturedStream, CommandStep, CommandStream, observe_command_steps,
    record_command_steps,
};

pub mod hardening;

#[cfg(unix)]
mod supervisor;

/// Executes an already-authorized Unix command with owned process-group cleanup.
///
/// This establishes lifecycle ownership, not sandboxing or permission admission.
/// Each output stream is bounded; overflow fails and terminates the owned group.
/// Dropping the caller signals cleanup. Application shutdown must keep the runtime
/// alive for cleanup; runtime teardown is not evidence of successful reaping.
#[cfg(unix)]
pub async fn execute_owned_command(
    command: std::process::Command,
    deadline: std::time::Duration,
    output_limit: usize,
) -> Result<std::process::Output, SandboxError> {
    let cleanup = std::sync::Arc::new(supervisor::Cleanup::default());
    let result =
        supervisor::execute_with_limit(command, cleanup.clone(), deadline, (), output_limit).await;
    if let Err(cleanup_error) = cleanup.wait(std::time::Duration::from_secs(2)).await {
        return Err(match result {
            Err(error) => SandboxError::ExecutionFailed(format!("{error}; {cleanup_error}")),
            Ok(_) => cleanup_error,
        });
    }
    result
}

/// Unix command owner with retained aggregate cleanup evidence.
/// Admission here controls lifecycle only; callers still authorize every command.
#[cfg(unix)]
#[derive(Clone, Default)]
pub struct OwnedCommandExecutor {
    cleanup: std::sync::Arc<supervisor::Cleanup>,
}

#[cfg(unix)]
impl OwnedCommandExecutor {
    /// Creates an isolated invocation scope, shared by its continuation stages.
    /// Commands still check owner admission immediately before registration.
    pub fn operation(&self) -> OwnedCommandOperation {
        OwnedCommandOperation {
            cleanup: std::sync::Arc::new(supervisor::Cleanup::child(self.cleanup.clone())),
        }
    }

    /// Permanently rejects future command registrations, including continuations.
    /// Commands registered before this fence remain owned and must be cancelled
    /// and joined by the caller before waiting for cleanup.
    pub fn seal(&self) {
        self.cleanup.seal();
    }

    /// Returns evidence spanning all operations created by this owner.
    pub fn cleanup_receipt(&self) -> SandboxCleanupReceipt {
        SandboxCleanupReceipt {
            cleanup: self.cleanup.clone(),
        }
    }
}

/// Invocation-local process ownership, excluding unrelated calls on the executor.
#[cfg(unix)]
#[derive(Clone)]
pub struct OwnedCommandOperation {
    cleanup: std::sync::Arc<supervisor::Cleanup>,
}

/// Retained output metadata for command tools using truncation rather than
/// treating an output limit as an execution failure.
/// Use a fresh instance for each execution; never share or modify it while running.
#[cfg(unix)]
#[derive(Debug, Default)]
pub struct CommandCapture {
    /// Total stdout bytes observed, including bytes discarded after the limit.
    pub stdout_bytes: std::sync::atomic::AtomicUsize,
    /// Total stderr bytes observed, including bytes discarded after the limit.
    pub stderr_bytes: std::sync::atomic::AtomicUsize,
    /// Whether the command reached its execution deadline.
    pub timed_out: std::sync::atomic::AtomicBool,
}

#[cfg(unix)]
impl OwnedCommandOperation {
    /// Execute with bounded retained streams and explicit timeout metadata.
    /// Lifecycle ownership and cleanup are identical to strict-output execution.
    /// A deadline returns retained output after confirmed cleanup, so callers must
    /// inspect `capture.timed_out` even when the result is `Ok`.
    pub async fn execute_captured(
        &self,
        command: std::process::Command,
        deadline: std::time::Duration,
        output_limit: usize,
        input: Option<Vec<u8>>,
        capture: std::sync::Arc<CommandCapture>,
    ) -> Result<std::process::Output, OwnedCommandFailure> {
        supervisor::execute_with_capture(
            command,
            self.cleanup.clone(),
            deadline,
            (),
            output_limit,
            input,
            Some(supervisor::Capture {
                counts: capture,
                stdout_prefix: true,
                stderr_prefix: true,
                denial: None,
            }),
        )
        .await
        .map(CapturedCommand::into_output)
    }

    /// Capture diagnostic head and tail in the existing per-stream budget.
    /// On overflow the suffix starts at ceil(limit / 2) of retained bytes.
    /// Set `pipe_stdout` for a pipeline producer to keep stdout prefix-only.
    /// The timeout and cleanup contract is identical to [Self::execute_captured].
    pub async fn execute_diagnostic(
        &self,
        command: std::process::Command,
        deadline: std::time::Duration,
        output_limit: usize,
        input: Option<Vec<u8>>,
        capture: std::sync::Arc<CommandCapture>,
        pipe_stdout: bool,
    ) -> Result<std::process::Output, OwnedCommandFailure> {
        self.execute_diagnostic_streams(
            command,
            deadline,
            output_limit,
            input,
            capture,
            pipe_stdout,
        )
        .await
        .map(CapturedCommand::into_output)
    }

    /// Like [Self::execute_diagnostic], preserving UTF-8 cut evidence for display.
    /// Use [CapturedStream::bytes] for the raw prefix of a pipeline producer.
    pub async fn execute_diagnostic_streams(
        &self,
        command: std::process::Command,
        deadline: std::time::Duration,
        output_limit: usize,
        input: Option<Vec<u8>>,
        capture: std::sync::Arc<CommandCapture>,
        pipe_stdout: bool,
    ) -> Result<CapturedCommand, OwnedCommandFailure> {
        supervisor::execute_with_capture(
            command,
            self.cleanup.clone(),
            deadline,
            (),
            output_limit,
            input,
            Some(supervisor::Capture {
                counts: capture,
                stdout_prefix: pipe_stdout,
                stderr_prefix: false,
                denial: None,
            }),
        )
        .await
    }

    /// Execute with typed startup evidence, preserving the existing cleanup scope.
    /// A failure's startup state is not cleanup evidence; retain and wait for the
    /// operation receipt after completion or after dropping a cancelled future.
    pub async fn execute_with_start_evidence(
        &self,
        command: std::process::Command,
        deadline: std::time::Duration,
        output_limit: usize,
    ) -> Result<std::process::Output, OwnedCommandFailure> {
        supervisor::execute_with_start_evidence(
            command,
            self.cleanup.clone(),
            deadline,
            (),
            output_limit,
            None,
        )
        .await
    }

    /// Executes an authorized command with finite, caller-owned standard input.
    /// Input delivery shares output collection's deadline and cancellation scope;
    /// the pipe closes after delivery. Input is not an authorization grant.
    pub async fn execute_with_input(
        &self,
        command: std::process::Command,
        deadline: std::time::Duration,
        output_limit: usize,
        input: Vec<u8>,
    ) -> Result<std::process::Output, SandboxError> {
        supervisor::execute_with_input(
            command,
            self.cleanup.clone(),
            deadline,
            (),
            output_limit,
            Some(input),
        )
        .await
    }

    /// Returns invocation-local cleanup evidence before any command starts.
    pub fn cleanup_receipt(&self) -> SandboxCleanupReceipt {
        SandboxCleanupReceipt {
            cleanup: self.cleanup.clone(),
        }
    }

    /// Executes one authorized command within this invocation's lifecycle scope.
    /// A sealed owner refuses registration without spawning. Dropping execution
    /// signals cancellation; retain the receipt to confirm the resulting cleanup.
    pub async fn execute(
        &self,
        command: std::process::Command,
        deadline: std::time::Duration,
        output_limit: usize,
    ) -> Result<std::process::Output, SandboxError> {
        supervisor::execute_with_limit(command, self.cleanup.clone(), deadline, (), output_limit)
            .await
    }
}

/// Cleanup evidence for commands owned by a managed sandbox provider.
///
/// Stop admitting commands and drop their execution futures before waiting.
/// Clones share the same provider-local outstanding operations and sticky failure.
#[derive(Clone)]
pub struct SandboxCleanupReceipt {
    #[cfg(unix)]
    cleanup: std::sync::Arc<supervisor::Cleanup>,
}

impl SandboxCleanupReceipt {
    /// Returns content-free typed evidence without parsing diagnostic strings.
    /// Unsupported platforms do not claim managed process cleanup.
    pub async fn wait_confirmed(
        &self,
        timeout: std::time::Duration,
    ) -> Result<(), talos_core::tool::ToolCleanupError> {
        #[cfg(unix)]
        {
            self.cleanup.wait_confirmed(timeout).await
        }
        #[cfg(not(unix))]
        {
            let _ = timeout;
            Err(talos_core::tool::ToolCleanupError::Unconfirmed)
        }
    }

    /// Wait until all registered commands have confirmed cleanup, or report the
    /// supplied deadline or a previously unconfirmed cleanup. This does not cancel
    /// running commands and does not cover intentionally escaped process groups.
    pub async fn wait(&self, timeout: std::time::Duration) -> Result<(), SandboxError> {
        #[cfg(unix)]
        {
            self.cleanup.wait(timeout).await
        }
        #[cfg(not(unix))]
        {
            let _ = timeout;
            Ok(())
        }
    }
}

#[async_trait]
impl talos_core::tool::ToolCleanupReceipt for SandboxCleanupReceipt {
    async fn wait(
        &self,
        timeout: std::time::Duration,
    ) -> Result<(), talos_core::tool::ToolCleanupError> {
        self.wait_confirmed(timeout).await
    }
}

#[cfg(unix)]
#[async_trait]
impl talos_core::tool::ToolCleanupReceipt for OwnedCommandExecutor {
    async fn wait(
        &self,
        timeout: std::time::Duration,
    ) -> Result<(), talos_core::tool::ToolCleanupError> {
        self.cleanup.wait_confirmed(timeout).await
    }
}

#[cfg(unix)]
impl talos_core::tool::ToolCleanupOwner for OwnedCommandExecutor {
    fn seal(&self) {
        OwnedCommandExecutor::seal(self);
    }
}

/// Process startup evidence attached to an owned command failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandStartState {
    /// Admission or normal spawn failure: no successfully started command.
    NotStarted,
    /// Spawn returned an owned child before the failure.
    Started,
    /// A panic prevented reliable startup classification.
    Unknown,
}

/// Owned command failure with startup evidence independent of diagnostic text.
/// Cleanup still requires the operation's retained receipt.
#[derive(Debug, Error)]
#[error("{source}")]
pub struct OwnedCommandFailure {
    /// Whether command startup was confirmed, refused, or uncertain.
    pub start_state: CommandStartState,
    /// Original execution error, retained for existing diagnostic consumers.
    #[source]
    pub source: SandboxError,
}

/// Errors that can occur during sandboxed command execution.
#[derive(Debug, Error)]
pub enum SandboxError {
    /// The sandbox tool (bwrap on Linux, sandbox-exec on macOS) is not installed.
    #[error("sandbox tool not available on this system")]
    NotAvailable,

    /// The sandboxed command execution failed.
    #[error("sandbox execution failed: {0}")]
    ExecutionFailed(String),

    /// The command was denied by the sandbox policy.
    #[error("permission denied by sandbox: {0}")]
    PermissionDenied(String),
}

/// Configuration for sandboxed command execution.
#[derive(Debug, Clone)]
pub struct SandboxConfig {
    /// The workspace root directory. Write access is restricted to this path.
    pub workspace_root: PathBuf,

    /// Whether to allow network access. Defaults to `false`.
    pub allow_network: bool,

    /// Additional paths to mount as read-only inside the sandbox.
    pub extra_read_paths: Vec<PathBuf>,
}

/// Result of a sandboxed command execution.
#[derive(Debug, Clone)]
pub struct SandboxResult {
    /// Standard output from the command.
    pub stdout: String,

    /// Standard error from the command.
    pub stderr: String,

    /// Exit code of the command.
    pub exit_code: i32,
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
async fn sandbox_command(
    command: std::process::Command,
    cleanup: std::sync::Arc<supervisor::Cleanup>,
    resources: impl Send + 'static,
) -> Result<SandboxResult, SandboxError> {
    use std::sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    };
    let counts = Arc::new(CommandCapture::default());
    let denial = Arc::new(AtomicBool::new(false));
    let output = supervisor::execute_with_capture(
        command,
        cleanup,
        std::time::Duration::from_secs(5),
        resources,
        1024 * 1024,
        None,
        Some(supervisor::Capture {
            counts: counts.clone(),
            stdout_prefix: false,
            stderr_prefix: false,
            denial: Some(denial.clone()),
        }),
    )
    .await
    .map_err(|e| e.source)?;
    let render = |stream: &CapturedStream| {
        let (head, tail, lost) = stream.text_parts();
        if lost == 0 {
            return String::from_utf8_lossy(head).into_owned();
        }
        format!(
            "[{lost} bytes lost during capture]\n{}\n[capture gap]\n{}",
            String::from_utf8_lossy(head),
            String::from_utf8_lossy(tail)
        )
    };
    let stdout = render(&output.stdout);
    let stderr = render(&output.stderr);
    let denied = denial.load(Ordering::Acquire);
    let timed_out = counts.timed_out.load(Ordering::SeqCst);
    if denied || timed_out {
        let status = if timed_out {
            "sandbox execution timed out".to_owned()
        } else {
            format!("exit_code: {}", output.status.code().unwrap_or(1))
        };
        let reason = format!(
            "{status}\nstdout ({} retained text bytes):\n{stdout}\n\nstderr ({} retained text bytes):\n{stderr}{}",
            stdout.len(),
            stderr.len(),
            if timed_out { "\n[timeout]" } else { "" }
        );
        return Err(if denied {
            SandboxError::PermissionDenied(reason)
        } else {
            SandboxError::ExecutionFailed(reason)
        });
    }
    Ok(SandboxResult {
        stdout,
        stderr,
        exit_code: output.status.code().unwrap_or(1),
    })
}

/// A platform-specific sandbox provider.
///
/// Implementations execute commands within a restricted environment that limits
/// filesystem write access and network connectivity.
#[async_trait]
pub trait SandboxProvider: Send + Sync {
    /// Execute a command within the sandbox.
    ///
    /// # Arguments
    ///
    /// * `command` - The shell command to execute.
    /// * `config` - Sandbox configuration including workspace root and permissions.
    ///
    /// # Returns
    ///
    /// * `Ok(SandboxResult)` — Command executed successfully (exit code may be non-zero).
    /// * `Err(SandboxError::NotAvailable)` — Sandbox tool not installed.
    /// * `Err(SandboxError::ExecutionFailed)` — Sandbox execution encountered an error.
    /// * `Err(SandboxError::PermissionDenied)` — Command violated sandbox policy.
    async fn execute(
        &self,
        command: &str,
        config: &SandboxConfig,
    ) -> Result<SandboxResult, SandboxError>;

    /// Returns `true` if the sandbox tool is available on this system.
    fn is_available(&self) -> bool;

    /// Returns provider-owned cleanup evidence, when supported.
    ///
    /// The platform providers returned by [`create_sandbox`] supply this on Unix.
    /// Legacy unit providers and custom implementations default to `None`, which
    /// means cleanup cannot be confirmed through this API, not successful cleanup.
    fn cleanup_receipt(&self) -> Option<SandboxCleanupReceipt> {
        None
    }
}

// ---------------------------------------------------------------------------
// Linux: Bubblewrap implementation
// ---------------------------------------------------------------------------

#[cfg(target_os = "linux")]
mod linux {
    use super::*;
    use std::process::Command;

    /// Sandbox implementation using Bubblewrap (`bwrap`) on Linux.
    ///
    /// Bubblewrap provides unprivileged container-like isolation using Linux
    /// namespaces. It restricts filesystem access and network connectivity.
    pub struct BubblewrapSandbox;

    impl Default for BubblewrapSandbox {
        fn default() -> Self {
            Self::new()
        }
    }

    impl BubblewrapSandbox {
        /// Creates a new `BubblewrapSandbox` instance.
        pub fn new() -> Self {
            Self
        }
    }

    #[async_trait]
    impl SandboxProvider for BubblewrapSandbox {
        async fn execute(
            &self,
            command: &str,
            config: &SandboxConfig,
        ) -> Result<SandboxResult, SandboxError> {
            self.execute_with_cleanup(command, config, Default::default())
                .await
        }

        fn is_available(&self) -> bool {
            std::process::Command::new("which")
                .arg("bwrap")
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false)
        }
    }

    fn checked_mount_path(path: &std::path::Path) -> Result<PathBuf, SandboxError> {
        let resolved = std::fs::canonicalize(path).map_err(|error| {
            SandboxError::ExecutionFailed(format!(
                "cannot resolve sandbox mount {}: {error}",
                path.display()
            ))
        })?;
        for protected in ["/tmp", "/dev", "/proc"] {
            let protected_path = std::path::Path::new(protected);
            let protected_target = std::fs::canonicalize(protected_path).map_err(|error| {
                SandboxError::ExecutionFailed(format!(
                    "cannot resolve protected mount {protected}: {error}"
                ))
            })?;
            if protected_path.starts_with(&resolved) || protected_target.starts_with(&resolved) {
                return Err(SandboxError::PermissionDenied(format!(
                    "sandbox mount {} would cover a protected mount",
                    resolved.display()
                )));
            }
        }
        Ok(resolved)
    }

    impl BubblewrapSandbox {
        pub(crate) async fn execute_with_cleanup(
            &self,
            command: &str,
            config: &SandboxConfig,
            cleanup: std::sync::Arc<supervisor::Cleanup>,
        ) -> Result<SandboxResult, SandboxError> {
            if !self.is_available() {
                return Err(SandboxError::NotAvailable);
            }

            let workspace_path = checked_mount_path(&config.workspace_root)?;
            let workspace = workspace_path.to_str().ok_or_else(|| {
                SandboxError::ExecutionFailed("workspace path is not valid UTF-8".into())
            })?;
            let extra_read_paths = config
                .extra_read_paths
                .iter()
                .map(|path| checked_mount_path(path))
                .collect::<Result<Vec<_>, _>>()?;

            let mut cmd = Command::new("bwrap");
            cmd.current_dir(&workspace_path);

            cmd.args(["--ro-bind", "/", "/"]);
            cmd.args(["--dev", "/dev"]);
            cmd.args(["--proc", "/proc"]);
            cmd.args(["--tmpfs", "/tmp"]);
            cmd.args(["--bind", workspace, workspace]);

            for path in &extra_read_paths {
                cmd.arg("--ro-bind").arg(path).arg(path);
            }

            if !config.allow_network {
                cmd.arg("--unshare-net");
            }

            cmd.args(["--chdir", workspace]);
            cmd.arg("--die-with-parent");
            cmd.args(["--", "sh", "-c", command]);

            super::sandbox_command(cmd, cleanup, ()).await
        }
    }
}

#[cfg(target_os = "linux")]
pub use linux::BubblewrapSandbox;

// ---------------------------------------------------------------------------
// macOS: Seatbelt (sandbox-exec) implementation
// ---------------------------------------------------------------------------

#[cfg(target_os = "macos")]
mod macos {
    use super::*;
    use std::io::Write;
    use std::process::Command;
    use std::sync::OnceLock;

    /// Sandbox implementation using `sandbox-exec` with Seatbelt profiles on macOS.
    ///
    /// Seatbelt is the macOS mandatory access control system. This implementation
    /// generates a dynamic profile that restricts filesystem writes to the workspace
    /// and blocks network access.
    pub struct SeatbeltSandbox;

    impl Default for SeatbeltSandbox {
        fn default() -> Self {
            Self::new()
        }
    }

    impl SeatbeltSandbox {
        /// Creates a new `SeatbeltSandbox` instance.
        pub fn new() -> Self {
            Self
        }

        /// Generates a Seatbelt profile string based on the configuration.
        pub(crate) fn generate_profile(config: &SandboxConfig) -> Result<String, SandboxError> {
            let workspace = config.workspace_root.canonicalize().map_err(|e| {
                SandboxError::ExecutionFailed(format!("cannot canonicalize workspace: {e}"))
            })?;
            let workspace = workspace.to_str().ok_or_else(|| {
                SandboxError::ExecutionFailed("workspace path is not valid UTF-8".into())
            })?;

            let mut profile = String::new();

            profile.push_str("(version 1)\n");
            profile.push_str("(deny default)\n");
            profile.push_str("(allow file-read*)\n");
            profile.push_str(&format!("(allow file-write* (subpath \"{workspace}\"))\n"));
            profile.push_str("(allow file-write* (subpath \"/private/tmp\"))\n");
            profile.push_str("(allow process*)\n");
            profile.push_str("(allow file-read-metadata (subpath \"/usr\"))\n");
            profile.push_str("(allow file-read-metadata (subpath \"/System\"))\n");
            profile.push_str("(allow file-read-metadata (subpath \"/Library\"))\n");

            for path in &config.extra_read_paths {
                if let Ok(canonical) = path.canonicalize()
                    && let Some(path_str) = canonical.to_str()
                {
                    profile.push_str(&format!("(allow file-read* (subpath \"{path_str}\"))\n"));
                }
            }

            if config.allow_network {
                profile.push_str("(allow network*)\n");
            } else {
                profile.push_str("(deny network*)\n");
            }

            profile.push_str("(deny mach-lookup)\n");

            Ok(profile)
        }
    }

    #[async_trait]
    impl SandboxProvider for SeatbeltSandbox {
        async fn execute(
            &self,
            command: &str,
            config: &SandboxConfig,
        ) -> Result<SandboxResult, SandboxError> {
            self.execute_with_cleanup(command, config, Default::default())
                .await
        }

        fn is_available(&self) -> bool {
            static HEALTHY: OnceLock<bool> = OnceLock::new();
            *HEALTHY.get_or_init(|| {
                // Presence alone does not prove the host permits Seatbelt.
                std::process::Command::new("sandbox-exec")
                    .args(["-p", "(version 1)(allow default)", "true"])
                    .output()
                    .map(|output| output.status.success())
                    .unwrap_or(false)
            })
        }
    }

    impl SeatbeltSandbox {
        pub(crate) async fn execute_with_cleanup(
            &self,
            command: &str,
            config: &SandboxConfig,
            cleanup: std::sync::Arc<supervisor::Cleanup>,
        ) -> Result<SandboxResult, SandboxError> {
            if !self.is_available() {
                return Err(SandboxError::NotAvailable);
            }

            let profile = Self::generate_profile(config)?;

            let mut profile_file = tempfile::NamedTempFile::new().map_err(|e| {
                SandboxError::ExecutionFailed(format!("failed to create temp profile: {e}"))
            })?;

            profile_file.write_all(profile.as_bytes()).map_err(|e| {
                SandboxError::ExecutionFailed(format!("failed to write profile: {e}"))
            })?;

            let profile_path = profile_file.path().to_str().ok_or_else(|| {
                SandboxError::ExecutionFailed("profile path is not valid UTF-8".into())
            })?;

            let mut cmd = Command::new("sandbox-exec");
            cmd.current_dir(&config.workspace_root)
                .arg("-f")
                .arg(profile_path)
                .args(["sh", "-c", command]);
            // The profile belongs to the supervisor until execution and cleanup
            // finish, even when the requesting future is dropped immediately.
            super::sandbox_command(cmd, cleanup, profile_file).await
        }
    }
}

#[cfg(target_os = "macos")]
pub use macos::SeatbeltSandbox;

// ---------------------------------------------------------------------------
// Factory function
// ---------------------------------------------------------------------------

/// Creates a platform-appropriate sandbox provider.
///
/// Returns a boxed trait object that can be used polymorphically.
/// The caller should check [`SandboxProvider::is_available`] before use.
/// Supported Unix providers carry a per-instance [`SandboxCleanupReceipt`].
/// Retain it and await cleanup before destroying the executing Tokio runtime.
///
/// # Platform Support
///
/// - **Linux**: Managed execution using [`BubblewrapSandbox`]
/// - **macOS**: Managed execution using [`SeatbeltSandbox`]
/// - **Other**: Returns a stub that always reports `NotAvailable`
#[must_use]
pub fn create_sandbox() -> Box<dyn SandboxProvider> {
    #[cfg(target_os = "linux")]
    {
        Box::new(ManagedSandbox {
            cleanup: Default::default(),
        })
    }
    #[cfg(target_os = "macos")]
    {
        Box::new(ManagedSandbox {
            cleanup: Default::default(),
        })
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        Box::new(UnsupportedSandbox)
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
struct ManagedSandbox {
    cleanup: std::sync::Arc<supervisor::Cleanup>,
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[async_trait]
impl SandboxProvider for ManagedSandbox {
    async fn execute(
        &self,
        command: &str,
        config: &SandboxConfig,
    ) -> Result<SandboxResult, SandboxError> {
        #[cfg(target_os = "linux")]
        let platform = BubblewrapSandbox;
        #[cfg(target_os = "macos")]
        let platform = SeatbeltSandbox;
        platform
            .execute_with_cleanup(command, config, self.cleanup.clone())
            .await
    }

    fn is_available(&self) -> bool {
        #[cfg(target_os = "linux")]
        {
            BubblewrapSandbox.is_available()
        }
        #[cfg(target_os = "macos")]
        {
            SeatbeltSandbox.is_available()
        }
    }

    fn cleanup_receipt(&self) -> Option<SandboxCleanupReceipt> {
        Some(SandboxCleanupReceipt {
            cleanup: self.cleanup.clone(),
        })
    }
}

// ---------------------------------------------------------------------------
// Unsupported platform stub
// ---------------------------------------------------------------------------

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
mod unsupported {
    use super::*;

    /// Stub sandbox for unsupported platforms.
    ///
    /// Always reports as unavailable and returns `NotAvailable` on execute.
    pub struct UnsupportedSandbox;

    #[async_trait]
    impl SandboxProvider for UnsupportedSandbox {
        async fn execute(
            &self,
            _command: &str,
            _config: &SandboxConfig,
        ) -> Result<SandboxResult, SandboxError> {
            Err(SandboxError::NotAvailable)
        }

        fn is_available(&self) -> bool {
            false
        }
    }
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub use unsupported::UnsupportedSandbox;

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
#[allow(warnings)]
mod tests {
    use super::*;

    #[test]
    fn test_create_sandbox_returns_boxed_trait() {
        let sandbox = create_sandbox();
        // The sandbox should be a valid trait object
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        let _ = sandbox.is_available(); // Host policy may make the platform sandbox unavailable.

        #[cfg(not(any(target_os = "linux", target_os = "macos")))]
        assert!(!sandbox.is_available());
    }

    #[test]
    fn test_sandbox_config_defaults() {
        let config = SandboxConfig {
            workspace_root: PathBuf::from("/tmp/test"),
            allow_network: false,
            extra_read_paths: vec![],
        };

        assert_eq!(config.workspace_root, PathBuf::from("/tmp/test"));
        assert!(!config.allow_network);
        assert!(config.extra_read_paths.is_empty());
    }

    #[test]
    fn test_sandbox_result_struct() {
        let result = SandboxResult {
            stdout: "hello".into(),
            stderr: "".into(),
            exit_code: 0,
        };

        assert_eq!(result.stdout, "hello");
        assert_eq!(result.stderr, "");
        assert_eq!(result.exit_code, 0);
    }

    #[test]
    fn test_sandbox_error_display() {
        let err = SandboxError::NotAvailable;
        assert!(err.to_string().contains("not available"));

        let err = SandboxError::ExecutionFailed("test error".into());
        assert!(err.to_string().contains("test error"));

        let err = SandboxError::PermissionDenied("denied".into());
        assert!(err.to_string().contains("denied"));
    }

    // Linux-specific tests
    #[cfg(target_os = "linux")]
    mod linux_tests {
        use super::*;

        #[tokio::test]
        async fn test_bubblewrap_not_available_fallback() {
            // If bwrap is not installed, execute should return NotAvailable
            let sandbox = BubblewrapSandbox::new();
            let config = SandboxConfig {
                workspace_root: PathBuf::from("/tmp"),
                allow_network: false,
                extra_read_paths: vec![],
            };

            if !sandbox.is_available() {
                let result = sandbox.execute("echo hello", &config).await;
                assert!(matches!(result, Err(SandboxError::NotAvailable)));
            }
        }

        #[cfg(feature = "bwrap_installed")]
        #[tokio::test]
        async fn test_bubblewrap_basic_execution() {
            let sandbox = BubblewrapSandbox::new();
            let workspace = tempfile::tempdir().expect("operation should succeed");
            let config = SandboxConfig {
                workspace_root: workspace.path().to_path_buf(),
                allow_network: false,
                extra_read_paths: vec![],
            };

            let result = sandbox
                .execute("echo hello", &config)
                .await
                .expect("operation should succeed");
            assert_eq!(result.exit_code, 0);
            assert!(result.stdout.contains("hello"));
        }

        #[cfg(feature = "bwrap_installed")]
        #[tokio::test]
        async fn test_bubblewrap_filesystem_restriction() {
            let sandbox = BubblewrapSandbox::new();
            let workspace = tempfile::tempdir().expect("operation should succeed");
            let config = SandboxConfig {
                workspace_root: workspace.path().to_path_buf(),
                allow_network: false,
                extra_read_paths: vec![],
            };

            // Try to write outside workspace — should fail
            let result = sandbox
                .execute("echo test > /etc/test_sandbox_write", &config)
                .await;

            // Either the command fails (exit_code != 0) or sandbox blocks it
            if let Ok(r) = result {
                assert_ne!(r.exit_code, 0, "should not be able to write to /etc");
            }
        }
    }

    // macOS-specific tests
    #[cfg(target_os = "macos")]
    mod macos_tests {
        use super::*;

        #[test]
        fn test_seatbelt_profile_generation() {
            use crate::macos::SeatbeltSandbox;

            let workspace = tempfile::tempdir().expect("operation should succeed");
            let config = SandboxConfig {
                workspace_root: workspace.path().to_path_buf(),
                allow_network: false,
                extra_read_paths: vec![],
            };

            let profile =
                SeatbeltSandbox::generate_profile(&config).expect("operation should succeed");
            let canonical = workspace
                .path()
                .canonicalize()
                .expect("operation should succeed");

            assert!(profile.contains("(version 1)"));
            assert!(profile.contains("(deny default)"));
            assert!(profile.contains("(allow file-read*)"));
            assert!(profile.contains(&format!(
                "(allow file-write* (subpath \"{}\"))",
                canonical.display()
            )));
            assert!(profile.contains("(allow file-write* (subpath \"/private/tmp\"))"));
            assert!(profile.contains("(deny network*)"));
            assert!(profile.contains("(deny mach-lookup)"));
            assert!(profile.contains("(allow process*)"));
        }

        #[test]
        fn test_seatbelt_profile_allows_network() {
            use crate::macos::SeatbeltSandbox;

            let workspace = tempfile::tempdir().expect("operation should succeed");
            let config = SandboxConfig {
                workspace_root: workspace.path().to_path_buf(),
                allow_network: true,
                extra_read_paths: vec![],
            };

            let profile =
                SeatbeltSandbox::generate_profile(&config).expect("operation should succeed");
            assert!(profile.contains("(allow network*)"));
            assert!(!profile.contains("(deny network*)"));
        }

        #[tokio::test]
        async fn test_seatbelt_is_available() {
            let sandbox = SeatbeltSandbox::new();
            // Presence of the executable is not sufficient: hosted/macOS
            // environments can deny the kernel sandbox operation.
            let _ = sandbox.is_available();
        }

        #[tokio::test]
        async fn test_seatbelt_command_uses_selected_workspace() {
            let sandbox = SeatbeltSandbox::new();
            let workspace = tempfile::tempdir().expect("workspace");
            let root = workspace
                .path()
                .canonicalize()
                .expect("canonical workspace");
            let config = SandboxConfig {
                workspace_root: root.clone(),
                allow_network: false,
                extra_read_paths: vec![],
            };
            let result = sandbox.execute("pwd -P", &config).await;
            if sandbox.is_available() {
                let result = result.expect("sandbox executes");
                assert_eq!(result.exit_code, 0);
                assert_eq!(result.stdout.trim(), root.to_string_lossy());
            } else {
                assert!(matches!(result, Err(SandboxError::NotAvailable)));
            }
        }

        #[tokio::test]
        async fn test_seatbelt_basic_execution() {
            let sandbox = SeatbeltSandbox::new();
            let workspace = tempfile::tempdir().expect("operation should succeed");
            let config = SandboxConfig {
                workspace_root: workspace.path().to_path_buf(),
                allow_network: false,
                extra_read_paths: vec![],
            };

            let result = sandbox.execute("echo hello", &config).await;
            if sandbox.is_available() {
                let result = result.expect("healthy sandbox should execute");
                assert_eq!(result.exit_code, 0);
                assert!(result.stdout.contains("hello"));
            } else {
                assert!(matches!(result, Err(SandboxError::NotAvailable)));
            }
        }

        #[tokio::test]
        async fn test_seatbelt_filesystem_restriction() {
            let sandbox = SeatbeltSandbox::new();
            let workspace = tempfile::tempdir().expect("operation should succeed");
            let config = SandboxConfig {
                workspace_root: workspace.path().to_path_buf(),
                allow_network: false,
                extra_read_paths: vec![],
            };

            // Try to write outside workspace — should be denied
            let result = sandbox
                .execute("echo test > /etc/test_sandbox_write", &config)
                .await;

            // Should either return an error or a non-zero exit code
            match result {
                Err(SandboxError::PermissionDenied(_)) => {} // Expected
                Ok(r) => assert_ne!(r.exit_code, 0, "should not be able to write to /etc"),
                Err(SandboxError::NotAvailable) if !sandbox.is_available() => {}
                Err(e) => panic!("unexpected error: {e}"),
            }
        }

        #[tokio::test]
        async fn test_seatbelt_workspace_write_allowed() {
            let sandbox = SeatbeltSandbox::new();
            let workspace = tempfile::tempdir().expect("operation should succeed");
            let test_file = workspace.path().join("test.txt");
            let config = SandboxConfig {
                workspace_root: workspace.path().to_path_buf(),
                allow_network: false,
                extra_read_paths: vec![],
            };

            let result = sandbox
                .execute(&format!("echo hello > {}", test_file.display()), &config)
                .await;
            if !sandbox.is_available() {
                assert!(matches!(result, Err(SandboxError::NotAvailable)));
                return;
            }
            let result = result.expect("healthy sandbox should execute");

            assert_eq!(result.exit_code, 0);

            // Verify file was written
            let content = std::fs::read_to_string(&test_file).expect("operation should succeed");
            assert_eq!(content.trim(), "hello");
        }
    }
}

#[cfg(all(test, any(target_os = "linux", target_os = "macos")))]
#[tokio::test]
async fn sandbox_rendering_counts_only_source_bytes_at_each_gap() {
    let dir = tempfile::tempdir().expect("workspace");
    std::fs::write(dir.path().join("out"), "中".repeat(400_000)).expect("stdout fixture");
    std::fs::write(dir.path().join("err"), "a🚀".repeat(230_000)).expect("stderr fixture");
    let mut command = std::process::Command::new("sh");
    command
        .current_dir(dir.path())
        .args(["-c", "cat out; cat err >&2; exit 7"]);
    let result = sandbox_command(command, Default::default(), ())
        .await
        .expect("diagnostics");
    assert_eq!(result.exit_code, 7);
    for (text, lost) in [(result.stdout, 151428), (result.stderr, 101429)] {
        assert!(text.starts_with(&format!("[{lost} bytes lost during capture]\n")));
        assert!(text.contains("\n[capture gap]\n"));
        assert!(!text.contains('�'));
    }
}

#[cfg(all(test, target_os = "linux", feature = "bwrap_installed"))]
#[tokio::test]
async fn sandbox_diagnostics_retain_both_streams_exit_and_timeout() {
    let dir = tempfile::tempdir().expect("isolated workspace");
    let config = SandboxConfig {
        workspace_root: dir.path().into(),
        allow_network: false,
        extra_read_paths: vec![],
    };
    let provider = create_sandbox();
    let result = provider.execute(
        "printf OUT_HEAD; head -c 1100000 /dev/zero | tr '\\000' x; printf OUT_TAIL; { printf ERR_HEAD; head -c 1100000 /dev/zero | tr '\\000' y; printf ERR_TAIL; } >&2; exit 17",
        &config,
    ).await.expect("sandbox executes");
    assert_eq!(result.exit_code, 17);
    for (stream, name) in [(result.stdout, "OUT"), (result.stderr, "ERR")] {
        assert!(stream.starts_with(&format!("[51440 bytes lost during capture]\n{name}_HEAD")));
        assert!(stream.ends_with(&format!("{name}_TAIL")));
        assert!(stream.contains("[capture gap]"));
        assert!(stream.len() < 1024 * 1024 + 128);
    }
    let denial = provider.execute(
        "head -c 600000 /dev/zero >&2; printf 'Permission denied' >&2; head -c 600000 /dev/zero >&2", &config,
    ).await;
    assert!(
        matches!(denial, Err(SandboxError::PermissionDenied(reason)) if reason.contains("exit_code:") && reason.contains("bytes lost during capture"))
    );
    let denied_timeout = provider
        .execute(
            "printf started; printf 'Permission denied' >&2; sleep 20",
            &config,
        )
        .await;
    assert!(
        matches!(denied_timeout, Err(SandboxError::PermissionDenied(reason)) if reason.contains("started") && reason.contains("Permission denied") && reason.contains("[timeout]"))
    );
    let timeout = provider
        .execute("printf ready; printf warning >&2; sleep 20", &config)
        .await;
    assert!(
        matches!(timeout,Err(SandboxError::ExecutionFailed(reason)) if reason.contains("ready") && reason.contains("warning") && reason.contains("[timeout]"))
    );
}
