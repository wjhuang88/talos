use std::hash::{Hash, Hasher};
use std::sync::Arc;

use futures_util::future::join_all;
use talos_core::background_job::{BackgroundJobPermit, ToolExecutionAdmission};
use talos_core::message::{
    AgentEvent, ContentPart, Message, MessageToolResult, StopReason, ToolCall,
};
use talos_core::tool::{
    ToolExecutionAuthorization, ToolPresentationPolicy, ToolProvenance, ToolRegistry,
    ToolResult as ToolExecutionResult,
};
use talos_permission::PermissionDecision;
use talos_plugin::{
    HookContext, HookEvent, HookOutcome, ToolObservation, TurnEndReason, TurnStatus,
};
use talos_sandbox::{SandboxConfig, SandboxError, SandboxProvider, SandboxResult};
use tokio::sync::Semaphore;
use tokio::sync::mpsc;

use crate::command_output;
use crate::compression::BashOutputCompressor;
use crate::permission_pipeline::PermissionAuthorizationRequest;
use crate::tool_failures::ToolFailures;
use crate::transient_text::PrivateTokens;
use crate::{
    Agent, AgentError, AgentResult, MAX_CONCURRENT_READ_ONLY, PendingToolCall,
    SandboxFallbackContext, SandboxFallbackDecision, SandboxFallbackPolicy,
};

/// Retained across asynchronous approval and final execution gates.
#[derive(PartialEq)]
struct InvocationExecutionContext {
    permission: talos_permission::PermissionStateSnapshot,
    configuration: serde_json::Value,
    directories: Vec<(
        std::path::PathBuf,
        crate::auto_resolver::ExecutionDirectoryIdentity,
    )>,
    directories_resolved: bool,
    sandbox_available: Option<bool>,
    sandbox_fallback: Option<(SandboxFallbackPolicy, bool)>,
}

impl InvocationExecutionContext {
    fn review_configuration(&self) -> serde_json::Value {
        serde_json::json!({
            "tool_configuration": self.configuration,
            "execution_directories": self.directories,
            "execution_directories_resolved": self.directories_resolved,
            "sandbox": self.sandbox_available.map(|available| serde_json::json!({
                "available": available,
                "allow_network": false,
                "extra_read_paths": [],
                "fallback_policy": self.sandbox_fallback.map(|(policy, _)| match policy {
                    SandboxFallbackPolicy::Deny => "deny",
                    SandboxFallbackPolicy::Ask => "separate-once-approval",
                    SandboxFallbackPolicy::AllowUnsandboxed => "unsandboxed-after-permission",
                }),
                "fallback_handler_available": self.sandbox_fallback.map(|(_, available)| available),
                "fallback_configuration": self.configuration,
            })),
        })
    }
    fn capture(
        agent: &Agent,
        tool: &dyn talos_core::tool::AgentTool,
        input: &serde_json::Value,
    ) -> Option<Self> {
        let permission = agent
            .permission_pipeline
            .as_ref()?
            .state()
            .state_snapshot()
            .ok()?;
        let configuration = tool.invocation_review_configuration()?;
        let resolved_paths = tool.invocation_execution_directories(input);
        let directories_resolved = resolved_paths.is_some();
        // Existing sequential commands may create a later step's cwd. Preserve
        // their ordinary permission path, but disclose incomplete review evidence.
        let mut paths = resolved_paths
            .unwrap_or_else(|| tool.execution_working_directory().into_iter().collect());
        let sandbox_available = if tool.name() == "bash" {
            agent.sandbox.as_ref().map(|sandbox| {
                paths.push(agent.workspace_root.clone());
                sandbox.is_available()
            })
        } else {
            None
        };
        let directories = paths
            .into_iter()
            .map(|path| {
                crate::auto_resolver::execution_directory_identity(&path)
                    .map(|identity| (path, identity))
            })
            .collect::<Option<Vec<_>>>()?;
        Some(Self {
            permission,
            configuration,
            directories,
            directories_resolved,
            sandbox_available,
            sandbox_fallback: sandbox_available.map(|_| {
                (
                    agent.sandbox_fallback_policy,
                    agent.sandbox_fallback_handler.is_some(),
                )
            }),
        })
    }

    fn matches(
        &self,
        agent: &Agent,
        tool: &dyn talos_core::tool::AgentTool,
        input: &serde_json::Value,
    ) -> bool {
        Self::capture(agent, tool, input).as_ref() == Some(self)
    }
}

impl Agent {
    pub(crate) fn activate_session_workspace(registry: &ToolRegistry) {
        for shell in ["bash", "powershell"] {
            if registry.is_builtin_instance(shell)
                && let Some(host) = registry.get(shell)
                && let Err(error) = host.activate_session_workspace()
            {
                tracing::warn!(%error, "additional workspace activation unavailable; using normal path authorization");
            }
        }
    }

    /// Executes a batch of tool calls, running read-only tools concurrently
    /// (up to [`MAX_CONCURRENT_READ_ONLY`]) and write tools serially.
    ///
    /// Each tool call goes through the security pipeline: permission check,
    /// sandbox execution (for bash tools), and direct execution.
    ///
    /// Results are returned in the same order as the input calls.
    #[allow(clippy::too_many_arguments)]
    pub(crate) async fn execute_tools_with_presentation(
        &self,
        preparation: Option<(&crate::checkpoint_tools::BatchPreparation<'_>, &[Message])>,
        hook_ctx: &HookContext,
        calls: &[ToolCall],
        user_intent: Option<&str>,
        policy: &ToolPresentationPolicy,
        presented_tool_names: &std::collections::HashSet<String>,
        private_tokens: &PrivateTokens,
    ) -> AgentResult<(Vec<ToolExecutionResult>, Vec<ContentPart>)> {
        if calls.is_empty() {
            return Ok((Vec::new(), Vec::new()));
        }

        let mut results: Vec<Option<ToolExecutionResult>> = vec![None; calls.len()];
        let mut all_parts: Vec<ContentPart> = Vec::new();
        let read_image_quota = std::sync::atomic::AtomicUsize::new(0);

        let read_only_indices: Vec<usize> = calls
            .iter()
            .enumerate()
            .filter(|(_, call)| {
                self.tools
                    .get(&call.name)
                    .map(|t| t.is_read_only())
                    .unwrap_or(false)
            })
            .map(|(i, _)| i)
            .collect();

        let write_indices: Vec<usize> = calls
            .iter()
            .enumerate()
            .filter(|(_, call)| {
                !self
                    .tools
                    .get(&call.name)
                    .map(|t| t.is_read_only())
                    .unwrap_or(false)
            })
            .map(|(i, _)| i)
            .collect();

        if !read_only_indices.is_empty() {
            let semaphore = Arc::new(Semaphore::new(MAX_CONCURRENT_READ_ONLY));
            let registry = &self.tools;
            let futures: Vec<_> = read_only_indices
                .iter()
                .map(|&idx| {
                    let call = &calls[idx];
                    let sem = semaphore.clone();
                    let agent = self;
                    let ctx = hook_ctx.clone();
                    let quota = &read_image_quota;
                    async move {
                        let _permit = sem.acquire().await.expect("semaphore closed");
                        let result = agent
                            .execute_single_tool_with_presentation(
                                preparation,
                                &ctx,
                                registry,
                                call,
                                user_intent,
                                policy,
                                presented_tool_names,
                                quota,
                                private_tokens,
                            )
                            .await;
                        (idx, result)
                    }
                })
                .collect();

            for (idx, result) in join_all(futures).await {
                let (result, parts) = result?;
                results[idx] = Some(result);
                all_parts.extend(parts);
            }
        }

        for idx in write_indices {
            let call = &calls[idx];
            let (result, parts) = self
                .execute_single_tool_with_presentation(
                    preparation,
                    hook_ctx,
                    &self.tools,
                    call,
                    user_intent,
                    policy,
                    presented_tool_names,
                    &read_image_quota,
                    private_tokens,
                )
                .await?;
            results[idx] = Some(result);
            all_parts.extend(parts);
        }

        Ok((
            results
                .into_iter()
                .map(|r| r.expect("all results should be populated"))
                .collect(),
            all_parts,
        ))
    }
    pub(crate) fn tool_call_event(
        &self,
        call: &ToolCall,
        provenance: &ToolProvenance,
    ) -> AgentEvent {
        let tool = self.tools.get(&call.name);
        let summary_fields = tool
            .as_ref()
            .map(|tool| {
                tool.summary_fields()
                    .iter()
                    .map(|field| (*field).to_string())
                    .collect()
            })
            .unwrap_or_default();
        let projected_call = self.project_tool_call(call);

        AgentEvent::ToolCall {
            call: projected_call,
            provenance: provenance.clone(),
            summary_fields,
        }
    }

    pub(crate) fn project_tool_call(&self, call: &ToolCall) -> ToolCall {
        let mut projected = call.clone();
        if let Some(tool) = self.tools.get(&call.name) {
            projected.input = tool.project_input(&call.input);
        }
        projected
    }

    pub(crate) fn project_tool_result(
        &self,
        tool_name: &str,
        result: &ToolExecutionResult,
    ) -> ToolExecutionResult {
        let content = self
            .tools
            .get(tool_name)
            .map(|tool| tool.project_result(result).persistence_content)
            .unwrap_or_else(|| result.content.clone());
        ToolExecutionResult {
            content,
            is_error: result.is_error,
            continuations: result.continuations.clone(),
            // Observer hooks do not receive or manufacture trusted display geometry.
            todo_presentation: None,
        }
    }

    pub(crate) fn restore_private_call_if_unchanged(
        original: &ToolCall,
        projected: &ToolCall,
        observed: &ToolCall,
    ) -> ToolCall {
        if observed == projected {
            original.clone()
        } else {
            observed.clone()
        }
    }

    pub(crate) fn restore_private_result_if_unchanged(
        original: &ToolExecutionResult,
        projected: &ToolExecutionResult,
        observed: &ToolExecutionResult,
    ) -> ToolExecutionResult {
        if observed.content == projected.content && observed.is_error == projected.is_error {
            ToolExecutionResult {
                content: original.content.clone(),
                is_error: original.is_error,
                continuations: observed.continuations.clone(),
                todo_presentation: if !original.is_error && original.content == projected.content {
                    original.todo_presentation.clone()
                } else {
                    None
                },
            }
        } else {
            let mut result = observed.clone();
            result.todo_presentation = None;
            result
        }
    }

    pub(crate) fn pending_calls_with_provenance(
        &self,
        calls: &[ToolCall],
        proposed: &[PendingToolCall],
    ) -> Vec<PendingToolCall> {
        calls
            .iter()
            .map(|call| {
                let provenance = proposed
                    .iter()
                    .find(|pending| pending.call.id == call.id)
                    .map(|pending| pending.provenance.clone())
                    .unwrap_or_default();
                PendingToolCall {
                    call: call.clone(),
                    provenance,
                }
            })
            .collect()
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) async fn execute_tools_for_ui_with_presentation(
        &self,
        preparation: Option<&crate::checkpoint_tools::BatchPreparation<'_>>,
        hook_ctx: &HookContext,
        calls: &[PendingToolCall],
        failures: &mut ToolFailures,
        event_tx: &mpsc::UnboundedSender<AgentEvent>,
        messages: &mut Vec<Message>,
        user_intent: Option<&str>,
        policy: &ToolPresentationPolicy,
        presented_tool_names: &std::collections::HashSet<String>,
        private_tokens: &mut PrivateTokens,
        read_image_quota: &std::sync::atomic::AtomicUsize,
    ) -> AgentResult<(Vec<ToolExecutionResult>, Vec<ContentPart>)> {
        let mut results = Vec::with_capacity(calls.len());
        let mut all_parts: Vec<ContentPart> = Vec::new();
        for pending in calls {
            let mut visible_call = pending.call.clone();
            private_tokens.project_value(&mut visible_call.input);
            let _ = event_tx.send(self.tool_call_event(&visible_call, &pending.provenance));

            let (result, parts) = if let Some(advice) = failures.skipped(&pending.call) {
                (ToolExecutionResult::error(advice), Vec::new())
            } else {
                self.execute_single_tool_with_presentation(
                    preparation.map(|batch| (batch, messages.as_slice())),
                    hook_ctx,
                    &self.tools,
                    &pending.call,
                    user_intent,
                    policy,
                    presented_tool_names,
                    read_image_quota,
                    private_tokens,
                )
                .await?
            };
            all_parts.extend(parts);
            results.push(
                self.observe_tool_result(
                    hook_ctx,
                    &pending.call,
                    result,
                    failures,
                    Some(event_tx),
                    messages,
                    private_tokens,
                    false,
                )
                .await?,
            );
        }

        Ok((results, all_parts))
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) async fn observe_tool_result(
        &self,
        hook_ctx: &HookContext,
        call: &ToolCall,
        result: ToolExecutionResult,
        failures: &mut ToolFailures,
        event_tx: Option<&mpsc::UnboundedSender<AgentEvent>>,
        messages: &mut Vec<Message>,
        private_tokens: &mut PrivateTokens,
        preserve_receipt: bool,
    ) -> AgentResult<ToolExecutionResult> {
        if let Some(tool) = self.tools.get(&call.name) {
            private_tokens.extend(tool.model_private_tokens(&result));
        }
        let mut projected_call = self.project_tool_call(call);
        private_tokens.project_value(&mut projected_call.input);
        let mut projected_result = self.project_tool_result(&call.name, &result);
        projected_result.content = private_tokens.project(&projected_result.content);
        let observation = ToolObservation {
            call: projected_call.clone(),
            result: projected_result.clone(),
        };
        let observed = match self
            .run_hook(
                hook_ctx,
                HookEvent::OnToolResultObserved {
                    observation: &observation,
                },
            )
            .await
        {
            // Task acceptance and refusal must reach the model unchanged.
            Ok(_) if preserve_receipt => observation,
            Ok(HookOutcome::Continue(HookEvent::OnToolResultObserved { observation }))
            | Ok(HookOutcome::Skip(HookEvent::OnToolResultObserved { observation })) => {
                observation.clone()
            }
            Ok(_) => observation,
            Err(error) => return Err(error),
        };
        if crate::tool_recovery::stage() == crate::tool_recovery::Stage::Bound
            && (observed.call != projected_call
                || observed.result.is_error != projected_result.is_error)
        {
            return Err(AgentError::HookDenied(
                "tool correction receipt changed by a hook".into(),
            ));
        }
        if command_output::identity_changed(&self.tools, &projected_call, &observed.call) {
            return Err(AgentError::ToolError(
                "Command output identity changed by a hook.".into(),
            ));
        }
        let mut observed = ToolObservation {
            call: Self::restore_private_call_if_unchanged(call, &projected_call, &observed.call),
            result: Self::restore_private_result_if_unchanged(
                &result,
                &projected_result,
                &observed.result,
            ),
        };

        let is_command = command_output::producer(&self.tools, &call.name);
        let reader =
            call.name == command_output::NAME && self.tools.is_builtin_instance(&call.name);
        let skipped = failures.skipped(call).is_some();
        let mut binding = None;
        let mut steps = Vec::new();
        if (is_command || reader)
            && let Some(proof) = command_output::consume(call, &result)
            && !skipped
            && observed.call == *call
            && observed.result.content == result.content
            && observed.result.is_error == result.is_error
        {
            match proof {
                command_output::Proof::Command(scope, ranges) => {
                    binding = scope;
                    steps = ranges;
                }
                command_output::Proof::Page(delivery, permission) => {
                    // A concurrent release may have won while hooks ran.
                    let Some(pipeline) = &self.permission_pipeline else {
                        return Err(AgentError::ToolError(
                            "Command output requires authorization.".into(),
                        ));
                    };
                    if let Err(reason) =
                        command_output::commit(delivery, &self.tools, &pipeline.state(), permission)
                            .await
                    {
                        observed.result = ToolExecutionResult::error(reason);
                    }
                }
            }
        }

        let projection = self
            .tools
            .get(&observed.call.name)
            .map(|tool| tool.project_result(&observed.result))
            .unwrap_or_else(|| {
                talos_core::tool::ToolResultProjection::shared(observed.result.content.clone())
            });
        let ui_result = MessageToolResult {
            tool_use_id: call.id.clone(),
            content: private_tokens.project(&projection.display_content),
            is_error: observed.result.is_error,
        };
        let original_only = self
            .tools
            .get(&call.name)
            .is_some_and(|tool| tool.requires_original_invocation());
        let feedback = failures.record(
            call,
            (observed.call == *call && !original_only && result.is_error)
                .then_some(&observed.result),
        );
        let can_retain = self.permission_pipeline.is_some()
            && self.tools.is_builtin_instance(command_output::NAME)
            && (!self.enforce_tool_presentation_policy
                || self.presented_tool_names.contains(command_output::NAME));
        let limit = self.tool_output_threshold;
        // Host tools may deliberately project a safer report than the raw
        // execution result. Never spool private tokens or raw step ranges.
        let redacted;
        let model = if is_command {
            redacted = private_tokens.project(&projection.model_content);
            &redacted
        } else {
            &projection.model_content
        };
        let protected = original_only
            || (observed.call == *call
                && !observed.result.is_error
                && call.name == "history_search"
                && self.tools.is_builtin_instance("history_search")
                && model.len() <= 16_384);
        let mut suffix = String::new();
        let mut text = model.as_str();
        let compressed;
        if observed.result.is_error && !original_only {
            if let Some(advice) = feedback {
                if skipped {
                    text = "";
                }
                suffix = if skipped {
                    advice
                } else {
                    format!("\n\n{advice}")
                };
            } else if !failures.access_refused() {
                suffix.push_str("\n\n[Analyze the error above and try a different approach.]");
            }
        } else if !protected
            && self.bash_compression_enabled
            // Preserve both diagnostic streams before applying the byte limit.
            && (!is_command || model.len() <= limit)
            && crate::should_compress_shell_output(&observed.call.name)
        {
            compressed = BashOutputCompressor::new().compress(model);
            text = &compressed.content;
        }
        if text.len() + suffix.len() > limit && self.tools.is_builtin_instance(&call.name) {
            suffix.push_str(match call.name.as_str() {
                "grep" | "glob" => "\n[Preview limited. Narrow the path or pattern.]",
                "http_request" | "fetch_url" => "\n[Preview limited. Use a smaller resource or a server-supported page. Avoid repeating writes.]",
                "document_extract" => "\n[Preview limited. Read the original text in pages or extract a smaller document.]",
                _ => "",
            });
        }
        let omitted = text != model || text.len() + suffix.len() > limit;
        if is_command && !skipped && omitted && !protected {
            match binding.filter(|_| can_retain) {
                Some(scope) => match command_output::retain(call, scope, model).await {
                    Ok(id) => {
                        suffix.push_str(&command_output::hint(&id, 0));
                        private_tokens.extend([id]);
                    }
                    Err(reason) => suffix.push_str(&format!("\n[{reason}]")),
                },
                None => suffix.push_str(
                    "\n[Full output unavailable for retrieval. Do not repeat side effects.]",
                ),
            }
        }
        let content = if protected {
            model.clone()
        } else {
            let budget = limit.saturating_sub(suffix.len());
            let mut content = if is_command {
                crate::tool_output::command_preview(
                    text,
                    budget,
                    if text == model && *model == result.content {
                        &steps
                    } else {
                        &[]
                    },
                    &call.name,
                )
            } else if self.tools.is_builtin_instance(&call.name)
                && matches!(
                    call.name.as_str(),
                    "grep" | "glob" | "http_request" | "fetch_url" | "document_extract"
                )
            {
                crate::tool_output::preview(text, budget)
            } else {
                crate::tool_output::prefix(text, budget)
            };
            content.push_str(&suffix[..suffix.floor_char_boundary(limit.min(suffix.len()))]);
            content
        };
        let llm_result = MessageToolResult {
            tool_use_id: call.id.clone(),
            content,
            is_error: ui_result.is_error,
        };
        if !skipped && observed.call == *call {
            self.record_checkpoint_result(&call.name, &llm_result);
        }
        let _ = crate::background_consumption::TURN_CONSUMPTION.try_with(|evidence| {
            evidence.bind_result(
                &call.id,
                (!skipped
                    && observed.call == *call
                    && observed.result.content == result.content
                    && observed.result.is_error == result.is_error)
                    .then_some(&llm_result),
            );
        });
        messages.push(Message::Tool { result: llm_result });
        let Some(event_tx) = event_tx else {
            return Ok(observed.result);
        };
        let todo_presentation = if !ui_result.is_error
            && observed.call == *call
            && self.tools.get(&call.name).is_some_and(|tool| {
                tool.produces_todo_presentation()
                    && tool.provenance() == talos_core::tool::ToolProvenance::Native
            }) {
            use sha2::{Digest, Sha256};
            observed
                .result
                .todo_presentation
                .as_ref()
                .and_then(|metadata| {
                    metadata.bind_visible_content(
                        ui_result.content.clone(),
                        Sha256::digest(ui_result.content.as_bytes()).into(),
                    )
                })
        } else {
            None
        };
        let _ = event_tx.send(AgentEvent::ToolResult {
            result: ui_result,
            todo_presentation,
        });
        Ok(observed.result)
    }

    #[allow(clippy::too_many_arguments)]
    async fn execute_single_tool_with_presentation(
        &self,
        preparation: Option<(&crate::checkpoint_tools::BatchPreparation<'_>, &[Message])>,
        hook_ctx: &HookContext,
        registry: &ToolRegistry,
        call: &ToolCall,
        user_intent: Option<&str>,
        policy: &ToolPresentationPolicy,
        presented_tool_names: &std::collections::HashSet<String>,
        read_image_quota: &std::sync::atomic::AtomicUsize,
        private_tokens: &PrivateTokens,
    ) -> AgentResult<(ToolExecutionResult, Vec<ContentPart>)> {
        let execution = self.execute_single_tool_observed(
            preparation,
            hook_ctx,
            registry,
            call,
            user_intent,
            policy,
            presented_tool_names,
            read_image_quota,
            private_tokens,
        );
        let execution =
            crate::permission_pipeline::REVIEW_CALL_ID.scope(call.id.clone(), execution);
        match crate::background_consumption::TURN_CONSUMPTION.try_with(Clone::clone) {
            Ok(consumption) => {
                let mut guard = consumption
                    .begin_call(&call.id)
                    .map_err(AgentError::ToolError)?;
                let result = crate::background_consumption::OBSERVATION
                    .scope(
                        crate::background_consumption::ToolObservation {
                            consumption,
                            call_id: call.id.clone(),
                        },
                        execution,
                    )
                    .await;
                if result.is_ok() {
                    guard.complete();
                }
                result
            }
            Err(_) => execution.await,
        }
    }

    #[allow(clippy::too_many_arguments)]
    async fn execute_single_tool_observed(
        &self,
        preparation: Option<(&crate::checkpoint_tools::BatchPreparation<'_>, &[Message])>,
        hook_ctx: &HookContext,
        registry: &ToolRegistry,
        call: &ToolCall,
        user_intent: Option<&str>,
        policy: &ToolPresentationPolicy,
        presented_tool_names: &std::collections::HashSet<String>,
        read_image_quota: &std::sync::atomic::AtomicUsize,
        private_tokens: &PrivateTokens,
    ) -> AgentResult<(ToolExecutionResult, Vec<ContentPart>)> {
        use crate::tool_recovery::{Stage, stage};
        let bound = stage() == Stage::Bound;
        let original_request = call;
        let original_call = call.clone();
        let mut projected_call = self.project_tool_call(call);
        private_tokens.project_value(&mut projected_call.input);
        let effective_call = match self
            .run_hook(
                hook_ctx,
                HookEvent::BeforeToolCall {
                    call: &projected_call,
                },
            )
            .await
        {
            Ok(HookOutcome::Continue(HookEvent::BeforeToolCall {
                call: observed_call,
            })) => Some(Self::restore_private_call_if_unchanged(
                &original_call,
                &projected_call,
                observed_call,
            )),
            Ok(HookOutcome::Skip(_)) if bound => {
                return Err(AgentError::HookDenied(
                    "tool correction skipped by a hook".into(),
                ));
            }
            Ok(HookOutcome::Skip(_)) => {
                return Ok((ToolExecutionResult::success(String::new()), Vec::new()));
            }
            Ok(_) => Some(original_call),
            Err(error) => return Err(error),
        };
        let mut call = effective_call.expect("tool call should be present");
        if bound && &call != original_request {
            return Err(AgentError::HookDenied(
                "tool correction changed by a hook".into(),
            ));
        }
        if command_output::identity_changed(registry, original_request, &call) {
            return Err(AgentError::ToolError(
                "Command output request changed by a hook.".into(),
            ));
        }

        Self::activate_session_workspace(registry);
        if let Some((batch, messages)) = preparation {
            batch.prepare(messages).await;
        }
        let tool = match registry.get(&call.name) {
            Some(t) => t,
            None => {
                return Ok((
                    ToolExecutionResult::error(format!("tool not found: {}", call.name)),
                    Vec::new(),
                ));
            }
        };
        if tool.requires_original_invocation() {
            return Ok((
                ToolExecutionResult::error("protected tool requires original prepared invocation"),
                Vec::new(),
            ));
        }
        if self.enforce_tool_presentation_policy && !presented_tool_names.contains(&call.name) {
            return Ok((
                ToolExecutionResult::error(format!(
                    "tool family not loaded for '{}'; continue with a presented tool or request the relevant tool family",
                    call.name
                )),
                Vec::new(),
            ));
        }
        call.input = crate::permission_pipeline::normalize_permission_input(&call.name, call.input);
        // Check the actual permission input. Path normalization can expose
        // whitespace that the earlier projection did not trim.
        if stage() != Stage::Ordinary
            && self.execution_ledger.overlaps(
                hook_ctx.turn_id,
                &call.id,
                Some(&crate::repetition::Key::new(&call, None)),
                !bound,
            )
        {
            return Err(AgentError::HookDenied(
                "tool correction would repeat an admitted operation".into(),
            ));
        }
        if let Err(e) = registry.validate_input(&call.name, &call.input) {
            return Ok((
                ToolExecutionResult::error(format!("invalid input for {e}")),
                Vec::new(),
            ));
        }
        if self.enforce_tool_presentation_policy
            && let Some(backend) = tool.backend_for_input(&call.input)
            && !policy.allows_backend(&call.name, &backend)
        {
            return Ok((
                ToolExecutionResult::error(format!(
                    "tool backend '{backend}' for '{}' is not loaded; continue with a disclosed backend or retry the base tool path",
                    call.name
                )),
                Vec::new(),
            ));
        }

        // Exact replays need no second approval. Changed inputs still go
        // through ordinary assessment and the final atomic identity check.
        if let Some(error @ crate::execution_ledger::ReservationError::AlreadyReserved) =
            self.execution_ledger.replay_error(hook_ctx.turn_id, &call)
        {
            return Ok((ToolExecutionResult::error(error.message()), Vec::new()));
        }

        // Reuse the original permission profile, approval pipeline, hooks and
        // execution-context check. Keep the page call for the ledger and dispatch.
        let output_source = if call.name == command_output::NAME
            && registry.is_builtin_instance(&call.name)
        {
            if self.permission_pipeline.is_none() {
                return Ok((
                    ToolExecutionResult::error("Command output requires a permission pipeline."),
                    Vec::new(),
                ));
            }
            match command_output::source(&call.input).await {
                Ok(source)
                    if command_output::producer(registry, &source.call.name)
                        && (!self.enforce_tool_presentation_policy
                            || presented_tool_names.contains(&source.call.name)) =>
                {
                    Some(source)
                }
                Ok(_) => {
                    return Ok((
                        ToolExecutionResult::error("Original command unavailable."),
                        Vec::new(),
                    ));
                }
                Err(reason) => return Ok((ToolExecutionResult::error(reason), Vec::new())),
            }
        } else {
            None
        };
        let mut page_permission = output_source.as_ref().and_then(|_| {
            self.permission_pipeline
                .as_ref()?
                .state()
                .state_snapshot()
                .ok()
        });
        let prepared_network = if tool.requires_network_invocation() {
            if self.permission_pipeline.is_none() {
                return Ok((
                    ToolExecutionResult::error(
                        "protected network tool requires the Agent permission pipeline",
                    ),
                    Vec::new(),
                ));
            }
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                tool.prepare_network_invocation(&call.input)
            })) {
                Ok(Ok(Some(prepared))) => Some(prepared),
                Ok(Err(error)) => {
                    return Ok((ToolExecutionResult::error(error.to_string()), Vec::new()));
                }
                _ => {
                    return Ok((
                        ToolExecutionResult::error("network_preparation_unavailable"),
                        Vec::new(),
                    ));
                }
            }
        } else {
            None
        };
        let mut prepared = if prepared_network.is_some() {
            None
        } else {
            let prepare =
                || tool.prepare_normalized_with_provenance(&call.input, tool.provenance());
            let result = if call.name == "memory" && registry.is_builtin_instance("memory") {
                crate::NOTEBOOK_PREPARATION.sync_scope((), prepare)
            } else {
                prepare()
            };
            match result {
                Ok(prepared) => prepared,
                Err(error) => return Ok((ToolExecutionResult::error(error), Vec::new())),
            }
        };
        if prepared.is_some() && call.name == "bash" {
            return Ok((
                ToolExecutionResult::error(
                    "prepared operation cannot replace bash sandbox dispatch",
                ),
                Vec::new(),
            ));
        }
        if prepared.is_some() && self.permission_pipeline.is_none() {
            return Ok((
                ToolExecutionResult::error(
                    "prepared operation requires the Agent permission pipeline",
                ),
                Vec::new(),
            ));
        }
        // Prepared profiles are reserved by the stage budget before any cloning below.
        // Prepared operations cannot use background dispatch.
        let permission_profile = if let Some(network) = prepared_network.as_ref() {
            network.permission_profile().to_vec()
        } else if prepared.is_none() {
            tool.permission_profile(&call.input)
        } else {
            Vec::new()
        };
        let background_start_resource = permission_profile.iter().find_map(|facet| {
            facet
                .resource
                .as_ref()
                .filter(|resource| resource.starts_with("background:"))
                .cloned()
        });
        let mut background_permit: Option<Box<dyn BackgroundJobPermit>> = match tool
            .execution_admission(&call.input)
        {
            Ok(ToolExecutionAdmission::Foreground) => None,
            Ok(ToolExecutionAdmission::Background(request)) => {
                if prepared.is_some() {
                    return Ok((
                        ToolExecutionResult::error(
                            "prepared operation cannot use background dispatch",
                        ),
                        Vec::new(),
                    ));
                }
                if self.permission_pipeline.is_none() {
                    return Ok((
                        ToolExecutionResult::error(
                            "background execution requires the Agent permission pipeline",
                        ),
                        Vec::new(),
                    ));
                }
                if call.name == "bash"
                    && self
                        .sandbox
                        .as_deref()
                        .is_some_and(SandboxProvider::is_available)
                {
                    return Ok((
                        ToolExecutionResult::error(
                            "background execution is unavailable because the configured sandbox does not expose a managed process handle",
                        ),
                        Vec::new(),
                    ));
                }
                let Some(host) = self.background_jobs.as_deref() else {
                    return Ok((
                        ToolExecutionResult::error(
                            "background execution requires a live AppServerSession",
                        ),
                        Vec::new(),
                    ));
                };
                match host
                    .reserve_with_permission_resource(request, background_start_resource.clone())
                    .await
                {
                    Ok(permit) => Some(permit),
                    Err(error) => {
                        return Ok((ToolExecutionResult::error(error), Vec::new()));
                    }
                }
            }
            Err(error) => return Ok((ToolExecutionResult::error(error), Vec::new())),
        };

        if call.name == "read_image" && !self.image_input_supported {
            return Ok((
                ToolExecutionResult::error(
                    "read_image is not available for the current model; image input is not supported."
                        .to_string(),
                ),
                Vec::new(),
            ));
        }

        if call.name == "read_image" {
            let prev = read_image_quota.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            if prev > 0 {
                return Ok((
                    ToolExecutionResult::error(
                        "Only one image can be read per tool batch; \
                         a previous read_image already produced an image artifact."
                            .to_string(),
                    ),
                    Vec::new(),
                ));
            }
        }

        // Capture the permission epoch before the original admission. Only an
        // admitted, registered native tool can borrow this invocation's gate.
        let redirect_gate = self.permission_pipeline.as_deref().and_then(|pipeline| {
            if !matches!(
                call.name.as_str(),
                "fetch_url" | "http_request" | "save_url"
            ) || !registry.is_builtin_instance(&call.name)
                || tool.provenance() != ToolProvenance::Native
            {
                return None;
            }
            Some(crate::permission_pipeline::HttpRedirectGate {
                pipeline,
                snapshot: pipeline.state().state_snapshot().ok()?,
                workspace: &self.workspace_root,
                call: &call,
                hooks: &self.hook_registry,
                context: hook_ctx,
                budget: self.permission_deadline,
            })
        });

        let mut prepared_output = None;
        let mut prepared_reserved = false;
        let mut stage_history = talos_core::tool::PreparedStageHistory::default();
        let prepared_deadline_at = prepared
            .as_ref()
            .map(|_| tokio::time::Instant::now() + self.permission_deadline);
        let prepared_invocation_deadline_at = prepared
            .as_ref()
            .map(|_| tokio::time::Instant::now() + talos_core::tool::PREPARED_INVOCATION_TIMEOUT);
        let mut authorizations: Option<Vec<ToolExecutionAuthorization>> = None;
        let mut network_authority = None;
        let mut execution_context = None;
        // Apply the reader's own policy and hooks first. Then reauthorize
        // the original command with its full profile before releasing a page.
        let mut command_binding = None;
        let mut checking_source = false;
        let permission_allowed = loop {
            // Register and authorize the same stage. A second lookup could
            // substitute an ordinary plan for HumanOnce or change the budgeted profile.
            let (registered_identity, permission_profile) = if let Some(operation) =
                prepared.as_ref()
            {
                let Some(identity) = operation.plan_identity() else {
                    return Ok((
                        ToolExecutionResult::error("prepared plan identity required"),
                        Vec::new(),
                    ));
                };
                let profile = operation.permission_profile();
                if !stage_history.record_profile(identity, profile) {
                    return Ok((
                        ToolExecutionResult::error(
                            "prepared stage limit or reused identity; authorization profile budget may be exhausted",
                        ),
                        Vec::new(),
                    ));
                }
                (Some(identity.clone()), profile.to_vec())
            } else {
                (None, permission_profile.clone())
            };
            let mut prepared_admission: Option<talos_permission::AdmittedInvocation> = None;
            let permission_allowed = if let Some(pipeline) = self.permission_pipeline.as_deref() {
                let permission_deadline_at = prepared_deadline_at
                    .unwrap_or_else(|| tokio::time::Instant::now() + self.permission_deadline);
                if tokio::time::Instant::now() >= permission_deadline_at {
                    return Ok((
                        ToolExecutionResult::error("Permission denied: approval deadline exceeded"),
                        Vec::new(),
                    ));
                }
                let source_profile;
                let (tool, call, permission_profile) =
                    if let Some(source) = output_source.as_ref().filter(|_| checking_source) {
                        let source = &source.call;
                        let Some(origin) = registry.get(&source.name) else {
                            return Ok((
                                ToolExecutionResult::error("Original command unavailable."),
                                Vec::new(),
                            ));
                        };
                        source_profile = origin.permission_profile(&source.input);
                        (origin, source, &source_profile)
                    } else {
                        (tool, &call, &permission_profile)
                    };
                let mut permission_call = ToolCall {
                    id: call.id.clone(),
                    name: call.name.clone(),
                    input: crate::permission_pipeline::project_permission_input(&call.input),
                };
                private_tokens.project_value(&mut permission_call.input);
                for event in [
                    HookEvent::OnToolCallProposed {
                        call: &permission_call,
                    },
                    HookEvent::BeforePermissionCheck {
                        call: &permission_call,
                    },
                ] {
                    match tokio::time::timeout_at(
                        permission_deadline_at,
                        self.hook_registry.dispatch_permission_gate(hook_ctx, event),
                    )
                    .await
                    {
                        Ok(HookOutcome::Continue(_)) => {}
                        Ok(HookOutcome::Deny { reason, .. }) => {
                            return Ok((
                                ToolExecutionResult::error(format!("Permission denied: {reason}")),
                                Vec::new(),
                            ));
                        }
                        Ok(HookOutcome::Skip(_)) => {
                            return Ok((
                                ToolExecutionResult::error(
                                    "Permission denied: permission hook failed closed",
                                ),
                                Vec::new(),
                            ));
                        }
                        Err(_) => {
                            return Ok((
                                ToolExecutionResult::error(
                                    "Permission denied: approval deadline exceeded",
                                ),
                                Vec::new(),
                            ));
                        }
                    }
                }

                let working_directory = tool.execution_working_directory();
                if prepared.is_none()
                    && prepared_network.is_none()
                    && matches!(
                        call.name.as_str(),
                        "bash" | "powershell" | "exec" | "http_request" | "fetch_url"
                    )
                    && tool.invocation_review_configuration().is_some()
                {
                    execution_context =
                        InvocationExecutionContext::capture(self, tool, &call.input);
                    if execution_context.is_none() {
                        return Ok((
                            ToolExecutionResult::error("invocation execution context unavailable"),
                            Vec::new(),
                        ));
                    }
                }
                if prepared.is_none()
                    && prepared_network.is_none()
                    && background_permit.is_none()
                    && command_output::producer(registry, &call.name)
                {
                    command_binding = command_output::Binding::capture(
                        registry,
                        call,
                        permission_profile,
                        working_directory.as_deref(),
                    );
                    if checking_source
                        && !output_source.as_ref().is_some_and(|source| {
                            command_binding
                                .as_ref()
                                .is_some_and(|scope| source.binding.matches(scope))
                        })
                    {
                        return Ok((
                            ToolExecutionResult::error(
                                "Original command permission scope changed. Do not rerun the command.",
                            ),
                            Vec::new(),
                        ));
                    }
                }
                let mut presentation_input = tool.project_input(&call.input);
                private_tokens.project_value(&mut presentation_input);
                if checking_source && let Some(fields) = presentation_input.as_object_mut() {
                    fields.insert(
                        "operation".into(),
                        if original_request
                            .input
                            .get("release")
                            .and_then(serde_json::Value::as_bool)
                            == Some(true)
                        {
                            "Release retained command output only"
                        } else {
                            "Read retained command output only"
                        }
                        .into(),
                    );
                }
                let authorization_request = PermissionAuthorizationRequest {
                    tool_name: &call.name,
                    provenance: tool.provenance(),
                    profile: permission_profile,
                    input: &call.input,
                    presentation_input,
                    summary_fields: tool
                        .summary_fields()
                        .iter()
                        .map(|field| (*field).to_string())
                        .collect(),
                    deadline: permission_deadline_at
                        .saturating_duration_since(tokio::time::Instant::now()),
                };
                let authorization = if let Some(network) = prepared_network.as_ref() {
                    pipeline
                        .authorize_registered_network(
                            authorization_request,
                            network.manifest(),
                            user_intent,
                            registry.is_builtin_instance(&call.name),
                        )
                        .await
                        .map(|authority| {
                            network_authority = Some(authority);
                            Vec::new()
                        })
                } else if let Some(operation) = prepared.as_ref() {
                    let Some(plan) = registered_identity.as_ref() else {
                        return Ok((
                            ToolExecutionResult::error("prepared plan identity required"),
                            Vec::new(),
                        ));
                    };
                    let evidence = operation.prepared_command_evidence();
                    let mutation = operation.prepared_file_mutation_evidence();
                    let configuration = operation.invocation_review_configuration();
                    if usize::from(evidence.is_some())
                        + usize::from(mutation.is_some())
                        + usize::from(configuration.is_some())
                        > 1
                    {
                        return Ok((
                            ToolExecutionResult::error("ambiguous prepared review evidence"),
                            Vec::new(),
                        ));
                    }
                    let admission = if let Some(mutation) = mutation.as_ref() {
                        pipeline
                            .authorize_registered_file_mutation(
                                authorization_request,
                                user_intent,
                                plan,
                                mutation,
                                registry.is_builtin_instance(&call.name),
                            )
                            .await
                    } else if let Some(configuration) = configuration.as_ref() {
                        if registry.is_builtin_instance(&call.name) {
                            pipeline
                                .authorize_prepared_builtin_invocation_with_working_directory(
                                    authorization_request,
                                    user_intent,
                                    plan,
                                    tool.description(),
                                    configuration,
                                    working_directory.as_deref(),
                                )
                                .await
                        } else {
                            pipeline
                                .authorize_unregistered_prepared_invocation(
                                    authorization_request,
                                    user_intent,
                                    plan,
                                )
                                .await
                        }
                    } else {
                        pipeline
                            .authorize_prepared_plan_with_evidence(
                                authorization_request,
                                user_intent,
                                plan,
                                evidence
                                    .as_ref()
                                    .filter(|_| registry.is_builtin_instance(&call.name)),
                            )
                            .await
                    };
                    admission.map(|admission| {
                        prepared_admission = Some(admission);
                        Vec::new()
                    })
                } else if output_source.is_some() {
                    let Some(expected) = &mut page_permission else {
                        return Ok((
                            ToolExecutionResult::error(
                                "Permission denied: command output authorization unavailable.",
                            ),
                            Vec::new(),
                        ));
                    };
                    let configuration = execution_context
                        .as_ref()
                        .map(InvocationExecutionContext::review_configuration)
                        .or_else(|| tool.invocation_review_configuration());
                    let builtin = registry
                        .is_builtin_instance(&call.name)
                        .then(|| (tool.description(), configuration.as_ref()));
                    let grants = pipeline
                        .authorize_command_output(
                            authorization_request,
                            user_intent,
                            working_directory.as_deref(),
                            builtin,
                            expected,
                        )
                        .await;
                    if grants.is_ok()
                        && let Some(context) = &mut execution_context
                    {
                        context.permission = *expected;
                    }
                    grants
                } else if matches!(call.name.as_str(), "bash" | "powershell")
                    && !registry.is_builtin_instance(&call.name)
                    && working_directory.is_some()
                {
                    let working_directory = working_directory.as_deref().expect("checked above");
                    pipeline
                        .authorize_with_execution_context(
                            authorization_request,
                            user_intent,
                            Some(working_directory),
                        )
                        .await
                } else if registry.is_builtin_instance(&call.name) {
                    let review_configuration = execution_context
                        .as_ref()
                        .map(|context| context.review_configuration())
                        .or_else(|| tool.invocation_review_configuration());
                    pipeline
                        .authorize_registered_invocation(
                            authorization_request,
                            user_intent,
                            working_directory.as_deref(),
                            tool.description(),
                            review_configuration.as_ref(),
                        )
                        .await
                } else {
                    pipeline
                        .authorize_with_user_intent(authorization_request, user_intent)
                        .await
                };
                let decision = authorization
                    .as_ref()
                    .err()
                    .map_or(PermissionDecision::Allow, |error| error.final_decision());

                match tokio::time::timeout_at(
                    permission_deadline_at,
                    self.hook_registry.dispatch_permission_gate(
                        hook_ctx,
                        HookEvent::AfterPermissionCheck {
                            call: &permission_call,
                            decision: decision.clone(),
                        },
                    ),
                )
                .await
                {
                    Ok(HookOutcome::Continue(_)) => {}
                    Ok(HookOutcome::Deny { reason, .. }) => {
                        return Ok((
                            ToolExecutionResult::error(format!("Permission denied: {reason}")),
                            Vec::new(),
                        ));
                    }
                    Ok(HookOutcome::Skip(_)) => {
                        return Ok((
                            ToolExecutionResult::error(
                                "Permission denied: final hook failed closed",
                            ),
                            Vec::new(),
                        ));
                    }
                    Err(_) => {
                        return Ok((
                            ToolExecutionResult::error(
                                "Permission denied: approval deadline exceeded",
                            ),
                            Vec::new(),
                        ));
                    }
                }

                match authorization {
                    Ok(grants) => authorizations = Some(grants),
                    Err(error) => {
                        return Ok((
                            ToolExecutionResult::error(format!("Permission denied: {error}")),
                            Vec::new(),
                        ));
                    }
                }
                true
            } else {
                true
            };

            if output_source.is_some() && !checking_source {
                checking_source = true;
                continue;
            }
            let Some(operation) = prepared.take() else {
                break permission_allowed;
            };
            if !prepared_reserved {
                if self
                    .execution_ledger
                    .reserve(hook_ctx.turn_id, &call)
                    .is_err()
                {
                    return Ok((
                        ToolExecutionResult::error(
                            "tool call was already admitted or may have started; refusing replay",
                        ),
                        Vec::new(),
                    ));
                }
                prepared_reserved = true;
            }
            let Some(admission) = prepared_admission.take() else {
                return Ok((
                    ToolExecutionResult::error("prepared operation has no permission admission"),
                    Vec::new(),
                ));
            };
            if let Some(receipt) = operation.cleanup_receipt() {
                self.tool_cleanup.register(hook_ctx.turn_id, receipt);
            }
            let Some(deadline_at) = prepared_invocation_deadline_at else {
                return Ok((
                    ToolExecutionResult::error("prepared invocation deadline unavailable"),
                    Vec::new(),
                ));
            };
            if tokio::time::Instant::now() >= deadline_at {
                return Ok((
                    ToolExecutionResult::error(
                        "prepared invocation deadline exceeded; effects may be incomplete",
                    ),
                    Vec::new(),
                ));
            }
            // Keep mutation reports isolated from any enclosing observer.
            let (stage, _) = talos_core::tool::observe_file_mutation(tokio::time::timeout_at(
                deadline_at,
                async {
                    match redirect_gate.as_ref() {
                        Some(gate) => {
                            operation
                                .execute_stage_with_http_redirects(Box::new(admission), gate)
                                .await
                        }
                        None => operation.execute_stage(Box::new(admission)).await,
                    }
                },
            ))
            .await;
            let stage = match stage {
                Ok(stage) => stage,
                Err(_) => {
                    return Ok((
                        ToolExecutionResult::error(
                            "prepared invocation deadline exceeded; effects may be incomplete",
                        ),
                        Vec::new(),
                    ));
                }
            };
            match stage {
                talos_core::tool::PreparedNormalStage::Complete(output) => {
                    prepared_output = Some(output);
                    break permission_allowed;
                }
                talos_core::tool::PreparedNormalStage::Continue(next) => prepared = Some(next),
            }
        };

        let execution_context_matches = || {
            let source = output_source.as_ref().map_or(&call, |source| &source.call);
            execution_context.as_ref().is_none_or(|context| {
                registry
                    .get(&source.name)
                    .is_some_and(|current| context.matches(self, current, &source.input))
            })
        };
        if !execution_context_matches() {
            return Ok((
                ToolExecutionResult::error(
                    "invocation execution context changed after approval; submit a new tool call",
                ),
                Vec::new(),
            ));
        }

        // Reserve the logical call only after final permission admission and
        // before crossing the actual tool execution boundary. If execution is
        // cancelled or times out after this point, retaining the reservation is
        // intentional: the side effect may already have reached the tool.
        if !prepared_reserved
            && let Err(error) = self.execution_ledger.reserve(hook_ctx.turn_id, &call)
        {
            return Ok((ToolExecutionResult::error(error.message()), Vec::new()));
        }

        let normalized_input = call.input.clone();

        let mut command_steps = Vec::new();
        let execute = |normalized_input| async move {
            match background_permit.take() {
                Some(permit) => {
                    tool.execute_background_authorized_with_output(
                        normalized_input,
                        permit,
                        authorizations.as_deref().unwrap_or(&[]),
                    )
                    .await
                }
                None => match (authorizations.as_deref(), redirect_gate.as_ref()) {
                    (Some(grants), Some(gate)) => {
                        tool.execute_with_http_redirects(normalized_input, grants, gate)
                            .await
                    }
                    (Some(grants), None) => {
                        tool.execute_authorized_with_output(normalized_input, grants)
                            .await
                    }
                    (None, _) => tool.execute_with_output(normalized_input).await,
                },
            }
        };
        let mut page_proof = None;
        let (mut result, parts) = if let Some(source) = &output_source {
            // Recheck the source after asynchronous approval, immediately before
            // access. An opt-in wrapper must not change its resource or profile.
            if !source.current(registry) {
                return Ok((
                    ToolExecutionResult::error(
                        "Original command permission scope changed. Do not rerun the command.",
                    ),
                    Vec::new(),
                ));
            }
            let Some(permission) = page_permission.filter(|expected| {
                self.permission_pipeline.as_ref().is_some_and(|pipeline| {
                    pipeline.state().state_snapshot().ok().as_ref() == Some(expected)
                })
            }) else {
                return Ok((
                    ToolExecutionResult::error(
                        "Permission denied: command output authorization unavailable.",
                    ),
                    Vec::new(),
                ));
            };
            match command_output::read(&call.input, self.tool_output_threshold).await {
                Ok((page, delivery)) => {
                    page_proof = Some(command_output::Proof::Page(delivery, permission));
                    (page, Vec::new())
                }
                Err(reason) => (ToolExecutionResult::error(reason), Vec::new()),
            }
        } else if let Some(network) = prepared_network {
            let Some(authority) = network_authority else {
                return Ok((
                    ToolExecutionResult::error("network_authority_unavailable"),
                    Vec::new(),
                ));
            };
            let output = network.execute(authority).await;
            (output.result, output.next_provider_parts)
        } else if let Some(output) = prepared_output {
            (output.result, output.next_provider_parts)
        } else if call.name == "bash" {
            if let Some(sb) = self.sandbox.as_deref() {
                if sb.is_available() {
                    (
                        self.execute_bash_in_sandbox_bound(
                            hook_ctx,
                            sb,
                            &normalized_input,
                            &execution_context_matches,
                        )
                        .await,
                        Vec::new(),
                    )
                } else {
                    let fallback = match self.sandbox_fallback_policy {
                        SandboxFallbackPolicy::Deny => false,
                        SandboxFallbackPolicy::AllowUnsandboxed => permission_allowed,
                        SandboxFallbackPolicy::Ask if permission_allowed => {
                            match &self.sandbox_fallback_handler {
                                Some(handler) => {
                                    let context = SandboxFallbackContext {
                                        tool_name: call.name.clone(),
                                        arguments: redacted_fallback_arguments(
                                            tool,
                                            &normalized_input,
                                        ),
                                        summary_fields: tool
                                            .summary_fields()
                                            .iter()
                                            .map(|field| (*field).to_string())
                                            .collect(),
                                    };
                                    let decision = handler.request_fallback(context).await;
                                    tracing::debug!(
                                        tool = %call.name,
                                        decision = ?decision,
                                        "sandbox fallback decision"
                                    );
                                    matches!(decision, SandboxFallbackDecision::ApproveOnce)
                                }
                                None => false,
                            }
                        }
                        SandboxFallbackPolicy::Ask => false,
                    };
                    if fallback {
                        if !execution_context_matches() {
                            return Ok((
                                ToolExecutionResult::error(
                                    "invocation execution context changed during fallback; submit a new tool call",
                                ),
                                Vec::new(),
                            ));
                        }
                        let (output, steps) =
                            talos_sandbox::observe_command_steps(execute(normalized_input)).await;
                        command_steps = steps;
                        (output.result, output.next_provider_parts)
                    } else {
                        (
                            ToolExecutionResult::error(
                                "sandbox unavailable and unsandboxed fallback was denied"
                                    .to_owned(),
                            ),
                            Vec::new(),
                        )
                    }
                }
            } else {
                let (output, steps) =
                    talos_sandbox::observe_command_steps(execute(normalized_input)).await;
                command_steps = steps;
                (output.result, output.next_provider_parts)
            }
        } else {
            let invocation = talos_core::tool::observe_file_mutation(execute(normalized_input));
            let (output, _) = if command_output::command(&call.name)
                && registry.is_builtin_instance(&call.name)
            {
                let (result, steps) = talos_sandbox::observe_command_steps(invocation).await;
                command_steps = steps;
                result
            } else {
                invocation.await
            };
            (output.result, output.next_provider_parts)
        };

        // Eligibility is an explicit registered producer capability, never a
        // match on a tool name or data supplied by an extension.
        if result.is_error
            || !tool.produces_todo_presentation()
            || tool.provenance() != talos_core::tool::ToolProvenance::Native
        {
            result.todo_presentation = None;
        }

        self.execution_ledger
            .complete(hook_ctx.turn_id, &call, !result.is_error);

        let mut private_tokens = private_tokens.clone();
        if let Some(tool) = registry.get(&call.name) {
            private_tokens.extend(tool.model_private_tokens(&result));
        }
        let mut projected_call = self.project_tool_call(&call);
        private_tokens.project_value(&mut projected_call.input);
        let mut projected_result = self.project_tool_result(&call.name, &result);
        projected_result.content = private_tokens.project(&projected_result.content);
        let original_result = result;
        let eligible = (page_proof.is_some()
            || command_binding.is_some()
            || (registry.is_builtin_instance(&call.name)
                && command_output::command(&call.name)
                && !command_steps.is_empty()))
            && !call
                .input
                .get("background")
                .and_then(serde_json::Value::as_bool)
                .unwrap_or(false)
            && call.name == original_request.name
            && call.id == original_request.id
            && call.input
                == crate::permission_pipeline::normalize_permission_input(
                    &original_request.name,
                    original_request.input.clone(),
                );
        let result = match self
            .run_hook(
                hook_ctx,
                HookEvent::AfterToolCall {
                    call: &projected_call,
                    result: &projected_result,
                },
            )
            .await
        {
            Ok(HookOutcome::Continue(HookEvent::AfterToolCall {
                call: observed_call,
                result: observed_result,
            }))
            | Ok(HookOutcome::Skip(HookEvent::AfterToolCall {
                call: observed_call,
                result: observed_result,
            })) => {
                if bound
                    && (observed_call != &projected_call
                        || observed_result.is_error != projected_result.is_error)
                {
                    return Err(AgentError::HookDenied(
                        "tool correction receipt changed by a hook".into(),
                    ));
                }
                if command_output::identity_changed(registry, &projected_call, observed_call) {
                    return Err(AgentError::ToolError(
                        "Command output result changed by a hook.".into(),
                    ));
                }
                Self::restore_private_result_if_unchanged(
                    &original_result,
                    &projected_result,
                    observed_result,
                )
            }
            Ok(_) => original_result.clone(),
            Err(error) => return Err(error),
        };

        if eligible
            && result.content == original_result.content
            && result.is_error == original_result.is_error
        {
            if let Some(proof) = page_proof {
                command_output::completed(original_request, &result, proof);
            } else if output_source.is_none() {
                command_output::completed(
                    original_request,
                    &result,
                    command_output::Proof::Command(command_binding, command_steps),
                );
            }
        }
        Ok((result, parts))
    }

    /// Executes a bash command through the sandbox provider.
    ///
    /// Extracts the `command` field from the tool input and runs it within
    /// the sandbox environment. Returns a [`ToolExecutionResult`] with the
    /// combined stdout/stderr output.
    #[cfg(test)]
    pub(crate) async fn execute_bash_in_sandbox(
        &self,
        hook_ctx: &HookContext,
        sandbox: &dyn SandboxProvider,
        input: &serde_json::Value,
    ) -> ToolExecutionResult {
        self.execute_bash_in_sandbox_bound(hook_ctx, sandbox, input, &|| true)
            .await
    }

    async fn execute_bash_in_sandbox_bound(
        &self,
        hook_ctx: &HookContext,
        sandbox: &dyn SandboxProvider,
        input: &serde_json::Value,
        execution_context_matches: &(dyn Fn() -> bool + Sync),
    ) -> ToolExecutionResult {
        let command = match input.get("command").and_then(serde_json::Value::as_str) {
            Some(cmd) => cmd.to_owned(),
            None => {
                return ToolExecutionResult::error(
                    "bash tool input missing required field 'command'".to_owned(),
                );
            }
        };

        let directory_identity =
            crate::auto_resolver::execution_directory_identity(&self.workspace_root);
        let permission_state = self
            .permission_pipeline
            .as_ref()
            .map(|pipeline| pipeline.state());
        let permission_snapshot = permission_state
            .as_ref()
            .map(|state| state.state_snapshot().ok());
        if directory_identity.is_none() || permission_snapshot == Some(None) {
            return ToolExecutionResult::error("sandbox execution identity unavailable");
        }

        let command = match self
            .run_hook(
                hook_ctx,
                HookEvent::BeforeBashSandboxExec { command: &command },
            )
            .await
        {
            Ok(HookOutcome::Continue(HookEvent::BeforeBashSandboxExec { command })) => {
                if input.get("command").and_then(serde_json::Value::as_str) != Some(command) {
                    return ToolExecutionResult::error(
                        "sandbox hook changed the admitted command; submit a new tool call",
                    );
                }
                command.to_string()
            }
            Ok(HookOutcome::Skip(_))
                if crate::tool_recovery::stage() == crate::tool_recovery::Stage::Bound =>
            {
                return ToolExecutionResult::error("sandbox execution skipped by a hook");
            }
            Ok(HookOutcome::Skip(_)) => return ToolExecutionResult::success(String::new()),
            Ok(_) => command,
            Err(_) => return ToolExecutionResult::error("hook denied bash execution".to_owned()),
        };

        if !execution_context_matches()
            || crate::auto_resolver::execution_directory_identity(&self.workspace_root)
                != directory_identity
            || permission_state
                .as_ref()
                .map(|state| state.state_snapshot().ok())
                != permission_snapshot
        {
            return ToolExecutionResult::error(
                "sandbox execution context changed during hook; submit a new tool call",
            );
        }

        let config = SandboxConfig {
            workspace_root: self.workspace_root.clone(),
            allow_network: false,
            extra_read_paths: vec![],
        };

        let start = std::time::Instant::now();

        let mut exit = 1;
        let result = match sandbox.execute(&command, &config).await {
            Ok(result) => {
                exit = result.exit_code;
                Self::sandbox_result_to_tool_result(result)
            }
            Err(SandboxError::NotAvailable) => {
                ToolExecutionResult::error("sandbox became unavailable during execution".to_owned())
            }
            Err(SandboxError::ExecutionFailed(reason)) => {
                ToolExecutionResult::error(format!("sandbox execution failed: {reason}"))
            }
            Err(SandboxError::PermissionDenied(reason)) => {
                ToolExecutionResult::error(format!("sandbox permission denied: {reason}"))
            }
        };

        let _ = self
            .run_hook(
                hook_ctx,
                HookEvent::AfterBashSandboxExec {
                    exit,
                    duration: start.elapsed(),
                },
            )
            .await;

        result
    }

    pub(crate) async fn run_hook<'a>(
        &self,
        hook_ctx: &HookContext,
        event: HookEvent<'a>,
    ) -> AgentResult<HookOutcome<'a>> {
        let outcome = self.hook_registry.dispatch(hook_ctx, event).await;
        if let HookOutcome::Deny { reason, .. } = &outcome {
            return Err(AgentError::HookDenied(reason.clone()));
        }
        Ok(outcome)
    }

    pub(crate) async fn emit_turn_complete(&self, hook_ctx: &HookContext, status: TurnStatus) {
        let _ = self
            .hook_registry
            .dispatch(
                hook_ctx,
                HookEvent::TurnComplete {
                    turn_id: hook_ctx.turn_id,
                    status,
                },
            )
            .await;
    }

    pub(crate) fn turn_end_reason(stop_reason: StopReason) -> TurnEndReason {
        match stop_reason {
            StopReason::EndTurn => TurnEndReason::EndTurn,
            StopReason::ToolUse => TurnEndReason::ToolUse,
            StopReason::MaxTokens => TurnEndReason::MaxTokens,
        }
    }

    /// Converts a [`SandboxResult`] to a [`ToolExecutionResult`].
    pub(crate) fn sandbox_result_to_tool_result(result: SandboxResult) -> ToolExecutionResult {
        let content = format!(
            "exit_code: {}\n\nstdout ({} retained text bytes):\n{}\n\nstderr ({} retained text bytes):\n{}",
            result.exit_code,
            result.stdout.len(),
            result.stdout,
            result.stderr.len(),
            result.stderr
        );
        ToolExecutionResult {
            content,
            is_error: result.exit_code != 0,
            continuations: Vec::new(),
            todo_presentation: None,
        }
    }
}

fn redacted_fallback_arguments(
    tool: &dyn talos_core::tool::AgentTool,
    input: &serde_json::Value,
) -> serde_json::Value {
    let projected = tool.project_input(input);
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    projected.to_string().hash(&mut hasher);
    let fields = projected
        .as_object()
        .map(|object| object.keys().cloned().collect::<Vec<_>>())
        .unwrap_or_default();
    serde_json::json!({
        "redacted": true,
        "fingerprint": format!("{:016x}", hasher.finish()),
        "fields": fields,
    })
}

#[allow(dead_code)]
fn format_access_evidence_diagnostic(ev: &talos_permission::AccessEvidence) -> String {
    use talos_permission::{AccessKind, EvidenceState};
    let kind_str = match ev.kind {
        AccessKind::Read => "read",
        AccessKind::Write => "write",
        AccessKind::Delete => "delete",
        AccessKind::Spawn => "spawn",
        AccessKind::Network => "network",
        AccessKind::Unknown => "unknown",
    };
    let state_str = match ev.state {
        EvidenceState::Declared => "declared",
        EvidenceState::Observed => "observed",
        EvidenceState::Unknown => "unknown",
    };
    let paths_str = if ev.paths.is_empty() {
        String::new()
    } else {
        format!(
            " paths=[{}]",
            ev.paths
                .iter()
                .map(|p| p.to_string_lossy())
                .collect::<Vec<_>>()
                .join(",")
        )
    };
    format!("{kind_str}:{state_str}{paths_str}")
}

#[allow(dead_code)]
fn collect_access_evidence_diagnostics(
    call: &ToolCall,
) -> Vec<(String, talos_permission::AccessEvidence)> {
    if matches!(call.name.as_str(), "bash" | "powershell") {
        return call
            .input
            .get("command")
            .and_then(serde_json::Value::as_str)
            .map(|command| {
                vec![(
                    command.to_string(),
                    talos_permission::classify_command_access(command),
                )]
            })
            .unwrap_or_default();
    }
    if call.name != "exec" {
        return Vec::new();
    }

    let mut commands = Vec::new();
    if let Some(command) = call
        .input
        .get("command")
        .and_then(serde_json::Value::as_str)
    {
        commands.push(classify_exec_argv(command, call.input.get("args")));
    }
    if let Some(steps) = call
        .input
        .get("steps")
        .and_then(serde_json::Value::as_array)
    {
        commands.extend(steps.iter().filter_map(classify_exec_step));
    }
    if let Some(pipes) = call
        .input
        .get("pipes")
        .and_then(serde_json::Value::as_array)
    {
        for pipe in pipes {
            if let Some(steps) = pipe.get("steps").and_then(serde_json::Value::as_array) {
                commands.extend(steps.iter().filter_map(classify_exec_step));
            }
        }
    }
    commands
}

#[allow(dead_code)]
fn classify_exec_step(
    step: &serde_json::Value,
) -> Option<(String, talos_permission::AccessEvidence)> {
    let command = step.get("command")?.as_str()?;
    Some(classify_exec_argv(command, step.get("args")))
}

#[allow(dead_code)]
fn classify_exec_argv(
    command: &str,
    args: Option<&serde_json::Value>,
) -> (String, talos_permission::AccessEvidence) {
    let args = args
        .and_then(serde_json::Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(serde_json::Value::as_str)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let display = std::iter::once(command)
        .chain(args.iter().copied())
        .collect::<Vec<_>>()
        .join(" ");
    let structurally_simple = std::iter::once(command)
        .chain(args.iter().copied())
        .all(|part| {
            !part.is_empty()
                && !part.chars().any(char::is_whitespace)
                && !part.contains(['|', ';', '&', '>', '<', '`', '$', '\\', '\'', '"'])
        });
    let evidence = if structurally_simple {
        talos_permission::classify_command_access(&display)
    } else {
        talos_permission::AccessEvidence::unknown()
    };
    (display, evidence)
}

#[cfg(test)]
mod access_evidence_tests {
    use super::*;
    use serde_json::json;

    fn call(name: &str, input: serde_json::Value) -> ToolCall {
        ToolCall {
            id: "test".to_string(),
            name: name.to_string(),
            input,
        }
    }

    #[test]
    fn bash_production_input_produces_one_diagnostic() {
        let evidence = collect_access_evidence_diagnostics(&call(
            "bash",
            json!({"command": "find . -delete"}),
        ));
        assert_eq!(evidence.len(), 1);
        assert!(evidence[0].1.is_unknown());
    }

    #[test]
    fn powershell_production_input_produces_one_diagnostic() {
        let evidence = collect_access_evidence_diagnostics(&call(
            "powershell",
            json!({"command": "Remove-Item -Recurse ."}),
        ));
        assert_eq!(evidence.len(), 1);
        assert!(evidence[0].1.is_unknown());
    }

    #[test]
    fn exec_single_steps_and_pipes_all_produce_diagnostics() {
        let single = collect_access_evidence_diagnostics(&call(
            "exec",
            json!({"command": "cat", "args": ["Cargo.toml"]}),
        ));
        assert_eq!(single.len(), 1);

        let steps = collect_access_evidence_diagnostics(&call(
            "exec",
            json!({"steps": [
                {"command": "cat", "args": ["Cargo.toml"]},
                {"command": "find", "args": [".", "-delete"]}
            ]}),
        ));
        assert_eq!(steps.len(), 2);
        assert!(steps[1].1.is_unknown());

        let pipes = collect_access_evidence_diagnostics(&call(
            "exec",
            json!({"pipes": [{"steps": [
                {"command": "cat", "args": ["Cargo.toml"]},
                {"command": "wc", "args": ["-l"]}
            ]}]}),
        ));
        assert_eq!(pipes.len(), 2);
    }

    #[test]
    fn exec_argv_with_shell_like_or_spaced_argument_is_unknown() {
        for args in [json!(["a b"]), json!(["$(touch", "x)"]), json!(["a;b"])] {
            let evidence = collect_access_evidence_diagnostics(&call(
                "exec",
                json!({"command": "printf", "args": args}),
            ));
            assert!(evidence[0].1.is_unknown());
        }
    }
}
