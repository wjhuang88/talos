use std::future::Future;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::pin::Pin;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use talos_agent::session::{
    RuntimeActiveTurnOutcome as AgentActiveTurnOutcome, RuntimeAdmissionClose,
    RuntimeAdmissionControl,
    RuntimeDurableReconciliationOutcome as AgentDurableReconciliationOutcome,
    RuntimeShutdownTurnPolicy,
};
use talos_core::session::SessionOp;
use thiserror::Error;
use tokio::runtime::Handle;
use tokio::sync::{Notify, mpsc};
use tokio::task::{JoinError, JoinHandle};

use crate::{
    AutoPermissionControl, PermissionSessionState, RuntimeAutoStatus, RuntimeError, RuntimeResult,
};

type SessionPermissions = (Option<AutoPermissionControl>, Arc<PermissionSessionState>);
type ActorTask = JoinHandle<Option<Arc<talos_session::SessionRuntimeLease>>>;

const LEGACY_SHUTDOWN_TIMEOUT: Duration = Duration::from_secs(30);
static NEXT_SHUTDOWN_PLAN_ID: AtomicU64 = AtomicU64::new(1);

/// Policy for the turn active when runtime admission closes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ActiveTurnPolicy {
    /// Let the active turn finish for at most `grace`, then interrupt it.
    FinishCurrent {
        /// Portion of the total timeout reserved for graceful turn completion.
        grace: Duration,
    },
    /// Interrupt the active turn immediately through its Session token.
    Interrupt,
}

/// Validation errors for [`ShutdownOptions`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum ShutdownOptionsError {
    /// The total shutdown timeout must be greater than zero.
    #[error("shutdown total timeout must be greater than zero")]
    ZeroTotalTimeout,
    /// Finish grace must leave time inside the total shutdown timeout.
    #[error("finish grace must be less than the total shutdown timeout")]
    FinishGraceNotLessThanTotal,
    /// The timeout cannot be represented by the monotonic clock.
    #[error("shutdown total timeout exceeds the monotonic clock range")]
    TotalTimeoutOutOfRange,
}

/// Validated options for one runtime shutdown request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShutdownOptions {
    total_timeout: Duration,
    active_turn_policy: ActiveTurnPolicy,
}

impl ShutdownOptions {
    /// Validates a total timeout and active-turn policy before runtime access.
    pub fn new(
        total_timeout: Duration,
        active_turn_policy: ActiveTurnPolicy,
    ) -> Result<Self, ShutdownOptionsError> {
        if total_timeout.is_zero() {
            return Err(ShutdownOptionsError::ZeroTotalTimeout);
        }
        if Instant::now().checked_add(total_timeout).is_none() {
            return Err(ShutdownOptionsError::TotalTimeoutOutOfRange);
        }
        if let ActiveTurnPolicy::FinishCurrent { grace } = active_turn_policy
            && grace >= total_timeout
        {
            return Err(ShutdownOptionsError::FinishGraceNotLessThanTotal);
        }
        Ok(Self {
            total_timeout,
            active_turn_policy,
        })
    }

    /// Creates an immediate-interrupt shutdown plan.
    pub fn interrupt(total_timeout: Duration) -> Result<Self, ShutdownOptionsError> {
        Self::new(total_timeout, ActiveTurnPolicy::Interrupt)
    }

    /// Creates a finish-current shutdown plan.
    pub fn finish_current(
        total_timeout: Duration,
        grace: Duration,
    ) -> Result<Self, ShutdownOptionsError> {
        Self::new(total_timeout, ActiveTurnPolicy::FinishCurrent { grace })
    }

    /// Returns the one total timeout used by all B-stage shutdown work.
    #[must_use]
    pub const fn total_timeout(&self) -> Duration {
        self.total_timeout
    }

    /// Returns the selected active-turn policy.
    #[must_use]
    pub const fn active_turn_policy(&self) -> ActiveTurnPolicy {
        self.active_turn_policy
    }

    pub(crate) fn legacy_default() -> Self {
        Self {
            total_timeout: LEGACY_SHUTDOWN_TIMEOUT,
            active_turn_policy: ActiveTurnPolicy::Interrupt,
        }
    }
}

/// Opaque identifier of the first accepted shutdown plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ShutdownPlanId(u64);

/// Redacted outcome for the turn active at the shutdown fence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ShutdownActiveTurnOutcome {
    /// No turn was start-committed at the fence.
    Idle,
    /// The active turn completed before interruption won.
    Finished,
    /// The existing Session cancellation/finalization path completed.
    InterruptedAndFinalized,
    /// The active turn reached an error terminal result.
    Failed,
    /// The deadline contained the actor before terminal reconciliation was observed.
    Unreconciled,
}

/// Redacted durable pending-custody outcome.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ShutdownDurableOutcome {
    /// Pending custody was reconciled successfully.
    Completed {
        /// In-memory pending submissions rejected as Session-closed.
        rejected_pending: u32,
    },
    /// At least one pending-custody transition failed.
    Failed {
        /// In-memory pending submissions rejected before the failure was observed.
        rejected_pending: u32,
    },
    /// The global deadline expired before actor reconciliation completed.
    NotRunDeadline,
}

/// Redacted actor containment outcome.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ShutdownActorOutcome {
    /// The Session actor joined normally.
    Joined,
    /// The Session actor task failed while joining.
    Failed,
    /// A legitimate owner survived the actor or the OS unlock was unconfirmed.
    LeaseReleaseFailed,
    /// The global deadline forced task abortion.
    Contained,
}

/// Code-owned identifier for a runtime shutdown finalizer.
///
/// Identifiers can be constructed only inside `talos-runtime`; embedders
/// cannot inject caller-controlled report text through this type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ShutdownFinalizerId(&'static str);

impl ShutdownFinalizerId {
    pub(crate) const fn new(value: &'static str) -> Self {
        Self(value)
    }

    /// Returns the fixed code-owned identifier.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        self.0
    }
}

/// Redacted terminal outcome for one runtime-owned shutdown finalizer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ShutdownFinalizerOutcome {
    /// The finalizer completed within its cap and the global deadline.
    Completed,
    /// The finalizer returned its closed failure category.
    Failed,
    /// The finalizer task panicked and was contained.
    Panicked,
    /// The finalizer exceeded its cap or the remaining global deadline.
    TimedOut,
    /// The global deadline expired before this finalizer could start.
    NotRunDeadline,
}

/// Redacted report entry for one fixed runtime-owned finalizer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShutdownFinalizerReport {
    identifier: ShutdownFinalizerId,
    outcome: ShutdownFinalizerOutcome,
}

impl ShutdownFinalizerReport {
    /// Returns the code-owned finalizer identifier.
    #[must_use]
    pub const fn identifier(&self) -> ShutdownFinalizerId {
        self.identifier
    }

    /// Returns the finalizer's closed terminal outcome.
    #[must_use]
    pub const fn outcome(&self) -> ShutdownFinalizerOutcome {
        self.outcome
    }
}

/// Validation failure for the frozen runtime-owned finalizer registry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum ShutdownFinalizerRegistryError {
    /// Two runtime-owned finalizers used the same fixed identifier.
    #[error("duplicate shutdown finalizer identifier")]
    DuplicateIdentifier,
    /// Two runtime-owned finalizers used the same execution order.
    #[error("duplicate shutdown finalizer order")]
    DuplicateOrder,
    /// A finalizer cap must be greater than zero.
    #[error("shutdown finalizer cap must be greater than zero")]
    ZeroCap,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct RuntimeFinalizerError;

pub(crate) type RuntimeFinalizerFuture =
    Pin<Box<dyn Future<Output = Result<(), RuntimeFinalizerError>> + Send + 'static>>;

pub(crate) trait RuntimeFinalizer: Send + Sync {
    fn seal_admission(&self) {}
    // Some authorities must retire even when the host lets the turn drain.
    fn seal_during_grace(&self) -> bool {
        false
    }
    fn identifier(&self) -> ShutdownFinalizerId;
    fn order(&self) -> u16;
    fn cap(&self) -> Duration;
    fn finalize(&self) -> RuntimeFinalizerFuture;
}

pub(crate) struct RuntimeFinalizerRegistry {
    entries: Vec<Arc<dyn RuntimeFinalizer>>,
}

impl RuntimeFinalizerRegistry {
    pub(crate) fn freeze(
        mut entries: Vec<Arc<dyn RuntimeFinalizer>>,
    ) -> Result<Self, ShutdownFinalizerRegistryError> {
        for (index, entry) in entries.iter().enumerate() {
            if entry.cap().is_zero() {
                return Err(ShutdownFinalizerRegistryError::ZeroCap);
            }
            for other in &entries[..index] {
                if other.identifier() == entry.identifier() {
                    return Err(ShutdownFinalizerRegistryError::DuplicateIdentifier);
                }
                if other.order() == entry.order() {
                    return Err(ShutdownFinalizerRegistryError::DuplicateOrder);
                }
            }
        }
        entries.sort_by_key(|entry| entry.order());
        Ok(Self { entries })
    }

    fn not_run_deadline(&self) -> Vec<ShutdownFinalizerReport> {
        self.entries
            .iter()
            .map(|entry| ShutdownFinalizerReport {
                identifier: entry.identifier(),
                outcome: ShutdownFinalizerOutcome::NotRunDeadline,
            })
            .collect()
    }
}

/// Immutable redacted result shared by every shutdown caller.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ShutdownReport {
    plan_id: ShutdownPlanId,
    active_turn_policy: ActiveTurnPolicy,
    elapsed: Duration,
    deadline_exhausted: bool,
    active_turn: ShutdownActiveTurnOutcome,
    durable_reconciliation: ShutdownDurableOutcome,
    finalizers: Vec<ShutdownFinalizerReport>,
    actor: ShutdownActorOutcome,
    computer_cleanup_failed: bool,
}

impl ShutdownReport {
    /// Returns the accepted plan identifier.
    #[must_use]
    pub const fn plan_id(&self) -> ShutdownPlanId {
        self.plan_id
    }

    /// Returns the first accepted active-turn policy.
    #[must_use]
    pub const fn active_turn_policy(&self) -> ActiveTurnPolicy {
        self.active_turn_policy
    }

    /// Returns monotonic elapsed shutdown time.
    #[must_use]
    pub const fn elapsed(&self) -> Duration {
        self.elapsed
    }

    /// Reports whether the one total deadline was exhausted.
    #[must_use]
    pub const fn deadline_exhausted(&self) -> bool {
        self.deadline_exhausted
    }

    /// Returns the redacted active-turn outcome.
    #[must_use]
    pub const fn active_turn(&self) -> ShutdownActiveTurnOutcome {
        self.active_turn
    }

    /// Returns the redacted durable reconciliation outcome.
    #[must_use]
    pub const fn durable_reconciliation(&self) -> ShutdownDurableOutcome {
        self.durable_reconciliation
    }

    /// Returns the fixed ordered runtime-owned finalizer outcomes.
    #[must_use]
    pub fn finalizers(&self) -> &[ShutdownFinalizerReport] {
        &self.finalizers
    }

    /// Returns the actor join/containment outcome.
    #[must_use]
    pub const fn actor(&self) -> ShutdownActorOutcome {
        self.actor
    }

    /// Whether a Computer task host callback failed during this runtime.
    /// Verify the application and helper independently before reuse.
    #[must_use]
    pub const fn computer_cleanup_failed(&self) -> bool {
        self.computer_cleanup_failed
    }

    /// Returns true only when every shutdown stage completed cleanly.
    #[must_use]
    pub fn is_complete(&self) -> bool {
        !self.deadline_exhausted
            && !self.computer_cleanup_failed
            && !matches!(self.active_turn, ShutdownActiveTurnOutcome::Unreconciled)
            && matches!(
                self.durable_reconciliation,
                ShutdownDurableOutcome::Completed { .. }
            )
            && self
                .finalizers
                .iter()
                .all(|entry| matches!(entry.outcome, ShutdownFinalizerOutcome::Completed))
            && matches!(self.actor, ShutdownActorOutcome::Joined)
    }
}

/// Cloneable shutdown-only controller for one runtime.
#[derive(Clone)]
pub struct RuntimeShutdownHandle {
    pub(crate) coordinator: Arc<ShutdownCoordinator>,
}

impl RuntimeShutdownHandle {
    /// Starts or joins shutdown and returns the one cached redacted report.
    pub async fn shutdown(&self, options: ShutdownOptions) -> RuntimeResult<ShutdownReport> {
        self.coordinator.shutdown(options).await
    }
}

#[derive(Debug, Clone, Copy)]
struct AcceptedPlan {
    id: ShutdownPlanId,
    options: ShutdownOptions,
    accepted_at: Instant,
    deadline: Instant,
    active_at_fence: bool,
}

enum CoordinatorState {
    Open,
    Closing(AcceptedPlan),
    Closed {
        report: ShutdownReport,
        actor_join_error: Option<JoinError>,
    },
}

pub(crate) struct ShutdownCoordinator {
    admission: RuntimeAdmissionControl,
    command_tx: mpsc::Sender<SessionOp>,
    actor_task: Mutex<Option<ActorTask>>,
    state: Mutex<CoordinatorState>,
    changed: Notify,
    runtime: Handle,
    finalizers: RuntimeFinalizerRegistry,
    permissions: Option<SessionPermissions>,
}

impl ShutdownCoordinator {
    pub(crate) fn new(
        admission: RuntimeAdmissionControl,
        command_tx: mpsc::Sender<SessionOp>,
        actor_task: ActorTask,
        runtime: Handle,
        finalizers: RuntimeFinalizerRegistry,
        permissions: Option<SessionPermissions>,
    ) -> Arc<Self> {
        Arc::new(Self {
            admission,
            command_tx,
            actor_task: Mutex::new(Some(actor_task)),
            state: Mutex::new(CoordinatorState::Open),
            changed: Notify::new(),
            runtime,
            finalizers,
            permissions,
        })
    }

    pub(crate) fn auto_status(&self) -> RuntimeAutoStatus {
        match self
            .permissions
            .as_ref()
            .and_then(|(control, _)| control.as_ref())
        {
            Some(control) if control.is_enabled() => RuntimeAutoStatus::Enabled,
            Some(_) => RuntimeAutoStatus::Disabled,
            None => RuntimeAutoStatus::Unavailable,
        }
    }

    pub(crate) fn set_auto_enabled(&self, enabled: bool) -> RuntimeResult<RuntimeAutoStatus> {
        let state = self.state();
        if !matches!(*state, CoordinatorState::Open) {
            return Err(RuntimeError::RuntimeClosing);
        }
        if let Some((Some(control), permissions)) = &self.permissions {
            control.set_enabled(false);
            permissions
                .invalidate_pending()
                .map_err(|_| RuntimeError::PermissionInvalidationFailed)?;
            if enabled {
                control.set_enabled(true);
            }
        }
        Ok(self.auto_status())
    }

    pub(crate) fn revoke_account(&self) -> RuntimeResult<()> {
        if let Some((control, permissions)) = &self.permissions {
            if let Some(control) = control {
                control.set_enabled(false);
            }
            permissions
                .clear()
                .map_err(|_| RuntimeError::PermissionInvalidationFailed)?;
        }
        Ok(())
    }

    fn state(&self) -> MutexGuard<'_, CoordinatorState> {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn actor_task(&self) -> MutexGuard<'_, Option<ActorTask>> {
        self.actor_task
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn initiate(self: &Arc<Self>, options: ShutdownOptions) -> ShutdownPlanId {
        let candidate = NEXT_SHUTDOWN_PLAN_ID.fetch_add(1, Ordering::Relaxed);
        let policy = match options.active_turn_policy {
            ActiveTurnPolicy::FinishCurrent { .. } => RuntimeShutdownTurnPolicy::FinishCurrent,
            ActiveTurnPolicy::Interrupt => RuntimeShutdownTurnPolicy::Interrupt,
        };
        match self.admission.begin_shutdown(candidate, policy) {
            RuntimeAdmissionClose::Existing { plan_id } => ShutdownPlanId(plan_id),
            RuntimeAdmissionClose::Accepted { active_at_fence } => {
                let accepted_at = Instant::now();
                let deadline = accepted_at
                    .checked_add(options.total_timeout)
                    .unwrap_or(accepted_at);
                let plan = AcceptedPlan {
                    id: ShutdownPlanId(candidate),
                    options,
                    accepted_at,
                    deadline,
                    active_at_fence,
                };
                {
                    let mut state = self.state();
                    if let Some((Some(control), permissions)) = &self.permissions {
                        control.set_enabled(false);
                        // A poisoned permission store already rejects admission.
                        let _ = permissions.invalidate_pending();
                    }
                    *state = CoordinatorState::Closing(plan);
                }
                self.changed.notify_waiters();
                let interrupt = matches!(options.active_turn_policy, ActiveTurnPolicy::Interrupt);
                for entry in &self.finalizers.entries {
                    if interrupt || entry.seal_during_grace() {
                        entry.seal_admission();
                    }
                }
                if interrupt {
                    self.admission.interrupt_active();
                }
                let coordinator = self.clone();
                let spawn = catch_unwind(AssertUnwindSafe(|| {
                    self.runtime.spawn(async move {
                        coordinator.drive(plan).await;
                    })
                }));
                if spawn.is_err() {
                    self.publish_driver_failure(plan);
                }
                plan.id
            }
        }
    }

    pub(crate) async fn shutdown(
        self: &Arc<Self>,
        options: ShutdownOptions,
    ) -> RuntimeResult<ShutdownReport> {
        let plan_id = self.initiate(options);
        self.wait_for_report(plan_id).await
    }

    pub(crate) fn initiate_default(self: &Arc<Self>) {
        let _ = self.initiate(ShutdownOptions::legacy_default());
    }

    pub(crate) fn commit_reserved(
        &self,
        permit: mpsc::Permit<'_, SessionOp>,
        op: SessionOp,
    ) -> Result<(), SessionOp> {
        self.admission.commit_reserved(permit, op)
    }

    pub(crate) fn try_interrupt_active(&self) -> bool {
        self.admission.try_interrupt_active()
    }

    pub(crate) fn is_admission_open(&self) -> bool {
        self.admission.is_open()
    }

    async fn wait_for_report(&self, plan_id: ShutdownPlanId) -> RuntimeResult<ShutdownReport> {
        loop {
            let changed = self.changed.notified();
            match &*self.state() {
                CoordinatorState::Closed { report, .. } => return Ok(report.clone()),
                CoordinatorState::Closing(plan) if plan.id == plan_id => {}
                CoordinatorState::Open | CoordinatorState::Closing(_) => {}
            }
            changed.await;
        }
    }

    pub(crate) fn take_actor_join_error(&self) -> Option<JoinError> {
        match &mut *self.state() {
            CoordinatorState::Closed {
                actor_join_error, ..
            } => actor_join_error.take(),
            CoordinatorState::Open | CoordinatorState::Closing(_) => None,
        }
    }

    async fn drive(self: Arc<Self>, plan: AcceptedPlan) {
        let deadline = tokio::time::Instant::from_std(plan.deadline);
        let send_result =
            tokio::time::timeout_at(deadline, self.command_tx.send(SessionOp::Shutdown)).await;

        if matches!(
            plan.options.active_turn_policy,
            ActiveTurnPolicy::FinishCurrent { .. }
        ) && plan.active_at_fence
        {
            let ActiveTurnPolicy::FinishCurrent { grace } = plan.options.active_turn_policy else {
                unreachable!("policy matched above")
            };
            let grace_end = plan.accepted_at.checked_add(grace).unwrap_or(plan.deadline);
            let grace_deadline = tokio::time::Instant::from_std(plan.deadline.min(grace_end));
            if tokio::time::timeout_at(grace_deadline, self.admission.wait_until_idle())
                .await
                .is_err()
            {
                for entry in &self.finalizers.entries {
                    entry.seal_admission();
                }
                self.admission.interrupt_active();
            }
        }

        for entry in &self.finalizers.entries {
            entry.seal_admission();
        }

        let mut actor_join_error = None;
        let actor = self.actor_task().take();
        let shutdown_barrier =
            tokio::time::timeout_at(deadline, self.admission.wait_until_shutdown_barrier()).await;
        let barrier_finished = matches!(shutdown_barrier, Ok(true));

        let snapshot = self.admission.snapshot();
        let durable_reconciliation = match shutdown_barrier {
            Ok(true) => match snapshot.durable_reconciliation {
                AgentDurableReconciliationOutcome::Completed => ShutdownDurableOutcome::Completed {
                    rejected_pending: snapshot.rejected_pending,
                },
                AgentDurableReconciliationOutcome::Failed => ShutdownDurableOutcome::Failed {
                    rejected_pending: snapshot.rejected_pending,
                },
                AgentDurableReconciliationOutcome::Pending => ShutdownDurableOutcome::Failed {
                    rejected_pending: snapshot.rejected_pending,
                },
            },
            Ok(false) => ShutdownDurableOutcome::Failed {
                rejected_pending: snapshot.rejected_pending,
            },
            Err(_) => ShutdownDurableOutcome::NotRunDeadline,
        };

        let finalizers = if barrier_finished {
            self.run_finalizers(deadline).await
        } else {
            self.finalizers.not_run_deadline()
        };

        let actor_outcome = if let Some(mut actor) = actor {
            match tokio::time::timeout_at(deadline, &mut actor).await {
                Ok(Ok(None)) => ShutdownActorOutcome::Joined,
                Ok(Ok(Some(lease))) => {
                    // A pending abort does not prove that the last worker exited.
                    // Only consuming the unique Arc permits an explicit unlock.
                    if Arc::try_unwrap(lease).is_ok_and(|lease| lease.release().is_ok()) {
                        ShutdownActorOutcome::Joined
                    } else {
                        ShutdownActorOutcome::LeaseReleaseFailed
                    }
                }
                Ok(Err(error)) => {
                    actor_join_error = Some(error);
                    ShutdownActorOutcome::Failed
                }
                Err(_) => {
                    actor.abort();
                    ShutdownActorOutcome::Contained
                }
            }
        } else {
            ShutdownActorOutcome::Failed
        };

        let elapsed = plan.accepted_at.elapsed();
        let deadline_exhausted = Instant::now() >= plan.deadline
            || send_result.is_err()
            || matches!(actor_outcome, ShutdownActorOutcome::Contained);
        let snapshot = self.admission.snapshot();
        let active_turn = if !plan.active_at_fence {
            ShutdownActiveTurnOutcome::Idle
        } else {
            match snapshot.active_turn {
                AgentActiveTurnOutcome::Idle => ShutdownActiveTurnOutcome::Idle,
                AgentActiveTurnOutcome::Finished => ShutdownActiveTurnOutcome::Finished,
                AgentActiveTurnOutcome::InterruptedAndFinalized => {
                    ShutdownActiveTurnOutcome::InterruptedAndFinalized
                }
                AgentActiveTurnOutcome::Failed => ShutdownActiveTurnOutcome::Failed,
                AgentActiveTurnOutcome::Running => ShutdownActiveTurnOutcome::Unreconciled,
            }
        };
        let report = ShutdownReport {
            plan_id: plan.id,
            active_turn_policy: plan.options.active_turn_policy,
            elapsed,
            deadline_exhausted,
            active_turn,
            durable_reconciliation,
            finalizers,
            actor: actor_outcome,
            computer_cleanup_failed: self.admission.computer_cleanup_failed(),
        };
        self.admission.mark_closed();
        *self.state() = CoordinatorState::Closed {
            report,
            actor_join_error,
        };
        self.changed.notify_waiters();
    }

    async fn run_finalizers(&self, deadline: tokio::time::Instant) -> Vec<ShutdownFinalizerReport> {
        let mut reports = Vec::with_capacity(self.finalizers.entries.len());
        for (index, entry) in self.finalizers.entries.iter().enumerate() {
            let now = tokio::time::Instant::now();
            if now >= deadline {
                reports.extend(self.finalizers.entries[index..].iter().map(|remaining| {
                    ShutdownFinalizerReport {
                        identifier: remaining.identifier(),
                        outcome: ShutdownFinalizerOutcome::NotRunDeadline,
                    }
                }));
                break;
            }

            let remaining = deadline.saturating_duration_since(now);
            let finalizer_deadline = now + entry.cap().min(remaining);
            let future = catch_unwind(AssertUnwindSafe(|| entry.finalize()));
            let outcome = match future {
                Err(_) => ShutdownFinalizerOutcome::Panicked,
                Ok(future) => {
                    let spawned = catch_unwind(AssertUnwindSafe(|| self.runtime.spawn(future)));
                    match spawned {
                        Err(_) => ShutdownFinalizerOutcome::Panicked,
                        Ok(mut task) => {
                            match tokio::time::timeout_at(finalizer_deadline, &mut task).await {
                                Ok(Ok(Ok(()))) => ShutdownFinalizerOutcome::Completed,
                                Ok(Ok(Err(_))) => ShutdownFinalizerOutcome::Failed,
                                Ok(Err(error)) if error.is_panic() => {
                                    ShutdownFinalizerOutcome::Panicked
                                }
                                Ok(Err(_)) => ShutdownFinalizerOutcome::Failed,
                                Err(_) => {
                                    task.abort();
                                    let _ = task.await;
                                    ShutdownFinalizerOutcome::TimedOut
                                }
                            }
                        }
                    }
                }
            };
            reports.push(ShutdownFinalizerReport {
                identifier: entry.identifier(),
                outcome,
            });
        }
        reports
    }

    fn publish_driver_failure(&self, plan: AcceptedPlan) {
        if let Some(actor) = self.actor_task().take() {
            actor.abort();
        }
        let snapshot = self.admission.snapshot();
        self.admission.mark_closed();
        *self.state() = CoordinatorState::Closed {
            report: ShutdownReport {
                plan_id: plan.id,
                active_turn_policy: plan.options.active_turn_policy,
                elapsed: plan.accepted_at.elapsed(),
                deadline_exhausted: true,
                active_turn: if plan.active_at_fence {
                    ShutdownActiveTurnOutcome::Unreconciled
                } else {
                    ShutdownActiveTurnOutcome::Idle
                },
                durable_reconciliation: match snapshot.durable_reconciliation {
                    AgentDurableReconciliationOutcome::Completed => {
                        ShutdownDurableOutcome::Completed {
                            rejected_pending: snapshot.rejected_pending,
                        }
                    }
                    AgentDurableReconciliationOutcome::Failed => ShutdownDurableOutcome::Failed {
                        rejected_pending: snapshot.rejected_pending,
                    },
                    AgentDurableReconciliationOutcome::Pending => {
                        ShutdownDurableOutcome::NotRunDeadline
                    }
                },
                finalizers: self.finalizers.not_run_deadline(),
                actor: ShutdownActorOutcome::Contained,
                computer_cleanup_failed: self.admission.computer_cleanup_failed(),
            },
            actor_join_error: None,
        };
        self.changed.notify_waiters();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicBool;

    struct GatedFinalizer {
        order: u16,
        started: mpsc::UnboundedSender<u16>,
        release: Arc<Notify>,
        dropped: Arc<AtomicBool>,
    }

    impl RuntimeFinalizer for GatedFinalizer {
        fn identifier(&self) -> ShutdownFinalizerId {
            ShutdownFinalizerId::new(match self.order {
                1 => "test.first",
                2 => "test.consume-remaining",
                _ => "test.not-run",
            })
        }

        fn order(&self) -> u16 {
            self.order
        }

        fn cap(&self) -> Duration {
            Duration::from_secs(1)
        }

        fn finalize(&self) -> RuntimeFinalizerFuture {
            let (order, started, release, dropped) = (
                self.order,
                self.started.clone(),
                self.release.clone(),
                self.dropped.clone(),
            );
            Box::pin(async move {
                struct DropMarker(Arc<AtomicBool>);
                impl Drop for DropMarker {
                    fn drop(&mut self) {
                        self.0.store(true, Ordering::SeqCst);
                    }
                }
                let _marker = DropMarker(dropped);
                started.send(order).expect("test observes finalizer starts");
                release.notified().await;
                Ok(())
            })
        }
    }

    #[tokio::test(start_paused = true)]
    async fn finalizers_share_the_original_global_deadline_without_resetting_it() {
        let (started, mut starts) = mpsc::unbounded_channel();
        let release_first = Arc::new(Notify::new());
        let cancelled = Arc::new(AtomicBool::new(false));
        let entries = (1..=3)
            .map(|order| {
                Arc::new(GatedFinalizer {
                    order,
                    started: started.clone(),
                    release: if order == 1 {
                        release_first.clone()
                    } else {
                        Arc::new(Notify::new())
                    },
                    dropped: if order == 2 {
                        cancelled.clone()
                    } else {
                        Arc::new(AtomicBool::new(false))
                    },
                }) as Arc<dyn RuntimeFinalizer>
            })
            .collect();
        let (command_tx, _command_rx) = mpsc::channel(1);
        let coordinator = ShutdownCoordinator::new(
            RuntimeAdmissionControl::new(),
            command_tx,
            tokio::spawn(async { None }),
            Handle::current(),
            RuntimeFinalizerRegistry::freeze(entries).expect("valid registry"),
            None,
        );
        // Exercise only the Tokio-clock stage; shutdown reports use the real std clock.
        let accepted_at = tokio::time::Instant::now();
        let deadline = accepted_at + Duration::from_millis(200);
        let runner = tokio::spawn(async move { coordinator.run_finalizers(deadline).await });
        assert_eq!(starts.recv().await, Some(1));
        tokio::time::advance(Duration::from_millis(50)).await;
        release_first.notify_one();
        assert_eq!(starts.recv().await, Some(2));
        assert!(!cancelled.load(Ordering::SeqCst));
        // Cross the original deadline, including the timer's millisecond boundary.
        tokio::time::advance(Duration::from_millis(151)).await;
        let reports = runner.await.expect("finalizer runner joins");
        assert!(accepted_at.elapsed() <= Duration::from_millis(201));
        assert!(cancelled.load(Ordering::SeqCst));
        assert_eq!(
            reports
                .iter()
                .map(ShutdownFinalizerReport::outcome)
                .collect::<Vec<_>>(),
            vec![
                ShutdownFinalizerOutcome::Completed,
                ShutdownFinalizerOutcome::TimedOut,
                ShutdownFinalizerOutcome::NotRunDeadline,
            ]
        );
        assert!(matches!(
            starts.try_recv(),
            Err(mpsc::error::TryRecvError::Empty)
        ));
    }
}
