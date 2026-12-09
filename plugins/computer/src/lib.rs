//! Native adapters for the independently built desktop helper.
#[cfg(all(target_os = "linux", feature = "atspi"))]
pub mod atspi;
#[cfg(target_os = "linux")]
pub mod niri;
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
