//! Exercise cancellation of an already-dispatched computer call through the SDK.

use async_trait::async_trait;
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
use std::time::Duration;
use talos_core::computer::{ComputerExecutor, ComputerFailure, ComputerOutput, ComputerRequest};
use talos_runtime::{
    AgentEvent, LanguageModel, Message, ProviderInvocationEvent, ProviderInvocationStream,
    ProviderProgress, ProviderResult, Receiver, RuntimeBuilder, StopReason, ToolDefinition,
    ToolProtocol, Usage,
};
use talos_tools::computer_host::{
    ComputerGrant, ComputerHost, ComputerHostError, ComputerPermissionResolver, DesktopDispatch,
    ManagedComputerExecutor, ManagedComputerTool,
};
use tokio::sync::{mpsc, oneshot};
use tokio_util::sync::CancellationToken;

struct Desktop {
    dispatch: DesktopDispatch,
    started: std::sync::Mutex<Option<oneshot::Sender<CancellationToken>>>,
    calls: AtomicUsize,
}

#[async_trait]
impl ComputerExecutor for Desktop {
    async fn execute(&self, _: ComputerRequest) -> Result<ComputerOutput, ComputerFailure> {
        panic!("managed dispatch required")
    }
}

#[async_trait]
impl ManagedComputerExecutor for Desktop {
    fn desktop_dispatch(&self) -> &DesktopDispatch {
        &self.dispatch
    }
    async fn execute_managed(
        &self,
        _: ComputerRequest,
        cancel: CancellationToken,
    ) -> Result<ComputerOutput, ComputerFailure> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.started
            .lock()
            .expect("sender")
            .take()
            .expect("single dispatch")
            .send(cancel.clone())
            .expect("listener");
        cancel.cancelled().await;
        Err(ComputerFailure::CancelledBeforeEffect)
    }
}

impl ComputerPermissionResolver for Desktop {
    fn take_grant(&self, request: &ComputerRequest) -> Option<ComputerGrant> {
        Some(ComputerGrant::new(
            request.clone(),
            tokio::time::Instant::now() + Duration::from_secs(60),
            CancellationToken::new(),
        ))
    }
}

struct CallComputer;
#[async_trait]
impl LanguageModel for CallComputer {
    async fn stream(&self, _: &[Message]) -> ProviderResult<Receiver<AgentEvent>> {
        panic!("integrity-aware stream required")
    }
    async fn stream_with_invocation_integrity(
        &self,
        _: &[Message],
        _: &[ToolDefinition],
        _: ToolProtocol,
        _: mpsc::UnboundedSender<ProviderProgress>,
        protected: &[String],
    ) -> ProviderResult<ProviderInvocationStream> {
        assert!(protected.iter().any(|name| name == "computer"));
        let (tx, rx) = mpsc::channel(2);
        tx.send(ProviderInvocationEvent::ComputerToolCall {
            id: "c1".into(),
            name: "computer".into(),
            arguments:
                br#"{"version":"talos.computer.executor/v1","operation":{"capabilities":{}}}"#
                    .as_slice()
                    .into(),
        })
        .await
        .expect("invocation");
        tx.send(ProviderInvocationEvent::Legacy(AgentEvent::TurnEnd {
            stop_reason: StopReason::ToolUse,
            usage: Usage::default(),
        }))
        .await
        .expect("end");
        Ok(ProviderInvocationStream::original(rx))
    }
}

#[tokio::test]
async fn runtime_interrupt_cancels_dispatched_computer_operation() {
    let (started, receipt) = oneshot::channel();
    let desktop = Arc::new(Desktop {
        dispatch: Default::default(),
        started: std::sync::Mutex::new(Some(started)),
        calls: AtomicUsize::new(0),
    });
    let host = Arc::new(ComputerHost::new(desktop.clone(), desktop.clone()));
    let runtime = RuntimeBuilder::new()
        .provider(Arc::new(CallComputer))
        .tool(Arc::new(ManagedComputerTool::new(
            host.clone(),
            CancellationToken::new(),
            Duration::from_secs(60),
        )))
        .build()
        .expect("runtime");
    runtime.submit("query capabilities").await.expect("submit");
    let delivered = tokio::time::timeout(Duration::from_secs(10), receipt)
        .await
        .expect("dispatch")
        .expect("delivered token");
    runtime.interrupt().await.expect("interrupt");
    tokio::time::timeout(Duration::from_secs(10), delivered.cancelled())
        .await
        .expect("executor cancellation");
    runtime.shutdown().await.expect("shutdown");
    // The interrupted caller dropped the execution before collecting a cleanup receipt.
    // A fresh grant on the same desktop must still respect its quarantine.
    let next = host
        .prepare(
            br#"{"version":"talos.computer.executor/v1","operation":{"capabilities":{}}}"#,
            tokio::time::Instant::now() + Duration::from_secs(60),
            CancellationToken::new(),
        )
        .expect("next preparation")
        .execute()
        .await;
    assert!(matches!(
        next,
        Err(ComputerHostError::Execution(ComputerFailure::Indeterminate))
    ));
    assert_eq!(desktop.calls.load(Ordering::SeqCst), 1);
}
