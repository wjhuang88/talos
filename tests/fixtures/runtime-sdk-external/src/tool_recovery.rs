//! Downstream, content-free event consumption using only the SDK facade.
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

use async_trait::async_trait;
use talos_runtime::{
    AgentEvent, LanguageModel, Message, ProviderInvocationEvent as Invocation,
    ProviderInvocationStream, ProviderProgress, ProviderResult, Receiver, RuntimeBuilder,
    SessionEvent, StopReason, ToolCall, ToolCallDiagnostic, ToolDefinition, ToolDispatchState,
    ToolJsonCategory, ToolJsonError, ToolProtocol, ToolRecoveryAction, ToolStreamFailure,
    ToolStreamFinish, TurnCompletionStatus, TurnEventPayload,
};

struct Adapter(AtomicUsize);

#[async_trait]
impl LanguageModel for Adapter {
    async fn stream(&self, _: &[Message]) -> ProviderResult<Receiver<AgentEvent>> {
        panic!("unexpected legacy fallback")
    }

    async fn stream_with_invocation_integrity(
        &self,
        messages: &[Message],
        tools: &[ToolDefinition],
        protocol: ToolProtocol,
        _: tokio::sync::mpsc::UnboundedSender<ProviderProgress>,
        _: &[String],
    ) -> ProviderResult<ProviderInvocationStream> {
        assert_eq!(protocol, ToolProtocol::Native);
        let name = "fixture_greeting";
        let (body, stop_reason) = match self.0.fetch_add(1, Ordering::SeqCst) {
            0 => (
                Invocation::InvalidToolArguments {
                    id: "private-call".into(),
                    name: name.into(),
                    diagnostic: ToolCallDiagnostic {
                        failure: ToolStreamFailure::InvalidJson,
                        finish_reason: Some(ToolStreamFinish::ToolCalls),
                        index: Some(2),
                        argument_bytes: 1,
                        argument_fragments: 1,
                        parse_error: Some(ToolJsonError {
                            category: ToolJsonCategory::Eof,
                            line: 1,
                            column: 1,
                        }),
                        dispatch: ToolDispatchState::NotDispatched,
                        recovery_attempts: 0,
                        action: ToolRecoveryAction::Stop,
                    },
                },
                StopReason::ToolUse,
            ),
            1 => {
                assert_eq!(tools.len(), 1);
                assert_eq!(tools[0].name, name);
                let text = serde_json::to_string(messages).expect("messages");
                assert!(text.contains("invalid_json") && !text.contains("private-call"));
                (
                    Invocation::Legacy(AgentEvent::ToolCall {
                        call: ToolCall {
                            id: "corrected".into(),
                            name: name.into(),
                            input: serde_json::json!({}),
                        },
                        provenance: Default::default(),
                        summary_fields: vec![],
                    }),
                    StopReason::ToolUse,
                )
            }
            2 => {
                assert!(messages.iter().any(|m| matches!(m, Message::Tool{result} if result.tool_use_id=="corrected" && !result.is_error)));
                assert!(
                    !serde_json::to_string(messages)
                        .expect("messages")
                        .contains("invalid_json")
                );
                (
                    Invocation::Legacy(AgentEvent::TextDelta {
                        delta: "finished".into(),
                    }),
                    StopReason::EndTurn,
                )
            }
            _ => panic!("unbounded correction"),
        };
        let (tx, rx) = tokio::sync::mpsc::channel(3);
        for item in [
            Invocation::Legacy(AgentEvent::TurnStart),
            body,
            Invocation::Legacy(AgentEvent::TurnEnd {
                stop_reason,
                usage: Default::default(),
            }),
        ] {
            assert!(!format!("{item:?}").contains("private-call"));
            tx.try_send(item).expect("bounded fixture");
        }
        Ok(ProviderInvocationStream::original(rx))
    }
}

pub(super) async fn verify() -> anyhow::Result<()> {
    let tool = Arc::new(super::ReadOnlyGreeting::default());
    let mut runtime = RuntimeBuilder::new()
        .workspace_root(".")
        .provider(Arc::new(Adapter(AtomicUsize::new(0))))
        .tool(tool.clone())
        .sandbox(super::create_sandbox())
        .approval_handler(Arc::new(super::DenyApproval))
        .permission_rule(super::PermissionRule::new_nature(
            super::ToolNature::Read,
            None,
            None,
            super::PermissionDecision::Allow,
        ))
        .build()?;
    runtime.submit("run the fixture greeting").await?;
    let mut diagnostics = 0;
    loop {
        let event = runtime
            .next_event()
            .await
            .ok_or_else(|| anyhow::anyhow!("ended before completion"))?;
        if let SessionEvent::TurnEvent { payload, .. } = event {
            match payload {
                TurnEventPayload::Progress {
                    event: AgentEvent::ToolCallDiagnostic { diagnostic },
                } => {
                    assert_eq!(diagnostic.action, ToolRecoveryAction::RequestCorrection);
                    assert_eq!(diagnostic.recovery_attempts, 1);
                    assert_eq!(diagnostic.index, Some(2));
                    let bytes = serde_json::to_vec(&diagnostic)?;
                    assert_eq!(
                        serde_json::from_slice::<ToolCallDiagnostic>(&bytes)?,
                        diagnostic
                    );
                    diagnostics += 1;
                }
                TurnEventPayload::Completed { status } => {
                    assert!(
                        matches!(status, TurnCompletionStatus::Success { .. }),
                        "{status:?}"
                    );
                    break;
                }
                _ => {}
            }
        }
    }
    assert_eq!(diagnostics, 1);
    assert_eq!(tool.calls.load(Ordering::SeqCst), 1);
    runtime.shutdown().await?;
    Ok(())
}
