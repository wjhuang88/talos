//! Isolation for untrusted timing. A blocking poll must not pin the host
//! executor, its blocking pool or shutdown. A stuck thread keeps its slot.

use super::*;
use async_trait::async_trait;
use std::panic::{AssertUnwindSafe, catch_unwind};
use tokio::sync::{Semaphore, oneshot};

static CAPTURE_SLOTS: Semaphore = Semaphore::const_new(8);
pub(super) static IO_SLOTS: Semaphore = Semaphore::const_new(16);

/// Trusted host integration. Check authorization again at capture time.
/// Return only a safe projection. A cancelled future must abandon its work.
#[async_trait]
pub trait Collector: Send + Sync + 'static {
    /// Called once after the original cause has been recorded.
    async fn collect(&self, failure: TraceEvent) -> Result<Evidence, Missing>;
}

/// Host decision for one failed attempt. No implicit consent.
#[derive(Default)]
pub enum Capture {
    /// Do not invoke a collector.
    #[default]
    Disabled,
    /// Record a refusal without invoking a collector.
    Denied,
    /// Allow one bounded projection of the specified kind.
    Authorized {
        /// Only this kind will be accepted.
        kind: EvidenceKind,
        /// Trusted collector responsible for authorization and redaction.
        collector: std::sync::Arc<dyn Collector>,
    },
}

pub(super) fn safe_kind(evidence: Evidence) -> Option<EvidenceKind> {
    match evidence {
        Evidence::Matches(_) => Some(EvidenceKind::Matches),
        Evidence::HttpStatus(100..=599) => Some(EvidenceKind::HttpStatus),
        Evidence::Artifact { kind, id } if !id.is_nil() => Some(EvidenceKind::Artifact(kind)),
        _ => None,
    }
}

pub(super) async fn collect(
    collector: std::sync::Arc<dyn Collector>,
    kind: EvidenceKind,
    event: TraceEvent,
    until: Instant,
) -> CaptureState {
    let result = run_until(&CAPTURE_SLOTS, until, move |reply| {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|_| Missing::Failed)?;
        runtime.block_on(async {
            tokio::select! {
                biased;
                _ = reply.closed() => Err(Missing::Interrupted),
                _ = tokio::time::sleep_until(until.into()) => Err(Missing::Timeout),
                result = collector.collect(event) => result,
            }
        })
    })
    .await;
    match result {
        Ok(Ok(item)) if safe_kind(item) == Some(kind) => CaptureState::Collected(item),
        Ok(Ok(_)) => CaptureState::Missing(Missing::Unsafe),
        Ok(Err(reason)) | Err(reason) => CaptureState::Missing(reason),
    }
}

pub(super) async fn run_until<T: Send + 'static>(
    slots: &'static Semaphore,
    until: Instant,
    job: impl FnOnce(&mut oneshot::Sender<T>) -> T + Send + 'static,
) -> Result<T, Missing> {
    if Instant::now() >= until {
        return Err(Missing::Timeout);
    }
    let permit = slots.try_acquire().map_err(|_| Missing::Busy)?;
    let (mut send, receive) = oneshot::channel();
    std::thread::Builder::new()
        .name("talos-trace".into())
        .spawn(move || {
            let _permit = permit;
            if !send.is_closed()
                && Instant::now() < until
                && let Ok(value) = catch_unwind(AssertUnwindSafe(|| job(&mut send)))
            {
                let _ = send.send(value);
            }
        })
        .map_err(|_| Missing::Failed)?;
    let result = tokio::time::timeout_at(until.into(), receive).await;
    if Instant::now() >= until {
        return Err(Missing::Timeout);
    }
    result
        .map_err(|_| Missing::Timeout)?
        .map_err(|_| Missing::Failed)
}
