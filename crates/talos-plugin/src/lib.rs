//! Talos plugin — lifecycle hooks, built-in hook handlers, and plugin manifest parser.

#[cfg(feature = "archive")]
pub mod archive;
pub mod builtin;
pub mod error;
pub mod event;
pub mod handler;
pub mod install;
#[cfg(feature = "wasm")]
pub mod lifecycle;
pub mod manifest;
pub mod registry;
pub mod resolution;
#[cfg(feature = "signed-bundles")]
pub mod signed;
#[cfg(feature = "wasm")]
pub mod wasm;

// Keep static release admission and the language sandbox on the same ceilings.
#[cfg(any(feature = "wasm", feature = "archive"))]
mod language_limits {
    pub(super) const MAX_MEMORY_BYTES: usize = 64 * 1024 * 1024;
    pub(super) const MAX_TABLE_ELEMENTS: usize = 16_384;
    pub(super) const MAX_TABLES: usize = 1;
}

pub use builtin::LoggingHandler;
pub use error::HookError;
pub use event::{
    ALL_HOOK_EVENT_KINDS, BudgetKind, HookEvent, HookEventKind, ToolObservation, TurnEndReason,
    TurnId, TurnStatus,
};
pub use handler::{HookContext, HookHandler, HookResult};
pub use install::{InstallError, install_bundle, install_bundle_with_guard};
pub use manifest::{
    BundleManifest, BundleMetadata, CompatibleManifest, LanguageProviderDeclaration, ManifestError,
    MigrationOptions, PluginHook, PluginManifest, PluginMetadata, PluginSkill, PluginTool,
    migrate_legacy_manifest, parse_compatible_manifest,
};
pub use registry::{HookOutcome, HookRegistration, HookRegistry};
pub use resolution::{
    ResolutionConsent, ResolutionError, ResolutionLimits, ResolutionRequest, ResolutionResult,
    resolve_verified_bundle,
};
#[cfg(feature = "wasm")]
pub use wasm::{LoadedLanguageProvider, WasmLanguageProvider, load_declared_language_provider};
