//! Native adapters for the independently built desktop helper.
#[cfg(all(target_os = "linux", feature = "atspi"))]
pub mod atspi;
#[cfg(target_os = "linux")]
pub mod niri;
pub mod semantic_binding;
#[cfg(all(target_os = "linux", feature = "x11"))]
pub mod x11;

/// Opaque target identity shared by the helper protocol and native adapters.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct WindowRef {
    /// Authorized host session.
    pub session: uuid::Uuid,
    /// Window observation within that session.
    pub window: uuid::Uuid,
}

/// Opaque coordinates from a single semantic observation.
#[derive(Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ElementRef {
    /// Snapshot and owning window.
    pub observation: ObservationRef,
    /// Identity of the observed control.
    pub element: uuid::Uuid,
}

/// A snapshot of a session-bound window.
#[derive(Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ObservationRef {
    /// Window identified by authorized inventory.
    pub window: crate::WindowRef,
    /// Snapshot identity.
    pub observation: uuid::Uuid,
}

#[cfg(all(target_os = "macos", feature = "macos-ax"))]
pub mod macos;
#[cfg(all(target_os = "windows", feature = "windows-uia"))]
pub mod windows;

/// Result of one semantic replacement attempt.
pub enum WriteOutcome {
    /// The operation was rejected before calling the value provider.
    Refused,
    /// The provider confirmed the requested write.
    Completed,
    /// The provider may have applied the value.
    Indeterminate,
}
