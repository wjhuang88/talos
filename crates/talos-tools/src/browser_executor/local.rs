//! Operator-selected Linux x86_64 Browser fixture (ADR-160). No registration or fallback.
//!
//! Use a Tokio runtime with I/O and time enabled. Call [LocalBrowser::select] only
//! after independent build verification and explicit setup consent. Admit the original
//! JSON, inspect the exact permission resource, then discard or execute once. Always
//! await shutdown before leaving the runtime, including after an interrupted call.

mod fixture;
mod peer;

use super::{
    BROWSER_EXECUTOR_V2, BoundBrowserInvocation, BrowserContext, BrowserExecutor,
    BrowserFailureCode, BrowserHost, BrowserHostError, BrowserInvocationAuthorization,
    BrowserOutcome, BrowserOutput, BrowserPermissionResource, BrowserPermissionTarget,
    BrowserRequest, ValidatedBrowserOutput,
};
use fixture::Fixture;
use peer::Peer;
use std::{
    future::{Future, poll_fn},
    panic::{AssertUnwindSafe, catch_unwind},
    path::Path,
    task::Poll,
    time::Duration,
};
use tokio::{sync::watch, time::Instant};
use tokio_util::sync::CancellationToken;

const REQUEST: Duration = Duration::from_secs(30);
const MAX_REQUESTS: u8 = 32;

/// Local selection and shutdown failures. Never includes paths or peer diagnostics.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum SessionError {
    /// The explicitly selected package or whole-file digest failed verification.
    #[error("Browser requires a verified local talos-browser 0.1.0 static musl package")]
    Package,
    /// A supported, root-owned Chromium and bubblewrap installation is required.
    #[error(
        "Browser requires a non-root account and trusted system Chromium and bubblewrap executables"
    )]
    Installation,
    /// The embedding process could pass unrelated descriptors to its helper.
    #[error("Browser requires private file descriptors")]
    Descriptors,
    /// The host cannot safely retain an unreaped child through group termination.
    #[error("Browser requires exclusive child ownership. Disable automatic SIGCHLD reaping")]
    ChildOwnership,
    /// Selection, private staging or the bounded handshake failed.
    #[error("Browser helper startup failed or was interrupted")]
    Startup,
    /// Normal shutdown could not be confirmed in time.
    #[error("Browser helper did not complete the stop exchange")]
    Stop,
    /// Process termination or staging directory cleanup was not confirmed.
    #[error(
        "Browser cleanup unconfirmed. Check the helper and private staging directory before starting again"
    )]
    Cleanup,
}

struct Executor {
    fixture: Fixture,
    peer: Option<Peer>,
    requests: u8,
    deadline: Instant,
    approval_deadline: std::time::Instant,
}

#[async_trait::async_trait]
impl BrowserExecutor for Executor {
    fn supports(&self, request: &BrowserRequest, _: &BrowserPermissionTarget) -> bool {
        self.requests < MAX_REQUESTS
            && self.peer.as_ref().is_some_and(Peer::idle)
            && self.fixture.command(request.command()).is_some()
    }

    async fn execute(
        &mut self,
        request: &BrowserRequest,
        _: &BrowserPermissionTarget,
        context: &mut BrowserContext,
    ) -> BrowserOutput {
        self.dispatch(request, context)
            .await
            .unwrap_or(BrowserOutput::Failure {
                operation: Some(request.operation()),
                code: BrowserFailureCode::IndeterminateExecution,
                outcome: BrowserOutcome::Unknown,
            })
    }
}

impl Executor {
    async fn dispatch(
        &mut self,
        request: &BrowserRequest,
        context: &mut BrowserContext,
    ) -> Option<BrowserOutput> {
        // While a request is in flight its future owns the peer. Cancellation,
        // panic, malformed output or a dropped future immediately kills the group.
        let mut peer = self.peer.take()?;
        let deadline = self.deadline;
        let private = self.fixture.command(request.command())?;
        let payload = serde_json::to_string(&serde_json::json!({
            "domain": BROWSER_EXECUTOR_V2, "command": private,
        }))
        .ok()?;
        self.requests += 1;
        let reply = match peer
            .request(&payload, deadline, self.approval_deadline)
            .await
        {
            Ok(reply) => reply,
            Err(peer::RequestError::Expired) => {
                return Some(BrowserOutput::Failure {
                    operation: Some(request.operation()),
                    code: BrowserFailureCode::AdmissionExpired,
                    outcome: BrowserOutcome::NotExecuted,
                });
            }
            Err(peer::RequestError::Exchange) => return None,
        };
        let output = self.fixture.project(request.command(), reply, context)?;
        if Instant::now() >= deadline {
            return None;
        }
        if !matches!(output, BrowserOutput::Failure { .. }) {
            if !peer.idle() {
                return None;
            }
            self.peer = Some(peer);
        }
        Some(output)
    }
}

/// One bound browser host with an isolated fixture, a fresh reference table and no implicit grants.
pub struct LocalBrowser {
    host: BrowserHost<Executor>,
    pending: Option<super::ticket::InvocationBinding>,
    reaped: watch::Receiver<Option<bool>>,
    cancel: CancellationToken,
}

// The host can yield before the executor has taken the peer. Cover that
// interval too, including unwinding and cancellation by the caller.
struct InFlight<'a> {
    session: &'a mut LocalBrowser,
    returned: bool,
}

impl Drop for InFlight<'_> {
    fn drop(&mut self) {
        if !self.returned {
            self.session.end();
        }
    }
}

async fn contained<T>(future: impl Future<Output = T>) -> Option<T> {
    tokio::pin!(future);
    poll_fn(
        |cx| match catch_unwind(AssertUnwindSafe(|| future.as_mut().poll(cx))) {
            Ok(result) => result.map(Some),
            Err(_) => Poll::Ready(None),
        },
    )
    .await
}

impl LocalBrowser {
    /// Start only the selected image. A first approved tab list starts Chromium.
    ///
    /// Trust the operator-controlled local directory, the independently checked
    /// native build and the system installation. No concurrent inheritable file
    /// descriptors or external child reapers are permitted. Keep SIGCHLD
    /// disposition stable without SIG_IGN or SA_NOCLDWAIT through shutdown.
    /// Keep the runtime alive through shutdown. Cancellation ends the session.
    pub async fn select(
        bundle: &Path,
        sha256: &str,
        chromium: &Path,
        cancel: CancellationToken,
    ) -> Result<Self, SessionError> {
        let (sender, reaped) = watch::channel(Some(true));
        let setup = cancel.child_token();
        // Dropping selection also revokes an outstanding blocking launch.
        let guard = setup.clone().drop_guard();
        let start = async {
            let bundle = bundle.to_owned();
            let sha256 = sha256.to_owned();
            let chromium = chromium.to_owned();
            let verify = setup.clone();
            let task = tokio::task::spawn_blocking(move || {
                peer::installation(&chromium).ok_or(SessionError::Installation)?;
                let image = talos_plugin::archive::read_browser_package(&bundle, &sha256, || {
                    verify.is_cancelled()
                })
                .map_err(|_| SessionError::Package)?;
                let fixture = Fixture::new().ok_or(SessionError::Startup)?;
                Ok::<_, SessionError>((image, chromium, fixture))
            });
            let limit = talos_plugin::ResolutionLimits::default().timeout;
            let (image, chromium, fixture) = tokio::time::timeout(limit, task)
                .await
                .map_err(|_| SessionError::Startup)?
                .map_err(|_| SessionError::Startup)??;
            let deadline = Instant::now() + peer::PHASE;
            let launch = async {
                let mut peer =
                    Peer::launch(image, chromium, sender, setup.clone(), deadline).await?;
                peer.start(deadline).await.ok_or(SessionError::Startup)?;
                Ok::<_, SessionError>(peer)
            };
            let peer = tokio::time::timeout_at(deadline, launch)
                .await
                .map_err(|_| SessionError::Startup)??;
            if setup.is_cancelled() || Instant::now() >= deadline {
                return Err(SessionError::Startup);
            }
            Ok(BrowserHost::new(Executor {
                fixture,
                peer: Some(peer),
                requests: 0,
                deadline,
                approval_deadline: std::time::Instant::now(),
            }))
        };
        let result = tokio::select! {
            biased;
            _ = setup.cancelled() => Err(SessionError::Startup),
            result = contained(start) => result.unwrap_or(Err(SessionError::Startup)),
        };
        drop(guard);
        match result {
            Ok(host) => Ok(Self {
                host,
                pending: None,
                reaped,
                cancel,
            }),
            Err(error) => {
                peer::cleanup(reaped).await?;
                Err(error)
            }
        }
    }

    fn end(&mut self) {
        self.host.executor.peer.take();
        self.host.lifecycle_handle().invalidate_pending();
        self.host.context_mut().lose_synchronization();
    }

    fn check(&mut self) -> Result<(), BrowserHostError> {
        let executor = &self.host.executor;
        let code = if self.cancel.is_cancelled() || !executor.peer.as_ref().is_some_and(Peer::idle)
        {
            self.end();
            BrowserFailureCode::ContextUnavailable
        } else if executor.requests >= MAX_REQUESTS {
            BrowserFailureCode::ResourceLimit
        } else {
            return Ok(());
        };
        Err(BrowserHostError::Rejected {
            code,
            operation: None,
        })
    }

    /// Admit original, unmodified v2 JSON and derive the exact one-use approval challenge.
    /// Only one challenge may be live at a time. It lasts at most 120 seconds.
    /// Dropping or discarding the invocation releases its slot without dispatch.
    pub fn prepare(
        &mut self,
        raw: &str,
    ) -> Result<(BoundBrowserInvocation, BrowserPermissionResource), BrowserHostError> {
        self.check()?;
        if self
            .pending
            .as_ref()
            .is_some_and(|binding| binding.is_live())
        {
            return Err(BrowserHostError::Rejected {
                code: BrowserFailureCode::ResourceLimit,
                operation: None,
            });
        }
        let invocation = self.host.prepare(raw)?;
        let resource = self.host.permission_resource(&invocation)?;
        self.pending = Some(resource.binding.clone());
        Ok((invocation, resource))
    }

    /// Revoke a declined invocation without sending any request.
    pub fn discard(&mut self, invocation: BoundBrowserInvocation) -> Result<(), BrowserHostError> {
        self.host.discard(invocation)
    }

    /// Wait while idle or seeking approval. Revokes pending work on disconnect,
    /// unsolicited input or cancellation. Safe to drop when a decision arrives.
    pub async fn disconnected(&mut self) {
        if let Some(peer) = self.host.executor.peer.as_mut() {
            tokio::select! {
                biased;
                _ = self.cancel.cancelled() => (),
                _ = peer.disconnected() => (),
            }
        }
        self.end();
    }

    /// Recheck the peer, ticket and exact approval and dispatch at most once.
    /// Never retry an unknown outcome. Dropping in-flight work terminates the peer.
    pub async fn execute_prepared(
        &mut self,
        invocation: BoundBrowserInvocation,
        authorization: BrowserInvocationAuthorization,
    ) -> Result<ValidatedBrowserOutput, BrowserHostError> {
        self.check()?;
        let deadline = Instant::now() + REQUEST;
        self.host.executor.deadline = deadline;
        self.host.executor.approval_deadline = authorization.resource().binding.expires_at();
        let mut guard = InFlight {
            session: self,
            returned: false,
        };
        let result = guard
            .session
            .host
            .execute_prepared(invocation, authorization, guard.session.cancel.cancelled())
            .await;
        guard.returned = true;
        drop(guard);
        // A ticket can expire before delegation while the operation clock
        // also runs out. End the peer even on a confirmed rejection, keeping
        // that rejection distinct from a late result after possible execution.
        let interrupted = self.cancel.is_cancelled() || Instant::now() >= deadline;
        if interrupted
            || self.host.executor.peer.is_none()
            || matches!(result, Err(BrowserHostError::Indeterminate))
        {
            self.end();
        }
        if interrupted && result.is_ok() {
            return Err(BrowserHostError::Indeterminate);
        }
        result
    }

    /// Stop the live peer or await an already requested abort. A cleanup error
    /// means that the operator must verify termination and staging independently.
    pub async fn shutdown(mut self) -> Result<(), SessionError> {
        self.host.context_mut().lose_synchronization();
        let mut result = Ok(());
        if let Some(peer) = self.host.executor.peer.take() {
            if self.cancel.is_cancelled() {
                drop(peer);
            } else if contained(peer.finish()).await.flatten().is_none() {
                result = Err(SessionError::Stop);
            }
        }
        peer::cleanup(self.reaped).await?;
        result
    }
}
