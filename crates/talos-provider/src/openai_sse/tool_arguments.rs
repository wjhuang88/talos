//! Chat Completions owns the index and finish evidence. Other adapters
//! sharing InvocationSender must not authorize a correction by error text.

use super::{
    InvocationSender, PendingToolCall, PendingToolCalls, finalized_tool_call_id, protected_call,
};
use talos_core::{
    message::{
        AgentEvent, ToolCall, ToolCallDiagnostic, ToolDispatchState, ToolJsonCategory,
        ToolJsonError, ToolRecoveryAction, ToolStreamFailure, ToolStreamFinish,
    },
    provider::ProviderInvocationEvent,
    tool::ToolProtocol,
};

fn parse_error(error: serde_json::Error) -> ToolJsonError {
    use serde_json::error::Category;
    let category = match error.classify() {
        Category::Eof => ToolJsonCategory::Eof,
        Category::Syntax => ToolJsonCategory::Syntax,
        Category::Data => ToolJsonCategory::Data,
        Category::Io => ToolJsonCategory::Io,
    };
    ToolJsonError {
        category,
        line: error.line(),
        column: error.column(),
    }
}

impl PendingToolCall {
    fn diagnostic(
        &self,
        index: Option<usize>,
        failure: ToolStreamFailure,
        finish_reason: Option<ToolStreamFinish>,
        parse_error: Option<ToolJsonError>,
    ) -> ToolCallDiagnostic {
        ToolCallDiagnostic {
            index,
            failure,
            finish_reason,
            argument_bytes: self.arguments.len(),
            argument_fragments: self.fragments,
            parse_error,
            dispatch: ToolDispatchState::NotDispatched,
            recovery_attempts: 0,
            action: ToolRecoveryAction::Stop,
        }
    }
}

impl PendingToolCalls {
    /// Termination failures never turn partial bytes into tool invocations.
    pub(super) async fn report(
        &self,
        tx: &InvocationSender,
        failure: ToolStreamFailure,
        finish: Option<ToolStreamFinish>,
    ) {
        for (&index, call) in &self.calls {
            let diagnostic = call.diagnostic(Some(index), failure, finish, None);
            if tx
                .send(AgentEvent::ToolCallDiagnostic { diagnostic })
                .await
                .is_err()
            {
                break;
            }
        }
    }

    /// Stage the entire batch before publishing any complete call. Only the
    /// invocation stream has private routing and a consumer that can enforce
    /// correction scope. The public flat stream still terminates on bad JSON.
    pub(super) async fn emit(
        self,
        tx: &InvocationSender,
        protocol: ToolProtocol,
        finish: Option<ToolStreamFinish>,
    ) -> Result<bool, ()> {
        if finish == Some(ToolStreamFinish::Length) && !self.calls.is_empty() {
            self.report(tx, ToolStreamFailure::Length, finish).await;
            tx.send(AgentEvent::Error {
                message: "tool arguments truncated by provider output limit (finish_reason=length)"
                    .into(),
            })
            .await?;
            return Err(());
        }
        let can_correct = protocol == ToolProtocol::Native
            && matches!(tx, InvocationSender::Original { .. })
            && matches!(finish, Some(ToolStreamFinish::ToolCalls) | None);
        let mut batch = Vec::with_capacity(self.calls.len());
        for (index, call) in self.calls {
            if call.name.is_empty() {
                if can_correct {
                    let diagnostic =
                        call.diagnostic(Some(index), ToolStreamFailure::Unknown, finish, None);
                    tx.send(AgentEvent::ToolCallDiagnostic { diagnostic })
                        .await?;
                    tx.send(AgentEvent::Error {
                        message: "missing streamed tool name".into(),
                    })
                    .await?;
                    return Err(());
                }
                continue;
            }
            let id = finalized_tool_call_id(&call.id, index);
            let error = if tx.is_browser(&call.name) {
                // Preserve duplicate keys and the original byte budget. Only
                // distinguish malformed JSON from a protected admission error
                // after the trusted parser has refused the original bytes.
                match protected_call(id.clone(), call.name.clone(), &call.arguments) {
                    Ok(event) => {
                        batch.push(event);
                        continue;
                    }
                    Err(message) => {
                        let syntax = (call.arguments.len()
                            <= talos_core::computer::MAX_REQUEST_BYTES)
                            .then(|| {
                                serde_json::from_str::<serde_json::Value>(&call.arguments).err()
                            })
                            .flatten();
                        let Some(error) = syntax else {
                            tx.send(AgentEvent::Error {
                                message: message.into(),
                            })
                            .await?;
                            return Err(());
                        };
                        error
                    }
                }
            } else {
                match serde_json::from_str(&call.arguments) {
                    Ok(input) => {
                        batch.push(ProviderInvocationEvent::Legacy(AgentEvent::ToolCall {
                            call: ToolCall {
                                id,
                                name: call.name,
                                input,
                            },
                            provenance: Default::default(),
                            summary_fields: Vec::new(),
                        }));
                        continue;
                    }
                    Err(error) => error,
                }
            };
            let diagnostic = call.diagnostic(
                Some(index),
                ToolStreamFailure::InvalidJson,
                finish,
                Some(parse_error(error)),
            );
            if !can_correct {
                tx.send(AgentEvent::ToolCallDiagnostic { diagnostic })
                    .await?;
                tx.send(AgentEvent::Error {
                    message: "invalid tool arguments JSON".into(),
                })
                .await?;
                return Err(());
            }
            batch.push(ProviderInvocationEvent::InvalidToolArguments {
                id,
                name: call.name,
                diagnostic,
            });
        }
        let emitted = !batch.is_empty();
        for event in batch {
            tx.send_invocation(event).await?;
        }
        Ok(emitted)
    }
}
