//! Closed, versioned facts about host-controlled automation (ADR-178).
//!
//! No free-form inputs, exception messages, call IDs, credentials, bodies,
//! paths or URLs belong in these records. Use opaque, non-secret identifiers.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Wire format for individual updates and the retained snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum TraceVersion {
    /// First standalone automation trace format.
    #[serde(rename = "talos.automation/v1")]
    V1,
}

/// Private account partition and unique run within that partition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Scope {
    /// Pseudonymous host-assigned account ID, never a credential.
    pub account: Uuid,
    /// Fresh run ID independent of any chat or model.
    pub run: Uuid,
}

/// Optional correlation with existing session diagnostics. Grants no access.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DiagnosticLink {
    /// Existing session ID.
    pub session: Uuid,
    /// Host's associated turn number.
    pub turn: u64,
}

/// Delivery is independent of tool observation and diagnostic success.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Delivery {
    /// The host has not reported a handoff.
    Unsent,
    /// The operation may have taken effect. Do not assume it is safe to retry.
    DispatchedUnknown,
    /// The host independently confirmed success.
    Confirmed,
    /// The host independently confirmed an unsuccessful outcome.
    Rejected,
    /// The process stopped before a dispatch record was committed.
    Unrecorded,
}

/// Safe classification of the original application failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum FailureKind {
    /// No matching target.
    NotFound,
    /// An operation exceeded its deadline.
    Timeout,
    /// Host or user cancelled the operation.
    Cancelled,
    /// A permission or policy check stopped the operation.
    Denied,
    /// The host received a negative business result.
    Refused,
    /// No more specific safe classification is available.
    Other,
}

/// Projection only. The caller retains its actual error.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Cause {
    /// Original failure category, including cancellation.
    pub kind: FailureKind,
    /// Optional non-sensitive application error number.
    pub code: Option<i32>,
}

/// A tool proposal or its matching result. Neither implies dispatch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum HookFact {
    /// Saw a BeforeToolCall event.
    Proposed,
    /// Saw a matching, non-error OnToolResultObserved event.
    Result,
    /// Saw a matching error observation, possibly a local refusal.
    Error,
}

/// Host-held evidence that must be authorized and redacted separately.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ArtifactKind {
    /// Redacted image.
    Screenshot,
    /// Redacted document excerpt.
    DocumentFragment,
    /// Redacted accessibility excerpt.
    AccessibilityFragment,
    /// Other redacted, host-defined diagnostic object.
    Diagnostic,
}

/// Scope of consent for a single collection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceKind {
    /// Number of matching targets only.
    Matches,
    /// A response status number only.
    HttpStatus,
    /// An opaque reference of exactly this kind.
    Artifact(ArtifactKind),
}

/// Safe evidence projection. Object references are local to the event's scope.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
pub enum Evidence {
    /// Count without selector or page text.
    Matches(u32),
    /// Status in 100..=599, without headers, URL or body.
    HttpStatus(u16),
    /// Reference to an independently authorized and redacted host object.
    Artifact {
        /// Content class.
        kind: ArtifactKind,
        /// Non-secret, opaque ID. Never dereferenced by the SDK.
        id: Uuid,
    },
}

/// Reasons for an evidence gap. None changes the application result.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Missing {
    /// No permission, or permission was withdrawn.
    Denied,
    /// No safe projection of the authorized kind.
    Unsafe,
    /// Collector reported a failure or terminated unexpectedly.
    Failed,
    /// No result within the allotted time.
    Timeout,
    /// No worker was available.
    Busy,
    /// Collection ended without a committed result.
    Interrupted,
}

/// Collection status for one attempt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum CaptureState {
    /// Default. No evidence requested.
    Disabled,
    /// Failure recorded before invoking the collector.
    Pending(EvidenceKind),
    /// Accepted projection.
    Collected(Evidence),
    /// Requested evidence is missing.
    Missing(Missing),
}

/// Why an unfinished operation or collection was marked interrupted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Interruption {
    /// Host finalized an open attempt.
    Finalized,
    /// Reader projected the interruption from the committed prefix.
    Recovered,
}

/// Latest state of an attempt, also emitted on every live update.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TraceEvent {
    /// Format of this update.
    pub version: TraceVersion,
    /// Account and run.
    pub scope: Scope,
    /// Optional existing diagnostics.
    pub link: Option<DiagnosticLink>,
    /// Increasing run-wide revision, including intermediate updates.
    pub sequence: u64,
    /// Host-assigned step number, starting at one or greater.
    pub step: u64,
    /// Earlier logical step, if any.
    pub parent: Option<u64>,
    /// One-based attempt within this step.
    pub attempt: u32,
    /// Last observation time in Unix milliseconds. An interruption projection preserves it.
    pub updated_ms: u64,
    /// Monotonic time since this attempt started, through the business result.
    pub elapsed_ms: u64,
    /// Latest matching plugin observation, if any.
    pub hook: Option<HookFact>,
    /// Host-reported delivery.
    pub delivery: Delivery,
    /// Original failure, absent while running or after success.
    pub cause: Option<Cause>,
    /// Explicit source of an interruption update, if any. A recovered
    /// projection can share a sequence with an uncommitted live update.
    pub interruption: Option<Interruption>,
    /// Diagnostic status separate from the original cause.
    pub capture: CaptureState,
}

/// How a snapshot ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RunState {
    /// A live run or the last checkpoint of one.
    Recording,
    /// The host finalized the run. Individual attempts can still have failed.
    Finished,
    /// The tail may be missing. No replay or automatic resumption.
    Interrupted,
}

/// Per-run rolling limits. Each attempt counts as one retained step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Retention {
    /// Maximum retained attempts, including failed attempts.
    #[schemars(range(min = 1, max = 1024))]
    pub max_attempts: u16,
    /// Maximum encoded JSON bytes, including the envelope.
    #[schemars(range(min = 2048, max = 1048576))]
    pub max_bytes: u32,
    /// Maximum age since last update in milliseconds, up to 30 days.
    #[schemars(range(min = 1, max = 2_592_000_000_u64))]
    pub max_age_ms: u64,
}

impl Default for Retention {
    fn default() -> Self {
        Self {
            max_attempts: 64,
            max_bytes: 64 * 1024,
            max_age_ms: 3_600_000,
        }
    }
}

/// Failure to commit a snapshot. The last committed state may be older.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum StorageGap {
    /// Unavailable storage, including insufficient space.
    Unavailable,
    /// Write exceeded the deadline or its waiter was cancelled.
    Interrupted,
}

/// Bounded snapshot. Sequences can skip intermediate and evicted updates.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TraceReport {
    /// Format of the snapshot.
    pub version: TraceVersion,
    /// Account and run, even if all steps expired.
    pub scope: Scope,
    /// Rolling limits in effect for this run.
    pub retention: Retention,
    /// Lifecycle of the run.
    pub state: RunState,
    /// Latest revision, even if the entire window has expired.
    pub sequence: u64,
    /// Number of completed attempts removed by any retention limit.
    pub evicted: u64,
    /// Updates lost by the optional local receiver.
    pub dropped_updates: u64,
    /// Last persistence gap, independent of application and capture results.
    pub storage_gap: Option<StorageGap>,
    /// One latest update per retained attempt, in sequence order.
    pub events: Vec<TraceEvent>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn versioned_wire_format_has_a_closed_schema() {
        let schema = serde_json::to_value(schemars::schema_for!(TraceReport)).expect("schema");
        assert_eq!(schema["additionalProperties"], false);
        assert_eq!(schema["$defs"]["TraceEvent"]["additionalProperties"], false);
        assert_eq!(
            schema["$defs"]["Retention"]["properties"]["max_age_ms"]["maximum"].as_f64(),
            Some(2_592_000_000.0)
        );
        assert_eq!(json!(TraceVersion::V1), "talos.automation/v1");
        assert!(serde_json::from_value::<TraceVersion>(json!("talos.automation/v2")).is_err());
        assert!(
            serde_json::from_value::<Cause>(json!({
                "kind":"timeout", "code":408, "message":"not a public field"
            }))
            .is_err()
        );
        assert!(
            serde_json::from_value::<Evidence>(json!({
                "artifact":{"kind":"screenshot","id":Uuid::new_v4(),"path":"not a reference"}
            }))
            .is_err()
        );
    }
}
