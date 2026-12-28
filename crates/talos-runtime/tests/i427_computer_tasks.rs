//! Exercise task authority across the public SDK and the live Session actor.
//! The mock waits in review without opening a desktop or approving anything.

use async_trait::async_trait;
use std::{
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};
use talos_runtime::{
    AgentEvent, AgentTool, AuthorizedToolInvocation, ComputerTask, LanguageModel, Message,
    PreparedInvocationError, PreparedToolInvocation, ProviderInvocationEvent,
    ProviderInvocationStream, ProviderProgress, ProviderResult, Receiver, RuntimeBuilder,
    RuntimeError, ShutdownActiveTurnOutcome, ShutdownActorOutcome, ShutdownOptions, StopReason,
    StructuredSubmission, SubmissionReceiptDisposition, ToolCall, ToolDefinition, ToolProtocol,
    ToolResult, TurnCompletionStatus, Usage, collect_until_turn_completed,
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

#[derive(Clone, Copy)]
enum Revoke {
    Cancel,
    PanicBeforeCancel,
    PanicAfterCancel,
}

struct WaitingHost(mpsc::Sender<(Uuid, CancellationToken)>, Revoke);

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
            revoke: self.1,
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
    revoke: Revoke,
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
        assert!(
            !matches!(self.revoke, Revoke::PanicBeforeCancel),
            "fixture revoke failed"
        );
        self.stop.cancel();
        assert!(
            !matches!(self.revoke, Revoke::PanicAfterCancel),
            "fixture revoke failed"
        );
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
        // In this case only dropping the waiting future can signal the test.
        let _dropped = matches!(self.revoke, Revoke::PanicBeforeCancel)
            .then(|| self.stop.clone().drop_guard());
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
        let host = Arc::new(WaitingHost(tx, Revoke::Cancel));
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

#[tokio::test]
async fn panicking_revoke_cannot_strand_shutdown_or_its_joiners() {
    tokio::time::timeout(Duration::from_secs(8), async {
        let (tx, mut reviews) = mpsc::channel(1);
        let runtime = RuntimeBuilder::new()
            .provider(Arc::new(RequestAccess))
            .tool(Arc::new(WaitingHost(tx, Revoke::PanicAfterCancel)))
            .build()
            .expect("runtime");
        runtime.submit("first").await.expect("submission");
        let (_, review) = reviews.recv().await.expect("in review");
        let options = ShutdownOptions::interrupt(Duration::from_secs(3)).expect("options");
        let other = runtime.shutdown_controller();
        let (first, second) = tokio::join!(runtime.shutdown_with(options), other.shutdown(options));
        let report = first.expect("first report");
        assert_eq!(report, second.expect("same report"));
        assert!(review.is_cancelled());
        assert_eq!(report.actor(), ShutdownActorOutcome::Joined);
        assert!(!report.deadline_exhausted());
        assert!(!report.is_complete());
        assert!(report.computer_cleanup_failed());
        assert!(!format!("{report:?}").contains("fixture revoke failed"));
        assert!(matches!(
            runtime.shutdown().await,
            Err(RuntimeError::ShutdownIncomplete { report: legacy }) if legacy == report
        ));
    })
    .await
    .expect("bounded shutdown");
}

#[tokio::test]
async fn failed_steering_revoke_drops_a_review_even_before_host_cancellation() {
    tokio::time::timeout(Duration::from_secs(8), async {
        let (tx, mut reviews) = mpsc::channel(1);
        let mut runtime = RuntimeBuilder::new()
            .provider(Arc::new(RequestAccess))
            .tool(Arc::new(WaitingHost(tx, Revoke::PanicBeforeCancel)))
            .build()
            .expect("runtime");
        runtime.submit("first").await.expect("submission");
        let (_, dropped) = reviews.recv().await.expect("in review");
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
        dropped.cancelled().await;
        let status = collect_until_turn_completed(&mut runtime)
            .await
            .expect("completion");
        assert!(
            matches!(status, TurnCompletionStatus::Error { .. }),
            "{status:?}"
        );
        assert!(!format!("{status:?}").contains("fixture revoke failed"));
        runtime.submit("another").await.expect("next submission");
        assert!(matches!(
            collect_until_turn_completed(&mut runtime).await,
            Some(TurnCompletionStatus::Error { .. })
        ));
        let options = ShutdownOptions::interrupt(Duration::from_secs(3)).expect("options");
        let report = runtime.shutdown_with(options).await.expect("report");
        assert!(report.computer_cleanup_failed());
        assert!(!report.is_complete());
        assert!(!report.deadline_exhausted());
        assert!(reviews.try_recv().is_err());
    })
    .await
    .expect("review must not wait for its normal authorization deadline");
}

#[derive(Default)]
struct ReadTool(AtomicUsize);

#[async_trait]
impl AgentTool for ReadTool {
    fn name(&self) -> &str {
        "sum"
    }
    fn description(&self) -> &str {
        "two plus two"
    }
    fn parameters(&self) -> serde_json::Value {
        serde_json::json!({"type":"object"})
    }
    fn is_read_only(&self) -> bool {
        true
    }
    async fn execute(&self, _: serde_json::Value) -> ToolResult {
        self.0.fetch_add(1, Ordering::SeqCst);
        ToolResult::success("4")
    }
}

#[derive(Default)]
struct DelayedRead {
    entered: CancellationToken,
    release: CancellationToken,
}

#[async_trait]
impl LanguageModel for DelayedRead {
    async fn stream(&self, messages: &[Message]) -> ProviderResult<Receiver<AgentEvent>> {
        let (tx, rx) = mpsc::channel(2);
        let reason = if self.entered.is_cancelled() {
            assert!(messages.iter().any(|message| {
                matches!(message, Message::Tool { result } if !result.is_error && result.content == "4")
            }));
            tx.try_send(AgentEvent::TextDelta {
                delta: "four".into(),
            })
            .expect("text");
            StopReason::EndTurn
        } else {
            self.entered.cancel();
            self.release.cancelled().await;
            tx.try_send(AgentEvent::ToolCall {
                call: ToolCall {
                    id: "read".into(),
                    name: "sum".into(),
                    input: serde_json::json!({}),
                },
                provenance: Default::default(),
                summary_fields: vec![],
            })
            .expect("read");
            StopReason::ToolUse
        };
        tx.try_send(AgentEvent::TurnEnd {
            stop_reason: reason,
            usage: Usage::default(),
        })
        .expect("end");
        Ok(rx)
    }
    async fn stream_with_invocation_integrity(
        &self,
        messages: &[Message],
        _: &[ToolDefinition],
        _: ToolProtocol,
        _: mpsc::UnboundedSender<ProviderProgress>,
        _: &[String],
    ) -> ProviderResult<ProviderInvocationStream> {
        Ok(ProviderInvocationStream::legacy(
            self.stream(messages).await?,
        ))
    }
}

async fn read_after_fence(steer: bool, registered: bool) {
    let provider = Arc::new(DelayedRead::default());
    let tool = Arc::new(ReadTool::default());
    let mut builder = RuntimeBuilder::new()
        .provider(provider.clone())
        .tool(tool.clone());
    let (tx, mut reviews) = mpsc::channel(1);
    if registered {
        builder = builder.tool(Arc::new(WaitingHost(tx, Revoke::Cancel)));
    }
    let mut runtime = builder.build().expect("runtime");
    runtime.submit("two plus two").await.expect("submission");
    provider.entered.cancelled().await;
    if steer {
        let update = StructuredSubmission::user_turn(
            runtime.session_generation(),
            "Explain the answer".into(),
            vec![],
        );
        let receipt = runtime
            .submit_structured_tracked(update)
            .await
            .expect("receipt");
        assert_eq!(
            receipt.disposition,
            SubmissionReceiptDisposition::AcceptedPending
        );
        provider.release.cancel();
        let status = collect_until_turn_completed(&mut runtime)
            .await
            .expect("completion");
        assert!(
            matches!(status, TurnCompletionStatus::Success { .. }),
            "{status:?}"
        );
    } else {
        let options =
            ShutdownOptions::finish_current(Duration::from_secs(5), Duration::from_secs(3))
                .expect("options");
        // Poll the shutdown fence before releasing the first provider response.
        let (report, ()) = tokio::join!(
            biased;
            runtime.shutdown_with(options),
            async { provider.release.cancel() }
        );
        let report = report.expect("report");
        assert_eq!(report.active_turn(), ShutdownActiveTurnOutcome::Finished);
        assert!(report.is_complete());
    }
    assert_eq!(tool.0.load(Ordering::SeqCst), 1);
    assert!(reviews.try_recv().is_err());
    runtime.shutdown().await.expect("shutdown");
}

#[tokio::test]
async fn idle_computer_preserves_ordinary_tools_during_steering_and_grace() {
    tokio::time::timeout(Duration::from_secs(15), async {
        for steer in [false, true] {
            for registered in [false, true] {
                read_after_fence(steer, registered).await;
            }
        }
    })
    .await
    .expect("bounded comparison");
}
