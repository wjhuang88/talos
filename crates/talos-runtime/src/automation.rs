//! Standalone automation tracing. No agent, provider, session or I/O by default.
//!
//! Use a Tokio runtime with timers for collection and persistence. Await
//! [`Trace::fail`] before changing the scene. A report is diagnostic only.
//! The host owns permissions, the original error, delivery and any retry.

use std::path::Path;
use std::time::{Duration, Instant, SystemTime};

use sha2::{Digest, Sha256};
pub use talos_core::automation::*;
pub use talos_plugin::{HookEvent, ToolObservation};
use tokio::sync::mpsc;
pub use uuid::Uuid;

mod history;
mod storage;
#[cfg(test)]
mod tests;
mod worker;
pub use worker::{Capture, Collector};

const IO_LIMIT: Duration = Duration::from_secs(2);
const FAILURE_LIMIT: Duration = Duration::from_secs(5);

/// Recorder errors carry no host data. Never substitute one for the business error.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum TraceError {
    /// Invalid scope, link or retention settings.
    #[error("invalid trace settings")]
    Invalid,
    /// Invalid sequence, mismatched hook or exhausted counter.
    #[error("invalid attempt transition")]
    Transition,
    /// A live owner holds this scope.
    #[error("trace is busy")]
    Busy,
    /// A checkpoint already exists. Read it or choose a fresh run.
    #[error("trace already exists")]
    Exists,
    /// No checkpoint for this scope.
    #[error("trace not found")]
    NotFound,
    /// Invalid, incompatible or misrouted checkpoint.
    #[error("invalid trace checkpoint")]
    Corrupt,
    /// No usable private store, worker or timely I/O result.
    #[error("trace storage unavailable")]
    Unavailable,
}

/// Business evidence supplied by the host when an attempt fails.
#[derive(Debug, Clone, Copy)]
pub enum Failure {
    /// Preserve the last dispatch state, including uncertainty after handoff.
    Unconfirmed(Cause),
    /// Independent confirmation that a dispatched operation failed.
    Rejected(Cause),
}

// Keep only the coordinates needed for ordering and retry after eviction.
struct Previous {
    step: u64,
    parent: Option<u64>,
    attempt: u32,
    failed: bool,
}

/// One sequential run. Independent runs can execute concurrently.
pub struct Trace {
    report: TraceReport,
    event_bytes: usize,
    active: Option<TraceEvent>,
    previous: Option<Previous>,
    link: Option<DiagnosticLink>,
    started: Instant,
    proposal: Option<[u8; 32]>,
    sink: Option<mpsc::Sender<TraceEvent>>,
    store: Option<storage::Store>,
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

fn running(event: &TraceEvent) -> bool {
    event.cause.is_none() && event.delivery != Delivery::Confirmed
}

impl Trace {
    /// Start in memory. No collector, event sink or storage is enabled.
    pub fn new(scope: Scope, retention: Retention) -> Result<Self, TraceError> {
        history::settings(scope, retention)?;
        Ok(Self {
            report: TraceReport {
                version: TraceVersion::V1,
                scope,
                retention,
                state: RunState::Recording,
                sequence: 0,
                evicted: 0,
                dropped_updates: 0,
                storage_gap: None,
                events: Vec::new(),
            },
            event_bytes: 0,
            active: None,
            previous: None,
            link: None,
            started: Instant::now(),
            proposal: None,
            sink: None,
            store: None,
        })
    }

    /// Opt in to checkpointing in an existing, host-approved, private local
    /// directory. Never overwrites another run or falls back to another path.
    pub async fn persistent(
        root: &Path,
        scope: Scope,
        retention: Retention,
    ) -> Result<Self, TraceError> {
        let mut trace = Self::new(scope, retention)?;
        trace.store = Some(storage::create(root, trace.report.clone()).await?);
        Ok(trace)
    }

    /// Inspect committed state after interruption. Does not resume or replay.
    /// Expired data is pruned under the same exclusive lease as writes.
    pub async fn recover(root: &Path, scope: Scope) -> Result<TraceReport, TraceError> {
        storage::recover(root, scope).await
    }

    /// Link existing diagnostics before the first step without writing chat history.
    pub fn link(&mut self, link: DiagnosticLink) -> Result<(), TraceError> {
        if link.session.is_nil() || self.report.sequence != 0 {
            return Err(TraceError::Invalid);
        }
        self.link = Some(link);
        Ok(())
    }

    /// Deliver future updates to a bounded, host-owned channel without waiting.
    /// A full or closed channel increments [`TraceReport::dropped_updates`].
    pub fn set_sink(&mut self, sender: mpsc::Sender<TraceEvent>) {
        self.sink = Some(sender);
    }

    /// Begin a new increasing step or explicitly retry the previous failed
    /// step with the same parent. This records intent and performs no action.
    pub async fn begin(
        &mut self,
        step: u64,
        parent: Option<u64>,
    ) -> Result<TraceEvent, TraceError> {
        self.abandon_pending();
        if self.active.is_some() || step == 0 || parent.is_some_and(|p| p == 0 || p >= step) {
            return Err(TraceError::Transition);
        }
        let attempt = match &self.previous {
            Some(last) if last.step > step => return Err(TraceError::Transition),
            Some(last) if last.step == step => {
                if !last.failed || last.parent != parent {
                    return Err(TraceError::Transition);
                }
                last.attempt.checked_add(1).ok_or(TraceError::Transition)?
            }
            _ => 1,
        };
        self.started = Instant::now();
        self.proposal = None;
        let event = TraceEvent {
            scope: self.report.scope,
            version: TraceVersion::V1,
            link: self.link,
            step,
            parent,
            attempt,
            sequence: 0,
            updated_ms: 0,
            elapsed_ms: 0,
            delivery: Delivery::Unsent,
            hook: None,
            cause: None,
            interruption: None,
            capture: CaptureState::Disabled,
        };
        self.record(event).await
    }

    fn current(&self) -> Result<TraceEvent, TraceError> {
        let mut event = self.active.ok_or(TraceError::Transition)?;
        event.elapsed_ms = self.started.elapsed().as_millis() as u64;
        Ok(event)
    }

    /// Project a tool proposal and matching result onto the current attempt.
    /// The host supplies the correct run and turn. No payload, ID or name is
    /// emitted. The host must still report delivery independently.
    pub async fn observe(&mut self, hook: &HookEvent<'_>) -> Result<TraceEvent, TraceError> {
        let mut event = self.current()?;
        let (call, fact) = match hook {
            HookEvent::BeforeToolCall { call }
                if event.hook.is_none() && event.delivery == Delivery::Unsent =>
            {
                (*call, HookFact::Proposed)
            }
            HookEvent::OnToolResultObserved { observation }
                if event.hook == Some(HookFact::Proposed) =>
            {
                (
                    &observation.call,
                    if observation.result.is_error {
                        HookFact::Error
                    } else {
                        HookFact::Result
                    },
                )
            }
            _ => return Err(TraceError::Transition),
        };
        if call.id.is_empty()
            || call.id.len() > 256
            || call.name.is_empty()
            || call.name.len() > 256
        {
            return Err(TraceError::Transition);
        }
        // Match string boundaries as well as contents. Never hash the tool arguments.
        let digest: [u8; 32] = Sha256::new()
            .chain_update((call.id.len() as u64).to_le_bytes())
            .chain_update(call.id.as_bytes())
            .chain_update(call.name.as_bytes())
            .finalize()
            .into();
        if fact == HookFact::Proposed {
            self.proposal = Some(digest);
        } else if self.proposal != Some(digest) {
            return Err(TraceError::Transition);
        }
        event.hook = Some(fact);
        self.record(event).await
    }

    /// Mark the irreversible handoff boundary before a possible effect.
    pub async fn dispatch(&mut self) -> Result<TraceEvent, TraceError> {
        let mut event = self.current()?;
        if event.delivery != Delivery::Unsent {
            return Err(TraceError::Transition);
        }
        event.delivery = Delivery::DispatchedUnknown;
        self.record(event).await
    }

    /// Record independently confirmed success after handoff.
    pub async fn succeed(&mut self) -> Result<TraceEvent, TraceError> {
        let mut event = self.current()?;
        if event.delivery != Delivery::DispatchedUnknown {
            return Err(TraceError::Transition);
        }
        event.delivery = Delivery::Confirmed;
        self.record(event).await
    }

    /// Record the original cause first, then await any authorized collection.
    /// The total wait budget (at most five seconds) includes optional I/O.
    /// Await this before retry, cleanup or navigation. Keep the original
    /// error in the caller even if tracing failed. No operation is replayed.
    pub async fn fail(
        &mut self,
        failure: Failure,
        capture: Capture,
        budget: Duration,
    ) -> Result<TraceEvent, TraceError> {
        let start = Instant::now();
        let budget = budget.min(FAILURE_LIMIT);
        let until = start + budget;
        let mut event = self.current()?;
        event.cause = Some(match failure {
            Failure::Unconfirmed(cause) => cause,
            Failure::Rejected(cause) if event.delivery == Delivery::DispatchedUnknown => {
                event.delivery = Delivery::Rejected;
                cause
            }
            Failure::Rejected(_) => return Err(TraceError::Transition),
        });
        event.capture = match &capture {
            Capture::Disabled => CaptureState::Disabled,
            Capture::Denied => CaptureState::Missing(Missing::Denied),
            Capture::Authorized { kind, .. } => CaptureState::Pending(*kind),
        };
        event = self.publish(event)?;
        if let Capture::Authorized { kind, collector } = capture {
            // Reserve time for recording both sides of the barrier on disk.
            let reserve = if self.store.is_some() {
                (budget / 4).min(IO_LIMIT)
            } else {
                Duration::ZERO
            };
            self.checkpoint(start + reserve).await;
            event.capture = worker::collect(collector, kind, event, until - reserve).await;
            event = self.publish(event)?;
        }
        self.checkpoint(until).await;
        Ok(event)
    }

    /// Inspect the retained window, including storage and receiver gaps.
    /// Prune expired records in memory and checkpoint any resulting change.
    pub async fn snapshot(&mut self) -> TraceReport {
        self.snapshot_at(now_ms()).await
    }

    async fn snapshot_at(&mut self, now: u64) -> TraceReport {
        let before = self.report.events.len();
        self.event_bytes = history::trim_window(&mut self.report, now, self.event_bytes);
        if self.abandon_pending() || self.report.events.len() != before {
            self.checkpoint(Instant::now() + IO_LIMIT).await;
        }
        self.report.clone()
    }

    /// End this run. Clean successes release temporary data. A failed
    /// attempt can remain inspectable even if a later retry succeeded.
    pub async fn finish(mut self) -> TraceReport {
        self.abandon_pending();
        let now = now_ms();
        if self.active.is_some() {
            if let Some(event) = history::interrupt(&mut self.report, Interruption::Finalized)
                && history::fresh(&event, now, self.report.retention)
            {
                self.send(event);
            }
        } else {
            self.report.state = RunState::Finished;
        }
        self.event_bytes = history::trim(&mut self.report, now);
        self.checkpoint(Instant::now() + IO_LIMIT).await;
        self.report
    }

    // Exclusive access during fail means a pending capture seen on re-entry
    // was abandoned by cancellation of that future. Do not extend its life.
    fn abandon_pending(&mut self) -> bool {
        if let Some(mut event) = self.report.events.last().copied()
            && matches!(event.capture, CaptureState::Pending(_))
            && history::fresh(&event, now_ms(), self.report.retention)
        {
            event.capture = CaptureState::Missing(Missing::Interrupted);
            return self.publish_at(event, event.updated_ms).is_ok();
        }
        false
    }

    async fn record(&mut self, event: TraceEvent) -> Result<TraceEvent, TraceError> {
        let event = self.publish(event)?;
        self.checkpoint(Instant::now() + IO_LIMIT).await;
        Ok(event)
    }

    fn publish(&mut self, event: TraceEvent) -> Result<TraceEvent, TraceError> {
        self.publish_at(event, now_ms())
    }

    fn send(&mut self, event: TraceEvent) {
        if let Some(sink) = &self.sink
            && sink.try_send(event).is_err()
        {
            self.report.dropped_updates += 1;
        }
    }

    fn publish_at(&mut self, mut event: TraceEvent, at: u64) -> Result<TraceEvent, TraceError> {
        // Reserve one final revision for an interruption projection.
        self.report.sequence = self
            .report
            .sequence
            .checked_add(1)
            .filter(|seq| *seq < u64::MAX)
            .ok_or(TraceError::Transition)?;
        event.sequence = self.report.sequence;
        event.updated_ms = at;
        self.active = running(&event).then_some(event);
        if self.active.is_none() {
            self.proposal = None;
            self.previous = Some(Previous {
                step: event.step,
                parent: event.parent,
                attempt: event.attempt,
                failed: event.cause.is_some(),
            });
        }
        self.send(event);
        let report = &mut self.report;
        if let Some(last) = report.events.last()
            && (last.step, last.attempt) == (event.step, event.attempt)
        {
            self.event_bytes -= history::size(last);
            report.events.pop();
        }
        self.event_bytes += history::size(&event);
        report.events.push(event);
        self.event_bytes = history::trim_window(report, event.updated_ms, self.event_bytes);
        Ok(event)
    }

    async fn checkpoint(&mut self, until: Instant) {
        let Some(store) = self.store.take() else {
            return;
        };
        let report = self.report.clone();
        // If the waiting future is cancelled or times out, never race the
        // outstanding write with another. The run continues in memory.
        self.report.storage_gap = Some(StorageGap::Interrupted);
        match store.commit(report, until).await {
            Ok(store) => {
                self.store = Some(store);
                self.report.storage_gap = None;
            }
            Err(reason) => {
                self.report.storage_gap = Some(reason);
                if let Some(last) = self.report.events.last() {
                    let now = last.updated_ms;
                    self.event_bytes =
                        history::trim_window(&mut self.report, now, self.event_bytes);
                }
            }
        }
    }
}
