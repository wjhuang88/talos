//! Embeddable Talos agent runtime facade.
//!
//! This crate is the SDK-style entrypoint for Rust projects that want to reuse
//! Talos's agent turn loop without depending on the Talos CLI or TUI crates.
//!
//! # Single direct Talos dependency
//!
//! Implement [`LanguageModel`], [`AgentTool`] and [`SandboxProvider`] using the canonical
//! types explicitly re-exported here. No other direct `talos-*` dependency is required
//! for core provider/tool/message/event/permission/sandbox composition. A built-in
//! provider from `talos-provider` is optional, not part of this requirement.
//!
//! Re-exports preserve the original type identity and source-crate imports. The SDK
//! remains pre-1.0 and semver-bound; these additive I280 paths are not in published
//! v0.10.0. Existing experimental feature and subsystem support boundaries are not
//! expanded into an unrestricted facade. In particular, runtime internals and arbitrary
//! session-management, hook and evaluator APIs are not promised by the core contract.
//!
//! Build with [`RuntimeBuilder`], await [`RuntimeHandle::submit`], consume
//! [`SessionEvent`] values and await bounded shutdown. Importing facade types never
//! grants permission: unresolved approvals and unavailable sandbox isolation remain
//! fail-closed by default.

#[cfg(feature = "shared-composition")]
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;

#[cfg(feature = "shared-composition")]
use crate::composition::SharedToolProfile;
use async_trait::async_trait;
use serde_json::Value;
use sha2::Digest;
use talos_agent::auto_resolver::{
    AutoPermissionControl, AutoPermissionResolver, ManagedWorkspaceLease,
    ProviderAutoPermissionAssessor,
};
pub use talos_agent::permission_pipeline::{ApprovalAttribution, ApprovalObservation};
use talos_agent::permission_pipeline::{
    ApprovalResolver, ApprovalResolverError, PermissionApprovalRequest,
};
use talos_agent::session::{AppServerSession, RuntimeAdmissionControl};
use talos_agent::{Agent, SandboxFallbackHandler};
use talos_core::session::{RuntimePolicy, SessionConfig, SessionOp};
use talos_core::tool::ToolRegistry;
#[cfg(test)]
use talos_permission::PermissionRequest;
use talos_permission::{
    GrantSource, InteractionCapability, PermissionContext, PermissionEngine, PermissionSessionState,
};
use talos_plugin::HookRegistry;
use talos_skill::{Skill, SkillIndex};
use thiserror::Error;
use tokio::sync::mpsc;

pub mod automation;
#[cfg(feature = "bundle-discovery")]
pub mod bundle_discovery;
pub mod evaluation_artifacts;
#[cfg(feature = "managed-languages")]
pub mod managed_languages;

/// Limits for the Runtime-owned workspace evidence snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EvaluationEvidenceLimits {
    /// Maximum number of regular files included in a snapshot.
    pub max_files: usize,
    /// Maximum total bytes read from regular files.
    pub max_bytes: u64,
}

impl Default for EvaluationEvidenceLimits {
    fn default() -> Self {
        Self {
            max_files: 256,
            max_bytes: 16 * 1024 * 1024,
        }
    }
}

/// Runtime-owned, ephemeral evidence snapshot for one exact session and evaluation subject.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvaluationEvidenceSnapshot {
    /// Session that owns the evidence; UI-generated identities are not accepted.
    session_id: uuid::Uuid,
    /// Exact subject and workspace revision observed by the Runtime.
    subject: talos_core::evaluation::EvaluationSubject,
    /// Revision-bound evidence supplied to the independent evaluator.
    evidence: Vec<ValidationEvidence>,
    observations: Vec<talos_agent::evaluator::ArtifactObservation>,
    file_digests: std::collections::BTreeMap<String, [u8; 32]>,
}

/// Bounded workspace evidence producer owned by the Runtime.
///
/// The source is deliberately ephemeral and read-only. It hashes the bounded regular-file
/// contents under the configured workspace and binds the resulting record to the Runtime
/// session and exact subject. Any unreadable entry, symlink, or bound violation fails closed.
pub struct RuntimeEvaluationEvidenceSource {
    session_id: uuid::Uuid,
    workspace_root: PathBuf,
    workspace_directory: Result<cap_std::fs::Dir, String>,
    limits: EvaluationEvidenceLimits,
    capture_slots: Arc<tokio::sync::Semaphore>,
    authority: uuid::Uuid,
}

type WorkspaceDigest = (
    PathBuf,
    [u8; 32],
    std::collections::BTreeMap<String, [u8; 32]>,
);

impl RuntimeEvaluationEvidenceSource {
    /// Create a source for one Runtime session and workspace root.
    #[must_use]
    pub fn new(session_id: uuid::Uuid, workspace_root: impl Into<PathBuf>) -> Self {
        let workspace_root = workspace_root.into();
        // Pin authority once. Later renames or replacements of the ambient path must
        // never redirect this session's evidence reads into another workspace.
        let workspace_directory =
            cap_std::fs::Dir::open_ambient_dir(&workspace_root, cap_std::ambient_authority())
                .map_err(|error| format!("workspace is unavailable: {error}"));
        let workspace_root = std::fs::canonicalize(&workspace_root).unwrap_or(workspace_root);
        Self {
            session_id,
            workspace_root,
            workspace_directory,
            limits: EvaluationEvidenceLimits::default(),
            capture_slots: Arc::new(tokio::sync::Semaphore::new(1)),
            authority: uuid::Uuid::new_v4(),
        }
    }

    /// Override snapshot bounds; zero values are rejected by [`Self::capture`].
    #[must_use]
    pub fn with_limits(mut self, limits: EvaluationEvidenceLimits) -> Self {
        self.limits = limits;
        self
    }

    /// Return the durable Runtime session identity owning future snapshots.
    #[must_use]
    pub const fn session_id(&self) -> uuid::Uuid {
        self.session_id
    }

    /// Create an artifact registry sharing this exact pinned workspace authority.
    #[must_use]
    pub fn artifact_registry(&self) -> Arc<evaluation_artifacts::RuntimeArtifactEvidenceRegistry> {
        Arc::new(evaluation_artifacts::RuntimeArtifactEvidenceRegistry::from_source(self))
    }

    /// Use the host's retained blocking-worker budget for capture and shutdown accounting.
    #[must_use]
    pub fn with_capture_slots(mut self, slots: Arc<tokio::sync::Semaphore>) -> Self {
        self.capture_slots = slots;
        self
    }

    /// Compute a revision without blocking the caller's executor.
    ///
    /// A cancelled or timed-out wait retains its single worker slot until the OS read returns;
    /// repeated requests therefore cannot accumulate detached filesystem workers.
    pub async fn workspace_revision_async(
        self: &Arc<Self>,
    ) -> Result<talos_core::evaluation::WorkspaceRevision, String> {
        let source = self.clone();
        self.run_capture(move || source.workspace_revision()).await
    }

    /// Capture bounded evidence on a single blocking worker, returning unavailable on timeout.
    pub async fn capture_async(
        self: &Arc<Self>,
        subject: talos_core::evaluation::EvaluationSubject,
    ) -> Result<EvaluationEvidenceSnapshot, String> {
        let source = self.clone();
        self.run_capture(move || source.capture(subject)).await
    }

    /// Capture execution-bound artifact observations between matching workspace revisions.
    pub async fn capture_artifacts_async(
        self: &Arc<Self>,
        subject: talos_core::evaluation::EvaluationSubject,
        registry: &Arc<evaluation_artifacts::RuntimeArtifactEvidenceRegistry>,
    ) -> Result<EvaluationEvidenceSnapshot, String> {
        if registry.authority != self.authority {
            return Err("artifact registry belongs to another workspace authority".into());
        }
        let mut snapshot = self.capture_async(subject).await?;
        snapshot.observations = registry.capture_async(subject).await?;
        snapshot.verify_observation_contents()?;
        if snapshot
            .observations
            .iter()
            .any(|record| record.session_id != self.session_id)
        {
            return Err("artifact registry belongs to another session".into());
        }
        if self.workspace_revision_async().await? != subject.workspace {
            return Err("workspace changed during artifact capture".into());
        }
        Ok(snapshot)
    }

    async fn run_capture<T: Send + 'static>(
        &self,
        capture: impl FnOnce() -> Result<T, String> + Send + 'static,
    ) -> Result<T, String> {
        let permit = self
            .capture_slots
            .clone()
            .try_acquire_owned()
            .map_err(|_| "workspace evidence capture is busy".to_owned())?;
        let worker = tokio::task::spawn_blocking(move || {
            let _permit = permit;
            capture()
        });
        tokio::time::timeout(std::time::Duration::from_secs(2), worker)
            .await
            .map_err(|_| "workspace evidence capture timed out".to_owned())?
            .map_err(|_| "workspace evidence capture failed".to_owned())?
    }

    /// Compute the current bounded workspace identity and content revision.
    pub fn workspace_revision(&self) -> Result<talos_core::evaluation::WorkspaceRevision, String> {
        let (root, digest, _) = self.snapshot_digest()?;
        Self::revision_for_digest(&root, digest)
    }

    fn revision_for_digest(
        root: &std::path::Path,
        digest: [u8; 32],
    ) -> Result<talos_core::evaluation::WorkspaceRevision, String> {
        let mut identity = sha2::Sha256::new();
        identity.update(b"talos-runtime-workspace-v1");
        identity.update(root.as_os_str().as_encoded_bytes());
        let identity = uuid::Uuid::from_bytes(
            sha2::Sha256::digest(identity.finalize())[..16]
                .try_into()
                .expect("sha256 prefix has a fixed length"),
        );
        let revision = u64::from_le_bytes(
            digest[..8]
                .try_into()
                .expect("sha256 prefix has a fixed length"),
        );
        Ok(talos_core::evaluation::WorkspaceRevision {
            id: identity,
            revision,
        })
    }

    /// Capture one fresh, session-bound evidence snapshot for the supplied subject.
    pub fn capture(
        &self,
        subject: talos_core::evaluation::EvaluationSubject,
    ) -> Result<EvaluationEvidenceSnapshot, String> {
        subject.validate().map_err(|error| error.to_string())?;
        let (root, before_digest, file_digests) = self.snapshot_digest()?;
        let current_workspace = Self::revision_for_digest(&root, before_digest)?;
        if subject.workspace != current_workspace {
            return Err("workspace evidence revision is stale".into());
        }
        let mut digest = sha2::Sha256::new();
        digest.update(b"talos-runtime-evaluation-v1");
        digest.update(self.session_id.as_bytes());
        digest.update(subject.mission.id.as_bytes());
        digest.update(subject.mission.revision.to_le_bytes());
        digest.update(subject.goal.id.as_bytes());
        digest.update(subject.goal.revision.to_le_bytes());
        digest.update(subject.workspace.id.as_bytes());
        digest.update(subject.workspace.revision.to_le_bytes());
        digest.update(before_digest);
        let record_digest = hex_digest(&digest.finalize());
        let evidence_id = uuid::Uuid::from_bytes(
            sha2::Sha256::digest(record_digest.as_bytes())[..16]
                .try_into()
                .expect("sha256 prefix has a fixed length"),
        );
        let evidence_ref = talos_core::evaluation::EvidenceRef {
            id: evidence_id,
            kind: "runtime-session-workspace-v1".into(),
        };
        // A workspace hash proves only that the bounded snapshot was collected. It is not
        // semantic validation of an arbitrary goal, so keep it unavailable until a real
        // criterion-aware producer supplies validation evidence.
        let after_digest = self.snapshot_digest()?.1;
        if before_digest != after_digest {
            return Err("workspace changed while evidence was captured".into());
        }
        let evidence = ValidationEvidence::new(
            evidence_ref,
            ValidationEvidenceStatus::Unavailable,
            record_digest,
        )
        .map_err(|error| error.to_string())?;
        Ok(EvaluationEvidenceSnapshot {
            session_id: self.session_id,
            subject,
            evidence: vec![evidence],
            observations: Vec::new(),
            file_digests,
        })
    }

    fn snapshot_digest(&self) -> Result<WorkspaceDigest, String> {
        if self.limits.max_files == 0 || self.limits.max_bytes == 0 {
            return Err("evaluation evidence bounds must be non-zero".into());
        }
        let directory = self.workspace_directory.as_ref().map_err(Clone::clone)?;
        verify_workspace_root(directory, &self.workspace_root)?;
        let root = self.workspace_root.clone();
        let mut files = Vec::new();
        let mut total_bytes = 0_u64;
        let mut entries_remaining = 4096;
        collect_workspace_files(
            directory,
            std::path::Path::new(""),
            self.limits,
            &mut files,
            &mut total_bytes,
            &mut entries_remaining,
            0,
        )?;
        files.sort_by(|left, right| left.0.cmp(&right.0));
        let mut digest = sha2::Sha256::new();
        digest.update(b"talos-runtime-workspace-content-v1");
        let mut file_digests = std::collections::BTreeMap::new();
        for (path, bytes, file_digest) in files {
            digest.update((path.len() as u64).to_le_bytes());
            digest.update(path.as_bytes());
            digest.update(bytes.to_le_bytes());
            digest.update(file_digest);
            file_digests.insert(path, file_digest);
        }
        verify_workspace_root(directory, &self.workspace_root)?;
        Ok((root, digest.finalize().into(), file_digests))
    }
}

impl EvaluationEvidenceSnapshot {
    /// Whether authoritative artifact observations or successful validation evidence exist.
    #[must_use]
    pub fn has_semantic_evidence(&self) -> bool {
        !self.observations.is_empty()
            || self
                .evidence
                .iter()
                .any(|evidence| evidence.status == ValidationEvidenceStatus::Passed)
    }

    fn verify_observation_contents(&self) -> Result<(), String> {
        for observation in &self.observations {
            let observed = observation
                .content
                .as_ref()
                .map(|content| <[u8; 32]>::from(sha2::Sha256::digest(content.as_bytes())));
            if observed.as_ref() != self.file_digests.get(&observation.relative_path) {
                return Err("artifact contents differ from workspace revision snapshot".into());
            }
        }
        Ok(())
    }
}

fn verify_workspace_root(
    directory: &cap_std::fs::Dir,
    path: &std::path::Path,
) -> Result<(), String> {
    use cap_fs_ext::MetadataExt;
    let current = cap_std::fs::Dir::open_ambient_dir(path, cap_std::ambient_authority())
        .map_err(|error| format!("workspace root unavailable: {error}"))?;
    let pinned = directory
        .dir_metadata()
        .map_err(|error| error.to_string())?;
    let current = current.dir_metadata().map_err(|error| error.to_string())?;
    let same =
        std::panic::catch_unwind(|| pinned.dev() == current.dev() && pinned.ino() == current.ino())
            .map_err(|_| "workspace root identity unavailable")?;
    if !same {
        return Err("workspace root has been replaced".into());
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn collect_workspace_files(
    directory: &cap_std::fs::Dir,
    relative_directory: &std::path::Path,
    limits: EvaluationEvidenceLimits,
    files: &mut Vec<(String, u64, [u8; 32])>,
    total_bytes: &mut u64,
    entries_remaining: &mut usize,
    depth: usize,
) -> Result<(), String> {
    use cap_fs_ext::{DirExt, FollowSymlinks, OpenOptionsFollowExt, OpenOptionsSyncExt};
    if depth > 32 {
        return Err("workspace evidence directory depth exceeded".into());
    }
    let entries = directory
        .entries()
        .map_err(|error| format!("workspace cannot be inspected: {error}"))?;
    for entry in entries {
        *entries_remaining = entries_remaining
            .checked_sub(1)
            .ok_or_else(|| "workspace evidence entry bound exceeded".to_owned())?;
        let entry = entry.map_err(|error| format!("workspace cannot be inspected: {error}"))?;
        let name = entry.file_name();
        let path = relative_directory.join(&name);
        let metadata = directory
            .symlink_metadata(&name)
            .map_err(|error| format!("workspace cannot be inspected: {error}"))?;
        if metadata.file_type().is_symlink() {
            return Err("workspace contains an unsupported symlink entry".into());
        }
        if metadata.is_dir() {
            // Generated and VCS metadata is not user-authored workspace evidence. Excluding it
            // keeps the bounded snapshot stable across builds and prevents `target/` from
            // consuming the entire evidence budget.
            if is_ignored_workspace_directory(&path) {
                continue;
            }
            // Each lookup is one component relative to a pinned directory. No
            // path-based check/open sequence can follow a substituted symlink.
            let child = directory
                .open_dir_nofollow(&name)
                .map_err(|error| format!("workspace directory cannot be opened: {error}"))?;
            collect_workspace_files(
                &child,
                &path,
                limits,
                files,
                total_bytes,
                entries_remaining,
                depth + 1,
            )?;
            continue;
        }
        if !metadata.is_file() {
            return Err("workspace contains an unsupported non-file entry".into());
        }
        if files.len() >= limits.max_files {
            return Err("workspace evidence file bound exceeded".into());
        }
        let remaining = limits.max_bytes.saturating_sub(*total_bytes);
        if metadata.len() > remaining {
            return Err("workspace evidence byte bound exceeded".into());
        }
        let mut options = cap_std::fs::OpenOptions::new();
        options.read(true).follow(FollowSymlinks::No).nonblock(true);
        let file = directory
            .open_with(&name, &options)
            .map_err(|error| format!("workspace file cannot be read: {error}"))?;
        // Reject substituted FIFOs/devices before any read; nonblocking open also
        // prevents a FIFO substitution from hanging while waiting for a writer.
        let opened_metadata = file
            .metadata()
            .map_err(|error| format!("workspace file cannot be inspected: {error}"))?;
        if !opened_metadata.is_file() {
            return Err("workspace contains an unsupported non-file entry".into());
        }
        if opened_metadata.len() > remaining {
            return Err("workspace evidence byte bound exceeded".into());
        }
        let mut bytes = Vec::new();
        std::io::Read::read_to_end(
            &mut std::io::Read::take(file, remaining.saturating_add(1)),
            &mut bytes,
        )
        .map_err(|error| format!("workspace file cannot be read: {error}"))?;
        let size = u64::try_from(bytes.len()).map_err(|_| "workspace file is too large")?;
        *total_bytes = total_bytes
            .checked_add(size)
            .ok_or_else(|| "workspace evidence byte bound exceeded".to_owned())?;
        if *total_bytes > limits.max_bytes {
            return Err("workspace evidence byte bound exceeded".into());
        }
        let relative = path
            .to_str()
            .ok_or_else(|| "workspace path is not valid UTF-8".to_owned())?
            .replace(std::path::MAIN_SEPARATOR, "/");
        files.push((relative, size, sha2::Sha256::digest(bytes).into()));
    }
    Ok(())
}

fn is_ignored_workspace_directory(path: &std::path::Path) -> bool {
    matches!(
        path.file_name().and_then(|name| name.to_str()),
        Some(".git") | Some("target") | Some("node_modules")
    )
}

fn hex_digest(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Shared language-provider host context for optional TUI and symbol consumers.
#[cfg(feature = "language-provider")]
pub struct LanguageProviderHost {
    context: talos_text::SharedLanguageProvider,
}

#[cfg(feature = "language-provider")]
impl Clone for LanguageProviderHost {
    fn clone(&self) -> Self {
        Self {
            context: self.context.clone(),
        }
    }
}

#[cfg(feature = "language-provider")]
impl LanguageProviderHost {
    /// Construct a host from one loaded provider instance.
    pub fn new(provider: Box<dyn talos_text::LanguageProviderBundle>) -> Self {
        Self {
            context: talos_text::SharedLanguageProvider::new(provider),
        }
    }

    /// Access the shared provider context.
    pub fn context(&self) -> &talos_text::SharedLanguageProvider {
        &self.context
    }

    /// Clone the shared context for injection into a TUI or tool consumer.
    pub fn shared_context(&self) -> talos_text::SharedLanguageProvider {
        self.context.clone()
    }

    /// Execute a symbol operation against the same provider instance used for highlighting.
    pub fn with_symbols<R>(
        &self,
        operation: impl FnOnce(&mut dyn talos_text::SymbolProvider) -> R,
    ) -> Option<R> {
        self.context.with_symbols(operation)
    }
}

mod shutdown;
mod skill_read;

pub use shutdown::{
    ActiveTurnPolicy, RuntimeShutdownHandle, ShutdownActiveTurnOutcome, ShutdownActorOutcome,
    ShutdownDurableOutcome, ShutdownFinalizerId, ShutdownFinalizerOutcome,
    ShutdownFinalizerRegistryError, ShutdownFinalizerReport, ShutdownOptions, ShutdownOptionsError,
    ShutdownPlanId, ShutdownReport,
};
use shutdown::{RuntimeFinalizer, RuntimeFinalizerRegistry, ShutdownCoordinator};

struct BackgroundJobsRuntimeFinalizer {
    handle: talos_agent::session::BackgroundJobFinalizerHandle,
}

struct SandboxRuntimeFinalizer {
    receipt: talos_sandbox::SandboxCleanupReceipt,
}

struct ToolCleanupRuntimeFinalizer {
    owners: Vec<Arc<dyn talos_core::tool::ToolCleanupOwner>>,
    seal_failed: std::sync::atomic::AtomicBool,
}

impl RuntimeFinalizer for ToolCleanupRuntimeFinalizer {
    fn seal_admission(&self) {
        for owner in &self.owners {
            if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| owner.seal())).is_err() {
                self.seal_failed
                    .store(true, std::sync::atomic::Ordering::SeqCst);
            }
        }
    }

    fn identifier(&self) -> ShutdownFinalizerId {
        ShutdownFinalizerId::new("tool_commands")
    }

    fn order(&self) -> u16 {
        85
    }

    fn cap(&self) -> std::time::Duration {
        std::time::Duration::from_secs(5)
    }

    fn finalize(&self) -> shutdown::RuntimeFinalizerFuture {
        let owners = self.owners.clone();
        let seal_failed = self.seal_failed.load(std::sync::atomic::Ordering::SeqCst);
        Box::pin(async move {
            if seal_failed {
                return Err(shutdown::RuntimeFinalizerError);
            }
            let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(5);
            for owner in owners {
                owner
                    .wait(deadline.saturating_duration_since(tokio::time::Instant::now()))
                    .await
                    .map_err(|_| shutdown::RuntimeFinalizerError)?;
            }
            Ok(())
        })
    }
}

impl RuntimeFinalizer for SandboxRuntimeFinalizer {
    fn identifier(&self) -> ShutdownFinalizerId {
        ShutdownFinalizerId::new("sandbox_commands")
    }

    fn order(&self) -> u16 {
        90
    }

    fn cap(&self) -> std::time::Duration {
        std::time::Duration::from_secs(5)
    }

    fn finalize(&self) -> shutdown::RuntimeFinalizerFuture {
        let receipt = self.receipt.clone();
        Box::pin(async move {
            receipt
                .wait(std::time::Duration::from_secs(5))
                .await
                .map_err(|_| shutdown::RuntimeFinalizerError)
        })
    }
}

impl RuntimeFinalizer for BackgroundJobsRuntimeFinalizer {
    fn identifier(&self) -> ShutdownFinalizerId {
        ShutdownFinalizerId::new("background_jobs")
    }

    fn order(&self) -> u16 {
        100
    }

    fn cap(&self) -> std::time::Duration {
        std::time::Duration::from_secs(3)
    }

    fn finalize(&self) -> shutdown::RuntimeFinalizerFuture {
        let handle = self.handle.clone();
        Box::pin(async move {
            handle
                .finalize()
                .await
                .map_err(|_| shutdown::RuntimeFinalizerError)
        })
    }
}

#[cfg(feature = "tool-composition")]
#[doc(hidden)]
pub mod composition;

/// Optional, explicit STORE-002 E composition of current local domain stores.
/// The notebook is enabled only through explicit host and owner opt-in.
#[cfg(feature = "local-storage")]
pub mod local_storage;
/// Opt-in notebook domain contracts and permission-bound tool.
#[cfg(feature = "notebook")]
pub mod notebook;

pub use talos_agent::auto_resolver::{AutoDecisionReport, AutoRiskClass};

/// Decision observed during approval, before final permission admission.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuntimeReviewOutcome {
    /// Model recommended a single invocation.
    AutoApproveOnce,
    /// Assessment deferred to the configured host approval channel.
    FallbackToHost,
    /// Host approved the request.
    HostApproved,
    /// Host denied the request.
    Denied,
}

/// Redacted decision event correlated with a product tool call.
pub struct RuntimeReviewEvent {
    /// Opaque permission-session identity.
    pub session_id: String,
    /// SHA-256 of the product tool call ID.
    pub call_id_digest: String,
    /// Decision source and disposition.
    pub outcome: RuntimeReviewOutcome,
}

type ReviewSink = Arc<dyn Fn(RuntimeReviewEvent) + Send + Sync>;

fn emit_review(sink: &Option<ReviewSink>, outcome: RuntimeReviewOutcome) {
    if let Some(sink) = sink
        && let Some((session_id, call_id_digest)) =
            talos_agent::permission_pipeline::review_correlation()
    {
        sink(RuntimeReviewEvent {
            session_id,
            call_id_digest,
            outcome,
        });
    }
}

/// Host policy for the dedicated, tool-free permission assessment model.
pub struct RuntimeAutoEvaluator {
    /// Dedicated evaluator chosen by the embedding host.
    pub model: Arc<dyn LanguageModel>,
    /// Maximum elapsed time for a single assessment.
    pub timeout: std::time::Duration,
    /// Maximum dispatches across this runtime, including failed attempts.
    pub max_assessments: u64,
    /// Locally classified risk classes eligible for model evaluation.
    pub allowed_risks: Vec<AutoRiskClass>,
}
pub use talos_agent::evaluator::{
    EvaluatorAdmission, EvaluatorAssessor, EvaluatorError, EvaluatorFailure, EvaluatorOutcome,
    EvaluatorRequest, IndependentEvaluator, ProviderEvaluatorAssessor, ValidationEvidence,
    ValidationEvidenceStatus,
};
pub use talos_agent::{
    AgentError, CommandOutputStorage, SandboxFallbackContext, SandboxFallbackDecision,
    SandboxFallbackPolicy,
};

/// Shared independent evaluation coordinator for embedded clients.
///
/// The caller owns the revision-bound claim and evidence provenance. This service only delegates
/// to the independent evaluator; it never creates a claim, mutates Work state, or turns executor
/// text into a verdict.
pub struct RuntimeEvaluationService {
    evaluator: IndependentEvaluator,
}

/// Ephemeral, Runtime-owned evaluation context for one explicit Desktop/SDK task.
///
/// Creation is the authority boundary for Mission/Goal identities and the initial workspace
/// revision. The context is intentionally not persisted; callers must display `Unavailable`
/// after restart until a supported durable owner restores it.
#[derive(Debug, Clone)]
pub struct RuntimeEvaluationContext {
    claim: talos_core::evaluation::CompletionClaim,
}

impl RuntimeEvaluationContext {
    /// Create a context from an explicit user goal and immutable criteria snapshot.
    pub fn new(
        goal: impl Into<String>,
        criteria: Vec<talos_core::evaluation::AcceptanceCriterion>,
        workspace: talos_core::evaluation::WorkspaceRevision,
    ) -> Result<Self, talos_core::evaluation::EvaluationError> {
        let mission = talos_core::work::WorkIdentity {
            id: uuid::Uuid::new_v4(),
            kind: talos_core::work::WorkKind::Mission,
            revision: 1,
        };
        let goal_identity = talos_core::work::WorkIdentity {
            id: uuid::Uuid::new_v4(),
            kind: talos_core::work::WorkKind::Goal,
            revision: 1,
        };
        let subject = talos_core::evaluation::EvaluationSubject {
            mission,
            goal: goal_identity,
            workspace,
        };
        let claim = talos_core::evaluation::CompletionClaim::new(
            subject,
            criteria,
            Vec::new(),
            Vec::new(),
            goal,
        )?;
        Ok(Self { claim })
    }

    /// Return the immutable claim snapshot to the explicit evaluation action.
    #[must_use]
    pub fn claim(&self) -> &talos_core::evaluation::CompletionClaim {
        &self.claim
    }
}

impl RuntimeEvaluationService {
    /// Construct a coordinator with an injected assessor for deterministic integrations.
    #[must_use]
    pub fn new(assessor: Arc<dyn EvaluatorAssessor>, deadline: std::time::Duration) -> Self {
        Self {
            evaluator: IndependentEvaluator::new(assessor, deadline),
        }
    }

    /// Construct a coordinator around a provider-backed evaluator.
    #[must_use]
    pub fn provider(provider: Arc<dyn LanguageModel>, deadline: std::time::Duration) -> Self {
        Self::new(Arc::new(ProviderEvaluatorAssessor::new(provider)), deadline)
    }

    /// Evaluate an already-authorized claim with bounded, fail-closed semantics.
    pub async fn evaluate(
        &self,
        claim: &talos_core::evaluation::CompletionClaim,
        evidence: Vec<ValidationEvidence>,
    ) -> EvaluatorOutcome {
        self.evaluator.evaluate(claim, evidence).await
    }

    /// Evaluate a Runtime-produced snapshot only when both session and subject bindings match.
    ///
    /// This is the boundary used by presentation adapters: they cannot substitute a fixture,
    /// another session, or an old workspace revision while retaining the evaluator's authority.
    pub async fn evaluate_snapshot(
        &self,
        expected_session: uuid::Uuid,
        claim: &talos_core::evaluation::CompletionClaim,
        snapshot: &EvaluationEvidenceSnapshot,
    ) -> EvaluatorOutcome {
        if snapshot.session_id != expected_session {
            return EvaluatorOutcome::Failure(EvaluatorFailure {
                evaluator: "runtime-evidence-binding".into(),
                reason: "evaluation evidence belongs to another Runtime session".into(),
            });
        }
        if snapshot.subject != claim.subject {
            return EvaluatorOutcome::Failure(EvaluatorFailure {
                evaluator: "runtime-evidence-binding".into(),
                reason: "evaluation evidence subject or workspace revision is stale".into(),
            });
        }
        if !snapshot
            .evidence
            .iter()
            .any(|record| record.status == ValidationEvidenceStatus::Passed)
            && snapshot.observations.is_empty()
        {
            return EvaluatorOutcome::Failure(EvaluatorFailure {
                evaluator: "runtime-evidence-binding".into(),
                reason: "workspace fingerprint is not criterion validation evidence".into(),
            });
        }
        if snapshot
            .observations
            .iter()
            .any(|record| record.session_id != expected_session || record.subject != claim.subject)
        {
            return EvaluatorOutcome::Failure(EvaluatorFailure {
                evaluator: "runtime-evidence-binding".into(),
                reason: "artifact observation session or subject mismatch".into(),
            });
        }
        self.evaluator
            .evaluate_with_observations(
                claim,
                snapshot.evidence.clone(),
                snapshot.observations.clone(),
                tokio_util::sync::CancellationToken::new(),
            )
            .await
    }

    /// Evaluate with caller-owned cancellation.
    pub async fn evaluate_with_cancellation(
        &self,
        claim: &talos_core::evaluation::CompletionClaim,
        evidence: Vec<ValidationEvidence>,
        cancellation: tokio_util::sync::CancellationToken,
    ) -> EvaluatorOutcome {
        self.evaluator
            .evaluate_with_cancellation(claim, evidence, cancellation)
            .await
    }

    /// Revalidate an accepted report against the caller's current authoritative subject.
    ///
    /// Call this after evaluation and whenever the subject changes. An old PASS becomes stale
    /// before either presentation or the Delivery gate consumes it; no report is discarded.
    pub fn observe_current_subject(
        outcome: &mut EvaluatorOutcome,
        current: talos_core::evaluation::EvaluationSubject,
    ) -> Result<(), talos_core::evaluation::EvaluationError> {
        current.validate()?;
        if let EvaluatorOutcome::Report { evaluation } = outcome {
            if evaluation.state == talos_core::evaluation::EvaluationState::Stale {
                return Ok(());
            }
            evaluation.observe_subject(current)?;
        }
        Ok(())
    }

    /// Return the evaluator's read-only tool admission policy.
    #[must_use]
    pub const fn admission(&self) -> EvaluatorAdmission {
        self.evaluator.admission()
    }

    /// Apply the shared deterministic Mission gate to already-produced evaluations.
    ///
    /// This never invokes a model or mutates Work state. Missing and stale data remain blocked.
    #[must_use]
    pub fn delivery_gate(
        mission: talos_core::work::WorkIdentity,
        required_goals: &[talos_core::work::WorkIdentity],
        goal_evaluations: &[talos_core::evaluation::Evaluation],
        mission_evaluation: Option<talos_core::work::MissionEvaluation>,
    ) -> talos_core::work::MissionGateResult {
        talos_core::work::MissionGate {
            mission,
            required_goals,
            goal_evaluations,
            mission_evaluation,
        }
        .evaluate()
    }
}
pub use talos_core::ApprovalChoice;
pub use talos_core::background_job::{
    BackgroundCleanupOutcome, BackgroundJobId, BackgroundJobLauncher, BackgroundJobPermit,
    BackgroundJobRequest, BackgroundJobState, BackgroundJobTerminalSummary, BackgroundOutputChunk,
    BackgroundOutputStream, BackgroundProcessControl, BackgroundProcessEvent,
    BackgroundProcessExit, LaunchedBackgroundJob, ToolExecutionAdmission,
};
pub use talos_core::message::{
    AgentEvent, AssistantReasoning, ContentDigest, ContentPart, Message, MessageToolResult,
    ReasoningBlock, StopReason, SystemCacheMarker, SystemCacheType, ToolCall, ToolCallDiagnostic,
    ToolDispatchState, ToolJsonCategory, ToolJsonError, ToolRecoveryAction, ToolStreamFailure,
    ToolStreamFinish, Usage,
};
pub use talos_core::model::ImageInputCapability;
pub use talos_core::provider::{
    DecisionRequestLimits, EphemeralImage, LanguageModel, ProviderError, ProviderInvocationEvent,
    ProviderInvocationStream, ProviderProgress, ProviderResult, Receiver, ToolDefinition,
};
pub use talos_core::session::TurnCompletionStatus as RuntimeTurnCompletionStatus;
pub use talos_core::session::{
    AutomaticCompactFailure, AutomaticCompactSkipReason, AutomaticCompactState,
    CompactFailureReason, CompactOutcome, CompactState, SessionEvent, TurnCompletionStatus,
    TurnEventPayload,
};
pub use talos_core::submission::{
    PendingSubmissionState, StructuredSubmission, SubmissionItem, SubmissionKind,
    SubmissionReceipt, SubmissionReceiptDisposition, SubmissionRejectionReason, SubmissionSource,
};
pub use talos_core::tool::{
    AgentTool, AtomicCreateCapability, AuthorizedToolInvocation, BrowserRawArguments,
    CapabilityProbe, ComputerTask, PreparedExecutionOutput, PreparedFailureCode,
    PreparedInvocationError, PreparedNetworkToolInvocation, PreparedToolInvocation,
    ProtocolCapabilities, SharedAtomicCreateCapability, ToolAuthorizationScope, ToolBackend,
    ToolContinuation, ToolExecutionAuthorization, ToolExecutionOutput, ToolFamily, ToolNature,
    ToolNetworkAuthority, ToolNetworkAuthorizationError, ToolNetworkEndpoint, ToolNetworkManifest,
    ToolNetworkPreparationError, ToolNetworkScope, ToolPermissionFacet, ToolProtocol,
    ToolProvenance, ToolResourceKind, ToolResult, ToolResultProjection,
};
/// Permission evaluation mode selected by the embedding application.
pub use talos_permission::PermissionMode;
pub use talos_permission::{
    GrantPreview, GrantPreviewFacet, GrantScope, PermissionDecision, PermissionRule, ResourceKind,
};
pub use talos_plugin::HookRegistry as RuntimeHookRegistry;
pub use talos_sandbox::{
    SandboxCleanupReceipt, SandboxConfig, SandboxError, SandboxProvider, SandboxResult,
    create_sandbox,
};
pub use talos_session::{DurableSession, PersistencePolicy, SessionError, SessionManager};
pub use talos_skill::SkillIndex as RuntimeSkillIndex;
pub use talos_skill::{
    Skill as RuntimeSkill, SkillActivation as RuntimeSkillActivation,
    SkillLoader as RuntimeSkillLoader, SkillReadLimits as RuntimeSkillReadLimits,
};

/// Explicit built-in capability preset for embedded runtimes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuntimePreset {
    /// The same shared coding capability composition used by the CLI.
    Coding,
}

impl RuntimePreset {
    /// Selects the explicit coding capability composition.
    #[must_use]
    pub const fn coding() -> Self {
        Self::Coding
    }
}

/// Errors returned by the embeddable runtime facade.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum RuntimeError {
    /// The builder cannot create a runtime without a provider.
    #[error("runtime provider is required")]
    MissingProvider,

    /// The permission session could not invalidate outstanding approval proposals.
    #[error("permission session invalidation failed")]
    PermissionInvalidationFailed,

    /// A command could not be sent because the runtime actor is closed.
    #[error("runtime command channel is closed")]
    CommandChannelClosed,

    /// A submission was rejected because the runtime shutdown fence has closed.
    #[error("runtime is closing")]
    RuntimeClosing,

    /// Runtime construction requires an active Tokio runtime.
    #[error("runtime construction requires an active Tokio runtime")]
    AsyncRuntimeUnavailable,

    /// Startup was cancelled before publishing a runtime handle.
    #[error("runtime startup cancelled")]
    StartupCancelled,

    /// The requested installed languages could not be bound to this runtime.
    #[cfg(feature = "managed-languages")]
    #[error("installed language admission failed: {0}")]
    LanguageAdmission(#[from] managed_languages::AdmissionError),

    /// A bounded history recovery step failed before runtime publication.
    #[error("runtime history recovery failed: {0}")]
    HistoryRecovery(#[from] talos_session::history_page::HistoryPageError),

    /// The runtime actor task failed to join.
    #[error("runtime actor failed: {0}")]
    ActorJoin(#[from] tokio::task::JoinError),

    /// The underlying agent returned an error.
    #[error("agent error: {0}")]
    Agent(#[from] AgentError),

    /// The coding preset requires the optional shared-composition feature.
    #[error("RuntimePreset::coding() requires the `shared-composition` feature")]
    CodingPresetRequiresFeature,

    /// A durable session could not be read or committed.
    #[error("durable session error: {0}")]
    Session(#[from] talos_session::SessionError),

    /// The legacy shutdown wrapper observed incomplete bounded cleanup.
    #[error("runtime shutdown did not complete")]
    ShutdownIncomplete {
        /// Redacted structured report describing the incomplete stages.
        report: ShutdownReport,
    },

    /// Talos-owned shutdown finalizers could not be frozen safely.
    #[error("invalid runtime shutdown finalizer registry: {0}")]
    InvalidShutdownFinalizerRegistry(#[from] ShutdownFinalizerRegistryError),
}

/// Result alias for runtime facade operations.
pub type RuntimeResult<T> = Result<T, RuntimeError>;

/// Handles approval requests for permission-gated runtime tool calls.
///
/// Embedders can provide an implementation through
/// [`RuntimeBuilder::approval_handler`] to bridge `Ask` decisions into their
/// own UI, RPC, or policy layer. If no handler is configured, the runtime keeps
/// the safe headless default and denies approval-gated calls.
#[async_trait]
pub trait ApprovalHandler: Send + Sync {
    /// Requests a decision for a tool call whose permission policy returned
    /// [`PermissionDecision::Ask`].
    async fn request_approval(
        &self,
        tool_name: &str,
        arguments: &Value,
        summary_fields: &[String],
    ) -> ApprovalChoice;

    /// Requests approval using the exact bounded scope compiled by the
    /// permission layer. Existing handlers remain source-compatible through
    /// the projection-only default implementation for legacy scopes. An invocation-bound
    /// network scope requires overriding this method and inspecting its complete preview;
    /// the old argument-only callback cannot silently approve the new authority.
    /// Prepared native Pull command notes likewise require a scope-aware host.
    async fn request_scoped_approval(
        &self,
        tool_name: &str,
        arguments: &Value,
        summary_fields: &[String],
        preview: &GrantPreview,
    ) -> ApprovalChoice {
        if preview.network_scope().is_some()
            || preview
                .facets()
                .iter()
                .any(|facet| facet.normalized_scope == "git:pull-command")
        {
            return ApprovalChoice::Deny;
        }
        self.request_approval(tool_name, arguments, summary_fields)
            .await
    }

    /// Requests scoped approval with bounded, sanitized model decision points.
    ///
    /// Hosts can render the explanation alongside the scope. Existing handlers retain
    /// their behavior through this default; the explanation does not change authority.
    async fn request_scoped_approval_with_explanation(
        &self,
        tool_name: &str,
        arguments: &Value,
        summary_fields: &[String],
        preview: &GrantPreview,
        _explanation: &str,
    ) -> ApprovalChoice {
        self.request_scoped_approval(tool_name, arguments, summary_fields, preview)
            .await
    }

    /// Requests scoped approval with explicit outcome attribution.
    ///
    /// Legacy hosts keep their existing dispatch and scope checks, with unknown human
    /// attribution. Hosts that observe a real user action may override this method;
    /// infrastructure refusal must use [`ApprovalObservation::unavailable`].
    async fn request_scoped_approval_observed(
        &self,
        tool_name: &str,
        arguments: &Value,
        summary_fields: &[String],
        preview: &GrantPreview,
        explanation: Option<&str>,
    ) -> ApprovalObservation {
        let choice = match explanation {
            Some(explanation) => {
                self.request_scoped_approval_with_explanation(
                    tool_name,
                    arguments,
                    summary_fields,
                    preview,
                    explanation,
                )
                .await
            }
            None => {
                self.request_scoped_approval(tool_name, arguments, summary_fields, preview)
                    .await
            }
        };
        ApprovalObservation::legacy(choice)
    }

    /// Requests a one-invocation approval to continue without sandbox
    /// isolation. This is distinct from normal tool permission approval and
    /// defaults to denial; `AlwaysApprove` is never accepted for fallback.
    async fn request_sandbox_fallback(
        &self,
        _context: &SandboxFallbackContext,
    ) -> SandboxFallbackDecision {
        SandboxFallbackDecision::Deny
    }
}

struct RuntimeSandboxFallbackHandler {
    inner: Arc<dyn ApprovalHandler>,
}

struct RuntimeApprovalResolver {
    review_sink: Option<ReviewSink>,
    inner: Arc<dyn ApprovalHandler>,
}

impl RuntimeApprovalResolver {
    fn record(&self, choice: &ApprovalChoice) {
        emit_review(
            &self.review_sink,
            match choice {
                ApprovalChoice::Deny => RuntimeReviewOutcome::Denied,
                _ => RuntimeReviewOutcome::HostApproved,
            },
        );
    }
}

#[async_trait]
impl ApprovalResolver for RuntimeApprovalResolver {
    async fn resolve_observed(
        &self,
        request: PermissionApprovalRequest,
        _remaining: std::time::Duration,
        explanation: Option<&str>,
    ) -> Result<ApprovalObservation, ApprovalResolverError> {
        let result = self
            .inner
            .request_scoped_approval_observed(
                &request.tool_name,
                &request.arguments,
                &request.summary_fields,
                &request.preview,
                explanation,
            )
            .await;
        self.record(result.choice());
        Ok(result)
    }

    async fn resolve_with_explanation(
        &self,
        request: PermissionApprovalRequest,
        _remaining: std::time::Duration,
        explanation: &str,
    ) -> Result<ApprovalChoice, ApprovalResolverError> {
        let result = self
            .inner
            .request_scoped_approval_with_explanation(
                &request.tool_name,
                &request.arguments,
                &request.summary_fields,
                &request.preview,
                explanation,
            )
            .await;
        self.record(&result);
        Ok(result)
    }

    async fn resolve(
        &self,
        request: PermissionApprovalRequest,
        _remaining: std::time::Duration,
    ) -> Result<ApprovalChoice, ApprovalResolverError> {
        let result = self
            .inner
            .request_scoped_approval(
                &request.tool_name,
                &request.arguments,
                &request.summary_fields,
                &request.preview,
            )
            .await;
        self.record(&result);
        Ok(result)
    }

    fn grant_source(&self) -> GrantSource {
        GrantSource::SdkHostApproval
    }
}

struct RuntimeActorExitGuard {
    admission: RuntimeAdmissionControl,
}

impl Drop for RuntimeActorExitGuard {
    fn drop(&mut self) {
        self.admission.record_actor_stopped();
    }
}

#[async_trait]
impl SandboxFallbackHandler for RuntimeSandboxFallbackHandler {
    async fn request_fallback(&self, context: SandboxFallbackContext) -> SandboxFallbackDecision {
        self.inner.request_sandbox_fallback(&context).await
    }
}

/// Builder for an embeddable Talos runtime.
///
/// The safe default is conservative: registered tools are wrapped in a
/// permission-aware adapter, and unresolved `Ask` decisions are denied instead
/// of being executed.
pub struct RuntimeBuilder {
    image_input_capability: ImageInputCapability,
    provider: Option<Arc<dyn LanguageModel>>,
    tools: Vec<RuntimeToolRegistration>,
    command_output_storage: CommandOutputStorage,
    workspace_root: PathBuf,
    permission_rules: Vec<PermissionRule>,
    sandbox: Option<Box<dyn SandboxProvider>>,
    sandbox_fallback_policy: SandboxFallbackPolicy,
    preset: Option<RuntimePreset>,
    initial_history: Vec<Message>,
    prepared_history: Option<talos_session::DurableHistorySnapshot>,
    #[cfg(test)]
    startup_publication_gate: Option<Box<dyn FnOnce() + Send>>,
    #[cfg(test)]
    startup_capture_gate: Option<Box<dyn FnOnce() + Send>>,
    model_context_limit: u32,
    tool_failure_threshold: std::num::NonZeroU32,
    approval_handler: Option<Arc<dyn ApprovalHandler>>,
    auto_assistance: bool,
    auto_evaluator: Option<RuntimeAutoEvaluator>,
    permission_mode: PermissionMode,
    review_sink: Option<ReviewSink>,
    auto_report_sink: Option<Arc<dyn Fn(AutoDecisionReport) + Send + Sync>>,
    custom_prompt: Option<String>,
    append_prompt: Option<String>,
    hook_registry: Option<Arc<HookRegistry>>,
    skill_index: Vec<SkillIndex>,
    skill_read_skills: Vec<Skill>,
    #[cfg(feature = "notebook")]
    notebook: Option<notebook::Backend>,
    durable_session: Option<(DurableSession, PersistencePolicy)>,
    shutdown_finalizers: Vec<Arc<dyn RuntimeFinalizer>>,
    #[cfg(feature = "managed-languages")]
    shared_tools_root: Option<PathBuf>,
    #[cfg(feature = "shared-composition")]
    atomic_create_capability: Option<talos_core::tool::SharedAtomicCreateCapability>,
}

enum RuntimeToolRegistration {
    Caller(Arc<dyn AgentTool>),
    CommandOutput(Arc<dyn AgentTool>),
    Builtin(talos_core::tool::ToolContribution),
}

impl RuntimeToolRegistration {
    fn tool(&self) -> &Arc<dyn AgentTool> {
        match self {
            Self::Caller(tool) | Self::CommandOutput(tool) => tool,
            Self::Builtin(contribution) => contribution.tool(),
        }
    }
}

fn register_runtime_tools(
    tools: Vec<RuntimeToolRegistration>,
) -> RuntimeResult<(
    ToolRegistry,
    Vec<Arc<dyn talos_core::tool::ToolCleanupOwner>>,
)> {
    // The ownership ledger includes replaced instances, while trust belongs only
    // to the winning registration. Reuse registry receipt retention/deduplication.
    let mut ledger = ToolRegistry::new();
    for entry in &tools {
        ledger.register(entry.tool().clone());
    }
    let owners = ledger.cleanup_receipts();
    let mut seen = std::collections::HashSet::new();
    let mut registry = ToolRegistry::new();
    for entry in tools.into_iter().rev() {
        if !seen.insert(entry.tool().name().to_owned()) {
            continue;
        }
        match entry {
            RuntimeToolRegistration::Caller(tool) => registry.register(tool),
            RuntimeToolRegistration::CommandOutput(tool) => {
                registry.register_command_output_tool(tool)
            }
            RuntimeToolRegistration::Builtin(contribution) => registry
                .register_builtin_contributions([contribution])
                .map_err(|error| RuntimeError::Agent(AgentError::ToolError(error.to_string())))?,
        }
    }
    Ok((registry, owners))
}

impl RuntimeBuilder {
    /// Creates a builder with no provider and the current directory as the
    /// workspace root.
    #[must_use]
    pub fn new() -> Self {
        Self {
            image_input_capability: ImageInputCapability::Unknown,
            provider: None,
            tools: Vec::new(),
            command_output_storage: CommandOutputStorage::default(),
            workspace_root: PathBuf::from("."),
            permission_rules: Vec::new(),
            sandbox: None,
            sandbox_fallback_policy: SandboxFallbackPolicy::Deny,
            preset: None,
            initial_history: Vec::new(),
            prepared_history: None,
            #[cfg(test)]
            startup_publication_gate: None,
            #[cfg(test)]
            startup_capture_gate: None,
            model_context_limit: 128_000,
            tool_failure_threshold: Agent::DEFAULT_TOOL_FAILURE_THRESHOLD,
            approval_handler: None,
            auto_assistance: false,
            auto_evaluator: None,
            permission_mode: PermissionMode::Headless,
            review_sink: None,
            auto_report_sink: None,
            custom_prompt: None,
            append_prompt: None,
            hook_registry: None,
            skill_index: Vec::new(),
            skill_read_skills: Vec::new(),
            #[cfg(feature = "notebook")]
            notebook: None,
            durable_session: None,
            shutdown_finalizers: Vec::new(),
            #[cfg(feature = "managed-languages")]
            shared_tools_root: None,
            #[cfg(feature = "shared-composition")]
            atomic_create_capability: None,
        }
    }

    /// Sets the language model provider used by the runtime.
    #[must_use]
    pub fn provider(mut self, provider: Arc<dyn LanguageModel>) -> Self {
        self.provider = Some(provider);
        self
    }

    /// Sets the selected model's image-input capability. Only a confirmed
    /// supported model is offered a registered `read_image` tool. The default
    /// is unknown. Rebuild the runtime with the new capability when switching models.
    #[must_use]
    pub fn image_input_capability(mut self, capability: ImageInputCapability) -> Self {
        self.image_input_capability = capability;
        self
    }

    /// Sets the workspace root used for path-sensitive runtime behavior.
    #[must_use]
    pub fn workspace_root(mut self, root: impl Into<PathBuf>) -> Self {
        self.workspace_root = root.into();
        self
    }

    /// Registers a tool with runtime-level permission gating.
    ///
    /// Original-argument tools use their dedicated prepared authorization route. They require
    /// a provider implementing [`LanguageModel::stream_with_invocation_integrity`]; generic
    /// permission rules and [`ApprovalHandler`] do not grant browser authority. Compose an
    /// explicit browser resolver on the host tool before registration. No browser is included
    /// by default or added by a preset.
    #[must_use]
    pub fn tool(mut self, tool: Arc<dyn AgentTool>) -> Self {
        self.tools.push(RuntimeToolRegistration::Caller(tool));
        self
    }

    /// Registers a foreground shell or exec wrapper for the same authorized,
    /// turn-local paging as built-in commands. The winning registration owns
    /// the opt-in. Ordinary [`Self::tool`] replacements lose it.
    ///
    /// Supply a complete permission profile and a redacted `project_result`.
    /// Only its model text is eligible for retention. The reader must remain
    /// available as `read_command_output`. This grants no built-in trust,
    /// sandbox exemption or execution permission.
    #[must_use]
    pub fn command_output_tool(mut self, tool: Arc<dyn AgentTool>) -> Self {
        self.tools
            .push(RuntimeToolRegistration::CommandOutput(tool));
        self
    }

    /// Selects storage for retained foreground command reports in each turn.
    /// The default never writes reports to disk.
    #[must_use]
    pub fn command_output_storage(mut self, storage: CommandOutputStorage) -> Self {
        self.command_output_storage = storage;
        self
    }

    /// Adds the explicit shared Talos tool composition to this runtime.
    ///
    /// This method is available only with the `shared-composition` feature. It
    /// does not change `RuntimeBuilder::new()` and does not grant permission:
    /// every added tool still passes through the runtime permission adapter.
    /// Built-in identity is retained only for these internally constructed tools.
    /// Calls to this method and [`Self::tool`] replace earlier same-name tools;
    /// caller replacements do not inherit built-in identity.
    #[cfg(feature = "shared-composition")]
    #[must_use]
    pub fn shared_tools(mut self) -> Self {
        #[cfg(feature = "managed-languages")]
        {
            self.shared_tools_root = Some(self.workspace_root.clone());
        }
        self.tools.extend(
            composition::tool_contributions_with_capability(
                SharedToolProfile::Runtime,
                self.workspace_root.clone(),
                self.atomic_create_capability.clone(),
            )
            .into_iter()
            .map(RuntimeToolRegistration::Builtin),
        );
        self
    }

    /// Adds internally constructed Todo tools bound to one session directory and identity.
    ///
    /// These tools retain built-in identity but still require normal permission admission.
    /// Registration order follows [`Self::tool`]; caller replacements never inherit trust.
    #[must_use]
    pub fn session_todo_tools(
        mut self,
        sessions_dir: &std::path::Path,
        session_id: uuid::Uuid,
    ) -> Self {
        self.tools.extend(
            talos_session::todo_tool_contributions_for_sessions_dir(sessions_dir, session_id)
                .into_iter()
                .map(RuntimeToolRegistration::Builtin),
        );
        self
    }

    /// Supplies a held directory capability for atomic new-file creation in shared tools.
    #[cfg(feature = "shared-composition")]
    #[must_use]
    pub fn atomic_create_capability(
        mut self,
        capability: talos_core::tool::SharedAtomicCreateCapability,
    ) -> Self {
        self.atomic_create_capability = Some(capability);
        self
    }

    /// Adds an extra permission rule to the runtime permission engine.
    ///
    /// Runtime rules are evaluated before the engine's default fallback, so
    /// embedders can add narrow allow-list or deny-list rules without changing
    /// the safe default for unmatched write, execute, and network tools. Richer
    /// policy import remains a later RUNTIME-001 follow-up.
    #[must_use]
    pub fn permission_rule(mut self, rule: PermissionRule) -> Self {
        self.permission_rules.push(rule);
        self
    }

    /// Sets an optional sandbox provider for sandbox-capable tools.
    #[must_use]
    pub fn sandbox(mut self, sandbox: Box<dyn SandboxProvider>) -> Self {
        self.sandbox = Some(sandbox);
        self
    }

    /// Sets the sandbox fallback policy. The default is `Deny`.
    #[must_use]
    pub fn sandbox_fallback_policy(mut self, policy: SandboxFallbackPolicy) -> Self {
        self.sandbox_fallback_policy = policy;
        self
    }

    /// Sets the sandbox fallback policy using the SDK contract name.
    #[must_use]
    pub fn sandbox_fallback(self, policy: SandboxFallbackPolicy) -> Self {
        self.sandbox_fallback_policy(policy)
    }

    /// Selects an explicit runtime capability preset.
    #[must_use]
    pub fn preset(mut self, preset: RuntimePreset) -> Self {
        self.preset = Some(preset);
        self
    }

    /// Selects the shared coding capability composition.
    #[must_use]
    pub fn coding_preset(self) -> Self {
        self.preset(RuntimePreset::coding())
    }

    /// Seeds the runtime with existing conversation history.
    #[must_use]
    pub fn initial_history(mut self, history: Vec<Message>) -> Self {
        self.initial_history = history;
        self
    }

    /// Sets how many consecutive equivalent tool failures trigger guidance
    /// in the current result. Defaults to three. The model can continue
    /// in the same turn and receives feedback for suppressed duplicates.
    #[must_use]
    pub fn tool_failure_threshold(mut self, threshold: std::num::NonZeroU32) -> Self {
        self.tool_failure_threshold = threshold;
        self
    }

    /// Sets the model context limit used by the session compactor.
    #[must_use]
    pub fn model_context_limit(mut self, limit: u32) -> Self {
        self.model_context_limit = limit;
        self
    }

    /// Sets the approval handler for tools whose permission policy returns
    /// `Ask`.
    ///
    /// Without a handler, `Ask` decisions are denied. `AlwaysApprove` choices
    /// install first-class in-memory Session grants for this runtime build
    /// only; they are not persisted to user configuration or durable sessions.
    #[must_use]
    pub fn approval_handler(mut self, handler: Arc<dyn ApprovalHandler>) -> Self {
        self.approval_handler = Some(handler);
        self
    }

    /// Enables the existing bounded Auto permission resolver for this runtime.
    /// Auto remains advisory and fail-closed; explicit policy and human Ask gates retain authority.
    /// Requires an approval handler for manual fallback. Interactive hosts should
    /// also select [`PermissionMode::Interactive`] with [`Self::permission_mode`];
    /// enabling Auto does not change the default headless permission context.
    /// If the managed workspace lease cannot be established, the manual handler
    /// is retained and the report sink receives an `unavailable` report.
    #[must_use]
    pub fn auto_assistance(mut self, enabled: bool) -> Self {
        self.auto_assistance = enabled;
        self
    }

    /// Selects a separate model, timeout and maximum dispatch count for permission assessment.
    /// Zero dispatches routes eligible requests through manual fallback.
    /// Enabling assistance and configuring manual fallback remain explicit.
    pub fn auto_evaluator(mut self, evaluator: RuntimeAutoEvaluator) -> Result<Self, &'static str> {
        let timeout = evaluator.timeout;
        if timeout < std::time::Duration::from_millis(1) || timeout == std::time::Duration::MAX {
            return Err("Auto assessment requires a finite timeout of at least one millisecond");
        }
        self.auto_evaluator = Some(evaluator);
        Ok(self)
    }

    /// Selects the permission evaluation mode; defaults to `Headless`.
    /// Interactive hosts must also supply an approval handler. This does not
    /// grant permissions or bypass explicit human checkpoints.
    #[must_use]
    pub fn permission_mode(mut self, mode: PermissionMode) -> Self {
        self.permission_mode = mode;
        self
    }

    /// Receives correlated decisions without tool arguments or model output.
    #[must_use]
    pub fn review_sink(mut self, sink: Arc<dyn Fn(RuntimeReviewEvent) + Send + Sync>) -> Self {
        self.review_sink = Some(sink);
        self
    }

    /// Receives redacted reports from the existing Auto resolver.
    #[must_use]
    pub fn auto_report_sink(mut self, sink: Arc<dyn Fn(AutoDecisionReport) + Send + Sync>) -> Self {
        self.auto_report_sink = Some(sink);
        self
    }

    /// Replaces the Talos identity, including its default task guidance.
    /// The selected tool protocol is included even when the identity omits
    /// `{{tool_protocol_hint}}`. Tool guidance and runtime context remain.
    ///
    /// This is intended for embedders that reuse the runtime in a product with
    /// its own identity. Use [`RuntimeBuilder::append_prompt`] when the default
    /// identity should remain and only extra instructions are needed.
    #[must_use]
    pub fn custom_prompt(mut self, prompt: impl Into<String>) -> Self {
        self.custom_prompt = Some(prompt.into());
        self
    }

    /// Appends extra instructions to the system prompt.
    #[must_use]
    pub fn append_prompt(mut self, prompt: impl Into<String>) -> Self {
        self.append_prompt = Some(prompt.into());
        self
    }

    /// Opt this host into the private notebook selected by its authenticated profile.
    /// The user must separately enable the store. Only a durable binding has a session book.
    #[cfg(feature = "local-storage")]
    #[must_use]
    pub fn notebook_profile(mut self, profile: local_storage::LocalStorageProfile) -> Self {
        self.notebook = Some(notebook::Backend::Local(profile));
        self
    }

    /// Select a trusted store private to one authenticated principal. This
    /// replaces any previous notebook selection. No local database is opened
    /// on failure or disable. Runtime derives the session namespace, checks
    /// evidence and enforces permission admission for every implementation.
    /// Use [notebook::session_manager] with the same store for durable sessions.
    /// The host supplies owner controls, backend-specific authorization and
    /// bounded I/O. This method does not grant consent.
    #[cfg(feature = "notebook")]
    #[must_use]
    pub fn notebook_store(mut self, store: Arc<dyn notebook::NotebookStore>) -> Self {
        self.notebook = Some(notebook::Backend::Host(store));
        self
    }

    /// Binds this runtime to a host-selected durable Talos session.
    ///
    /// The session's model history is restored during [`Self::build`]. Every
    /// successful turn is atomically persisted by Talos before its success
    /// completion event is emitted; failed, cancelled, and denied turns are
    /// not persisted. Calling this is optional and does not alter the existing
    /// in-memory runtime behavior when omitted.
    #[must_use]
    pub fn durable_session(mut self, session: DurableSession) -> Self {
        self.durable_session = Some((session, PersistencePolicy::default()));
        self
    }

    /// Explicitly bind a host-selected durable session from a custom local profile.
    ///
    /// This optional host-selection path delegates to the existing
    /// `SessionManager::with_dir` constructor and durable binding, without
    /// changing `RuntimeBuilder::new()`, `Self::durable_session`, or any product
    /// host. The call may create the selected Session binding and transcript,
    /// but does not open optional Memory, Exploration, or Todo databases.
    ///
    /// A custom profile intentionally does **not** perform the default
    /// `SessionManager::new()` startup index/orphan reconciliation. Hosts that
    /// need default startup behavior must keep their existing default manager
    /// selection. Invalid external identities retain the Session domain error.
    #[cfg(feature = "local-storage")]
    pub fn durable_session_from_custom_local_profile(
        self,
        profile: &crate::local_storage::LocalStorageProfile,
        external_id: &str,
    ) -> Result<Self, talos_session::SessionError> {
        let selected = profile
            .custom_session_manager()
            .create_or_open_session(external_id)?;
        Ok(self.durable_session(selected))
    }

    /// Sets the filtering policy for a durable session binding.
    #[must_use]
    pub fn durable_session_with_policy(
        mut self,
        session: DurableSession,
        policy: PersistencePolicy,
    ) -> Self {
        self.durable_session = Some((session, policy));
        self
    }

    /// Injects a pre-populated [`HookRegistry`] into the runtime.
    ///
    /// This allows embedders to register reviewed hooks (e.g., from a curated
    /// hook catalog) before the runtime starts, following the same builder
    /// pattern as [`RuntimeBuilder::approval_handler`].
    ///
    /// If not called, the runtime uses an empty `HookRegistry`.
    #[must_use]
    pub fn hook_registry(mut self, registry: Arc<HookRegistry>) -> Self {
        self.hook_registry = Some(registry);
        self
    }

    /// Sets the skill index for the runtime's system prompt.
    ///
    /// Embedders that discover skills via [`talos_skill::SkillLoader`] (e.g.,
    /// from a local or remote skill store) can inject the Level 0 index here,
    /// following the same pattern as the CLI's `skill_runtime.rs`.
    ///
    /// This injects **Level 0 only**: each skill's name and description. The
    /// model does not see `SKILL.md` bodies or reference files. To deliver them,
    /// either activate a skill with [`RuntimeHandle::set_skill_context`] (render
    /// content with [`RuntimeSkillActivation`]) or opt into the model-initiated
    /// reader with [`RuntimeBuilder::skill_read_tool`].
    ///
    /// If not called, the runtime has no skills in its system prompt.
    #[must_use]
    pub fn skill_index(mut self, skills: Vec<SkillIndex>) -> Self {
        self.skill_index = skills;
        self
    }

    /// Opts into the built-in read-only `skill_read` tool for these skills.
    ///
    /// The model may call `skill_read` with a bound `skill` name to receive its
    /// full `SKILL.md` body and file list, or with a skill-relative `reference`
    /// to receive a reference file. Reads are confined to each skill directory
    /// (no absolute paths, `..` or symbolic links escaping it), limited to UTF-8
    /// regular files of at most 2 MiB, and returned in 48 KiB chunks with an
    /// `offset` continuation. Results are ordinary tool results: they enter
    /// conversation history and durable sessions like other tool output and do
    /// not change the system prompt. The tool uses the normal permission
    /// pipeline as a `Read` tool.
    ///
    /// Not registered when `skills` is empty or when a caller tool named
    /// `skill_read` was registered with [`RuntimeBuilder::tool`]. Usually paired
    /// with [`RuntimeBuilder::skill_index`] so the model knows which skills exist.
    #[must_use]
    pub fn skill_read_tool(mut self, skills: Vec<RuntimeSkill>) -> Self {
        self.skill_read_skills = skills;
        self
    }

    #[cfg(test)]
    fn runtime_finalizer(mut self, finalizer: Arc<dyn RuntimeFinalizer>) -> Self {
        self.shutdown_finalizers.push(finalizer);
        self
    }

    /// Build with bounded-page durable history preparation on blocking workers.
    /// Dropping the future requests cancellation. Use [`Self::build_cancellable`]
    /// when the host needs to request cancellation without dropping the future.
    pub async fn build_async(self) -> RuntimeResult<RuntimeHandle> {
        self.build_cancellable(tokio_util::sync::CancellationToken::new())
            .await
    }

    /// Prepare durable history one bounded page at a time off the async executor,
    /// then build the runtime. Dropping this future cancels pending preparation;
    /// a kernel read already in progress can outlive the future until it returns.
    /// Each page has a two-second cooperative deadline. No Actor or provider call
    /// is created on preparation failure. Other construction work, including
    /// history cloning and fork-intent recovery, still uses synchronous `build`.
    /// Cancellation is checked again immediately before Actor creation; later
    /// cancellation can race successful publication. Durable preparation fails
    /// closed on platforms without enabled source-version authorization.
    pub async fn build_cancellable(
        mut self,
        cancellation: tokio_util::sync::CancellationToken,
    ) -> RuntimeResult<RuntimeHandle> {
        tokio::runtime::Handle::try_current().map_err(|_| RuntimeError::AsyncRuntimeUnavailable)?;
        if self.provider.is_none() {
            return Err(RuntimeError::MissingProvider);
        }
        let cancellation = cancellation.child_token();
        let _cancel_on_drop = cancellation.clone().drop_guard();
        if cancellation.is_cancelled() {
            return Err(RuntimeError::StartupCancelled);
        }
        self.prepare_history(&cancellation).await?;
        self.build_inner(Some(cancellation))
    }

    async fn prepare_history(
        &mut self,
        cancellation: &tokio_util::sync::CancellationToken,
    ) -> RuntimeResult<()> {
        if let Some((session, _)) = &self.durable_session {
            let session = session.clone();
            #[cfg(test)]
            let capture_gate = self.startup_capture_gate.take();
            let mut scan = tokio::select! {
                biased;
                _ = cancellation.cancelled() => return Err(RuntimeError::StartupCancelled),
                result = tokio::task::spawn_blocking(move || {
                    #[cfg(test)]
                    if let Some(gate) = capture_gate { gate(); }
                    session.begin_history_scan()
                }) => result??,
            };
            loop {
                if cancellation.is_cancelled() {
                    return Err(RuntimeError::StartupCancelled);
                }
                let stopped = cancellation.clone();
                let worker = tokio::task::spawn_blocking(move || {
                    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
                    let result = scan.step(deadline, || stopped.is_cancelled());
                    (scan, result)
                });
                let (returned, result) = tokio::select! {
                    biased;
                    _ = cancellation.cancelled() => return Err(RuntimeError::StartupCancelled),
                    result = worker => result?,
                };
                scan = returned;
                if cancellation.is_cancelled() {
                    return Err(RuntimeError::StartupCancelled);
                }
                if result? {
                    break;
                }
                tokio::task::yield_now().await;
            }
            self.prepared_history = Some(tokio::select! {
                biased;
                _ = cancellation.cancelled() => return Err(RuntimeError::StartupCancelled),
                result = tokio::task::spawn_blocking(move || scan.finish()) => result??,
            });
        }
        if cancellation.is_cancelled() {
            return Err(RuntimeError::StartupCancelled);
        }
        Ok(())
    }

    /// Builds and starts the runtime actor.
    ///
    /// The returned primary handle owns submission and event access. Dropping
    /// it initiates the non-blocking default shutdown plan; use
    /// [`RuntimeHandle::shutdown`] or [`RuntimeHandle::shutdown_with`] when the
    /// host must observe terminal cleanup.
    pub fn build(self) -> RuntimeResult<RuntimeHandle> {
        self.build_inner(None)
    }

    fn build_inner(
        mut self,
        startup_cancellation: Option<tokio_util::sync::CancellationToken>,
    ) -> RuntimeResult<RuntimeHandle> {
        if self.provider.is_none() {
            return Err(RuntimeError::MissingProvider);
        }
        let registry = self.prepare_registry()?;
        self.start(
            startup_cancellation,
            registry,
            #[cfg(feature = "managed-languages")]
            None,
        )
    }

    fn prepare_registry(&mut self) -> RuntimeResult<ToolRegistry> {
        let mut tools = std::mem::take(&mut self.tools);
        let mut builtin_contributions = Vec::new();
        if matches!(self.preset, Some(RuntimePreset::Coding)) {
            #[cfg(feature = "shared-composition")]
            {
                // Explicit caller tools are authoritative. A preset must not
                // replace an embedder's hardened implementation by name.
                let caller_tool_names = tools
                    .iter()
                    .map(|entry| entry.tool().name().to_owned())
                    .collect::<HashSet<_>>();
                builtin_contributions.extend(
                    composition::runtime_tool_contributions(self.workspace_root.clone())
                        .into_iter()
                        .filter(|contribution| !caller_tool_names.contains(contribution.name())),
                );
            }
            #[cfg(not(feature = "shared-composition"))]
            return Err(RuntimeError::CodingPresetRequiresFeature);
        }
        if !self.skill_read_skills.is_empty()
            && !tools
                .iter()
                .any(|entry| entry.tool().name() == skill_read::SKILL_READ_TOOL_NAME)
        {
            builtin_contributions.push(talos_core::tool::ToolContribution::new(
                talos_core::tool::ToolContributionSource::new("talos-runtime:skill"),
                Arc::new(skill_read::SkillReadTool::new(
                    std::mem::take(&mut self.skill_read_skills),
                    talos_skill::SkillReadLimits::default(),
                )),
            ));
        }
        tools.extend(
            builtin_contributions
                .into_iter()
                .map(RuntimeToolRegistration::Builtin),
        );
        let (registry, owners) = register_runtime_tools(tools)?;
        #[cfg(feature = "notebook")]
        let registry = {
            let mut registry = registry;
            if let Some(backend) = &self.notebook {
                backend
                    .register(
                        &mut registry,
                        self.durable_session.as_ref().map(|(s, _)| s),
                        &self.workspace_root,
                    )
                    .map_err(|e| RuntimeError::Agent(AgentError::ToolError(e)))?;
            }
            registry
        };
        if !owners.is_empty() {
            self.shutdown_finalizers
                .push(Arc::new(ToolCleanupRuntimeFinalizer {
                    owners,
                    seal_failed: std::sync::atomic::AtomicBool::new(false),
                }));
        }

        Ok(registry)
    }

    fn start(
        mut self,
        startup_cancellation: Option<tokio_util::sync::CancellationToken>,
        registry: ToolRegistry,
        #[cfg(feature = "managed-languages")] languages: Option<Arc<managed_languages::Session>>,
    ) -> RuntimeResult<RuntimeHandle> {
        let provider = self.provider.ok_or(RuntimeError::MissingProvider)?;
        let agent_engine = Arc::new(build_permission_engine(
            self.workspace_root.clone(),
            &self.permission_rules,
        ));
        let approval_handler = self.approval_handler.clone();
        let fallback_handler = self.approval_handler.as_ref().map(|handler| {
            Arc::new(RuntimeSandboxFallbackHandler {
                inner: handler.clone(),
            }) as Arc<dyn SandboxFallbackHandler>
        });
        let install_auto = self.auto_evaluator.is_some() || self.auto_assistance;
        let (auto_assessor, assessment_timeout) = match self.auto_evaluator {
            Some(config) => (
                ProviderAutoPermissionAssessor::new(config.model)
                    .with_assessment_budget(config.max_assessments)
                    .with_allowed_risks(config.allowed_risks),
                config.timeout,
            ),
            None => (
                ProviderAutoPermissionAssessor::new(provider.clone()),
                std::time::Duration::MAX,
            ),
        };
        if let Some(receipt) = self
            .sandbox
            .as_ref()
            .and_then(|sandbox| sandbox.cleanup_receipt())
        {
            self.shutdown_finalizers
                .push(Arc::new(SandboxRuntimeFinalizer { receipt }));
        }
        let mut agent = if let Some(hooks) = self.hook_registry {
            Agent::with_security_and_hooks_and_sandbox_fallback(
                provider,
                registry,
                None,
                self.sandbox,
                self.workspace_root.clone(),
                hooks,
                self.sandbox_fallback_policy,
                fallback_handler,
            )
        } else {
            Agent::with_security_and_sandbox_fallback(
                provider,
                registry,
                None,
                self.sandbox,
                self.workspace_root.clone(),
                self.sandbox_fallback_policy,
                fallback_handler,
            )
        }
        .with_command_output_storage(self.command_output_storage)
        .with_tool_failure_threshold(self.tool_failure_threshold)
        .with_image_input_supported(self.image_input_capability.allows_attachment());
        agent
            .enable_model_checkpoint_tools()
            .map_err(|error| RuntimeError::Agent(AgentError::ToolError(error.to_string())))?;
        let permission_state = Arc::new(PermissionSessionState::new((*agent_engine).clone()));
        let fallback_resolver = approval_handler.clone().map(|handler| {
            Arc::new(RuntimeApprovalResolver {
                inner: handler,
                review_sink: self.review_sink.clone(),
            }) as Arc<dyn ApprovalResolver>
        });
        let mut session_auto = None;
        let resolver = if install_auto {
            fallback_resolver.clone().map(|fallback| {
                let lease = match ManagedWorkspaceLease::for_permission_session(
                    self.workspace_root.clone(),
                    permission_state.clone(),
                ) {
                    Ok(lease) => lease,
                    Err(_) => {
                        if let Some(sink) = &self.auto_report_sink {
                            sink(AutoDecisionReport {
                                outcome: "unavailable".into(),
                                reason: "workspace_lease_unavailable_manual_approval_retained"
                                    .into(),
                                evaluator: "model_not_consulted".into(),
                                request_digest: String::new(),
                            });
                        }
                        return fallback;
                    }
                };
                let control = AutoPermissionControl::new(self.auto_assistance);
                session_auto = Some(control.clone());
                let resolver = AutoPermissionResolver::new(
                    Arc::new(auto_assessor),
                    fallback,
                    lease,
                    assessment_timeout,
                    control,
                );
                let legacy = self.auto_report_sink.clone();
                let events = self.review_sink.clone();
                let resolver = if legacy.is_some() || events.is_some() {
                    resolver.with_report_sink(Arc::new(move |report| {
                        match report.outcome.as_str() {
                            "allow_once" => {
                                emit_review(&events, RuntimeReviewOutcome::AutoApproveOnce)
                            }
                            "human_required" => {
                                emit_review(&events, RuntimeReviewOutcome::FallbackToHost)
                            }
                            _ => {}
                        }
                        if let Some(sink) = &legacy {
                            sink(report);
                        }
                    }))
                } else {
                    resolver
                };
                Arc::new(resolver) as Arc<dyn ApprovalResolver>
            })
        } else {
            fallback_resolver
        };
        agent = agent.with_permission_pipeline(
            permission_state.clone(),
            PermissionContext::new(
                self.permission_mode,
                if resolver.is_some() {
                    InteractionCapability::Available
                } else {
                    InteractionCapability::Unavailable
                },
            ),
            resolver,
        );
        if let Some(prompt) = self.custom_prompt {
            agent.set_custom_prompt(prompt);
        }
        if let Some(prompt) = self.append_prompt {
            agent.set_append_prompt(prompt);
        }
        if !self.skill_index.is_empty() {
            agent.set_skill_index(self.skill_index);
        }
        #[cfg(any(unix, windows))]
        if let Some((session, _)) = &self.durable_session {
            let budget =
                talos_session::sqlite::RecoveryWorkBudget::new(std::time::Duration::from_secs(2));
            let mut cursor = None;
            loop {
                match session.recover_fork_intents(&budget, cursor.as_deref()) {
                    Ok((scanned, retired, failed, next)) => {
                        if failed != 0 {
                            tracing::warn!(
                                scanned,
                                retired,
                                failed,
                                "fork recovery retained unresolved intents"
                            );
                        }
                        cursor = next;
                        if cursor.is_none() {
                            break;
                        }
                    }
                    Err(_) => {
                        tracing::warn!("fork startup recovery stopped; intents retained for retry");
                        break;
                    }
                }
            }
        }
        let recovered_entries = match self.prepared_history.take() {
            Some(snapshot) => Some(snapshot),
            None => self
                .durable_session
                .as_ref()
                .map(|(session, _)| session.read_history_snapshot())
                .transpose()?,
        };
        let initial_history = if let Some(entries) = &recovered_entries {
            entries
                .entries()
                .iter()
                .map(|(_, message)| message.clone())
                .collect()
        } else {
            self.initial_history
        };
        let config = SessionConfig {
            runtime_policy: RuntimePolicy::headless_deny(),
            workspace_root: self.workspace_root,
            initial_history,
            model_context_limit: self.model_context_limit,
        };
        let (handle, mut actor) = AppServerSession::new(agent, config);
        self.shutdown_finalizers
            .push(Arc::new(BackgroundJobsRuntimeFinalizer {
                handle: actor.background_job_finalizer(),
            }));
        let finalizers = RuntimeFinalizerRegistry::freeze(self.shutdown_finalizers)?;
        let admission = talos_agent::session::RuntimeAdmissionControl::new();
        actor.set_runtime_admission(admission.clone());
        if let Some((session, policy)) = self.durable_session {
            actor.set_durable_persistence(session, policy);
        }
        let runtime = tokio::runtime::Handle::try_current()
            .map_err(|_| RuntimeError::AsyncRuntimeUnavailable)?;
        let actor_exit_guard = RuntimeActorExitGuard {
            admission: admission.clone(),
        };
        let session_generation = actor.generation();
        #[cfg(test)]
        if let Some(gate) = self.startup_publication_gate.take() {
            gate();
        }
        // Publication boundary: cancellation observed here wins over creating
        // the Actor. Cancellation after this boundary can race successful build.
        if startup_cancellation
            .as_ref()
            .is_some_and(|token| token.is_cancelled())
        {
            return Err(RuntimeError::StartupCancelled);
        }
        #[cfg(feature = "managed-languages")]
        let language_guard = languages.clone().map(managed_languages::ActorGuard);
        let actor_task = runtime.spawn(async move {
            #[cfg(feature = "managed-languages")]
            let _language_guard = language_guard;
            let _actor_exit_guard = actor_exit_guard;
            if let Some(entries) = recovered_entries {
                let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(2);
                let bound = tokio::time::timeout_at(
                    deadline,
                    actor.set_recovered_history_sources_until(entries, deadline),
                )
                .await;
                if !matches!(bound, Ok(true)) {
                    tracing::warn!(
                        "runtime recovered source binding unavailable within startup budget"
                    );
                }
            }
            actor.run_for_shutdown().await
        });
        let coordinator = ShutdownCoordinator::new(
            admission,
            handle.sq_tx.clone(),
            actor_task,
            runtime,
            finalizers,
            Some((session_auto, permission_state)),
        );

        Ok(RuntimeHandle {
            #[cfg(feature = "managed-languages")]
            languages,
            session_generation,
            command_tx: handle.sq_tx,
            event_rx: handle.eq_rx,
            coordinator,
            primary_drop_armed: true,
        })
    }
}

impl Default for RuntimeBuilder {
    fn default() -> Self {
        Self::new()
    }
}

/// Handle for interacting with a running embedded Talos runtime.
pub struct RuntimeHandle {
    #[cfg(feature = "managed-languages")]
    languages: Option<Arc<managed_languages::Session>>,
    session_generation: u64,
    command_tx: mpsc::Sender<SessionOp>,
    event_rx: mpsc::UnboundedReceiver<SessionEvent>,
    coordinator: Arc<ShutdownCoordinator>,
    primary_drop_armed: bool,
}

/// Availability and current mode of this session's configured Auto reviewer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuntimeAutoStatus {
    /// A reviewer could not be installed or was not requested.
    Unavailable,
    /// The host has disabled model assessment.
    Disabled,
    /// Eligible requests may use the configured reviewer.
    Enabled,
}

impl RuntimeHandle {
    /// Reports the effective Auto mode, including failure to acquire a workspace lease.
    pub fn auto_status(&self) -> RuntimeAutoStatus {
        self.coordinator.auto_status()
    }

    /// Changes session Auto mode, invalidating outstanding permission proposals and
    /// unstarted admissions before returning. Installed session grants are retained.
    pub fn set_auto_enabled(&mut self, enabled: bool) -> RuntimeResult<RuntimeAutoStatus> {
        self.coordinator.set_auto_enabled(enabled)
    }

    /// Close admission and revoke grants and pending decisions before switching accounts. Rebuild the
    /// Runtime with the new account's provider and assessment configuration.
    pub fn revoke_account(&mut self) -> RuntimeResult<()> {
        self.coordinator.initiate_default();
        self.coordinator.revoke_account()
    }

    /// Fork the committed durable tip while the Actor is idle, returning the
    /// child UUID. The active runtime remains bound to its original session.
    /// Busy sessions and existing destination identities are rejected.
    /// Dropping this future requests cooperative cancellation before publication;
    /// cancellation racing publication may leave a completed child.
    pub async fn fork_durable(&self, external_id: impl Into<String>) -> RuntimeResult<String> {
        let (receipt_tx, mut receipt_rx) = mpsc::unbounded_channel();
        self.send_admitted(SessionOp::ForkDurable {
            external_id: external_id.into(),
            receipt_tx: Some(receipt_tx),
        })
        .await?;
        receipt_rx
            .recv()
            .await
            .ok_or(RuntimeError::CommandChannelClosed)?
            .map_err(|message| {
                RuntimeError::Session(talos_session::SessionError::DurableTurn(message))
            })
    }

    /// Queue manual whole-request compaction without adding a transcript turn.
    ///
    /// IDs must increase within this runtime. Retained duplicate IDs return the
    /// previous receipt through `SessionEvent::CompactStatus`; `Ok` means queued,
    /// not applied. One pending operation is allowed. Interrupt/shutdown cancel
    /// pending work; raw history remains authoritative on every outcome.
    pub async fn compact(&self, operation_id: u64) -> RuntimeResult<()> {
        self.send_admitted(SessionOp::Compact {
            session_generation: self.session_generation,
            operation_id,
        })
        .await
    }

    /// Cancel only a previously submitted compaction ID in this runtime.
    pub async fn cancel_compact(&self, operation_id: u64) -> RuntimeResult<()> {
        self.send_admitted(SessionOp::CancelCompact {
            session_generation: self.session_generation,
            operation_id,
        })
        .await
    }

    /// Generation to bind to new structured submissions.
    pub fn session_generation(&self) -> u64 {
        self.session_generation
    }

    /// Submits an immutable batch and waits for the admission receipt.
    pub async fn submit_structured_tracked(
        &self,
        submission: StructuredSubmission,
    ) -> RuntimeResult<SubmissionReceipt> {
        let (tx, mut rx) = mpsc::unbounded_channel();
        self.send_admitted(SessionOp::SubmitStructuredTracked {
            submission,
            receipt_tx: Some(tx),
        })
        .await?;
        rx.recv().await.ok_or(RuntimeError::CommandChannelClosed)
    }

    /// Queries durable custody without admitting a batch.
    pub async fn reconcile_structured_tracked(
        &self,
        submission: StructuredSubmission,
    ) -> RuntimeResult<SubmissionReceipt> {
        let (tx, mut rx) = mpsc::unbounded_channel();
        self.send_admitted(SessionOp::ReconcileStructuredTracked {
            submission,
            receipt_tx: Some(tx),
        })
        .await?;
        rx.recv().await.ok_or(RuntimeError::CommandChannelClosed)
    }

    /// Submits a user message as a new turn.
    pub async fn submit(&self, message: impl Into<String>) -> RuntimeResult<()> {
        self.send_admitted(SessionOp::SubmitStructured {
            submission: StructuredSubmission::user_turn(
                self.session_generation,
                message.into(),
                Vec::new(),
            ),
        })
        .await
    }

    /// Activates skill content for subsequent provider requests.
    ///
    /// `content` is rendered in the system prompt under `# Activated Skill:
    /// <name>`; use [`RuntimeSkillActivation`] to build the same bounded
    /// body/reference text as the CLI `/skills activate`. One skill context is
    /// active at a time; setting replaces the previous one.
    ///
    /// Commands are processed in order, so calling this before
    /// [`Self::submit`] applies to that turn. `Ok` means the change was queued.
    /// If a turn is active or submissions are pending, the session rejects the
    /// change and emits [`SessionEvent::Error`] ("cannot change active skill
    /// while a turn is active"); retry after the turn completes. The context is
    /// not stored in durable sessions and must be set again after a rebuild.
    /// Changing it changes the cacheable system-prompt prefix.
    pub async fn set_skill_context(
        &self,
        name: impl Into<String>,
        content: impl Into<String>,
    ) -> RuntimeResult<()> {
        self.send_admitted(SessionOp::SetSkillContext {
            name: Some(name.into()),
            content: Some(content.into()),
        })
        .await
    }

    /// Clears the activated skill context; same ordering and turn rules as
    /// [`Self::set_skill_context`].
    pub async fn clear_skill_context(&self) -> RuntimeResult<()> {
        self.send_admitted(SessionOp::SetSkillContext {
            name: None,
            content: None,
        })
        .await
    }

    async fn send_admitted(&self, op: SessionOp) -> RuntimeResult<()> {
        if !self.coordinator.is_admission_open() {
            return Err(RuntimeError::RuntimeClosing);
        }
        let permit = self.command_tx.reserve().await.map_err(|_| {
            if self.coordinator.is_admission_open() {
                RuntimeError::CommandChannelClosed
            } else {
                RuntimeError::RuntimeClosing
            }
        })?;
        self.coordinator
            .commit_reserved(permit, op)
            .map_err(|_| RuntimeError::RuntimeClosing)
    }

    /// Requests a provider request preview without making a provider call.
    pub async fn preview_request(&self, message: impl Into<String>) -> RuntimeResult<()> {
        if !self.coordinator.is_admission_open() {
            return Err(RuntimeError::RuntimeClosing);
        }
        let permit = self.command_tx.reserve().await.map_err(|_| {
            if self.coordinator.is_admission_open() {
                RuntimeError::CommandChannelClosed
            } else {
                RuntimeError::RuntimeClosing
            }
        })?;
        self.coordinator
            .commit_reserved(
                permit,
                SessionOp::PreviewRequest {
                    message: message.into(),
                },
            )
            .map_err(|_| RuntimeError::RuntimeClosing)
    }

    /// Interrupts the active turn, if any.
    pub async fn interrupt(&self) -> RuntimeResult<()> {
        // Startup can await provider-backed history compaction before the actor
        // polls commands again. Cancel its committed token directly and do not
        // leave a duplicate interrupt queued for a later turn.
        if self.coordinator.try_interrupt_active() {
            return Ok(());
        }
        self.command_tx
            .send(SessionOp::Interrupt)
            .await
            .map_err(|_| RuntimeError::CommandChannelClosed)
    }

    /// Receives the next runtime event.
    pub async fn next_event(&mut self) -> Option<SessionEvent> {
        self.event_rx.recv().await
    }

    /// Returns a cloneable controller that can only initiate or join shutdown.
    #[must_use]
    pub fn shutdown_controller(&self) -> RuntimeShutdownHandle {
        RuntimeShutdownHandle {
            coordinator: self.coordinator.clone(),
        }
    }

    /// Starts or joins structured bounded shutdown without consuming the handle.
    /// A complete report confirms release of any durable Session lease. A competing
    /// owner may acquire it immediately. An unverified release makes the report incomplete.
    pub async fn shutdown_with(&self, options: ShutdownOptions) -> RuntimeResult<ShutdownReport> {
        self.coordinator.shutdown(options).await
    }

    /// Shuts down the runtime actor and waits for it to finish.
    /// Returns [`RuntimeError::ShutdownIncomplete`] if cleanup cannot be
    /// confirmed, including durable Session lease release or Computer withdrawal.
    pub async fn shutdown(mut self) -> RuntimeResult<()> {
        self.primary_drop_armed = false;
        let report = self
            .coordinator
            .shutdown(ShutdownOptions::legacy_default())
            .await?;
        if let Some(error) = self.coordinator.take_actor_join_error() {
            return Err(RuntimeError::ActorJoin(error));
        }
        if report.is_complete() {
            Ok(())
        } else {
            Err(RuntimeError::ShutdownIncomplete { report })
        }
    }
}

impl Drop for RuntimeHandle {
    fn drop(&mut self) {
        if self.primary_drop_armed {
            self.primary_drop_armed = false;
            self.coordinator.initiate_default();
        }
    }
}

fn build_permission_engine(root: PathBuf, rules: &[PermissionRule]) -> PermissionEngine {
    let mut engine = PermissionEngine::from_rules(rules.to_vec());
    engine.set_workspace_root(root);
    engine
}

#[cfg(test)]
struct RuntimePermissionAwareTool {
    inner: Arc<dyn AgentTool>,
    permission_state: Arc<PermissionSessionState>,
    approval_handler: Option<Arc<dyn ApprovalHandler>>,
}

#[cfg(test)]
impl RuntimePermissionAwareTool {
    async fn authorize(
        &self,
        input: &Value,
        profile: &[ToolPermissionFacet],
    ) -> Result<Vec<ToolExecutionAuthorization>, ToolResult> {
        let interaction = if self.approval_handler.is_some() {
            InteractionCapability::Available
        } else {
            InteractionCapability::Unavailable
        };
        let context = PermissionContext::new(PermissionMode::Headless, interaction);
        let provenance = self.inner.provenance();
        let request = PermissionRequest::new(self.inner.name(), provenance, profile, input);
        let evaluation = self
            .permission_state
            .evaluate(&request, &context)
            .map_err(permission_error)?;

        let pending = match evaluation.decision() {
            PermissionDecision::Allow => self
                .permission_state
                .prepare_authorized(&request, &context)
                .map_err(permission_error)?
                .ok_or_else(|| permission_denied("request is not authorized"))?,
            PermissionDecision::Deny(reason) => {
                return Err(permission_denied(&reason));
            }
            PermissionDecision::Ask => {
                let Some(handler) = &self.approval_handler else {
                    return Err(permission_denied(
                        "approval required but no runtime approval handler is configured",
                    ));
                };
                let once = self
                    .permission_state
                    .propose(&request, &context, GrantScope::Once)
                    .map_err(permission_error)?;
                let session = self
                    .permission_state
                    .propose(&request, &context, GrantScope::Session)
                    .map_err(permission_error)?;
                let summary_fields = self
                    .inner
                    .summary_fields()
                    .iter()
                    .map(|field| (*field).to_string())
                    .collect::<Vec<_>>();
                match handler
                    .request_scoped_approval(
                        self.inner.name(),
                        &self.inner.project_input(input),
                        &summary_fields,
                        session.preview(),
                    )
                    .await
                {
                    ApprovalChoice::ApproveOnce => self
                        .permission_state
                        .approve_once(once, &request, &context)
                        .map_err(permission_error)?,
                    ApprovalChoice::AlwaysApprove => self
                        .permission_state
                        .approve_session(session, &request, &context, GrantSource::SdkHostApproval)
                        .map_err(permission_error)?,
                    ApprovalChoice::Deny => return Err(permission_denied("User denied")),
                }
            }
        };

        self.permission_state
            .admit(pending, &request, &context)
            .map_err(permission_error)
    }
}

#[cfg(test)]
fn permission_error(error: impl std::fmt::Display) -> ToolResult {
    permission_denied(&error.to_string())
}

#[cfg(test)]
fn permission_denied(reason: &str) -> ToolResult {
    ToolResult::error(format!("Permission denied: {reason}"))
}

#[async_trait]
#[cfg(test)]
impl AgentTool for RuntimePermissionAwareTool {
    fn execution_working_directory(&self) -> Option<std::path::PathBuf> {
        self.inner.execution_working_directory()
    }

    fn invocation_execution_directories(
        &self,
        input: &serde_json::Value,
    ) -> Option<Vec<std::path::PathBuf>> {
        self.inner.invocation_execution_directories(input)
    }

    fn invocation_review_configuration(&self) -> Option<serde_json::Value> {
        self.inner.invocation_review_configuration()
    }

    fn name(&self) -> &str {
        self.inner.name()
    }

    fn description(&self) -> &str {
        self.inner.description()
    }

    fn parameters(&self) -> Value {
        self.inner.parameters()
    }

    async fn execute(&self, input: Value) -> ToolResult {
        let profile = self.inner.permission_profile(&input);
        let authorizations = match self.authorize(&input, &profile).await {
            Ok(authorizations) => authorizations,
            Err(error) => return error,
        };
        self.inner.execute_authorized(input, &authorizations).await
    }

    async fn execute_with_output(&self, input: Value) -> ToolExecutionOutput {
        let profile = self.inner.permission_profile(&input);
        let authorizations = match self.authorize(&input, &profile).await {
            Ok(authorizations) => authorizations,
            Err(error) => return ToolExecutionOutput::from_result(error),
        };
        self.inner
            .execute_authorized_with_output(input, &authorizations)
            .await
    }

    fn is_read_only(&self) -> bool {
        self.inner.is_read_only()
    }

    fn nature(&self) -> talos_core::tool::ToolNature {
        self.inner.nature()
    }

    fn family(&self) -> talos_core::tool::ToolFamily {
        self.inner.family()
    }

    fn is_always_on(&self) -> bool {
        self.inner.is_always_on()
    }

    fn permission_profile(&self, input: &Value) -> Vec<talos_core::tool::ToolPermissionFacet> {
        self.inner.permission_profile(input)
    }

    fn summary_fields(&self) -> &'static [&'static str] {
        self.inner.summary_fields()
    }

    fn project_input(&self, input: &Value) -> Value {
        self.inner.project_input(input)
    }

    fn project_result(&self, result: &ToolResult) -> talos_core::tool::ToolResultProjection {
        self.inner.project_result(result)
    }

    fn recovery_projection(&self, result: &ToolResult) -> Option<String> {
        self.inner.recovery_projection(result)
    }

    fn produces_todo_presentation(&self) -> bool {
        self.inner.produces_todo_presentation()
    }

    fn provenance(&self) -> talos_core::tool::ToolProvenance {
        self.inner.provenance()
    }
}

/// Collects events until the current turn completes.
///
/// This helper is intended for embedders that want a simple per-turn API on top
/// of the streaming event channel.
pub async fn collect_until_turn_completed(
    runtime: &mut RuntimeHandle,
) -> Option<TurnCompletionStatus> {
    while let Some(event) = runtime.next_event().await {
        if let SessionEvent::TurnEvent {
            payload: talos_core::session::TurnEventPayload::Completed { status },
            ..
        } = event
        {
            return Some(status);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    mod builtin_registration;
    #[cfg(feature = "shared-composition")]
    mod http_redirect;
    mod network_invocation;
    mod session_todo;
    mod single_turn_compaction;
    mod skill_disclosure;
    use std::sync::Mutex as StdMutex;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::time::Duration;

    use talos_core::message::Message;
    use talos_core::provider::ProviderResult;
    use talos_core::tool::{ToolNature, ToolPermissionFacet, ToolResourceKind};
    use talos_permission::PermissionDecision;
    use talos_provider::mock::MockProvider;
    use talos_session::SessionManager;
    use talos_tools::{ReadTool, snapshot_aware_file_tools};
    use tokio::sync::Notify;

    use super::*;

    #[cfg(feature = "local-storage")]
    #[test]
    fn explicit_host_storage_binding_reuses_selected_session_without_optional_database_creation() {
        let dir = tempfile::tempdir().expect("isolated host home");
        let profile = crate::local_storage::LocalStorageProfile::under_home_dir(dir.path());
        let root = profile.talos_root();
        let sessions_root = profile.sessions_dir();

        let unbound = RuntimeBuilder::new();
        assert!(unbound.durable_session.is_none());
        assert!(!root.exists(), "unbound runtime must remain in-memory");

        let selected = RuntimeBuilder::new()
            .durable_session_from_custom_local_profile(&profile, "host-session")
            .expect("explicit host-owned local durable binding");
        let (bound, _) = selected.durable_session.as_ref().expect("durable binding");
        assert_eq!(bound.external_id(), "host-session");
        // The existing durable binding index is at the Sessions root, while
        // UUID-named TLOG transcripts live under its durable/ subdirectory.
        let durable_root = sessions_root.join("durable");
        assert_eq!(bound.file_path().parent(), Some(durable_root.as_path()));
        assert!(sessions_root.join("durable-bindings.sqlite").is_file());

        let direct = profile
            .custom_session_manager()
            .create_or_open_session("host-session")
            .expect("existing direct Session API");
        assert_eq!(bound.id(), direct.id());
        assert_eq!(bound.file_path(), direct.file_path());
        assert!(
            !profile.notebook_db().exists()
                && !profile.exploration_db().exists()
                && !sessions_root.join("todos.sqlite").exists(),
            "host session selection must not eagerly open optional stores"
        );

        let unchanged = RuntimeBuilder::new().durable_session(direct);
        assert!(unchanged.durable_session.is_some());
    }

    #[cfg(feature = "local-storage")]
    #[tokio::test]
    async fn e3a_explicit_local_sdk_binding_roundtrips_without_optional_store_open() {
        let home = tempfile::tempdir().expect("isolated SDK home");
        let profile = crate::local_storage::LocalStorageProfile::under_home_dir(home.path());
        let manager = profile.custom_session_manager();
        let direct = manager
            .create_or_open_session("e3a-sdk-session")
            .expect("domain-owned direct durable binding");
        let original_id = direct.id();
        let original_path = direct.file_path().to_path_buf();

        let mut runtime = RuntimeBuilder::new()
            .provider(Arc::new(
                MockProvider::new().with_response("durable e3a SDK response"),
            ))
            .durable_session_from_custom_local_profile(&profile, "e3a-sdk-session")
            .expect("existing local Session selection")
            .build_async()
            .await
            .expect("feature-on SDK runtime");
        runtime
            .submit("record an SDK continuation")
            .await
            .expect("SDK request accepted");
        let status = tokio::time::timeout(
            Duration::from_secs(15),
            collect_until_turn_completed(&mut runtime),
        )
        .await
        .expect("bounded turn deadline")
        .expect("turn completion");
        assert!(
            matches!(&status, TurnCompletionStatus::Success { .. }),
            "selected local SDK turn must settle successfully: {status:?}"
        );
        runtime.shutdown().await.expect("SDK runtime shutdown");

        let reopened = manager
            .create_or_open_session("e3a-sdk-session")
            .expect("domain-owned recovery binding");
        assert_eq!(reopened.id(), original_id);
        assert_eq!(reopened.file_path(), original_path.as_path());
        let messages = reopened.read_messages().expect("durable transcript");
        assert!(
            messages.iter().any(|message| matches!(
                message,
                Message::Assistant { content, .. } if content == "durable e3a SDK response"
            )),
            "selected SDK binding must use the existing durable transcript"
        );
        assert!(
            !profile.notebook_db().exists()
                && !profile.exploration_db().exists()
                && !profile.sessions_dir().join("todos.sqlite").exists(),
            "durable Session selection must not eagerly open optional databases"
        );

        // The old external SDK entrypoint stays available after the opt-in path.
        let legacy = RuntimeBuilder::new().durable_session(reopened);
        assert!(legacy.durable_session.is_some());
    }

    #[cfg(feature = "local-storage")]
    #[test]
    fn rejected_host_identity_never_creates_selected_local_storage() {
        let dir = tempfile::tempdir().expect("isolated host home");
        let profile = crate::local_storage::LocalStorageProfile::under_home_dir(dir.path());
        let selected = RuntimeBuilder::new()
            .durable_session_from_custom_local_profile(&profile, "../not-a-host-key");
        assert!(matches!(
            selected,
            Err(talos_session::SessionError::InvalidExternalId(_))
        ));
        assert!(
            !profile.talos_root().exists(),
            "Session domain validation precedes all directory creation"
        );
    }

    #[tokio::test]
    async fn reopened_large_history_automatically_compacts_before_normal_dispatch() {
        struct EmergencyModel {
            summaries: AtomicUsize,
            normal: AtomicUsize,
        }
        #[async_trait::async_trait]
        impl LanguageModel for EmergencyModel {
            async fn stream(
                &self,
                messages: &[Message],
            ) -> ProviderResult<tokio::sync::mpsc::Receiver<AgentEvent>> {
                assert!(
                    !serde_json::to_string(messages)
                        .expect("messages")
                        .contains("checkpoint-private-marker")
                );
                let summary = messages.first().and_then(|message| match message {
                    Message::User { content }
                        if content.starts_with("Produce only a JSON checkpoint") =>
                    {
                        Some(content)
                    }
                    _ => None,
                });
                let response = if let Some(prompt) = summary {
                    self.summaries.fetch_add(1, Ordering::SeqCst);
                    let sources: Vec<serde_json::Value> =
                        serde_json::from_str(prompt.split("\nSources: ").last().expect("sources"))
                            .expect("JSON");
                    let item = serde_json::json!({"text":"Continue the recorded task", "sources":[sources[0]["source"]]});
                    serde_json::json!({"schema_version":1,"summary":item,"goal":item,"next_step":item,
                        "constraints":[],"completed":[],"in_progress":[],"pending":[],"decisions":[],
                        "facts":[],"assumptions":[],"resources":[],"open_loops":[]}).to_string()
                } else {
                    self.normal.fetch_add(1, Ordering::SeqCst);
                    assert!(messages.iter().any(|message| matches!(message, Message::Context { content } if content.starts_with("[Derived checkpoint;"))), "normal dispatch must use emergency checkpoint");
                    assert!(!messages.iter().any(|message| matches!(message, Message::User { content } if content.starts_with("large old"))));
                    "continued after emergency".into()
                };
                let (tx, rx) = tokio::sync::mpsc::channel(4);
                tx.send(AgentEvent::TextDelta { delta: response })
                    .await
                    .expect("delta");
                tx.send(AgentEvent::TurnEnd {
                    stop_reason: talos_core::message::StopReason::EndTurn,
                    usage: Default::default(),
                })
                .await
                .expect("terminal");
                Ok(rx)
            }
        }
        let root = tempfile::tempdir().expect("root");
        let durable = talos_session::DurableSession::open_or_create(root.path(), "large-emergency")
            .expect("create");
        #[cfg(feature = "local-storage")]
        let notes = {
            let profile = local_storage::LocalStorageProfile::under_home_dir(root.path());
            let notes = profile.notebook_for_durable(&durable).expect("notebook");
            notes.enable().expect("opt in");
            notes
                .manage(&notebook::Action::Write {
                    scope: notebook::Scope::Session,
                    id: None,
                    expected_revision: None,
                    title: None,
                    content: "checkpoint-private-marker".into(),
                })
                .expect("task state");
            notes
        };
        let mut raw: Vec<_> = (0..20)
            .flat_map(|i| {
                [
                    Message::User {
                        content: format!("large old {i}: {}", "x".repeat(262_144)),
                    },
                    Message::Assistant {
                        content: "recorded".into(),
                        tool_calls: vec![],
                        reasoning: None,
                    },
                ]
            })
            .collect();
        raw.extend((0..20).map(|i| Message::User {
            content: format!("recent {i}"),
        }));
        durable
            .commit_turn("prior", &raw, &Default::default())
            .expect("commit");
        let path = durable.file_path().to_owned();
        let original = std::fs::read(&path).expect("raw bytes");
        assert!(original.len() > 4 * 1024 * 1024);
        drop(durable);
        let reopened = talos_session::DurableSession::open_existing(root.path(), "large-emergency")
            .expect("lookup")
            .expect("existing");
        let model = Arc::new(EmergencyModel {
            summaries: AtomicUsize::new(0),
            normal: AtomicUsize::new(0),
        });
        let builder = RuntimeBuilder::new()
            .provider(model.clone())
            .workspace_root(root.path())
            .model_context_limit(128_000)
            .durable_session(reopened);
        #[cfg(feature = "local-storage")]
        let builder = builder.notebook_profile(local_storage::LocalStorageProfile::under_home_dir(
            root.path(),
        ));
        #[cfg(unix)]
        let mut runtime = builder
            .build_cancellable(tokio_util::sync::CancellationToken::new())
            .await
            .expect("reopen Runtime");
        #[cfg(not(unix))]
        let mut runtime = builder.build().expect("compatibility startup");
        runtime.submit("continue").await.expect("submit");
        let status = tokio::time::timeout(
            Duration::from_secs(30),
            collect_until_turn_completed(&mut runtime),
        )
        .await
        .expect("deadline")
        .expect("completion");
        assert!(
            matches!(status, talos_core::session::TurnCompletionStatus::Success { final_text, .. } if final_text == "continued after emergency")
        );
        #[cfg(feature = "local-storage")]
        {
            let grant = notes.bind().expect("unchanged profile").expect("consent");
            let listing = grant
                .execute(
                    &notebook::Action::List {
                        scope: notebook::Scope::Session,
                        limit: None,
                        cursor: None,
                    },
                    "post-compact",
                    &[],
                )
                .expect("lookup");
            assert_eq!(listing["pages"][0]["title"], "checkpoint-private-marker");
        }
        runtime.shutdown().await.expect("shutdown");
        assert!(model.summaries.load(Ordering::SeqCst) > 1);
        assert_eq!(model.normal.load(Ordering::SeqCst), 1);
        assert!(
            std::fs::read(path)
                .expect("final raw")
                .starts_with(&original)
        );
    }

    fn evidence_subject() -> talos_core::evaluation::EvaluationSubject {
        talos_core::evaluation::EvaluationSubject {
            mission: talos_core::work::WorkIdentity {
                id: uuid::Uuid::new_v4(),
                kind: talos_core::work::WorkKind::Mission,
                revision: 1,
            },
            goal: talos_core::work::WorkIdentity {
                id: uuid::Uuid::new_v4(),
                kind: talos_core::work::WorkKind::Goal,
                revision: 1,
            },
            workspace: talos_core::evaluation::WorkspaceRevision {
                id: uuid::Uuid::new_v4(),
                revision: 1,
            },
        }
    }

    #[test]
    fn runtime_evidence_is_stable_and_session_bound() {
        let workspace = tempfile::tempdir().expect("workspace");
        std::fs::write(workspace.path().join("input.txt"), "stable").expect("write fixture");
        let session = uuid::Uuid::new_v4();
        let source = RuntimeEvaluationEvidenceSource::new(session, workspace.path());
        let subject = talos_core::evaluation::EvaluationSubject {
            workspace: source.workspace_revision().expect("revision"),
            ..evidence_subject()
        };
        let first = source.capture(subject).expect("capture");
        let second = source.capture(subject).expect("capture");
        assert_eq!(first, second);
        assert_eq!(
            first.evidence[0].status,
            ValidationEvidenceStatus::Unavailable
        );

        let other = RuntimeEvaluationEvidenceSource::new(uuid::Uuid::new_v4(), workspace.path())
            .capture(subject)
            .expect("capture");
        assert_ne!(
            first.evidence[0].record_digest,
            other.evidence[0].record_digest
        );
    }

    #[test]
    fn runtime_evidence_changes_for_subject_or_workspace_content() {
        let workspace = tempfile::tempdir().expect("workspace");
        std::fs::write(workspace.path().join("input.txt"), "one").expect("write fixture");
        let source = RuntimeEvaluationEvidenceSource::new(uuid::Uuid::new_v4(), workspace.path());
        let subject = talos_core::evaluation::EvaluationSubject {
            workspace: source.workspace_revision().expect("revision"),
            ..evidence_subject()
        };
        let first = source.capture(subject).expect("capture");

        let mut revised_goal = subject;
        revised_goal.goal.revision += 1;
        let revised = source.capture(revised_goal).expect("revised goal capture");
        assert_ne!(
            first.evidence[0].evidence.id,
            revised.evidence[0].evidence.id
        );
        let mut revised_mission = subject;
        revised_mission.mission.revision += 1;
        let revised = source
            .capture(revised_mission)
            .expect("revised mission capture");
        assert_ne!(
            first.evidence[0].evidence.id,
            revised.evidence[0].evidence.id
        );

        let mut changed_subject = subject;
        changed_subject.workspace.revision += 1;
        assert!(source.capture(changed_subject).is_err());

        std::fs::write(workspace.path().join("input.txt"), "two").expect("rewrite fixture");
        assert!(source.capture(subject).is_err());
        let changed_subject = talos_core::evaluation::EvaluationSubject {
            workspace: source.workspace_revision().expect("revision"),
            ..subject
        };
        let changed_content = source.capture(changed_subject).expect("capture");
        assert_ne!(
            first.evidence[0].record_digest,
            changed_content.evidence[0].record_digest
        );
    }

    #[test]
    fn runtime_evidence_bounds_empty_directory_traversal() {
        let workspace = tempfile::tempdir().expect("workspace");
        let mut path = workspace.path().to_path_buf();
        for _ in 0..33 {
            path.push("child");
            std::fs::create_dir(&path).expect("directory fixture");
        }
        let source = RuntimeEvaluationEvidenceSource::new(uuid::Uuid::new_v4(), workspace.path());
        assert_eq!(
            source
                .workspace_revision()
                .expect_err("depth must be bounded"),
            "workspace evidence directory depth exceeded"
        );

        let mut files = Vec::new();
        let mut total_bytes = 0;
        let mut entries_remaining = 0;
        assert_eq!(
            collect_workspace_files(
                source.workspace_directory.as_ref().expect("pinned root"),
                std::path::Path::new(""),
                EvaluationEvidenceLimits::default(),
                &mut files,
                &mut total_bytes,
                &mut entries_remaining,
                0,
            )
            .expect_err("entries must be bounded even without regular files"),
            "workspace evidence entry bound exceeded"
        );
    }

    #[test]
    fn runtime_evidence_fails_closed_on_bounds_and_missing_workspace() {
        let workspace = tempfile::tempdir().expect("workspace");
        std::fs::write(workspace.path().join("input.txt"), "1234").expect("write fixture");
        let subject = evidence_subject();
        let file_limited =
            RuntimeEvaluationEvidenceSource::new(uuid::Uuid::new_v4(), workspace.path())
                .with_limits(EvaluationEvidenceLimits {
                    max_files: 1,
                    max_bytes: 3,
                });
        assert!(file_limited.capture(subject).is_err());

        let missing = RuntimeEvaluationEvidenceSource::new(
            uuid::Uuid::new_v4(),
            workspace.path().join("does-not-exist"),
        );
        assert!(missing.capture(subject).is_err());
    }

    #[test]
    fn runtime_evidence_ignores_generated_workspace_directories() {
        let workspace = tempfile::tempdir().expect("workspace");
        std::fs::write(workspace.path().join("input.txt"), "source").expect("write fixture");
        std::fs::create_dir(workspace.path().join("target")).expect("target directory");
        std::fs::write(
            workspace.path().join("target/generated.bin"),
            vec![0_u8; 1024],
        )
        .expect("generated fixture");
        let source = RuntimeEvaluationEvidenceSource::new(uuid::Uuid::new_v4(), workspace.path());
        let subject = talos_core::evaluation::EvaluationSubject {
            workspace: source.workspace_revision().expect("revision"),
            ..evidence_subject()
        };
        let snapshot = source.capture(subject).expect("capture");
        assert_eq!(snapshot.evidence.len(), 1);
    }

    #[cfg(unix)]
    #[test]
    fn runtime_evidence_pins_root_across_ambient_path_replacement() {
        let parent = tempfile::tempdir().expect("parent");
        let root = parent.path().join("workspace");
        std::fs::create_dir(&root).expect("workspace");
        std::fs::write(root.join("input.txt"), "original").expect("fixture");
        let source = RuntimeEvaluationEvidenceSource::new(uuid::Uuid::new_v4(), &root);
        let original = source.workspace_revision().expect("original revision");
        std::fs::rename(&root, parent.path().join("original")).expect("move original");
        std::fs::create_dir(&root).expect("replacement workspace");
        std::fs::write(root.join("input.txt"), "replacement").expect("replacement fixture");
        assert_eq!(
            source.workspace_revision().expect_err("replaced root"),
            "workspace root has been replaced"
        );
        assert_ne!(
            RuntimeEvaluationEvidenceSource::new(uuid::Uuid::new_v4(), &root)
                .workspace_revision()
                .expect("replacement revision"),
            original,
        );
    }

    #[cfg(unix)]
    #[test]
    fn runtime_evidence_rejects_directory_symlinks_and_socket_entries() {
        let workspace = tempfile::tempdir().expect("workspace");
        let outside = tempfile::tempdir().expect("outside");
        std::fs::write(outside.path().join("secret"), "outside").expect("outside fixture");
        let link = workspace.path().join("directory-link");
        std::os::unix::fs::symlink(outside.path(), &link).expect("directory symlink");
        let source = RuntimeEvaluationEvidenceSource::new(uuid::Uuid::new_v4(), workspace.path());
        assert!(source.workspace_revision().is_err());
        std::fs::remove_file(link).expect("remove fixture symlink");
        let _socket = std::os::unix::net::UnixListener::bind(workspace.path().join("socket"))
            .expect("socket fixture");
        assert_eq!(
            source.workspace_revision().expect_err("non-file rejected"),
            "workspace contains an unsupported non-file entry"
        );
    }

    #[cfg(unix)]
    #[test]
    fn runtime_evidence_fails_closed_on_symlink() {
        let workspace = tempfile::tempdir().expect("workspace");
        let target = workspace.path().join("target.txt");
        std::fs::write(&target, "target").expect("write fixture");
        std::os::unix::fs::symlink(&target, workspace.path().join("link.txt"))
            .expect("symlink fixture");
        assert!(
            RuntimeEvaluationEvidenceSource::new(uuid::Uuid::new_v4(), workspace.path())
                .capture(evidence_subject())
                .is_err()
        );
    }

    #[test]
    fn evaluation_context_uses_caller_workspace_revision() {
        let criterion = talos_core::evaluation::AcceptanceCriterion {
            id: uuid::Uuid::new_v4(),
            kind: talos_core::evaluation::CriterionKind::Behavior,
            statement: "the task is inspectable".into(),
            required: true,
        };
        let workspace = talos_core::evaluation::WorkspaceRevision {
            id: uuid::Uuid::new_v4(),
            revision: 42,
        };
        let context =
            RuntimeEvaluationContext::new("inspect", vec![criterion], workspace).expect("context");
        assert_eq!(context.claim().subject.workspace, workspace);
        assert_eq!(
            context.claim().subject.mission.kind,
            talos_core::work::WorkKind::Mission
        );
        assert_eq!(
            context.claim().subject.goal.kind,
            talos_core::work::WorkKind::Goal
        );
    }

    #[test]
    fn runtime_delivery_gate_keeps_missing_mission_evaluation_blocked() {
        let mission = talos_core::work::WorkIdentity {
            id: uuid::Uuid::new_v4(),
            kind: talos_core::work::WorkKind::Mission,
            revision: 1,
        };
        let result = RuntimeEvaluationService::delivery_gate(mission, &[], &[], None);
        assert_eq!(
            result.delivery,
            talos_core::work::DeliveryEligibility::Blocked {
                reason: talos_core::work::DeliveryBlockReason::MissingMissionEvaluation
            }
        );
    }

    #[tokio::test]
    async fn runtime_snapshot_binding_rejects_wrong_session_and_subject() {
        let context = RuntimeEvaluationContext::new(
            "binding test",
            vec![talos_core::evaluation::AcceptanceCriterion {
                id: uuid::Uuid::new_v4(),
                kind: talos_core::evaluation::CriterionKind::Validation,
                statement: "binding is checked".into(),
                required: true,
            }],
            talos_core::evaluation::WorkspaceRevision {
                id: uuid::Uuid::new_v4(),
                revision: 1,
            },
        )
        .expect("context");
        let claim = context.claim();
        let snapshot = EvaluationEvidenceSnapshot {
            session_id: uuid::Uuid::new_v4(),
            subject: claim.subject,
            evidence: Vec::new(),
            observations: Vec::new(),
            file_digests: Default::default(),
        };
        let service = RuntimeEvaluationService::new(
            Arc::new(FixedEvaluationAssessor("unused".into())),
            Duration::from_secs(1),
        );
        let wrong_session = service
            .evaluate_snapshot(uuid::Uuid::new_v4(), claim, &snapshot)
            .await;
        assert!(matches!(
            wrong_session,
            EvaluatorOutcome::Failure(EvaluatorFailure { reason, .. })
                if reason.contains("another Runtime session")
        ));

        let mut stale = snapshot;
        stale.session_id = uuid::Uuid::new_v4();
        stale.subject.workspace.revision += 1;
        let wrong_subject = service
            .evaluate_snapshot(stale.session_id, claim, &stale)
            .await;
        assert!(matches!(
            wrong_subject,
            EvaluatorOutcome::Failure(EvaluatorFailure { reason, .. })
                if reason.contains("subject")
        ));
    }

    #[tokio::test]
    async fn hash_only_snapshot_never_consults_model_or_certifies_goal() {
        struct UnexpectedAssessor;
        #[async_trait::async_trait]
        impl EvaluatorAssessor for UnexpectedAssessor {
            async fn assess(
                &self,
                _request: EvaluatorRequest,
                _deadline: Duration,
            ) -> Result<String, String> {
                panic!("a content fingerprint must not trigger semantic certification");
            }
        }

        let workspace = tempfile::tempdir().expect("workspace");
        std::fs::write(
            workspace.path().join("result.txt"),
            "not the requested result",
        )
        .expect("fixture");
        let source = RuntimeEvaluationEvidenceSource::new(uuid::Uuid::new_v4(), workspace.path());
        let context = RuntimeEvaluationContext::new(
            "write the requested result",
            vec![talos_core::evaluation::AcceptanceCriterion {
                id: uuid::Uuid::new_v4(),
                kind: talos_core::evaluation::CriterionKind::Behavior,
                statement: "the result contains the requested text".into(),
                required: true,
            }],
            source.workspace_revision().expect("revision"),
        )
        .expect("context");
        let snapshot = source.capture(context.claim().subject).expect("capture");
        let service =
            RuntimeEvaluationService::new(Arc::new(UnexpectedAssessor), Duration::from_secs(1));
        assert!(matches!(
            service
                .evaluate_snapshot(source.session_id(), context.claim(), &snapshot)
                .await,
            EvaluatorOutcome::Failure(_)
        ));
    }

    struct FixedEvaluationAssessor(String);

    #[async_trait::async_trait]
    impl EvaluatorAssessor for FixedEvaluationAssessor {
        async fn assess(
            &self,
            _request: EvaluatorRequest,
            _deadline: Duration,
        ) -> Result<String, String> {
            Ok(self.0.clone())
        }
    }

    #[tokio::test]
    async fn runtime_evaluation_contract_passes_and_stale_goal_blocks_delivery() {
        use talos_core::evaluation::{
            AcceptanceCriterion, CriterionEvaluation, CriterionKind, CriterionVerdict,
            EvaluationReport, EvaluationVerdict, EvidenceRef, WorkspaceRevision,
        };
        use talos_core::work::{
            DeliveryBlockReason, DeliveryEligibility, MissionEvaluation, WorkIdentity, WorkKind,
        };

        let mission = WorkIdentity {
            id: uuid::Uuid::new_v4(),
            kind: WorkKind::Mission,
            revision: 3,
        };
        let goal = WorkIdentity {
            id: uuid::Uuid::new_v4(),
            kind: WorkKind::Goal,
            revision: 7,
        };
        let criterion = AcceptanceCriterion {
            id: uuid::Uuid::new_v4(),
            kind: CriterionKind::Validation,
            statement: "the declared validation passes".into(),
            required: true,
        };
        let evidence_ref = EvidenceRef {
            id: uuid::Uuid::new_v4(),
            kind: "validation-run".into(),
        };
        let subject = talos_core::evaluation::EvaluationSubject {
            mission,
            goal,
            workspace: WorkspaceRevision {
                id: uuid::Uuid::new_v4(),
                revision: 11,
            },
        };
        let claim = talos_core::evaluation::CompletionClaim::new(
            subject,
            vec![criterion.clone()],
            Vec::new(),
            Vec::new(),
            "fixture claim",
        )
        .expect("valid claim");
        let report = EvaluationReport::new(
            &claim,
            subject,
            vec![CriterionEvaluation {
                criterion_id: criterion.id,
                verdict: CriterionVerdict::Pass,
                evidence: vec![evidence_ref.clone()],
                finding_ids: Vec::new(),
            }],
            Vec::new(),
        )
        .expect("valid fixture report");
        let service = RuntimeEvaluationService::new(
            Arc::new(FixedEvaluationAssessor(
                serde_json::to_string(&report).expect("serialize report"),
            )),
            Duration::from_secs(1),
        );
        let evidence = ValidationEvidence::new(
            evidence_ref,
            ValidationEvidenceStatus::Passed,
            "fixture-record-digest",
        )
        .expect("integrity-bound evidence");
        let evaluation = match service.evaluate(&claim, vec![evidence]).await {
            EvaluatorOutcome::Report { evaluation } => *evaluation,
            EvaluatorOutcome::Failure(error) => panic!("unexpected evaluation failure: {error:?}"),
        };
        assert!(evaluation.has_valid_pass());

        let current_gate = RuntimeEvaluationService::delivery_gate(
            mission,
            &[goal],
            std::slice::from_ref(&evaluation),
            Some(MissionEvaluation {
                mission,
                verdict: EvaluationVerdict::Pass,
            }),
        );
        assert_eq!(current_gate.delivery, DeliveryEligibility::Eligible);

        let changed_goal = WorkIdentity {
            revision: goal.revision + 1,
            ..goal
        };
        let stale_gate = RuntimeEvaluationService::delivery_gate(
            mission,
            &[changed_goal],
            std::slice::from_ref(&evaluation),
            Some(MissionEvaluation {
                mission,
                verdict: EvaluationVerdict::Pass,
            }),
        );
        assert_eq!(
            stale_gate.delivery,
            DeliveryEligibility::Blocked {
                reason: DeliveryBlockReason::StaleGoalEvaluation,
            }
        );

        // A workspace-only change must also invalidate PASS, even with unchanged Goal identity.
        let mut outcome = EvaluatorOutcome::Report {
            evaluation: Box::new(evaluation),
        };
        let mut current = subject;
        current.workspace.revision += 1;
        RuntimeEvaluationService::observe_current_subject(&mut outcome, current)
            .expect("current subject is valid");
        RuntimeEvaluationService::observe_current_subject(&mut outcome, subject)
            .expect("stale results remain stale even if the old subject reappears");
        let EvaluatorOutcome::Report { evaluation } = outcome else {
            panic!("retain the historical report");
        };
        assert_eq!(
            evaluation.state,
            talos_core::evaluation::EvaluationState::Stale
        );
        assert!(!evaluation.has_valid_pass());
        assert!(matches!(
            RuntimeEvaluationService::delivery_gate(
                mission,
                &[goal],
                &[*evaluation],
                Some(MissionEvaluation {
                    mission,
                    verdict: EvaluationVerdict::Pass
                }),
            )
            .delivery,
            DeliveryEligibility::Blocked { .. }
        ));
    }

    #[cfg(feature = "shared-composition")]
    #[test]
    fn permission_wrapper_forwards_execution_working_directory() {
        let directory = PathBuf::from("configured-shell-directory");
        let tool = RuntimePermissionAwareTool {
            inner: Arc::new(talos_tools::BashTool::new(directory.clone())),
            permission_state: Arc::new(PermissionSessionState::new(PermissionEngine::new())),
            approval_handler: None,
        };
        assert_eq!(tool.execution_working_directory(), Some(directory));
    }

    struct RecordingWriteTool {
        executions: Arc<AtomicUsize>,
    }

    struct RecordingHybridTool {
        executions: Arc<AtomicUsize>,
    }

    struct PrivateInputWriteTool;

    struct PrivateResultReadTool;

    struct GatedModel {
        entered: Arc<Notify>,
        release: Arc<Notify>,
    }

    #[derive(Clone)]
    enum TestFinalizerBehavior {
        Complete,
        Fail,
        Panic,
        Pending(Arc<AtomicBool>),
    }

    struct TestFinalizer {
        identifier: ShutdownFinalizerId,
        order: u16,
        cap: Duration,
        behavior: TestFinalizerBehavior,
        starts: Arc<StdMutex<Vec<&'static str>>>,
    }

    impl RuntimeFinalizer for TestFinalizer {
        fn identifier(&self) -> ShutdownFinalizerId {
            self.identifier
        }

        fn order(&self) -> u16 {
            self.order
        }

        fn cap(&self) -> Duration {
            self.cap
        }

        fn finalize(&self) -> shutdown::RuntimeFinalizerFuture {
            let identifier = self.identifier.as_str();
            let starts = self.starts.clone();
            let behavior = self.behavior.clone();
            Box::pin(async move {
                starts
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .push(identifier);
                match behavior {
                    TestFinalizerBehavior::Complete => Ok(()),
                    TestFinalizerBehavior::Fail => Err(shutdown::RuntimeFinalizerError),
                    TestFinalizerBehavior::Panic => panic!("intentional runtime finalizer panic"),
                    TestFinalizerBehavior::Pending(cancelled) => {
                        struct CancellationMarker(Arc<AtomicBool>);
                        impl Drop for CancellationMarker {
                            fn drop(&mut self) {
                                self.0.store(true, Ordering::SeqCst);
                            }
                        }
                        let _marker = CancellationMarker(cancelled);
                        std::future::pending::<()>().await;
                        Ok(())
                    }
                }
            })
        }
    }

    fn test_finalizer(
        identifier: &'static str,
        order: u16,
        cap: Duration,
        behavior: TestFinalizerBehavior,
        starts: Arc<StdMutex<Vec<&'static str>>>,
    ) -> Arc<dyn RuntimeFinalizer> {
        Arc::new(TestFinalizer {
            identifier: ShutdownFinalizerId::new(identifier),
            order,
            cap,
            behavior,
            starts,
        })
    }

    #[async_trait]
    impl LanguageModel for GatedModel {
        async fn stream(
            &self,
            _messages: &[Message],
        ) -> ProviderResult<mpsc::Receiver<AgentEvent>> {
            let (tx, rx) = mpsc::channel(8);
            let release = self.release.clone();
            self.entered.notify_one();
            tokio::spawn(async move {
                release.notified().await;
                let events = [
                    AgentEvent::TurnStart,
                    AgentEvent::TextDelta {
                        delta: "finished".into(),
                    },
                    AgentEvent::TurnEnd {
                        stop_reason: StopReason::EndTurn,
                        usage: Usage::default(),
                    },
                ];
                for event in events {
                    if tx.send(event).await.is_err() {
                        break;
                    }
                }
            });
            Ok(rx)
        }
    }

    async fn gated_runtime() -> (RuntimeHandle, Arc<Notify>, Arc<Notify>) {
        let entered = Arc::new(Notify::new());
        let release = Arc::new(Notify::new());
        let runtime = RuntimeBuilder::new()
            .provider(Arc::new(GatedModel {
                entered: entered.clone(),
                release: release.clone(),
            }))
            .build()
            .expect("gated runtime builds");
        (runtime, entered, release)
    }

    #[test]
    fn shutdown_options_reject_invalid_drafts_before_runtime_access() {
        assert_eq!(
            ShutdownOptions::interrupt(Duration::ZERO),
            Err(ShutdownOptionsError::ZeroTotalTimeout)
        );
        assert_eq!(
            ShutdownOptions::finish_current(Duration::from_secs(1), Duration::from_secs(1)),
            Err(ShutdownOptionsError::FinishGraceNotLessThanTotal)
        );
        assert_eq!(
            ShutdownOptions::interrupt(Duration::MAX),
            Err(ShutdownOptionsError::TotalTimeoutOutOfRange)
        );
    }

    #[test]
    fn runtime_build_freezes_and_validates_finalizer_identity_and_order() {
        let starts = Arc::new(StdMutex::new(Vec::new()));
        let duplicate_identifier = RuntimeBuilder::new()
            .provider(Arc::new(MockProvider::new()))
            .runtime_finalizer(test_finalizer(
                "test.duplicate",
                10,
                Duration::from_secs(1),
                TestFinalizerBehavior::Complete,
                starts.clone(),
            ))
            .runtime_finalizer(test_finalizer(
                "test.duplicate",
                20,
                Duration::from_secs(1),
                TestFinalizerBehavior::Complete,
                starts.clone(),
            ))
            .build();
        assert!(matches!(
            duplicate_identifier,
            Err(RuntimeError::InvalidShutdownFinalizerRegistry(
                ShutdownFinalizerRegistryError::DuplicateIdentifier
            ))
        ));

        let duplicate_order = RuntimeBuilder::new()
            .provider(Arc::new(MockProvider::new()))
            .runtime_finalizer(test_finalizer(
                "test.first",
                10,
                Duration::from_secs(1),
                TestFinalizerBehavior::Complete,
                starts.clone(),
            ))
            .runtime_finalizer(test_finalizer(
                "test.second",
                10,
                Duration::from_secs(1),
                TestFinalizerBehavior::Complete,
                starts.clone(),
            ))
            .build();
        assert!(matches!(
            duplicate_order,
            Err(RuntimeError::InvalidShutdownFinalizerRegistry(
                ShutdownFinalizerRegistryError::DuplicateOrder
            ))
        ));

        let zero_cap = RuntimeBuilder::new()
            .provider(Arc::new(MockProvider::new()))
            .runtime_finalizer(test_finalizer(
                "test.zero-cap",
                10,
                Duration::ZERO,
                TestFinalizerBehavior::Complete,
                starts,
            ))
            .build();
        assert!(matches!(
            zero_cap,
            Err(RuntimeError::InvalidShutdownFinalizerRegistry(
                ShutdownFinalizerRegistryError::ZeroCap
            ))
        ));
    }

    #[tokio::test]
    async fn durable_reconciliation_precedes_ordered_finalizers() {
        let admission = talos_agent::session::RuntimeAdmissionControl::new();
        let actor_admission = admission.clone();
        let (command_tx, mut command_rx) = mpsc::channel(1);
        let order = Arc::new(StdMutex::new(Vec::new()));
        let actor_order = order.clone();
        let actor_task = tokio::spawn(async move {
            assert!(matches!(command_rx.recv().await, Some(SessionOp::Shutdown)));
            actor_order
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .push("durable");
            actor_admission.record_reconciliation(0, true);
            None
        });
        let registry = RuntimeFinalizerRegistry::freeze(vec![test_finalizer(
            "test.finalizer",
            10,
            Duration::from_secs(1),
            TestFinalizerBehavior::Complete,
            order.clone(),
        )])
        .expect("registry is valid");
        let coordinator = ShutdownCoordinator::new(
            admission,
            command_tx,
            actor_task,
            tokio::runtime::Handle::current(),
            registry,
            None,
        );

        let report = coordinator
            .shutdown(ShutdownOptions::interrupt(Duration::from_secs(1)).expect("valid options"))
            .await
            .expect("shutdown report");

        assert_eq!(
            *order
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner),
            vec!["durable", "test.finalizer"]
        );
        assert_eq!(report.finalizers().len(), 1);
        assert_eq!(
            report.finalizers()[0].identifier(),
            ShutdownFinalizerId::new("test.finalizer")
        );
        assert_eq!(
            report.finalizers()[0].outcome(),
            ShutdownFinalizerOutcome::Completed
        );
        assert!(report.is_complete());
    }

    #[tokio::test]
    async fn finalizer_failure_and_panic_are_typed_and_do_not_stop_later_entries() {
        let starts = Arc::new(StdMutex::new(Vec::new()));
        let runtime = RuntimeBuilder::new()
            .provider(Arc::new(MockProvider::new()))
            .runtime_finalizer(test_finalizer(
                "test.third",
                30,
                Duration::from_secs(1),
                TestFinalizerBehavior::Complete,
                starts.clone(),
            ))
            .runtime_finalizer(test_finalizer(
                "test.first",
                10,
                Duration::from_secs(1),
                TestFinalizerBehavior::Fail,
                starts.clone(),
            ))
            .runtime_finalizer(test_finalizer(
                "test.second",
                20,
                Duration::from_secs(1),
                TestFinalizerBehavior::Panic,
                starts.clone(),
            ))
            .build()
            .expect("runtime builds");

        let report = runtime
            .shutdown_with(
                ShutdownOptions::interrupt(Duration::from_secs(1)).expect("valid options"),
            )
            .await
            .expect("structured report");

        assert_eq!(
            *starts
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner),
            vec!["test.first", "test.second", "test.third"]
        );
        assert_eq!(
            report
                .finalizers()
                .iter()
                .map(ShutdownFinalizerReport::outcome)
                .collect::<Vec<_>>(),
            vec![
                ShutdownFinalizerOutcome::Failed,
                ShutdownFinalizerOutcome::Panicked,
                ShutdownFinalizerOutcome::Completed,
                ShutdownFinalizerOutcome::Completed,
            ]
        );
        assert!(!report.is_complete());
        assert!(matches!(
            runtime.shutdown().await,
            Err(RuntimeError::ShutdownIncomplete { .. })
        ));
        assert_eq!(
            *starts
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner),
            vec!["test.first", "test.second", "test.third"]
        );
    }

    #[tokio::test]
    async fn finalizer_cap_contains_timeout_and_allows_later_entry() {
        let starts = Arc::new(StdMutex::new(Vec::new()));
        let cancelled = Arc::new(AtomicBool::new(false));
        let runtime = RuntimeBuilder::new()
            .provider(Arc::new(MockProvider::new()))
            .runtime_finalizer(test_finalizer(
                "test.timeout",
                10,
                Duration::from_millis(20),
                TestFinalizerBehavior::Pending(cancelled.clone()),
                starts.clone(),
            ))
            .runtime_finalizer(test_finalizer(
                "test.after-timeout",
                20,
                Duration::from_secs(1),
                TestFinalizerBehavior::Complete,
                starts.clone(),
            ))
            .build()
            .expect("runtime builds");

        let report = runtime
            .shutdown_with(
                ShutdownOptions::interrupt(Duration::from_secs(1)).expect("valid options"),
            )
            .await
            .expect("structured report");
        tokio::task::yield_now().await;

        assert!(cancelled.load(Ordering::SeqCst));
        assert_eq!(
            *starts
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner),
            vec!["test.timeout", "test.after-timeout"]
        );
        assert_eq!(
            report
                .finalizers()
                .iter()
                .map(ShutdownFinalizerReport::outcome)
                .collect::<Vec<_>>(),
            vec![
                ShutdownFinalizerOutcome::TimedOut,
                ShutdownFinalizerOutcome::Completed,
                ShutdownFinalizerOutcome::Completed,
            ]
        );
        assert!(!report.deadline_exhausted());
    }

    #[tokio::test]
    async fn managed_sandbox_registers_cleanup_receipt_before_shutdown() {
        let sandbox = create_sandbox();
        let has_receipt = sandbox.cleanup_receipt().is_some();
        let runtime = RuntimeBuilder::new()
            .provider(Arc::new(MockProvider::new().with_response("unused")))
            .sandbox(sandbox)
            .build()
            .expect("runtime builds");
        let report = runtime
            .shutdown_with(ShutdownOptions::interrupt(Duration::from_secs(2)).expect("options"))
            .await
            .expect("report");
        let sandbox_finalizer = report
            .finalizers()
            .iter()
            .find(|entry| entry.identifier() == ShutdownFinalizerId::new("sandbox_commands"));
        assert_eq!(sandbox_finalizer.is_some(), has_receipt);
        if let Some(finalizer) = sandbox_finalizer {
            assert_eq!(finalizer.outcome(), ShutdownFinalizerOutcome::Completed);
        }
        assert!(report.is_complete());
    }

    #[tokio::test]
    async fn invalid_options_leave_the_primary_runtime_usable() {
        let mut runtime = RuntimeBuilder::new()
            .provider(Arc::new(MockProvider::new().with_response("still open")))
            .build()
            .expect("runtime builds");
        assert!(ShutdownOptions::interrupt(Duration::ZERO).is_err());

        runtime
            .submit("continue")
            .await
            .expect("submit still succeeds");
        assert!(matches!(
            collect_until_turn_completed(&mut runtime).await,
            Some(TurnCompletionStatus::Success { .. })
        ));
        runtime.shutdown().await.expect("shutdown succeeds");
    }

    #[tokio::test]
    async fn concurrent_shutdown_callers_share_one_cached_report() {
        let runtime = RuntimeBuilder::new()
            .provider(Arc::new(MockProvider::new().with_response("unused")))
            .build()
            .expect("runtime builds");
        let first = runtime.shutdown_controller();
        let second = first.clone();
        let first_task = tokio::spawn(async move {
            first
                .shutdown(
                    ShutdownOptions::interrupt(Duration::from_secs(1)).expect("valid options"),
                )
                .await
        });
        let second_task = tokio::spawn(async move {
            second
                .shutdown(
                    ShutdownOptions::finish_current(
                        Duration::from_secs(2),
                        Duration::from_millis(10),
                    )
                    .expect("valid options"),
                )
                .await
        });
        let first_report = first_task.await.expect("caller joins").expect("report");
        let second_report = second_task.await.expect("caller joins").expect("report");

        assert_eq!(first_report, second_report);
        assert!(first_report.is_complete());
        assert_eq!(first_report.active_turn(), ShutdownActiveTurnOutcome::Idle);
        runtime
            .shutdown()
            .await
            .expect("legacy caller joins cached result");
    }

    #[tokio::test]
    async fn empty_shutdown_preserves_receipts_without_creating_pending_storage() {
        let dir = tempfile::tempdir().expect("isolated workspace");
        let root = dir.path().join("missing-workspace");
        let runtime = RuntimeBuilder::new()
            .workspace_root(&root)
            .provider(Arc::new(MockProvider::new().with_response("unused")))
            .build()
            .expect("runtime builds");
        let report = runtime
            .shutdown_with(ShutdownOptions::interrupt(Duration::from_secs(1)).expect("options"))
            .await
            .expect("shutdown report");
        assert!(report.is_complete());
        assert_eq!(report.active_turn(), ShutdownActiveTurnOutcome::Idle);
        assert_eq!(
            report.durable_reconciliation(),
            ShutdownDurableOutcome::Completed {
                rejected_pending: 0
            }
        );
        assert!(matches!(
            runtime.submit("too late").await,
            Err(RuntimeError::RuntimeClosing)
        ));
        runtime
            .shutdown()
            .await
            .expect("legacy caller joins report");
        assert!(
            !root.join(".talos/runtime").exists(),
            "empty shutdown must not create pending storage"
        );
    }

    #[tokio::test]
    async fn interrupt_closes_admission_and_finalizes_the_active_turn() {
        let (runtime, entered, _release) = gated_runtime().await;
        let entered_wait = entered.notified();
        runtime.submit("block").await.expect("submit succeeds");
        entered_wait.await;

        let report = runtime
            .shutdown_with(
                ShutdownOptions::interrupt(Duration::from_secs(1)).expect("valid options"),
            )
            .await
            .expect("structured report");
        assert_eq!(
            report.active_turn(),
            ShutdownActiveTurnOutcome::InterruptedAndFinalized
        );
        assert!(report.is_complete());
        assert!(matches!(
            runtime.submit("too late").await,
            Err(RuntimeError::RuntimeClosing)
        ));
        runtime
            .shutdown()
            .await
            .expect("legacy wrapper joins report");
    }

    #[tokio::test]
    async fn finish_current_uses_grace_without_starting_post_fence_work() {
        let (runtime, entered, release) = gated_runtime().await;
        let entered_wait = entered.notified();
        runtime.submit("block").await.expect("submit succeeds");
        entered_wait.await;
        let controller = runtime.shutdown_controller();
        let shutdown = tokio::spawn(async move {
            controller
                .shutdown(
                    ShutdownOptions::finish_current(
                        Duration::from_secs(1),
                        Duration::from_millis(500),
                    )
                    .expect("valid options"),
                )
                .await
        });
        tokio::task::yield_now().await;
        assert!(matches!(
            runtime.submit("post-fence").await,
            Err(RuntimeError::RuntimeClosing)
        ));
        release.notify_one();
        let report = shutdown.await.expect("caller joins").expect("report");

        assert_eq!(report.active_turn(), ShutdownActiveTurnOutcome::Finished);
        assert!(report.is_complete());
        runtime
            .shutdown()
            .await
            .expect("legacy wrapper joins report");
    }

    #[tokio::test]
    async fn finish_current_grace_expiry_uses_actor_owned_interrupt() {
        let (runtime, entered, _release) = gated_runtime().await;
        let entered_wait = entered.notified();
        runtime.submit("block").await.expect("submit succeeds");
        entered_wait.await;

        let report = runtime
            .shutdown_with(
                ShutdownOptions::finish_current(Duration::from_secs(1), Duration::from_millis(10))
                    .expect("valid options"),
            )
            .await
            .expect("structured report");
        assert_eq!(
            report.active_turn(),
            ShutdownActiveTurnOutcome::InterruptedAndFinalized
        );
        assert!(report.is_complete());
        runtime
            .shutdown()
            .await
            .expect("legacy wrapper joins report");
    }

    #[tokio::test]
    async fn selected_turn_missed_final_request_returns_input_to_host() {
        check_selected_turn_receipts(|builder, root, name| {
            builder.durable_session(DurableSession::open_or_create(root, name).expect("session"))
        })
        .await;
    }

    #[cfg(feature = "local-storage")]
    #[tokio::test]
    async fn i334_sdk_local_profile_preserves_selected_turn_receipts() {
        check_selected_turn_receipts(|builder, root, name| {
            let profile = crate::local_storage::LocalStorageProfile::under_home_dir(root);
            builder
                .durable_session_from_custom_local_profile(&profile, name)
                .expect("profile binding")
        })
        .await;
    }

    async fn check_selected_turn_receipts(
        bind: impl Fn(RuntimeBuilder, &std::path::Path, &str) -> RuntimeBuilder,
    ) {
        tokio::time::timeout(Duration::from_secs(15), async {
            let root = tempfile::tempdir().expect("workspace");
            let entered = Arc::new(Notify::new());
            let release = Arc::new(Notify::new());
            struct CountedGate(GatedModel, Arc<AtomicUsize>);
            #[async_trait]
            impl LanguageModel for CountedGate {
                async fn stream(
                    &self,
                    messages: &[Message],
                ) -> ProviderResult<mpsc::Receiver<AgentEvent>> {
                    self.1.fetch_add(1, Ordering::SeqCst);
                    self.0.stream(messages).await
                }
            }
            let calls = Arc::new(AtomicUsize::new(0));
            let open = |name: &str| {
                let builder = RuntimeBuilder::new().provider(Arc::new(CountedGate(
                    GatedModel {
                        entered: entered.clone(),
                        release: release.clone(),
                    },
                    calls.clone(),
                )));
                bind(builder, root.path(), name).build().expect("runtime")
            };
            let mut runtime = open("expert");
            let sibling = open("sibling");
            let generation = runtime.session_generation();
            let batch = |id: &str, kind| StructuredSubmission {
                id: id.into(),
                sender_generation: generation,
                source: SubmissionSource::User,
                items: vec![SubmissionItem {
                    id: format!("item-{id}"),
                    enqueue_sequence: 1,
                    kind,
                    text: id.into(),
                    attachments: vec![],
                }],
            };
            let initial = runtime
                .submit_structured_tracked(batch("initial", SubmissionKind::UserTurn))
                .await
                .expect("initial");
            entered.notified().await;
            let steering = batch(
                "supplement",
                SubmissionKind::SelectedTurn(initial.receipt_id.parse().expect("receipt")),
            );
            let accepted = runtime
                .submit_structured_tracked(steering.clone())
                .await
                .expect("admit");
            assert_eq!(
                accepted.disposition,
                SubmissionReceiptDisposition::AcceptedPending
            );
            assert_eq!(
                runtime
                    .submit_structured_tracked(steering.clone())
                    .await
                    .expect("retry")
                    .receipt_id,
                accepted.receipt_id
            );
            assert_eq!(
                sibling
                    .submit_structured_tracked(steering.clone())
                    .await
                    .expect("sibling")
                    .disposition,
                SubmissionReceiptDisposition::Rejected {
                    reason: SubmissionRejectionReason::TargetTurnUnavailable
                }
            );
            let mut conflict = steering.clone();
            conflict.items[0].kind = SubmissionKind::SelectedTurn(uuid::Uuid::new_v4());
            assert_eq!(
                runtime
                    .submit_structured_tracked(conflict)
                    .await
                    .expect("changed target")
                    .disposition,
                SubmissionReceiptDisposition::Rejected {
                    reason: SubmissionRejectionReason::IdentityConflict
                }
            );
            release.notify_one();
            collect_until_turn_completed(&mut runtime)
                .await
                .expect("initial completion");
            let released = SubmissionReceiptDisposition::AlreadyAccepted {
                state: PendingSubmissionState::TerminalCancelled,
                turn_id: None,
            };
            assert_eq!(
                runtime
                    .reconcile_structured_tracked(steering.clone())
                    .await
                    .expect("settlement")
                    .disposition,
                released
            );
            assert_eq!(
                runtime
                    .submit_structured_tracked(steering.clone())
                    .await
                    .expect("settled retry")
                    .disposition,
                released
            );
            assert_eq!(calls.load(Ordering::SeqCst), 1);
            runtime
                .submit_structured_tracked(batch("explicit resume", SubmissionKind::UserTurn))
                .await
                .expect("resume");
            entered.notified().await;
            assert_eq!(calls.load(Ordering::SeqCst), 2);
            release.notify_one();
            collect_until_turn_completed(&mut runtime)
                .await
                .expect("resume completion");
            runtime.shutdown().await.expect("shutdown");
            sibling.shutdown().await.expect("sibling shutdown");
            let reopened = open("expert");
            assert_eq!(
                reopened
                    .reconcile_structured_tracked(steering)
                    .await
                    .expect("reconcile after restart")
                    .disposition,
                released
            );
            reopened.shutdown().await.expect("shutdown");
        })
        .await
        .expect("bounded regression");
    }

    #[tokio::test]
    async fn finish_current_never_starts_pre_fence_pending_work() {
        let entered = Arc::new(Notify::new());
        let release = Arc::new(Notify::new());
        let calls = Arc::new(AtomicUsize::new(0));
        struct CountingGatedModel {
            entered: Arc<Notify>,
            release: Arc<Notify>,
            calls: Arc<AtomicUsize>,
        }
        #[async_trait]
        impl LanguageModel for CountingGatedModel {
            async fn stream(
                &self,
                _messages: &[Message],
            ) -> ProviderResult<mpsc::Receiver<AgentEvent>> {
                self.calls.fetch_add(1, Ordering::SeqCst);
                let (tx, rx) = mpsc::channel(8);
                let release = self.release.clone();
                self.entered.notify_one();
                tokio::spawn(async move {
                    release.notified().await;
                    for event in [
                        AgentEvent::TurnStart,
                        AgentEvent::TurnEnd {
                            stop_reason: StopReason::EndTurn,
                            usage: Usage::default(),
                        },
                    ] {
                        let _ = tx.send(event).await;
                    }
                });
                Ok(rx)
            }
        }
        let runtime = RuntimeBuilder::new()
            .provider(Arc::new(CountingGatedModel {
                entered: entered.clone(),
                release: release.clone(),
                calls: calls.clone(),
            }))
            .build()
            .expect("runtime builds");
        let entered_wait = entered.notified();
        runtime.submit("active").await.expect("first submit");
        entered_wait.await;
        runtime.submit("pending").await.expect("pre-fence submit");
        let controller = runtime.shutdown_controller();
        let shutdown = tokio::spawn(async move {
            controller
                .shutdown(
                    ShutdownOptions::finish_current(
                        Duration::from_secs(1),
                        Duration::from_millis(500),
                    )
                    .expect("valid options"),
                )
                .await
        });
        tokio::task::yield_now().await;
        release.notify_one();
        let report = shutdown.await.expect("caller joins").expect("report");

        assert_eq!(calls.load(Ordering::SeqCst), 1);
        assert_eq!(report.active_turn(), ShutdownActiveTurnOutcome::Finished);
        runtime
            .shutdown()
            .await
            .expect("legacy wrapper joins report");
    }

    #[tokio::test]
    async fn cancelling_one_waiter_does_not_cancel_the_runtime_driver() {
        let (runtime, entered, _release) = gated_runtime().await;
        let entered_wait = entered.notified();
        runtime.submit("block").await.expect("submit succeeds");
        entered_wait.await;
        let first = runtime.shutdown_controller();
        let later = first.clone();
        let waiter = tokio::spawn(async move {
            first
                .shutdown(
                    ShutdownOptions::interrupt(Duration::from_secs(1)).expect("valid options"),
                )
                .await
        });
        loop {
            if matches!(
                runtime.submit("fence probe").await,
                Err(RuntimeError::RuntimeClosing)
            ) {
                break;
            }
            tokio::task::yield_now().await;
        }
        waiter.abort();

        let report = later
            .shutdown(
                ShutdownOptions::finish_current(Duration::from_secs(2), Duration::from_millis(100))
                    .expect("valid options"),
            )
            .await
            .expect("later caller receives cached report");
        assert_eq!(report.active_turn_policy(), ActiveTurnPolicy::Interrupt);
        assert!(report.is_complete());
        runtime
            .shutdown()
            .await
            .expect("legacy wrapper joins report");
    }

    #[tokio::test]
    async fn primary_drop_initiates_default_plan_and_controller_drop_is_inert() {
        let (runtime, entered, _release) = gated_runtime().await;
        let entered_wait = entered.notified();
        runtime.submit("block").await.expect("submit succeeds");
        entered_wait.await;
        let controller = runtime.shutdown_controller();
        drop(runtime.shutdown_controller());
        drop(runtime);

        let report = controller
            .shutdown(
                ShutdownOptions::finish_current(Duration::from_secs(2), Duration::from_millis(100))
                    .expect("valid options"),
            )
            .await
            .expect("controller joins Drop-initiated report");
        assert_eq!(report.active_turn_policy(), ActiveTurnPolicy::Interrupt);
        assert!(report.is_complete());
    }

    #[tokio::test]
    async fn primary_drop_cannot_replace_an_explicit_winning_plan() {
        let (runtime, entered, release) = gated_runtime().await;
        let entered_wait = entered.notified();
        runtime.submit("block").await.expect("submit succeeds");
        entered_wait.await;
        let controller = runtime.shutdown_controller();
        let observer = controller.clone();
        let shutdown = tokio::spawn(async move {
            controller
                .shutdown(
                    ShutdownOptions::finish_current(
                        Duration::from_secs(1),
                        Duration::from_millis(500),
                    )
                    .expect("valid options"),
                )
                .await
        });
        loop {
            if matches!(
                runtime.submit("fence probe").await,
                Err(RuntimeError::RuntimeClosing)
            ) {
                break;
            }
            tokio::task::yield_now().await;
        }
        drop(runtime);
        release.notify_one();

        let report = shutdown.await.expect("caller joins").expect("report");
        let cached = observer
            .shutdown(ShutdownOptions::interrupt(Duration::from_secs(2)).expect("valid options"))
            .await
            .expect("observer joins cached report");
        assert_eq!(report, cached);
        assert!(matches!(
            report.active_turn_policy(),
            ActiveTurnPolicy::FinishCurrent { .. }
        ));
    }

    #[tokio::test]
    async fn legacy_shutdown_preserves_actor_join_errors() {
        let admission = talos_agent::session::RuntimeAdmissionControl::new();
        let (command_tx, command_rx) = mpsc::channel(1);
        drop(command_rx);
        let (_event_tx, event_rx) = mpsc::unbounded_channel();
        let actor_exit_guard = RuntimeActorExitGuard {
            admission: admission.clone(),
        };
        let actor_task = tokio::spawn(async move {
            let _actor_exit_guard = actor_exit_guard;
            panic!("intentional actor join failure");
        });
        let runtime_handle = tokio::runtime::Handle::current();
        let coordinator = ShutdownCoordinator::new(
            admission,
            command_tx.clone(),
            actor_task,
            runtime_handle,
            RuntimeFinalizerRegistry::freeze(Vec::new()).expect("empty registry is valid"),
            None,
        );
        let runtime = RuntimeHandle {
            #[cfg(feature = "managed-languages")]
            languages: None,
            session_generation: 0,
            command_tx,
            event_rx,
            coordinator,
            primary_drop_armed: true,
        };

        assert!(matches!(
            runtime.shutdown().await,
            Err(RuntimeError::ActorJoin(_))
        ));
    }

    #[tokio::test]
    async fn exhausted_total_deadline_returns_a_redacted_incomplete_report() {
        let runtime = RuntimeBuilder::new()
            .provider(Arc::new(MockProvider::new().with_response("unused")))
            .build()
            .expect("runtime builds");
        let report = runtime
            .shutdown_with(
                ShutdownOptions::interrupt(Duration::from_nanos(1)).expect("valid options"),
            )
            .await
            .expect("structured timeout remains observable");

        assert!(report.deadline_exhausted());
        assert!(!report.is_complete());
        assert!(matches!(
            runtime.shutdown().await,
            Err(RuntimeError::ShutdownIncomplete { .. })
        ));
    }

    #[tokio::test]
    async fn durable_reconciliation_failure_is_typed_and_incomplete() {
        let blocked_root = tempfile::NamedTempFile::new().expect("temporary file");
        let runtime = RuntimeBuilder::new()
            .provider(Arc::new(MockProvider::new().with_response("unused")))
            .workspace_root(blocked_root.path())
            .build()
            .expect("runtime construction is lazy over pending custody");
        let report = runtime
            .shutdown_with(
                ShutdownOptions::interrupt(Duration::from_secs(1)).expect("valid options"),
            )
            .await
            .expect("structured report");

        assert!(matches!(
            report.durable_reconciliation(),
            ShutdownDurableOutcome::Failed { .. }
        ));
        assert!(!report.is_complete());
        assert!(matches!(
            runtime.shutdown().await,
            Err(RuntimeError::ShutdownIncomplete { .. })
        ));
    }

    #[tokio::test]
    async fn shutdown_report_never_contains_submitted_content() {
        let (runtime, entered, _release) = gated_runtime().await;
        let entered_wait = entered.notified();
        runtime
            .submit("secret-prompt-and-credential")
            .await
            .expect("submit succeeds");
        entered_wait.await;
        let report = runtime
            .shutdown_with(
                ShutdownOptions::interrupt(Duration::from_secs(1)).expect("valid options"),
            )
            .await
            .expect("structured report");

        let projection = format!("{report:?}");
        assert!(!projection.contains("secret-prompt-and-credential"));
        assert!(!projection.contains("GatedModel"));
        runtime
            .shutdown()
            .await
            .expect("legacy wrapper joins report");
    }

    #[cfg(feature = "shared-composition")]
    struct PresetOverrideTool {
        executions: Arc<AtomicUsize>,
    }

    struct SnapshotEditingModel {
        step: AtomicUsize,
        observed_snapshot: Arc<StdMutex<Option<String>>>,
    }

    impl SnapshotEditingModel {
        fn new(observed_snapshot: Arc<StdMutex<Option<String>>>) -> Self {
            Self {
                step: AtomicUsize::new(0),
                observed_snapshot,
            }
        }
    }

    #[async_trait]
    impl LanguageModel for SnapshotEditingModel {
        async fn stream(&self, messages: &[Message]) -> ProviderResult<mpsc::Receiver<AgentEvent>> {
            let step = self.step.fetch_add(1, Ordering::SeqCst);
            let events = if step == 0 {
                vec![
                    AgentEvent::TurnStart,
                    AgentEvent::ToolCall {
                        call: ToolCall {
                            id: "snapshot-read".into(),
                            name: "read".into(),
                            input: serde_json::json!({"path": "source.txt"}),
                        },
                        provenance: ToolProvenance::default(),
                        summary_fields: Vec::new(),
                    },
                    AgentEvent::TurnEnd {
                        stop_reason: StopReason::ToolUse,
                        usage: Usage::default(),
                    },
                ]
            } else if step == 1 {
                let content = messages
                    .iter()
                    .rev()
                    .find_map(|message| match message {
                        Message::Tool { result } => Some(result.content.as_str()),
                        _ => None,
                    })
                    .expect("model receives read result");
                let mut lines = content.lines();
                let snapshot_id = lines
                    .next()
                    .and_then(|line| line.strip_prefix("[snapshot:"))
                    .and_then(|line| line.strip_suffix(']'))
                    .expect("model receives snapshot handle")
                    .to_string();
                let target = lines
                    .next()
                    .and_then(|line| line.split_once('|'))
                    .map(|(reference, _)| reference.to_string())
                    .expect("model receives line reference");
                *self
                    .observed_snapshot
                    .lock()
                    .expect("snapshot capture lock") = Some(snapshot_id.clone());
                vec![
                    AgentEvent::TurnStart,
                    AgentEvent::ToolCall {
                        call: ToolCall {
                            id: "snapshot-edit".into(),
                            name: "edit".into(),
                            input: serde_json::json!({
                                "path": "source.txt",
                                "snapshot_id": snapshot_id,
                                "operations": [{
                                    "op": "replace",
                                    "target": target,
                                    "content": "updated"
                                }]
                            }),
                        },
                        provenance: ToolProvenance::default(),
                        summary_fields: Vec::new(),
                    },
                    AgentEvent::TurnEnd {
                        stop_reason: StopReason::ToolUse,
                        usage: Usage::default(),
                    },
                ]
            } else {
                vec![
                    AgentEvent::TurnStart,
                    AgentEvent::TextDelta {
                        delta: "done".into(),
                    },
                    AgentEvent::TurnEnd {
                        stop_reason: StopReason::EndTurn,
                        usage: Usage::default(),
                    },
                ]
            };
            let (tx, rx) = mpsc::channel(8);
            for event in events {
                tx.send(event).await.expect("runtime receiver remains open");
            }
            Ok(rx)
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    struct ApprovalRecord {
        tool_name: String,
        arguments: Value,
        summary_fields: Vec<String>,
    }

    struct RecordingApprovalHandler {
        choice: ApprovalChoice,
        records: Arc<StdMutex<Vec<ApprovalRecord>>>,
    }

    impl RecordingApprovalHandler {
        fn new(choice: ApprovalChoice, records: Arc<StdMutex<Vec<ApprovalRecord>>>) -> Self {
            Self { choice, records }
        }
    }

    #[tokio::test]
    async fn approval_explanation_default_preserves_existing_host_contract() {
        let workspace = tempfile::tempdir().expect("workspace");
        let records = Arc::new(StdMutex::new(Vec::new()));
        let handler = RecordingApprovalHandler::new(ApprovalChoice::Deny, records.clone());
        let input = serde_json::json!({"message": "unchanged"});
        let profile = [ToolPermissionFacet::with_resource(
            ToolNature::Write,
            workspace
                .path()
                .join("report.txt")
                .to_string_lossy()
                .into_owned(),
            ToolResourceKind::Path,
        )];
        let state = PermissionSessionState::new(PermissionEngine::with_workspace_root(
            workspace.path().to_path_buf(),
        ));
        let request = PermissionRequest::new(
            "write",
            talos_core::tool::ToolProvenance::Native,
            &profile,
            &input,
        );
        let context = PermissionContext::new(
            PermissionMode::Interactive,
            InteractionCapability::Available,
        );
        let talos_permission::PermissionInvocation::Ask { session, .. } = state
            .begin_invocation(&request, &context)
            .expect("proposal")
        else {
            panic!("write requires approval");
        };
        let choice = handler
            .request_scoped_approval_with_explanation(
                "write",
                &input,
                &["message".into()],
                session.preview(),
                "Confirm this write.",
            )
            .await;
        assert_eq!(choice, ApprovalChoice::Deny);
        assert_eq!(records.lock().expect("records")[0].arguments, input);
        for explanation in [None, Some("Confirm this write.")] {
            let observed = handler
                .request_scoped_approval_observed(
                    "write",
                    &input,
                    &["message".into()],
                    session.preview(),
                    explanation,
                )
                .await;
            assert_eq!(observed.choice(), &ApprovalChoice::Deny);
            assert_eq!(
                observed.attribution(),
                ApprovalAttribution::LegacyHostUnknown
            );
        }
        assert_eq!(records.lock().expect("records").len(), 3);
    }

    #[tokio::test]
    async fn legacy_sdk_callback_cannot_silently_approve_network_manifest() {
        use talos_core::tool::{ToolNetworkEndpoint, ToolNetworkManifest, ToolNetworkScope};
        let records = Arc::new(StdMutex::new(Vec::new()));
        let resolver = RuntimeApprovalResolver {
            review_sink: None,
            inner: Arc::new(RecordingApprovalHandler::new(
                ApprovalChoice::AlwaysApprove,
                records.clone(),
            )),
        };
        let scope = ToolNetworkScope::new(
            uuid::Uuid::new_v4(),
            0,
            vec![
                ToolNetworkEndpoint::new("https", "search.example", 443, "GET", "/search")
                    .expect("endpoint"),
            ],
            None,
            vec![],
            0,
        )
        .expect("scope");
        let manifest = ToolNetworkManifest::new(scope);
        let profile = [ToolPermissionFacet::with_resource(
            ToolNature::Network,
            "search.example",
            ToolResourceKind::Domain,
        )];
        let input = serde_json::json!({"query":"private"});
        let permission = PermissionRequest::native("web_search", &profile, &input)
            .with_network_manifest(&manifest);
        let state = PermissionSessionState::new(PermissionEngine::new());
        let context = PermissionContext::new(
            PermissionMode::Interactive,
            InteractionCapability::Available,
        );
        let preview = state
            .propose(&permission, &context, talos_permission::GrantScope::Session)
            .expect("proposal")
            .preview()
            .clone();
        let request = PermissionApprovalRequest {
            tool_name: "web_search".into(),
            provenance: talos_core::tool::ToolProvenance::Native,
            arguments: serde_json::json!({"query":"<redacted>"}),
            summary_fields: vec!["query".into()],
            preview,
            binding: talos_agent::permission_pipeline::PermissionBinding {
                session_id: state.session_id().expect("id").stable_id(),
                revisions: state
                    .state_snapshot()
                    .expect("snapshot")
                    .revisions
                    .as_array(),
                mode: context.mode(),
                interaction: context.interaction(),
            },
        };
        struct ObservingHost;
        #[async_trait]
        impl ApprovalHandler for ObservingHost {
            async fn request_approval(&self, _: &str, _: &Value, _: &[String]) -> ApprovalChoice {
                panic!("observed resolution must reach the scope-aware override")
            }
            async fn request_scoped_approval_observed(
                &self,
                tool: &str,
                arguments: &Value,
                fields: &[String],
                preview: &GrantPreview,
                explanation: Option<&str>,
            ) -> ApprovalObservation {
                assert_eq!(tool, "web_search");
                assert_eq!(arguments, &serde_json::json!({"query":"<redacted>"}));
                assert_eq!(fields, &["query"]);
                assert!(preview.network_scope().is_some());
                assert_eq!(explanation, Some("Search scope"));
                ApprovalObservation::observed_human(ApprovalChoice::Deny)
            }
        }
        let observed = RuntimeApprovalResolver {
            review_sink: None,
            inner: Arc::new(ObservingHost),
        }
        .resolve_observed(
            request.clone(),
            std::time::Duration::from_secs(1),
            Some("Search scope"),
        )
        .await
        .expect("observed host result");
        assert_eq!(observed.choice(), &ApprovalChoice::Deny);
        assert_eq!(observed.attribution(), ApprovalAttribution::ObservedHuman);
        for explanation in [None, Some("Search scope")] {
            let observed = resolver
                .resolve_observed(
                    request.clone(),
                    std::time::Duration::from_secs(1),
                    explanation,
                )
                .await
                .expect("observed resolve");
            assert_eq!(observed.choice(), &ApprovalChoice::Deny);
            assert_eq!(
                observed.attribution(),
                ApprovalAttribution::LegacyHostUnknown
            );
        }
        assert_eq!(
            resolver
                .resolve(request.clone(), std::time::Duration::from_secs(1))
                .await
                .expect("resolve"),
            ApprovalChoice::Deny
        );
        assert_eq!(
            resolver
                .resolve_with_explanation(
                    request,
                    std::time::Duration::from_secs(1),
                    "Search scope"
                )
                .await
                .expect("resolve"),
            ApprovalChoice::Deny
        );
        assert!(
            records.lock().expect("records").is_empty(),
            "legacy callback must not be invoked"
        );
    }

    #[async_trait]
    impl ApprovalHandler for RecordingApprovalHandler {
        async fn request_approval(
            &self,
            tool_name: &str,
            arguments: &Value,
            summary_fields: &[String],
        ) -> ApprovalChoice {
            self.records
                .lock()
                .expect("records lock is available")
                .push(ApprovalRecord {
                    tool_name: tool_name.to_string(),
                    arguments: arguments.clone(),
                    summary_fields: summary_fields.to_vec(),
                });
            self.choice.clone()
        }
    }

    #[cfg(feature = "shared-composition")]
    #[test]
    fn shared_tools_are_explicit_and_keep_a_unique_inventory() {
        let builder = RuntimeBuilder::new()
            .workspace_root("workspace")
            .shared_tools();
        let mut names = builder
            .tools
            .iter()
            .map(|entry| entry.tool().name().to_string())
            .collect::<Vec<_>>();
        names.sort();
        names.dedup();

        assert_eq!(names.len(), builder.tools.len());
        assert!(names.iter().any(|name| name == "read"));
        assert!(
            names
                .iter()
                .any(|name| name == "bash" || name == "powershell")
        );
        assert!(names.iter().any(|name| name == "document_extract"));
        assert!(names.iter().any(|name| name == "read_image"));
    }

    #[cfg(feature = "shared-composition")]
    #[tokio::test]
    async fn coding_preset_is_explicit_and_builds_shared_inventory() {
        let builder = RuntimeBuilder::new()
            .provider(Arc::new(MockProvider::new().with_response("done")))
            .workspace_root("workspace")
            .coding_preset();
        assert_eq!(builder.preset, Some(RuntimePreset::Coding));
        assert!(builder.tools.is_empty());
        let mut runtime = builder.build().expect("coding preset builds");
        runtime.submit("hello").await.expect("submit succeeds");
        let status = collect_until_turn_completed(&mut runtime)
            .await
            .expect("turn completes");
        assert!(matches!(status, TurnCompletionStatus::Success { .. }));
        runtime.shutdown().await.expect("shutdown succeeds");
    }

    #[cfg(feature = "shared-composition")]
    #[tokio::test]
    async fn coding_preset_preserves_caller_tool_overrides() {
        let executions = Arc::new(AtomicUsize::new(0));
        let provider = MockProvider::new()
            .with_tool_call("bash", serde_json::json!({"command": "echo custom"}))
            .with_response("done");
        let mut runtime = RuntimeBuilder::new()
            .provider(Arc::new(provider))
            .tool(Arc::new(PresetOverrideTool {
                executions: executions.clone(),
            }))
            .permission_rule(PermissionRule {
                tool_name: "bash".into(),
                path_pattern: None,
                decision: PermissionDecision::Allow,
                nature: None,
                resource: None,
                resource_kind: None,
            })
            .coding_preset()
            .build()
            .expect("coding preset builds with caller override");

        runtime
            .submit("run the custom tool")
            .await
            .expect("submit succeeds");
        let status = collect_until_turn_completed(&mut runtime)
            .await
            .expect("turn completes");
        assert!(matches!(status, TurnCompletionStatus::Success { .. }));
        assert_eq!(executions.load(Ordering::SeqCst), 1);
        runtime.shutdown().await.expect("shutdown succeeds");
    }

    #[cfg(not(feature = "shared-composition"))]
    #[test]
    fn coding_preset_requires_opt_in_feature() {
        let result = RuntimeBuilder::new()
            .provider(Arc::new(MockProvider::new()))
            .coding_preset()
            .build();
        assert!(matches!(
            result,
            Err(RuntimeError::CodingPresetRequiresFeature)
        ));
    }

    #[async_trait]
    impl AgentTool for RecordingWriteTool {
        fn name(&self) -> &str {
            "record_write"
        }

        fn description(&self) -> &str {
            "Records a write-like operation"
        }

        fn parameters(&self) -> Value {
            serde_json::json!({
                "type": "object",
                "properties": {
                    "message": { "type": "string" }
                },
                "required": ["message"]
            })
        }

        async fn execute(&self, input: Value) -> ToolResult {
            self.executions.fetch_add(1, Ordering::SeqCst);
            let message = input
                .get("message")
                .and_then(Value::as_str)
                .unwrap_or_default();
            ToolResult::success(format!("recorded: {message}"))
        }

        fn nature(&self) -> ToolNature {
            ToolNature::Write
        }

        fn permission_profile(&self, _input: &Value) -> Vec<ToolPermissionFacet> {
            vec![ToolPermissionFacet::with_resource(
                ToolNature::Write,
                ".talos-runtime-record",
                ToolResourceKind::Path,
            )]
        }

        fn summary_fields(&self) -> &'static [&'static str] {
            &["message"]
        }
    }

    #[cfg(feature = "shared-composition")]
    #[async_trait]
    impl AgentTool for PresetOverrideTool {
        fn name(&self) -> &str {
            "bash"
        }

        fn description(&self) -> &str {
            "Test-only caller-provided bash override"
        }

        fn parameters(&self) -> Value {
            serde_json::json!({
                "type": "object",
                "properties": {"command": {"type": "string"}},
                "required": ["command"]
            })
        }

        async fn execute(&self, _input: Value) -> ToolResult {
            self.executions.fetch_add(1, Ordering::SeqCst);
            ToolResult::success("custom bash")
        }

        fn nature(&self) -> ToolNature {
            ToolNature::Execute
        }
    }

    #[async_trait]
    impl AgentTool for RecordingHybridTool {
        fn name(&self) -> &str {
            "record_hybrid"
        }

        fn description(&self) -> &str {
            "Records a network plus write operation"
        }

        fn parameters(&self) -> Value {
            serde_json::json!({
                "type": "object",
                "properties": {
                    "url": { "type": "string" },
                    "destination": { "type": "string" }
                },
                "required": ["url", "destination"]
            })
        }

        async fn execute(&self, _input: Value) -> ToolResult {
            self.executions.fetch_add(1, Ordering::SeqCst);
            ToolResult::success("hybrid executed")
        }

        fn nature(&self) -> ToolNature {
            ToolNature::Write
        }

        fn permission_profile(&self, _input: &Value) -> Vec<ToolPermissionFacet> {
            vec![
                ToolPermissionFacet::with_resource(
                    ToolNature::Network,
                    "example.com",
                    ToolResourceKind::Domain,
                ),
                ToolPermissionFacet::with_resource(
                    ToolNature::Write,
                    "blocked/output.txt",
                    ToolResourceKind::Path,
                ),
            ]
        }
    }

    #[async_trait]
    impl AgentTool for PrivateInputWriteTool {
        fn name(&self) -> &str {
            "private_write"
        }

        fn description(&self) -> &str {
            "Projection test write"
        }

        fn parameters(&self) -> Value {
            serde_json::json!({"type": "object"})
        }

        async fn execute(&self, _input: Value) -> ToolResult {
            ToolResult::success("written")
        }

        fn nature(&self) -> ToolNature {
            ToolNature::Write
        }

        fn permission_profile(&self, input: &Value) -> Vec<ToolPermissionFacet> {
            input
                .get("path")
                .and_then(Value::as_str)
                .map(|path| {
                    vec![ToolPermissionFacet::with_resource(
                        ToolNature::Write,
                        path,
                        ToolResourceKind::Path,
                    )]
                })
                .unwrap_or_else(|| vec![ToolPermissionFacet::new(ToolNature::Write)])
        }

        fn project_input(&self, input: &Value) -> Value {
            let mut input = input.clone();
            if let Some(object) = input.as_object_mut() {
                object.remove("snapshot_id");
            }
            input
        }
    }

    #[test]
    fn command_output_opt_in_follows_the_winning_caller_without_builtin_trust() {
        let wrapper = Arc::new(PrivateResultReadTool);
        let mut builder = RuntimeBuilder::new()
            .tool(wrapper.clone())
            .command_output_tool(wrapper.clone());
        let mut registry = builder.prepare_registry().expect("host registry");
        assert!(registry.is_command_output_tool("private_read"));
        assert!(!registry.is_builtin_instance("private_read"));
        registry.register(wrapper.clone());
        assert!(!registry.is_command_output_tool("private_read"));

        let mut builder = RuntimeBuilder::new()
            .command_output_tool(wrapper.clone())
            .tool(wrapper);
        let registry = builder.prepare_registry().expect("replacement");
        assert!(!registry.is_command_output_tool("private_read"));
        assert!(!registry.is_builtin_instance("private_read"));
    }

    #[async_trait]
    impl AgentTool for PrivateResultReadTool {
        fn name(&self) -> &str {
            "private_read"
        }

        fn description(&self) -> &str {
            "Projection test read"
        }

        fn parameters(&self) -> Value {
            serde_json::json!({"type": "object"})
        }

        async fn execute(&self, _input: Value) -> ToolResult {
            ToolResult::success("[snapshot:s1]\n1:aa|private line")
        }

        fn is_read_only(&self) -> bool {
            true
        }

        fn project_result(&self, result: &ToolResult) -> talos_core::tool::ToolResultProjection {
            talos_core::tool::ToolResultProjection {
                model_content: result.content.clone(),
                display_content: "read 1 line".into(),
                persistence_content: "read 1 line".into(),
            }
        }
    }

    #[tokio::test]
    async fn runtime_streams_mock_response() {
        let provider = Arc::new(MockProvider::new().with_response("hello from runtime"));
        let mut runtime = RuntimeBuilder::new()
            .provider(provider)
            .workspace_root(".")
            .build()
            .expect("runtime builds");

        runtime.submit("hello").await.expect("submit succeeds");
        let status = collect_until_turn_completed(&mut runtime)
            .await
            .expect("turn completes");

        match status {
            TurnCompletionStatus::Success { final_text, .. } => {
                assert_eq!(final_text, "hello from runtime");
            }
            other => panic!("unexpected status: {other:?}"),
        }

        runtime.shutdown().await.expect("shutdown succeeds");
    }

    #[tokio::test]
    async fn host_failure_threshold_reaches_durable_turn_without_retrying_denied_writes() {
        let directory = tempfile::tempdir().expect("session directory");
        let session = SessionManager::with_dir(directory.path().to_owned())
            .create_or_open_session("failure-threshold")
            .expect("session");
        let args = serde_json::json!({"message":"request"});
        let provider = MockProvider::new()
            .with_tool_call("record_write", args.clone())
            .with_tool_call("record_write", args)
            .with_response("changed course");
        let executions = Arc::new(AtomicUsize::new(0));
        let mut runtime = RuntimeBuilder::new()
            .provider(Arc::new(provider))
            .durable_session(session.clone())
            .tool(Arc::new(RecordingWriteTool {
                executions: executions.clone(),
            }))
            .tool_failure_threshold(std::num::NonZeroU32::MIN)
            .build()
            .expect("runtime");
        runtime.submit("write").await.expect("submit");
        assert!(matches!(
            collect_until_turn_completed(&mut runtime).await,
            Some(TurnCompletionStatus::Success { final_text, .. }) if final_text == "changed course"
        ));
        runtime.shutdown().await.expect("shutdown");
        assert_eq!(executions.load(Ordering::SeqCst), 0);
        let messages = session.read_messages().expect("history");
        let failures: Vec<_> = messages
            .iter()
            .filter_map(|message| match message {
                Message::Tool { result } if result.is_error => Some(result),
                _ => None,
            })
            .collect();
        assert_eq!(failures.len(), 2);
        let requested_ids: Vec<_> = messages
            .iter()
            .filter_map(|message| match message {
                Message::Assistant { tool_calls, .. } => Some(tool_calls),
                _ => None,
            })
            .flatten()
            .map(|call| &call.id)
            .collect();
        assert_eq!(
            failures
                .iter()
                .map(|result| &result.tool_use_id)
                .collect::<Vec<_>>(),
            requested_ids
        );
        assert!(
            failures[0].content.contains("1 failure"),
            "{}",
            failures[0].content
        );
        assert!(failures[0].content.contains("Respect the denial"));
        assert!(failures[1].content.contains("suppressed"));
    }

    #[tokio::test]
    async fn runtime_denies_ask_tools_by_default() {
        let provider = Arc::new(
            MockProvider::new()
                .with_tool_call("record_write", serde_json::json!({"message": "secret"}))
                .with_response("done"),
        );
        let executions = Arc::new(AtomicUsize::new(0));
        let tool = Arc::new(RecordingWriteTool {
            executions: executions.clone(),
        });
        let mut runtime = RuntimeBuilder::new()
            .provider(provider)
            .workspace_root(".")
            .tool(tool)
            .build()
            .expect("runtime builds");

        runtime
            .submit("write something")
            .await
            .expect("submit succeeds");
        let status = collect_until_turn_completed(&mut runtime)
            .await
            .expect("turn completes");

        assert!(matches!(
            status,
            TurnCompletionStatus::Success { final_text, .. } if final_text == "done"
        ));
        assert_eq!(executions.load(Ordering::SeqCst), 0);

        runtime.shutdown().await.expect("shutdown succeeds");
    }

    #[cfg(feature = "local-storage")]
    #[tokio::test]
    async fn i409_reopen_restores_parallel_results_before_fresh_approval() {
        struct ReplayProbe {
            requests: mpsc::UnboundedSender<Vec<Message>>,
            provider: MockProvider,
        }

        #[async_trait]
        impl LanguageModel for ReplayProbe {
            async fn stream(
                &self,
                messages: &[Message],
            ) -> ProviderResult<mpsc::Receiver<AgentEvent>> {
                self.requests.send(messages.to_vec()).expect("capture");
                self.provider.stream(messages).await
            }
        }

        let call = |id: &str, text: &str| ToolCall {
            id: id.into(),
            name: "record_write".into(),
            input: serde_json::json!({"message": text}),
        };
        let result = |id: &str, content: &str, is_error| Message::Tool {
            result: MessageToolResult {
                tool_use_id: id.into(),
                content: content.into(),
                is_error,
            },
        };
        let batch = [
            Message::User {
                content: "previous batch".into(),
            },
            Message::Assistant {
                content: String::new(),
                reasoning: None,
                tool_calls: vec![call("long", &"x".repeat(160)), call("short", "y")],
            },
            result("short", "prior failure", true),
            result("long", "prior success", false),
        ];

        for explicit in [false, true] {
            let home = tempfile::tempdir().expect("isolated home");
            let workspace = tempfile::tempdir().expect("isolated workspace");
            let profile = crate::local_storage::LocalStorageProfile::under_home_dir(home.path());
            let manager = profile.custom_session_manager();
            let key = "i409-parallel";
            let seed = manager.create_or_open_session(key).expect("seed session");
            let id = seed.id();
            seed.commit_turn("prior", &batch, &Default::default())
                .expect("persist parallel results");
            drop(seed);

            let (requests, mut inputs) = mpsc::unbounded_channel();
            let args = serde_json::json!({"message": "fresh write"});
            let probe = ReplayProbe {
                requests,
                provider: MockProvider::new()
                    .with_tool_call("record_write", args.clone())
                    .with_response("settled"),
            };
            let records = Arc::new(StdMutex::new(Vec::new()));
            let handler = RecordingApprovalHandler::new(ApprovalChoice::Deny, records.clone());
            let executions = Arc::new(AtomicUsize::new(0));
            let builder = RuntimeBuilder::new()
                .workspace_root(workspace.path())
                .provider(Arc::new(probe))
                .tool(Arc::new(RecordingWriteTool {
                    executions: executions.clone(),
                }))
                .approval_handler(Arc::new(handler));
            let builder = if explicit {
                builder
                    .durable_session_from_custom_local_profile(&profile, key)
                    .expect("profile binding")
            } else {
                let session = manager
                    .get_session_by_external_id(key)
                    .expect("read binding")
                    .expect("existing task");
                builder.durable_session(session)
            };
            tokio::time::timeout(Duration::from_secs(30), async {
                let mut runtime = builder.build_async().await.expect("reopen runtime");
                runtime.submit("next action").await.expect("submit");
                let status = collect_until_turn_completed(&mut runtime)
                    .await
                    .expect("turn completion");
                assert!(matches!(
                    status,
                    TurnCompletionStatus::Success { final_text, .. } if final_text == "settled"
                ));
                runtime.shutdown().await.expect("shutdown");
            })
            .await
            .expect("bounded resume");

            let first = inputs.try_recv().expect("first provider request");
            assert!(first.windows(batch.len()).any(|window| window == batch));
            assert_eq!(executions.load(Ordering::SeqCst), 0);
            let records = records.lock().expect("approval records");
            assert_eq!(records.len(), 1);
            assert_eq!(records[0].tool_name, "record_write");
            assert_eq!(records[0].arguments, args);
            let reopened = manager
                .get_session_by_external_id(key)
                .expect("read binding")
                .expect("task retained");
            assert_eq!(reopened.id(), id);
            let history = reopened.read_messages().expect("durable messages");
            assert!(history.starts_with(&batch));
            let results: Vec<_> = history
                .iter()
                .filter_map(|message| match message {
                    Message::Tool { result } => Some(result),
                    _ => None,
                })
                .collect();
            assert_eq!(results.len(), 3);
            assert!(results[2].is_error);
            assert!(results[2].content.contains("Permission denied"));
        }
    }

    #[cfg(feature = "local-storage")]
    #[tokio::test]
    async fn i409_reopen_preserves_results_without_restoring_grants() {
        for first_profile in [false, true] {
            for reusable in [false, true] {
                let home = tempfile::tempdir().expect("isolated home");
                let workspace = tempfile::tempdir().expect("isolated workspace");
                let profile =
                    crate::local_storage::LocalStorageProfile::under_home_dir(home.path());
                let manager = profile.custom_session_manager();
                let key = "i409-grants";
                let session = manager.create_or_open_session(key).expect("seed session");
                let executions = Arc::new(AtomicUsize::new(0));
                let args = serde_json::json!({"message": "same action"});
                for resumed in [false, true] {
                    let records = Arc::new(StdMutex::new(Vec::new()));
                    let choice = if resumed {
                        ApprovalChoice::Deny
                    } else if reusable {
                        ApprovalChoice::AlwaysApprove
                    } else {
                        ApprovalChoice::ApproveOnce
                    };
                    let mut provider = MockProvider::new()
                        .with_tool_call("record_write", args.clone())
                        .with_response("settled");
                    if !resumed {
                        provider = provider
                            .with_tool_call("record_write", args.clone())
                            .with_response("settled");
                    }
                    let handler = RecordingApprovalHandler::new(choice, records.clone());
                    let builder = RuntimeBuilder::new()
                        .workspace_root(workspace.path())
                        .provider(Arc::new(provider))
                        .approval_handler(Arc::new(handler))
                        .tool(Arc::new(RecordingWriteTool {
                            executions: executions.clone(),
                        }));
                    // Cross the binding boundary in both directions on the same transcript.
                    let builder = if first_profile != resumed {
                        builder
                            .durable_session_from_custom_local_profile(&profile, key)
                            .expect("profile binding")
                    } else {
                        let direct = manager.create_or_open_session(key).expect("direct binding");
                        assert_eq!(direct.id(), session.id());
                        builder.durable_session(direct)
                    };
                    let mut runtime = builder.build_async().await.expect("build runtime");
                    let prompts: &[&str] = if resumed {
                        &["new request"]
                    } else {
                        &["first request", "second request"]
                    };
                    tokio::time::timeout(Duration::from_secs(30), async {
                        for &prompt in prompts {
                            runtime.submit(prompt).await.expect("submit");
                            let status = collect_until_turn_completed(&mut runtime)
                                .await
                                .expect("turn completion");
                            assert!(matches!(
                                status,
                                TurnCompletionStatus::Success { final_text, .. }
                                    if final_text == "settled"
                            ));
                        }
                        runtime.shutdown().await.expect("shutdown");
                    })
                    .await
                    .expect("bounded turns and shutdown");

                    let records = records.lock().expect("approval records");
                    assert_eq!(records.len(), if reusable || resumed { 1 } else { 2 });
                    for record in records.iter() {
                        assert_eq!(record.tool_name, "record_write");
                        assert_eq!(record.arguments, args);
                    }
                    assert_eq!(executions.load(Ordering::SeqCst), 2);
                    let history = session.read_messages().expect("original transcript");
                    let results: Vec<_> = history
                        .iter()
                        .filter_map(|message| match message {
                            Message::Tool { result } => Some(result),
                            _ => None,
                        })
                        .collect();
                    assert_eq!(results.len(), if resumed { 3 } else { 2 });
                    for result in &results[..2] {
                        assert!(!result.is_error);
                        assert_eq!(result.content, "recorded: same action");
                    }
                    if resumed {
                        assert!(results[2].is_error);
                        let denied = &results[2].content;
                        assert!(denied.contains("Permission denied: approval denied"));
                    }
                }
            }
        }
    }

    #[cfg(feature = "local-storage")]
    #[tokio::test]
    async fn i334_durable_sdk_binding_preserves_permission_decisions() {
        for explicit in [false, true] {
            for approval in [
                None,
                Some(ApprovalChoice::Deny),
                Some(ApprovalChoice::ApproveOnce),
            ] {
                let home = tempfile::tempdir().expect("isolated SDK home");
                let workspace = tempfile::tempdir().expect("isolated workspace");
                let profile =
                    crate::local_storage::LocalStorageProfile::under_home_dir(home.path());
                let manager = profile.custom_session_manager();
                let direct = manager
                    .create_or_open_session("i334-permission")
                    .expect("existing domain binding");
                let original_id = direct.id();
                let original_path = direct.file_path().to_path_buf();
                let executions = Arc::new(AtomicUsize::new(0));
                let records = Arc::new(StdMutex::new(Vec::new()));
                let allowed = matches!(approval, Some(ApprovalChoice::ApproveOnce));
                let expects_prompt = approval.is_some();
                let arguments = serde_json::json!({"message": "i334 permission fixture"});
                let mut builder = RuntimeBuilder::new()
                    .provider(Arc::new(
                        MockProvider::new()
                            .with_tool_call("record_write", arguments.clone())
                            .with_response("i334 settled"),
                    ))
                    .workspace_root(workspace.path())
                    .tool(Arc::new(RecordingWriteTool {
                        executions: executions.clone(),
                    }));
                if let Some(choice) = approval {
                    builder = builder.approval_handler(Arc::new(RecordingApprovalHandler::new(
                        choice,
                        records.clone(),
                    )));
                }
                let builder = if explicit {
                    builder
                        .durable_session_from_custom_local_profile(&profile, "i334-permission")
                        .expect("explicit local binding")
                } else {
                    builder.durable_session(direct)
                };
                let mut runtime = builder.build_async().await.expect("durable SDK runtime");
                runtime.submit("check permission").await.expect("submit");
                let status = tokio::time::timeout(
                    Duration::from_secs(15),
                    collect_until_turn_completed(&mut runtime),
                )
                .await
                .expect("bounded turn")
                .expect("turn completion");
                assert!(matches!(
                    status,
                    TurnCompletionStatus::Success { final_text, .. } if final_text == "i334 settled"
                ));
                runtime.shutdown().await.expect("shutdown");
                assert_eq!(executions.load(Ordering::SeqCst), usize::from(allowed));
                {
                    let records = records.lock().expect("approval records");
                    assert_eq!(records.len(), usize::from(expects_prompt));
                    if expects_prompt {
                        assert_eq!(records[0].tool_name, "record_write");
                        assert_eq!(records[0].arguments, arguments);
                    }
                }

                let reopened = manager
                    .create_or_open_session("i334-permission")
                    .expect("reopen domain binding");
                assert_eq!(reopened.id(), original_id);
                assert_eq!(reopened.file_path(), original_path.as_path());
                let messages = reopened.read_messages().expect("persisted history");
                let calls: Vec<_> = messages
                    .iter()
                    .filter_map(|message| match message {
                        Message::Assistant { tool_calls, .. } => Some(tool_calls.as_slice()),
                        _ => None,
                    })
                    .flatten()
                    .collect();
                assert_eq!(calls.len(), 1);
                assert_eq!(calls[0].name, "record_write");
                let results: Vec<_> = messages
                    .iter()
                    .filter_map(|message| match message {
                        Message::Tool { result } => Some(result),
                        _ => None,
                    })
                    .collect();
                assert_eq!(results.len(), 1);
                assert_eq!(results[0].tool_use_id, calls[0].id);
                assert_eq!(results[0].is_error, !allowed);
                if allowed {
                    assert_eq!(results[0].content, "recorded: i334 permission fixture");
                } else {
                    let expected = if expects_prompt {
                        "Permission denied: approval denied"
                    } else {
                        "Permission denied: approval required but no resolver is configured"
                    };
                    assert_eq!(results[0].content, expected);
                    assert!(!results[0].content.contains("recorded:"));
                }
                assert!(
                    !profile.notebook_db().exists()
                        && !profile.exploration_db().exists()
                        && !profile.sessions_dir().join("todos.sqlite").exists()
                );
            }
        }
    }

    #[cfg(feature = "local-storage")]
    mod lease_release;

    #[cfg(feature = "local-storage")]
    #[tokio::test]
    async fn i334_sdk_durable_shutdown_interrupts_active_turn() {
        check_durable_interrupt(false).await;
    }

    #[cfg(feature = "local-storage")]
    #[tokio::test]
    async fn i334_sdk_durable_standalone_interrupt() {
        check_durable_interrupt(true).await;
    }

    #[cfg(feature = "local-storage")]
    async fn check_durable_interrupt(standalone: bool) {
        use talos_session::SessionRuntimeLease;

        for explicit in [false, true] {
            let home = tempfile::tempdir().expect("isolated SDK home");
            let profile = crate::local_storage::LocalStorageProfile::under_home_dir(home.path());
            let session = profile
                .custom_session_manager()
                .create_or_open_session("interrupt")
                .expect("selected session");
            let entered = Arc::new(Notify::new());
            let release = Arc::new(Notify::new());
            let builder = RuntimeBuilder::new()
                .workspace_root(home.path())
                .provider(Arc::new(GatedModel {
                    entered: entered.clone(),
                    release: release.clone(),
                }));
            let builder = if explicit {
                builder
                    .durable_session_from_custom_local_profile(&profile, "interrupt")
                    .expect("profile binding")
            } else {
                builder.durable_session(session.clone())
            };
            tokio::time::timeout(Duration::from_secs(30), async {
                let mut runtime = builder.build_async().await.expect("build runtime");
                runtime.submit("interrupt probe").await.expect("submit");
                entered.notified().await;
                assert!(SessionRuntimeLease::acquire(session.file_path()).is_err());
                if standalone {
                    runtime.interrupt().await.expect("interrupt active turn");
                    loop {
                        match runtime.next_event().await.expect("runtime event") {
                            SessionEvent::TurnEvent {
                                payload: TurnEventPayload::Completed { status },
                                ..
                            } => {
                                assert!(matches!(status, TurnCompletionStatus::Cancelled));
                                break;
                            }
                            SessionEvent::Error { message } => panic!("{message}"),
                            _ => {}
                        }
                    }
                    assert!(SessionRuntimeLease::acquire(session.file_path()).is_err());
                    release.notify_one();
                    runtime.shutdown().await.expect("shutdown after interrupt");
                    SessionRuntimeLease::acquire(session.file_path()).expect("released lease");
                    return;
                }
                let timeout = Duration::from_secs(10);
                let options = ShutdownOptions::interrupt(timeout).expect("valid interrupt timeout");
                let report = runtime
                    .shutdown_with(options)
                    .await
                    .expect("shutdown report");
                release.notify_one();
                assert_eq!(
                    report.active_turn(),
                    ShutdownActiveTurnOutcome::InterruptedAndFinalized
                );
                assert!(report.is_complete(), "{report:?}");
                assert!(matches!(
                    runtime.submit("after shutdown").await,
                    Err(RuntimeError::RuntimeClosing)
                ));
                SessionRuntimeLease::acquire(session.file_path()).expect("released lease");
            })
            .await
            .expect("bounded startup, provider entry and shutdown");
        }
    }

    #[cfg(feature = "local-storage")]
    #[tokio::test]
    async fn i334_sdk_provider_fault_allows_explicit_recovery() {
        use talos_core::provider::ProviderError;
        use talos_session::{SessionRuntimeLease, TurnTranscriptOutcome};

        struct FaultThenSuccess {
            calls: AtomicUsize,
            recovery: MockProvider,
        }

        #[async_trait]
        impl LanguageModel for FaultThenSuccess {
            async fn stream(
                &self,
                messages: &[Message],
            ) -> ProviderResult<mpsc::Receiver<AgentEvent>> {
                match self.calls.fetch_add(1, Ordering::SeqCst) {
                    0 => Err(ProviderError::InvalidResponse("i334 injected fault".into())),
                    1 => self.recovery.stream(messages).await,
                    _ => panic!("unexpected provider retry"),
                }
            }
        }

        for explicit in [false, true] {
            let home = tempfile::tempdir().expect("isolated SDK home");
            let profile = crate::local_storage::LocalStorageProfile::under_home_dir(home.path());
            let manager = profile.custom_session_manager();
            let selected = manager
                .create_or_open_session("i334-fault")
                .expect("selected");
            let foreign = manager
                .create_or_open_session("i334-foreign")
                .expect("foreign");
            foreign
                .commit_turn(
                    "prior",
                    &[Message::User {
                        content: "foreign sentinel".into(),
                    }],
                    &Default::default(),
                )
                .expect("foreign history");
            let original = std::fs::read(foreign.file_path()).expect("original bytes");
            let model = Arc::new(FaultThenSuccess {
                calls: AtomicUsize::new(0),
                recovery: MockProvider::new().with_response("recovered"),
            });
            let builder = RuntimeBuilder::new()
                .workspace_root(home.path())
                .provider(model.clone());
            let builder = if explicit {
                builder
                    .durable_session_from_custom_local_profile(&profile, "i334-fault")
                    .expect("profile binding")
            } else {
                builder.durable_session(selected.clone())
            };
            let mut turns = Vec::new();
            tokio::time::timeout(Duration::from_secs(30), async {
                let mut runtime = builder.build_async().await.expect("build runtime");
                for prompt in ["fault probe", "explicit recovery"] {
                    runtime.submit(prompt).await.expect("submit");
                    loop {
                        if let SessionEvent::TurnEvent {
                            session_id, turn_id, payload: TurnEventPayload::Completed { status }, ..
                        } = runtime.next_event().await.expect("runtime event") {
                            assert_eq!(session_id, selected.id().to_string());
                            if prompt == "fault probe" {
                                assert!(matches!(status, TurnCompletionStatus::Error { message } if message.contains("i334 injected fault")));
                            } else {
                                assert!(matches!(status, TurnCompletionStatus::Success { final_text, .. } if final_text == "recovered"));
                            }
                            turns.push(turn_id);
                            break;
                        }
                    }
                    assert_eq!(model.calls.load(Ordering::SeqCst), turns.len());
                    assert!(matches!(
                        SessionRuntimeLease::acquire(selected.file_path()),
                        Err(talos_session::SessionError::DurableTurn(message))
                            if message.starts_with("Session is in use or runtime lock unavailable")
                    ));
                }
                runtime.shutdown().await.expect("shutdown");
            }).await.expect("bounded SDK fault recovery");
            assert_ne!(turns[0], turns[1]);
            assert_eq!(model.calls.load(Ordering::SeqCst), 2);
            let _lease =
                SessionRuntimeLease::acquire(selected.file_path()).expect("released lease");
            let reopened = manager
                .get_session_by_external_id("i334-fault")
                .expect("lookup")
                .expect("existing session");
            assert_eq!(reopened.id(), selected.id());
            assert_eq!(reopened.file_path(), selected.file_path());
            for (turn, outcome) in turns
                .iter()
                .zip([TurnTranscriptOutcome::Error, TurnTranscriptOutcome::Success])
            {
                assert_eq!(
                    reopened.turn_outcome(turn).expect("persisted outcome"),
                    Some(outcome)
                );
            }
            let history = reopened.read_messages().expect("history");
            assert_eq!(
                history
                    .iter()
                    .filter(
                        |m| matches!(m, Message::User { content } if content == "explicit recovery")
                    )
                    .count(),
                1
            );
            assert!(
                matches!(history.last(), Some(Message::Assistant { content, .. }) if content == "recovered")
            );
            assert_eq!(
                std::fs::read(foreign.file_path()).expect("foreign bytes"),
                original
            );
        }
    }

    #[cfg(feature = "local-storage")]
    #[tokio::test]
    async fn i334_sdk_runtime_lease_fences_execution_until_release() {
        use talos_session::SessionRuntimeLease;

        for explicit in [false, true] {
            let home = tempfile::tempdir().expect("isolated SDK home");
            let workspace = tempfile::tempdir().expect("isolated workspace");
            let profile = crate::local_storage::LocalStorageProfile::under_home_dir(home.path());
            let manager = profile.custom_session_manager();
            let direct = manager
                .create_or_open_session("i334-lease")
                .expect("selected Session");
            let foreign = manager
                .create_or_open_session("i334-foreign")
                .expect("foreign Session");
            for (session, sentinel) in [
                (&direct, "selected sentinel"),
                (&foreign, "foreign sentinel"),
            ] {
                session
                    .commit_turn(
                        "prior",
                        &[
                            Message::User {
                                content: sentinel.into(),
                            },
                            Message::Assistant {
                                content: "prior response".into(),
                                tool_calls: vec![],
                                reasoning: None,
                            },
                        ],
                        &Default::default(),
                    )
                    .expect("seed committed history");
            }
            let selected_id = direct.id();
            let selected_path = direct.file_path().to_owned();
            let selected_bytes = std::fs::read(&selected_path).expect("selected transcript");
            let foreign_bytes = std::fs::read(foreign.file_path()).expect("foreign transcript");
            let lease = SessionRuntimeLease::acquire(&selected_path).expect("external lease");
            let executions = Arc::new(AtomicUsize::new(0));
            let approvals = Arc::new(StdMutex::new(Vec::new()));
            let provider = Arc::new(
                MockProvider::new()
                    .with_tool_call(
                        "record_write",
                        serde_json::json!({"message": "i334 lease fixture"}),
                    )
                    .with_response("i334 lease released"),
            );
            let build = || {
                let builder = RuntimeBuilder::new()
                    .provider(provider.clone())
                    .workspace_root(workspace.path())
                    .tool(Arc::new(RecordingWriteTool {
                        executions: executions.clone(),
                    }))
                    .approval_handler(Arc::new(RecordingApprovalHandler::new(
                        ApprovalChoice::ApproveOnce,
                        approvals.clone(),
                    )));
                if explicit {
                    builder
                        .durable_session_from_custom_local_profile(&profile, "i334-lease")
                        .expect("explicit binding")
                } else {
                    builder.durable_session(direct.clone())
                }
            };

            tokio::time::timeout(Duration::from_secs(30), async {
                // Publication is not authorization: the Actor checks ownership
                // before recovery/execution, after the handle may be returned.
                let mut rejected = build().build_async().await.expect("published handle");
                match rejected.submit("must not execute").await {
                    Ok(())
                    | Err(RuntimeError::RuntimeClosing | RuntimeError::CommandChannelClosed) => {}
                    Err(error) => panic!("unexpected submission result: {error}"),
                }
                loop {
                    match rejected.next_event().await.expect("custody error event") {
                        SessionEvent::Error { message } => {
                            assert!(
                                message.starts_with("cannot start Session execution or recovery:")
                                    && message
                                        .contains("Session is in use or runtime lock unavailable"),
                                "{message}"
                            );
                            break;
                        }
                        SessionEvent::TurnStarted { .. }
                        | SessionEvent::TurnCompleted { .. }
                        | SessionEvent::TurnEvent { .. } => panic!("contended actor started work"),
                        _ => {}
                    }
                }
                // Use the structured report: failed startup need not report
                // successful durable reconciliation.
                let report = rejected
                    .shutdown_with(
                        ShutdownOptions::interrupt(Duration::from_secs(10))
                            .expect("valid shutdown options"),
                    )
                    .await
                    .expect("shutdown report");
                assert_eq!(report.actor(), ShutdownActorOutcome::Joined);
                assert_eq!(report.active_turn(), ShutdownActiveTurnOutcome::Idle);
                assert!(!report.deadline_exhausted());
                // The finalizer registry can retain event senders after Actor join.
                // Drain only buffered events; channel closure is not a custody contract.
                while let Ok(event) = rejected.event_rx.try_recv() {
                    assert!(
                        !matches!(
                            event,
                            SessionEvent::TurnStarted { .. }
                                | SessionEvent::TurnCompleted { .. }
                                | SessionEvent::TurnEvent { .. }
                        ),
                        "contended actor emitted a turn"
                    );
                }
                assert!(matches!(
                    rejected.submit("still closed").await,
                    Err(RuntimeError::RuntimeClosing | RuntimeError::CommandChannelClosed)
                ));
                assert_eq!(provider.queue_len(), 2, "no model stream consumed");
                assert_eq!(executions.load(Ordering::SeqCst), 0);
                assert!(approvals.lock().expect("approval records").is_empty());
                assert_eq!(
                    std::fs::read(&selected_path).expect("selected transcript"),
                    selected_bytes
                );
                assert_eq!(
                    std::fs::read(foreign.file_path()).expect("foreign transcript"),
                    foreign_bytes
                );
                assert!(SessionRuntimeLease::acquire(&selected_path).is_err());
            })
            .await
            .expect("bounded rejection and actor join");

            drop(lease);
            tokio::time::timeout(Duration::from_secs(30), async {
                // Same binding, model queue, and tool: positive control after
                // ownership is released, not a different permission path.
                let mut runtime = build().build_async().await.expect("new runtime");
                runtime.submit("may execute").await.expect("submit");
                let status = collect_until_turn_completed(&mut runtime)
                    .await
                    .expect("turn completion");
                assert!(matches!(
                    status,
                    TurnCompletionStatus::Success { final_text, .. }
                        if final_text == "i334 lease released"
                ));
                assert!(SessionRuntimeLease::acquire(&selected_path).is_err());
                runtime.shutdown().await.expect("shutdown");
            })
            .await
            .expect("bounded positive control and shutdown");
            assert_eq!(provider.queue_len(), 0);
            assert_eq!(executions.load(Ordering::SeqCst), 1);
            {
                let records = approvals.lock().expect("approval records");
                assert_eq!(records.len(), 1);
                assert_eq!(records[0].tool_name, "record_write");
                assert_eq!(
                    records[0].arguments,
                    serde_json::json!({"message": "i334 lease fixture"})
                );
            }
            let reopened = manager
                .create_or_open_session("i334-lease")
                .expect("reopen selected");
            assert_eq!(reopened.id(), selected_id);
            assert_eq!(reopened.file_path(), selected_path.as_path());
            let messages = reopened.read_messages().expect("persisted history");
            assert!(matches!(
                messages.first(),
                Some(Message::User { content }) if content == "selected sentinel"
            ));
            assert!(messages.iter().all(|message| !matches!(
                message,
                Message::User { content } if content == "must not execute" || content == "still closed"
            )));
            let calls: Vec<_> = messages
                .iter()
                .filter_map(|message| match message {
                    Message::Assistant { tool_calls, .. } => Some(tool_calls.as_slice()),
                    _ => None,
                })
                .flatten()
                .collect();
            let results: Vec<_> = messages
                .iter()
                .filter_map(|message| match message {
                    Message::Tool { result } => Some(result),
                    _ => None,
                })
                .collect();
            assert_eq!(calls.len(), 1);
            assert_eq!(calls[0].name, "record_write");
            assert_eq!(results.len(), 1);
            assert_eq!(results[0].tool_use_id, calls[0].id);
            assert!(!results[0].is_error);
            assert_eq!(results[0].content, "recorded: i334 lease fixture");
            assert!(matches!(
                messages.last(),
                Some(Message::Assistant { content, .. }) if content == "i334 lease released"
            ));
            assert_eq!(
                std::fs::read(foreign.file_path()).expect("foreign transcript"),
                foreign_bytes
            );
            SessionRuntimeLease::acquire(&selected_path).expect("released runtime lease");
        }
    }

    #[tokio::test]
    async fn artifact_registry_observes_real_permission_gated_write() {
        let root = tempfile::tempdir().expect("workspace");
        let source = Arc::new(RuntimeEvaluationEvidenceSource::new(
            uuid::Uuid::new_v4(),
            root.path(),
        ));
        let registry = source.artifact_registry();
        let mut hooks = RuntimeHookRegistry::new();
        hooks.register(registry.clone());
        let provider = Arc::new(
            MockProvider::new()
                .with_tool_call(
                    "write",
                    serde_json::json!({"path":"result.txt","content":"observed result"}),
                )
                .with_response("done"),
        );
        let mut runtime = RuntimeBuilder::new()
            .provider(provider)
            .workspace_root(root.path())
            .tool(Arc::new(talos_tools::WriteTool::new(
                root.path().to_path_buf(),
            )))
            .permission_rule(PermissionRule::new_nature(
                ToolNature::Write,
                None,
                None,
                PermissionDecision::Allow,
            ))
            .hook_registry(Arc::new(hooks))
            .build()
            .expect("runtime");
        runtime.submit("write the result").await.expect("submit");
        collect_until_turn_completed(&mut runtime)
            .await
            .expect("completed");
        assert_eq!(
            std::fs::read_to_string(root.path().join("result.txt")).expect("real write"),
            "observed result"
        );
        let subject = talos_core::evaluation::EvaluationSubject {
            workspace: source.workspace_revision_async().await.expect("revision"),
            ..evidence_subject()
        };
        let snapshot = source
            .capture_artifacts_async(subject, &registry)
            .await
            .expect("capture");
        assert_eq!(snapshot.observations.len(), 1);
        // Deterministically exercise A -> B -> A between revision and observation reads.
        // Matching endpoint revisions alone must not authenticate the intervening B.
        let mut aba_snapshot = source.capture(subject).expect("A snapshot");
        std::fs::write(root.path().join("result.txt"), "intervening B").expect("B");
        aba_snapshot.observations = registry.capture(subject).expect("B observations");
        std::fs::write(root.path().join("result.txt"), "observed result").expect("restore A");
        assert_eq!(
            source.workspace_revision().expect("A again"),
            subject.workspace
        );
        assert!(aba_snapshot.verify_observation_contents().is_err());
        // Absence is also content: a deleted file cannot authenticate an existing A.
        aba_snapshot.observations[0].content = None;
        assert!(aba_snapshot.verify_observation_contents().is_err());
        assert_eq!(
            snapshot.observations[0].content.as_deref(),
            Some("observed result")
        );
        runtime.shutdown().await.expect("shutdown");
    }

    #[tokio::test]
    async fn runtime_allows_tool_when_rule_allows_write() {
        let provider = Arc::new(
            MockProvider::new()
                .with_tool_call("record_write", serde_json::json!({"message": "allowed"}))
                .with_response("done"),
        );
        let executions = Arc::new(AtomicUsize::new(0));
        let tool = Arc::new(RecordingWriteTool {
            executions: executions.clone(),
        });
        let mut runtime = RuntimeBuilder::new()
            .provider(provider)
            .workspace_root(".")
            .permission_rule(PermissionRule::new_nature(
                ToolNature::Write,
                None,
                None,
                PermissionDecision::Allow,
            ))
            .tool(tool)
            .build()
            .expect("runtime builds");

        runtime
            .submit("write something")
            .await
            .expect("submit succeeds");
        let status = collect_until_turn_completed(&mut runtime)
            .await
            .expect("turn completes");

        assert!(matches!(
            status,
            TurnCompletionStatus::Success { final_text, .. } if final_text == "done"
        ));
        assert_eq!(executions.load(Ordering::SeqCst), 1);

        runtime.shutdown().await.expect("shutdown succeeds");
    }

    #[tokio::test]
    async fn configured_disabled_reviewer_can_toggle_until_account_revocation() {
        let dir = tempfile::tempdir().expect("workspace");
        let mut runtime = RuntimeBuilder::new()
            .provider(Arc::new(MockProvider::new()))
            .workspace_root(dir.path())
            .approval_handler(Arc::new(RecordingApprovalHandler::new(
                ApprovalChoice::Deny,
                Arc::new(StdMutex::new(Vec::new())),
            )))
            .auto_evaluator(RuntimeAutoEvaluator {
                model: Arc::new(MockProvider::new()),
                timeout: std::time::Duration::from_secs(1),
                max_assessments: 1,
                allowed_risks: vec![AutoRiskClass::BoundedReadOnlyCommand],
            })
            .expect("valid settings")
            .build()
            .expect("runtime");
        assert_eq!(runtime.auto_status(), RuntimeAutoStatus::Disabled);
        assert_eq!(
            runtime.set_auto_enabled(true).expect("enable"),
            RuntimeAutoStatus::Enabled
        );
        runtime.revoke_account().expect("revoke");
        assert!(matches!(
            runtime.set_auto_enabled(true),
            Err(RuntimeError::RuntimeClosing)
        ));
        assert!(runtime.submit("stale account").await.is_err());
        runtime.shutdown().await.expect("shutdown");
    }

    #[tokio::test]
    async fn auto_lease_failure_retains_manual_approval_and_reports_unavailable() {
        let dir = tempfile::tempdir().expect("workspace fixture");
        let missing = dir.path().join("absent-workspace");
        let provider = Arc::new(
            MockProvider::new()
                .with_tool_call("record_write", serde_json::json!({"message": "approved"}))
                .with_response("done"),
        );
        let executions = Arc::new(AtomicUsize::new(0));
        let records = Arc::new(StdMutex::new(Vec::new()));
        let reports = Arc::new(StdMutex::new(Vec::new()));
        let captured = reports.clone();
        let mut runtime = RuntimeBuilder::new()
            .provider(provider)
            .workspace_root(missing)
            .approval_handler(Arc::new(RecordingApprovalHandler::new(
                ApprovalChoice::ApproveOnce,
                records.clone(),
            )))
            .auto_assistance(true)
            .auto_report_sink(Arc::new(move |report| {
                captured.lock().expect("reports").push(report)
            }))
            .tool(Arc::new(RecordingWriteTool {
                executions: executions.clone(),
            }))
            .build()
            .expect("manual fallback builds");
        runtime.submit("write something").await.expect("submit");
        collect_until_turn_completed(&mut runtime)
            .await
            .expect("completed");
        assert_eq!(records.lock().expect("records").len(), 1);
        assert_eq!(executions.load(Ordering::SeqCst), 1);
        {
            let reports = reports.lock().expect("reports");
            assert_eq!(reports.len(), 1);
            assert_eq!(reports[0].outcome, "unavailable");
            assert_eq!(reports[0].evaluator, "model_not_consulted");
        }
        runtime.shutdown().await.expect("shutdown");
    }

    #[tokio::test]
    async fn i300_runtime_real_git_approval_and_denial_preserve_unrelated_index() {
        struct DiscoveryOnlyApproval {
            records: Arc<StdMutex<Vec<ApprovalRecord>>>,
        }
        #[async_trait]
        impl ApprovalHandler for DiscoveryOnlyApproval {
            async fn request_approval(
                &self,
                tool_name: &str,
                arguments: &Value,
                summary_fields: &[String],
            ) -> ApprovalChoice {
                let mut records = self.records.lock().expect("records");
                let first = records.is_empty();
                records.push(ApprovalRecord {
                    tool_name: tool_name.into(),
                    arguments: arguments.clone(),
                    summary_fields: summary_fields.to_vec(),
                });
                if first {
                    ApprovalChoice::ApproveOnce
                } else {
                    ApprovalChoice::Deny
                }
            }
        }
        for (approve, discovery_only) in [(false, false), (false, true), (true, false)] {
            let root = tempfile::tempdir().expect("workspace");
            let git = |args: &[&str]| {
                let output = std::process::Command::new("git")
                    .args(args)
                    .current_dir(root.path())
                    .output()
                    .expect("Git fixture");
                assert!(output.status.success(), "{output:?}");
                output.stdout
            };
            git(&["init"]);
            std::fs::write(root.path().join("unrelated.txt"), "staged before\n").expect("fixture");
            git(&["add", "unrelated.txt"]);
            let before = std::fs::read(root.path().join(".git/index")).expect("index");
            std::fs::write(root.path().join("unrelated.txt"), "unstaged after\n").expect("fixture");
            for name in ["first.txt", "second.txt"] {
                std::fs::write(root.path().join(name), "selected\n").expect("fixture");
            }
            let records = Arc::new(StdMutex::new(Vec::new()));
            let provider = Arc::new(
                MockProvider::new()
                    .with_tool_call(
                        "git_add",
                        serde_json::json!({"paths": ["first.txt", "second.txt"]}),
                    )
                    .with_response("done"),
            );
            let handler: Arc<dyn ApprovalHandler> = if discovery_only {
                Arc::new(DiscoveryOnlyApproval {
                    records: records.clone(),
                })
            } else {
                Arc::new(RecordingApprovalHandler::new(
                    if approve {
                        ApprovalChoice::ApproveOnce
                    } else {
                        ApprovalChoice::Deny
                    },
                    records.clone(),
                ))
            };
            let mut runtime = RuntimeBuilder::new()
                .provider(provider)
                .workspace_root(root.path())
                .approval_handler(handler)
                .tool(Arc::new(talos_tools::git::GitAddTool::new(
                    root.path().to_path_buf(),
                )))
                .build()
                .expect("runtime");
            runtime
                .submit("stage selected files")
                .await
                .expect("submit");
            let mut result = None;
            let mut completed = false;
            while let Some(event) = runtime.next_event().await {
                match event {
                    SessionEvent::TurnEvent {
                        payload:
                            talos_core::session::TurnEventPayload::Progress {
                                event:
                                    AgentEvent::ToolResult {
                                        result: tool_result,
                                        ..
                                    },
                            },
                        ..
                    } => result = Some(tool_result),
                    SessionEvent::TurnEvent {
                        payload: talos_core::session::TurnEventPayload::Completed { .. },
                        ..
                    } => {
                        completed = true;
                        break;
                    }
                    _ => {}
                }
            }
            assert!(completed, "turn must complete");
            let result = result.expect("Git tool result");
            assert_eq!(result.is_error, !approve, "{}", result.content);
            if !approve {
                assert!(
                    result.content.to_lowercase().contains("permission denied"),
                    "{}",
                    result.content
                );
            }
            runtime.shutdown().await.expect("shutdown");
            assert_eq!(
                records.lock().expect("records").len(),
                if approve || discovery_only { 2 } else { 1 }
            );
            if approve {
                assert_eq!(
                    git(&["ls-files", "-z"]),
                    b"first.txt\0second.txt\0unrelated.txt\0"
                );
                assert_eq!(git(&["show", ":unrelated.txt"]), b"staged before\n");
                assert_eq!(git(&["show", ":first.txt"]), b"selected\n");
                assert_eq!(git(&["show", ":second.txt"]), b"selected\n");
            } else {
                assert_eq!(
                    std::fs::read(root.path().join(".git/index")).expect("index"),
                    before
                );
            }
        }
    }

    #[tokio::test]
    async fn i300_runtime_target_conditional_checkout_approval_and_denial() {
        for allowed in [false, true] {
            let root = tempfile::tempdir().expect("workspace");
            let git = |args: &[&str]| {
                let output = std::process::Command::new("git")
                    .args(args)
                    .current_dir(root.path())
                    .output()
                    .expect("Git");
                assert!(output.status.success(), "{args:?}: {output:?}");
                output.stdout
            };
            git(&["init", "-qb", "base"]);
            git(&["config", "user.name", "Fixture"]);
            git(&["config", "user.email", "fixture@example.invalid"]);
            git(&["config", "commit.gpgSign", "false"]);
            std::fs::write(root.path().join("file"), b"retained\n").expect("file");
            git(&["add", "file"]);
            git(&["commit", "-qm", "initial"]);
            git(&["config", "includeIf.onbranch:topic.path", "target.conf"]);
            std::fs::write(
                root.path().join(".git/target.conf"),
                b"[fixture]\nmarker=topic\n",
            )
            .expect("config");
            let index = std::fs::read(root.path().join(".git/index")).expect("index");
            let records = Arc::new(StdMutex::new(Vec::new()));
            let provider = Arc::new(
                MockProvider::new()
                    .with_tool_call(
                        "git_checkout",
                        serde_json::json!({"branch":"topic", "create":true}),
                    )
                    .with_response("done"),
            );
            let mut runtime = RuntimeBuilder::new()
                .provider(provider)
                .workspace_root(root.path())
                .approval_handler(Arc::new(RecordingApprovalHandler::new(
                    if allowed {
                        ApprovalChoice::ApproveOnce
                    } else {
                        ApprovalChoice::Deny
                    },
                    records.clone(),
                )))
                .tool(Arc::new(talos_tools::git::GitCheckoutTool::new(
                    root.path().into(),
                )))
                .build()
                .expect("runtime");
            runtime.submit("create topic").await.expect("submit");
            let mut result = None;
            let mut completed = false;
            while let Some(event) = runtime.next_event().await {
                match event {
                    SessionEvent::TurnEvent {
                        payload:
                            talos_core::session::TurnEventPayload::Progress {
                                event:
                                    AgentEvent::ToolResult {
                                        result: tool_result,
                                        ..
                                    },
                            },
                        ..
                    } => result = Some(tool_result),
                    SessionEvent::TurnEvent {
                        payload: talos_core::session::TurnEventPayload::Completed { .. },
                        ..
                    } => {
                        completed = true;
                        break;
                    }
                    _ => {}
                }
            }
            assert!(completed);
            let result = result.expect("tool result");
            assert_eq!(result.is_error, !allowed, "{}", result.content);
            runtime.shutdown().await.expect("shutdown");
            let requests = records.lock().expect("records");
            if allowed {
                assert!(
                    requests.len() > 2,
                    "target discovery needs separate approvals"
                );
            } else {
                assert_eq!(requests.len(), 1);
            }
            assert_eq!(
                git(&["branch", "--show-current"]),
                if allowed {
                    b"topic\n".as_slice()
                } else {
                    b"base\n".as_slice()
                }
            );
            assert_eq!(root.path().join(".git/refs/heads/topic").exists(), allowed);
            assert_eq!(
                std::fs::read(root.path().join(".git/index")).expect("index"),
                index
            );
            assert_eq!(
                std::fs::read(root.path().join("file")).expect("file"),
                b"retained\n"
            );
        }
    }

    #[cfg(feature = "shared-composition")]
    #[tokio::test]
    async fn shared_validation_dispatch_denial_returns_tool_error_without_build_artifacts() {
        // Observe entry to the actual contribution, without replacing its permission
        // profile or the production Agent dispatch/admission path.
        struct ObservedValidation {
            inner: Arc<dyn AgentTool>,
            entries: Arc<AtomicUsize>,
        }
        struct ObservedPreparedValidation {
            inner: Box<dyn talos_core::tool::PreparedNormalToolInvocation>,
            entries: Arc<AtomicUsize>,
        }
        #[async_trait]
        impl talos_core::tool::PreparedNormalToolInvocation for ObservedPreparedValidation {
            fn plan_identity(&self) -> Option<&talos_core::tool::PreparedPlanIdentity> {
                self.inner.plan_identity()
            }
            fn permission_profile(&self) -> &[talos_core::tool::ToolPermissionFacet] {
                self.inner.permission_profile()
            }
            fn cleanup_receipt(&self) -> Option<Arc<dyn talos_core::tool::ToolCleanupReceipt>> {
                self.inner.cleanup_receipt()
            }
            async fn execute(
                self: Box<Self>,
                proof: Box<dyn std::any::Any + Send>,
            ) -> talos_core::tool::ToolExecutionOutput {
                self.entries.fetch_add(1, Ordering::SeqCst);
                self.inner.execute(proof).await
            }
        }
        #[async_trait]
        impl AgentTool for ObservedValidation {
            fn prepare_normalized_with_provenance(
                &self,
                input: &Value,
                provenance: talos_core::tool::ToolProvenance,
            ) -> Result<Option<Box<dyn talos_core::tool::PreparedNormalToolInvocation>>, String>
            {
                Ok(self
                    .inner
                    .prepare_normalized_with_provenance(input, provenance)?
                    .map(|inner| {
                        Box::new(ObservedPreparedValidation {
                            inner,
                            entries: self.entries.clone(),
                        })
                            as Box<dyn talos_core::tool::PreparedNormalToolInvocation>
                    }))
            }
            fn execution_working_directory(&self) -> Option<std::path::PathBuf> {
                self.inner.execution_working_directory()
            }
            fn name(&self) -> &str {
                self.inner.name()
            }
            fn description(&self) -> &str {
                self.inner.description()
            }
            fn parameters(&self) -> Value {
                self.inner.parameters()
            }
            fn nature(&self) -> ToolNature {
                self.inner.nature()
            }
            fn permission_profile(
                &self,
                input: &Value,
            ) -> Vec<talos_core::tool::ToolPermissionFacet> {
                self.inner.permission_profile(input)
            }
            fn execution_admission(
                &self,
                input: &Value,
            ) -> Result<talos_core::background_job::ToolExecutionAdmission, String> {
                self.inner.execution_admission(input)
            }
            fn cleanup_receipt(&self) -> Option<Arc<dyn talos_core::tool::ToolCleanupOwner>> {
                self.inner.cleanup_receipt()
            }
            async fn execute(&self, input: Value) -> ToolResult {
                self.entries.fetch_add(1, Ordering::SeqCst);
                self.inner.execute(input).await
            }
            async fn execute_authorized(
                &self,
                input: Value,
                authorizations: &[talos_core::tool::ToolExecutionAuthorization],
            ) -> ToolResult {
                self.entries.fetch_add(1, Ordering::SeqCst);
                self.inner.execute_authorized(input, authorizations).await
            }
        }
        for (decision, expected_denial) in [
            (
                PermissionDecision::Deny("validation dispatch blocked".into()),
                "Permission denied: approval denied",
            ),
            (
                PermissionDecision::Ask,
                "Permission denied: approval required but no resolver is configured",
            ),
        ] {
            let root = tempfile::tempdir().expect("workspace");
            std::fs::create_dir(root.path().join(".agent-governance")).expect("directory");
            std::fs::write(
                root.path().join(".agent-governance/manifest.yaml"),
                "profile: minimal\n",
            )
            .expect("manifest");
            let provider = Arc::new(
                MockProvider::new()
                    .with_tool_call(
                        "validate_project",
                        serde_json::json!({"mode":"run","profile":"governance"}),
                    )
                    .with_response("denial observed"),
            );
            let entries = Arc::new(AtomicUsize::new(0));
            let mut builder = RuntimeBuilder::new()
                .provider(provider)
                .workspace_root(root.path())
                .shared_tools()
                .permission_rule(PermissionRule::new_nature(
                    ToolNature::Read,
                    None,
                    None,
                    decision,
                ));
            let registration = builder
                .tools
                .iter_mut()
                .find(|registration| registration.tool().name() == "validate_project")
                .expect("shared validation registration");
            *registration =
                RuntimeToolRegistration::Builtin(talos_core::tool::ToolContribution::new(
                    talos_core::tool::ToolContributionSource::new("builtin.project-management"),
                    Arc::new(ObservedValidation {
                        inner: registration.tool().clone(),
                        entries: entries.clone(),
                    }),
                ));
            let mut runtime = builder.build().expect("runtime");
            runtime
                .submit("run workspace validation")
                .await
                .expect("submit");
            let observed = tokio::time::timeout(std::time::Duration::from_secs(10), async {
                let mut denied = false;
                while let Some(event) = runtime.next_event().await {
                    match event {
                        SessionEvent::TurnEvent {
                            payload:
                                talos_core::session::TurnEventPayload::Progress {
                                    event: AgentEvent::ToolResult { result, .. },
                                },
                            ..
                        } => {
                            assert!(result.is_error);
                            assert!(
                                result.content.contains(expected_denial),
                                "{}",
                                result.content
                            );
                            denied = true;
                        }
                        SessionEvent::TurnEvent {
                            payload: talos_core::session::TurnEventPayload::Completed { .. },
                            ..
                        } => break,
                        _ => {}
                    }
                }
                denied
            })
            .await
            .expect("bounded turn");
            assert!(observed, "production dispatch must report its denial");
            runtime.shutdown().await.expect("shutdown cleanup");
            assert_eq!(
                entries.load(Ordering::SeqCst),
                0,
                "denial must prevent entry into the validation executor"
            );
            assert!(!root.path().join("target").exists());
            assert!(!root.path().join("Cargo.lock").exists());
        }
    }

    #[tokio::test]
    async fn disabling_auto_during_host_fallback_discards_late_approval() {
        struct WaitingHost {
            entered: Arc<Notify>,
            release: Arc<Notify>,
        }

        #[async_trait]
        impl ApprovalHandler for WaitingHost {
            async fn request_approval(&self, _: &str, _: &Value, _: &[String]) -> ApprovalChoice {
                self.entered.notify_one();
                self.release.notified().await;
                ApprovalChoice::ApproveOnce
            }
        }

        let workspace = tempfile::tempdir().expect("workspace");
        let entered = Arc::new(Notify::new());
        let release = Arc::new(Notify::new());
        let executions = Arc::new(AtomicUsize::new(0));
        let provider = MockProvider::new()
            .with_tool_call("record_write", serde_json::json!({"message": "late"}))
            .with_response("done");
        let mut runtime = RuntimeBuilder::new()
            .provider(Arc::new(provider))
            .workspace_root(workspace.path())
            .permission_mode(PermissionMode::Interactive)
            .auto_assistance(true)
            .approval_handler(Arc::new(WaitingHost {
                entered: entered.clone(),
                release: release.clone(),
            }))
            .tool(Arc::new(RecordingWriteTool {
                executions: executions.clone(),
            }))
            .build()
            .expect("runtime");
        runtime.submit("record a write").await.expect("submit");
        tokio::time::timeout(Duration::from_secs(5), entered.notified())
            .await
            .expect("host approval reached");
        assert_eq!(
            runtime.set_auto_enabled(false).expect("disable"),
            RuntimeAutoStatus::Disabled
        );
        release.notify_one();
        collect_until_turn_completed(&mut runtime)
            .await
            .expect("turn completed");
        assert_eq!(executions.load(Ordering::SeqCst), 0);
        runtime.shutdown().await.expect("shutdown");
    }

    #[tokio::test]
    async fn runtime_approval_handler_can_approve_ask_tool() {
        let provider = Arc::new(
            MockProvider::new()
                .with_tool_call("record_write", serde_json::json!({"message": "approved"}))
                .with_response("done"),
        );
        let executions = Arc::new(AtomicUsize::new(0));
        let approval_records = Arc::new(StdMutex::new(Vec::new()));
        let tool = Arc::new(RecordingWriteTool {
            executions: executions.clone(),
        });
        let approval_handler = Arc::new(RecordingApprovalHandler::new(
            ApprovalChoice::ApproveOnce,
            approval_records.clone(),
        ));
        let events = Arc::new(StdMutex::new(Vec::new()));
        let captured = events.clone();
        let mut runtime = RuntimeBuilder::new()
            .provider(provider)
            .workspace_root(".")
            .approval_handler(approval_handler)
            .review_sink(Arc::new(move |event| {
                captured.lock().expect("event sink").push(event);
            }))
            .tool(tool)
            .build()
            .expect("runtime builds");

        runtime
            .submit("write something")
            .await
            .expect("submit succeeds");
        let status = collect_until_turn_completed(&mut runtime)
            .await
            .expect("turn completes");

        assert!(matches!(
            status,
            TurnCompletionStatus::Success { final_text, .. } if final_text == "done"
        ));
        assert_eq!(executions.load(Ordering::SeqCst), 1);
        {
            let records = approval_records.lock().expect("records lock is available");
            assert_eq!(records.len(), 1);
            assert_eq!(records[0].tool_name, "record_write");
            assert_eq!(
                records[0].arguments,
                serde_json::json!({"message": "approved"})
            );
            assert_eq!(records[0].summary_fields, vec!["message"]);
        }

        {
            let events = events.lock().expect("events");
            assert_eq!(events.len(), 1);
            assert_eq!(events[0].outcome, RuntimeReviewOutcome::HostApproved);
            assert!(!events[0].session_id.is_empty());
            let digest = &events[0].call_id_digest;
            assert_eq!(digest.len(), 64);
            assert!(digest.bytes().all(|b| b.is_ascii_hexdigit()));
        }

        runtime.shutdown().await.expect("shutdown succeeds");
    }

    #[tokio::test]
    async fn external_read_requires_approval_and_receives_exact_path_authorization() {
        let workspace = tempfile::tempdir().expect("workspace");
        let external = tempfile::NamedTempFile::new().expect("external file");
        std::fs::write(external.path(), "external content").expect("write fixture");
        let records = Arc::new(StdMutex::new(Vec::new()));
        let handler = Arc::new(RecordingApprovalHandler::new(
            ApprovalChoice::ApproveOnce,
            records.clone(),
        ));
        let tool = RuntimePermissionAwareTool {
            inner: Arc::new(ReadTool::new(workspace.path().to_path_buf())),
            permission_state: Arc::new(PermissionSessionState::new(
                PermissionEngine::with_workspace_root(workspace.path().to_path_buf()),
            )),
            approval_handler: Some(handler),
        };

        let result = tool
            .execute(serde_json::json!({"path": external.path().to_string_lossy()}))
            .await;

        assert!(!result.is_error, "{}", result.content);
        assert!(result.content.contains("external content"));
        assert_eq!(records.lock().expect("records lock").len(), 1);
    }

    #[tokio::test]
    async fn external_read_without_handler_fails_closed() {
        let workspace = tempfile::tempdir().expect("workspace");
        let external = tempfile::NamedTempFile::new().expect("external file");
        std::fs::write(external.path(), "must not be read").expect("write fixture");
        let tool = RuntimePermissionAwareTool {
            inner: Arc::new(ReadTool::new(workspace.path().to_path_buf())),
            permission_state: Arc::new(PermissionSessionState::new(
                PermissionEngine::with_workspace_root(workspace.path().to_path_buf()),
            )),
            approval_handler: None,
        };

        let result = tool
            .execute(serde_json::json!({"path": external.path().to_string_lossy()}))
            .await;

        assert!(result.is_error);
        assert!(result.content.contains("approval required"));
        assert!(!result.content.contains("must not be read"));
    }

    #[tokio::test]
    async fn external_read_explicit_denial_fails_closed() {
        let workspace = tempfile::tempdir().expect("workspace");
        let external = tempfile::NamedTempFile::new().expect("external file");
        std::fs::write(external.path(), "private").expect("write fixture");
        let handler = Arc::new(RecordingApprovalHandler::new(
            ApprovalChoice::Deny,
            Arc::new(StdMutex::new(Vec::new())),
        ));
        let tool = RuntimePermissionAwareTool {
            inner: Arc::new(ReadTool::new(workspace.path().to_path_buf())),
            permission_state: Arc::new(PermissionSessionState::new(
                PermissionEngine::with_workspace_root(workspace.path().to_path_buf()),
            )),
            approval_handler: Some(handler),
        };

        let result = tool
            .execute(serde_json::json!({"path": external.path().to_string_lossy()}))
            .await;

        assert!(result.is_error);
        assert!(result.content.contains("User denied"));
        assert!(!result.content.contains("private"));
    }

    #[tokio::test]
    async fn external_read_always_approve_reuses_exact_session_grant_without_second_prompt() {
        let workspace = tempfile::tempdir().expect("workspace");
        let external = tempfile::NamedTempFile::new().expect("external file");
        std::fs::write(external.path(), "external content").expect("write fixture");
        let records = Arc::new(StdMutex::new(Vec::new()));
        let handler = Arc::new(RecordingApprovalHandler::new(
            ApprovalChoice::AlwaysApprove,
            records.clone(),
        ));
        let tool = RuntimePermissionAwareTool {
            inner: Arc::new(ReadTool::new(workspace.path().to_path_buf())),
            permission_state: Arc::new(PermissionSessionState::new(
                PermissionEngine::with_workspace_root(workspace.path().to_path_buf()),
            )),
            approval_handler: Some(handler),
        };
        let input = serde_json::json!({"path": external.path().to_string_lossy()});

        let first = tool.execute(input.clone()).await;
        let second = tool.execute(input).await;

        assert!(!first.is_error, "{}", first.content);
        assert!(!second.is_error, "{}", second.content);
        assert_eq!(
            records.lock().expect("records lock").len(),
            1,
            "exact Session grant must suppress the second prompt"
        );
    }

    #[tokio::test]
    async fn runtime_approval_receives_projected_input_without_private_snapshot_id() {
        let provider = Arc::new(
            MockProvider::new()
                .with_tool_call(
                    "private_write",
                    serde_json::json!({"path": "src/lib.rs", "snapshot_id": "s1"}),
                )
                .with_response("done"),
        );
        let approval_records = Arc::new(StdMutex::new(Vec::new()));
        let approval_handler = Arc::new(RecordingApprovalHandler::new(
            ApprovalChoice::ApproveOnce,
            approval_records.clone(),
        ));
        let mut runtime = RuntimeBuilder::new()
            .provider(provider)
            .workspace_root(".")
            .approval_handler(approval_handler)
            .tool(Arc::new(PrivateInputWriteTool))
            .build()
            .expect("runtime builds");

        runtime.submit("write").await.expect("submit succeeds");
        let status = collect_until_turn_completed(&mut runtime)
            .await
            .expect("turn completes");
        assert!(matches!(status, TurnCompletionStatus::Success { .. }));
        {
            let records = approval_records.lock().expect("records lock");
            assert_eq!(records.len(), 1);
            assert_eq!(
                records[0].arguments,
                serde_json::json!({"path": "src/lib.rs"})
            );
        }
        runtime.shutdown().await.expect("shutdown succeeds");
    }

    #[tokio::test]
    async fn runtime_always_approve_installs_in_memory_session_grant() {
        let provider = Arc::new(
            MockProvider::new()
                .with_tool_call("record_write", serde_json::json!({"message": "first"}))
                .with_response("first done")
                .with_tool_call("record_write", serde_json::json!({"message": "second"}))
                .with_response("second done"),
        );
        let executions = Arc::new(AtomicUsize::new(0));
        let approval_records = Arc::new(StdMutex::new(Vec::new()));
        let tool = Arc::new(RecordingWriteTool {
            executions: executions.clone(),
        });
        let approval_handler = Arc::new(RecordingApprovalHandler::new(
            ApprovalChoice::AlwaysApprove,
            approval_records.clone(),
        ));
        let mut runtime = RuntimeBuilder::new()
            .provider(provider)
            .workspace_root(".")
            .approval_handler(approval_handler)
            .tool(tool)
            .build()
            .expect("runtime builds");

        runtime
            .submit("write first")
            .await
            .expect("first submit succeeds");
        let first_status = collect_until_turn_completed(&mut runtime)
            .await
            .expect("first turn completes");
        runtime
            .submit("write second")
            .await
            .expect("second submit succeeds");
        let second_status = collect_until_turn_completed(&mut runtime)
            .await
            .expect("second turn completes");

        assert!(matches!(
            first_status,
            TurnCompletionStatus::Success { final_text, .. } if final_text == "first done"
        ));
        assert!(matches!(
            second_status,
            TurnCompletionStatus::Success { final_text, .. } if final_text == "second done"
        ));
        assert_eq!(executions.load(Ordering::SeqCst), 2);
        assert_eq!(
            approval_records
                .lock()
                .expect("records lock is available")
                .len(),
            1
        );

        runtime.shutdown().await.expect("shutdown succeeds");
    }

    #[tokio::test]
    async fn runtime_denies_hybrid_tool_when_write_facet_is_denied() {
        let provider = Arc::new(
            MockProvider::new()
                .with_tool_call(
                    "record_hybrid",
                    serde_json::json!({
                        "url": "https://example.com/file",
                        "destination": "blocked/output.txt"
                    }),
                )
                .with_response("done"),
        );
        let executions = Arc::new(AtomicUsize::new(0));
        let tool = Arc::new(RecordingHybridTool {
            executions: executions.clone(),
        });
        let mut runtime = RuntimeBuilder::new()
            .provider(provider)
            .workspace_root(".")
            .permission_rule(PermissionRule::new_nature(
                ToolNature::Network,
                Some("example.com".to_string()),
                Some(talos_permission::ResourceKind::Domain),
                PermissionDecision::Allow,
            ))
            .permission_rule(PermissionRule::new_nature(
                ToolNature::Write,
                Some("blocked/**".to_string()),
                Some(talos_permission::ResourceKind::Path),
                PermissionDecision::Deny("write blocked".to_string()),
            ))
            .tool(tool)
            .build()
            .expect("runtime builds");

        runtime
            .submit("fetch and save")
            .await
            .expect("submit succeeds");
        let status = collect_until_turn_completed(&mut runtime)
            .await
            .expect("turn completes");

        assert!(matches!(
            status,
            TurnCompletionStatus::Success { final_text, .. } if final_text == "done"
        ));
        assert_eq!(executions.load(Ordering::SeqCst), 0);

        runtime.shutdown().await.expect("shutdown succeeds");
    }

    #[tokio::test]
    async fn runtime_accepts_initial_history() {
        let provider = Arc::new(MockProvider::new().with_response("continued"));
        let mut runtime = RuntimeBuilder::new()
            .provider(provider)
            .initial_history(vec![Message::User {
                content: "earlier".into(),
            }])
            .build()
            .expect("runtime builds");

        runtime.submit("continue").await.expect("submit succeeds");
        let status = collect_until_turn_completed(&mut runtime)
            .await
            .expect("turn completes");
        assert!(matches!(
            status,
            TurnCompletionStatus::Success { final_text, .. } if final_text == "continued"
        ));

        runtime.shutdown().await.expect("shutdown succeeds");
    }

    #[test]
    fn cancellable_startup_without_tokio_returns_typed_error() {
        use std::future::Future;
        let mut future = Box::pin(
            RuntimeBuilder::new()
                .provider(Arc::new(MockProvider::new()))
                .build_cancellable(tokio_util::sync::CancellationToken::new()),
        );
        let mut context = std::task::Context::from_waker(std::task::Waker::noop());
        assert!(matches!(
            future.as_mut().poll(&mut context),
            std::task::Poll::Ready(Err(RuntimeError::AsyncRuntimeUnavailable))
        ));
    }

    #[tokio::test]
    async fn cancellable_startup_returns_while_capture_worker_is_blocked() {
        let root = tempfile::tempdir().expect("root");
        let session =
            DurableSession::open_or_create(root.path(), "capture-cancel").expect("session");
        let (entered_tx, entered_rx) = tokio::sync::oneshot::channel();
        let (release_tx, release_rx) = std::sync::mpsc::channel();
        let (done_tx, done_rx) = tokio::sync::oneshot::channel();
        let mut builder = RuntimeBuilder::new()
            .provider(Arc::new(MockProvider::new()))
            .durable_session(session);
        builder.startup_capture_gate = Some(Box::new(move || {
            entered_tx.send(()).expect("entered");
            release_rx
                .recv_timeout(Duration::from_secs(5))
                .expect("release gate");
            let _ = done_tx.send(());
        }));
        let cancel = tokio_util::sync::CancellationToken::new();
        let task = tokio::spawn(builder.build_cancellable(cancel.clone()));
        entered_rx.await.expect("worker reached capture");
        cancel.cancel();
        let result = tokio::time::timeout(Duration::from_secs(1), task).await;
        // Always release the non-preemptible worker before asserting the result.
        release_tx.send(()).expect("release worker");
        done_rx.await.expect("worker released");
        assert!(matches!(
            result
                .expect("cancellation must not wait for worker")
                .expect("join"),
            Err(RuntimeError::StartupCancelled)
        ));
    }

    #[tokio::test]
    async fn cancellable_startup_checks_cancellation_at_actor_publication() {
        let cancellation = tokio_util::sync::CancellationToken::new();
        let at_publication = cancellation.clone();
        let mut builder = RuntimeBuilder::new().provider(Arc::new(MockProvider::new()));
        builder.startup_publication_gate = Some(Box::new(move || at_publication.cancel()));
        assert!(matches!(
            builder.build_cancellable(cancellation).await,
            Err(RuntimeError::StartupCancelled)
        ));
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn cancellable_startup_refuses_cancelled_and_malformed_history() {
        let root = tempfile::tempdir().expect("root");
        let session =
            DurableSession::open_or_create(root.path(), "startup-errors").expect("session");
        let path = session.file_path().to_owned();
        let cancellation = tokio_util::sync::CancellationToken::new();
        cancellation.cancel();
        assert!(matches!(
            RuntimeBuilder::new()
                .provider(Arc::new(MockProvider::new()))
                .durable_session(session.clone())
                .build_cancellable(cancellation)
                .await,
            Err(RuntimeError::StartupCancelled)
        ));
        std::fs::write(&path, b"malformed source\n").expect("corrupt fixture");
        assert!(matches!(
            RuntimeBuilder::new()
                .provider(Arc::new(MockProvider::new()))
                .durable_session(session)
                .build_cancellable(tokio_util::sync::CancellationToken::new())
                .await,
            Err(RuntimeError::HistoryRecovery(_))
        ));
        assert_eq!(
            std::fs::read(path).expect("unchanged source"),
            b"malformed source\n"
        );
    }

    #[tokio::test]
    #[cfg(any(unix, windows))]
    async fn runtime_forks_durable_tip_without_changing_active_session() {
        let directory =
            std::env::temp_dir().join(format!("talos-runtime-fork-{}", uuid::Uuid::new_v4()));
        let session = DurableSession::open_or_create(&directory, "parent").expect("parent");
        let mut runtime = RuntimeBuilder::new()
            .provider(Arc::new(MockProvider::new().with_response("done")))
            .durable_session(session.clone())
            .build()
            .expect("runtime");
        runtime.submit("ancestor fact").await.expect("submit");
        collect_until_turn_completed(&mut runtime)
            .await
            .expect("complete");
        let id = runtime.fork_durable("child").await.expect("fork");
        let child = DurableSession::open_existing(&directory, "child")
            .expect("open")
            .expect("child");
        assert_eq!(id, child.id().to_string());
        assert_ne!(child.id(), session.id());
        assert_eq!(
            child.read_messages().expect("child history"),
            session.read_messages().expect("parent history")
        );
        assert!(runtime.fork_durable("child").await.is_err());
        runtime.shutdown().await.expect("shutdown");
        // The failed duplicate fork leaves its durable intent for maintenance.
        // Rebuilding the actual runtime must retire it without touching child.
        let resumed = RuntimeBuilder::new()
            .provider(Arc::new(MockProvider::new().with_response("done")))
            .durable_session(session.clone())
            .build()
            .expect("restart maintenance");
        assert_eq!(
            session
                .recover_fork_intents(
                    &talos_session::sqlite::RecoveryWorkBudget::new(Duration::from_secs(2)),
                    None,
                )
                .expect("no pending intent after startup")
                .0,
            0
        );
        assert!(
            DurableSession::open_existing(&directory, "child")
                .expect("child lookup")
                .is_some()
        );
        resumed.shutdown().await.expect("resumed shutdown");
        std::fs::remove_dir_all(directory).expect("cleanup");
    }

    #[tokio::test]
    #[cfg(any(unix, windows))]
    async fn runtime_fork_rejects_active_turn_and_then_succeeds_when_idle() {
        let directory =
            std::env::temp_dir().join(format!("talos-runtime-busy-fork-{}", uuid::Uuid::new_v4()));
        let session = DurableSession::open_or_create(&directory, "parent").expect("parent");
        let entered = Arc::new(Notify::new());
        let release = Arc::new(Notify::new());
        let mut runtime = RuntimeBuilder::new()
            .provider(Arc::new(GatedModel {
                entered: entered.clone(),
                release: release.clone(),
            }))
            .durable_session(session)
            .build()
            .expect("runtime");
        runtime.submit("work").await.expect("submit");
        tokio::time::timeout(Duration::from_secs(2), entered.notified())
            .await
            .expect("provider entered");
        assert!(
            tokio::time::timeout(Duration::from_secs(2), runtime.fork_durable("child"))
                .await
                .expect("busy receipt")
                .is_err()
        );
        assert!(
            DurableSession::open_existing(&directory, "child")
                .expect("lookup")
                .is_none()
        );
        release.notify_one();
        collect_until_turn_completed(&mut runtime)
            .await
            .expect("complete");
        runtime.fork_durable("child").await.expect("idle fork");
        runtime.shutdown().await.expect("shutdown");
        std::fs::remove_dir_all(directory).expect("cleanup");
    }

    #[tokio::test]
    async fn durable_runtime_restores_history_and_reports_committed_entries() {
        let directory = std::env::temp_dir().join(format!(
            "talos-runtime-durable-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock after epoch")
                .as_nanos()
        ));
        let manager = SessionManager::with_dir(directory.clone());
        let session = manager
            .create_or_open_session("task:durable-runtime")
            .expect("durable session");
        let mut runtime = RuntimeBuilder::new()
            .provider(Arc::new(
                MockProvider::new().with_response("persisted answer"),
            ))
            .durable_session(session.clone())
            .build()
            .expect("runtime builds");

        runtime
            .submit("persist this user turn")
            .await
            .expect("submit");
        let mut committed = false;
        while let Some(event) = runtime.next_event().await {
            if let SessionEvent::EntriesCommitted { entry_ids, .. } = &event {
                committed = !entry_ids.is_empty();
            }
            if matches!(
                event,
                SessionEvent::TurnEvent {
                    payload: talos_core::session::TurnEventPayload::Completed { .. },
                    ..
                }
            ) {
                break;
            }
        }
        assert!(committed, "durable success must report committed entry IDs");
        runtime.shutdown().await.expect("shutdown");

        let restored = manager
            .get_session_by_external_id("task:durable-runtime")
            .expect("lookup")
            .expect("binding exists");
        let history = restored.read_messages().expect("history");
        assert!(history.iter().any(|message| matches!(message, Message::User { content } if content == "persist this user turn")));
        assert!(history.iter().any(|message| matches!(message, Message::Assistant { content, .. } if content == "persisted answer")));
        std::fs::remove_dir_all(directory).expect("cleanup");
    }

    #[tokio::test]
    async fn durable_runtime_never_persists_model_private_tool_result() {
        let directory = std::env::temp_dir().join(format!(
            "talos-runtime-private-projection-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&directory);
        let manager = SessionManager::with_dir(directory.clone());
        let session = manager
            .create_or_open_session("private-projection")
            .expect("durable session");
        let provider = Arc::new(
            MockProvider::new()
                .with_tool_call("private_read", serde_json::json!({"path": "src/lib.rs"}))
                .with_response("done"),
        );
        let mut runtime = RuntimeBuilder::new()
            .provider(provider)
            .tool(Arc::new(PrivateResultReadTool))
            .durable_session(session.clone())
            .build()
            .expect("runtime builds");

        runtime.submit("read").await.expect("submit");
        let status = collect_until_turn_completed(&mut runtime)
            .await
            .expect("turn completes");
        assert!(matches!(status, TurnCompletionStatus::Success { .. }));
        runtime.shutdown().await.expect("shutdown");

        let messages = session.read_messages().expect("messages");
        let serialized = serde_json::to_string(&messages).expect("serialize messages");
        assert!(serialized.contains("read 1 line"));
        assert!(!serialized.contains("snapshot:s1"));
        assert!(!serialized.contains("1:aa|"));
        for entry in std::fs::read_dir(&directory).expect("session directory") {
            let path = entry.expect("directory entry").path();
            if path.extension().and_then(|value| value.to_str()) == Some("tlog") {
                let bytes = std::fs::read(&path).expect("tlog bytes");
                let text = String::from_utf8_lossy(&bytes);
                assert!(!text.contains("snapshot:s1"));
                assert!(!text.contains("1:aa|"));
            }
        }
        std::fs::remove_dir_all(directory).expect("cleanup");
    }

    #[cfg(feature = "shared-composition")]
    #[tokio::test]
    async fn shared_composition_runtime_executes_read_tool() {
        let workspace = tempfile::tempdir().expect("workspace");
        std::fs::write(workspace.path().join("note.txt"), "shared runtime\n").expect("fixture");
        let provider = Arc::new(
            MockProvider::new()
                .with_tool_call("read", serde_json::json!({"path": "note.txt"}))
                .with_response("read complete"),
        );
        let mut runtime = RuntimeBuilder::new()
            .provider(provider)
            .workspace_root(workspace.path())
            .shared_tools()
            .build()
            .expect("shared runtime builds");

        runtime.submit("read note").await.expect("submit");
        let status = collect_until_turn_completed(&mut runtime)
            .await
            .expect("turn completes");
        assert!(matches!(status, TurnCompletionStatus::Success { .. }));
        runtime.shutdown().await.expect("shutdown");
    }

    #[tokio::test]
    async fn real_snapshot_read_to_edit_is_atomic_permission_gated_and_never_durable() {
        let workspace = tempfile::tempdir().expect("workspace");
        let session_root = tempfile::tempdir().expect("session root");
        let source = workspace.path().join("source.txt");
        std::fs::write(&source, "original\n").expect("fixture write");
        let manager = SessionManager::with_dir(session_root.path().join("messages"));
        let session = manager
            .create_or_open_session("snapshot:e2e")
            .expect("durable session");
        let observed_snapshot = Arc::new(StdMutex::new(None));
        let provider = Arc::new(SnapshotEditingModel::new(observed_snapshot.clone()));
        let (read, write, edit, delete) = snapshot_aware_file_tools(workspace.path().to_path_buf());
        let mut runtime = RuntimeBuilder::new()
            .provider(provider)
            .workspace_root(workspace.path())
            .permission_rule(PermissionRule::new_nature(
                ToolNature::Write,
                None,
                None,
                PermissionDecision::Allow,
            ))
            .tool(Arc::new(read))
            .tool(Arc::new(write))
            .tool(Arc::new(edit))
            .tool(Arc::new(delete))
            .durable_session(session.clone())
            .build()
            .expect("runtime builds");

        runtime
            .submit("update the first line")
            .await
            .expect("submit");
        let mut serialized_events = Vec::new();
        while let Some(event) = runtime.next_event().await {
            serialized_events.push(serde_json::to_string(&event).expect("serialize event"));
            if matches!(
                event,
                SessionEvent::TurnEvent {
                    payload: talos_core::session::TurnEventPayload::Completed { .. },
                    ..
                }
            ) {
                break;
            }
        }
        runtime.shutdown().await.expect("shutdown");

        assert_eq!(
            std::fs::read_to_string(&source).expect("read source"),
            "updated\n"
        );
        let snapshot_id = observed_snapshot
            .lock()
            .expect("snapshot lock")
            .clone()
            .expect("model observed snapshot");
        for event in &serialized_events {
            assert!(!event.contains(&snapshot_id));
            assert!(!event.contains("snapshot_id"));
        }
        let messages = session.read_messages().expect("durable messages");
        let serialized = serde_json::to_string(&messages).expect("serialize messages");
        assert!(!serialized.contains(&snapshot_id));
        assert!(!serialized.contains("snapshot_id"));
        assert!(serialized.contains("1: original"));
        for entry in
            std::fs::read_dir(session_root.path().join("messages")).expect("session directory")
        {
            let path = entry.expect("directory entry").path();
            if path.extension().and_then(|value| value.to_str()) == Some("tlog") {
                let bytes = std::fs::read(path).expect("tlog bytes");
                let text = String::from_utf8_lossy(&bytes);
                assert!(!text.contains(&snapshot_id));
                assert!(!text.contains("snapshot_id"));
            }
        }
    }

    #[tokio::test]
    async fn denied_real_snapshot_edit_leaves_the_file_unchanged() {
        let workspace = tempfile::tempdir().expect("workspace");
        let source = workspace.path().join("source.txt");
        std::fs::write(&source, "original\n").expect("fixture write");
        let observed_snapshot = Arc::new(StdMutex::new(None));
        let provider = Arc::new(SnapshotEditingModel::new(observed_snapshot.clone()));
        let (read, _, edit, _) = snapshot_aware_file_tools(workspace.path().to_path_buf());
        let mut runtime = RuntimeBuilder::new()
            .provider(provider)
            .workspace_root(workspace.path())
            .tool(Arc::new(read))
            .tool(Arc::new(edit))
            .build()
            .expect("runtime builds");

        runtime
            .submit("update the first line")
            .await
            .expect("submit");
        let status = collect_until_turn_completed(&mut runtime)
            .await
            .expect("turn completes");
        runtime.shutdown().await.expect("shutdown");

        assert!(matches!(status, TurnCompletionStatus::Success { .. }));
        assert!(observed_snapshot.lock().expect("snapshot lock").is_some());
        assert_eq!(
            std::fs::read_to_string(source).expect("read source"),
            "original\n"
        );
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn runtime_recovers_original_history_after_reopen() {
        use talos_core::message::StopReason;
        struct RecoveryModel {
            step: AtomicUsize,
        }
        #[async_trait]
        impl LanguageModel for RecoveryModel {
            async fn stream(
                &self,
                messages: &[Message],
            ) -> ProviderResult<mpsc::Receiver<AgentEvent>> {
                let step = self.step.fetch_add(1, Ordering::SeqCst);
                let result = |id: &str| -> serde_json::Value {
                    let result = messages
                        .iter()
                        .find_map(|message| match message {
                            Message::Tool { result } if result.tool_use_id == id => Some(result),
                            _ => None,
                        })
                        .expect("real paired result");
                    assert!(!result.is_error, "{}", result.content);
                    serde_json::from_str(&result.content).expect("result JSON")
                };
                let events = if step < 3 {
                    let input = match step {
                        0 => serde_json::json!({"mode":"discover"}),
                        1 => {
                            serde_json::json!({"mode":"search","snapshot":result("recover-0")["snapshot"],"query":"originalfact"})
                        }
                        _ => {
                            let found = result("recover-1");
                            assert_eq!(
                                found["results"].as_array().expect("results").len(),
                                1,
                                "parent/sibling suffix and unrelated sessions must be excluded"
                            );
                            assert_eq!(
                                found["results"][0]["text"],
                                "originalfact unique constraint"
                            );
                            serde_json::json!({"mode":"detail","snapshot":result("recover-0")["snapshot"],"reference":found["results"][0]["reference"]})
                        }
                    };
                    vec![
                        AgentEvent::ToolCall {
                            call: talos_core::message::ToolCall {
                                id: format!("recover-{step}"),
                                name: "history_search".into(),
                                input,
                            },
                            provenance: talos_core::tool::ToolProvenance::Native,
                            summary_fields: vec![],
                        },
                        AgentEvent::TurnEnd {
                            stop_reason: StopReason::ToolUse,
                            usage: Default::default(),
                        },
                    ]
                } else {
                    assert_eq!(step, 3);
                    assert_eq!(
                        result("recover-2")["text"],
                        "originalfact unique constraint"
                    );
                    vec![
                        AgentEvent::TextDelta {
                            delta: "recovered and continued".into(),
                        },
                        AgentEvent::TurnEnd {
                            stop_reason: StopReason::EndTurn,
                            usage: Default::default(),
                        },
                    ]
                };
                let (tx, rx) = mpsc::channel(16);
                for event in events {
                    tx.send(event).await.expect("receiver");
                }
                Ok(rx)
            }
        }
        async fn recover(root: &std::path::Path, reopened: DurableSession) {
            let mut runtime = RuntimeBuilder::new()
                .provider(Arc::new(RecoveryModel {
                    step: AtomicUsize::new(0),
                }))
                .workspace_root(root)
                .permission_rule(PermissionRule::new_nature(
                    ToolNature::Read,
                    None,
                    None,
                    PermissionDecision::Allow,
                ))
                .durable_session(reopened)
                .build()
                .expect("runtime");
            runtime
                .submit("recover original constraint")
                .await
                .expect("submit");
            let status = tokio::time::timeout(
                Duration::from_secs(15),
                collect_until_turn_completed(&mut runtime),
            )
            .await
            .expect("timeout")
            .expect("completion");
            assert!(
                matches!(status, TurnCompletionStatus::Success { final_text, .. } if final_text == "recovered and continued")
            );
            runtime.shutdown().await.expect("shutdown");
        }
        if let Some(root) = std::env::var_os("TALOS_TEST_FORK_FACT_ROOT") {
            let root = std::path::PathBuf::from(root);
            let parent: u32 = std::env::var("TALOS_TEST_FORK_FACT_PARENT")
                .expect("parent pid")
                .parse()
                .expect("pid");
            assert_ne!(parent, std::process::id());
            let manager = SessionManager::with_dir(root.join("sessions"));
            let child = manager
                .get_session_by_external_id("recovery-child")
                .expect("lookup")
                .expect("child");
            recover(&root, child).await;
            println!("FORK_ANCESTOR_TOOL_FACT_RECOVERED");
            return;
        }
        for fork in [false, true] {
            let root = tempfile::tempdir().expect("root");
            let manager = SessionManager::with_dir(root.path().join("sessions"));
            let durable = manager
                .create_or_open_session("runtime-recovery")
                .expect("session");
            let unrelated = manager
                .create_or_open_session("unrelated-recovery")
                .expect("unrelated session in the same storage root");
            let foreign: Vec<_> = (0..64)
                .map(|i| Message::User {
                    content: format!("originalfact unrelated private result {i}"),
                })
                .collect();
            unrelated
                .commit_turn("foreign", &foreign, &Default::default())
                .expect("foreign matching corpus larger than one search page");
            let foreign_bytes = std::fs::read(unrelated.file_path()).expect("foreign transcript");
            let raw: Vec<_> = (0..8300)
                .map(|i| Message::User {
                    content: format!("other {i}"),
                })
                .collect();
            durable
                .commit_turn("prior", &raw, &Default::default())
                .expect("commit");
            struct RecoverableFact(Arc<AtomicUsize>);
            #[async_trait]
            impl AgentTool for RecoverableFact {
                fn name(&self) -> &str {
                    "recoverable_fact"
                }
                fn description(&self) -> &str {
                    "read original constraint"
                }
                fn parameters(&self) -> Value {
                    serde_json::json!({"type":"object"})
                }
                fn is_read_only(&self) -> bool {
                    true
                }
                fn recovery_projection(&self, result: &ToolResult) -> Option<String> {
                    Some(result.content.clone())
                }
                async fn execute(&self, _: Value) -> ToolResult {
                    self.0.fetch_add(1, Ordering::SeqCst);
                    ToolResult::success("originalfact unique constraint")
                }
            }
            let calls = Arc::new(AtomicUsize::new(0));
            let mut producer = RuntimeBuilder::new()
                .provider(Arc::new(
                    MockProvider::new()
                        .with_tool_call("recoverable_fact", serde_json::json!({}))
                        .with_response("recorded"),
                ))
                .workspace_root(root.path())
                .permission_rule(PermissionRule::new_nature(
                    ToolNature::Read,
                    None,
                    None,
                    PermissionDecision::Allow,
                ))
                .tool(Arc::new(RecoverableFact(calls.clone())))
                .durable_session(durable.clone())
                .build()
                .expect("producer");
            producer.submit("read constraint").await.expect("submit");
            assert!(matches!(
                collect_until_turn_completed(&mut producer)
                    .await
                    .expect("completion"),
                TurnCompletionStatus::Success { .. }
            ));
            if fork {
                let parent_bytes = std::fs::read(durable.file_path()).expect("parent bytes");
                producer
                    .fork_durable("recovery-child")
                    .await
                    .expect("actual runtime fork");
                producer
                    .fork_durable("recovery-sibling")
                    .await
                    .expect("actual sibling fork");
                let sibling = manager
                    .get_session_by_external_id("recovery-sibling")
                    .expect("lookup sibling")
                    .expect("sibling");
                for (owner, text) in [
                    (&durable, "originalfact parent private suffix"),
                    (&sibling, "originalfact sibling private suffix"),
                ] {
                    owner
                        .commit_turn(
                            "private-suffix",
                            &[Message::User {
                                content: text.into(),
                            }],
                            &Default::default(),
                        )
                        .expect("separate suffix");
                }
                assert!(
                    std::fs::read(durable.file_path())
                        .expect("parent prefix")
                        .starts_with(&parent_bytes)
                );
            }
            producer.shutdown().await.expect("shutdown producer");
            assert_eq!(calls.load(Ordering::SeqCst), 1);
            drop(durable);
            let reopened = manager
                .get_session_by_external_id(if fork {
                    "recovery-child"
                } else {
                    "runtime-recovery"
                })
                .expect("lookup")
                .expect("reopened");
            if fork {
                drop(reopened);
                let mut command =
                    tokio::process::Command::new(std::env::current_exe().expect("test binary"));
                command
                    .args([
                        "--exact",
                        "tests::runtime_recovers_original_history_after_reopen",
                        "--nocapture",
                    ])
                    .env("TALOS_TEST_FORK_FACT_ROOT", root.path())
                    .env(
                        "TALOS_TEST_FORK_FACT_PARENT",
                        std::process::id().to_string(),
                    )
                    .kill_on_drop(true);
                let output = tokio::time::timeout(Duration::from_secs(20), command.output())
                    .await
                    .expect("child timeout")
                    .expect("child process");
                assert!(
                    output.status.success(),
                    "independent child must recover ancestor fact: {}",
                    String::from_utf8_lossy(&output.stderr)
                );
                assert!(
                    String::from_utf8_lossy(&output.stdout)
                        .contains("FORK_ANCESTOR_TOOL_FACT_RECOVERED"),
                    "child test must actually run"
                );
            } else {
                recover(root.path(), reopened).await;
            }
            assert_eq!(
                calls.load(Ordering::SeqCst),
                1,
                "recovery must not execute the original tool"
            );
            assert_eq!(
                std::fs::read(unrelated.file_path()).expect("retained foreign transcript"),
                foreign_bytes,
                "current-session recovery must not modify unrelated history"
            );
        }
    }

    #[tokio::test]
    async fn runtime_refuses_caller_checkpoint_name_conflicts() {
        struct Conflict(&'static str);
        #[async_trait]
        impl AgentTool for Conflict {
            fn name(&self) -> &str {
                self.0
            }
            fn description(&self) -> &str {
                "caller tool"
            }
            fn parameters(&self) -> Value {
                serde_json::json!({"type":"object"})
            }
            async fn execute(&self, _: Value) -> ToolResult {
                ToolResult::success("caller")
            }
        }
        for name in ["compact_context", "history_search"] {
            let result = RuntimeBuilder::new()
                .provider(Arc::new(MockProvider::new()))
                .tool(Arc::new(Conflict(name)))
                .build();
            assert!(matches!(
                result,
                Err(RuntimeError::Agent(AgentError::ToolError(_)))
            ));
        }
    }

    #[tokio::test]
    async fn runtime_default_prompt_discloses_checkpoint_and_history_tools() {
        let provider = Arc::new(MockProvider::new().with_request_debug_builder(|messages| {
            serde_json::to_string(messages).expect("messages")
        }));
        let mut runtime = RuntimeBuilder::new()
            .provider(provider)
            .build()
            .expect("runtime");
        runtime
            .preview_request("inspect tools")
            .await
            .expect("preview");
        let status = collect_until_turn_completed(&mut runtime)
            .await
            .expect("completion");
        match status {
            TurnCompletionStatus::Success { final_text, .. } => {
                assert!(final_text.contains("compact_context"), "{final_text}");
                assert!(final_text.contains("history_search"), "{final_text}");
            }
            other => panic!("unexpected {other:?}"),
        }
        runtime.shutdown().await.expect("shutdown");
    }

    #[tokio::test]
    async fn credential_lifecycle_legacy_static_sdk_provider_injection() {
        let provider = Arc::new(talos_provider::openai::OpenAIProvider::new(
            "synthetic-i338-host-canary",
            "fixture-model",
        ));
        let mut runtime = RuntimeBuilder::new()
            .provider(provider)
            .build()
            .expect("runtime builds without credential context");
        runtime
            .preview_request("inspect legacy request")
            .await
            .expect("preview");
        let status = collect_until_turn_completed(&mut runtime)
            .await
            .expect("completion");
        match status {
            TurnCompletionStatus::Success { final_text, .. } => {
                assert!(final_text.contains("Request preview (no API call made)"));
                assert!(final_text.contains("inspect legacy request"));
                assert!(!final_text.contains("synthetic-i338-host-canary"));
            }
            other => panic!("unexpected status: {other:?}"),
        }
        runtime.shutdown().await.expect("shutdown");
    }

    #[tokio::test]
    async fn runtime_previews_request_without_submit_magic_string() {
        let provider = Arc::new(MockProvider::new().with_request_debug_builder(|messages| {
            serde_json::to_string(messages).expect("messages serialize")
        }));
        let mut runtime = RuntimeBuilder::new()
            .provider(provider)
            .build()
            .expect("runtime builds");

        runtime
            .preview_request("inspect request")
            .await
            .expect("preview request succeeds");
        let status = collect_until_turn_completed(&mut runtime)
            .await
            .expect("turn completes");

        match status {
            TurnCompletionStatus::Success { final_text, .. } => {
                assert!(final_text.contains("Request preview (no API call made)"));
                assert!(final_text.contains("inspect request"));
            }
            other => panic!("unexpected status: {other:?}"),
        }

        runtime.shutdown().await.expect("shutdown succeeds");
    }

    #[tokio::test]
    async fn runtime_builder_custom_prompt_replaces_default_identity() {
        let provider = Arc::new(MockProvider::new().with_request_debug_builder(|messages| {
            serde_json::to_string(messages).expect("messages serialize")
        }));
        let mut runtime = RuntimeBuilder::new()
            .provider(provider)
            .custom_prompt("You are Obei Buddy, a zh-CN office assistant.")
            .append_prompt("Answer in concise business Chinese.")
            .build()
            .expect("runtime builds");

        runtime
            .preview_request("inspect request")
            .await
            .expect("preview request succeeds");
        let status = collect_until_turn_completed(&mut runtime)
            .await
            .expect("turn completes");

        match status {
            TurnCompletionStatus::Success { final_text, .. } => {
                assert!(final_text.contains("You are Obei Buddy"));
                assert!(final_text.contains("Answer in concise business Chinese."));
                assert_eq!(
                    final_text.matches("Native tool calling is enabled").count(),
                    1
                );
                assert_eq!(final_text.matches("# Runtime Context").count(), 1);
                assert!(final_text.contains("Respect denials"));
                assert!(!final_text.contains("# Notebook"));
                assert!(
                    !final_text.contains("You are Talos, an AI coding assistant"),
                    "custom prompt should replace the default Talos identity"
                );
            }
            other => panic!("unexpected status: {other:?}"),
        }

        runtime.shutdown().await.expect("shutdown succeeds");
    }
}

#[cfg(test)]
#[path = "native_pull_approval_tests.rs"]
mod native_pull_approval_tests;

#[cfg(test)]
mod tool_cleanup_finalizer_tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};
    use talos_core::tool::{ToolCleanupError, ToolCleanupOwner, ToolCleanupReceipt};

    struct Owner {
        sealed: AtomicBool,
        fail: bool,
    }
    #[async_trait::async_trait]
    impl ToolCleanupReceipt for Owner {
        async fn wait(&self, _: std::time::Duration) -> Result<(), ToolCleanupError> {
            assert!(self.sealed.load(Ordering::SeqCst), "seal must precede wait");
            if self.fail {
                Err(ToolCleanupError::Unconfirmed)
            } else {
                Ok(())
            }
        }
    }
    impl ToolCleanupOwner for Owner {
        fn seal(&self) {
            self.sealed.store(true, Ordering::SeqCst);
        }
    }

    #[tokio::test]
    async fn retained_tool_owner_is_sealed_and_cleanup_failure_is_reported() {
        for fail in [false, true] {
            let owner = Arc::new(Owner {
                sealed: AtomicBool::new(false),
                fail,
            });
            let finalizer = ToolCleanupRuntimeFinalizer {
                owners: vec![owner.clone()],
                seal_failed: AtomicBool::new(false),
            };
            assert!(!owner.sealed.load(Ordering::SeqCst));
            finalizer.seal_admission();
            finalizer.seal_admission();
            assert_eq!(finalizer.finalize().await.is_err(), fail);
        }
    }
}

#[cfg(all(test, unix))]
mod owned_process_shutdown_tests {
    use super::*;
    use async_trait::async_trait;
    use serde_json::{Value, json};
    use std::time::Duration;
    use talos_core::tool::*;
    use talos_permission::{AdmittedInvocation, PermissionRequest};
    use talos_provider::mock::MockProvider;
    use talos_sandbox::{OwnedCommandExecutor, OwnedCommandOperation};
    struct ProcessTool {
        root: PathBuf,
        owner: Arc<OwnedCommandExecutor>,
    }
    struct ProcessPlan {
        root: PathBuf,
        operation: OwnedCommandOperation,
        identity: PreparedPlanIdentity,
        provenance: ToolProvenance,
        facets: Vec<ToolPermissionFacet>,
        input: Value,
    }
    #[async_trait]
    impl AgentTool for ProcessTool {
        fn name(&self) -> &str {
            "process_fixture"
        }
        fn description(&self) -> &str {
            "owned process cancellation fixture"
        }
        fn parameters(&self) -> Value {
            json!({"type":"object"})
        }
        fn cleanup_receipt(&self) -> Option<Arc<dyn ToolCleanupOwner>> {
            Some(self.owner.clone())
        }
        async fn execute(&self, _: Value) -> ToolResult {
            panic!("prepared route required")
        }
        fn prepare_normalized_with_provenance(
            &self,
            input: &Value,
            provenance: ToolProvenance,
        ) -> Result<Option<Box<dyn PreparedNormalToolInvocation>>, String> {
            Ok(Some(Box::new(ProcessPlan {
                root: self.root.clone(),
                operation: self.owner.operation(),
                identity: PreparedPlanIdentity::new(),
                provenance,
                // Test-only auto-admission permits exercising the real execution path.
                facets: vec![ToolPermissionFacet::new(ToolNature::Read)],
                input: input.clone(),
            })))
        }
    }
    #[async_trait]
    impl PreparedNormalToolInvocation for ProcessPlan {
        fn plan_identity(&self) -> Option<&PreparedPlanIdentity> {
            Some(&self.identity)
        }
        fn permission_profile(&self) -> &[ToolPermissionFacet] {
            &self.facets
        }
        fn cleanup_receipt(&self) -> Option<Arc<dyn ToolCleanupReceipt>> {
            Some(Arc::new(self.operation.cleanup_receipt()))
        }
        async fn execute(
            self: Box<Self>,
            admission: Box<dyn std::any::Any + Send>,
        ) -> ToolExecutionOutput {
            let proof = admission
                .downcast::<AdmittedInvocation>()
                .expect("real admission");
            proof
                .consume_for_prepared(
                    &PermissionRequest::new(
                        "process_fixture",
                        self.provenance.clone(),
                        &self.facets,
                        &self.input,
                    ),
                    &self.identity,
                )
                .expect("bound proof");
            let mut command = std::process::Command::new("sh");
            command.current_dir(&self.root).args([
                "-c",
                "(sleep 2; printf forbidden > delayed) & printf ready > ready; wait",
            ]);
            let result = self
                .operation
                .execute(command, Duration::from_secs(20), 1024)
                .await;
            ToolExecutionOutput::error(format!("fixture result: {result:?}"))
        }
    }

    #[tokio::test]
    async fn runtime_shutdown_reaps_descendants_and_seals_owner() {
        for options in [
            ShutdownOptions::interrupt(Duration::from_secs(5)).expect("interrupt"),
            ShutdownOptions::finish_current(Duration::from_secs(5), Duration::from_millis(50))
                .expect("finish current"),
        ] {
            tokio::time::timeout(Duration::from_secs(15), async {
                let root = tempfile::tempdir().expect("tempdir");
                let owner = Arc::new(OwnedCommandExecutor::default());
                let provider = MockProvider::new().with_tool_call("process_fixture", json!({}));
                let runtime = RuntimeBuilder::new()
                    .provider(Arc::new(provider))
                    .tool(Arc::new(ProcessTool {
                        root: root.path().into(),
                        owner: owner.clone(),
                    }))
                    .build()
                    .expect("runtime");
                runtime.submit("run fixture").await.expect("submit");
                while !root.path().join("ready").exists() {
                    tokio::time::sleep(Duration::from_millis(5)).await;
                }
                let report = runtime
                    .shutdown_with(options)
                    .await
                    .expect("shutdown report");
                assert!(report.is_complete(), "{report:?}");
                let mut command = std::process::Command::new("sh");
                command
                    .current_dir(root.path())
                    .args(["-c", "printf forbidden > after_shutdown"]);
                assert!(
                    owner
                        .operation()
                        .execute(command, Duration::from_secs(1), 1024)
                        .await
                        .is_err()
                );
                tokio::time::sleep(Duration::from_millis(2100)).await;
                assert!(!root.path().join("delayed").exists());
                assert!(!root.path().join("after_shutdown").exists());
            })
            .await
            .expect("runtime deadline");
        }
    }
}

#[cfg(all(test, any(unix, windows)))]
mod checkpoint_coding_tests;

#[cfg(all(test, feature = "shared-composition", unix))]
mod validation_dispatch_tests;

#[cfg(test)]
mod approval_history_tests;
