//! Manual checkpoint preparation shares ordinary request construction and admission.

use talos_core::message::Message;
use talos_core::session::{CompactFailureReason, CompactOutcome};
use talos_plugin::{HookContext, TurnId};

use crate::Agent;
use crate::compaction::{HistorySource, RequestPressure};
use crate::configuration::describe_presented_tools;
use crate::transient_text::PrivateTokens;

pub(crate) enum ManualCheckpointResult {
    Outcome(CompactOutcome),
    Candidate {
        projection: Box<crate::checkpoint_projection::CheckpointProjection>,
        before: u32,
        after: u32,
        deadline: tokio::time::Instant,
    },
}

impl Agent {
    #[cfg(test)]
    pub(crate) async fn compact_session_history(
        &self,
        history: Vec<Message>,
        generation: u64,
        limit: u32,
        recovered: Option<&HistorySource>,
    ) -> ManualCheckpointResult {
        self.compact_session_history_measured(history, generation, limit, recovered, None)
            .await
    }

    pub(crate) async fn compact_session_history_measured(
        &self,
        history: Vec<Message>,
        generation: u64,
        limit: u32,
        recovered: Option<&HistorySource>,
        measurement: Option<&std::sync::Mutex<Option<u32>>>,
    ) -> ManualCheckpointResult {
        let deadline = tokio::time::Instant::now() + crate::checkpoint_request::CHECKPOINT_TIMEOUT;
        let mut measured_before = None;
        // Dropping this entire future cancels preparation as well as provider I/O.
        tokio::time::timeout_at(deadline, async {
            let source = HistorySource::bind_recovered_until(
                generation,
                history.len() as u64,
                &history,
                recovered,
                deadline,
            )
            .await
            .ok_or(())?;
            let context = HookContext::new(TurnId::new(), self.workspace_root.clone());
            let (_, definitions, _) = describe_presented_tools(
                &self.tools,
                &self.tool_presentation_policy,
                self.image_input_supported,
            );
            let protocol = self
                .resolve_tool_protocol_for_definitions(self.tool_protocol, &definitions)
                .await;
            let (messages, _, _) = self
                .build_provider_messages_with_protocol(
                    Vec::new(),
                    history,
                    &context,
                    protocol,
                    &definitions,
                )
                .await
                .map_err(|_| ())?;
            let mut plan = self
                .observe_provider_request_plan(
                    &context,
                    &messages,
                    &definitions,
                    &mut Vec::new(),
                    &PrivateTokens::default(),
                    None,
                    Some(&source),
                )
                .await
                .map_err(|_| ())?;
            measured_before = Some(plan.estimated_tokens);
            if let Some(measurement) = measurement
                && let Ok(mut value) = measurement.lock()
            {
                *value = measured_before;
            }
            Ok::<_, ()>(
                self.prepare_manual_checkpoint(
                    &mut plan,
                    limit,
                    &PrivateTokens::default(),
                    &source,
                    deadline,
                )
                .await,
            )
        })
        .await
        .ok()
        .and_then(Result::ok)
        .unwrap_or({
            ManualCheckpointResult::Outcome(match measured_before {
                Some(before) => CompactOutcome::FailedWithEstimate {
                    before,
                    reason: CompactFailureReason::Timeout,
                },
                None => CompactOutcome::Failed,
            })
        })
    }
    /// Prepare against the exact request at a safe boundary. This does not rebuild
    /// prompts, replace raw history, or publish the candidate into shared state.
    pub(crate) async fn prepare_manual_checkpoint(
        &self,
        plan: &mut crate::request_plan::ProviderRequestPlan,
        limit: u32,
        private: &PrivateTokens,
        source: &HistorySource,
        deadline: tokio::time::Instant,
    ) -> ManualCheckpointResult {
        let effective = self
            .verified_checkpoint_view(plan, source, limit, private)
            .await;
        let before = effective
            .as_ref()
            .map_or(plan.estimated_tokens, |(view, _)| view.estimated_tokens);
        if tokio::time::Instant::now() >= deadline {
            return ManualCheckpointResult::Outcome(CompactOutcome::FailedWithEstimate {
                before,
                reason: CompactFailureReason::Timeout,
            });
        }
        if RequestPressure::assess(before, limit) == RequestPressure::Normal {
            return ManualCheckpointResult::Outcome(CompactOutcome::NotEligible { before });
        }
        let deadline = source
            .deadline()
            .map_or(deadline, |bound| bound.min(deadline));
        let previous = effective
            .as_ref()
            .map_or(&[][..], |(_, covered)| covered.as_slice());
        let (coverage, mut attempt) = match self
            .prepare_checkpoint_attempt(plan, Some(source), limit, previous, deadline)
            .await
        {
            Ok(attempt) => attempt,
            Err(crate::checkpoint_coverage::Skip::NoEligibleRange) => {
                return ManualCheckpointResult::Outcome(CompactOutcome::NotEligible { before });
            }
            Err(_) => {
                return ManualCheckpointResult::Outcome(CompactOutcome::FailedWithEstimate {
                    before,
                    reason: if tokio::time::Instant::now() >= deadline {
                        CompactFailureReason::Timeout
                    } else {
                        CompactFailureReason::Preparation
                    },
                });
            }
        };
        let mut projection = None;
        let result = tokio::time::timeout_at(
            deadline,
            self.checkpoint_request_bound_deferred(
                plan,
                limit,
                private,
                Some(source),
                deadline,
                Some(&mut projection),
                coverage,
                None,
            ),
        )
        .await;
        match (result, projection) {
            (Ok(Ok(())), Some(_)) if plan.estimated_tokens >= before => {
                ManualCheckpointResult::Outcome(CompactOutcome::NotEligible { before })
            }
            (Ok(Ok(())), Some(projection)) => {
                attempt.succeed();
                ManualCheckpointResult::Candidate {
                    projection: Box::new(projection),
                    before,
                    after: plan.estimated_tokens,
                    deadline,
                }
            }
            (result, _) => {
                let reason = match result {
                    _ if tokio::time::Instant::now() >= deadline => CompactFailureReason::Timeout,
                    Err(_) => CompactFailureReason::Timeout,
                    Ok(Err(crate::compaction::CompactionError::ProviderError(_))) => {
                        CompactFailureReason::Provider
                    }
                    _ => CompactFailureReason::Preparation,
                };
                ManualCheckpointResult::Outcome(CompactOutcome::FailedWithEstimate {
                    before,
                    reason,
                })
            }
        }
    }
}
