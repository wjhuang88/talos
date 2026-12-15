//! Turn-local feedback for failed calls. Only the model decides how to recover.
use std::collections::{HashMap, HashSet};
use std::num::NonZeroU32;

use sha2::{Digest, Sha256};
use talos_core::message::{MessageToolResult, ToolCall};
use talos_core::tool::ToolResult;

#[derive(PartialEq, Eq)]
enum Cause {
    InvalidInput,
    Permission,
    Timeout,
    WindowsEnvironment,
    Startup,
    Code([u8; 32]),
    Other([u8; 32]),
}

impl Cause {
    fn classify(error: &str) -> Self {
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
        if error == "process start: NotStarted; Windows environment contains an invalid name or NUL"
        {
            Self::WindowsEnvironment
        } else if error.starts_with("process start: NotStarted; ") {
            Self::Startup
        } else if error.starts_with("invalid input for ") {
            Self::InvalidInput
        } else if error.starts_with("Permission denied: ") {
            Self::Permission
        } else {
            Self::Other(Sha256::digest(error).into())
        }
    }

    fn description(&self) -> &'static str {
        match self {
            Self::InvalidInput => "invalid input",
            Self::Permission => "permission denied",
            Self::Timeout => "tool timed out",
            Self::WindowsEnvironment => "invalid Windows process environment",
            Self::Startup => "process could not start",
            Self::Code(_) | Self::Other(_) => "the tool returned the same error",
        }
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
            Cause::Permission => {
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
}

impl ToolFailures {
    pub(super) fn new(threshold: NonZeroU32) -> Self {
        Self {
            threshold,
            last: None,
        }
    }

    /// Make one decision per batch before scheduling parallel reads. A
    /// coalesced request still needs a result under its own provider ID.
    pub(super) fn plan(&self, calls: &[ToolCall], original: &[String]) -> HashMap<String, String> {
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
        suppressed
    }

    fn suppressed(&self, call: &ToolCall, input: [u8; 32]) -> Option<String> {
        let last = self.last.as_ref()?;
        (last.count >= self.threshold.get() && last.tool == call.name && last.input == input)
            .then(|| format!("Duplicate suppressed. {}", last.advice()))
    }

    pub(super) fn record(
        &mut self,
        call: &ToolCall,
        outcome: &ToolResult,
        result: &mut MessageToolResult,
        skipped: bool,
        original: bool,
    ) {
        if result.tool_use_id != call.id || !result.is_error || !outcome.is_error || original {
            self.last = None;
            return;
        }
        if skipped {
            // A batch duplicate can follow the threshold failure itself.
            if let Some(advice) = self.suppressed(call, input_digest(call)) {
                result.content = advice;
            }
            return;
        }
        let error = &outcome.content;
        let input = input_digest(call);
        let cause = Cause::classify(error);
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
        if count >= self.threshold.get() {
            if let Some(prefix) = result
                .content
                .strip_suffix("\n\n[Analyze the error above and try a different approach.]")
            {
                result.content.truncate(prefix.len());
            }
            result.content.push_str("\n\n");
            result.content.push_str(&streak.advice());
        }
    }
}

fn input_digest(call: &ToolCall) -> [u8; 32] {
    Sha256::digest(call.input.to_string()).into()
}
