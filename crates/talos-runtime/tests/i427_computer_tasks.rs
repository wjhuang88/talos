//! Exercise task authority across the public SDK and the live Session actor.
//! The mock waits in review without opening a desktop or approving anything.

use async_trait::async_trait;
use std::{sync::Arc, time::Duration};
use talos_runtime::{
    AgentEvent, AgentTool, AuthorizedToolInvocation, ComputerTask, LanguageModel, Message,
    PreparedInvocationError, PreparedToolInvocation, ProviderInvocationEvent,
    ProviderInvocationStream, ProviderProgress, ProviderResult, Receiver, RuntimeBuilder,
    StopReason, StructuredSubmission, SubmissionReceiptDisposition, ToolDefinition, ToolProtocol,
    ToolResult, Usage,
};
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

const ACCESS: &[u8] = br#"{"application":"Editor","intent":"inspect"}"#;

struct RequestAccess;

#[async_trait]
impl LanguageModel for RequestAccess {
    async fn stream(&self, _: &[Message]) -> ProviderResult<Receiver<AgentEvent>> {
        panic!("original arguments required")
    }

    async fn stream_with_invocation_integrity(
        &self,
        messages: &[Message],
        _: &[ToolDefinition],
        _: ToolProtocol,
        _: mpsc::UnboundedSender<ProviderProgress>,
        protected: &[String],
    ) -> ProviderResult<ProviderInvocationStream> {
        assert!(protected.iter().any(|name| name == "computer"));
        let Some(Message::User { content }) = messages.last() else {
            panic!("expected initial instruction or injected correction");
        };
        let (tx, rx) = mpsc::channel(2);
        tx.try_send(ProviderInvocationEvent::ComputerToolCall {
            id: content.clone(),
            name: "computer".into(),
            arguments: ACCESS.into(),
        })
        .expect("request");
        tx.try_send(ProviderInvocationEvent::Legacy(AgentEvent::TurnEnd {
            stop_reason: StopReason::ToolUse,
            usage: Usage::default(),
        }))
        .expect("end");
        Ok(ProviderInvocationStream::original(rx))
    }
}

struct WaitingHost(mpsc::Sender<(Uuid, CancellationToken)>);

#[async_trait]
impl AgentTool for WaitingHost {
    fn name(&self) -> &str {
        "computer"
    }
    fn description(&self) -> &str {
        "private review"
    }
    fn parameters(&self) -> serde_json::Value {
        serde_json::json!({"type":"object"})
    }
    fn requires_original_invocation(&self) -> bool {
        true
    }
    fn begin_computer_task(&self, session: Uuid) -> Option<Arc<dyn ComputerTask>> {
        Some(Arc::new(Review {
            host: self.0.clone(),
            session,
            stop: CancellationToken::new(),
        }))
    }
    async fn execute(&self, _: serde_json::Value) -> ToolResult {
        panic!("no ordinary execution")
    }
}

#[derive(Clone)]
struct Review {
    host: mpsc::Sender<(Uuid, CancellationToken)>,
    session: Uuid,
    stop: CancellationToken,
}

impl ComputerTask for Review {
    fn prepare(
        self: Arc<Self>,
        original: &[u8],
    ) -> Result<Box<dyn PreparedToolInvocation>, PreparedInvocationError> {
        assert_eq!(original, ACCESS);
        assert!(!self.revoked());
        Ok(Box::new(self.as_ref().clone()))
    }
    fn revoke(&self) {
        self.stop.cancel()
    }
    fn revoked(&self) -> bool {
        self.stop.is_cancelled()
    }
}

#[async_trait]
impl PreparedToolInvocation for Review {
    async fn authorize(
        self: Box<Self>,
    ) -> Result<Box<dyn AuthorizedToolInvocation>, PreparedInvocationError> {
        self.host
            .try_send((self.session, self.stop.clone()))
            .expect("one review");
        self.stop.cancelled().await;
        Err(PreparedInvocationError::Denied)
    }
}

#[tokio::test]
async fn accepted_steering_interrupt_and_shutdown_withdraw_outstanding_reviews() {
    tokio::time::timeout(Duration::from_secs(15), async {
        let (tx, mut reviews) = mpsc::channel(1);
        let host = Arc::new(WaitingHost(tx));
        let build = || {
            RuntimeBuilder::new()
                .provider(Arc::new(RequestAccess))
                .tool(host.clone())
                .build()
                .expect("runtime")
        };
        let runtime = build();
        runtime.submit("first").await.expect("submit");
        let (session, first) = reviews.recv().await.expect("first");
        assert!(!first.is_cancelled());
        let correction = StructuredSubmission::user_turn(
            runtime.session_generation(),
            "corrected".into(),
            vec![],
        );
        let receipt = runtime
            .submit_structured_tracked(correction)
            .await
            .expect("steer");
        assert_eq!(
            receipt.disposition,
            SubmissionReceiptDisposition::AcceptedPending
        );
        assert!(first.is_cancelled());
        let (same, next) = reviews.recv().await.expect("second");
        assert_eq!(same, session);
        assert!(!next.is_cancelled());
        runtime.interrupt().await.expect("interrupt");
        assert!(next.is_cancelled());
        runtime.shutdown().await.expect("shutdown");

        let runtime = build();
        runtime.submit("another").await.expect("submit");
        let (other, last) = reviews.recv().await.expect("new session");
        assert_ne!(session, other);
        assert!(!last.is_cancelled());
        runtime.shutdown().await.expect("shutdown");
        assert!(last.is_cancelled());
        assert!(reviews.try_recv().is_err());
    })
    .await
    .expect("bounded lifecycle");
}
