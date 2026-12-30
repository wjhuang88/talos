//! Versioned desktop executor domain requests. Parsing performs no desktop discovery.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Maximum size of the original domain payload before deserialization.
pub const MAX_REQUEST_BYTES: usize = 16 * 1024;

/// Supported domain payload versions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum ComputerVersion {
    /// Desktop executor contract v1.
    #[serde(rename = "talos.computer.executor/v1")]
    V1,
}

/// A request in the computer domain. Carrier framing is supplied separately.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct RequestPayload {
    /// Version selecting the operation and result vocabulary.
    pub version: ComputerVersion,
    /// One requested operation.
    pub operation: ComputerOperation,
}

/// A bounded, validated desktop request.
#[derive(Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(transparent)]
pub struct ComputerRequest(RequestPayload);

/// The scope the model proposes. Even replacement scope requires a separate
/// decision about the exact element and literal before every write.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ComputerIntent {
    /// Enumerate windows and semantic control identities only.
    Inspect,
    /// Locate an editable control and ask before replacing its contents.
    Replace,
}

/// An untrusted name for local resolution. This is never a process identity.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ComputerAccess {
    /// Executable name without a path or process ID.
    #[schemars(length(min = 1, max = 128))]
    pub application: String,
    /// Requested scope, subject to the operator's decision.
    pub intent: ComputerIntent,
}

/// Original model arguments. A request for access terminates at the host.
/// Only the operation variant can travel on the executor protocol.
#[derive(Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(untagged)]
pub enum ComputerToolRequest {
    /// Resolve one named application and request permission to open it.
    Access(ComputerAccess),
    /// A strictly validated executor v1 request.
    Operation(ComputerRequest),
}

/// Host-only scope for an explicit action profile. Existing access intents keep
/// their meaning and do not enable invocation, input or image disclosure.
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum ComputerActionIntent {
    /// Ask to inspect controls and review individual invocations.
    Act,
    /// Also ask for optional capture and separate model disclosure.
    ActWithVision,
    /// Ask for read-only inspection, including optional visual inspection.
    InspectWithVision,
}

/// A proposal for an explicitly enabled action profile, never a grant.
#[derive(Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ComputerActionAccess {
    /// A bounded application name for local resolution.
    #[schemars(length(min = 1, max = 128))]
    pub application: String,
    /// A requested task scope, subject to independent operator checks.
    pub intent: ComputerActionIntent,
}

fn valid_application(name: &str) -> bool {
    name.len() <= 128
        && name.trim() == name
        && name.chars().any(char::is_alphabetic)
        && name
            .chars()
            .all(|c| c.is_alphanumeric() || " ._+-".contains(c))
}

impl ComputerActionAccess {
    /// Parse only the new access shape. The task host checks setup and model
    /// eligibility separately. Reject duplicate keys and non-string tokens.
    pub fn parse(bytes: &[u8]) -> Result<Self, ComputerRequestError> {
        if bytes.len() > MAX_REQUEST_BYTES {
            return Err(ComputerRequestError::TooLarge);
        }
        let access: Self =
            serde_json::from_slice(bytes).map_err(|_| ComputerRequestError::InvalidRequest)?;
        let shape: serde_json::Value =
            serde_json::from_slice(bytes).map_err(|_| ComputerRequestError::InvalidRequest)?;
        if !shape["intent"].is_string() || !valid_application(&access.application) {
            return Err(ComputerRequestError::InvalidRequest);
        }
        Ok(access)
    }
}

impl ComputerToolRequest {
    /// Validate original arguments for transport, before the selected host
    /// admits the legacy or the explicitly enabled action profile.
    pub fn validate_original(bytes: &[u8]) -> Result<(), ComputerRequestError> {
        Self::parse(bytes)
            .map(drop)
            .or_else(|_| ComputerActionAccess::parse(bytes).map(drop))
    }

    /// Decode the original bytes before any map can collapse duplicate keys.
    pub fn parse(bytes: &[u8]) -> Result<Self, ComputerRequestError> {
        if bytes.len() > MAX_REQUEST_BYTES {
            return Err(ComputerRequestError::TooLarge);
        }
        if let Ok(access) = serde_json::from_slice::<ComputerAccess>(bytes) {
            // Serde also accepts positional structs and object-shaped unit
            // variants. Only the literal name and string intent are valid.
            let shape: serde_json::Value =
                serde_json::from_slice(bytes).map_err(|_| ComputerRequestError::InvalidRequest)?;
            if !shape["intent"].is_string() || !valid_application(&access.application) {
                return Err(ComputerRequestError::InvalidRequest);
            }
            return Ok(Self::Access(access));
        }
        ComputerRequest::parse(bytes).map(Self::Operation)
    }
}

/// Strict operation payload. Empty operations require an empty object payload.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum ComputerOperation {
    /// Query supported operations without prompting or starting a desktop session.
    Capabilities {},
    /// Explicitly request an executor session.
    OpenSession {},
    /// Close the specified session.
    CloseSession {
        /// Executor-issued session identity.
        session: uuid::Uuid,
    },
    /// Enumerate applications visible to this session.
    ListApplications {
        /// Executor-issued session identity.
        session: uuid::Uuid,
    },
    /// Enumerate windows visible to this session.
    ListWindows {
        /// Executor-issued session identity.
        session: uuid::Uuid,
    },
    /// Request a fresh observation of a window returned by inventory.
    Observe(WindowRef),
    /// Request a fresh accessibility snapshot without capture or pixel coordinates.
    ObserveSemantic(WindowRef),
    /// Request focus for one inventoried window.
    FocusWindow(WindowRef),
    /// Click once at an observation-relative pixel or semantic element.
    Click {
        /// Location anchored in the authorized observation.
        target: InputTarget,
    },
    /// Enter literal text into the observed focus.
    TypeText {
        /// Focus and geometry snapshot at observation time.
        observation: ObservationRef,
        /// Literal Unicode text.
        text: String,
    },
    /// Press and release a named key.
    PressKey {
        /// Focus and geometry snapshot at observation time.
        observation: ObservationRef,
        /// Single complete key gesture.
        key: ComputerKey,
    },
    /// Scroll relative to the identified target.
    Scroll {
        /// Origin for this scroll.
        target: InputTarget,
        /// Signed horizontal steps.
        horizontal: i16,
        /// Signed vertical steps.
        vertical: i16,
    },
    /// Invoke an observed accessibility element.
    InvokeElement(ElementRef),
    /// Set a literal value on an observed accessibility element.
    SetValue {
        /// Semantic control identified by the observation.
        target: ElementRef,
        /// Literal replacement value.
        value: String,
    },
}

/// Opaque executor-issued identifiers for a window within a session.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WindowRef {
    /// Session returned by open-session.
    pub session: uuid::Uuid,
    /// Window token unique within this session.
    pub window: uuid::Uuid,
}

/// Identifies one immutable observation including its geometry, scale and focus.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ObservationRef {
    /// Owning session and window.
    pub window: WindowRef,
    /// Executor-issued snapshot token, invalidated on relevant state change.
    pub observation: uuid::Uuid,
}

/// Accessibility element within one observation.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ElementRef {
    /// Snapshot that produced the element.
    pub observation: ObservationRef,
    /// Opaque semantic element identity.
    pub element: uuid::Uuid,
}

/// Input locations scoped to an existing observation.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum InputTarget {
    /// Semantic element reported by the executor.
    Element(ElementRef),
    /// Coordinates in observed image pixels from the top left.
    Pixel {
        /// Snapshot defining origin, scale and bounds.
        observation: ObservationRef,
        /// Horizontal pixel offset.
        x: u32,
        /// Vertical pixel offset.
        y: u32,
    },
}

/// Discrete navigation keys supported by the v1 contract.
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ComputerKey {
    /// Confirm.
    Enter,
    /// Dismiss.
    Escape,
    /// Advance focus.
    Tab,
    /// Delete the preceding character.
    Backspace,
    /// Left arrow.
    Left,
    /// Right arrow.
    Right,
    /// Up arrow.
    Up,
    /// Down arrow.
    Down,
}

/// Operation names advertised by the selected backend for this desktop session.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ComputerCapability {
    /// Support for the corresponding domain operation.
    Capabilities,
    /// Support for the corresponding domain operation.
    OpenSession,
    /// Support for the corresponding domain operation.
    CloseSession,
    /// Support for the corresponding domain operation.
    ListApplications,
    /// Support for the corresponding domain operation.
    ListWindows,
    /// Support for the corresponding domain operation.
    Observe,
    /// Accessibility-only observation, independent of pixel capture permission.
    ObserveSemantic,
    /// Support for the corresponding domain operation.
    FocusWindow,
    /// Support for the corresponding domain operation.
    Click,
    /// Support for the corresponding domain operation.
    TypeText,
    /// Support for the corresponding domain operation.
    PressKey,
    /// Support for the corresponding domain operation.
    Scroll,
    /// Support for the corresponding domain operation.
    InvokeElement,
    /// Support for the corresponding domain operation.
    SetValue,
}

/// Successful domain response. Screenshot bytes travel separately through the
/// host's ephemeral disclosure path.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum ComputerSuccess {
    /// Operations available on this backend.
    Capabilities(Vec<ComputerCapability>),
    /// A new session identity.
    SessionOpened(uuid::Uuid),
    /// Opaque application identities in the requested session.
    Applications(Vec<uuid::Uuid>),
    /// Windows within the requested session.
    Windows(Vec<WindowRef>),
    /// An observed snapshot and the elements addressed within it.
    Observed {
        /// Snapshot identity for subsequent input.
        observation: ObservationRef,
        /// Width in source pixels.
        width: u32,
        /// Height in source pixels.
        height: u32,
        /// Semantic element tokens scoped to this snapshot.
        elements: Vec<uuid::Uuid>,
    },
    /// Accessibility snapshot issued without capturing pixels.
    SemanticObserved {
        /// Fresh identity, scoped to the requested window.
        observation: ObservationRef,
        /// Accessibility element tokens within this snapshot.
        elements: Vec<uuid::Uuid>,
    },
    /// The executor confirmed completion of the requested action.
    Completed {},
}

/// Stable executor failure semantics without backend messages or user content.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ComputerFailure {
    /// Requested behavior is unavailable on this backend.
    Unsupported,
    /// Permission was refused.
    Denied,
    /// A previously granted permission was revoked.
    Revoked,
    /// The session, window, geometry or observation no longer matches.
    StaleTarget,
    /// Cancellation was confirmed before any effect.
    CancelledBeforeEffect,
    /// Some effects were observed before interruption.
    PartialEffect,
    /// Execution may have had effects and must not be automatically replayed.
    Indeterminate,
}

/// Host-owned output. The optional image is moved separately from serializable metadata.
pub struct ComputerOutput {
    /// Domain result suitable for inspection by the host.
    pub result: ComputerSuccess,
    /// Ephemeral bytes for separately authorized model disclosure.
    pub image: Option<crate::provider::EphemeralImage>,
}

/// Explicitly supplied desktop executor; constructing a request never installs one.
#[async_trait::async_trait]
pub trait ComputerExecutor: Send + Sync {
    /// Dispatch a host-admitted request. Implementations must check target identity
    /// at delivery and report uncertain effects without replaying the operation.
    async fn execute(&self, request: ComputerRequest) -> Result<ComputerOutput, ComputerFailure>;
}

/// Errors reported before dispatch. These carry no model-supplied text.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ComputerRequestError {
    /// The byte budget was exceeded before attempting deserialization.
    #[error("computer request exceeds the payload limit")]
    TooLarge,
    /// The original bytes do not represent a valid v1 request.
    #[error("invalid computer request")]
    InvalidRequest,
}

impl ComputerRequest {
    /// Construct a bounded v1 request from trusted SDK types.
    pub fn new(operation: ComputerOperation) -> Result<Self, ComputerRequestError> {
        let payload = RequestPayload {
            version: ComputerVersion::V1,
            operation,
        };
        let bytes =
            serde_json::to_vec(&payload).map_err(|_| ComputerRequestError::InvalidRequest)?;
        if bytes.len() > MAX_REQUEST_BYTES {
            return Err(ComputerRequestError::TooLarge);
        }
        Ok(Self(payload))
    }

    /// Consume a validated request to inspect its operation.
    pub fn into_operation(self) -> ComputerOperation {
        self.0.operation
    }

    /// Decode original bytes directly so duplicate fields remain observable.
    pub fn parse(bytes: &[u8]) -> Result<Self, ComputerRequestError> {
        if bytes.len() > MAX_REQUEST_BYTES {
            return Err(ComputerRequestError::TooLarge);
        }
        let payload: RequestPayload =
            serde_json::from_slice(bytes).map_err(|_| ComputerRequestError::InvalidRequest)?;
        // Serde also accepts positional arrays for named structs. V1 has no array
        // fields; check the original JSON shape after duplicate-preserving decoding.
        fn has_array(value: &serde_json::Value) -> bool {
            match value {
                serde_json::Value::Array(_) => true,
                serde_json::Value::Object(fields) => fields.values().any(has_array),
                _ => false,
            }
        }
        let value =
            serde_json::from_slice(bytes).map_err(|_| ComputerRequestError::InvalidRequest)?;
        // Serde unit variants also accept an object such as {"name":null}.
        // v1 uses string tokens for version and key.
        if has_array(&value)
            || !value
                .get("version")
                .is_some_and(serde_json::Value::is_string)
            || value
                .pointer("/operation/press_key/key")
                .is_some_and(|key| !key.is_string())
        {
            return Err(ComputerRequestError::InvalidRequest);
        }
        Ok(Self(payload))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn action_access_is_host_only_and_preserves_strict_legacy_parsing() {
        let bytes = br#"{"application":"Todo","intent":"act"}"#;
        assert!(ComputerToolRequest::validate_original(bytes).is_ok());
        assert!(ComputerToolRequest::parse(bytes).is_err());
        assert!(ComputerRequest::parse(bytes).is_err());
        for bad in [
            r#"["Todo","act"]"#,
            r#"{"application":"Todo","intent":{"act":null}}"#,
            r#"{"application":"Todo","intent":"act","intent":"inspect"}"#,
            r#"{"application":"Todo","intent":"act","pid":1}"#,
            r#"{"application":"../Todo","intent":"act_with_vision"}"#,
        ] {
            assert!(ComputerToolRequest::validate_original(bad.as_bytes()).is_err());
        }
    }

    #[test]
    fn reject_non_string_protocol_tokens() {
        assert!(ComputerRequest::parse(br#"{"version":{"talos.computer.executor/v1":null},"operation":{"open_session":{}}}"#).is_err());
        assert!(ComputerRequest::parse(br#"{"version":"talos.computer.executor/v1","operation":{"press_key":{"key":{"tab":null},"observation":{"window":{"session":"00000000-0000-0000-0000-000000000001","window":"00000000-0000-0000-0000-000000000002"},"observation":"00000000-0000-0000-0000-000000000003"}}}}"#).is_err());
    }

    #[test]
    fn key_requests_preserve_snapshot_identity_and_reject_unknown_gestures() {
        let session = uuid::Uuid::from_u128(1);
        let window = uuid::Uuid::from_u128(2);
        let payload = |snapshot: u128, key: &str| {
            serde_json::to_vec(&serde_json::json!({
                "version": "talos.computer.executor/v1",
                "operation": {"press_key": {
                    "observation": {
                        "window": {"session": session, "window": window},
                        "observation": uuid::Uuid::from_u128(snapshot)
                    },
                    "key": key
                }}
            }))
            .expect("serialize test fixture")
        };
        let earlier = ComputerRequest::parse(&payload(3, "enter")).expect("earlier snapshot");
        let later = ComputerRequest::parse(&payload(4, "enter")).expect("later snapshot");
        assert!(earlier != later);
        assert!(ComputerRequest::parse(&payload(3, "hold_shift")).is_err());
    }

    #[test]
    fn rejects_ambiguous_or_unknown_requests_before_dispatch() {
        for operation in [
            r#"{"capabilities":{"hidden":true}}"#,
            r#"{"capabilities":{},"capabilities":{}}"#,
            r#"{"close_session":{"session":"00000000-0000-0000-0000-000000000001","session":"00000000-0000-0000-0000-000000000002"}}"#,
            r#"{"unknown":{}}"#,
        ] {
            let bytes =
                format!(r#"{{"version":"talos.computer.executor/v1","operation":{operation}}}"#);
            assert!(ComputerRequest::parse(bytes.as_bytes()).is_err());
        }
        assert!(
            ComputerRequest::parse(br#"{"version":"v2","operation":{"capabilities":{}}}"#).is_err()
        );
        assert!(matches!(
            ComputerRequest::parse(&vec![0; MAX_REQUEST_BYTES + 1]),
            Err(ComputerRequestError::TooLarge)
        ));
        assert!(
            ComputerRequest::parse(
                br#"{"version":"talos.computer.executor/v1","operation":{"capabilities":{}}}"#
            )
            .is_ok()
        );
    }
}
