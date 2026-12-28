use std::collections::HashSet;

use tokio::sync::mpsc;

use talos_core::message::{AgentEvent, ContentPart, Message};
use talos_core::provider::ToolDefinition;
use talos_core::session::SubmissionItem;
use talos_core::tool::ToolPresentationPolicy;
use talos_plugin::{HookContext, HookEvent, HookOutcome, TurnId, TurnStatus};

use crate::configuration::describe_presented_tools;
use crate::transient_text::PrivateTokens;
use crate::{Agent, AgentError, AgentResult};

#[derive(Clone)]
pub(super) enum ContextOrigin {
    History(String),
    Unresolved,
    Checkpoint,
    BudgetNotice,
    PressureNotice,
    HostContinuation,
    TransformedTool(String),
    ReasoningRemoved(String),
}

/// One owned Provider request that is budgeted and dispatched without rebuild.
#[derive(Clone)]
pub(super) struct ProviderRequestPlan {
    pub(super) messages: Vec<Message>,
    pub(super) tool_definitions: Vec<ToolDefinition>,
    pub(super) estimated_tokens: u32,
    /// Request-only image reserve, including its input safety margin.
    pub(super) ephemeral_image_tokens: u32,
    pub(super) snapshot_id: uuid::Uuid,
    pub(super) origins: Vec<ContextOrigin>,
    pub(super) omitted_origins: Vec<ContextOrigin>,
    /// Input messages covered by the checkpoint used for this request.
    pub(super) checkpoint_covered_messages: usize,
    /// Number of request messages removed by successful budget recovery.
    pub(super) omitted_messages: usize,
    pub(super) omitted_tool_exchanges: u32,
    pub(super) tool_protocol: talos_core::tool::ToolProtocol,
}

impl ProviderRequestPlan {
    pub(super) fn checkpoint_origins(&self, covered: &[usize]) -> Vec<ContextOrigin> {
        let mut origins = Vec::new();
        for index in 0..self.messages.len() {
            if covered.first() == Some(&index) {
                origins.push(ContextOrigin::Checkpoint);
            }
            if covered.binary_search(&index).is_err() {
                origins.push(
                    self.origins
                        .get(index)
                        .cloned()
                        .unwrap_or(ContextOrigin::Unresolved),
                );
            }
        }
        origins
    }
}

// Request bodies and tool schemas can contain private replay or host data.
impl std::fmt::Debug for ProviderRequestPlan {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ProviderRequestPlan")
            .field("snapshot_id", &self.snapshot_id)
            .field(
                "history_entries",
                &self
                    .origins
                    .iter()
                    .filter(|origin| matches!(origin, ContextOrigin::History(id) | ContextOrigin::TransformedTool(id) | ContextOrigin::ReasoningRemoved(id) if !id.is_empty()))
                    .count(),
            )
            .field("message_count", &self.messages.len())
            .field("tool_count", &self.tool_definitions.len())
            .field("estimated_tokens", &self.estimated_tokens)
            .field("ephemeral_image_tokens", &self.ephemeral_image_tokens)
            .field(
                "checkpoint_covered_messages",
                &self.checkpoint_covered_messages,
            )
            .field("omitted_messages", &self.omitted_messages)
            .field("omitted_tool_exchanges", &self.omitted_tool_exchanges)
            .field("tool_protocol", &self.tool_protocol)
            .finish()
    }
}

// Preserve text runs separately. Do not join text across images or turn
// boundaries, or admit a substring assembled from disjoint fragments.
fn notebook_text(inputs: &[Message]) -> Vec<String> {
    let mut text = Vec::new();
    for input in inputs {
        match input {
            Message::User { content } => text.push(content.as_str()),
            Message::Multimodal { parts } => {
                for part in parts {
                    if let ContentPart::Text { text: run } = part {
                        text.push(run.as_str());
                    }
                }
            }
            _ => {}
        }
    }
    if text.len() > 8 || text.iter().map(|s| s.len()).sum::<usize>() > 64 * 1024 {
        return Vec::new();
    }
    text.into_iter().map(str::to_owned).collect()
}

/// Canonical turn state plus the already sealed initial Provider request.
pub(crate) struct PreparedSessionTurn {
    /// Text captured before provider/hook transformations. Never rebuilt from history.
    pub(super) notebook_input: Vec<String>,
    /// Stable across retries of a structured submission. Direct Agent calls
    /// get a fresh execution ID, independent of provider-assigned call IDs.
    pub(super) notebook_submission_id: Option<String>,
    pub(super) private_replays: std::sync::Arc<crate::private_replay::PrivateReplayStore>,
    pub(super) hook_ctx: HookContext,
    pub(super) messages: Vec<Message>,
    pub(super) persist_start: usize,
    pub(super) prompt: crate::TurnPrompt,
    pub(super) active_tool_presentation_policy: ToolPresentationPolicy,
    pub(super) active_tool_definitions: Vec<ToolDefinition>,
    pub(super) computer_control: Option<crate::computer_task::Control>,
    pub(super) computer_eligible: bool,
    pub(super) computer: Option<std::sync::Weak<dyn talos_core::tool::AgentTool>>,
    pub(super) active_presented_tool_names: HashSet<String>,
    pub(super) initial_plan: ProviderRequestPlan,
    pub(super) request_context_limit: Option<u32>,
    pub(super) history_source: Option<crate::compaction::HistorySource>,
    pub(super) checkpoint_observer: Option<crate::checkpoint_progress::CheckpointObserver>,
}

impl Agent {
    pub(super) fn emit_budget_rejection(
        &self,
        error: &AgentError,
        event_tx: Option<&mpsc::UnboundedSender<AgentEvent>>,
    ) {
        if let (AgentError::ContextBudgetExceeded { estimated, limit }, Some(tx)) =
            (error, event_tx)
        {
            let _ = tx.send(AgentEvent::ContextBudget {
                budget: talos_core::message::ContextBudget {
                    estimated_tokens: *estimated,
                    limit: Some(*limit),
                    omitted_tool_exchanges: 0,
                },
            });
        }
    }
    pub(super) fn admit_ephemeral_images(
        &self,
        plan: &mut ProviderRequestPlan,
        images: &[talos_core::provider::EphemeralImage],
        limit: Option<u32>,
    ) -> AgentResult<()> {
        self.reserve_ephemeral_images(plan, images)?;
        self.recover_request_budget(plan, limit)
    }

    /// Reserve metadata before checkpoint policy, without prematurely trimming.
    /// Repeated reservation replaces the prior reserve and never double-counts it.
    pub(super) fn reserve_ephemeral_images(
        &self,
        plan: &mut ProviderRequestPlan,
        images: &[talos_core::provider::EphemeralImage],
    ) -> AgentResult<()> {
        if !images.is_empty() && !self.image_input_supported {
            return Err(AgentError::ToolError(
                "selected model does not support image input".into(),
            ));
        }
        // Match the existing provider-independent durable-image reserve. Only metadata
        // participates in admission; bytes never enter messages, hooks or previews.
        let image_tokens = images.iter().fold(0_u32, |total, image| {
            total.saturating_add(
                u32::try_from(image.byte_count().div_ceil(3))
                    .unwrap_or(u32::MAX)
                    .saturating_add(crate::token::TokenEstimator::estimate_text("image/png"))
                    .saturating_add(1024),
            )
        });
        let margin = u64::from(image_tokens)
            .saturating_mul(u64::from(self.request_budget_spec.input_safety_margin_bps))
            .div_ceil(10_000);
        plan.ephemeral_image_tokens =
            image_tokens.saturating_add(u32::try_from(margin).unwrap_or(u32::MAX));
        plan.estimated_tokens = self
            .estimate_provider_request_tokens(&plan.messages, &plan.tool_definitions)
            .saturating_add(plan.ephemeral_image_tokens);
        Ok(())
    }

    pub(super) fn structured_session_inputs(items: &[SubmissionItem]) -> Vec<Message> {
        items
            .iter()
            .map(|item| {
                if item.attachments.is_empty() {
                    Message::User {
                        content: item.text.clone(),
                    }
                } else {
                    let mut parts = Vec::with_capacity(item.attachments.len() + 1);
                    if !item.text.is_empty() {
                        parts.push(ContentPart::Text {
                            text: item.text.clone(),
                        });
                    }
                    parts.extend(item.attachments.clone());
                    Message::Multimodal { parts }
                }
            })
            .collect()
    }

    /// Builds and validates the exact initial request before Actor Turn start.
    #[cfg(test)]
    pub(crate) async fn prepare_session_turn(
        &self,
        items: &[SubmissionItem],
        history: Vec<Message>,
        request_context_limit: u32,
    ) -> AgentResult<PreparedSessionTurn> {
        let input_messages = Self::structured_session_inputs(items);
        self.prepare_turn_start(input_messages, history, Some(request_context_limit))
            .await
    }

    /// Consumes a previously validated initial plan without rebuilding it.
    pub(crate) async fn run_prepared_session_turn(
        &self,
        prepared: PreparedSessionTurn,
        event_tx: mpsc::UnboundedSender<AgentEvent>,
        snapshot_tx: Option<
            mpsc::UnboundedSender<crate::persistence_snapshot::PersistenceSnapshot>,
        >,
        boundary_tx: Option<mpsc::UnboundedSender<crate::AgentActorRequest>>,
        boundary_ack_tx: Option<mpsc::UnboundedSender<crate::SteeringBoundaryAcknowledgement>>,
    ) -> (AgentResult<String>, Vec<Message>) {
        self.run_prepared_inner(
            prepared,
            Some(event_tx),
            snapshot_tx,
            boundary_tx,
            boundary_ack_tx,
        )
        .await
    }

    pub(super) async fn prepare_turn_start(
        &self,
        input_messages: Vec<Message>,
        history: Vec<Message>,
        request_context_limit: Option<u32>,
    ) -> AgentResult<PreparedSessionTurn> {
        let source = crate::compaction::HistorySource::bind_content_until(
            0,
            history.len() as u64,
            &history,
            tokio::time::Instant::now() + crate::checkpoint_request::CHECKPOINT_TIMEOUT,
        )
        .await;
        self.prepare_turn_start_with_source(
            input_messages,
            history,
            request_context_limit,
            source,
            None,
            Default::default(),
        )
        .await
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) async fn prepare_session_turn_at_revision(
        &self,
        items: &[SubmissionItem],
        history: Vec<Message>,
        request_context_limit: u32,
        generation: u64,
        revision: u64,
        recovered: Option<&crate::compaction::HistorySource>,
        checkpoint_observer: Option<crate::checkpoint_progress::CheckpointObserver>,
        private_replays: std::sync::Arc<crate::private_replay::PrivateReplayStore>,
    ) -> AgentResult<PreparedSessionTurn> {
        let inputs = Self::structured_session_inputs(items);
        self.prepare_session_messages_at_revision(
            inputs,
            history,
            request_context_limit,
            generation,
            revision,
            recovered,
            checkpoint_observer,
            private_replays,
        )
        .await
    }

    /// Prepares Actor-owned inputs without converting runtime context to user text.
    /// Admission and turn ownership remain the caller's responsibility.
    #[allow(clippy::too_many_arguments)]
    pub(crate) async fn prepare_session_messages_at_revision(
        &self,
        inputs: Vec<Message>,
        history: Vec<Message>,
        request_context_limit: u32,
        generation: u64,
        revision: u64,
        recovered: Option<&crate::compaction::HistorySource>,
        checkpoint_observer: Option<crate::checkpoint_progress::CheckpointObserver>,
        private_replays: std::sync::Arc<crate::private_replay::PrivateReplayStore>,
    ) -> AgentResult<PreparedSessionTurn> {
        let source = crate::compaction::HistorySource::bind_recovered_until(
            generation,
            revision,
            &history,
            recovered,
            tokio::time::Instant::now() + crate::checkpoint_request::CHECKPOINT_TIMEOUT,
        )
        .await;
        self.prepare_turn_start_with_source(
            inputs,
            history,
            Some(request_context_limit),
            source,
            checkpoint_observer,
            private_replays,
        )
        .await
    }

    #[allow(clippy::too_many_arguments)]
    async fn prepare_turn_start_with_source(
        &self,
        input_messages: Vec<Message>,
        history: Vec<Message>,
        request_context_limit: Option<u32>,
        history_source: Option<crate::compaction::HistorySource>,
        checkpoint_observer: Option<crate::checkpoint_progress::CheckpointObserver>,
        private_replays: std::sync::Arc<crate::private_replay::PrivateReplayStore>,
    ) -> AgentResult<PreparedSessionTurn> {
        private_replays.prune(&history)?;
        private_replays.for_request(
            &history,
            self.provider_key.as_deref(),
            self.model_id.as_deref(),
        )?;
        let turn_id = TurnId::new();
        let hook_ctx = HookContext::new(turn_id, self.workspace_root.clone());

        // Freeze the weak instance before any provider or hook awaits. An
        // outstanding model request can never transfer to a new selection.
        let computer = self
            .tools
            .get("computer")
            .and_then(|tool| tool.session_computer())
            .or_else(|| self.tools.instance_handle("computer"));
        let computer_eligible =
            computer.is_some() && crate::computer_task::actionable(&input_messages);
        let active_tool_presentation_policy = self.tool_presentation_policy.clone();
        let (_, active_tool_definitions, active_presented_tool_names) = describe_presented_tools(
            &self.tools,
            &active_tool_presentation_policy,
            self.image_input_supported,
        );

        let selected_protocol = self
            .resolve_tool_protocol_for_definitions(self.tool_protocol, &active_tool_definitions)
            .await;
        let notebook_input = if self.tools.is_builtin_instance("memory") {
            notebook_text(&input_messages)
        } else {
            Vec::new()
        };
        let (messages, persist_start, prompt) = match self
            .build_provider_messages_with_protocol(
                input_messages,
                history,
                &hook_ctx,
                selected_protocol,
                &active_tool_definitions,
            )
            .await
        {
            Ok(messages) => messages,
            Err(error) => {
                self.emit_turn_complete(&hook_ctx, TurnStatus::Denied).await;
                return Err(error);
            }
        };

        if let Err(error) = self
            .run_hook(&hook_ctx, HookEvent::TurnStart { turn_id })
            .await
        {
            self.emit_turn_complete(&hook_ctx, TurnStatus::Denied).await;
            return Err(error);
        }

        let mut continuation_parts = Vec::new();
        let initial_plan = match self
            .seal_provider_request_plan(
                &hook_ctx,
                &messages,
                &active_tool_definitions,
                &mut continuation_parts,
                request_context_limit,
                &private_replays.seed_tokens()?,
                Some(&private_replays),
                history_source.as_ref(),
                checkpoint_observer.as_ref(),
            )
            .await
        {
            Ok(plan) => plan,
            Err(error) => {
                self.emit_turn_complete(&hook_ctx, TurnStatus::Denied).await;
                return Err(error);
            }
        };

        Ok(PreparedSessionTurn {
            notebook_input,
            notebook_submission_id: None,
            private_replays,
            hook_ctx,
            messages,
            persist_start,
            prompt,
            active_tool_presentation_policy,
            active_tool_definitions,
            computer,
            computer_control: Some(Default::default()),
            computer_eligible,
            active_presented_tool_names,
            initial_plan,
            request_context_limit,
            history_source,
            checkpoint_observer,
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) async fn observe_provider_request_plan(
        &self,
        hook_ctx: &HookContext,
        messages: &[Message],
        tool_definitions: &[ToolDefinition],
        continuation_parts: &mut Vec<ContentPart>,
        private_tokens: &PrivateTokens,
        private_replays: Option<&crate::private_replay::PrivateReplayStore>,
        history_source: Option<&crate::compaction::HistorySource>,
    ) -> AgentResult<ProviderRequestPlan> {
        let hook_messages =
            self.persistence_projection_with_tokens(messages, private_tokens, private_replays);
        let observed_provider_messages = match self
            .run_hook(
                hook_ctx,
                HookEvent::BeforeProviderCall {
                    messages: &hook_messages,
                },
            )
            .await?
        {
            HookOutcome::Continue(HookEvent::BeforeProviderCall { messages })
            | HookOutcome::Skip(HookEvent::BeforeProviderCall { messages }) => messages,
            _ => messages,
        };
        let provider_messages = if observed_provider_messages == hook_messages.as_slice() {
            messages
        } else {
            // Keep legitimate edits to projected results, but never send a
            // stripped prompt or fall back to data a hook intended to redact.
            let system = |m: &&Message| matches!(m, Message::System { .. });
            if hook_messages
                .iter()
                .filter(system)
                .ne(observed_provider_messages.iter().filter(system))
            {
                return Err(AgentError::HookDenied(
                    "BeforeProviderCall must preserve system messages".into(),
                ));
            }
            observed_provider_messages
        };

        talos_core::provider::TransientReplay::validate_hook_projection(
            messages,
            provider_messages,
        )?;
        if !self.replay_reasoning
            && messages.iter().any(|message| {
                !matches!(
                    talos_core::provider::TransientReplay::marker(message),
                    Ok(None)
                )
            })
        {
            return Err(AgentError::ToolError(
                "private replay cannot be disabled for signed history".into(),
            ));
        }
        let mut owned_messages = if self.replay_reasoning {
            provider_messages.to_vec()
        } else {
            provider_messages
                .iter()
                .map(|message| {
                    if let Message::Assistant {
                        content,
                        tool_calls,
                        reasoning: Some(_),
                    } = message
                    {
                        Message::Assistant {
                            content: content.clone(),
                            tool_calls: tool_calls.clone(),
                            reasoning: None,
                        }
                    } else {
                        message.clone()
                    }
                })
                .collect()
        };

        let mut origins = vec![ContextOrigin::Unresolved; owned_messages.len()];
        if let Some(source) = history_source {
            // A hook may move or rewrite a tool result. Only bind a unique call ID
            // whose original record is verified against this history revision.
            let mut indices = std::collections::HashMap::new();
            for (index, message) in messages.iter().enumerate() {
                if let Message::Tool { result } = message {
                    indices
                        .entry(result.tool_use_id.as_str())
                        .and_modify(|slot| *slot = None)
                        .or_insert(Some(index));
                }
            }
            for (position, (message, origin)) in owned_messages.iter().zip(&mut origins).enumerate()
            {
                let observed = &provider_messages[position];
                if !self.replay_reasoning
                    && matches!(
                        observed,
                        Message::Assistant {
                            reasoning: Some(_),
                            ..
                        }
                    )
                    && let Some(id) =
                        source.resolve(source.generation(), source.revision(), position, observed)
                {
                    *origin = ContextOrigin::ReasoningRemoved(id.to_owned());
                }
                if let Message::Tool { result } = message
                    && let Some(Some(index)) = indices.get(result.tool_use_id.as_str())
                    && let Some(id) = source.resolve(
                        source.generation(),
                        source.revision(),
                        *index,
                        &messages[*index],
                    )
                {
                    *origin = if message == &messages[*index] {
                        ContextOrigin::History(id.to_owned())
                    } else {
                        ContextOrigin::TransformedTool(id.to_owned())
                    };
                }
            }
        }
        if !continuation_parts.is_empty() {
            origins.push(ContextOrigin::HostContinuation);
            owned_messages.push(Message::Multimodal {
                parts: std::mem::take(continuation_parts),
            });
        }

        let tool_definitions = tool_definitions.to_vec();
        let estimated_tokens =
            self.estimate_provider_request_tokens(&owned_messages, &tool_definitions);
        // The plan is the request's single source of protocol truth. Configuration normally
        // resolves `Auto` eagerly; resolve defensively here so a plan can never dispatch an
        // ambiguous protocol if a caller constructed an agent before configuration settled.
        let tool_protocol = self.resolve_tool_protocol(self.tool_protocol);
        let plan = ProviderRequestPlan {
            messages: owned_messages,
            tool_definitions,
            estimated_tokens,
            ephemeral_image_tokens: 0,
            snapshot_id: uuid::Uuid::new_v4(),
            omitted_origins: Vec::new(),
            origins,
            checkpoint_covered_messages: 0,
            omitted_messages: 0,
            omitted_tool_exchanges: 0,
            tool_protocol,
        };
        Ok(plan)
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) async fn seal_provider_request_plan(
        &self,
        hook_ctx: &HookContext,
        messages: &[Message],
        tool_definitions: &[ToolDefinition],
        continuation_parts: &mut Vec<ContentPart>,
        request_context_limit: Option<u32>,
        private_tokens: &PrivateTokens,
        private_replays: Option<&crate::private_replay::PrivateReplayStore>,
        history_source: Option<&crate::compaction::HistorySource>,
        checkpoint_observer: Option<&crate::checkpoint_progress::CheckpointObserver>,
    ) -> AgentResult<ProviderRequestPlan> {
        let plan = self
            .observe_provider_request_plan(
                hook_ctx,
                messages,
                tool_definitions,
                continuation_parts,
                private_tokens,
                private_replays,
                history_source,
            )
            .await?;
        self.seal_observed_request_plan(
            plan,
            request_context_limit,
            private_tokens,
            history_source,
            checkpoint_observer,
        )
        .await
    }

    /// Complete budget/projection admission without invoking the request hook again.
    pub(super) async fn seal_observed_request_plan(
        &self,
        mut plan: ProviderRequestPlan,
        request_context_limit: Option<u32>,
        private_tokens: &PrivateTokens,
        history_source: Option<&crate::compaction::HistorySource>,
        checkpoint_observer: Option<&crate::checkpoint_progress::CheckpointObserver>,
    ) -> AgentResult<ProviderRequestPlan> {
        plan.origins
            .resize(plan.messages.len(), ContextOrigin::Unresolved);
        if let Some(source) = history_source {
            for (index, (message, origin)) in
                plan.messages.iter().zip(&mut plan.origins).enumerate()
            {
                if matches!(origin, ContextOrigin::Unresolved)
                    && let Some(id) =
                        source.resolve(source.generation(), source.revision(), index, message)
                {
                    *origin = ContextOrigin::History(id.to_owned());
                }
            }
        }
        if let Some(limit) = request_context_limit {
            use crate::compaction::RequestPressure;
            let prior = if let Some(source) = history_source {
                self.verified_checkpoint_view(&plan, source, limit, private_tokens)
                    .await
            } else {
                None
            };
            let before = prior
                .as_ref()
                .map_or(plan.estimated_tokens, |(view, _)| view.estimated_tokens);
            let deadline = history_source
                .and_then(crate::compaction::HistorySource::deadline)
                .unwrap_or_else(|| {
                    tokio::time::Instant::now() + crate::checkpoint_request::CHECKPOINT_TIMEOUT
                });
            let attempt = if matches!(
                RequestPressure::assess(before, limit),
                RequestPressure::Critical | RequestPressure::Emergency
            ) {
                let previous = prior
                    .as_ref()
                    .map_or(&[][..], |(_, covered)| covered.as_slice());
                match self
                    .prepare_checkpoint_attempt(&plan, history_source, limit, previous, deadline)
                    .await
                {
                    Ok(attempt) => Some(attempt),
                    Err(reason) => {
                        if let Some(observer) = checkpoint_observer {
                            observer.skipped(reason, before, limit);
                        }
                        None
                    }
                }
            } else {
                None
            };
            // Keep the verified baseline for dispatch if replacement preparation fails.
            let raw = prior.map(|(view, _)| std::mem::replace(&mut plan, view));
            if let Some((coverage, mut attempt)) = attempt {
                let progress = crate::checkpoint_progress::CheckpointProgress::start(
                    checkpoint_observer,
                    before,
                );
                let mut candidate = raw.unwrap_or_else(|| plan.clone());
                let mut projection = None;
                let prepared = self
                    .checkpoint_request_bound_deferred(
                        &mut candidate,
                        limit,
                        private_tokens,
                        history_source,
                        deadline,
                        Some(&mut projection),
                        coverage,
                        None,
                    )
                    .await;
                if prepared.is_ok()
                    && candidate.estimated_tokens < before
                    && let Some(projection) = projection
                {
                    let install = || self.install_checkpoint_projection(projection, deadline);
                    let committed = if let Some(control) =
                        checkpoint_observer.and_then(|observer| observer.admission.as_ref())
                    {
                        control.commit_checkpoint(install)
                    } else {
                        Some(install())
                    };
                    match committed {
                        Some(Ok(())) => {
                            attempt.succeed();
                            plan = candidate;
                            progress.finish(Ok(plan.estimated_tokens));
                        }
                        Some(Err(_)) => progress.finish(Err(
                            talos_core::session::AutomaticCompactFailure::CommitRejected,
                        )),
                        None => progress.cancel(),
                    }
                } else {
                    if let Err(error) = &prepared {
                        tracing::warn!(
                            stage = "automatic_checkpoint_preparation",
                            reason = crate::checkpoint_progress::failure_diagnostic(error),
                            "automatic checkpoint rejected; canonical history retained"
                        );
                    }
                    let reason = prepared
                        .as_ref()
                        .err()
                        .map(crate::checkpoint_progress::failure_reason)
                        .unwrap_or(talos_core::session::AutomaticCompactFailure::Preparation);
                    progress.finish(Err(reason));
                }
            }
        }
        if self.tools.is_builtin_instance("compact_context")
            && let Some(limit) = request_context_limit
        {
            let pressure = crate::compaction::RequestPressure::assess(plan.estimated_tokens, limit);
            if pressure != crate::compaction::RequestPressure::Normal {
                // Dynamic request-only context: never mutate the stable tool
                // definitions, instruction prefix, or authoritative transcript.
                let text = serde_json::json!({
                    "context_pressure": {
                        "level": format!("{pressure:?}"),
                        "estimated_tokens_before_notice": plan.estimated_tokens,
                        "context_limit": limit,
                        "action": "Consider compact_context at a safe task boundary; admission is not installation."
                    }
                }).to_string();
                plan.origins.push(ContextOrigin::PressureNotice);
                plan.messages.push(Message::Multimodal {
                    parts: vec![ContentPart::Text { text }],
                });
                plan.estimated_tokens = self
                    .estimate_provider_request_tokens(&plan.messages, &plan.tool_definitions)
                    .saturating_add(plan.ephemeral_image_tokens);
            }
        }
        // The notice is subject to the same whole-request admission as all
        // other request content, including output/reasoning and image reserves.
        self.recover_request_budget(&mut plan, request_context_limit)?;
        Ok(plan)
    }

    /// Recover only the sealed projection. Hooks, canonical history and tool execution
    /// are deliberately outside this boundary. At most 64 old exchanges are omitted.
    fn recover_request_budget(
        &self,
        plan: &mut ProviderRequestPlan,
        limit: Option<u32>,
    ) -> AgentResult<()> {
        let Some(limit) = limit else {
            return Ok(());
        };
        if plan.estimated_tokens <= limit {
            return Ok(());
        }
        use crate::token::TokenEstimator;
        use std::cmp::Reverse;
        use std::collections::BinaryHeap;

        // Keep only the 64 best complete batches. The worst one (fewest
        // tokens, then newest) leaves the heap first. Replay and the newest
        // complete batch never use an omission slot.
        let mut savings = BinaryHeap::new();
        for range in removable_tool_exchanges(&plan.messages) {
            let tokens = TokenEstimator::new().estimate(&plan.messages[range.clone()]);
            savings.push(Reverse((tokens, Reverse(range.start), range.end)));
            if savings.len() > 64 {
                savings.pop();
            }
        }
        let notice = Message::Context {
            content: "[Older completed tool exchanges omitted from this request to fit the context budget. Their results remain in session history; do not assume their contents or repeat tools solely to reconstruct them.]".into(),
        };
        let mut input = Self::request_input_tokens(&plan.messages, &plan.tool_definitions)
            .saturating_add(TokenEstimator::new().estimate(std::slice::from_ref(&notice)));
        let mut removed = vec![false; plan.messages.len()];
        let mut omitted = 0_u32;
        for Reverse((tokens, Reverse(start), end)) in savings.into_sorted_vec() {
            removed[start..end].fill(true);
            omitted += 1;
            input = input.saturating_sub(tokens);
            if self
                .with_request_reserves(input)
                .saturating_add(plan.ephemeral_image_tokens)
                <= limit
            {
                break;
            }
        }
        if omitted != 0 {
            let mut candidate: Vec<Message> = plan
                .messages
                .iter()
                .enumerate()
                .filter(|(index, _)| !removed[*index])
                .map(|(_, message)| message.clone())
                .collect();
            candidate.push(notice);
            let estimated = self
                .estimate_provider_request_tokens(&candidate, &plan.tool_definitions)
                .saturating_add(plan.ephemeral_image_tokens);
            if estimated <= limit {
                plan.omitted_messages = plan
                    .omitted_messages
                    .saturating_add(removed.iter().filter(|omitted| **omitted).count());
                for (index, was_removed) in removed.iter().enumerate() {
                    if *was_removed {
                        plan.omitted_origins.push(
                            plan.origins
                                .get(index)
                                .cloned()
                                .unwrap_or(ContextOrigin::Unresolved),
                        );
                    }
                }
                plan.origins = removed
                    .iter()
                    .enumerate()
                    .filter(|(_, removed)| !**removed)
                    .map(|(index, _)| {
                        plan.origins
                            .get(index)
                            .cloned()
                            .unwrap_or(ContextOrigin::Unresolved)
                    })
                    .chain(std::iter::once(ContextOrigin::BudgetNotice))
                    .collect();
                plan.messages = candidate;
                plan.estimated_tokens = estimated;
                plan.omitted_tool_exchanges = plan.omitted_tool_exchanges.saturating_add(omitted);
                return Ok(());
            }
        }
        Err(AgentError::ContextBudgetExceeded {
            estimated: plan.estimated_tokens,
            limit,
        })
    }
}

/// Ordered oldest first, excluding the latest complete batch and protected replay.
pub(super) fn removable_tool_exchanges(
    messages: &[Message],
) -> impl Iterator<Item = std::ops::Range<usize>> {
    let mut exchanges = complete_tool_exchanges(messages);
    exchanges.next_back();
    exchanges.filter(|range| {
        matches!(
            &messages[range.start],
            Message::Assistant {
                reasoning: None,
                ..
            }
        )
    })
}

pub(super) fn complete_tool_exchanges(
    messages: &[Message],
) -> impl DoubleEndedIterator<Item = std::ops::Range<usize>> {
    messages.iter().enumerate().filter_map(|(start, message)| {
        let Message::Assistant { tool_calls, .. } = message else {
            return None;
        };
        if tool_calls.is_empty() {
            return None;
        }
        let mut pending: HashSet<&str> = tool_calls.iter().map(|call| call.id.as_str()).collect();
        if pending.len() != tool_calls.len() {
            return None;
        }
        let mut end = start + 1;
        while let Some(Message::Tool { result }) = messages.get(end) {
            if !pending.remove(result.tool_use_id.as_str()) {
                return None;
            }
            end += 1;
        }
        pending.is_empty().then_some(start..end)
    })
}

#[cfg(test)]
mod tests;
