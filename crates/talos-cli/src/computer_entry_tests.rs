use async_trait::async_trait;
use std::sync::Arc;
use std::time::Duration;
use talos_core::computer::{ComputerExecutor, ComputerFailure, ComputerOutput, ComputerRequest};
use talos_runtime::{
    AgentEvent, LanguageModel, Message, ProviderInvocationStream, ProviderProgress, ProviderResult,
    Receiver, StopReason, ToolDefinition, ToolProtocol, Usage,
};
use talos_tools::computer_host::{
    ComputerGrant, ComputerHost, ComputerPermissionResolver, DesktopDispatch,
    ManagedComputerExecutor, ManagedComputerTool,
};
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

struct IdleDesktop(DesktopDispatch);

#[async_trait]
impl ComputerExecutor for IdleDesktop {
    async fn execute(&self, _: ComputerRequest) -> Result<ComputerOutput, ComputerFailure> {
        panic!("registration must not probe the desktop")
    }
}

#[async_trait]
impl ManagedComputerExecutor for IdleDesktop {
    fn desktop_dispatch(&self) -> &DesktopDispatch {
        &self.0
    }
    async fn execute_managed(
        &self,
        _: ComputerRequest,
        _: CancellationToken,
    ) -> Result<ComputerOutput, ComputerFailure> {
        panic!("a text-only turn must not dispatch")
    }
}

impl ComputerPermissionResolver for IdleDesktop {
    fn take_grant(&self, _: &ComputerRequest) -> Option<ComputerGrant> {
        panic!("registration must not ask for a desktop grant")
    }
}

pub(crate) struct InspectDefinitions {
    pub(crate) registered: bool,
}

#[async_trait]
impl LanguageModel for InspectDefinitions {
    async fn stream(&self, _: &[Message]) -> ProviderResult<Receiver<AgentEvent>> {
        panic!("expected integrity-aware provider entry")
    }
    async fn stream_with_invocation_integrity(
        &self,
        _: &[Message],
        tools: &[ToolDefinition],
        _: ToolProtocol,
        _: mpsc::UnboundedSender<ProviderProgress>,
        protected: &[String],
    ) -> ProviderResult<ProviderInvocationStream> {
        assert_eq!(
            tools.iter().any(|tool| tool.name == "computer"),
            self.registered
        );
        assert_eq!(
            protected.iter().any(|name| name == "computer"),
            self.registered
        );
        let (tx, rx) = mpsc::channel(2);
        tx.send(AgentEvent::TextDelta {
            delta: "done".into(),
        })
        .await
        .expect("stream");
        tx.send(AgentEvent::TurnEnd {
            stop_reason: StopReason::EndTurn,
            usage: Usage::default(),
        })
        .await
        .expect("turn end");
        Ok(ProviderInvocationStream::legacy(rx))
    }
}

pub(crate) fn managed_tool() -> Arc<ManagedComputerTool> {
    let desktop = Arc::new(IdleDesktop(DesktopDispatch::default()));
    let host = ComputerHost::new(desktop.clone(), desktop);
    Arc::new(ManagedComputerTool::new(
        Arc::new(host),
        CancellationToken::new(),
        Duration::from_secs(30),
    ))
}
