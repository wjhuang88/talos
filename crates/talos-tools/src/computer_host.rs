//! Host-side limits for model-visible desktop metadata.

#[cfg(all(
    feature = "computer-helper",
    any(target_os = "linux", target_os = "macos", windows)
))]
pub mod local;

use std::sync::Arc;
use talos_core::computer::{
    ComputerExecutor, ComputerFailure, ComputerRequest, ComputerRequestError, ComputerSuccess,
};
use talos_core::computer::{ComputerOperation, InputTarget, ObservationRef};
use talos_core::provider::EphemeralImage;
use talos_core::tool::{PreparedExecutionOutput, ToolExecutionOutput};
use tokio::sync::Mutex;
use tokio::time::{Instant, sleep_until};
use tokio_util::sync::CancellationToken;

/// Shared dispatch and quarantine state owned by a managed desktop backend.
/// Backend handles for the same desktop must refer to the same state.
pub struct DesktopDispatch {
    #[cfg(all(
        feature = "computer-helper",
        any(target_os = "linux", target_os = "macos", windows)
    ))]
    journal: Option<(Arc<local::Profile>, CancellationToken)>,
    state: Mutex<DispatchState>,
}

struct DispatchState {
    ready: bool,
    pixel: Option<(ObservationRef, u32, u32)>,
}

impl Default for DesktopDispatch {
    fn default() -> Self {
        Self {
            #[cfg(all(
                feature = "computer-helper",
                any(target_os = "linux", target_os = "macos", windows)
            ))]
            journal: None,
            state: Mutex::new(DispatchState {
                ready: true,
                pixel: None,
            }),
        }
    }
}

/// Executor that can acknowledge cancellation and report effects at termination.
#[async_trait::async_trait]
pub trait ManagedComputerExecutor: ComputerExecutor {
    /// Return the persistent admission state of this desktop.
    fn desktop_dispatch(&self) -> &DesktopDispatch;

    /// Check a previously qualified semantic capability for the exact target without I/O.
    /// Return false only for an unavailable capability. Denial, revocation, stale identity
    /// and uncertain effects must return their typed error and terminate selection.
    fn supports_semantic(&self, _operation: &ComputerOperation) -> Result<bool, ComputerFailure> {
        Ok(false)
    }

    /// Dispatch under the host's exact grant. Implementations that perform
    /// asynchronous setup can check the grant again just before delivery.
    /// The host still propagates timeout and revocation through cancellation.
    fn execute_admitted(
        &self,
        request: ComputerRequest,
        cancellation: CancellationToken,
        _expires: Instant,
        _revoked: CancellationToken,
    ) -> std::pin::Pin<
        Box<
            dyn Future<Output = Result<talos_core::computer::ComputerOutput, ComputerFailure>>
                + Send
                + '_,
        >,
    > {
        // Preserve construction-time revocation before the host polls the task.
        self.execute_managed(request, cancellation)
    }

    /// Stop issuing effects when signalled. Return only after cleanup; report
    /// partial or indeterminate effects explicitly if completion cannot be proved.
    async fn execute_managed(
        &self,
        request: ComputerRequest,
        cancellation: CancellationToken,
    ) -> Result<talos_core::computer::ComputerOutput, ComputerFailure>;
}

/// Non-cloneable approval issued by trusted policy for one exact operation.
pub struct ComputerGrant {
    request: ComputerRequest,
    expires: Instant,
    revoked: CancellationToken,
}

impl ComputerGrant {
    /// Bind approval to an immutable request, expiry and policy-owned invalidation signal.
    pub fn new(request: ComputerRequest, expires: Instant, revoked: CancellationToken) -> Self {
        Self {
            request,
            expires,
            revoked,
        }
    }
}

/// Trusted host policy consulted immediately before a desktop operation.
#[async_trait::async_trait]
pub trait ComputerPermissionResolver: Send + Sync {
    /// Decide access to the exact immutable request including its target and payload.
    fn take_grant(&self, request: &ComputerRequest) -> Option<ComputerGrant>;

    /// Request a fresh interactive grant if the host needs asynchronous input.
    /// Existing synchronous policies continue to use their one-use resolver.
    async fn request_grant(&self, request: &ComputerRequest) -> Option<ComputerGrant> {
        self.take_grant(request)
    }

    /// Explicit consent to disclose pixels for this exact observation to the model.
    fn allows_image_disclosure(&self, _request: &ComputerRequest) -> bool {
        false
    }
}

/// Failures from parsing, admission, execution or result projection.
#[derive(Debug, thiserror::Error)]
pub enum ComputerHostError {
    /// Original bytes failed strict domain parsing.
    #[error(transparent)]
    InvalidRequest(#[from] ComputerRequestError),
    /// Host policy refused this invocation.
    #[error("desktop operation denied")]
    Denied,
    /// The deadline supplied by the host passed before dispatch.
    #[error("desktop invocation expired")]
    Expired,
    /// The host invalidated this preparation before dispatch.
    #[error("desktop invocation revoked")]
    Revoked,
    /// The executor returned a typed failure.
    #[error("desktop execution failed: {0:?}")]
    Execution(ComputerFailure),
    /// The backend response exceeded host limits.
    #[error(transparent)]
    Projection(#[from] ProjectionError),
}

/// Explicit host for one desktop. Callers share this instance to serialize operations.
pub struct ComputerHost {
    accessibility: Option<Arc<dyn ManagedComputerExecutor>>,
    executor: Arc<dyn ManagedComputerExecutor>,
    permissions: Arc<dyn ComputerPermissionResolver>,
}

impl ComputerHost {
    /// Bind the selected executor and its host-owned permission resolver.
    pub fn new(
        executor: Arc<dyn ManagedComputerExecutor>,
        permissions: Arc<dyn ComputerPermissionResolver>,
    ) -> Self {
        Self {
            accessibility: None,
            executor,
            permissions,
        }
    }

    /// Prefer a qualified accessibility adapter for semantic operations. Both adapters
    /// must share the same desktop dispatch state and enforce the request at delivery.
    pub fn with_accessibility_executor(
        mut self,
        adapter: Arc<dyn ManagedComputerExecutor>,
    ) -> Result<Self, ComputerFailure> {
        if !std::ptr::eq(adapter.desktop_dispatch(), self.executor.desktop_dispatch()) {
            return Err(ComputerFailure::StaleTarget);
        }
        self.accessibility = Some(adapter);
        Ok(self)
    }

    fn select_executor(
        &self,
        operation: &ComputerOperation,
        check_authority: impl Fn() -> Result<(), ComputerHostError>,
    ) -> Result<&dyn ManagedComputerExecutor, ComputerHostError> {
        if let Some(accessibility) = &self.accessibility
            && matches!(
                operation,
                ComputerOperation::ObserveSemantic(_)
                    | ComputerOperation::InvokeElement(_)
                    | ComputerOperation::SetValue { .. }
            )
        {
            if accessibility
                .supports_semantic(operation)
                .map_err(ComputerHostError::Execution)?
            {
                return Ok(accessibility.as_ref());
            }
            check_authority()?;
            if !self
                .executor
                .supports_semantic(operation)
                .map_err(ComputerHostError::Execution)?
            {
                return Err(ComputerHostError::Execution(ComputerFailure::Unsupported));
            }
        }
        Ok(self.executor.as_ref())
    }

    async fn grant(
        &self,
        request: &ComputerRequest,
        deadline: Instant,
        stop: &CancellationToken,
    ) -> Result<ComputerGrant, ComputerHostError> {
        tokio::select! {
            biased;
            () = stop.cancelled()=> Err(ComputerHostError::Revoked),
            () = sleep_until(deadline)=> Err(ComputerHostError::Expired),
            grant=self.permissions.request_grant(request)=>grant.filter(|g| &g.request==request).ok_or(ComputerHostError::Denied),
        }
    }

    /// Prepare a one-use invocation from original bytes without dispatching it.
    pub fn prepare(
        &self,
        bytes: &[u8],
        deadline: Instant,
        revocation: CancellationToken,
    ) -> Result<PreparedComputerRequest<'_>, ComputerHostError> {
        Ok(PreparedComputerRequest {
            host: self,
            grant: None,
            request: ComputerRequest::parse(bytes)?,
            deadline,
            revocation,
        })
    }
}

/// One parsed request bound to its originating host.
pub struct PreparedComputerRequest<'a> {
    host: &'a ComputerHost,
    grant: Option<ComputerGrant>,
    deadline: Instant,
    revocation: CancellationToken,
    request: ComputerRequest,
}

impl PreparedComputerRequest<'_> {
    /// Resolve permission after acquiring the desktop slot, dispatch once, and project metadata.
    pub async fn execute(self) -> Result<String, ComputerHostError> {
        Ok(self.execute_with_attachments().await?.output.result.content)
    }

    /// Transfer separately approved observation pixels only to the active provider request.
    pub async fn execute_with_attachments(
        self,
    ) -> Result<PreparedExecutionOutput, ComputerHostError> {
        if self.revocation.is_cancelled() {
            return Err(ComputerHostError::Revoked);
        }
        if Instant::now() >= self.deadline {
            return Err(ComputerHostError::Expired);
        }
        let grant = match self.grant {
            Some(grant) if grant.request == self.request => grant,
            Some(_) => return Err(ComputerHostError::Denied),
            None => {
                self.host
                    .grant(&self.request, self.deadline, &self.revocation)
                    .await?
            }
        };
        let deadline = self.deadline.min(grant.expires);
        let mut state = tokio::select! {
            biased;
            () = self.revocation.cancelled() => return Err(ComputerHostError::Revoked),
            () = sleep_until(deadline) => return Err(ComputerHostError::Expired),
            () = grant.revoked.cancelled() => return Err(ComputerHostError::Revoked),
            guard = self.host.executor.desktop_dispatch().state.lock() => guard,
        };
        if !state.ready {
            return Err(ComputerHostError::Execution(ComputerFailure::Indeterminate));
        }
        if self.revocation.is_cancelled() || grant.revoked.is_cancelled() {
            return Err(ComputerHostError::Revoked);
        }
        if Instant::now() >= deadline {
            return Err(ComputerHostError::Expired);
        }
        let operation = self.request.clone().into_operation();
        match &operation {
            ComputerOperation::Click {
                target: InputTarget::Pixel { observation, x, y },
            }
            | ComputerOperation::Scroll {
                target: InputTarget::Pixel { observation, x, y },
                ..
            } if !state.pixel.as_ref().is_some_and(|(id, width, height)| {
                id == observation && x < width && y < height
            }) =>
            {
                return Err(ComputerHostError::Execution(ComputerFailure::StaleTarget));
            }
            _ => {}
        }
        // A new observation supersedes the previous pixel basis even if capture fails.
        if matches!(
            operation,
            ComputerOperation::Observe(_)
                | ComputerOperation::ObserveSemantic(_)
                | ComputerOperation::CloseSession { .. }
        ) {
            state.pixel = None;
        }
        let check_authority = || {
            if self.revocation.is_cancelled() || grant.revoked.is_cancelled() {
                return Err(ComputerHostError::Revoked);
            }
            if Instant::now() >= deadline {
                return Err(ComputerHostError::Expired);
            }
            Ok(())
        };
        let executor = self.host.select_executor(&operation, check_authority)?;
        check_authority()?;
        let cancellation = self.revocation.child_token();
        let _cancel_on_drop = cancellation.clone().drop_guard();
        state.ready = false;
        let execution = executor.execute_admitted(
            self.request.clone(),
            cancellation.clone(),
            deadline,
            grant.revoked.clone(),
        );
        tokio::pin!(execution);
        let mut started = false;
        let result = tokio::select! {
            biased;
            () = cancellation.cancelled() => None,
            () = grant.revoked.cancelled() => None,
            () = sleep_until(deadline) => None,
            receipt = std::future::poll_fn(|cx| {
                started = true;
                execution.as_mut().poll(cx)
            }) => Some(receipt),
        };
        let receipt = match result {
            Some(receipt) => receipt,
            None if !started => {
                state.ready = true;
                check_authority()?;
                return Err(ComputerHostError::Revoked);
            }
            None => {
                cancellation.cancel();
                tokio::time::timeout(std::time::Duration::from_secs(2), execution)
                    .await
                    .map_err(|_| ComputerHostError::Execution(ComputerFailure::Indeterminate))?
            }
        };
        state.ready = true;
        let output = receipt.map_err(ComputerHostError::Execution)?;
        // A positive native receipt has handed responsibility to the host.
        // Keep the end signal armed until projection and durable settlement
        // both succeed. The supervisor waits for this dispatch lock.
        #[cfg(all(
            feature = "computer-helper",
            any(target_os = "linux", target_os = "macos", windows)
        ))]
        let pending_write = executor
            .desktop_dispatch()
            .journal
            .as_ref()
            .filter(|_| local::is_effect(&operation))
            .map(|(profile, ended)| (profile, ended.clone().drop_guard()));
        if (self.revocation.is_cancelled() || grant.revoked.is_cancelled())
            || Instant::now() >= deadline
        {
            return Err(ComputerHostError::Execution(ComputerFailure::Indeterminate));
        }
        validate_receipt(&operation, &output.result)?;
        let metadata = project_metadata(&output.result)?;
        let mut projected = PreparedExecutionOutput::from(ToolExecutionOutput::success(metadata));
        if let Some(image) = output.image {
            let (
                ComputerOperation::Observe(target),
                ComputerSuccess::Observed {
                    observation,
                    width,
                    height,
                    ..
                },
            ) = (operation, &output.result)
            else {
                return Err(ProjectionError::Invalid.into());
            };
            if target != observation.window {
                return Err(ProjectionError::Invalid.into());
            }
            let disclose = self.host.permissions.allows_image_disclosure(&self.request);
            let restriction = image.disclosure();
            let (bytes, expiry) = image.into_live_png().ok_or(ProjectionError::Invalid)?;
            crate::bounded_png::validate_png(&bytes, *width, *height)
                .map_err(|_| ProjectionError::Invalid)?;
            if (self.revocation.is_cancelled() || grant.revoked.is_cancelled())
                || Instant::now() >= deadline
            {
                return Err(ComputerHostError::Revoked);
            }
            if disclose && self.host.permissions.allows_image_disclosure(&self.request) {
                let mut validated =
                    EphemeralImage::png(bytes, expiry).ok_or(ProjectionError::Invalid)?;
                if let Some((authority, _)) = restriction {
                    if !authority.permitted() {
                        return Err(ComputerHostError::Revoked);
                    }
                    validated = validated.restrict(authority);
                }
                projected.images.push(validated);
            }
            state.pixel = Some((observation.clone(), *width, *height));
        }
        // A native writer persists pending before dispatch. Only an admitted,
        // matched and projected receipt settles it. Losing this future leaves
        // the record intact for independent operator reconciliation.
        #[cfg(all(
            feature = "computer-helper",
            any(target_os = "linux", target_os = "macos", windows)
        ))]
        if let Some((profile, ended)) = pending_write {
            check_authority()
                .map_err(|_| ComputerHostError::Execution(ComputerFailure::Indeterminate))?;
            profile
                .settle()
                .map_err(|_| ComputerHostError::Execution(ComputerFailure::Indeterminate))?;
            ended.disarm();
        }
        Ok(projected)
    }
}

/// Explicitly installed desktop tool bound to a host, session lifetime and operation timeout.
pub struct ManagedComputerTool {
    host: Arc<ComputerHost>,
    session: CancellationToken,
    timeout: std::time::Duration,
}

impl ManagedComputerTool {
    /// The exact original-argument schema, independent of a live selection.
    pub fn request_schema() -> serde_json::Value {
        schemars::schema_for!(ComputerRequest).to_value()
    }

    /// Bind a host without probing or starting a desktop.
    pub fn new(
        host: Arc<ComputerHost>,
        session: CancellationToken,
        timeout: std::time::Duration,
    ) -> Self {
        Self {
            host,
            session,
            timeout,
        }
    }
}

use talos_core::tool::{
    AgentTool, AuthorizedToolInvocation, PreparedInvocationError, PreparedToolInvocation,
    ToolResult, ToolResultProjection,
};

#[async_trait::async_trait]
impl AgentTool for ManagedComputerTool {
    fn name(&self) -> &str {
        "computer"
    }
    fn description(&self) -> &str {
        "Host-authorized desktop observation and interaction"
    }
    fn parameters(&self) -> serde_json::Value {
        Self::request_schema()
    }
    fn requires_original_invocation(&self) -> bool {
        true
    }
    async fn execute(&self, _: serde_json::Value) -> ToolResult {
        ToolResult::error("original desktop invocation required")
    }
    fn project_input(&self, _: &serde_json::Value) -> serde_json::Value {
        serde_json::json!({})
    }
    fn project_result(&self, result: &ToolResult) -> ToolResultProjection {
        ToolResultProjection {
            model_content: result.content.clone(),
            display_content: "desktop invocation finished".into(),
            persistence_content: "desktop invocation finished".into(),
        }
    }
    async fn prepare_computer_invocation(
        &self,
        original: &[u8],
    ) -> Result<Box<dyn PreparedToolInvocation>, PreparedInvocationError> {
        let request =
            ComputerRequest::parse(original).map_err(|_| PreparedInvocationError::Denied)?;
        let deadline = Instant::now()
            .checked_add(self.timeout)
            .ok_or(PreparedInvocationError::Denied)?;
        Ok(Box::new(DesktopInvocation {
            host: self.host.clone(),
            request,
            deadline,
            session: self.session.child_token(),
        }))
    }
}

struct DesktopInvocation {
    host: Arc<ComputerHost>,
    request: ComputerRequest,
    deadline: Instant,
    session: CancellationToken,
}

#[async_trait::async_trait]
impl PreparedToolInvocation for DesktopInvocation {
    async fn authorize(
        self: Box<Self>,
    ) -> Result<Box<dyn AuthorizedToolInvocation>, PreparedInvocationError> {
        if self.session.is_cancelled() || Instant::now() >= self.deadline {
            return Err(PreparedInvocationError::Denied);
        }
        let grant = self
            .host
            .grant(&self.request, self.deadline, &self.session)
            .await
            .map_err(|_| PreparedInvocationError::Denied)?;
        if grant.revoked.is_cancelled()
            || self.session.is_cancelled()
            || Instant::now() >= self.deadline.min(grant.expires)
        {
            return Err(PreparedInvocationError::Denied);
        }
        Ok(Box::new(AuthorizedDesktop {
            invocation: *self,
            grant,
        }))
    }
}

struct AuthorizedDesktop {
    invocation: DesktopInvocation,
    grant: ComputerGrant,
}

#[async_trait::async_trait]
impl AuthorizedToolInvocation for AuthorizedDesktop {
    async fn execute(self: Box<Self>) -> ToolExecutionOutput {
        self.execute_with_attachments().await.output
    }
    async fn execute_with_attachments(self: Box<Self>) -> PreparedExecutionOutput {
        let prepared = PreparedComputerRequest {
            host: &self.invocation.host,
            grant: Some(self.grant),
            request: self.invocation.request,
            deadline: self.invocation.deadline,
            revocation: self.invocation.session,
        };
        prepared
            .execute_with_attachments()
            .await
            .unwrap_or_else(|error| ToolExecutionOutput::error(error.to_string()).into())
    }
}

/// Maximum number of identities returned by one desktop operation.
pub const MAX_DESKTOP_ITEMS: usize = 256;
/// Maximum encoded size of one model-visible metadata result.
pub const MAX_DESKTOP_METADATA_BYTES: usize = 16 * 1024;

/// Result projection exceeded an admission limit.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ProjectionError {
    /// The backend returned too many items.
    #[error("desktop result item count exceeds host limit")]
    TooManyItems,
    /// The model-visible representation exceeds the byte budget.
    #[error("desktop result exceeds host byte limit")]
    TooLarge,
    /// The domain metadata could not be encoded.
    #[error("invalid desktop metadata")]
    Invalid,
}

fn validate_receipt(
    operation: &ComputerOperation,
    result: &ComputerSuccess,
) -> Result<(), ProjectionError> {
    use ComputerOperation as Op;
    use ComputerSuccess as Success;

    let matches = match (operation, result) {
        (Op::Capabilities {}, Success::Capabilities(_))
        | (Op::OpenSession {}, Success::SessionOpened(_))
        | (Op::ListApplications { .. }, Success::Applications(_)) => true,
        (Op::ListWindows { session }, Success::Windows(windows)) => {
            if windows.len() > MAX_DESKTOP_ITEMS {
                return Err(ProjectionError::TooManyItems);
            }
            windows.iter().all(|window| window.session == *session)
        }
        (Op::ObserveSemantic(target), Success::SemanticObserved { observation, .. }) => {
            target == &observation.window
        }
        (
            Op::Observe(target),
            Success::Observed {
                observation,
                width,
                height,
                ..
            },
        ) => target == &observation.window && *width > 0 && *height > 0,
        (
            Op::CloseSession { .. }
            | Op::FocusWindow(_)
            | Op::Click { .. }
            | Op::TypeText { .. }
            | Op::PressKey { .. }
            | Op::Scroll { .. }
            | Op::InvokeElement(_)
            | Op::SetValue { .. },
            Success::Completed {},
        ) => true,
        _ => false,
    };
    if matches {
        Ok(())
    } else {
        Err(ProjectionError::Invalid)
    }
}

/// Encode a bounded metadata projection without image bytes or request content.
pub fn project_metadata(result: &ComputerSuccess) -> Result<String, ProjectionError> {
    let count = match result {
        ComputerSuccess::Applications(items) => items.len(),
        ComputerSuccess::Windows(items) => items.len(),
        ComputerSuccess::Capabilities(items) => items.len(),
        ComputerSuccess::Observed { elements, .. }
        | ComputerSuccess::SemanticObserved { elements, .. } => elements.len(),
        ComputerSuccess::Completed {} | ComputerSuccess::SessionOpened(_) => 1,
    };
    if count > MAX_DESKTOP_ITEMS {
        return Err(ProjectionError::TooManyItems);
    }
    // Every variable-size member is a counted list of fixed-size domain tokens.
    encode_metadata(result)
}

fn encode_metadata(result: &impl serde::Serialize) -> Result<String, ProjectionError> {
    let encoded = serde_json::to_string(result).map_err(|_| ProjectionError::Invalid)?;
    if encoded.len() > MAX_DESKTOP_METADATA_BYTES {
        return Err(ProjectionError::TooLarge);
    }
    Ok(encoded)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn accessibility_selection_dispatches_at_most_once() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        use talos_core::computer::{ComputerOutput, WindowRef};

        struct Allow;
        impl ComputerPermissionResolver for Allow {
            fn take_grant(&self, request: &ComputerRequest) -> Option<ComputerGrant> {
                Some(ComputerGrant::new(
                    request.clone(),
                    Instant::now() + std::time::Duration::from_secs(60),
                    CancellationToken::new(),
                ))
            }
        }
        struct Adapter {
            state: Arc<DesktopDispatch>,
            capability: Result<bool, ComputerFailure>,
            revoke_on_probe: Option<CancellationToken>,
            revoke_before_poll: Option<CancellationToken>,
            probes: AtomicUsize,
            calls: AtomicUsize,
        }
        impl Adapter {
            fn new(
                state: Arc<DesktopDispatch>,
                capability: Result<bool, ComputerFailure>,
            ) -> Arc<Self> {
                Arc::new(Self {
                    state,
                    capability,
                    revoke_on_probe: None,
                    revoke_before_poll: None,
                    probes: AtomicUsize::new(0),
                    calls: AtomicUsize::new(0),
                })
            }
            fn counts(&self) -> (usize, usize) {
                (
                    self.probes.load(Ordering::SeqCst),
                    self.calls.load(Ordering::SeqCst),
                )
            }
        }
        #[async_trait::async_trait]
        impl ComputerExecutor for Adapter {
            async fn execute(&self, _: ComputerRequest) -> Result<ComputerOutput, ComputerFailure> {
                self.calls.fetch_add(1, Ordering::SeqCst);
                Err(ComputerFailure::Unsupported)
            }
        }
        impl ManagedComputerExecutor for Adapter {
            fn desktop_dispatch(&self) -> &DesktopDispatch {
                &self.state
            }
            fn supports_semantic(&self, _: &ComputerOperation) -> Result<bool, ComputerFailure> {
                self.probes.fetch_add(1, Ordering::SeqCst);
                if let Some(token) = &self.revoke_on_probe {
                    token.cancel();
                }
                self.capability
            }
            fn execute_managed<'a, 'task>(
                &'a self,
                request: ComputerRequest,
                _: CancellationToken,
            ) -> std::pin::Pin<
                Box<dyn Future<Output = Result<ComputerOutput, ComputerFailure>> + Send + 'task>,
            >
            where
                'a: 'task,
                Self: 'task,
            {
                // Revoke exactly between future construction and its first poll.
                if let Some(token) = &self.revoke_before_poll {
                    token.cancel();
                }
                self.execute(request)
            }
        }
        let window: WindowRef = serde_json::from_value(serde_json::json!({"window":"00000000-0000-0000-0000-000000000001","session":"00000000-0000-0000-0000-000000000002"})).expect("window");
        let semantic = ComputerOperation::ObserveSemantic(window.clone());
        for (preferred_available, before_poll) in [(false, false), (true, false), (true, true)] {
            let state = Arc::new(DesktopDispatch::default());
            let revoke = CancellationToken::new();
            let mut preferred = Adapter::new(state.clone(), Ok(preferred_available));
            let adapter = Arc::get_mut(&mut preferred).expect("sole owner");
            if before_poll {
                adapter.revoke_before_poll = Some(revoke.clone());
            } else {
                adapter.revoke_on_probe = Some(revoke.clone());
            }
            let fallback = Adapter::new(state, Ok(true));
            let host = ComputerHost::new(fallback.clone(), Arc::new(Allow))
                .with_accessibility_executor(preferred.clone())
                .expect("shared desktop");
            let bytes =
                serde_json::to_vec(&ComputerRequest::new(semantic.clone()).expect("request"))
                    .expect("serialize");
            let result = host
                .prepare(
                    &bytes,
                    Instant::now() + std::time::Duration::from_secs(60),
                    revoke,
                )
                .expect("prepare")
                .execute()
                .await;
            assert!(matches!(result, Err(ComputerHostError::Revoked)));
            assert_eq!(preferred.counts(), (1, 0));
            assert_eq!(fallback.counts(), (0, 0));
        }
        use ComputerFailure::{Denied, Indeterminate, Revoked, StaleTarget, Unsupported};
        for (op, preferred, fallback, expected_error, preferred_counts, fallback_counts) in [
            (
                semantic.clone(),
                Ok(true),
                true,
                Unsupported,
                (1, 1),
                (0, 0),
            ),
            (
                semantic.clone(),
                Ok(false),
                true,
                Unsupported,
                (1, 0),
                (1, 1),
            ),
            (
                semantic.clone(),
                Ok(false),
                false,
                Unsupported,
                (1, 0),
                (1, 0),
            ),
            (semantic.clone(), Err(Denied), true, Denied, (1, 0), (0, 0)),
            (
                semantic.clone(),
                Err(Revoked),
                true,
                Revoked,
                (1, 0),
                (0, 0),
            ),
            (
                semantic.clone(),
                Err(StaleTarget),
                true,
                StaleTarget,
                (1, 0),
                (0, 0),
            ),
            (
                semantic,
                Err(Indeterminate),
                true,
                Indeterminate,
                (1, 0),
                (0, 0),
            ),
            (
                ComputerOperation::Observe(window),
                Ok(true),
                true,
                Unsupported,
                (0, 0),
                (0, 1),
            ),
        ] {
            let state = Arc::new(DesktopDispatch::default());
            let a11y = Adapter::new(state.clone(), preferred);
            let primary = Adapter::new(state, Ok(fallback));
            let host = ComputerHost::new(primary.clone(), Arc::new(Allow))
                .with_accessibility_executor(a11y.clone())
                .expect("shared desktop");
            let bytes =
                serde_json::to_vec(&ComputerRequest::new(op).expect("request")).expect("serialize");
            let result = host
                .prepare(
                    &bytes,
                    Instant::now() + std::time::Duration::from_secs(60),
                    CancellationToken::new(),
                )
                .expect("prepare")
                .execute()
                .await;
            assert!(
                matches!(result, Err(ComputerHostError::Execution(error)) if error == expected_error)
            );
            assert_eq!(a11y.counts(), preferred_counts);
            assert_eq!(primary.counts(), fallback_counts);
            assert!(matches!(
                host.with_accessibility_executor(Adapter::new(Arc::default(), Ok(true))),
                Err(StaleTarget)
            ));
        }
    }

    #[test]
    fn metadata_budget_counts_encoded_bytes_including_json_quotes() {
        let at_limit = "x".repeat(MAX_DESKTOP_METADATA_BYTES - 2);
        assert_eq!(
            encode_metadata(&at_limit).expect("exact byte limit").len(),
            MAX_DESKTOP_METADATA_BYTES
        );
        assert_eq!(
            encode_metadata(&(at_limit + "x")),
            Err(ProjectionError::TooLarge)
        );
    }

    #[tokio::test]
    async fn denied_preparation_never_delegates() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        struct Deny;
        impl ComputerPermissionResolver for Deny {
            fn take_grant(&self, _: &ComputerRequest) -> Option<ComputerGrant> {
                None
            }
        }
        struct Counting(AtomicUsize, DesktopDispatch);
        #[async_trait::async_trait]
        impl ComputerExecutor for Counting {
            async fn execute(
                &self,
                _: ComputerRequest,
            ) -> Result<talos_core::computer::ComputerOutput, ComputerFailure> {
                self.0.fetch_add(1, Ordering::SeqCst);
                Err(ComputerFailure::Unsupported)
            }
        }
        #[async_trait::async_trait]
        impl ManagedComputerExecutor for Counting {
            fn desktop_dispatch(&self) -> &DesktopDispatch {
                &self.1
            }
            async fn execute_managed(
                &self,
                request: ComputerRequest,
                _: CancellationToken,
            ) -> Result<talos_core::computer::ComputerOutput, ComputerFailure> {
                self.execute(request).await
            }
        }
        let executor = Arc::new(Counting(AtomicUsize::new(0), DesktopDispatch::default()));
        let host = ComputerHost::new(executor.clone(), Arc::new(Deny));
        let bytes = br#"{"version":"talos.computer.executor/v1","operation":{"capabilities":{}}}"#;
        let later = Instant::now() + std::time::Duration::from_secs(60);
        let token = CancellationToken::new();
        let result = host
            .prepare(bytes, later, token.clone())
            .expect("valid request")
            .execute()
            .await;
        assert!(matches!(result, Err(ComputerHostError::Denied)));
        let slot = host.executor.desktop_dispatch().state.lock().await;
        let pending = host
            .prepare(bytes, later, token.clone())
            .expect("valid request");
        token.cancel();
        assert!(matches!(
            pending.execute().await,
            Err(ComputerHostError::Revoked)
        ));
        let expired = host
            .prepare(bytes, Instant::now(), CancellationToken::new())
            .expect("valid request");
        assert!(matches!(
            expired.execute().await,
            Err(ComputerHostError::Expired)
        ));
        struct GrantPolicy(CancellationToken);
        impl ComputerPermissionResolver for GrantPolicy {
            fn take_grant(&self, request: &ComputerRequest) -> Option<ComputerGrant> {
                Some(ComputerGrant::new(
                    request.clone(),
                    Instant::now() + std::time::Duration::from_secs(60),
                    self.0.clone(),
                ))
            }
        }
        let revoke = CancellationToken::new();
        let shared_host =
            ComputerHost::new(executor.clone(), Arc::new(GrantPolicy(revoke.clone())));
        let tool = ManagedComputerTool::new(
            Arc::new(shared_host),
            CancellationToken::new(),
            std::time::Duration::from_secs(60),
        );
        let authorized = tool
            .prepare_computer_invocation(bytes)
            .await
            .expect("original bytes")
            .authorize()
            .await
            .expect("grant issued");
        let waiting = authorized.execute_with_attachments();
        tokio::pin!(waiting);
        tokio::select! {
            biased;
            _ = &mut waiting => panic!("must wait for desktop slot"),
            () = std::future::ready(()) => {}
        }
        revoke.cancel();
        let receipt = waiting.await;
        assert!(receipt.output.result.is_error);
        assert!(receipt.output.result.content.contains("revoked"));
        assert!(receipt.images.is_empty());
        drop(slot);
        assert_eq!(executor.0.load(Ordering::SeqCst), 0);
    }

    #[tokio::test(start_paused = true)]
    async fn revocation_after_acceptance_reaches_backend_and_preserves_receipt() {
        struct Once(std::sync::Mutex<Option<ComputerGrant>>);
        impl ComputerPermissionResolver for Once {
            fn take_grant(&self, _: &ComputerRequest) -> Option<ComputerGrant> {
                self.0.lock().expect("test policy").take()
            }
        }
        struct Backend(tokio::sync::Notify, DesktopDispatch);
        #[async_trait::async_trait]
        impl ComputerExecutor for Backend {
            async fn execute(
                &self,
                _: ComputerRequest,
            ) -> Result<talos_core::computer::ComputerOutput, ComputerFailure> {
                panic!("managed dispatch must supply cancellation")
            }
        }
        #[async_trait::async_trait]
        impl ManagedComputerExecutor for Backend {
            fn desktop_dispatch(&self) -> &DesktopDispatch {
                &self.1
            }
            async fn execute_managed(
                &self,
                _: ComputerRequest,
                token: CancellationToken,
            ) -> Result<talos_core::computer::ComputerOutput, ComputerFailure> {
                self.0.notify_one();
                token.cancelled().await;
                Err(ComputerFailure::PartialEffect)
            }
        }
        let backend = Arc::new(Backend(
            tokio::sync::Notify::new(),
            DesktopDispatch::default(),
        ));
        let bytes = br#"{"version":"talos.computer.executor/v1","operation":{"open_session":{}}}"#;
        let token = CancellationToken::new();
        let grant = ComputerGrant::new(
            ComputerRequest::parse(bytes).expect("exact request"),
            Instant::now() + std::time::Duration::from_secs(60),
            token.clone(),
        );
        let host = ComputerHost::new(
            backend.clone(),
            Arc::new(Once(std::sync::Mutex::new(Some(grant)))),
        );
        let tool = ManagedComputerTool::new(
            Arc::new(host),
            CancellationToken::new(),
            std::time::Duration::from_secs(60),
        );
        let authorized = tool
            .prepare_computer_invocation(bytes)
            .await
            .expect("prepare")
            .authorize()
            .await
            .expect("consume grant");
        assert!(
            tool.prepare_computer_invocation(bytes)
                .await
                .expect("repeat preparation")
                .authorize()
                .await
                .is_err()
        );
        let (receipt, ()) = tokio::join!(authorized.execute_with_attachments(), async {
            backend.0.notified().await;
            token.cancel();
        });
        assert!(receipt.output.result.is_error);
        assert!(receipt.output.result.content.contains("PartialEffect"));
    }

    #[tokio::test(start_paused = true)]
    async fn lost_cleanup_receipt_blocks_following_dispatches() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        use tokio::sync::mpsc;

        struct Allow;
        impl ComputerPermissionResolver for Allow {
            fn take_grant(&self, request: &ComputerRequest) -> Option<ComputerGrant> {
                Some(ComputerGrant::new(
                    request.clone(),
                    Instant::now() + std::time::Duration::from_secs(60),
                    CancellationToken::new(),
                ))
            }
        }
        struct Unresponsive {
            dispatch: DesktopDispatch,
            accepted: mpsc::UnboundedSender<CancellationToken>,
            calls: AtomicUsize,
        }
        #[async_trait::async_trait]
        impl ComputerExecutor for Unresponsive {
            async fn execute(
                &self,
                _: ComputerRequest,
            ) -> Result<talos_core::computer::ComputerOutput, ComputerFailure> {
                panic!("expected managed execution")
            }
        }
        #[async_trait::async_trait]
        impl ManagedComputerExecutor for Unresponsive {
            fn desktop_dispatch(&self) -> &DesktopDispatch {
                &self.dispatch
            }
            async fn execute_managed(
                &self,
                _: ComputerRequest,
                token: CancellationToken,
            ) -> Result<talos_core::computer::ComputerOutput, ComputerFailure> {
                self.calls.fetch_add(1, Ordering::SeqCst);
                self.accepted.send(token).expect("acceptance observer");
                std::future::pending().await
            }
        }

        let bytes = br#"{"version":"talos.computer.executor/v1","operation":{"open_session":{}}}"#;
        for abort_caller in [false, true] {
            let (accepted, mut receiver) = mpsc::unbounded_channel();
            let executor = Arc::new(Unresponsive {
                dispatch: DesktopDispatch::default(),
                accepted,
                calls: AtomicUsize::new(0),
            });
            let host = Arc::new(ComputerHost::new(executor.clone(), Arc::new(Allow)));
            let token = CancellationToken::new();
            let deadline = Instant::now() + std::time::Duration::from_secs(30);
            let running = tokio::spawn({
                let host = host.clone();
                let token = token.clone();
                async move {
                    host.prepare(bytes, deadline, token)
                        .expect("valid request")
                        .execute()
                        .await
                }
            });
            let delivered_token = receiver.recv().await.expect("executor accepted request");
            if abort_caller {
                running.abort();
                assert!(running.await.expect_err("aborted caller").is_cancelled());
            } else {
                token.cancel();
                assert!(matches!(
                    running.await.expect("caller finished"),
                    Err(ComputerHostError::Execution(ComputerFailure::Indeterminate))
                ));
            }
            assert!(delivered_token.is_cancelled());
            let second_host = ComputerHost::new(executor.clone(), Arc::new(Allow));
            let next = second_host
                .prepare(bytes, deadline, CancellationToken::new())
                .expect("valid next request")
                .execute()
                .await;
            assert!(matches!(
                next,
                Err(ComputerHostError::Execution(ComputerFailure::Indeterminate))
            ));
            assert_eq!(executor.calls.load(Ordering::SeqCst), 1);
        }
    }

    #[tokio::test]
    async fn semantic_observation_with_capture_denied_never_dispatches_pixel_input() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        use talos_core::computer::{ComputerOutput, ElementRef, WindowRef};

        struct SemanticOnly;
        impl ComputerPermissionResolver for SemanticOnly {
            fn take_grant(&self, request: &ComputerRequest) -> Option<ComputerGrant> {
                if matches!(
                    request.clone().into_operation(),
                    ComputerOperation::Observe(_)
                ) {
                    return None;
                }
                Some(ComputerGrant::new(
                    request.clone(),
                    Instant::now() + std::time::Duration::from_secs(30),
                    CancellationToken::new(),
                ))
            }
        }
        struct Backend {
            state: DesktopDispatch,
            calls: AtomicUsize,
        }
        #[async_trait::async_trait]
        impl ComputerExecutor for Backend {
            async fn execute(
                &self,
                request: ComputerRequest,
            ) -> Result<ComputerOutput, ComputerFailure> {
                let count = self.calls.fetch_add(1, Ordering::SeqCst);
                let result = match request.into_operation() {
                    ComputerOperation::ObserveSemantic(window) => {
                        let elements = if count == 0 {
                            vec![]
                        } else {
                            vec![window.window]
                        };
                        let observation = ObservationRef {
                            observation: if count == 0 {
                                window.session
                            } else {
                                window.window
                            },
                            window,
                        };
                        ComputerSuccess::SemanticObserved {
                            observation,
                            elements,
                        }
                    }
                    ComputerOperation::SetValue { target, value } => {
                        assert_eq!(target.element, target.observation.window.window);
                        assert_eq!(value, "replacement");
                        ComputerSuccess::Completed {}
                    }
                    _ => panic!("unexpected capture or input dispatch"),
                };
                Ok(ComputerOutput {
                    result,
                    image: None,
                })
            }
        }
        #[async_trait::async_trait]
        impl ManagedComputerExecutor for Backend {
            fn desktop_dispatch(&self) -> &DesktopDispatch {
                &self.state
            }
            async fn execute_managed(
                &self,
                request: ComputerRequest,
                _: CancellationToken,
            ) -> Result<ComputerOutput, ComputerFailure> {
                self.execute(request).await
            }
        }
        async fn run(
            host: &ComputerHost,
            op: ComputerOperation,
        ) -> Result<PreparedExecutionOutput, ComputerHostError> {
            let bytes =
                serde_json::to_vec(&ComputerRequest::new(op).expect("request")).expect("serialize");
            host.prepare(
                &bytes,
                Instant::now() + std::time::Duration::from_secs(30),
                CancellationToken::new(),
            )?
            .execute_with_attachments()
            .await
        }
        let backend = Arc::new(Backend {
            state: DesktopDispatch::default(),
            calls: AtomicUsize::new(0),
        });
        let host = ComputerHost::new(backend.clone(), Arc::new(SemanticOnly));
        let window: WindowRef = serde_json::from_value(serde_json::json!({"window":"00000000-0000-0000-0000-000000000001","session":"00000000-0000-0000-0000-000000000002"})).expect("window");
        assert!(matches!(
            run(&host, ComputerOperation::Observe(window.clone())).await,
            Err(ComputerHostError::Denied)
        ));
        for count in 0..2 {
            let output = run(&host, ComputerOperation::ObserveSemantic(window.clone()))
                .await
                .expect("semantic snapshot");
            assert!(output.images.is_empty());
            let ComputerSuccess::SemanticObserved {
                observation,
                elements,
            } = serde_json::from_str(&output.output.result.content).expect("metadata")
            else {
                panic!("semantic result")
            };
            assert_eq!(elements.len(), count);
            if let Some(element) = elements.first() {
                run(
                    &host,
                    ComputerOperation::SetValue {
                        target: ElementRef {
                            observation: observation.clone(),
                            element: *element,
                        },
                        value: "replacement".into(),
                    },
                )
                .await
                .expect("semantic write");
            }
            let target = InputTarget::Pixel {
                observation,
                x: 0,
                y: 0,
            };
            assert!(matches!(
                run(&host, ComputerOperation::Click { target }).await,
                Err(ComputerHostError::Execution(ComputerFailure::StaleTarget))
            ));
        }
        assert_eq!(backend.calls.load(Ordering::SeqCst), 3);
    }

    #[tokio::test]
    async fn only_separately_authorized_observations_transfer_live_pixels() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        struct AllowCapture {
            allowed_checks: AtomicUsize,
        }
        impl ComputerPermissionResolver for AllowCapture {
            fn take_grant(&self, request: &ComputerRequest) -> Option<ComputerGrant> {
                Some(ComputerGrant::new(
                    request.clone(),
                    Instant::now() + std::time::Duration::from_secs(60),
                    CancellationToken::new(),
                ))
            }
            fn allows_image_disclosure(&self, _: &ComputerRequest) -> bool {
                self.allowed_checks
                    .try_update(Ordering::SeqCst, Ordering::SeqCst, |n| n.checked_sub(1))
                    .is_ok()
            }
        }
        struct Consent(CancellationToken);
        #[async_trait::async_trait]
        impl talos_core::provider::ImageDisclosure for Consent {
            fn live(&self) -> bool {
                !self.0.is_cancelled()
            }
            async fn withdrawn(&self) {
                self.0.cancelled().await;
            }
        }
        struct Camera {
            consent: Option<Arc<Consent>>,
            dispatch: DesktopDispatch,
            width: u32,
            height: u32,
            png: Vec<u8>,
            expiry: std::time::Instant,
        }
        #[async_trait::async_trait]
        impl ComputerExecutor for Camera {
            async fn execute(
                &self,
                request: ComputerRequest,
            ) -> Result<talos_core::computer::ComputerOutput, ComputerFailure> {
                let window = match request.into_operation() {
                    ComputerOperation::Observe(window) => window,
                    ComputerOperation::Click {
                        target: InputTarget::Pixel { .. },
                    } => {
                        return Ok(talos_core::computer::ComputerOutput {
                            result: ComputerSuccess::Completed {},
                            image: None,
                        });
                    }
                    _ => return Err(ComputerFailure::Unsupported),
                };
                let observation = talos_core::computer::ObservationRef {
                    observation: window.window,
                    window,
                };
                Ok(talos_core::computer::ComputerOutput {
                    result: ComputerSuccess::Observed {
                        observation,
                        width: self.width,
                        height: self.height,
                        elements: Vec::new(),
                    },
                    image: EphemeralImage::png(self.png.clone(), self.expiry).map(|image| {
                        match &self.consent {
                            Some(consent) => image.restrict(consent.clone()),
                            None => image,
                        }
                    }),
                })
            }
        }
        #[async_trait::async_trait]
        impl ManagedComputerExecutor for Camera {
            fn desktop_dispatch(&self) -> &DesktopDispatch {
                &self.dispatch
            }
            async fn execute_managed(
                &self,
                request: ComputerRequest,
                _: CancellationToken,
            ) -> Result<talos_core::computer::ComputerOutput, ComputerFailure> {
                self.execute(request).await
            }
        }
        for scale in [1, 2] {
            let (width, height) = (160 * scale, 100 * scale);
            let mut png = std::io::Cursor::new(Vec::new());
            image::DynamicImage::new_rgb8(width, height)
                .write_to(&mut png, image::ImageFormat::Png)
                .expect("encode PNG");
            let png = png.into_inner();
            let expiry = std::time::Instant::now() + std::time::Duration::from_secs(30);
            for (allowed_checks, wrong_size, restricted) in [
                (0, false, false),
                (1, false, false),
                (2, false, false),
                (2, false, true),
                (0, true, false),
            ] {
                let disclose = allowed_checks == 2;
                let consent = Arc::new(Consent(CancellationToken::new()));
                let host = ComputerHost::new(
                    Arc::new(Camera {
                        consent: restricted.then(|| consent.clone()),
                        dispatch: DesktopDispatch::default(),
                        png: png.clone(),
                        width: width + u32::from(wrong_size),
                        height,
                        expiry,
                    }),
                    Arc::new(AllowCapture {
                        allowed_checks: AtomicUsize::new(allowed_checks),
                    }),
                );
                let payload = br#"{"version":"talos.computer.executor/v1","operation":{"observe":{"window":"00000000-0000-0000-0000-000000000001","session":"00000000-0000-0000-0000-000000000002"}}}"#;
                let host = Arc::new(host);
                let tool = ManagedComputerTool::new(
                    host.clone(),
                    CancellationToken::new(),
                    std::time::Duration::from_secs(30),
                );
                let tool: &dyn AgentTool = &tool;
                assert!(
                    tool.execute(serde_json::from_slice(payload).expect("parsed input"))
                        .await
                        .is_error
                );
                let mut output = tool
                    .prepare_computer_invocation(payload)
                    .await
                    .expect("original observation")
                    .authorize()
                    .await
                    .expect("exact approval")
                    .execute_with_attachments()
                    .await;
                if wrong_size {
                    assert!(output.output.result.is_error);
                    assert!(output.images.is_empty());
                    let window: talos_core::computer::WindowRef = serde_json::from_value(serde_json::json!({"window":"00000000-0000-0000-0000-000000000001","session":"00000000-0000-0000-0000-000000000002"})).expect("target");
                    let observation = ObservationRef {
                        observation: window.window,
                        window,
                    };
                    let request = ComputerRequest::new(ComputerOperation::Click {
                        target: InputTarget::Pixel {
                            observation,
                            x: 0,
                            y: 0,
                        },
                    })
                    .expect("request");
                    let bytes = serde_json::to_vec(&request).expect("encode");
                    let click = host
                        .prepare(
                            &bytes,
                            Instant::now() + std::time::Duration::from_secs(30),
                            CancellationToken::new(),
                        )
                        .expect("prepare")
                        .execute()
                        .await;
                    assert!(matches!(
                        click,
                        Err(ComputerHostError::Execution(ComputerFailure::StaleTarget))
                    ));
                    continue;
                }
                assert!(!output.output.result.is_error);
                let projection = tool.project_result(&output.output.result);
                assert_eq!(
                    projection.persistence_content,
                    "desktop invocation finished"
                );
                assert_eq!(projection.display_content, "desktop invocation finished");
                assert_eq!(output.images.len(), usize::from(disclose));
                if disclose {
                    let image = output.images.pop().expect("single attachment");
                    assert_eq!(image.disclosure().is_some(), restricted);
                    consent.0.cancel();
                    assert_eq!(
                        image.into_live_png(),
                        (!restricted).then(|| (png.clone(), expiry))
                    );
                }
                let metadata: serde_json::Value =
                    serde_json::from_str(&output.output.result.content).expect("metadata JSON");
                assert_eq!(
                    metadata["observed"].as_object().expect("observation").len(),
                    4
                );
                assert!(output.output.next_provider_parts.is_empty());
                assert_eq!(metadata["observed"]["width"], width);
                assert_eq!(metadata["observed"]["height"], height);
                let observation: ObservationRef =
                    serde_json::from_value(metadata["observed"]["observation"].clone())
                        .expect("snapshot identity");
                for (x, y, valid) in [
                    (width - 1, height - 1, true),
                    (width, 0, false),
                    (0, height, false),
                ] {
                    let request = ComputerRequest::new(ComputerOperation::Click {
                        target: InputTarget::Pixel {
                            observation: observation.clone(),
                            x,
                            y,
                        },
                    })
                    .expect("click");
                    let bytes = serde_json::to_vec(&request).expect("serialize");
                    let result = host
                        .prepare(
                            &bytes,
                            Instant::now() + std::time::Duration::from_secs(30),
                            CancellationToken::new(),
                        )
                        .expect("prepare click")
                        .execute()
                        .await;
                    if valid {
                        result.expect("inside source pixels");
                    } else {
                        assert!(matches!(
                            result,
                            Err(ComputerHostError::Execution(ComputerFailure::StaleTarget))
                        ));
                    }
                }
            }
        }
    }

    #[tokio::test]
    async fn oversized_inventory_never_reaches_managed_tool_projections() {
        struct Inventory(DesktopDispatch);
        #[async_trait::async_trait]
        impl ComputerExecutor for Inventory {
            async fn execute(
                &self,
                request: ComputerRequest,
            ) -> Result<talos_core::computer::ComputerOutput, ComputerFailure> {
                let ComputerOperation::ListWindows { session } = request.into_operation() else {
                    return Err(ComputerFailure::Unsupported);
                };
                let entry = talos_core::computer::WindowRef {
                    session,
                    window: session,
                };
                Ok(talos_core::computer::ComputerOutput {
                    result: ComputerSuccess::Windows(vec![entry; MAX_DESKTOP_ITEMS]),
                    image: None,
                })
            }
        }
        #[async_trait::async_trait]
        impl ManagedComputerExecutor for Inventory {
            fn desktop_dispatch(&self) -> &DesktopDispatch {
                &self.0
            }
            async fn execute_managed(
                &self,
                request: ComputerRequest,
                _: CancellationToken,
            ) -> Result<talos_core::computer::ComputerOutput, ComputerFailure> {
                self.execute(request).await
            }
        }
        struct Allow;
        impl ComputerPermissionResolver for Allow {
            fn take_grant(&self, request: &ComputerRequest) -> Option<ComputerGrant> {
                Some(ComputerGrant::new(
                    request.clone(),
                    Instant::now() + std::time::Duration::from_secs(30),
                    CancellationToken::new(),
                ))
            }
        }
        let host = ComputerHost::new(
            Arc::new(Inventory(DesktopDispatch::default())),
            Arc::new(Allow),
        );
        let tool = ManagedComputerTool::new(
            Arc::new(host),
            CancellationToken::new(),
            std::time::Duration::from_secs(30),
        );
        let session = "00000000-0000-0000-0000-000000000013";
        let value = serde_json::json!({"version":"talos.computer.executor/v1","operation":{"list_windows":{"session":session}}});
        let raw = serde_json::to_vec(&value).expect("test request");
        let output = tool
            .prepare_computer_invocation(&raw)
            .await
            .expect("prepare")
            .authorize()
            .await
            .expect("grant")
            .execute_with_attachments()
            .await;
        assert!(output.output.result.is_error);
        assert_eq!(
            output.output.result.content,
            "desktop result exceeds host byte limit"
        );
        assert!(output.images.is_empty());
        assert!(output.output.next_provider_parts.is_empty());
        assert_eq!(tool.project_input(&value), serde_json::json!({}));
        let views = tool.project_result(&output.output.result);
        for view in [
            views.model_content,
            views.display_content,
            views.persistence_content,
        ] {
            assert!(!view.contains(session));
        }
    }

    #[test]
    fn rejects_receipts_from_another_operation_or_session() {
        let target: talos_core::computer::WindowRef = serde_json::from_value(serde_json::json!({
            "session":"00000000-0000-0000-0000-000000000001",
            "window":"00000000-0000-0000-0000-000000000002"
        }))
        .expect("valid target");
        let wrong_window = talos_core::computer::WindowRef {
            session: target.session,
            window: target.session,
        };
        let wrong_semantic = ComputerSuccess::SemanticObserved {
            observation: ObservationRef {
                window: wrong_window.clone(),
                observation: target.window,
            },
            elements: vec![],
        };
        assert_eq!(
            validate_receipt(
                &ComputerOperation::ObserveSemantic(target.clone()),
                &wrong_semantic
            ),
            Err(ProjectionError::Invalid)
        );
        let matching_semantic = ComputerSuccess::SemanticObserved {
            observation: ObservationRef {
                window: target.clone(),
                observation: target.window,
            },
            elements: vec![],
        };
        assert_eq!(
            validate_receipt(
                &ComputerOperation::Observe(target.clone()),
                &matching_semantic
            ),
            Err(ProjectionError::Invalid)
        );
        let wrong_observation = ComputerSuccess::Observed {
            observation: talos_core::computer::ObservationRef {
                window: wrong_window,
                observation: target.window,
            },
            width: 1,
            height: 1,
            elements: vec![],
        };
        assert_eq!(
            validate_receipt(
                &ComputerOperation::Observe(target.clone()),
                &wrong_observation
            ),
            Err(ProjectionError::Invalid)
        );
        let operation = ComputerOperation::ListWindows {
            session: target.window,
        };
        assert_eq!(
            validate_receipt(&operation, &ComputerSuccess::Windows(vec![target.clone()])),
            Err(ProjectionError::Invalid)
        );
        assert_eq!(
            validate_receipt(
                &ComputerOperation::FocusWindow(target),
                &ComputerSuccess::Applications(vec![])
            ),
            Err(ProjectionError::Invalid)
        );
    }

    #[test]
    fn checks_inventory_count_and_actual_encoded_size_separately() {
        let id = "00000000-0000-0000-0000-000000000001";
        for (variant, count, expected) in [
            ("applications", MAX_DESKTOP_ITEMS, Ok(())),
            (
                "applications",
                MAX_DESKTOP_ITEMS + 1,
                Err(ProjectionError::TooManyItems),
            ),
            ("windows", MAX_DESKTOP_ITEMS, Err(ProjectionError::TooLarge)),
        ] {
            let item = if variant == "windows" {
                serde_json::json!({"session":id,"window":id})
            } else {
                serde_json::json!(id)
            };
            let result = serde_json::from_value(serde_json::json!({variant: vec![item; count]}))
                .expect("valid domain metadata");
            assert_eq!(project_metadata(&result).map(|_| ()), expected);
        }
    }
}
