//! Operator selection and lifecycle of a local Computer helper.
//! Manual selection follows ADR-155. Opt-in task access follows ADR-164.

mod actions;
use actions::Actions;
pub use actions::ComputerActionScope;

pub(super) fn is_effect(op: &Op) -> bool {
    actions::effect(op)
}
mod application;
#[cfg(target_os = "linux")]
mod desktop;
mod peer;
mod profile;
mod task;
pub use task::{ComputerEvent, ComputerTarget, ComputerTasks};
#[cfg(windows)]
mod token;

use super::{
    ComputerHost, ComputerPermissionResolver, DesktopDispatch, ManagedComputerExecutor,
    project_metadata, validate_receipt,
};
pub use application::LocalApplication;
use peer::Peer;
pub(super) use profile::Profile;
pub use profile::Reconciliation;
use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};
use talos_core::computer::{
    ComputerCapability, ComputerExecutor, ComputerFailure as Failure, ComputerOperation as Op,
    ComputerOutput, ComputerRequest, ComputerSuccess as Success,
};
pub use talos_plugin::archive::ComputerPackageTarget;
use talos_plugin::archive::{ComputerReply, read_computer_package_for};
use tokio::{
    sync::{Mutex, watch},
    time::{Instant, sleep_until, timeout},
};
use tokio_util::sync::CancellationToken;

/// A setup or shutdown failure. No diagnostic contains peer or request data.
#[derive(Debug, thiserror::Error)]
pub enum SelectionError {
    /// The host could not validate the selected native candidate.
    #[error(
        "expected an absolute local Computer TBND with the matching lowercase SHA-256 and platform"
    )]
    Package,
    /// The application or session bus is not available.
    #[error("select a live application owned by this user in the active local desktop session")]
    Target,
    /// The profile must be stable, private and writable.
    #[error("Computer requires a trusted local profile with private writable state")]
    Profile,
    /// A concurrent host may still be writing.
    #[error("this profile already has a Computer session or reconciliation in progress")]
    Busy,
    /// No new session is allowed until the previous outcome is reconciled.
    #[error(
        "a previous write may have taken effect. Inspect the application independently before running talos computer recover"
    )]
    Pending,
    /// The supervisor could not establish a clean shutdown.
    #[error(
        "Computer shutdown was not confirmed. Check the application and helper before continuing"
    )]
    Shutdown,
}
impl From<std::io::Error> for SelectionError {
    fn from(_: std::io::Error) -> Self {
        Self::Profile
    }
}

async fn check_package(
    package: PathBuf,
    sha256: String,
    package_target: ComputerPackageTarget,
) -> Result<talos_plugin::archive::ComputerPackage, SelectionError> {
    let stop = CancellationToken::new();
    let cancel = stop.clone();
    let guard = stop.clone().drop_guard();
    let checked = timeout(
        Duration::from_secs(35),
        tokio::task::spawn_blocking(move || {
            #[cfg(windows)]
            profile::check_package_location(&package).map_err(|_| SelectionError::Package)?;
            read_computer_package_for(&package, &sha256, package_target, || cancel.is_cancelled())
                .map_err(|_| SelectionError::Package)
        }),
    )
    .await
    .map_err(|_| SelectionError::Package)?
    .map_err(|_| SelectionError::Package)??;
    guard.disarm();
    Ok(checked)
}

struct Target {
    app: Arc<LocalApplication>,
    actions: Option<Arc<Actions>>,
    #[cfg(target_os = "linux")]
    address: String,
    #[cfg(target_os = "linux")]
    desktop: Option<desktop::Desktop>,
}

// Restrict action launch to one explicit local endpoint. The trusted
// helper parses the address and verifies the desktop session separately.
#[cfg(target_os = "linux")]
fn local_action_bus(address: &str) -> bool {
    if address.len() > 4096 || address.contains(';') || address.chars().any(char::is_control) {
        return false;
    }
    let mut fields = address.split(',');
    let endpoint = fields.next().unwrap_or_default();
    (endpoint.starts_with("unix:path=/")
        || endpoint
            .strip_prefix("unix:abstract=")
            .is_some_and(|name| !name.is_empty()))
        && fields.next().is_none_or(|field| {
            field
                .strip_prefix("guid=")
                .is_some_and(|guid| guid.len() == 32 && guid.bytes().all(|b| b.is_ascii_hexdigit()))
        })
        && fields.next().is_none()
}

impl Target {
    fn select(app: Arc<LocalApplication>) -> Result<Self, SelectionError> {
        if !app.live() {
            return Err(SelectionError::Target);
        }
        #[cfg(target_os = "linux")]
        let address = std::env::var("DBUS_SESSION_BUS_ADDRESS")
            .ok()
            .filter(|s| s.starts_with("unix:") && !s.contains(';') && s.len() <= 4096)
            .ok_or(SelectionError::Target)?;
        Ok(Self {
            app,
            actions: None,
            #[cfg(target_os = "linux")]
            address,
            #[cfg(target_os = "linux")]
            desktop: None,
        })
    }
}

enum Stage {
    Ready(Vec<u8>),
    Live(Box<Peer>),
    Ended,
}

struct Backend {
    host_target: &'static str,
    package_target: &'static str,
    dispatch: DesktopDispatch,
    profile: Arc<Profile>,
    target: Target,
    stage: Mutex<Stage>,
    startup_error: std::sync::OnceLock<&'static str>,
    stop: CancellationToken,
    reaped: watch::Sender<Option<bool>>,
    ended: CancellationToken,
}

/// Lifetime owner of one selected package and process. Keep this owner and the
/// Tokio runtime alive through `shutdown`. Never share it across user sessions.
pub struct LocalComputer(Arc<Backend>);

impl LocalComputer {
    /// Check a local package and take the operator's exclusive profile lock.
    /// Pass a stable, trusted home directory, independently checked digest and
    /// explicit application PID. No process starts and no desktop is queried.
    /// The host must prevent concurrent changes to the home and descriptor
    /// inheritance. Keep Tokio the sole child reaper. Do not configure
    /// automatic SIGCHLD reaping. The selected native code runs as this user.
    pub async fn select(
        home: &Path,
        package: PathBuf,
        sha256: String,
        pid: u32,
    ) -> Result<Self, SelectionError> {
        Self::select_application(
            home,
            package,
            sha256,
            Arc::new(LocalApplication::inspect(pid)?),
        )
        .await
    }

    /// Select using the exact process snapshot shown to the operator. The
    /// same trust and process ownership requirements as [Self::select] apply.
    pub async fn select_application(
        home: &Path,
        package: PathBuf,
        sha256: String,
        app: Arc<LocalApplication>,
    ) -> Result<Self, SelectionError> {
        Self::select_application_for(home, package, sha256, app, ComputerPackageTarget::Host).await
    }

    /// Select a local helper for the exact application snapshot and an
    /// explicit host-chosen package target. See [Self::select] for the trust,
    /// process ownership and profile requirements. Never delegate the choice
    /// to a model or the package. Review both targets before granting access.
    ///
    /// [ComputerPackageTarget::StaticMusl] is only for a separate static
    /// process on a supported GNU host. There is no retry with another ABI.
    /// Action packages require [ComputerTasks::setup_actions] and are
    /// rejected here. Selection neither starts the helper nor approves any operation.
    pub async fn select_application_for(
        home: &Path,
        package: PathBuf,
        sha256: String,
        app: Arc<LocalApplication>,
        package_target: ComputerPackageTarget,
    ) -> Result<Self, SelectionError> {
        Self::select_profile(home, package, sha256, app, package_target, None).await
    }

    // Only ComputerTasks can provide a live action scope. In particular
    // the manual selection API must not accept the new package.
    async fn select_profile(
        home: &Path,
        package: PathBuf,
        sha256: String,
        app: Arc<LocalApplication>,
        package_target: ComputerPackageTarget,
        action_scope: Option<ComputerActionScope>,
    ) -> Result<Self, SelectionError> {
        if package_target.is_actions() != action_scope.is_some() {
            return Err(SelectionError::Package);
        }
        let mut target = Target::select(app)?;
        #[cfg(target_os = "linux")]
        if action_scope.is_some() && !local_action_bus(&target.address) {
            return Err(SelectionError::Target);
        }
        #[cfg(target_os = "linux")]
        if package_target.requires_visual() {
            target.desktop =
                Some(desktop::Desktop::current(package_target).ok_or(SelectionError::Target)?);
        }
        target.actions = action_scope.map(|scope| Arc::new(Actions::new(scope, package_target)));
        let profile = Arc::new(Profile::lock(home)?);
        if profile.pending()? {
            return Err(SelectionError::Pending);
        }
        let stop = CancellationToken::new();
        let checked = check_package(package, sha256, package_target).await?;
        if !target.app.live() {
            return Err(SelectionError::Target);
        }
        let ended = CancellationToken::new();
        let backend = Arc::new(Backend {
            host_target: checked.host_target,
            package_target: checked.package_target,
            dispatch: DesktopDispatch {
                journal: Some((profile.clone(), ended.clone())),
                ..Default::default()
            },
            profile,
            target,
            stage: Mutex::new(Stage::Ready(checked.executable)),
            startup_error: std::sync::OnceLock::new(),
            stop,
            reaped: watch::channel(Some(true)).0,
            ended,
        });
        // No task may keep the profile or session alive after its owner leaves.
        let weak = Arc::downgrade(&backend);
        let stop = backend.stop.clone();
        let target = backend.target.app.clone();
        // A monitor dropped before its first poll must also revoke authority.
        let guard = stop.clone().drop_guard();
        tokio::spawn(async move {
            let _revoke = guard;
            loop {
                tokio::select! {
                    biased;
                    () = stop.cancelled() => return,
                    () = tokio::time::sleep(Duration::from_millis(500)) => {},
                }
                let app = target.clone();
                if matches!(
                    timeout(
                        Duration::from_secs(2),
                        tokio::task::spawn_blocking(move || app.live())
                    )
                    .await,
                    Ok(Ok(true))
                ) {
                    continue;
                }
                if !stop.is_cancelled()
                    && let Some(backend) = weak.upgrade()
                {
                    // Cancellation interrupts in-flight I/O. Dropping an idle
                    // peer terminates it immediately without another request.
                    stop.cancel();
                    backend.ended.cancel();
                    *backend.stage.lock().await = Stage::Ended;
                }
                return;
            }
        });
        Ok(Self(backend))
    }

    /// Build target of the embedding host, independent of the selected file.
    pub fn host_target(&self) -> &'static str {
        self.0.host_target
    }

    /// Target verified on the selected helper. It may differ from [Self::host_target].
    pub fn package_target(&self) -> &'static str {
        self.0.package_target
    }

    /// Return a fixed local diagnostic if staging, launch or handshake failed.
    /// It contains no peer or request data. Always confirm cleanup separately.
    pub fn startup_error(&self) -> Option<&'static str> {
        self.0.startup_error.get().copied()
    }

    /// Wait for loss of the selected process or OS session, including while
    /// the operator is reviewing a request. Use shutdown to confirm cleanup.
    pub async fn revoked(&self) {
        self.0.stop.cancelled().await;
    }

    /// Bind trusted human policy after explicit approval of the package and PID.
    /// Only an admitted invocation can start the selected program.
    pub fn host(&self, permissions: Arc<dyn ComputerPermissionResolver>) -> ComputerHost {
        ComputerHost::new(self.0.clone(), permissions)
    }

    /// Wait for a terminal dispatch (close, failure or lost exchange).
    /// This is a lifecycle signal, never a cleanup receipt. The owner must
    /// still revoke grants and call shutdown even if this wait is cancelled.
    pub async fn ended(&self) {
        self.0.ended.cancelled().await;
        // A successful close ends the transport before the host has projected
        // its receipt. Do not race that final grant check with natural teardown.
        drop(self.0.dispatch.state.lock().await);
    }

    /// Revoke further use and wait for process ownership to end. Uncertain
    /// writes remain blocked across restart, including after successful exit.
    pub async fn shutdown(self) -> Result<(), SelectionError> {
        self.0.stop.cancel();
        let mut reaped = self.0.reaped.subscribe();
        timeout(Duration::from_secs(3), async {
            let stage = std::mem::replace(&mut *self.0.stage.lock().await, Stage::Ended);
            let graceful = if let Stage::Live(peer) = stage {
                peer.finish().await.is_ok()
            } else {
                true
            };
            let outcome = *reaped
                .wait_for(Option::is_some)
                .await
                .map_err(|_| SelectionError::Shutdown)?;
            if !graceful || outcome != Some(true) {
                return Err(SelectionError::Shutdown);
            }
            if self.0.profile.pending()? {
                return Err(SelectionError::Pending);
            }
            Ok(())
        })
        .await
        .map_err(|_| SelectionError::Shutdown)?
    }
}

impl Drop for LocalComputer {
    fn drop(&mut self) {
        self.0.stop.cancel();
        if let Ok(mut stage) = self.0.stage.try_lock() {
            *stage = Stage::Ended;
        }
    }
}

struct Approval<'a> {
    stop: &'a CancellationToken,
    cancelled: CancellationToken,
    revoked: CancellationToken,
    deadline: Instant,
}

impl Approval<'_> {
    fn live(&self) -> bool {
        !self.stop.is_cancelled()
            && !self.cancelled.is_cancelled()
            && !self.revoked.is_cancelled()
            && Instant::now() < self.deadline
    }
    async fn expired(&self) {
        tokio::select! {
            ()=self.stop.cancelled()=>{},
            ()=self.cancelled.cancelled()=>{},
            ()=self.revoked.cancelled()=>{},
            ()=sleep_until(self.deadline)=>{},
        }
    }
}

fn supported(op: &Op) -> bool {
    match op {
        Op::Capabilities {}
        | Op::OpenSession {}
        | Op::ListWindows { .. }
        | Op::ObserveSemantic(_)
        | Op::CloseSession { .. } => true,
        Op::SetValue { value, .. } => !value.contains('\0'),
        _ => false,
    }
}

impl Backend {
    async fn dispatch(
        &self,
        request: ComputerRequest,
        approval: &Approval<'_>,
    ) -> Result<ComputerOutput, Failure> {
        let payload = serde_json::to_string(&request).map_err(|_| Failure::Unsupported)?;
        let op = request.into_operation();
        let actions = self.target.actions.as_deref();
        if !actions.map_or_else(|| supported(&op), |a| a.permits(&op))
            || payload.len() > talos_core::computer::MAX_REQUEST_BYTES
        {
            return Err(Failure::Unsupported);
        }
        let mut slot = self.stage.lock().await;
        if !approval.live() {
            return Err(Failure::CancelledBeforeEffect);
        }
        // The only path back to Live is a timely, fully matched receipt.
        // Dropping the future always drops the peer, even during setup.
        let current = std::mem::replace(&mut *slot, Stage::Ended);
        let ended = self.ended.clone().drop_guard();
        if self.profile.pending().map_err(|_| Failure::Indeterminate)? {
            return Err(Failure::Indeterminate);
        }
        if !self.target.app.live() {
            return Err(Failure::StaleTarget);
        }
        let mut peer = match current {
            Stage::Ended => return Err(Failure::StaleTarget),
            Stage::Live(peer) => peer,
            Stage::Ready(image) => {
                let mut peer = Peer::launch(
                    image,
                    &self.target,
                    self.profile.clone(),
                    self.reaped.clone(),
                    approval,
                )
                .map_err(|message| {
                    let _ = self.startup_error.set(message);
                    Failure::Unsupported
                })?;
                peer.start(approval).await.map_err(|_| {
                    let _ = self.startup_error.set("Computer helper handshake failed.");
                    Failure::Unsupported
                })?;
                Box::new(peer)
            }
        };
        if !self.target.app.live() {
            return Err(Failure::StaleTarget);
        }
        if !approval.live() {
            return Err(Failure::CancelledBeforeEffect);
        }
        let frame = peer
            .prepare(&payload, approval)
            .map_err(|_| Failure::Unsupported)?;
        let write = is_effect(&op);
        let observation_deadline = if write && let Some(actions) = actions {
            Some(actions.consume(&op).ok_or(Failure::StaleTarget)?)
        } else {
            None
        };
        if write {
            self.profile.begin().map_err(|_| Failure::Indeterminate)?;
        }
        if !approval.live()
            || !self.target.app.live()
            || Instant::now() >= frame.0
            || observation_deadline.is_some_and(|end| Instant::now() >= end)
        {
            if write {
                self.profile.settle().map_err(|_| Failure::Indeterminate)?;
            }
            return Err(Failure::CancelledBeforeEffect);
        }
        let limit = frame.0;
        let sent = Instant::now();
        let reply = peer
            .request(frame, approval)
            .await
            .map_err(|_| Failure::Indeterminate)?;
        if !approval.live() || !self.target.app.live() {
            return Err(Failure::Indeterminate);
        }
        match reply {
            ComputerReply::Error(text) => Err(failure_receipt(
                &text,
                write.then_some(self.profile.as_ref()),
            )),
            ComputerReply::Result(text) => {
                let output = if let Some(actions) = actions {
                    let (mut output, png_bytes) = actions.accept(&op, &text, sent)?;
                    if let Some(len) = png_bytes {
                        let expires = actions.expiry().ok_or(Failure::StaleTarget)?;
                        let png = peer
                            .read_png(len, limit.min(expires), approval)
                            .await
                            .map_err(|_| Failure::Indeterminate)?;
                        if !self.target.app.live() || !approval.live() {
                            return Err(Failure::Revoked);
                        }
                        // The negotiated profile permits RGB8, non-interlaced PNG only.
                        // The host also validates the complete compressed image.
                        if png.get(24..29) != Some(&[8, 2, 0, 0, 0])
                            || !png.ends_with(b"\x00\x00\x00\x00IEND\xaeB\x60\x82")
                        {
                            return Err(Failure::Indeterminate);
                        }
                        output.image = Some(
                            talos_core::provider::EphemeralImage::png(png, expires.into_std())
                                .ok_or(Failure::Indeterminate)?,
                        );
                    }
                    output
                } else {
                    receipt(&op, &text)?
                };
                if matches!(op, Op::CloseSession { .. }) {
                    peer.finish().await.map_err(|_| Failure::Indeterminate)?;
                } else {
                    if !approval.live() {
                        return Err(Failure::Indeterminate);
                    }
                    *slot = Stage::Live(peer);
                    ended.disarm();
                }
                Ok(output)
            }
        }
    }
}

fn failure_receipt(text: &str, pending: Option<&Profile>) -> Failure {
    // serde also accepts an object containing a unit variant. The domain
    // wire format permits only a JSON string for a negative receipt.
    if !text.trim_start().starts_with('"') {
        return Failure::Indeterminate;
    }
    let Ok(failure) = serde_json::from_str::<Failure>(text) else {
        return Failure::Indeterminate;
    };
    if !matches!(failure, Failure::Indeterminate | Failure::PartialEffect)
        && let Some(profile) = pending
        && profile.settle().is_err()
    {
        return Failure::Indeterminate;
    }
    failure
}

fn receipt(op: &Op, text: &str) -> Result<ComputerOutput, Failure> {
    // Deserialize the strict type first to preserve duplicate-key failures.
    // Then rule out positional structs, noncanonical identities and aliases.
    let result: Success = serde_json::from_str(text).map_err(|_| Failure::Indeterminate)?;
    let value: serde_json::Value =
        serde_json::from_str(text).map_err(|_| Failure::Indeterminate)?;
    if serde_json::to_value(&result).map_err(|_| Failure::Indeterminate)? != value {
        return Err(Failure::Indeterminate);
    }
    validate_receipt(op, &result).map_err(|_| Failure::Indeterminate)?;
    project_metadata(&result).map_err(|_| Failure::Indeterminate)?;
    let mut seen = std::collections::HashSet::new();
    let valid = match &result {
        Success::Capabilities(caps) => {
            use ComputerCapability::*;
            let expected = [
                Capabilities,
                OpenSession,
                ListWindows,
                ObserveSemantic,
                SetValue,
                CloseSession,
            ];
            caps.len() == expected.len() && expected.iter().all(|cap| caps.contains(cap))
        }
        Success::SessionOpened(id) => !id.is_nil(),
        Success::Windows(windows) => windows
            .iter()
            .all(|w| !w.window.is_nil() && seen.insert(w.window)),
        Success::SemanticObserved {
            observation,
            elements,
        } => {
            !observation.observation.is_nil()
                && elements.iter().all(|id| !id.is_nil() && seen.insert(*id))
        }
        Success::Completed {} => true,
        _ => false,
    };
    if !valid {
        return Err(Failure::Indeterminate);
    }
    Ok(ComputerOutput {
        result,
        image: None,
    })
}

#[async_trait::async_trait]
impl ComputerExecutor for Backend {
    async fn execute(&self, _: ComputerRequest) -> Result<ComputerOutput, Failure> {
        Err(Failure::Denied)
    }
}

#[async_trait::async_trait]
impl ManagedComputerExecutor for Backend {
    fn desktop_dispatch(&self) -> &DesktopDispatch {
        &self.dispatch
    }
    async fn execute_managed(
        &self,
        _: ComputerRequest,
        _: CancellationToken,
    ) -> Result<ComputerOutput, Failure> {
        Err(Failure::Denied)
    }
    fn execute_admitted(
        &self,
        request: ComputerRequest,
        cancelled: CancellationToken,
        deadline: Instant,
        revoked: CancellationToken,
    ) -> std::pin::Pin<Box<dyn Future<Output = Result<ComputerOutput, Failure>> + Send + '_>> {
        Box::pin(async move {
            let approval = Approval {
                stop: &self.stop,
                cancelled,
                revoked,
                deadline,
            };
            let future = self.dispatch(request, &approval);
            tokio::pin!(future);
            std::future::poll_fn(|cx| {
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| future.as_mut().poll(cx)))
                    .unwrap_or(std::task::Poll::Ready(Err(Failure::Indeterminate)))
            })
            .await
        })
    }
}

#[cfg(test)]
mod tests;
