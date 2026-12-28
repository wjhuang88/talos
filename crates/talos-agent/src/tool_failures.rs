//! Turn-local feedback for failed calls. Only the model decides how to recover.
use std::collections::{HashMap, HashSet};
use std::num::NonZeroU32;

use sha2::{Digest, Sha256};
use talos_core::message::ToolCall;
use talos_core::tool::ToolResult;

#[derive(PartialEq, Eq)]
enum Cause {
    InvalidInput,
    Permission,
    AccessUnavailable([u8; 32]),
    Timeout,
    Exit(i32),
    WindowsEnvironment,
    Startup,
    Code([u8; 32]),
    Other([u8; 32]),
}

impl Cause {
    fn classify(tool: &str, error: &str) -> Self {
        // Never interpolate tool-supplied text or codes into the feedback.
        if error.len() <= 16_384
            && let Ok(value) = serde_json::from_str::<serde_json::Value>(error)
            && let Some(code) = value.get("code").or_else(|| value.pointer("/error/code"))
            && (code.is_string() || code.is_number())
        {
            return match code.as_str() {
                Some("InvalidInput" | "InvalidRequest" | "invalid_input") => Self::InvalidInput,
                Some("PermissionDenied" | "permission_denied") => Self::Permission,
                Some("Timeout" | "TimedOut" | "timeout") => Self::Timeout,
                _ => Self::Code(Sha256::digest(code.to_string()).into()),
            };
        }
        if tool == "exec"
            && let Some(status) = Self::exec_status(error)
        {
            return status;
        }
        // Foreground PowerShell prepends its memory policy even on startup failure.
        let error = if tool == "powershell" && error.starts_with("memory_limit_mib: ") {
            error.split_once('\n').map_or(error, |(_, cause)| cause)
        } else {
            error
        };
        if error == "process start: NotStarted; Windows environment contains an invalid name or NUL"
        {
            Self::WindowsEnvironment
        } else if error.starts_with("process start: NotStarted; ") {
            Self::Startup
        } else if error.starts_with("invalid input for ") {
            Self::InvalidInput
        } else if error.starts_with("Permission denied: ") {
            Self::Permission
        } else if error.starts_with("sandbox permission denied: ")
            || matches!(
                error,
                "hook denied bash execution"
                    | "sandbox unavailable and unsandboxed fallback was denied"
                    | "notebook disabled or binding expired"
                    | "notebook operation denied by policy"
                    | "unsafe content or missing original user evidence"
                    | "notebook access requires a bound and authorized invocation"
                    | "invalid notebook source"
                    | "missing notebook turn"
                    | "missing notebook authorization"
                    | "no current durable session"
                    | "expired notebook authorization"
            )
        {
            // Preserve distinct failure identities for duplicate suppression.
            Self::AccessUnavailable(Sha256::digest(error).into())
        } else {
            Self::Other(Sha256::digest(error).into())
        }
    }

    // Read only the single-step exec header. Child output and elapsed time
    // can vary between attempts and must not supply the status.
    fn exec_status(error: &str) -> Option<Self> {
        let (header, _) = error.split_once("\n\nstdout (")?;
        let mut lines = header.lines().rev();
        let status = lines.next()?;
        lines
            .next()?
            .strip_prefix("duration_ms: ")?
            .parse::<u128>()
            .ok()?;
        let mut cwd = lines.next()?;
        if cwd.starts_with("env: ") {
            cwd = lines.next()?;
        }
        cwd.strip_prefix("cwd: ")?;
        lines
            .next()?
            .strip_prefix("args: ")?
            .parse::<usize>()
            .ok()?;
        lines.next()?.strip_prefix("command: ")?;
        if status == "[timeout]" {
            return Some(Self::Timeout);
        }
        let code = status.strip_prefix("exit_code: ")?.parse::<i32>().ok()?;
        (code != 0).then_some(Self::Exit(code))
    }

    fn description(&self) -> String {
        match self {
            Self::InvalidInput => "invalid input",
            Self::Permission => "permission denied",
            Self::AccessUnavailable(_) => "access unavailable",
            Self::Timeout => "tool timed out",
            Self::Exit(code) => return format!("exit code {code}"),
            Self::WindowsEnvironment => "invalid Windows process environment",
            Self::Startup => "process could not start",
            Self::Code(_) | Self::Other(_) => "the tool returned the same error",
        }
        .to_owned()
    }
}

struct Streak {
    tool: String,
    input: [u8; 32],
    cause: Cause,
    count: u32,
}

impl Streak {
    fn advice(&self) -> String {
        let failures = if self.count == 1 {
            "failure"
        } else {
            "consecutive failures"
        };
        let suggestion = match self.cause {
            Cause::Permission | Cause::AccessUnavailable(_) => {
                "Respect the denial. Continue with permitted work or explain the limitation."
            }
            Cause::WindowsEnvironment => {
                "Check the process environment or use an authorized tool that does not start a process."
            }
            Cause::Timeout => "Try a smaller operation or a different approach.",
            _ => "Please change the arguments or use another permitted tool.",
        };
        format!(
            "{} {failures} ({}). {suggestion}",
            self.count,
            self.cause.description()
        )
    }
}

pub(super) struct ToolFailures {
    threshold: NonZeroU32,
    last: Option<Streak>,
    skipped: HashMap<String, String>,
}

impl ToolFailures {
    pub(super) fn new(threshold: NonZeroU32) -> Self {
        Self {
            threshold,
            last: None,
            skipped: HashMap::new(),
        }
    }

    /// Make one decision per batch before scheduling parallel reads. A
    /// coalesced request still needs a result under its own provider ID.
    pub(super) fn plan(&mut self, calls: &[ToolCall], original: &[String]) {
        let mut seen = HashSet::new();
        let mut suppressed = HashMap::new();
        for call in calls {
            // Browser and desktop inputs are opaque. Their public placeholders
            // cannot establish that the original arguments are equivalent.
            if original.contains(&call.name) {
                continue;
            }
            let input = input_digest(call);
            if let Some(advice) = self.suppressed(call, input) {
                suppressed.insert(call.id.clone(), advice);
            } else if !seen.insert((&call.name, input)) {
                suppressed.insert(
                    call.id.clone(),
                    "Duplicate suppressed in this batch. Check the first result before retrying."
                        .into(),
                );
            }
        }
        self.skipped = suppressed;
    }

    pub(super) fn skipped(&self, call: &ToolCall) -> Option<&str> {
        self.skipped.get(&call.id).map(String::as_str)
    }

    /// An access refusal must never receive generic retry guidance, even
    /// before the threshold for repeated-failure advice is reached.
    pub(super) fn access_refused(&self) -> bool {
        self.last.as_ref().is_some_and(|last| {
            matches!(last.cause, Cause::Permission | Cause::AccessUnavailable(_))
        })
    }

    fn suppressed(&self, call: &ToolCall, input: [u8; 32]) -> Option<String> {
        let last = self.last.as_ref()?;
        (last.count >= self.threshold.get() && last.tool == call.name && last.input == input)
            .then(|| format!("Duplicate suppressed. {}", last.advice()))
    }

    /// Record the outcome before binding the final model bytes to a receipt.
    pub(super) fn record(
        &mut self,
        call: &ToolCall,
        outcome: Option<&ToolResult>,
    ) -> Option<String> {
        let Some(error) = outcome.filter(|result| result.is_error) else {
            self.last = None;
            return None;
        };
        let input = input_digest(call);
        if let Some(advice) = self.skipped(call) {
            // The first execution in this batch may itself have reached the threshold.
            return self
                .suppressed(call, input)
                .or_else(|| Some(advice.to_owned()));
        }
        let cause = Cause::classify(&call.name, &error.content);
        // A command change can still yield the same pre-launch environment
        // failure. Always let a changed request run before classifying it.
        let count = self
            .last
            .as_ref()
            .filter(|last| {
                last.cause == cause
                    && ((last.tool == call.name && last.input == input)
                        || (cause == Cause::WindowsEnvironment
                            && matches!(last.tool.as_str(), "exec" | "powershell")
                            && matches!(call.name.as_str(), "exec" | "powershell")))
            })
            .map_or(1, |last| last.count.saturating_add(1));
        let streak = self.last.insert(Streak {
            tool: call.name.clone(),
            input,
            cause,
            count,
        });
        (count >= self.threshold.get()).then(|| streak.advice())
    }
}

pub(super) fn input_digest(call: &ToolCall) -> [u8; 32] {
    Sha256::digest(call.input.to_string()).into()
}
