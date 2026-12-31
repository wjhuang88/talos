//! Content-free facts about failed streamed tool calls.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Observations at the provider boundary. A parse error does not establish
/// why the provider produced malformed output.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum ToolStreamFailure {
    /// Complete stream, invalid argument JSON.
    InvalidJson,
    /// The provider explicitly reported an output limit.
    Length,
    /// The byte stream ended without an explicit terminal signal.
    MissingTerminal,
    /// The transport reported an error or timed out.
    Transport,
    /// No more specific classification is supported by the evidence.
    Unknown,
}

/// Allowlisted Chat Completions finish reason. Absent for a bare end marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum ToolStreamFinish {
    /// Native tool calls.
    ToolCalls,
    /// Normal end.
    Stop,
    /// Output length limit.
    Length,
    /// Provider content filter.
    ContentFilter,
    /// Deprecated function call.
    FunctionCall,
    /// Unrecognized value, never the provider-supplied string.
    Other,
}

/// JSON parser classification with no source text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum ToolJsonCategory {
    /// Input ended while the parser expected more JSON.
    Eof,
    /// Malformed JSON syntax.
    Syntax,
    /// Value incompatible with the target representation.
    Data,
    /// Input read failed.
    Io,
}

/// Position in the assembled argument string, as reported by the parser.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ToolJsonError {
    /// Bounded category, without the error message.
    pub category: ToolJsonCategory,
    /// One-based line number.
    pub line: usize,
    /// Parser column, which can be zero at the start of a line.
    pub column: usize,
}

/// Dispatch evidence for this call, independent of provider HTTP delivery.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum ToolDispatchState {
    /// The rejected call never reached execution.
    NotDispatched,
    /// An admitted operation lacks a confirmed outcome.
    Unknown,
}

/// Action taken by the receiver of a failed tool call.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum ToolRecoveryAction {
    /// Terminal diagnostic, no automatic resubmission.
    Stop,
    /// Request only the failed invocation(s), subject to fresh admission.
    RequestCorrection,
    /// No correction attempts remain.
    Exhausted,
    /// Check an earlier operation before proceeding.
    VerifyOutcome,
    /// The proposed replacement was outside the failed set or repeated work.
    RejectedCorrection,
}

/// Transient diagnostic. No call IDs, tool names, arguments, error strings,
/// request bodies or credentials are included.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ToolCallDiagnostic {
    /// Observed failure, without speculating about its cause.
    pub failure: ToolStreamFailure,
    /// Recognized terminal reason, if supplied.
    pub finish_reason: Option<ToolStreamFinish>,
    /// Index within this provider response, when known.
    pub index: Option<usize>,
    /// UTF-8 bytes in assembled argument fragments.
    pub argument_bytes: usize,
    /// Number of argument strings received, including empty fragments.
    pub argument_fragments: usize,
    /// Present only when complete arguments were submitted to the parser.
    pub parse_error: Option<ToolJsonError>,
    /// Whether this call may have reached the tool.
    pub dispatch: ToolDispatchState,
    /// Number of correction requests made or being requested in this turn.
    pub recovery_attempts: u8,
    /// Host-facing disposition.
    pub action: ToolRecoveryAction,
}
