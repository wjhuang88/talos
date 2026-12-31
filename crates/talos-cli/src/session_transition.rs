//! Session runtime transition service.
//!
//! Provides atomic prepare/commit/rollback for replacing the active
//! [`AppServerSession`] without splitting Agent context, persistence,
//! conversation state, or visible history across different sessions.
//!
//! This is SESSION-001-A: the infrastructure that SESSION-001-B (new/resume)
//! and SESSION-001-C (fork) consume.

use std::sync::{Arc, Mutex, OnceLock};

use talos_agent::{PendingSchedulerActor, session::AppServerSession};
use talos_core::session::{SessionHandle, SessionOp};
use talos_session::{PendingSubmissionStore, Session, SessionRuntimeActivation};

use crate::mcp_runtime::McpSessionRuntime;
use tokio::sync::{mpsc, watch};
use tokio::task::JoinHandle;
use tokio_util::sync::CancellationToken;

/// Bind diagnostics and execution to one runtime, including across proxies.
#[derive(Clone)]
pub(crate) struct SessionPlugins {
    /// Shared by the actor and every proxy. Serialize interactive language
    /// publication with retirement even when there is no explicit provider.
    pub retired: Arc<Mutex<bool>>,
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    pub computer: Option<Arc<crate::computer::tui::Binding>>,
    pub languages: Option<Arc<crate::language_routing::SessionLanguages>>,
    pub sources: Arc<[talos_plugin::signed::discovery::Source]>,
    pub loaded: Arc<[talos_conversation::LoadedPluginDiagnostic]>,
}

struct SenderRecord {
    sender: mpsc::WeakSender<SessionOp>,
    generation: Option<u64>,
    plugins: Option<SessionPlugins>,
}

type SenderGenerationRegistry = Vec<SenderRecord>;

fn sender_generation_registry() -> &'static Mutex<SenderGenerationRegistry> {
    static REGISTRY: OnceLock<Mutex<SenderGenerationRegistry>> = OnceLock::new();
    REGISTRY.get_or_init(|| Mutex::new(Vec::new()))
}

pub(crate) fn register_generation_bound_sender(sender: &mpsc::Sender<SessionOp>, generation: u64) {
    let mut registry = sender_generation_registry()
        .lock()
        .expect("session sender generation registry poisoned");
    let record = sender_record(&mut registry, sender);
    record.generation = Some(generation);
}

fn sender_record<'a>(
    registry: &'a mut SenderGenerationRegistry,
    sender: &mpsc::Sender<SessionOp>,
) -> &'a mut SenderRecord {
    registry.retain(|item| item.sender.upgrade().is_some());
    let index = registry
        .iter()
        .position(|item| {
            item.sender
                .upgrade()
                .is_some_and(|s| s.same_channel(sender))
        })
        .unwrap_or_else(|| {
            registry.push(SenderRecord {
                sender: sender.downgrade(),
                generation: None,
                plugins: None,
            });
            registry.len() - 1
        });
    &mut registry[index]
}

// Sources belong to the exact runtime, even when a resumed Session reuses a
// generation number. Attaching diagnostics never makes a sender authoritative.
pub(crate) fn attach_session_plugins(sender: &mpsc::Sender<SessionOp>, plugins: SessionPlugins) {
    if let Ok(mut registry) = sender_generation_registry().lock() {
        sender_record(&mut registry, sender).plugins = Some(plugins);
    }
}

pub(crate) fn session_plugins(sender: &mpsc::Sender<SessionOp>) -> Option<SessionPlugins> {
    if sender.is_closed() {
        return None;
    }
    let registry = sender_generation_registry().lock().ok()?;
    registry
        .iter()
        .find(|item| {
            item.sender
                .upgrade()
                .is_some_and(|s| s.same_channel(sender))
        })?
        .plugins
        .clone()
}

/// Returns the composition-root generation bound to one exact command Sender.
///
/// The registry stores weak Sender references, so observing a route never keeps
/// a retired Actor command channel alive. Production senders are registered
/// before they are published through the lifecycle watch boundary.
pub(crate) fn authoritative_generation_for_sender(sender: &mpsc::Sender<SessionOp>) -> Option<u64> {
    let mut registry = sender_generation_registry()
        .lock()
        .expect("session sender generation registry poisoned");
    let mut generation = None;
    registry.retain(|item| {
        let Some(existing) = item.sender.upgrade() else {
            return false;
        };
        if existing.same_channel(sender) {
            generation = item.generation;
        }
        true
    });
    generation
}

/// One exact Session Actor command route.
///
/// A target owns both the Actor SQ and the authoritative generation. Consumers
/// receive a normal bounded sender created by [`Self::bind_sender`]; that proxy
/// seals each new structured submission to this exact target before forwarding
/// it. Targeted interrupts retain the caller's generation so the Actor can
/// reject delayed commands instead of having the proxy rewrite their intent.
/// An old proxy remains bound to the old Actor and can never be adopted by a
/// later lifecycle (ADR-056).
#[derive(Clone)]
struct SessionCommandTarget {
    sq_tx: mpsc::Sender<SessionOp>,
    languages: Option<Arc<crate::language_routing::SessionLanguages>>,
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    computer: Option<Arc<crate::computer::tui::Binding>>,
    generation: u64,
    route_cancel: CancellationToken,
    retired: Option<Arc<Mutex<bool>>>,
}

impl SessionCommandTarget {
    #[must_use]
    fn new(sq_tx: mpsc::Sender<SessionOp>, generation: u64) -> Self {
        let plugins = session_plugins(&sq_tx);
        Self {
            retired: plugins.as_ref().map(|p| p.retired.clone()),
            #[cfg(any(target_os = "linux", target_os = "macos", windows))]
            computer: plugins.as_ref().and_then(|p| p.computer.clone()),
            languages: plugins.and_then(|p| p.languages),
            sq_tx,
            generation,
            route_cancel: CancellationToken::new(),
        }
    }

    /// Creates a bounded command proxy permanently bound to this Actor target.
    ///
    /// Reconciliation retains the original immutable generation because it is
    /// observational and may query an older accepted identity. New submissions
    /// are sealed to this target; targeted interrupts remain immutable and are
    /// validated by the Actor against both generation and Turn ID.
    #[must_use]
    fn bind_sender(&self) -> mpsc::Sender<SessionOp> {
        let (proxy_tx, mut proxy_rx) = mpsc::channel(512);
        register_generation_bound_sender(&proxy_tx, self.generation);
        if let Some(plugins) = session_plugins(&self.sq_tx) {
            attach_session_plugins(&proxy_tx, plugins);
        }
        let target = self.clone();
        tokio::spawn(async move {
            loop {
                let operation = tokio::select! {
                    biased;
                    _ = target.route_cancel.cancelled() => break,
                    operation = proxy_rx.recv() => operation,
                };
                let Some(operation) = operation else {
                    break;
                };
                let operation = target.bind_operation(operation);
                if target.sq_tx.send(operation).await.is_err() {
                    break;
                }
            }
        });
        proxy_tx
    }

    fn bind_operation(&self, mut operation: SessionOp) -> SessionOp {
        match &mut operation {
            SessionOp::SubmitStructured { submission }
            | SessionOp::SubmitStructuredTracked { submission, .. } => {
                submission.sender_generation = self.generation;
            }
            SessionOp::Submit { .. }
            | SessionOp::SubmitMultimodal { .. }
            | SessionOp::PreviewRequest { .. }
            | SessionOp::ReconcileStructured { .. }
            | SessionOp::ReconcileStructuredTracked { .. }
            | SessionOp::SubmitStructuredReconcile { .. }
            | SessionOp::SubmitStructuredReconcileTracked { .. }
            | SessionOp::SetSkillContext { .. }
            | SessionOp::ForkDurable { .. }
            | SessionOp::ForkHistory { .. }
            | SessionOp::CaptureOrdinaryFork { .. }
            | SessionOp::InterruptTurn { .. }
            | SessionOp::Compact { .. }
            | SessionOp::CancelCompact { .. }
            | SessionOp::CancelPausedSubmission { .. }
            | SessionOp::Interrupt
            | SessionOp::Shutdown => {}
        }
        operation
    }

    fn publish_languages(&self) {
        if let Some(languages) = &self.languages {
            languages.publish();
        }
    }

    fn cancel_routes(&self) {
        if let Some(retired) = &self.retired
            && let Ok(mut flag) = retired.lock()
        {
            *flag = true;
        }
        #[cfg(any(target_os = "linux", target_os = "macos", windows))]
        if let Some(computer) = &self.computer {
            computer.retire();
        }
        if let Some(languages) = &self.languages {
            languages.retire();
            // Retained command senders must not keep retired guests or their
            // diagnostics in the process-wide sender table.
            if let Ok(mut registry) = sender_generation_registry().lock() {
                for record in registry.iter_mut() {
                    if record
                        .plugins
                        .as_ref()
                        .and_then(|p| p.languages.as_ref())
                        .is_some_and(|other| Arc::ptr_eq(languages, other))
                    {
                        record.plugins = None;
                    }
                }
            }
        }
        self.route_cancel.cancel();
    }

    /// Reliably queues shutdown behind the finite raw SQ backlog and waits
    /// until the Actor receiver has closed. No bounded-queue `Full` result is
    /// discarded at this ownership boundary.
    async fn shutdown_actor(&self) {
        if self.sq_tx.send(SessionOp::Shutdown).await.is_ok() {
            self.sq_tx.closed().await;
        }
    }
}

/// Result of a successful [`SessionTransition::commit`].
pub struct CommitResult {
    /// The session that was active before the transition.
    pub old_session: Session,
    /// The stopped command target owned by the old Session before retirement.
    old_target: SessionCommandTarget,
    /// The handle for the newly active session actor. Its SQ sender is the
    /// generation-binding proxy, not the raw Actor sender.
    pub new_handle: SessionHandle,
    publication_ready: CancellationToken,
}

struct SessionResources {
    _mcp: McpSessionRuntime,
    provider: crate::provider_setup::ProviderOwner,
}

impl SessionResources {
    async fn shutdown(&self) {
        if let Err(error) = self.provider.shutdown().await {
            tracing::warn!(%error,"Session provider shutdown incomplete");
        }
    }
}

struct ActiveRuntime {
    actor_join: JoinHandle<()>,
    scheduler_cancel: CancellationToken,
    scheduler_join: JoinHandle<()>,
    publication_abort: CancellationToken,
    resources: Option<SessionResources>,
}

struct PreparedSession {
    handle: SessionHandle,
    session: Session,
    plugins: Option<SessionPlugins>,
}

pub struct SessionTransition {
    active_target: SessionCommandTarget,
    active_session: Session,
    permission_state: Option<Arc<talos_permission::PermissionSessionState>>,
    approval_binding: Option<talos_tui::ApprovalBinding>,
    active_runtime: Option<ActiveRuntime>,
    retiring_runtime: Option<JoinHandle<Option<crate::provider_setup::ProviderOwner>>>,
    pending_shutdown: Option<crate::provider_setup::ProviderOwner>,
    prepared: Option<PreparedSession>,
    quiesced_generation: Option<u64>,
    quiesced_lease: Option<talos_session::SessionRuntimeLease>,
    quiesced_activation: Option<SessionRuntimeActivation>,
    prepared_resources: Option<SessionResources>,
}

impl SessionTransition {
    /// Creates the transition owner by rehydrating the durable generation for
    /// the active logical Session. A process restart therefore preserves the
    /// authority that owns accepted pending work.
    pub fn new(sq_tx: mpsc::Sender<SessionOp>, session: Session) -> Result<Self, String> {
        let generation = PendingSubmissionStore::for_session(&session)
            .runtime_generation()
            .map_err(|error| format!("failed to load Session runtime generation: {error}"))?;
        register_generation_bound_sender(&sq_tx, generation);
        let active_target = SessionCommandTarget::new(sq_tx, generation);
        active_target.publish_languages();
        Ok(Self {
            active_target,
            active_session: session,
            permission_state: None,
            approval_binding: None,
            active_runtime: None,
            retiring_runtime: None,
            pending_shutdown: None,
            prepared: None,
            quiesced_generation: None,
            quiesced_lease: None,
            quiesced_activation: None,
            prepared_resources: None,
        })
    }

    /// Installs the TUI permission state reset by each successful runtime
    /// publication boundary.
    pub fn attach_permission_state(
        &mut self,
        state: Arc<talos_permission::PermissionSessionState>,
    ) {
        self.permission_state = Some(state);
    }

    /// Installs synchronous invalidation for TUI observations at publication.
    pub fn attach_approval_binding(&mut self, binding: talos_tui::ApprovalBinding) {
        self.approval_binding = Some(binding);
    }

    /// Returns the authoritative generation of the currently active Actor.
    #[must_use]
    pub fn active_generation(&self) -> u64 {
        self.active_target.generation
    }

    /// Returns the logical Session currently owned by this transition boundary.
    #[must_use]
    pub fn active_session(&self) -> Session {
        self.active_session.clone()
    }

    /// Creates the exact generation-bound route published to the Bridge and
    /// Scheduler for the current Actor.
    #[must_use]
    pub fn bind_active_sender(&self) -> mpsc::Sender<SessionOp> {
        self.active_target.bind_sender()
    }

    /// Attaches the initial production Actor and Scheduler tasks so a later
    /// replacement can cancel and await both owners before publication.
    pub fn attach_active_runtime(
        &mut self,
        actor_join: JoinHandle<()>,
        scheduler_cancel: CancellationToken,
        scheduler_join: JoinHandle<()>,
    ) -> Result<(), String> {
        if self.active_runtime.is_some() {
            return Err("the active Session runtime is already attached".to_string());
        }
        self.active_runtime = Some(ActiveRuntime {
            actor_join,
            scheduler_cancel,
            scheduler_join,
            publication_abort: CancellationToken::new(),
            resources: None,
        });
        Ok(())
    }

    /// Bind the initial MCP manager and credential owner to the active session.
    pub fn attach_active_resources(
        &mut self,
        runtime: McpSessionRuntime,
        provider: crate::provider_setup::ProviderOwner,
    ) -> Result<(), String> {
        let active = self
            .active_runtime
            .as_mut()
            .ok_or_else(|| "attach the active Actor runtime before MCP ownership".to_string())?;
        active.resources = Some(SessionResources {
            _mcp: runtime,
            provider,
        });
        Ok(())
    }

    /// Transfer both owners when the prepared replacement becomes active.
    pub fn prepare_resources(
        &mut self,
        runtime: McpSessionRuntime,
        provider: crate::provider_setup::ProviderOwner,
    ) -> Result<(), String> {
        if self.prepared_resources.is_some() {
            return Err("an MCP runtime is already prepared".to_string());
        }
        self.prepared_resources = Some(SessionResources {
            _mcp: runtime,
            provider,
        });
        Ok(())
    }

    /// Durably fences and retires the active runtime before a same-Session
    /// replacement reads its canonical final transcript.
    ///
    /// Callers must complete Provider, MCP, tool, skill and context preparation
    /// before entering this boundary. Once it returns, generation G cannot
    /// accept new durable custody, old command routes are revoked, and the old
    /// Scheduler and Actor have terminated. Reading the transcript afterwards
    /// therefore observes every old-generation Turn completed during retirement.
    /// Durably stages an exact model activation while fencing the old generation.
    ///
    /// The sidecar update and generation fence share the same SQLite immediate
    /// transaction. The returned generation is not runnable until the caller
    /// durably appends the matching transcript marker and commits the activation.
    pub async fn quiesce_same_session_for_activation(
        &mut self,
        session: &Session,
        activation: &SessionRuntimeActivation,
    ) -> Result<u64, String> {
        if session.id != self.active_session.id {
            return Err(
                "activation quiesce requires the currently active logical Session".to_string(),
            );
        }
        if self.prepared.is_some() {
            return Err(
                "cannot quiesce while a session transition is already prepared".to_string(),
            );
        }
        if let Some(generation) = self.quiesced_generation {
            if generation == activation.generation
                && self.quiesced_activation.as_ref() == Some(activation)
            {
                self.acquire_quiesced_ownership(session)?;
                return Ok(generation);
            }
            return Err(format!(
                "Session is already quiesced at generation {generation}, not activation generation {}",
                activation.generation
            ));
        }

        let next_generation = PendingSubmissionStore::for_session(session)
            .stage_runtime_activation(self.active_generation(), activation)
            .map_err(|error| format!("failed to stage Session runtime activation: {error}"))?;
        self.retire_active_runtime().await?;
        self.quiesced_generation = Some(next_generation);
        self.quiesced_activation = Some(activation.clone());
        self.acquire_quiesced_ownership(session)?;
        Ok(next_generation)
    }

    #[cfg(test)]
    pub async fn quiesce_same_session(&mut self, session: &Session) -> Result<u64, String> {
        if session.id != self.active_session.id {
            return Err("quiesce requires the currently active logical Session".to_string());
        }
        if self.prepared.is_some() {
            return Err(
                "cannot quiesce while a session transition is already prepared".to_string(),
            );
        }
        if let Some(generation) = self.quiesced_generation {
            self.acquire_quiesced_ownership(session)?;
            return Ok(generation);
        }

        let next_generation = PendingSubmissionStore::for_session(session)
            .advance_runtime_generation(self.active_generation())
            .map_err(|error| format!("failed to fence Session runtime generation: {error}"))?;
        self.retire_active_runtime().await?;
        self.quiesced_generation = Some(next_generation);
        self.acquire_quiesced_ownership(session)?;
        Ok(next_generation)
    }

    fn acquire_quiesced_ownership(&mut self, session: &Session) -> Result<(), String> {
        if self.quiesced_lease.is_none() {
            self.quiesced_lease = Some(
                talos_session::SessionRuntimeLease::acquire(&session.file_path)
                    .map_err(|error| format!("cannot own retired Session preparation: {error}"))?,
            );
        }
        self.quiesced_lease
            .as_ref()
            .expect("ownership acquired")
            .check_transcript(&session.file_path)
            .map_err(|error| error.to_string())?;
        let generation = PendingSubmissionStore::for_session(session)
            .runtime_generation()
            .map_err(|error| error.to_string())?;
        if self.quiesced_generation != Some(generation) {
            return Err("retired Session generation changed before preparation".into());
        }
        if let Some(expected) = &self.quiesced_activation {
            let state = PendingSubmissionStore::for_session(session)
                .runtime_state()
                .map_err(|error| error.to_string())?;
            if state.as_ref().map(|state| &state.activation) != Some(expected) {
                return Err("retired Session activation changed before preparation".into());
            }
        }
        Ok(())
    }

    pub fn prepare(&mut self, handle: SessionHandle, session: Session) -> Result<(), String> {
        if self.prepared.is_some() {
            return Err(
                "a session transition is already prepared — commit or rollback first".to_string(),
            );
        }
        // The candidate owns its plugins across the retirement await. Rollback
        // or cancellation must not leave instances in the global sender table.
        let plugins = sender_generation_registry()
            .lock()
            .map_err(|_| "session sender generation registry poisoned".to_string())
            .map(|mut registry| sender_record(&mut registry, &handle.sq_tx).plugins.take())?;
        self.prepared = Some(PreparedSession {
            handle,
            session,
            plugins,
        });
        Ok(())
    }

    /// Commits one Actor replacement with an acknowledged fence-and-handoff.
    ///
    /// For the same logical Session, durable admission and generation advance
    /// are serialized in one SQLite transaction. Callers that need canonical
    /// final history first use [`Self::quiesce_same_session`], then prepare the
    /// replacement from the post-retirement transcript. Other transitions fence
    /// and retire here. In both paths the generation-G+1 Actor is published only
    /// after generation G has lost process-local authority.
    pub async fn commit(
        &mut self,
        mut actor: AppServerSession,
        pending_scheduler: PendingSchedulerActor,
    ) -> Result<CommitResult, String> {
        let prepared = self
            .prepared
            .as_ref()
            .ok_or_else(|| "no prepared transition to commit".to_string())?;
        let target_session = prepared.session.clone();
        let same_logical_session = target_session.id == self.active_session.id;
        let quiesced_generation = self.quiesced_generation;
        if same_logical_session && quiesced_generation.is_some() {
            self.acquire_quiesced_ownership(&target_session)?;
        }
        let pending_store = PendingSubmissionStore::for_session(&target_session);
        let next_generation = if same_logical_session {
            if let Some(generation) = quiesced_generation {
                generation
            } else {
                pending_store
                    .advance_runtime_generation(self.active_generation())
                    .map_err(|error| {
                        format!("failed to fence Session runtime generation: {error}")
                    })?
            }
        } else {
            pending_store.runtime_generation().map_err(|error| {
                format!("failed to load target Session runtime generation: {error}")
            })?
        };
        let mut prepared = self
            .prepared
            .take()
            .expect("prepared transition was checked before the durable fence");
        let old_target = self.active_target.clone();
        // Keep prepared resources in this future so cancellation during retirement
        // cannot leave a stale MCP preparation blocking a retry.
        let prepared_resources = self.prepared_resources.take();

        if quiesced_generation.is_none() {
            self.retire_active_runtime().await?;
        }
        if let Some(lease) = self.quiesced_lease.take()
            && same_logical_session
        {
            actor
                .adopt_runtime_lease(lease)
                .map_err(|error| error.to_string())?;
        }
        self.quiesced_generation = None;
        self.quiesced_activation = None;

        actor.set_generation(next_generation);
        let publication_ready = CancellationToken::new();
        let publication_abort = CancellationToken::new();
        let actor_ready = publication_ready.clone();
        let actor_abort = publication_abort.clone();
        let actor_join = tokio::spawn(async move {
            tokio::select! {
                _ = actor_ready.cancelled() => actor.run().await,
                _ = actor_abort.cancelled() => {}
            }
        });

        if let Some(plugins) = prepared.plugins {
            attach_session_plugins(&prepared.handle.sq_tx, plugins);
        }
        let new_target = SessionCommandTarget::new(prepared.handle.sq_tx.clone(), next_generation);
        prepared.handle.sq_tx = new_target.bind_sender();
        let scheduler_cancel = CancellationToken::new();
        let scheduler_ready = publication_ready.clone();
        let scheduler_abort = publication_abort.clone();
        let scheduler_sender = prepared.handle.sq_tx.clone();
        let scheduler_cancel_for_task = scheduler_cancel.clone();
        let scheduler_join = tokio::spawn(async move {
            tokio::select! {
                _ = scheduler_ready.cancelled() => {
                    let task = pending_scheduler.spawn(
                        scheduler_sender,
                        next_generation,
                        scheduler_cancel_for_task,
                    );
                    if let Err(error) = task.await {
                        tracing::warn!(%error, "Session Scheduler task did not join cleanly");
                    }
                }
                _ = scheduler_abort.cancelled() => {}
            }
        });
        self.active_runtime = Some(ActiveRuntime {
            actor_join,
            scheduler_cancel,
            scheduler_join,
            publication_abort,
            resources: prepared_resources,
        });
        self.active_target = new_target;
        let old_session = std::mem::replace(&mut self.active_session, prepared.session);

        Ok(CommitResult {
            old_session,
            old_target,
            new_handle: prepared.handle,
            publication_ready,
        })
    }

    /// Publishes all required replacement routes before allowing the new
    /// Actor or Scheduler to execute. Any failed ownership handoff leaves the
    /// new generation durably fenced but stopped and returns an actionable
    /// error; ordinary success must not be emitted by the caller.
    pub async fn publish_commit(
        &mut self,
        result: CommitResult,
        session: Session,
        session_watch_tx: &watch::Sender<Session>,
        sq_tx_watch_tx: &watch::Sender<mpsc::Sender<SessionOp>>,
        bridge_rx_update_tx: &mpsc::UnboundedSender<(
            Session,
            mpsc::UnboundedReceiver<talos_core::session::SessionEvent>,
        )>,
    ) -> Result<Session, String> {
        let CommitResult {
            old_session,
            old_target,
            new_handle,
            publication_ready,
        } = result;
        let SessionHandle { sq_tx, eq_rx } = new_handle;

        let approval_binding = self.approval_binding.clone();
        let publish_routes = || {
            if let Some(binding) = &approval_binding {
                binding.invalidate();
            }
            bridge_rx_update_tx
                .send((session.clone(), eq_rx))
                .map_err(|_| "Bridge event route receiver is unavailable".to_string())?;
            session_watch_tx
                .send(session)
                .map_err(|_| "Session watch receiver is unavailable".to_string())?;
            sq_tx_watch_tx
                .send(sq_tx)
                .map_err(|_| "command-route watch receiver is unavailable".to_string())?;
            Ok::<(), String>(())
        };
        let publication = match &self.permission_state {
            Some(permission_state) => permission_state
                .publish_and_rebind(publish_routes)
                .map_err(|error| format!("permission Session reset failed: {error}"))
                .and_then(|result| result),
            None => publish_routes(),
        };

        match publication {
            Ok(()) => {
                self.active_target.publish_languages();
                publication_ready.cancel();
                Ok(old_session)
            }
            Err(error) => {
                let failed_session = self.active_session.clone();
                let cleanup = self.begin_abort_committed_publication();
                self.active_target = old_target;
                self.active_session = old_session.clone();
                session_watch_tx.send_replace(old_session.clone());
                // Logical ownership must be restored before an await: callers
                // can drop this future and remove the unpublished child.
                if let Some(cleanup) = cleanup {
                    let _ = cleanup.await;
                }
                Err(format!(
                    "replacement publication failed after the durable fence: {error}. Failed Session {} is stopped; logical ownership was restored to Session {} at generation {}. Resume or retry the lifecycle operation",
                    failed_session.id,
                    old_session.id,
                    self.active_generation(),
                ))
            }
        }
    }

    fn begin_abort_committed_publication(&mut self) -> Option<JoinHandle<()>> {
        self.active_target.cancel_routes();
        self.active_runtime.take().map(|runtime| {
            runtime.publication_abort.cancel();
            runtime.scheduler_cancel.cancel();
            tokio::spawn(async move {
                if let Err(error) = runtime.scheduler_join.await {
                    tracing::warn!(%error, "aborted Session Scheduler task did not join cleanly");
                }
                if let Some(resources) = &runtime.resources {
                    resources.shutdown().await;
                }
                if let Err(error) = runtime.actor_join.await {
                    tracing::warn!(%error, "aborted Session Actor task did not join cleanly");
                }
            })
        })
    }

    async fn retire_active_runtime(&mut self) -> Result<(), String> {
        if let Some(owner) = &self.pending_shutdown {
            owner.shutdown().await.map_err(|error| error.to_string())?;
            self.pending_shutdown = None;
            return Ok(());
        }
        self.active_target.cancel_routes();
        if self.retiring_runtime.is_none() {
            let runtime = self.active_runtime.take();
            let target = self.active_target.clone();
            // Retirement must continue if the host drops a transition while
            // awaiting shutdown. A retry joins the same task before publication.
            self.retiring_runtime = Some(tokio::spawn(async move {
                #[cfg(any(target_os = "linux", target_os = "macos", windows))]
                if let Some(computer) = &target.computer
                    && let Err(error) = computer.shutdown().await
                {
                    tracing::warn!(%error, "Computer session requires attention");
                }
                if let Some(runtime) = runtime {
                    runtime.publication_abort.cancel();
                    runtime.scheduler_cancel.cancel();
                    if let Err(error) = runtime.scheduler_join.await {
                        tracing::warn!(%error, "retired Session Scheduler task did not join cleanly");
                    }
                    target.shutdown_actor().await;
                    let incomplete = match &runtime.resources {
                        Some(resources) => resources.provider.shutdown().await.is_err(),
                        None => false,
                    };
                    if let Err(error) = runtime.actor_join.await {
                        tracing::warn!(%error,"retired Session Actor task did not join cleanly");
                    }
                    if incomplete {
                        return runtime.resources.map(|resources| resources.provider);
                    }
                    return None;
                }
                target.shutdown_actor().await;
                None
            }));
        }
        if let Some(task) = self.retiring_runtime.as_mut() {
            let outcome = task.await;
            self.retiring_runtime = None;
            self.pending_shutdown =
                outcome.map_err(|_| "Session retirement task failed".to_string())?;
        }
        if self.pending_shutdown.is_some() {
            return Err("Vertex credential shutdown incomplete".into());
        }
        Ok(())
    }

    /// Stops the active Scheduler and Actor before process-level teardown.
    pub async fn shutdown(&mut self) -> Result<Session, String> {
        self.rollback();
        self.retire_active_runtime().await?;
        self.quiesced_lease = None;
        Ok(self.active_session())
    }

    pub fn rollback(&mut self) {
        self.prepared = None;
        self.prepared_resources = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::language_routing::{LanguageRoutes, SessionHighlighter, SessionLanguages};
    use talos_text::{BuiltinHighlighter, HighlightProvider, HighlightResult, LanguageId};

    fn attach_languages(sender: &mpsc::Sender<SessionOp>) -> Arc<SessionLanguages> {
        let languages = Arc::new(SessionLanguages::new(
            LanguageRoutes::new(vec![]).expect("built-ins"),
            vec![],
        ));
        attach_session_plugins(
            sender,
            SessionPlugins {
                #[cfg(any(target_os = "linux", target_os = "macos", windows))]
                computer: None,
                retired: Default::default(),
                sources: Arc::from([]),
                loaded: Arc::from([]),
                languages: Some(languages.clone()),
            },
        );
        assert_language_access(&languages, false);
        languages
    }

    fn assert_language_access(languages: &SessionLanguages, active: bool) {
        let language = LanguageId::parse("rust").expect("language");
        let source = "fn routed() {}";
        let symbols = languages
            .context
            .with_symbols(|p| p.list_symbols("rust", source, "test.rs", None));
        let highlight = languages.context.highlight(&language, source);
        assert_eq!(symbols.is_some(), active);
        if active && BuiltinHighlighter::symbol_only().supports(&language) {
            assert_eq!(symbols.expect("active").expect("query")[0].name, "routed");
            assert!(matches!(highlight, HighlightResult::Spans(_)));
        } else {
            if active {
                assert_eq!(
                    symbols.expect("active").expect_err("no Rust grammar"),
                    "language not loaded"
                );
            }
            assert_eq!(highlight, HighlightResult::PlainText);
        }
    }

    #[tokio::test]
    async fn retirement_reaches_the_language_panel_before_replacing_the_sender() {
        let (origin, _actor) = mpsc::channel(1);
        attach_session_plugins(
            &origin,
            SessionPlugins {
                #[cfg(any(target_os = "linux", target_os = "macos", windows))]
                computer: None,
                retired: Default::default(),
                sources: Arc::from([]),
                loaded: Arc::from([]),
                languages: None,
            },
        );
        let target = SessionCommandTarget::new(origin, 4);
        let proxy = target.bind_sender();
        let (route, _watch) = watch::channel(proxy.clone());
        let flag = session_plugins(&proxy).expect("attached").retired;
        let mut request = crate::bundle::interactive::handler(route);
        let panel = request("python", false);
        assert!((panel.current)());
        target.cancel_routes();
        assert!(*flag.lock().expect("retired"));
        assert!(!(panel.current)());
        assert!(!proxy.is_closed());
    }

    #[tokio::test]
    async fn quiesced_preparation_retries_ownership_and_rejects_activation_drift() {
        const CHILD_PATH: &str = "TALOS_QUIESCED_COMPETITOR_TRANSCRIPT";
        if let Some(path) = std::env::var_os(CHILD_PATH) {
            let path = std::path::PathBuf::from(path);
            let _lease =
                talos_session::SessionRuntimeLease::acquire(&path).expect("child ownership");
            std::fs::write(path.with_extension("competitor-ready"), b"ready").expect("ready");
            loop {
                std::thread::park();
            }
        }
        struct Competitor(std::process::Child);
        impl Drop for Competitor {
            fn drop(&mut self) {
                let _ = self.0.kill();
                let _ = self.0.wait();
            }
        }
        let root = tempfile::tempdir().expect("root");
        let manager = talos_session::SessionManager::with_dir(root.path().join("sessions"));
        let session = manager
            .create_session("retry", "workspace")
            .expect("session");
        let (tx, rx) = mpsc::channel(4);
        drop(rx);
        let mut owner = SessionTransition::new(tx, session.clone()).expect("owner");
        let initial = talos_session::SessionRuntimeIdentity::new("mock", "old", None);
        let target = talos_session::SessionRuntimeIdentity::new("mock", "new", None);
        let store = PendingSubmissionStore::for_session(&session);
        store
            .initialize_runtime_identity(initial.clone())
            .expect("identity");
        let activation = SessionRuntimeActivation::new(1, initial.clone(), target.clone());
        let mut competitor = Competitor(std::process::Command::new(std::env::current_exe().expect("test executable"))
            .args(["--exact", "session_transition::tests::quiesced_preparation_retries_ownership_and_rejects_activation_drift", "--nocapture"])
            .env(CHILD_PATH, &session.file_path)
            .stdout(std::process::Stdio::null())
            .spawn().expect("competitor process"));
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while !session
            .file_path
            .with_extension("competitor-ready")
            .exists()
        {
            assert!(
                std::time::Instant::now() < deadline,
                "competitor readiness timeout"
            );
            assert!(
                competitor
                    .0
                    .try_wait()
                    .expect("competitor status")
                    .is_none()
            );
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
        assert!(
            owner
                .quiesce_same_session_for_activation(&session, &activation)
                .await
                .is_err()
        );
        assert_eq!(owner.quiesced_generation, Some(1));
        assert!(owner.quiesced_lease.is_none());
        assert!(owner.acquire_quiesced_ownership(&session).is_err());
        drop(competitor);
        owner
            .quiesce_same_session_for_activation(&session, &activation)
            .await
            .expect("retry");
        assert!(talos_session::SessionRuntimeLease::acquire(&session.file_path).is_err());
        let alternate = SessionRuntimeActivation::new(
            1,
            initial,
            talos_session::SessionRuntimeIdentity::new("mock", "other", None),
        );
        assert!(
            owner
                .quiesce_same_session_for_activation(&session, &alternate)
                .await
                .is_err()
        );
        owner.quiesced_activation = Some(alternate);
        assert!(
            owner
                .acquire_quiesced_ownership(&session)
                .expect_err("exact state mismatch")
                .contains("activation changed")
        );
        owner.quiesced_activation = Some(activation);
        drop(owner.quiesced_lease.take());
        store
            .advance_runtime_generation(1)
            .expect("competing generation advance");
        assert!(
            owner
                .acquire_quiesced_ownership(&session)
                .expect_err("generation mismatch")
                .contains("generation changed")
        );
        owner.shutdown().await.expect("shutdown");
        talos_session::SessionRuntimeLease::acquire(&session.file_path)
            .expect("shutdown releases lease");
    }

    #[tokio::test]
    async fn cancelled_retirement_keeps_shutdown_owned_until_retry_joins() {
        let root = tempfile::tempdir().expect("root");
        let manager = talos_session::SessionManager::with_dir(root.path().join("sessions"));
        let session = manager
            .create_session("parent", "workspace")
            .expect("session");
        let (tx, mut rx) = mpsc::channel(1);
        let languages = attach_languages(&tx);
        let mut owner = SessionTransition::new(tx, session).expect("owner");
        assert_language_access(&languages, true);
        let route = owner.bind_active_sender();
        let (done_tx, mut done_rx) = tokio::sync::oneshot::channel();
        let actor = tokio::spawn(async move {
            assert!(matches!(rx.recv().await, Some(SessionOp::Shutdown)));
            let _ = done_tx.send(());
        });
        let stop = CancellationToken::new();
        let stopped = stop.clone();
        let release = Arc::new(tokio::sync::Notify::new());
        let scheduler_release = release.clone();
        let scheduler = tokio::spawn(async move {
            stopped.cancelled().await;
            scheduler_release.notified().await;
        });
        owner
            .attach_active_runtime(actor, stop.clone(), scheduler)
            .expect("attach");
        {
            let retirement = owner.retire_active_runtime();
            tokio::pin!(retirement);
            tokio::select! {
                _ = &mut retirement => panic!("scheduler has not released"),
                () = stop.cancelled() => {},
            }
        }
        assert!(owner.retiring_runtime.is_some());
        assert_language_access(&languages, false);
        assert!(session_plugins(&route).is_none());
        assert!(done_rx.try_recv().is_err());
        release.notify_one();
        tokio::time::timeout(
            std::time::Duration::from_secs(2),
            owner.retire_active_runtime(),
        )
        .await
        .expect("retry joins")
        .expect("credential shutdown");
        done_rx.await.expect("actor shutdown completed");
        route.closed().await;
        assert!(owner.retiring_runtime.is_none());
    }

    #[tokio::test]
    async fn coalesced_watch_updates_resolve_latest_authoritative_generation() {
        let (sender_zero, _rx_zero) = mpsc::channel(1);
        let (sender_one, _rx_one) = mpsc::channel(1);
        let (sender_two, _rx_two) = mpsc::channel(1);
        register_generation_bound_sender(&sender_zero, 0);
        register_generation_bound_sender(&sender_one, 1);
        register_generation_bound_sender(&sender_two, 2);

        let (watch_tx, mut watch_rx) = tokio::sync::watch::channel(sender_zero);
        watch_tx.send(sender_one).expect("operation should succeed");
        watch_tx.send(sender_two).expect("operation should succeed");

        watch_rx.changed().await.expect("operation should succeed");
        let current = watch_rx.borrow().clone();
        assert_eq!(authoritative_generation_for_sender(&current), Some(2));
    }

    #[test]
    fn transition_rehydrates_the_durable_session_generation() {
        let temp = tempfile::tempdir().expect("operation should succeed");
        let manager = talos_session::SessionManager::with_dir(temp.path().join("sessions"));
        let durable = manager
            .create_or_open_session("i169-transition-generation")
            .expect("operation should succeed");
        let store = PendingSubmissionStore::for_session(durable.session());
        assert_eq!(
            store
                .advance_runtime_generation(0)
                .expect("operation should succeed"),
            1
        );
        let (sender, _receiver) = mpsc::channel(1);

        let transition = SessionTransition::new(sender, durable.session().clone())
            .expect("operation should succeed");
        assert_eq!(transition.active_generation(), 1);
    }

    fn permission_state_with_session_grant(
        root: &std::path::Path,
    ) -> Arc<talos_permission::PermissionSessionState> {
        use talos_core::tool::{ToolNature, ToolPermissionFacet, ToolProvenance, ToolResourceKind};
        use talos_permission::{
            GrantScope, GrantSource, InteractionCapability, PermissionContext, PermissionEngine,
            PermissionMode, PermissionRequest, PermissionSessionState,
        };

        let target = root.join("grant-target.txt");
        std::fs::write(&target, b"test").expect("operation should succeed");
        let state = Arc::new(PermissionSessionState::new(
            PermissionEngine::with_workspace_root(root.to_path_buf()),
        ));
        let input = serde_json::json!({"path": target});
        let facets = [ToolPermissionFacet::with_resource(
            ToolNature::Write,
            target.display().to_string(),
            ToolResourceKind::Path,
        )];
        let request = PermissionRequest::new("write", ToolProvenance::Native, &facets, &input);
        let context = PermissionContext::new(
            PermissionMode::Interactive,
            InteractionCapability::Available,
        );
        let proposal = state
            .propose(&request, &context, GrantScope::Session)
            .expect("proposal");
        state
            .approve_session(proposal, &request, &context, GrantSource::InteractiveHuman)
            .expect("Session grant approval");
        assert_eq!(state.grant_count().expect("grant count"), 1);
        state
    }

    async fn publication_failure_fixture(
        name: &str,
    ) -> (
        tempfile::TempDir,
        talos_session::SessionManager,
        SessionTransition,
        CommitResult,
        Session,
        Session,
        mpsc::Sender<SessionOp>,
    ) {
        use std::sync::Arc;
        use talos_agent::{Agent, create_scheduler_tools};
        use talos_core::session::{RuntimePolicy, SessionConfig};
        use talos_core::tool::ToolRegistry;
        use talos_provider::mock::MockProvider;

        let temp = tempfile::tempdir().expect("operation should succeed");
        let manager = talos_session::SessionManager::with_dir(temp.path().join("sessions"));
        let old_session = manager
            .create_session(&format!("{name}-old"), "")
            .expect("operation should succeed");
        let new_session = manager
            .create_session(&format!("{name}-new"), "")
            .expect("operation should succeed");
        let (old_tx, mut old_rx) = mpsc::channel(4);
        tokio::spawn(async move {
            while let Some(operation) = old_rx.recv().await {
                if matches!(operation, SessionOp::Shutdown) {
                    break;
                }
            }
        });
        let old_session_for_assertion = old_session.clone();
        let old_languages = attach_languages(&old_tx);
        let mut transition =
            SessionTransition::new(old_tx, old_session).expect("operation should succeed");
        assert_language_access(&old_languages, true);

        let agent = Agent::with_security(
            Arc::new(MockProvider::new().with_response("unused")),
            ToolRegistry::new(),
            None,
            None,
            temp.path().to_path_buf(),
        );
        let (handle, actor) = AppServerSession::new(
            agent,
            SessionConfig {
                runtime_policy: RuntimePolicy::interactive(),
                workspace_root: temp.path().to_path_buf(),
                initial_history: Vec::new(),
                model_context_limit: 32_768,
            },
        );
        let raw_new_sender = handle.sq_tx.clone();
        let proposed = attach_languages(&raw_new_sender);
        let (_, pending_scheduler) = create_scheduler_tools();
        transition
            .prepare(handle, new_session.clone())
            .expect("operation should succeed");
        let result = transition
            .commit(actor, pending_scheduler)
            .await
            .expect("operation should succeed");
        assert_language_access(&old_languages, false);
        assert_language_access(&proposed, false);
        assert!(Arc::ptr_eq(
            &proposed,
            &session_plugins(&result.new_handle.sq_tx)
                .expect("proxy")
                .languages
                .expect("binding")
        ));
        (
            temp,
            manager,
            transition,
            result,
            old_session_for_assertion,
            new_session,
            raw_new_sender,
        )
    }

    async fn assert_publication_failure_restores_old_owner_and_cleans_child(
        manager: &talos_session::SessionManager,
        transition: &SessionTransition,
        old_session: &Session,
        failed_session: &Session,
        raw_new_sender: &mpsc::Sender<SessionOp>,
    ) {
        assert!(transition.active_runtime.is_none());
        assert_language_access(
            transition
                .active_target
                .languages
                .as_ref()
                .expect("retired"),
            false,
        );
        assert_eq!(transition.active_session.id, old_session.id);
        assert_eq!(
            transition.active_generation(),
            PendingSubmissionStore::for_session(old_session)
                .runtime_generation()
                .expect("load restored generation")
        );
        tokio::time::timeout(std::time::Duration::from_secs(1), raw_new_sender.closed())
            .await
            .expect("failed publication must drop the new Actor receiver");
        assert!(raw_new_sender.is_closed());
        manager
            .rollback_session_artifacts(failed_session)
            .expect("failed child cleanup must succeed after publication abort");
        assert!(old_session.file_path.exists());
        assert!(!failed_session.file_path.exists());
        let sqlite = failed_session
            .file_path
            .with_file_name(format!("{}.pending.sqlite", failed_session.id));
        assert!(!sqlite.exists());
        assert!(!std::path::PathBuf::from(format!("{}-wal", sqlite.display())).exists());
        assert!(!std::path::PathBuf::from(format!("{}-shm", sqlite.display())).exists());
    }

    #[tokio::test]
    async fn cancelled_failed_publication_restores_owner_before_cleanup_wait() {
        let (_temp, manager, mut transition, result, old_session, new_session, _) =
            publication_failure_fixture("publication-cancel-cleanup").await;
        let proposed = transition
            .active_target
            .languages
            .clone()
            .expect("proposed");
        let runtime = transition
            .active_runtime
            .as_mut()
            .expect("replacement runtime");
        runtime.scheduler_join.abort();
        let stopped = runtime.scheduler_cancel.clone();
        let reached = Arc::new(tokio::sync::Notify::new());
        let signal = reached.clone();
        let release = Arc::new(tokio::sync::Notify::new());
        let released = release.clone();
        let (done_tx, done_rx) = tokio::sync::oneshot::channel();
        runtime.scheduler_join = tokio::spawn(async move {
            stopped.cancelled().await;
            signal.notify_one();
            released.notified().await;
            let _ = done_tx.send(());
        });
        let (session_tx, session_rx) = watch::channel(old_session.clone());
        let (placeholder, _rx) = mpsc::channel(1);
        let (route_tx, _route_rx) = watch::channel(placeholder);
        let (bridge_tx, bridge_rx) = mpsc::unbounded_channel();
        drop(bridge_rx);
        {
            let publication = transition.publish_commit(
                result,
                new_session.clone(),
                &session_tx,
                &route_tx,
                &bridge_tx,
            );
            tokio::pin!(publication);
            tokio::select! {
                result = &mut publication => panic!("cleanup should wait: {result:?}"),
                () = reached.notified() => {},
                () = tokio::time::sleep(std::time::Duration::from_secs(2)) => panic!("cleanup did not start"),
            }
        }
        manager
            .rollback_session_artifacts(&new_session)
            .expect("child guard cleanup");
        assert_eq!(transition.active_session().id, old_session.id);
        assert_eq!(session_rx.borrow().id, old_session.id);
        assert_language_access(
            transition.active_target.languages.as_ref().expect("old"),
            false,
        );
        assert_language_access(&proposed, false);
        release.notify_one();
        tokio::time::timeout(std::time::Duration::from_secs(2), done_rx)
            .await
            .expect("cleanup continues")
            .expect("scheduler done");
    }

    #[tokio::test]
    async fn bridge_publication_failure_stops_replacement_without_success() {
        let (temp, manager, mut transition, result, old_session, new_session, raw_new_sender) =
            publication_failure_fixture("bridge-publication-failure").await;
        let permission_state = permission_state_with_session_grant(temp.path());
        transition.attach_permission_state(permission_state.clone());
        let binding = talos_tui::ApprovalBinding::default();
        let (_request, waiter) = binding
            .request(
                "same-tool".into(),
                serde_json::json!({}),
                vec![],
                None,
                None,
            )
            .expect("old approval");
        transition.attach_approval_binding(binding.clone());
        let (session_watch_tx, session_watch_rx) = watch::channel(old_session.clone());
        let (placeholder_tx, _placeholder_rx) = mpsc::channel(1);
        let (sq_watch_tx, _sq_watch_rx) = watch::channel(placeholder_tx);
        let (bridge_tx, bridge_rx) = mpsc::unbounded_channel();
        drop(bridge_rx);

        let error = transition
            .publish_commit(
                result,
                new_session.clone(),
                &session_watch_tx,
                &sq_watch_tx,
                &bridge_tx,
            )
            .await
            .expect_err("operation should fail");
        assert!(error.contains("Bridge event route receiver is unavailable"));
        assert!(error.contains("logical ownership was restored"));
        assert!(error.contains(&old_session.id.to_string()));
        assert!(error.contains(&new_session.id.to_string()));
        assert_publication_failure_restores_old_owner_and_cleans_child(
            &manager,
            &transition,
            &old_session,
            &new_session,
            &raw_new_sender,
        )
        .await;
        assert_eq!(session_watch_rx.borrow().id, old_session.id);
        let response = tokio::time::timeout(std::time::Duration::from_secs(1), waiter.receive())
            .await
            .expect("publication must invalidate even a retained responder");
        assert_eq!(
            response.source(),
            talos_tui::ApprovalResponseSource::Unavailable
        );
        assert!(
            binding
                .request(
                    "same-tool".into(),
                    serde_json::json!({}),
                    vec![],
                    None,
                    None
                )
                .is_some(),
            "new generation remains usable without reviving old requests"
        );
        assert_eq!(
            permission_state.grant_count().expect("grant count"),
            1,
            "failed publication must retain the active Session grant store"
        );
    }

    #[tokio::test]
    async fn successful_publication_clears_grants_before_starting_replacement() {
        let (temp, _manager, mut transition, result, old_session, new_session, _raw_new_sender) =
            publication_failure_fixture("permission-publication-success").await;
        let old = result.old_target.languages.clone().expect("old");
        let new = transition.active_target.languages.clone().expect("new");
        assert_eq!(result.old_target.generation, transition.active_generation());
        let permission_state = permission_state_with_session_grant(temp.path());
        let old_permission_session = permission_state
            .session_id()
            .expect("permission Session ID");
        transition.attach_permission_state(permission_state.clone());
        let binding = talos_tui::ApprovalBinding::default();
        let (_request, waiter) = binding
            .request(
                "same-tool".into(),
                serde_json::json!({}),
                vec![],
                None,
                None,
            )
            .expect("old approval");
        transition.attach_approval_binding(binding.clone());
        let (session_watch_tx, _session_watch_rx) = watch::channel(old_session);
        let (placeholder_tx, _placeholder_rx) = mpsc::channel(1);
        let (sq_watch_tx, sq_watch_rx) = watch::channel(placeholder_tx);
        let mut renderer = SessionHighlighter(sq_watch_tx.clone());
        let language = LanguageId::parse("rust").expect("language");
        assert!(!renderer.supports(&language));
        let (bridge_tx, _bridge_rx) = mpsc::unbounded_channel();

        transition
            .publish_commit(
                result,
                new_session,
                &session_watch_tx,
                &sq_watch_tx,
                &bridge_tx,
            )
            .await
            .expect("publication should succeed");
        assert_language_access(&old, false);
        assert_language_access(&new, true);
        assert_eq!(
            renderer.highlight(&language, "fn routed() {}"),
            BuiltinHighlighter::default().highlight(&language, "fn routed() {}")
        );

        let response = tokio::time::timeout(std::time::Duration::from_secs(1), waiter.receive())
            .await
            .expect("publication must invalidate even a retained responder");
        assert_eq!(
            response.source(),
            talos_tui::ApprovalResponseSource::Unavailable
        );
        assert!(
            binding
                .request(
                    "same-tool".into(),
                    serde_json::json!({}),
                    vec![],
                    None,
                    None
                )
                .is_some(),
            "new generation remains usable without reviving old requests"
        );
        assert_eq!(
            permission_state.grant_count().expect("grant count"),
            0,
            "successful runtime publication must clear Session grants"
        );
        assert_ne!(
            permission_state
                .session_id()
                .expect("permission Session ID"),
            old_permission_session,
            "successful runtime publication must establish a new permission Session identity"
        );
        drop(sq_watch_rx);
        assert!(!renderer.supports(&language));
        assert_eq!(
            renderer.highlight(&language, "fn routed() {}"),
            HighlightResult::PlainText
        );
        transition.shutdown().await.expect("shutdown");
        assert_language_access(&new, false);
        assert!(!renderer.supports(&language));
    }

    #[tokio::test]
    async fn session_watch_publication_failure_stops_replacement_without_success() {
        let (_temp, manager, mut transition, result, old_session, new_session, raw_new_sender) =
            publication_failure_fixture("session-watch-publication-failure").await;
        let (session_watch_tx, session_watch_rx) = watch::channel(old_session.clone());
        drop(session_watch_rx);
        let (placeholder_tx, _placeholder_rx) = mpsc::channel(1);
        let (sq_watch_tx, _sq_watch_rx) = watch::channel(placeholder_tx);
        let (bridge_tx, _bridge_rx) = mpsc::unbounded_channel();

        let error = transition
            .publish_commit(
                result,
                new_session.clone(),
                &session_watch_tx,
                &sq_watch_tx,
                &bridge_tx,
            )
            .await
            .expect_err("operation should fail");
        assert!(error.contains("Session watch receiver is unavailable"));
        assert!(error.contains("logical ownership was restored"));
        assert!(error.contains(&old_session.id.to_string()));
        assert!(error.contains(&new_session.id.to_string()));
        assert_publication_failure_restores_old_owner_and_cleans_child(
            &manager,
            &transition,
            &old_session,
            &new_session,
            &raw_new_sender,
        )
        .await;
    }

    #[tokio::test]
    async fn command_watch_publication_failure_stops_replacement_without_success() {
        let (_temp, manager, mut transition, result, old_session, new_session, raw_new_sender) =
            publication_failure_fixture("command-watch-publication-failure").await;
        let (session_watch_tx, session_watch_rx) = watch::channel(old_session.clone());
        let (placeholder_tx, placeholder_rx) = mpsc::channel(1);
        let (sq_watch_tx, sq_watch_rx) = watch::channel(placeholder_tx);
        let renderer = SessionHighlighter(sq_watch_tx.clone());
        drop(sq_watch_rx);
        drop(placeholder_rx);
        let (bridge_tx, _bridge_rx) = mpsc::unbounded_channel();

        let error = transition
            .publish_commit(
                result,
                new_session.clone(),
                &session_watch_tx,
                &sq_watch_tx,
                &bridge_tx,
            )
            .await
            .expect_err("operation should fail");
        assert!(error.contains("command-route watch receiver is unavailable"));
        assert!(!renderer.supports(&LanguageId::parse("rust").expect("language")));
        assert!(error.contains("logical ownership was restored"));
        assert!(error.contains(&old_session.id.to_string()));
        assert!(error.contains(&new_session.id.to_string()));
        assert_publication_failure_restores_old_owner_and_cleans_child(
            &manager,
            &transition,
            &old_session,
            &new_session,
            &raw_new_sender,
        )
        .await;
        assert_eq!(session_watch_rx.borrow().id, old_session.id);
    }

    #[tokio::test]
    async fn runtime_retirement_waits_through_full_queue_for_scheduler_and_actor() {
        use std::sync::Arc;
        use std::sync::atomic::{AtomicBool, Ordering};

        let temp = tempfile::tempdir().expect("operation should succeed");
        let manager = talos_session::SessionManager::with_dir(temp.path().join("sessions"));
        let durable = manager
            .create_or_open_session("i169-awaited-runtime-retirement")
            .expect("operation should succeed");
        let (raw_tx, mut raw_rx) = mpsc::channel(1);
        raw_tx
            .send(SessionOp::Interrupt)
            .await
            .expect("operation should succeed");
        let mut transition = SessionTransition::new(raw_tx, durable.session().clone())
            .expect("operation should succeed");
        let proxy = transition.bind_active_sender();

        let scheduler_cancel = CancellationToken::new();
        let scheduler_retired = Arc::new(AtomicBool::new(false));
        let scheduler_retired_task = scheduler_retired.clone();
        let scheduler_token = scheduler_cancel.clone();
        let scheduler_join = tokio::spawn(async move {
            scheduler_token.cancelled().await;
            scheduler_retired_task.store(true, Ordering::SeqCst);
        });

        let actor_retired = Arc::new(AtomicBool::new(false));
        let actor_retired_task = actor_retired.clone();
        let actor_join = tokio::spawn(async move {
            assert!(matches!(raw_rx.recv().await, Some(SessionOp::Interrupt)));
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
            assert!(matches!(raw_rx.recv().await, Some(SessionOp::Shutdown)));
            actor_retired_task.store(true, Ordering::SeqCst);
        });
        transition
            .attach_active_runtime(actor_join, scheduler_cancel, scheduler_join)
            .expect("operation should succeed");

        tokio::time::timeout(
            std::time::Duration::from_secs(1),
            transition.retire_active_runtime(),
        )
        .await
        .expect("retirement must await the old Scheduler and full-queue Actor")
        .expect("credential shutdown");
        tokio::time::timeout(std::time::Duration::from_secs(1), proxy.closed())
            .await
            .expect("retirement must revoke every old generation-bound proxy");
        assert!(scheduler_retired.load(Ordering::SeqCst));
        assert!(actor_retired.load(Ordering::SeqCst));
    }

    #[tokio::test]
    async fn quiesce_waits_for_final_old_generation_transcript_commit() {
        use talos_core::message::Message;

        let temp = tempfile::tempdir().expect("operation should succeed");
        let manager = talos_session::SessionManager::with_dir(temp.path().join("sessions"));
        let durable = manager
            .create_or_open_session("i169-final-history-quiescence")
            .expect("operation should succeed");
        let session = durable.session().clone();
        session
            .append(&Message::User {
                content: "before-handoff".into(),
            })
            .expect("operation should succeed");

        let (raw_tx, mut raw_rx) = mpsc::channel(4);
        let command_tx = raw_tx.clone();
        let mut transition =
            SessionTransition::new(raw_tx, session.clone()).expect("operation should succeed");
        let actor_session = session.clone();
        let actor_join = tokio::spawn(async move {
            while let Some(operation) = raw_rx.recv().await {
                match operation {
                    SessionOp::Interrupt => actor_session
                        .append(&Message::User {
                            content: "final-old-generation-turn".into(),
                        })
                        .expect("operation should succeed"),
                    SessionOp::Shutdown => break,
                    _ => {}
                }
            }
        });
        let scheduler_cancel = CancellationToken::new();
        let scheduler_token = scheduler_cancel.clone();
        let scheduler_join = tokio::spawn(async move {
            scheduler_token.cancelled().await;
        });
        transition
            .attach_active_runtime(actor_join, scheduler_cancel, scheduler_join)
            .expect("operation should succeed");

        command_tx
            .send(SessionOp::Interrupt)
            .await
            .expect("operation should succeed");
        assert_eq!(
            transition
                .quiesce_same_session(&session)
                .await
                .expect("operation should succeed"),
            1
        );

        assert!(
            talos_session::SessionRuntimeLease::acquire(&session.file_path).is_err(),
            "retired runtime preparation excludes competing processes"
        );

        let history = session.read_messages().expect("operation should succeed");
        let user_contents: Vec<_> = history
            .iter()
            .filter_map(|message| match message {
                Message::User { content } => Some(content.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(
            user_contents,
            vec!["before-handoff", "final-old-generation-turn"]
        );
        assert_eq!(
            PendingSubmissionStore::for_session(&session)
                .runtime_generation()
                .expect("operation should succeed"),
            1
        );
    }

    #[test]
    fn targeted_interrupt_generation_is_not_rewritten_by_proxy_binding() {
        let (sender, _receiver) = mpsc::channel(1);
        let target = SessionCommandTarget::new(sender, 2);
        let operation = target.bind_operation(SessionOp::InterruptTurn {
            session_generation: 1,
            turn_id: "old-turn".into(),
        });
        assert!(matches!(
            operation,
            SessionOp::InterruptTurn {
                session_generation: 1,
                turn_id,
            } if turn_id == "old-turn"
        ));
    }
}
