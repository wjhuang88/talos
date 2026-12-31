//! A correction is a fresh, narrowly scoped request inside one turn.
//! No partial arguments or provider-selected routing strings go into history.

use talos_core::{
    message::{
        AgentEvent, ContentPart, Message, StopReason, ToolCall, ToolCallDiagnostic,
        ToolDispatchState, ToolRecoveryAction as Action, ToolStreamFailure, ToolStreamFinish,
    },
    tool::ToolProtocol,
};
use tokio::sync::mpsc::UnboundedSender;

use crate::{
    AgentError, AgentResult, PendingToolCall,
    repetition::Key,
    request_plan::{ContextOrigin, ProviderRequestPlan},
};

type Events<'a> = Option<&'a UnboundedSender<AgentEvent>>;

// Apply to both UI and direct batch execution, including joined read futures.
tokio::task_local! {
    pub(super) static BOUND_BATCH: std::cell::Cell<bool>;
}

pub(super) struct Rejection {
    pub id: String,
    pub name: String,
    pub diagnostic: ToolCallDiagnostic,
}

// Keep the temporary correction small independently of context admission.
const MAX_CORRECTIONS_PER_REQUEST: usize = 16;

pub(super) struct Recovery<'a> {
    pending: Vec<Rejection>,
    pub attempts: u8,
    accepted: bool,
    ledger: &'a crate::execution_ledger::ExecutionLedger,
    turn: talos_plugin::TurnId,
}

fn emit(rejected: &[Rejection], action: Action, attempts: u8, events: Events<'_>) {
    if let Some(tx) = events {
        for call in rejected {
            let diagnostic = ToolCallDiagnostic {
                action,
                recovery_attempts: attempts,
                ..call.diagnostic
            };
            let _ = tx.send(AgentEvent::ToolCallDiagnostic { diagnostic });
        }
    }
}

impl<'a> Recovery<'a> {
    pub fn new(
        ledger: &'a crate::execution_ledger::ExecutionLedger,
        turn: talos_plugin::TurnId,
    ) -> Self {
        Self {
            pending: vec![],
            attempts: 0,
            accepted: false,
            ledger,
            turn,
        }
    }

    pub fn pending(&self) -> bool {
        !self.accepted && !self.pending.is_empty()
    }

    fn stop(&self, events: Events<'_>, action: Action, message: &'static str) -> AgentError {
        emit(&self.pending, action, self.attempts, events);
        AgentError::UnexpectedEvent(message.into())
    }

    /// Check the complete response, including valid siblings, before any
    /// assistant message, approval or execution can be committed.
    pub fn review(
        &mut self,
        plan: &ProviderRequestPlan,
        finish: Option<&StopReason>,
        calls: &[PendingToolCall],
        rejected: Vec<Rejection>,
        events: Events<'_>,
    ) -> AgentResult<()> {
        if !rejected.is_empty() {
            if self.attempts != 0 {
                emit(&rejected, Action::Exhausted, self.attempts, events);
                return Err(AgentError::UnexpectedEvent(
                    "invalid tool arguments JSON after one correction. Check completed tool results before continuing.".into()));
            }
            self.pending = rejected;
            let mut ids = std::collections::HashSet::new();
            let mut indices = std::collections::HashSet::new();
            if plan.tool_protocol != ToolProtocol::Native
                || !matches!(finish, Some(StopReason::ToolUse))
                || self.pending.len() > MAX_CORRECTIONS_PER_REQUEST
                || self.pending.iter().any(|r| {
                    let d = r.diagnostic;
                    d.failure != ToolStreamFailure::InvalidJson
                        || d.dispatch != ToolDispatchState::NotDispatched
                        || d.parse_error.is_none()
                        || !matches!(d.finish_reason, Some(ToolStreamFinish::ToolCalls) | None)
                        || d.index.is_none_or(|i| !indices.insert(i))
                        || r.id.trim().is_empty()
                        || !ids.insert(&r.id)
                        || self.ledger.overlaps(self.turn, &r.id, None, false)
                        || !plan.tool_definitions.iter().any(|tool| tool.name == r.name)
                })
                || calls.iter().any(|c| {
                    c.call.id.trim().is_empty()
                        || !ids.insert(&c.call.id)
                        || !plan.tool_definitions.iter().any(|t| t.name == c.call.name)
                })
            {
                return Err(self.stop(events, Action::Stop,
                    "cannot identify undispatched tools safely. Check the tool inventory and call identities."));
            }
        } else if self.pending() {
            let mut ids = std::collections::HashSet::new();
            if !matches!(finish, Some(StopReason::ToolUse))
                || calls.len() != self.pending.len()
                || calls
                    .iter()
                    .zip(&self.pending)
                    .any(|(candidate, expected)| {
                        candidate.call.name != expected.name
                            || candidate.call.id.trim().is_empty()
                            || !ids.insert(&candidate.call.id)
                            || self.pending.iter().any(|r| r.id == candidate.call.id)
                    })
            {
                return Err(self.rejected(events));
            }
        }
        BOUND_BATCH.with(|bound| bound.set(self.pending()));
        Ok(())
    }

    pub fn rejected(&self, events: Events<'_>) -> AgentError {
        self.stop(events, Action::RejectedCorrection,
            "tool correction changed scope or repeated work. Check completed results before continuing.")
    }

    /// Do this before sealing so the text and exact definitions are budgeted.
    pub fn constrain(&self, plan: &mut ProviderRequestPlan, events: Events<'_>) -> AgentResult<()> {
        if plan.tool_protocol != ToolProtocol::Native
            || self
                .pending
                .iter()
                .any(|r| !plan.tool_definitions.iter().any(|tool| tool.name == r.name))
        {
            return Err(self.rejected(events));
        }
        plan.tool_definitions
            .retain(|tool| self.pending.iter().any(|r| r.name == tool.name));
        let mut failed = Vec::new();
        for r in &self.pending {
            // Use only the registered definition, never an arbitrary stream name.
            let Some(tool) = plan.tool_definitions.iter().find(|t| t.name == r.name) else {
                return Err(self.rejected(events));
            };
            failed.push(
                serde_json::json!({"tool":tool.name,"index":r.diagnostic.index,
                "parse_error":r.diagnostic.parse_error}),
            );
        }
        let report =
            serde_json::json!({"error":"invalid_json","dispatch":"not_dispatched","failed":failed});
        let text = format!(
            "Tool argument error. Regenerate only the failed calls in this order with complete JSON and fresh IDs. Do not repeat earlier operations. {report}"
        );
        plan.origins.push(ContextOrigin::HostContinuation);
        plan.messages.push(Message::Multimodal {
            parts: vec![ContentPart::Text { text }],
        });
        Ok(())
    }

    pub fn request(&mut self, events: Events<'_>) -> AgentResult<()> {
        if self.attempts != 0 {
            return Err(self.stop(
                events,
                Action::Exhausted,
                "correction budget exhausted. Verify tool outcomes before continuing.",
            ));
        }
        self.attempts = 1;
        emit(
            &self.pending,
            Action::RequestCorrection,
            self.attempts,
            events,
        );
        Ok(())
    }

    pub fn verify(&self, events: Events<'_>) -> AgentError {
        if self.attempts == 0 {
            emit(&self.pending, Action::Stop, 0, events);
        }
        // The uncertain effect is a different call, possibly from an earlier
        // response. Never attribute the rejected index or JSON error to it.
        if let Some(tx) = events {
            let diagnostic = ToolCallDiagnostic {
                failure: ToolStreamFailure::Unknown,
                finish_reason: None,
                index: None,
                argument_bytes: 0,
                argument_fragments: 0,
                parse_error: None,
                dispatch: ToolDispatchState::Unknown,
                recovery_attempts: self.attempts,
                action: Action::VerifyOutcome,
            };
            let _ = tx.send(AgentEvent::ToolCallDiagnostic { diagnostic });
        }
        AgentError::UnexpectedEvent(
            "an earlier tool may have taken effect. Verify its outcome before continuing.".into(),
        )
    }

    pub fn check_batch(
        &self,
        calls: &[ToolCall],
        keys: &[Option<Key>],
        events: Events<'_>,
    ) -> AgentResult<()> {
        if !self.pending() && !self.accepted {
            return Ok(());
        }
        for (i, (call, key)) in calls.iter().zip(keys).enumerate() {
            if (!self.accepted && (key.is_none() || keys[..i].contains(key)))
                || self
                    .ledger
                    .overlaps(self.turn, &call.id, key.as_ref(), self.accepted)
            {
                return Err(self.rejected(events));
            }
        }
        Ok(())
    }

    pub fn accepted(&mut self) {
        self.ledger.protect_prefix(self.turn);
        self.accepted = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lost_image_authority_cannot_start_another_correction() {
        let ledger = crate::execution_ledger::ExecutionLedger::default();
        let mut recovery = Recovery::new(&ledger, talos_plugin::TurnId::new());
        recovery.request(None).expect("first request");
        assert!(recovery.request(None).is_err());
        assert_eq!(recovery.attempts, 1);
    }
}
