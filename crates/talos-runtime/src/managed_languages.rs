//! Explicit one-session use of installed languages. The embedding host owns
//! the consent UI and authenticates the initial publisher pin independently.
//! Only the private preview contains identifying store and publisher details.

#[cfg(test)]
mod tests;

use super::{
    RuntimeBuilder, RuntimeError, RuntimeFinalizer, RuntimeHandle, RuntimeResult,
    ShutdownFinalizerId, ToolRegistry, shutdown,
};
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
    time::Duration,
};
use talos_plugin::signed::{
    self,
    discovery::{Kind, Source},
    session::{self, Binding},
};
use talos_text::{LanguageRoutes, SharedLanguageProvider};
pub use tokio_util::sync::CancellationToken;

pub use talos_plugin::signed::download::Language;

/// Closed, path-free diagnostics. Inspect the local inventory separately for details.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum AdmissionError {
    /// A choice was missing, repeated, stale or for different inputs.
    #[error("review and approve one or two distinct current language previews")]
    Choice,
    /// A registered tool or capability conflicts with this selection.
    #[error("check the workspace and the winning built-in symbol tools and component names")]
    Conflict,
    /// The private installation or its current policy prevented admission.
    #[error("check the private store, signed installation, expiry and local policy")]
    Store,
    /// A writer is active or verification exceeded its budget.
    #[error("verification busy or timed out, review the installation again")]
    Busy,
    /// The verification worker failed.
    #[error("language verification worker unavailable")]
    Worker,
}

impl From<signed::Error> for AdmissionError {
    fn from(error: signed::Error) -> Self {
        match error {
            signed::Error::Consent => Self::Choice,
            signed::Error::Conflict => Self::Conflict,
            signed::Error::Busy | signed::Error::Cancelled => Self::Busy,
            signed::Error::Dependency => Self::Worker,
            _ => Self::Store,
        }
    }
}

/// Private review for the operator. Do not log, persist or send to a model.
pub struct Preview {
    details: serde_json::Value,
    language: Language,
    digest: String,
}

impl Preview {
    /// Present all fields privately along with the application, workspace and session.
    pub fn details(&self) -> &serde_json::Value {
        &self.details
    }

    /// Digest of the original signed-session preview, before JSON presentation.
    pub fn digest(&self) -> &str {
        &self.digest
    }

    /// Consume only after a fresh, explicit decision for this runtime.
    /// The application is responsible for obtaining the human decision.
    pub fn approve(self) -> ApprovedLanguage {
        ApprovedLanguage(self.language, self.digest)
    }
}

/// One consumed preview. Opaque and single use to avoid accidentally sharing
/// CLI choices, configuration or approvals across sessions.
pub struct ApprovedLanguage(Language, String);

async fn worker<T: Send + 'static>(
    cancellation: &CancellationToken,
    run: impl FnOnce(CancellationToken) -> Result<T, AdmissionError> + Send + 'static,
) -> RuntimeResult<T> {
    let runtime =
        tokio::runtime::Handle::try_current().map_err(|_| RuntimeError::AsyncRuntimeUnavailable)?;
    let stop = cancellation.child_token();
    let _guard = stop.clone().drop_guard();
    tokio::select! {
        biased;
        _ = cancellation.cancelled() => Err(RuntimeError::StartupCancelled),
        result = runtime.spawn_blocking(move || run(stop)) => {
            if cancellation.is_cancelled() {
                return Err(RuntimeError::StartupCancelled);
            }
            Ok(result.map_err(|_| AdmissionError::Worker)??)
        }
    }
}

/// Inspect one language offline without executing a guest or saving a choice.
/// The store must be an absolute private directory controlled by the host.
/// Discard the preview on decline. Dropping this future requests cancellation.
pub async fn preview(
    store: PathBuf,
    language: Language,
    cancellation: CancellationToken,
) -> RuntimeResult<Preview> {
    worker(&cancellation, move |stop| {
        let evidence =
            session::preview(&store, language, Default::default(), || stop.is_cancelled())?;
        Ok(Preview {
            digest: evidence.approval_digest()?,
            details: serde_json::to_value(evidence).map_err(|_| AdmissionError::Store)?,
            language,
        })
    })
    .await
}

/// A local observation, never proof of current authorization.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct LanguageStatus {
    /// Language selected for this session.
    pub language: Language,
    /// Checked package name.
    pub bundle_id: &'static str,
    /// Sole component in the admitted language package.
    pub component_id: &'static str,
    /// Pinned version, unaffected by later installation changes.
    pub version: String,
    /// Execution format of this component.
    pub carrier: &'static str,
    /// Discovery origin. Does not identify a publisher or guarantee official status.
    pub source: Kind,
    /// Whether this runtime completed the guest's first ABI probe.
    pub initialized: bool,
    /// Whether this registration has stopped admitting calls.
    pub retired: bool,
}

struct Entry {
    status: LanguageStatus,
    binding: Option<Binding>,
}

impl Entry {
    fn observe(&mut self) {
        if let Some(binding) = &self.binding {
            self.status.initialized = binding.is_initialized();
            self.status.retired = !binding.is_active();
        }
    }
}

pub(super) struct Session {
    entries: Mutex<Vec<Entry>>,
    // Only this session and clones of the private tool provider hold this gate.
    active: Arc<std::sync::atomic::AtomicBool>,
}

impl Session {
    fn new(bindings: Vec<Binding>, active: Arc<std::sync::atomic::AtomicBool>) -> Self {
        let entries = bindings
            .into_iter()
            .map(|binding| {
                let language = binding.language();
                Entry {
                    status: LanguageStatus {
                        language,
                        bundle_id: language.id(),
                        component_id: language.id(),
                        version: binding.version().to_owned(),
                        carrier: "wasm",
                        source: Kind::Managed,
                        initialized: false,
                        retired: false,
                    },
                    binding: Some(binding),
                }
            })
            .collect();
        Self {
            entries: Mutex::new(entries),
            active,
        }
    }

    fn statuses(&self) -> Vec<LanguageStatus> {
        self.entries
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .iter_mut()
            .map(|entry| {
                entry.observe();
                entry.status.clone()
            })
            .collect()
    }
}

// The controller may outlive the actor. Drop the owning bindings at the
// fence and let in-flight tool contexts release their own last lease.
impl RuntimeFinalizer for Session {
    fn seal_admission(&self) {
        self.active
            .store(false, std::sync::atomic::Ordering::Release);
        for entry in self
            .entries
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .iter_mut()
        {
            if let Some(binding) = entry.binding.take() {
                binding.stop();
                entry.status.initialized = binding.is_initialized();
                entry.status.retired = true;
            }
        }
    }

    fn seal_during_grace(&self) -> bool {
        true
    }
    fn identifier(&self) -> ShutdownFinalizerId {
        ShutdownFinalizerId::new("managed_languages")
    }
    fn order(&self) -> u16 {
        80
    }
    fn cap(&self) -> Duration {
        Duration::from_secs(5)
    }
    fn finalize(&self) -> shutdown::RuntimeFinalizerFuture {
        self.seal_admission();
        // Dropping a tool future cannot interrupt an already running blocking
        // worker. Do not report completion while it can retain a version lease.
        // The coordinator applies the smaller of our cap and its total deadline.
        let active = Arc::downgrade(&self.active);
        Box::pin(async move {
            while active.strong_count() > 1 {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
            Ok(())
        })
    }
}

pub(super) struct ActorGuard(pub(super) Arc<Session>);
impl Drop for ActorGuard {
    fn drop(&mut self) {
        self.0.seal_admission();
    }
}

impl RuntimeHandle {
    /// Local snapshots only. Observing them never loads a guest or reopens the store.
    pub fn managed_languages(&self) -> Vec<LanguageStatus> {
        self.languages
            .as_ref()
            .map(|s| s.statuses())
            .unwrap_or_default()
    }
}

fn inventory(
    registry: &ToolRegistry,
    choices: &[ApprovedLanguage],
) -> Result<Vec<Source>, AdmissionError> {
    if !(1..=2).contains(&choices.len()) || (choices.len() == 2 && choices[0].0 == choices[1].0) {
        return Err(AdmissionError::Choice);
    }
    for symbol in talos_tools::symbol_tool_contributions(PathBuf::new()) {
        if !registry.is_builtin_instance(symbol.name()) {
            return Err(AdmissionError::Conflict);
        }
    }
    for ApprovedLanguage(language, _) in choices {
        if registry.get(language.id()).is_some()
            || registry
                .get(&format!("language.{}", language.name()))
                .is_some()
        {
            return Err(AdmissionError::Conflict);
        }
    }
    Ok(registry
        .list()
        .into_iter()
        .filter(|tool| registry.is_builtin_instance(tool.name()))
        .map(|tool| Source::BuiltIn(tool.name().to_owned()))
        .collect())
}

impl RuntimeBuilder {
    /// Start a runtime with one or two freshly approved installed languages.
    /// Configure the workspace before adding shared tools, or use the coding
    /// preset. The four winning symbol tools must all be built-ins.
    ///
    /// No automatic fallback on rejection. Use a new ordinary builder only on
    /// a deliberate decision to proceed without the requested guests. Startup
    /// cancellation has the same publication boundary as [Self::build_cancellable].
    pub async fn build_with_languages(
        mut self,
        store: PathBuf,
        choices: Vec<ApprovedLanguage>,
        cancellation: CancellationToken,
    ) -> RuntimeResult<RuntimeHandle> {
        tokio::runtime::Handle::try_current().map_err(|_| RuntimeError::AsyncRuntimeUnavailable)?;
        if self.provider.is_none() {
            return Err(RuntimeError::MissingProvider);
        }
        if cancellation.is_cancelled() {
            return Err(RuntimeError::StartupCancelled);
        }
        if self
            .shared_tools_root
            .as_ref()
            .is_some_and(|root| root != &self.workspace_root)
        {
            return Err(AdmissionError::Conflict.into());
        }

        let stop = cancellation.child_token();
        let _guard = stop.clone().drop_guard();
        self.prepare_history(&stop).await?;
        let mut registry = self.prepare_registry()?;
        let sources = inventory(&registry, &choices)?;
        let bindings = worker(&stop, move |cancel| {
            let approved = choices
                .iter()
                .map(|ApprovedLanguage(lang, digest)| (*lang, digest.as_str()))
                .collect::<Vec<_>>();
            // No other language loader in this builder. All winning tool names
            // were checked above, including caller-owned tools.
            Ok(session::bind_deferred(
                &store,
                &approved,
                &sources,
                Default::default(),
                Default::default(),
                || cancel.is_cancelled(),
            )?)
        })
        .await?;
        let routes = LanguageRoutes::new(
            bindings
                .iter()
                .map(|binding| {
                    let lang = binding.language();
                    (
                        lang.name().to_owned(),
                        lang.id().to_owned(),
                        binding.context(),
                    )
                })
                .collect(),
        )
        .map_err(|_| AdmissionError::Conflict)?;
        let active = Arc::new(std::sync::atomic::AtomicBool::new(true));
        let provider = SharedLanguageProvider::new_with_gate(Box::new(routes), active.clone());
        for tool in talos_tools::symbol_tool_contributions_with_provider(
            self.workspace_root.clone(),
            Some(provider),
        ) {
            registry
                .replace_builtin(tool.tool().clone())
                .map_err(|_| AdmissionError::Conflict)?;
        }
        let session = Arc::new(Session::new(bindings, active));
        self.shutdown_finalizers.push(session.clone());
        self.start(Some(stop), registry, Some(session))
    }
}
