//! Talos agent — core orchestration logic and the agent turn loop.
//!
//! The agent manages a conversation turn with an LLM provider, executing tool
//! calls when the model requests them and feeding results back until a final
//! text response is produced.
//!
//! # Security Pipeline
//!
//! Every tool call goes through a security pipeline:
//! 1. **Permission pipeline** — the Agent normalizes, evaluates, resolves and
//!    admits the exact request through [`permission_pipeline::PermissionPipeline`]
//! 2. **Final permission hook** — the admitted Allow or final Deny gates execution
//! 3. **Sandbox execution** — bash tools run through the sandbox when available
//! 4. **Execute** — the tool receives the admitted authorization
//! 5. **Retry on denial** — denied calls return an error result
//!
//! The `Ask` decision defaults to `Deny` at the agent level. Both the CLI layer
//! and an embedded runtime may bridge `Ask` to an interactive approval handler;
//! with no approval handler configured, `Ask` still fails closed (`Deny`).
//!
//! # Support Boundary
//!
//! This crate owns the **turn-loop implementation**. It may be published to
//! crates.io only to satisfy the `talos-runtime` dependency closure under
//! [ADR-052](../../docs/decisions/052-sdk-publication-and-composition-boundary.md)
//! (route A). It is **not** a recommended or supported SDK entrypoint.
//!
//! - Embedders should use `talos_runtime::RuntimeBuilder` (in the `talos-runtime`
//!   facade crate) to construct a safe runtime that wraps permission, approval,
//!   and sandbox policy.
//! - Direct users of `talos-agent` bypass that wrapping and are themselves
//!   responsible for installing equivalent permission rules, an approval
//!   handler, and a sandbox policy.
//! - Its public constructors and configuration methods are NOT covered by the
//!   runtime SDK contract and may change more frequently than the facade
//!   surface during the pre-1.0 period.
//!
//! See `docs/reference/RUNTIME-SDK-CONTRACT.md` for the supported embedding
//! surface.

mod background_completion;
mod background_consumption;
mod background_jobs;
pub(crate) mod bounded_model;
mod checkpoint_history;
mod checkpoint_tools;
mod command_output;
pub mod compaction;
pub mod compression;
mod execution_ledger;
mod prepared_execution;
mod process_tool;
pub mod token;
mod tool_output;
mod tool_recovery;
mod transient_text;

use std::collections::HashMap;
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;

pub mod auto_resolver;
pub mod caching;
mod checkpoint_attempts;
mod checkpoint_context;
mod checkpoint_coverage;
mod checkpoint_manual;
mod checkpoint_progress;
mod checkpoint_projection;
mod checkpoint_request;
mod configuration;
pub mod context;
pub mod evaluator;
mod helpers;
pub mod permission_pipeline;

tokio::task_local! {
    static NOTEBOOK_TURN: (String, Vec<String>);
    static NOTEBOOK_PREPARATION: ();
}

/// Current-turn user text for the trusted notebook, unavailable to observers outside dispatch.
/// Excludes earlier history, system messages, tool replies and provider-generated text.
pub fn notebook_submission() -> Option<(String, Vec<String>)> {
    NOTEBOOK_PREPARATION.try_with(|()| ()).ok()?;
    let id = permission_pipeline::REVIEW_CALL_ID
        .try_with(Clone::clone)
        .ok()?;
    if id.is_empty() {
        return None;
    }
    NOTEBOOK_TURN
        .try_with(|(submission, items)| {
            (
                format!("{}:{submission}{id}", submission.len()),
                items.clone(),
            )
        })
        .ok()
}
mod computer_task;
mod persistence_snapshot;
mod private_replay;
pub mod prompt;
mod repetition;
mod request_plan;
mod scheduler;
pub mod session;
mod tool_cleanup;
mod tool_execution;
mod tool_failures;

pub use scheduler::{
    PendingSchedulerActor, create_delay_tool_and_scheduler, create_scheduler_tools,
};

use talos_core::message::{
    AgentEvent, AssistantReasoning, Message, MessageToolResult, ReasoningBlock, StopReason,
    ToolCall,
};
use talos_core::provider::{LanguageModel, ProviderError, ProviderInvocationEvent};
use talos_core::tool::{
    ProtocolFailureDisposition, classify_protocol_failure, parse_recovery_decision,
};
use talos_core::tool::{ToolPresentationPolicy, ToolProvenance, ToolRegistry};
use talos_plugin::{HookContext, HookEvent, HookOutcome, HookRegistry, TurnId, TurnStatus};
use talos_sandbox::SandboxProvider;
use thiserror::Error;
use tokio::sync::mpsc;

use crate::configuration::describe_presented_tools;

pub use command_output::CommandOutputStorage;
pub use compression::{CompressionMetrics, RetrievalMetrics};
pub use prompt::{ActivatedSkillContext, ContextFile, SystemPromptBuilder, ToolDescription};
pub(crate) use request_plan::PreparedSessionTurn;

/// Identifies only the prompt inserted by this turn, independently of host
/// headings, prior system messages and provider cache eligibility.
pub(crate) struct TurnPrompt {
    index: usize,
    prefix_len: usize,
    protocol: talos_core::tool::ToolProtocol,
}

pub(crate) struct SubmittedCheckpoint {
    pub(crate) payload: String,
    pub(crate) source: crate::compaction::HistorySource,
    pub(crate) covered_end: usize,
}

impl SubmittedCheckpoint {
    async fn matches_source(
        &self,
        current: &crate::compaction::HistorySource,
        message_count: usize,
        deadline: tokio::time::Instant,
    ) -> bool {
        if self.covered_end == 0 || self.covered_end > message_count {
            return false;
        }
        for index in 0..self.covered_end {
            tokio::task::yield_now().await;
            if tokio::time::Instant::now() >= deadline || !self.source.same_entry(current, index) {
                return false;
            }
        }
        true
    }
}

pub(crate) struct BoundaryCompactJob {
    pub(crate) submitted_checkpoint: Option<SubmittedCheckpoint>,
    pub(crate) measurement: Arc<std::sync::Mutex<Option<u32>>>,
    pub(crate) result: tokio::sync::oneshot::Sender<checkpoint_manual::ManualCheckpointResult>,
}

pub(crate) struct ModelBoundarySubmission {
    pub(crate) authority: Option<checkpoint_tools::PermissionLease>,
    pub(crate) checkpoint: SubmittedCheckpoint,
    pub(crate) receipt: tokio::sync::oneshot::Sender<talos_core::session::CompactOutcome>,
}

pub(crate) enum AgentActorRequest {
    Boundary(SteeringBoundaryRequest),
    AdmitModel {
        submission: ModelBoundarySubmission,
        response: tokio::sync::oneshot::Sender<Result<u64, talos_core::session::CompactOutcome>>,
    },
}

pub(crate) struct SteeringBoundaryRequest {
    pub(crate) submitted: Option<ModelBoundarySubmission>,
    pub(crate) compact: tokio::sync::oneshot::Sender<Option<BoundaryCompactJob>>,
    pub(crate) response: tokio::sync::oneshot::Sender<Option<SteeringBoundaryBatch>>,
}

pub(crate) struct SteeringBoundaryBatch {
    pub(crate) submission_id: String,
    pub(crate) items: Vec<talos_core::session::SubmissionItem>,
}

pub(crate) struct SteeringBoundaryAcknowledgement {
    pub(crate) submission_id: String,
    pub(crate) projected: tokio::sync::oneshot::Sender<()>,
}

/// Maximum number of concurrent read-only tool executions.
const MAX_CONCURRENT_READ_ONLY: usize = 10;

fn should_compress_shell_output(tool_name: &str) -> bool {
    matches!(tool_name, "bash" | "powershell")
}

/// Shared admission contract for one complete Provider request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RequestBudgetSpec {
    /// Exact output token limit requested in the Provider body.
    pub requested_output_tokens: u32,
    /// Conservative margin applied to approximate text/tool/image input cost.
    pub input_safety_margin_bps: u16,
    /// Fixed parser/protocol overhead added after the proportional margin.
    pub fixed_overhead_tokens: u32,
}

impl RequestBudgetSpec {
    #[must_use]
    pub const fn new(requested_output_tokens: u32) -> Self {
        Self {
            requested_output_tokens,
            input_safety_margin_bps: 2_500,
            fixed_overhead_tokens: 256,
        }
    }
}

impl Default for RequestBudgetSpec {
    fn default() -> Self {
        Self::new(4096)
    }
}

#[derive(Debug, Clone)]
struct PendingToolCall {
    call: ToolCall,
    provenance: ToolProvenance,
}

/// Errors that can occur during agent execution.
#[derive(Debug, Error)]
pub enum AgentError {
    /// An error from the underlying LLM provider.
    #[error("provider error: {0}")]
    ProviderError(#[from] ProviderError),

    /// The turn was cancelled via [`CancellationToken`].
    #[error("turn cancelled")]
    Cancelled,

    /// An unexpected event sequence was received.
    #[error("unexpected event: {0}")]
    UnexpectedEvent(String),

    /// A tool-related error occurred (lookup failure, execution panic, etc.).
    #[error("tool error: {0}")]
    ToolError(String),

    /// Retained for compatibility. The default agent has no per-turn tool count limit.
    #[error("turn tool call budget exceeded")]
    TurnBudgetExceeded,

    /// The next provider request would exceed the configured model context.
    #[error(
        "request context budget exceeded: estimated {estimated} tokens, limit {limit}. Safe recovery could not fit the request. Reduce input, attachments or the output reserve, or use a larger context window."
    )]
    ContextBudgetExceeded {
        /// Estimated request tokens, including tool definitions and output reserve.
        estimated: u32,
        /// Configured model context limit.
        limit: u32,
    },

    /// A potential doom loop was detected — the same tool was called with
    /// identical arguments consecutively in a single turn.
    #[error("doom loop detected: {0}")]
    DoomLoopDetected(String),

    /// A hook denied the current operation.
    #[error("hook denied operation: {0}")]
    HookDenied(String),
}

/// Result alias for agent operations.
pub type AgentResult<T> = Result<T, AgentError>;

/// Controls what happens when a configured sandbox is unavailable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SandboxFallbackPolicy {
    /// Reject the invocation when isolation is unavailable.
    #[default]
    Deny,
    /// Ask a dedicated fallback handler for a one-invocation approval.
    Ask,
    /// Continue without isolation after permission has already allowed the tool.
    AllowUnsandboxed,
}

/// A redacted, typed request for a sandbox fallback decision.
#[derive(Debug, Clone, PartialEq)]
pub struct SandboxFallbackContext {
    /// The tool requiring the fallback.
    pub tool_name: String,
    /// Observer-safe tool input for the approval surface.
    pub arguments: serde_json::Value,
    /// Stable summary fields for display or audit projection.
    pub summary_fields: Vec<String>,
}

/// A dedicated sandbox fallback decision. It intentionally has no permanent
/// or reusable approval variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SandboxFallbackDecision {
    /// Approve only the current invocation.
    ApproveOnce,
    /// Reject the fallback.
    Deny,
}

/// Resolves typed sandbox fallback requests independently of normal tool
/// permission approval.
#[async_trait::async_trait]
pub trait SandboxFallbackHandler: Send + Sync {
    /// Decides whether this one fallback invocation may proceed.
    async fn request_fallback(&self, context: SandboxFallbackContext) -> SandboxFallbackDecision;
}

// Callback type for bounded session todo prompt injection.
type TodoSectionProviderCallback = dyn Fn() -> Option<String> + Send + Sync;

/// The agent orchestrates a conversation turn: takes a user message, calls the
/// LLM provider, streams events, executes tool calls when requested, and feeds
/// results back until a final text response is produced.
///
/// # Security Pipeline
///
/// When a permission engine is configured, every tool call is evaluated before
/// execution. Denied calls return an error result without invoking the tool.
/// The `Ask` decision defaults to `Deny` at the agent level.
///
/// When a sandbox is configured, bash tool calls are executed within the
/// sandbox environment. If the sandbox is unavailable, the configured
/// [`SandboxFallbackPolicy`] decides whether the invocation is denied or may
/// continue through an explicitly approved unsandboxed path.
///
/// # Example
///
/// ```no_run
/// use talos_agent::Agent;
/// use talos_core::tool::ToolRegistry;
/// use std::sync::Arc;
/// # use talos_core::provider::{LanguageModel, ProviderResult, Receiver};
/// # use talos_core::message::{AgentEvent, Message};
/// # struct MyModel;
/// # #[async_trait::async_trait]
/// # impl LanguageModel for MyModel {
/// #     async fn stream(&self, _: &[Message]) -> ProviderResult<Receiver<AgentEvent>> { unimplemented!() }
/// # }
/// # async fn example() {
/// let provider: Arc<dyn LanguageModel> = Arc::new(MyModel);
/// let tools = ToolRegistry::new();
/// let agent = Agent::new(provider, tools);
/// let response = agent.run("Hello!".into()).await.unwrap();
/// # }
/// ```
pub struct Agent {
    provider: Arc<dyn LanguageModel>,
    tool_protocol: talos_core::tool::ToolProtocol,
    tools: ToolRegistry,
    /// Agent-owned permission pipeline used by migrated composition roots.
    permission_pipeline: Option<Arc<permission_pipeline::PermissionPipeline>>,
    /// Total budget for permission hooks, resolution, and admission.
    permission_deadline: std::time::Duration,
    /// Optional sandbox provider for bash tool execution.
    sandbox: Option<Arc<dyn SandboxProvider>>,
    /// Policy used only when a configured sandbox reports unavailable.
    sandbox_fallback_policy: SandboxFallbackPolicy,
    /// Dedicated handler for one-shot sandbox fallback approval.
    sandbox_fallback_handler: Option<Arc<dyn SandboxFallbackHandler>>,
    /// Workspace root directory, used for sandbox configuration.
    workspace_root: PathBuf,
    /// Builder for assembling the system prompt.
    prompt_builder: SystemPromptBuilder,
    /// Per-agent lifecycle hook registry.
    hook_registry: Arc<HookRegistry>,
    /// Workspace context (AGENTS.md, history summary) for Context message.
    workspace_context: Option<String>,
    /// Cached tool definitions for native API calls.
    tool_definitions: Vec<talos_core::provider::ToolDefinition>,
    /// Names of tools currently presented to the provider.
    presented_tool_names: HashSet<String>,
    /// Whether execution is restricted to provider-presented tools.
    enforce_tool_presentation_policy: bool,
    /// Current model-facing tool presentation policy.
    tool_presentation_policy: ToolPresentationPolicy,
    /// Cached stable prefix (Identity + Tools + Skills) computed once and
    /// reused across turns. Invalidated when tools, skills, or identity change.
    cached_stable_prefix: std::sync::Mutex<Option<String>>,
    /// Optional provider callback for injecting bounded active session todos.
    todo_section_provider: Option<Arc<TodoSectionProviderCallback>>,
    /// Config provider key for reasoning origin stamping and replay gating.
    provider_key: Option<String>,
    /// Model id for reasoning origin stamping and replay gating.
    model_id: Option<String>,
    /// Whether to replay reasoning in request history (ADR-034 replay policy).
    replay_reasoning: bool,
    /// When true, bash tool output exceeding the line threshold is compressed
    /// before entering model context. Default: false.
    bash_compression_enabled: bool,
    tool_output_threshold: usize,
    command_output_storage: CommandOutputStorage,
    tool_failure_threshold: std::num::NonZeroU32,
    /// Whether the active model supports image input. When false, the
    /// `read_image` tool is registered but not presented to the model
    /// (ADR-051 / I154 capability gate).
    image_input_supported: bool,
    /// Exact output reserve and conservative input-estimation policy.
    request_budget_spec: RequestBudgetSpec,
    checkpoint_session: std::sync::RwLock<Option<talos_session::Session>>,
    checkpoint_sequence: std::sync::atomic::AtomicU64,
    checkpoint_attempts: std::sync::Mutex<checkpoint_attempts::CheckpointAttempts>,
    checkpoint_projection_state:
        std::sync::Mutex<Option<checkpoint_projection::CheckpointProjection>>,
    checkpoint_result_receipts:
        std::sync::Mutex<std::collections::VecDeque<checkpoint_context::ResultReceipt>>,
    background_jobs: Option<Arc<dyn talos_core::background_job::BackgroundJobHost>>,
    /// Per-agent cache for endpoint/model protocol capability evidence.
    protocol_capability_cache: talos_core::tool::ProtocolCapabilityCache,
    /// Per-turn custody ledger preventing replay after ambiguous execution.
    execution_ledger: execution_ledger::ExecutionLedger,
    computer_session: uuid::Uuid,
    tool_cleanup: tool_cleanup::ToolCleanup,
}
impl Agent {
    async fn assess_protocol_recovery(
        &self,
        turn_id: TurnId,
        protocol: talos_core::tool::ToolProtocol,
        error: &str,
        event_tx: &Option<mpsc::UnboundedSender<AgentEvent>>,
    ) -> Option<ProtocolFailureDisposition> {
        let prompt = vec![
            Message::System {
                content: "You are a protocol recovery assessor. Return exactly one token: correction, fallback, stop, or human-review. Choose correction only when the same protocol request can be safely corrected; choose fallback only when a compatibility text protocol is explicitly appropriate. Never infer permission to execute tools.".to_owned(),
                cache_markers: Vec::new(),
            },
            Message::User {
                content: format!(
                    "Classify this sanitized provider protocol failure. protocol={protocol:?}; error={}",
                    sanitize_protocol_error_text(error),
                ),
            },
        ];
        let context = crate::bounded_model::BoundedDecisionContext::new(
            format!("protocol-recovery:{turn_id:?}"),
            "protocol-recovery",
        );
        let decision = crate::bounded_model::invoke_text_with_context(
            self.provider.as_ref(),
            &prompt,
            &context,
            std::time::Duration::from_secs(5),
            96,
            tokio_util::sync::CancellationToken::new(),
        )
        .await;
        let decision = match decision {
            crate::bounded_model::BoundedDecision::Decision(raw) => parse_recovery_decision(&raw),
            crate::bounded_model::BoundedDecision::Abstain(_)
            | crate::bounded_model::BoundedDecision::Failure(_) => None,
        };
        let label = match decision {
            Some(ProtocolFailureDisposition::Correct) => "correction",
            Some(ProtocolFailureDisposition::Fallback) => "fallback",
            Some(ProtocolFailureDisposition::Stop) => "stop",
            Some(ProtocolFailureDisposition::HumanReview) | None => "human-review",
        };
        if let Some(tx) = event_tx {
            let _ = tx.send(AgentEvent::Error {
                message: format!("protocol recovery: model consulted (decision: {label})"),
            });
        }
        decision
    }

    pub(crate) fn set_background_job_host(
        &mut self,
        host: Arc<dyn talos_core::background_job::BackgroundJobHost>,
    ) {
        self.background_jobs = Some(host);
    }

    /// Enable stable model checkpoint/discovery tools for an Actor-hosted Agent.
    ///
    /// Checkpoint admission requires the Actor and a permission pipeline. History
    /// search/detail require host-prepared durable storage and a discovered snapshot.
    /// Unsupported storage and standalone execution fail closed. Search supports
    /// opaque cursor pages, including discovery beyond compaction source bounds.
    /// Explicit opt-in for standalone Agent hosts; RuntimeBuilder enables these tools.
    pub fn enable_model_checkpoint_tools(
        &mut self,
    ) -> Result<(), talos_core::tool::ToolRegistrationError> {
        self.tools.register_builtin_contributions([
            talos_core::tool::ToolContribution::new(
                talos_core::tool::ToolContributionSource::new("talos-agent:checkpoint"),
                Arc::new(crate::checkpoint_tools::CompactContextTool),
            ),
            talos_core::tool::ToolContribution::new(
                talos_core::tool::ToolContributionSource::new("talos-agent:history"),
                Arc::new(crate::checkpoint_tools::HistorySearchTool),
            ),
        ])?;
        self.refresh_presented_tools(&[]);
        Ok(())
    }

    pub(crate) fn register_process_tool(
        &mut self,
        supervisor: crate::background_jobs::BackgroundJobSupervisor,
    ) {
        let process = Arc::new(crate::process_tool::ProcessTool::new(supervisor));
        if self
            .tools
            .register_builtin_contributions([talos_core::tool::ToolContribution::new(
                talos_core::tool::ToolContributionSource::new("talos-agent:session-process"),
                process.clone(),
            )])
            .is_err()
        {
            // Preserve historical replacement behavior without upgrading a conflicting
            // registration to trusted Auto evidence.
            self.tools.register(process);
        }
        self.refresh_presented_tools(&[]);
    }

    pub fn provider(&self) -> &dyn LanguageModel {
        self.provider.as_ref()
    }

    /// Runs a single turn with the given user message and returns the complete
    /// assistant response.
    ///
    /// If the model emits tool calls during the turn, they are executed and
    /// results are fed back until the model produces a final text response.
    /// There is no cumulative tool count limit. After 20 consecutive successes
    /// with the same tool and arguments, the next identical call pauses the turn.
    /// A different request restarts the count. Completed results stay in history.
    pub async fn run(&self, user_message: String) -> AgentResult<String> {
        let (result, _) = self.run_inner(user_message, vec![], None, None).await;
        result
    }

    /// Runs a single turn with streaming events forwarded to the given
    /// unbounded mpsc channel.
    ///
    /// This method behaves like [`Agent::run`] but also sends every
    /// [`AgentEvent`] to `event_tx`, allowing external consumers to receive
    /// real-time updates (e.g., for UI streaming).
    ///
    /// # Arguments
    ///
    /// * `user_message` — The current user message for this turn.
    /// * `history` — Prior conversation messages to include before the user message.
    /// * `event_tx` — Channel for streaming agent events.
    ///
    /// # Errors
    ///
    /// Returns the same errors as [`Agent::run`].
    pub async fn run_streaming(
        &self,
        user_message: String,
        history: Vec<Message>,
        event_tx: mpsc::UnboundedSender<AgentEvent>,
    ) -> AgentResult<(String, Vec<Message>)> {
        let (result, messages) = self
            .run_inner(user_message, history, Some(event_tx), None)
            .await;
        result.map(|text| (text, messages))
    }

    /// Like [`run_streaming`] but returns partial messages even on error,
    /// enabling the session layer to persist valid completed tool exchanges
    /// across provider failures (SESSION-006 / I135).
    ///
    /// The returned messages are always the normalized slice from
    /// `persist_start..` — i.e., the user message and any completed
    /// assistant/tool messages. On error, this may contain a valid prefix
    /// of completed exchanges that should be persisted; incomplete streamed
    /// assistant fragments are never included.
    #[allow(dead_code)]
    pub(crate) async fn run_for_session_turn(
        &self,
        user_message: String,
        history: Vec<Message>,
        event_tx: mpsc::UnboundedSender<AgentEvent>,
    ) -> (AgentResult<String>, Vec<Message>) {
        self.run_inner(user_message, history, Some(event_tx), None)
            .await
    }

    /// Session turn with multimodal content (MODEL-009-D/I152).
    /// Constructs `Message::Multimodal` instead of `Message::User`
    /// when image attachments are present.
    #[allow(dead_code)]
    pub(crate) async fn run_for_session_turn_multimodal(
        &self,
        user_message: String,
        attachments: Vec<talos_core::message::ContentPart>,
        history: Vec<Message>,
        event_tx: mpsc::UnboundedSender<AgentEvent>,
    ) -> (AgentResult<String>, Vec<Message>) {
        self.run_inner(
            user_message,
            history,
            Some(event_tx),
            if attachments.is_empty() {
                None
            } else {
                Some(attachments)
            },
        )
        .await
    }

    /// Estimates the initial provider request produced for a structured
    /// session submission, including dynamic prompt sections, workspace
    /// context, native tool definitions, multimodal inputs, and an output
    /// reserve. This remains a diagnostic estimate only; Session execution is
    /// authorized by the sealed plan returned from `prepare_session_turn`.
    #[allow(dead_code)]
    pub(crate) async fn estimate_session_request_tokens(
        &self,
        items: &[talos_core::session::SubmissionItem],
        history: Vec<Message>,
    ) -> AgentResult<u32> {
        let input_messages = Self::structured_session_inputs(items);
        let hook_ctx = HookContext::new(TurnId::new(), self.workspace_root.clone());
        let (_, tool_definitions, _) = describe_presented_tools(
            &self.tools,
            &self.tool_presentation_policy,
            self.image_input_supported,
        );
        let (messages, _, _) = self
            .build_provider_messages_with_protocol(
                input_messages,
                history,
                &hook_ctx,
                self.tool_protocol,
                &tool_definitions,
            )
            .await?;
        Ok(self.estimate_provider_request_tokens(&messages, &tool_definitions))
    }

    fn estimate_provider_request_tokens(
        &self,
        messages: &[Message],
        tool_definitions: &[talos_core::provider::ToolDefinition],
    ) -> u32 {
        self.with_request_reserves(Self::request_input_tokens(messages, tool_definitions))
    }

    fn request_input_tokens(
        messages: &[Message],
        tool_definitions: &[talos_core::provider::ToolDefinition],
    ) -> u32 {
        let tool_tokens = tool_definitions.iter().fold(0_u32, |total, definition| {
            total
                .saturating_add(crate::token::TokenEstimator::estimate_text(
                    &definition.name,
                ))
                .saturating_add(crate::token::TokenEstimator::estimate_text(
                    &definition.description,
                ))
                .saturating_add(crate::token::TokenEstimator::estimate_text(
                    &definition.parameters.to_string(),
                ))
        });
        crate::token::TokenEstimator::new()
            .estimate(messages)
            .saturating_add(tool_tokens)
    }

    fn with_request_reserves(&self, raw_input: u32) -> u32 {
        let proportional_margin = u64::from(raw_input)
            .saturating_mul(u64::from(self.request_budget_spec.input_safety_margin_bps))
            .div_ceil(10_000);
        raw_input
            .saturating_add(u32::try_from(proportional_margin).unwrap_or(u32::MAX))
            .saturating_add(self.request_budget_spec.fixed_overhead_tokens)
            .saturating_add(self.request_budget_spec.requested_output_tokens)
    }

    /// Builds a provider request preview without calling the provider.
    ///
    /// This is the explicit diagnostic API used by product layers that expose
    /// request-inspection commands. The normal turn loop treats all user
    /// messages literally and does not parse diagnostic magic strings.
    pub async fn preview_request(
        &self,
        user_message: String,
        history: Vec<Message>,
    ) -> AgentResult<Option<String>> {
        let turn_id = TurnId::new();
        let hook_ctx = HookContext::new(turn_id, self.workspace_root.clone());
        let (messages, _, _) = self
            .build_provider_messages(
                vec![Message::User {
                    content: user_message,
                }],
                history,
                &hook_ctx,
            )
            .await?;

        Ok(self.provider.request_preview(&messages).map(|preview| {
            let snapshot =
                serde_json::to_string_pretty(&preview).unwrap_or_else(|_| preview.to_string());
            format!("Request preview (no API call made):\n\n```json\n{snapshot}\n```")
        }))
    }

    async fn build_provider_messages(
        &self,
        input_messages: Vec<Message>,
        history: Vec<Message>,
        hook_ctx: &HookContext,
    ) -> AgentResult<(Vec<Message>, usize, TurnPrompt)> {
        let (_, definitions, _) = describe_presented_tools(
            &self.tools,
            &self.tool_presentation_policy,
            self.image_input_supported,
        );
        self.build_provider_messages_with_protocol(
            input_messages,
            history,
            hook_ctx,
            self.tool_protocol,
            &definitions,
        )
        .await
    }

    pub(crate) async fn build_provider_messages_with_protocol(
        &self,
        input_messages: Vec<Message>,
        history: Vec<Message>,
        hook_ctx: &HookContext,
        protocol: talos_core::tool::ToolProtocol,
        definitions: &[talos_core::provider::ToolDefinition],
    ) -> AgentResult<(Vec<Message>, usize, TurnPrompt)> {
        let (prompt_builder, reusable) = self.prompt_for_request(protocol, definitions);
        let stable_prefix = if !reusable {
            prompt_builder.build_stable_prefix()
        } else {
            let mut cache = self
                .cached_stable_prefix
                .lock()
                .expect("cache lock poisoned");
            match cache.as_ref() {
                Some(cached) => cached.clone(),
                None => {
                    let prefix = prompt_builder.build_stable_prefix();
                    *cache = Some(prefix.clone());
                    prefix
                }
            }
        };
        let stable_prefix_len = stable_prefix.len();
        let dynamic_suffix = prompt_builder.build_dynamic_suffix();
        let combined = if stable_prefix.is_empty() {
            dynamic_suffix
        } else if dynamic_suffix.is_empty() {
            stable_prefix
        } else {
            format!("{stable_prefix}\n{dynamic_suffix}")
        };

        let (system_prompt, cache_markers) = prompt_builder
            .build_with_hooks_from_prompt(
                self.hook_registry.as_ref(),
                hook_ctx,
                &combined,
                stable_prefix_len,
            )
            .await
            .map_err(AgentError::HookDenied)?;

        let mut messages = history;
        let prompt = TurnPrompt {
            index: messages.len(),
            prefix_len: stable_prefix_len,
            protocol,
        };
        messages.push(Message::System {
            content: system_prompt,
            cache_markers,
        });

        if let Some(ref context) = self.workspace_context
            && !context.is_empty()
        {
            messages.push(Message::Context {
                content: context.clone(),
            });
        }

        let persist_start = messages.len();

        messages.extend(input_messages);

        Ok((messages, persist_start, prompt))
    }

    /// Internal implementation shared by [`run`] and [`run_streaming`].
    ///
    /// Executes the full turn loop: user message → provider → tool calls →
    /// execute → tool results → provider → ... → final response.
    async fn run_inner(
        &self,
        user_message: String,
        history: Vec<Message>,
        event_tx: Option<mpsc::UnboundedSender<AgentEvent>>,
        attachments: Option<Vec<talos_core::message::ContentPart>>,
    ) -> (AgentResult<String>, Vec<Message>) {
        let input_messages = if let Some(atts) = attachments {
            let mut parts = Vec::with_capacity(atts.len() + 1);
            if !user_message.is_empty() {
                parts.push(talos_core::message::ContentPart::Text { text: user_message });
            }
            parts.extend(atts);
            vec![Message::Multimodal { parts }]
        } else {
            vec![Message::User {
                content: user_message,
            }]
        };
        self.run_inner_with_messages(input_messages, history, event_tx, None)
            .await
    }

    async fn run_inner_with_messages(
        &self,
        input_messages: Vec<Message>,
        history: Vec<Message>,
        event_tx: Option<mpsc::UnboundedSender<AgentEvent>>,
        request_context_limit: Option<u32>,
    ) -> (AgentResult<String>, Vec<Message>) {
        let prepared = match self
            .prepare_turn_start(input_messages, history, request_context_limit)
            .await
        {
            Ok(prepared) => prepared,
            Err(error) => {
                self.emit_budget_rejection(&error, event_tx.as_ref());
                return (Err(error), Vec::new());
            }
        };
        self.run_prepared_inner(prepared, event_tx, None, None, None)
            .await
    }

    async fn run_prepared_inner(
        &self,
        prepared: PreparedSessionTurn,
        event_tx: Option<mpsc::UnboundedSender<AgentEvent>>,
        snapshot_tx: Option<mpsc::UnboundedSender<persistence_snapshot::PersistenceSnapshot>>,
        boundary_tx: Option<mpsc::UnboundedSender<crate::AgentActorRequest>>,
        boundary_ack_tx: Option<mpsc::UnboundedSender<SteeringBoundaryAcknowledgement>>,
    ) -> (AgentResult<String>, Vec<Message>) {
        let checkpoint_execution = boundary_tx
            .clone()
            .filter(|_| self.tools.is_builtin_instance("compact_context"))
            .map(|sender| {
                checkpoint_tools::Execution::new(
                    sender,
                    self.permission_pipeline
                        .as_ref()
                        .map(|pipeline| pipeline.state()),
                )
            });
        let mut prepared = prepared;
        let original = std::mem::take(&mut prepared.notebook_input);
        let execution_id = uuid::Uuid::new_v4();
        let submission_id = prepared
            .notebook_submission_id
            .take()
            .unwrap_or_else(|| execution_id.to_string());
        let run = persistence_snapshot::RECOVERY_EXECUTION.scope(
            execution_id,
            self.run_prepared_inner_scoped(
                prepared,
                event_tx,
                snapshot_tx,
                boundary_tx,
                boundary_ack_tx,
            ),
        );
        let run =
            tool_recovery::STAGE.scope(std::cell::Cell::new(tool_recovery::Stage::Ordinary), run);
        let run = NOTEBOOK_TURN.scope((submission_id, original), run);
        let run = command_output::OUTPUTS
            .scope(command_output::Cache::new(self.command_output_storage), run);
        if let Some(execution) = checkpoint_execution {
            checkpoint_tools::EXECUTION.scope(execution, run).await
        } else {
            run.await
        }
    }

    async fn run_prepared_inner_scoped(
        &self,
        prepared: PreparedSessionTurn,
        event_tx: Option<mpsc::UnboundedSender<AgentEvent>>,
        snapshot_tx: Option<mpsc::UnboundedSender<persistence_snapshot::PersistenceSnapshot>>,
        boundary_tx: Option<mpsc::UnboundedSender<crate::AgentActorRequest>>,
        boundary_ack_tx: Option<mpsc::UnboundedSender<SteeringBoundaryAcknowledgement>>,
    ) -> (AgentResult<String>, Vec<Message>) {
        let PreparedSessionTurn {
            notebook_input: _,
            notebook_submission_id: _,
            hook_ctx,
            mut messages,
            persist_start,
            mut prompt,
            mut active_tool_presentation_policy,
            mut active_tool_definitions,
            computer,
            computer_control,
            computer_eligible,
            mut active_presented_tool_names,
            initial_plan,
            request_context_limit,
            mut history_source,
            checkpoint_observer,
            private_replays,
        } = prepared;
        let begin_task = |eligible, delivered: Option<&str>| {
            let control = computer_control.as_ref()?;
            let tool = computer.as_ref()?.upgrade()?;
            let turn = computer_task::Turn::start(
                tool.as_ref(),
                self.computer_session,
                control.clone(),
                eligible,
                delivered,
            )?;
            if boundary_tx.is_some()
                && let Some(receipt) = control.host(|| tool.cleanup_receipt()).flatten()
            {
                self.tool_cleanup.register(hook_ctx.turn_id, receipt);
            }
            Some(turn)
        };
        let mut desktop = begin_task(computer_eligible, None);
        let computer_error = || {
            computer_control
                .as_ref()
                .and_then(computer_task::Control::failure)
        };
        let mut repeats = repetition::Repetition::default();
        let mut failures = tool_failures::ToolFailures::new(self.tool_failure_threshold);
        let mut pending_continuation_parts: Vec<talos_core::message::ContentPart> = Vec::new();
        let mut pending_images = Vec::<talos_core::provider::EphemeralImage>::new();
        let mut initial_plan = Some(initial_plan);
        // Recovery is bounded to one decision and one retry for a sealed request.
        // It cannot become a recursive model/tool loop.
        let mut recovery = tool_recovery::Recovery::new(&self.execution_ledger, hook_ctx.turn_id);
        let mut protocol_recovery_attempts = 0u8;
        let mut protocol_override = None;
        let mut private_tokens = match private_replays.seed_tokens() {
            Ok(tokens) => tokens,
            Err(error) => return (Err(error), Vec::new()),
        };
        let mut maintenance_plan = None;

        if let Some(pipeline) = self.permission_pipeline.as_ref() {
            const MAX_OBSERVED_USER_MESSAGES: usize = 8;
            const MAX_OBSERVED_USER_BYTES: usize = 16 * 1024;
            let mut observed_user_messages = Vec::with_capacity(MAX_OBSERVED_USER_MESSAGES);
            let mut observed_bytes = 0usize;
            for message in messages.iter().rev() {
                let Message::User { content } = message else {
                    continue;
                };
                if observed_user_messages.len() >= MAX_OBSERVED_USER_MESSAGES
                    || observed_bytes >= MAX_OBSERVED_USER_BYTES
                {
                    break;
                }
                let remaining = MAX_OBSERVED_USER_BYTES - observed_bytes;
                let bounded: String = content
                    .chars()
                    .take(4096)
                    .scan(0usize, |bytes, ch| {
                        let next = *bytes + ch.len_utf8();
                        (next <= remaining).then(|| {
                            *bytes = next;
                            ch
                        })
                    })
                    .collect();
                if bounded.is_empty() {
                    continue;
                }
                observed_bytes += bounded.len();
                observed_user_messages.push(bounded);
            }
            observed_user_messages.reverse();
            pipeline.observe_user_messages_for_session(&observed_user_messages);
        }

        if let Some(snapshot_tx) = &snapshot_tx {
            let _ = snapshot_tx.send(self.persistence_snapshot(
                &messages[persist_start..],
                &private_tokens,
                Some(&private_replays),
            ));
        }

        let mut boundary_observed_plan = None;
        let mut pending_checkpoint_receipt = None;
        let mut boundary_observation_error = None;
        let (result, final_status) = 'turn_loop: loop {
            if let Some(error) = computer_error() {
                break (Err(error), TurnStatus::Denied);
            }
            if let Some(error) = boundary_observation_error.take() {
                break (Err(error), TurnStatus::Denied);
            }
            pending_images.retain(|image| {
                image.disclosure().is_none_or(|(grant, expiry)| {
                    grant.permitted() && std::time::Instant::now() < expiry
                })
            });
            let correcting = recovery.pending();
            if correcting && self.execution_ledger.unconfirmed(hook_ctx.turn_id) {
                break (
                    Err(recovery.verify(event_tx.as_ref())),
                    TurnStatus::UnexpectedEvent,
                );
            }
            let requested_protocol = protocol_override.take().unwrap_or(self.tool_protocol);
            let scope_changed = desktop.as_ref().is_some_and(|turn| {
                turn.refresh_schema(&mut active_tool_definitions, self.image_input_supported)
            });
            if scope_changed {
                initial_plan = None;
                boundary_observed_plan = None;
            }
            if (scope_changed || requested_protocol != prompt.protocol)
                && let Err(error) = self.refresh_turn_prompt(
                    &mut messages,
                    &mut prompt,
                    &active_tool_definitions,
                    requested_protocol,
                )
            {
                break (Err(error), TurnStatus::Denied);
            }
            let plan = if let Some(plan) = initial_plan.take() {
                plan
            } else {
                if let Some(source) = &mut history_source
                    && !source.bind_continuation(&messages, persist_start).await
                {
                    history_source = None;
                }
                let observed = if let Some(observed) = boundary_observed_plan.take() {
                    pending_continuation_parts.clear();
                    Ok(observed)
                } else {
                    self.observe_provider_request_plan(
                        &hook_ctx,
                        &messages,
                        &active_tool_definitions,
                        &mut pending_continuation_parts,
                        &private_tokens,
                        Some(&private_replays),
                        history_source.as_ref(),
                    )
                    .await
                };
                let sealed = match observed {
                    Ok(mut observed) => {
                        observed.tool_protocol = requested_protocol;
                        if let Some(text) = pending_checkpoint_receipt.take() {
                            observed
                                .origins
                                .push(request_plan::ContextOrigin::HostContinuation);
                            observed.messages.push(Message::Multimodal {
                                parts: vec![talos_core::message::ContentPart::Text { text }],
                            });
                            observed.estimated_tokens = self.estimate_provider_request_tokens(
                                &observed.messages,
                                &observed.tool_definitions,
                            );
                        }
                        if correcting {
                            if let Err(error) = recovery.constrain(&mut observed, event_tx.as_ref())
                            {
                                break (Err(error), TurnStatus::UnexpectedEvent);
                            }
                            observed.estimated_tokens = self.estimate_provider_request_tokens(
                                &observed.messages,
                                &observed.tool_definitions,
                            );
                        }
                        match self.reserve_ephemeral_images(&mut observed, &pending_images) {
                            Ok(()) => {
                                self.seal_observed_request_plan(
                                    observed,
                                    request_context_limit,
                                    &private_tokens,
                                    history_source.as_ref(),
                                    checkpoint_observer.as_ref(),
                                )
                                .await
                            }
                            Err(error) => Err(error),
                        }
                    }
                    Err(error) => Err(error),
                };
                match sealed {
                    Ok(plan) => plan,
                    Err(error) => {
                        self.emit_budget_rejection(&error, event_tx.as_ref());
                        break (Err(error), TurnStatus::Denied);
                    }
                }
            };
            let mut plan = plan;
            if let Err(error) =
                self.admit_ephemeral_images(&mut plan, &pending_images, request_context_limit)
            {
                if let Some(tx) = &event_tx {
                    let _ = tx.send(AgentEvent::ContextBudget {
                        budget: talos_core::message::ContextBudget {
                            estimated_tokens: plan.estimated_tokens,
                            limit: request_context_limit,
                            omitted_tool_exchanges: plan.omitted_tool_exchanges,
                        },
                    });
                }
                break (Err(error), TurnStatus::Denied);
            }
            if let Some(tx) = &event_tx {
                let _ = tx.send(AgentEvent::ContextBudget {
                    budget: talos_core::message::ContextBudget {
                        estimated_tokens: plan.estimated_tokens,
                        limit: request_context_limit,
                        omitted_tool_exchanges: plan.omitted_tool_exchanges,
                    },
                });
            }
            debug_assert_eq!(plan.tool_protocol, prompt.protocol);
            tracing::trace!(
                estimated_tokens = plan.estimated_tokens,
                "dispatching sealed provider request plan"
            );

            let (progress_tx, mut progress_rx) = mpsc::unbounded_channel();
            if checkpoint_observer.is_some() {
                maintenance_plan = Some((plan.clone(), messages.len()));
            }
            let original_tool_names: Vec<String> = plan
                .tool_definitions
                .iter()
                .filter(|definition| {
                    self.tools
                        .get(&definition.name)
                        .is_some_and(|tool| tool.requires_original_invocation())
                })
                .map(|definition| definition.name.clone())
                .collect();
            let replay = match private_replays.for_request(
                &plan.messages,
                self.provider_key.as_deref(),
                self.model_id.as_deref(),
            ) {
                Ok(replay) => replay,
                Err(error) => break (Err(error), TurnStatus::Denied),
            };
            // Inspect the sealed plan after all recovery/projection steps, including later tool rounds.
            // Its Debug implementation exposes only counts, protocol, and token estimates.
            tracing::debug!(plan = ?plan, "dispatching provider request");
            let authority = pending_images.iter().find_map(|image| image.disclosure());
            if authority.is_some() && pending_images.len() != 1 {
                break (
                    Err(AgentError::ToolError(
                        "Computer requires one current observation.".into(),
                    )),
                    TurnStatus::Denied,
                );
            }
            if correcting && let Err(error) = recovery.request(event_tx.as_ref()) {
                break (Err(error), TurnStatus::UnexpectedEvent);
            }
            let provider_request = self.provider.stream_with_replay_context(
                &plan.messages,
                &plan.tool_definitions,
                plan.tool_protocol,
                progress_tx,
                &original_tool_names,
                std::mem::take(&mut pending_images),
                replay,
            );
            let provider_request = computer_task::with_image_authority(authority, provider_request);
            tokio::pin!(provider_request);
            let provider_result = loop {
                tokio::select! {
                    biased;
                    progress = progress_rx.recv() => {
                        match progress {
                            Some(progress) => {
                                if let Some(ref tx) = event_tx {
                                    let _ = tx.send(AgentEvent::ProviderProgress { progress });
                                }
                            }
                            None => break provider_request.await,
                        }
                    }
                    result = &mut provider_request => {
                        while let Ok(progress) = progress_rx.try_recv() {
                            if let Some(ref tx) = event_tx {
                                let _ = tx.send(AgentEvent::ProviderProgress { progress });
                            }
                        }
                        break result;
                    }
                }
            };

            let Some(provider_result) = provider_result else {
                // A fresh plan omits the image and expired input operations.
                // Cancellation still wins over any further tool call.
                boundary_observed_plan = None;
                continue 'turn_loop;
            };
            let mut rx = match provider_result {
                Ok(rx) => rx,
                Err(mut error) => {
                    // A provider can echo the request, including output references,
                    // in a failure sent to observers or session diagnostics.
                    let message = match &mut error {
                        ProviderError::AuthenticationFailed(text)
                        | ProviderError::RateLimited(text)
                        | ProviderError::ServerError(text)
                        | ProviderError::NetworkError(text)
                        | ProviderError::InvalidResponse(text) => text,
                    };
                    *message = private_tokens.project(message);
                    let disposition = classify_protocol_failure(&error);
                    // An InvalidResponse is not, by itself, evidence of a
                    // protocol mismatch. HTTP 400s, provider validation
                    // errors, and other ordinary response failures must not
                    // trigger a model-directed fallback or retry.
                    let recovery_eligible =
                        is_protocol_recovery_eligible(&sanitize_protocol_error(&error));
                    let mut recovery_retry = false;
                    if recovery_eligible
                        && !correcting
                        && matches!(disposition, ProtocolFailureDisposition::HumanReview)
                        && protocol_recovery_attempts == 0
                    {
                        protocol_recovery_attempts = 1;
                        let decision = self
                            .assess_protocol_recovery(
                                hook_ctx.turn_id,
                                plan.tool_protocol,
                                &sanitize_protocol_error(&error),
                                &event_tx,
                            )
                            .await;
                        recovery_retry = matches!(
                            decision,
                            Some(ProtocolFailureDisposition::Correct)
                                | Some(ProtocolFailureDisposition::Fallback)
                        );
                        if matches!(decision, Some(ProtocolFailureDisposition::Fallback)) {
                            protocol_override = Some(talos_core::tool::ToolProtocol::Compat);
                        } else if matches!(decision, Some(ProtocolFailureDisposition::Correct)) {
                            protocol_override = Some(plan.tool_protocol);
                        }
                    }
                    if recovery_retry {
                        continue 'turn_loop;
                    }
                    let disposition_label = match disposition {
                        ProtocolFailureDisposition::Fallback => "fallback",
                        ProtocolFailureDisposition::Correct => "correction",
                        ProtocolFailureDisposition::Stop => "stop",
                        ProtocolFailureDisposition::HumanReview => "human-review",
                    };
                    if let Some(ref tx) = event_tx {
                        let _ = tx.send(AgentEvent::Error {
                            message: format!(
                                "{} (protocol disposition: {})",
                                error, disposition_label
                            ),
                        });
                    }
                    let _ = self
                        .run_hook(&hook_ctx, HookEvent::OnProviderError { error: &error })
                        .await;
                    break (
                        Err(AgentError::ProviderError(error)),
                        TurnStatus::ProviderError,
                    );
                }
            };

            let mut rejected = Vec::new();
            let mut terminal_diagnostic = false;
            let mut turn_tool_calls: Vec<PendingToolCall> = Vec::new();
            let mut original_calls = std::collections::HashMap::new();
            // Buffers belong to this provider attempt. A failed attempt must
            // never prefix the recovered response with an incomplete fragment.
            let mut observed_text_pending = String::new();
            let mut observed_reasoning_pending = String::new();
            let mut hook_text_pending = String::new();
            let mut turn_text = String::new();
            let mut turn_reasoning_blocks: Option<Vec<ReasoningBlock>> = None;
            let mut turn_private_replay = None;
            let mut saw_turn_end = false;
            let mut turn_stop_reason: Option<StopReason> = None;
            let mut usage = talos_core::message::Usage::default();
            let mut stream_protocol_error: Option<String> = None;

            while let Some(invocation_event) = rx.recv().await {
                let original_event = matches!(
                    &invocation_event,
                    ProviderInvocationEvent::BrowserToolCall { .. }
                        | ProviderInvocationEvent::ComputerToolCall { .. }
                );
                let event = match invocation_event {
                    ProviderInvocationEvent::InvalidToolArguments {
                        id,
                        name,
                        diagnostic,
                    } => {
                        rejected.push(tool_recovery::Rejection {
                            id,
                            name,
                            diagnostic,
                        });
                        continue;
                    }
                    ProviderInvocationEvent::TransientReplay(replay) => {
                        if turn_private_replay.is_some() || turn_reasoning_blocks.is_some() {
                            break 'turn_loop (
                                Err(AgentError::UnexpectedEvent(
                                    "duplicate private replay context".into(),
                                )),
                                TurnStatus::UnexpectedEvent,
                            );
                        }
                        let Message::Assistant {
                            reasoning: Some(reasoning),
                            ..
                        } = replay.projected_message()
                        else {
                            break 'turn_loop (
                                Err(AgentError::UnexpectedEvent(
                                    "invalid private replay projection".into(),
                                )),
                                TurnStatus::UnexpectedEvent,
                            );
                        };
                        if !private_tokens.extend_private_replay(replay.private_values().flat_map(
                            |value| {
                                [
                                    value.to_owned(),
                                    value.trim().to_owned(),
                                    value.trim().replace("..", ""),
                                ]
                            },
                        )) || !private_tokens.admits_private_replay_text(
                            serde_json::to_vec(replay.projected_message())
                                .map_or(usize::MAX, |bytes| bytes.len()),
                        ) {
                            break 'turn_loop (
                                Err(AgentError::UnexpectedEvent(
                                    "private replay filter budget exceeded".into(),
                                )),
                                TurnStatus::UnexpectedEvent,
                            );
                        }
                        if matches!(replay.projected_message(), Message::Assistant {tool_calls,..} if tool_calls.iter().any(|call| !private_tokens.permits_routing_fields(call)))
                        {
                            break 'turn_loop (
                                Err(AgentError::UnexpectedEvent(
                                    "private data in invocation routing fields".into(),
                                )),
                                TurnStatus::UnexpectedEvent,
                            );
                        }
                        turn_reasoning_blocks = Some(reasoning.blocks.clone());
                        turn_private_replay = Some(replay);
                        continue;
                    }
                    ProviderInvocationEvent::Legacy(mut event) => {
                        match &mut event {
                            AgentEvent::ToolCallDiagnostic { diagnostic } => {
                                diagnostic.recovery_attempts = recovery.attempts;
                                terminal_diagnostic = true;
                            }
                            // Provider provenance is display metadata. Permission checks
                            // use the registered tool's own provenance.
                            AgentEvent::ToolCall { provenance, .. } => match provenance {
                                ToolProvenance::Native => {}
                                ToolProvenance::McpRemote { server } => {
                                    *server = private_tokens.project(server);
                                }
                                ToolProvenance::Plugin {
                                    name,
                                    version,
                                    carrier,
                                } => {
                                    for field in [name, version, carrier] {
                                        *field = private_tokens.project(field);
                                    }
                                }
                            },
                            AgentEvent::ToolCallStarted { name }
                                if !plan.tool_definitions.iter().any(|t| t.name == *name) =>
                            {
                                continue;
                            }
                            AgentEvent::Error { message }
                            | AgentEvent::ToolCallStarted { name: message } => {
                                *message = private_tokens.project(message);
                            }
                            AgentEvent::ToolResult {
                                result,
                                todo_presentation,
                            } => {
                                let content = private_tokens.project(&result.content);
                                let id = private_tokens.project(&result.tool_use_id);
                                if content != result.content || id != result.tool_use_id {
                                    *todo_presentation = None;
                                    result.content = content;
                                    result.tool_use_id = id;
                                }
                            }
                            _ => {}
                        }
                        event
                    }
                    ProviderInvocationEvent::ComputerToolCall {
                        id,
                        name,
                        arguments,
                    } => {
                        if name != "computer"
                            || !original_tool_names.contains(&name)
                            || original_calls.contains_key(&id)
                            || turn_private_replay.as_ref().is_some_and(|replay| {
                                !replay.matches_computer_call(&id, &arguments)
                            })
                        {
                            break 'turn_loop (
                                Err(AgentError::UnexpectedEvent(
                                    "invalid computer invocation binding".into(),
                                )),
                                TurnStatus::UnexpectedEvent,
                            );
                        }
                        original_calls.insert(
                            id.clone(),
                            (
                                name.clone(),
                                prepared_execution::OriginalArguments::Computer(arguments),
                            ),
                        );
                        AgentEvent::ToolCall {
                            call: ToolCall {
                                id,
                                name,
                                input: serde_json::json!({}),
                            },
                            provenance: ToolProvenance::Native,
                            summary_fields: Vec::new(),
                        }
                    }
                    ProviderInvocationEvent::BrowserToolCall {
                        id,
                        name,
                        arguments,
                    } => {
                        if name == "computer"
                            || !original_tool_names.contains(&name)
                            || original_calls.contains_key(&id)
                        {
                            break 'turn_loop (
                                Err(AgentError::UnexpectedEvent(
                                    "browser invocation identity is invalid".into(),
                                )),
                                TurnStatus::UnexpectedEvent,
                            );
                        }
                        if turn_private_replay.as_ref().is_some_and(|replay| {
                            !replay.matches_original_call(&id, &name, &arguments)
                        }) {
                            break 'turn_loop (
                                Err(AgentError::UnexpectedEvent(
                                    "private browser argument binding mismatch".into(),
                                )),
                                TurnStatus::UnexpectedEvent,
                            );
                        }
                        original_calls.insert(
                            id.clone(),
                            (
                                name.clone(),
                                prepared_execution::OriginalArguments::Browser(arguments),
                            ),
                        );
                        AgentEvent::ToolCall {
                            call: ToolCall {
                                id,
                                name,
                                input: serde_json::json!({"protocolVersion":2}),
                            },
                            provenance: ToolProvenance::Native,
                            summary_fields: Vec::new(),
                        }
                    }
                    _ => {
                        break 'turn_loop (
                            Err(AgentError::UnexpectedEvent(
                                "unsupported provider invocation event".into(),
                            )),
                            TurnStatus::UnexpectedEvent,
                        );
                    }
                };
                // Tool routing fields cannot be redacted without changing
                // the call's identity. Refuse them before emitting any event.
                if private_tokens.values().next().is_some()
                    && matches!(&event, AgentEvent::ToolCall {call,..} if !private_tokens.permits_routing_fields(call))
                {
                    break 'turn_loop (
                        Err(AgentError::UnexpectedEvent(
                            "private data in invocation routing fields".into(),
                        )),
                        TurnStatus::UnexpectedEvent,
                    );
                }
                if turn_private_replay.is_some()
                    && matches!(&event, AgentEvent::TextDelta {delta} | AgentEvent::ThinkingDelta {delta} if !private_tokens.admits_private_replay_text(delta.len()))
                {
                    break 'turn_loop (
                        Err(AgentError::UnexpectedEvent(
                            "private replay filter budget exceeded".into(),
                        )),
                        TurnStatus::UnexpectedEvent,
                    );
                }
                if let AgentEvent::ToolCall { call, .. } = &event
                    && original_tool_names.contains(&call.name)
                    && !original_event
                {
                    break 'turn_loop (
                        Err(AgentError::UnexpectedEvent(
                            "protected tool call lacks original argument evidence".into(),
                        )),
                        TurnStatus::UnexpectedEvent,
                    );
                }
                if let Some(ref tx) = event_tx
                    && !matches!(event, AgentEvent::ToolCall { .. })
                {
                    match &event {
                        AgentEvent::TextDelta { delta } => {
                            let output = private_tokens.push(&mut observed_text_pending, delta);
                            if !output.is_empty() {
                                let _ = tx.send(AgentEvent::TextDelta { delta: output });
                            }
                        }
                        AgentEvent::TurnEnd { .. } => {
                            let output = private_tokens.finish(&mut observed_text_pending);
                            if !output.is_empty() {
                                let _ = tx.send(AgentEvent::TextDelta { delta: output });
                            }
                            let output = private_tokens.finish(&mut observed_reasoning_pending);
                            if !output.is_empty() {
                                let _ = tx.send(AgentEvent::ThinkingDelta { delta: output });
                            }
                            let _ = tx.send(event.clone());
                        }
                        AgentEvent::ThinkingDelta { delta } => {
                            let output =
                                private_tokens.push(&mut observed_reasoning_pending, delta);
                            if !output.is_empty() {
                                let _ = tx.send(AgentEvent::ThinkingDelta { delta: output });
                            }
                        }
                        AgentEvent::ReasoningComplete { blocks } => {
                            let projected = blocks
                                .iter()
                                .filter_map(|block| match block {
                                    ReasoningBlock::Plain { text } => Some(ReasoningBlock::Plain {
                                        text: private_tokens.project(text),
                                    }),
                                    ReasoningBlock::Thinking { text, signature } => (private_tokens
                                        .project(text)
                                        == *text)
                                        .then(|| ReasoningBlock::Thinking {
                                            text: text.clone(),
                                            signature: signature.clone(),
                                        }),
                                    ReasoningBlock::Redacted { .. } => None,
                                })
                                .collect();
                            let _ = tx.send(AgentEvent::ReasoningComplete { blocks: projected });
                        }
                        AgentEvent::ContextBudget { .. } => {}
                        _ => {
                            let _ = tx.send(event.clone());
                        }
                    }
                }

                match event {
                    AgentEvent::TextDelta { delta } => {
                        let raw_pending = format!("{hook_text_pending}{delta}");
                        let observed_delta = private_tokens.push(&mut hook_text_pending, &delta);
                        let raw_delta = &raw_pending[..raw_pending.len() - hook_text_pending.len()];
                        if observed_delta.is_empty() {
                            continue;
                        }
                        match self
                            .run_hook(
                                &hook_ctx,
                                HookEvent::OnTextDelta {
                                    text: &observed_delta,
                                },
                            )
                            .await
                        {
                            Ok(HookOutcome::Continue(HookEvent::OnTextDelta { text }))
                            | Ok(HookOutcome::Skip(HookEvent::OnTextDelta { text })) => {
                                turn_text.push_str(if text == observed_delta {
                                    raw_delta
                                } else {
                                    text
                                });
                            }
                            Ok(_) => turn_text.push_str(raw_delta),
                            Err(error) => {
                                break 'turn_loop (Err(error), TurnStatus::Denied);
                            }
                        }
                    }
                    AgentEvent::ToolCall {
                        mut call,
                        provenance,
                        ..
                    } => {
                        // Bind the original signed call before the execution pipeline
                        // normalizes inputs for permissions and tool dispatch.
                        if turn_private_replay.is_none() {
                            call.input = permission_pipeline::normalize_permission_input(
                                &call.name, call.input,
                            );
                        }
                        turn_tool_calls.push(PendingToolCall { call, provenance });
                    }
                    AgentEvent::TurnEnd {
                        stop_reason,
                        usage: turn_usage,
                    } => {
                        let raw_delta = hook_text_pending.clone();
                        let final_delta = private_tokens.finish(&mut hook_text_pending);
                        if !final_delta.is_empty() {
                            match self
                                .run_hook(&hook_ctx, HookEvent::OnTextDelta { text: &final_delta })
                                .await
                            {
                                Ok(HookOutcome::Continue(HookEvent::OnTextDelta { text }))
                                | Ok(HookOutcome::Skip(HookEvent::OnTextDelta { text })) => {
                                    turn_text.push_str(if text == final_delta {
                                        &raw_delta
                                    } else {
                                        text
                                    });
                                }
                                Ok(_) => turn_text.push_str(&raw_delta),
                                Err(error) => {
                                    break 'turn_loop (Err(error), TurnStatus::Denied);
                                }
                            }
                        }
                        saw_turn_end = true;
                        turn_stop_reason = Some(stop_reason.clone());
                        usage = turn_usage;
                        if usage.cache_read_tokens > 0 || usage.cache_write_tokens > 0 {
                            tracing::debug!(
                                cache_read = usage.cache_read_tokens,
                                cache_write = usage.cache_write_tokens,
                                input_tokens = usage.input_tokens,
                                "provider cache metadata"
                            );
                        }
                        let reason = Self::turn_end_reason(stop_reason);
                        if let Err(error) = self
                            .run_hook(&hook_ctx, HookEvent::OnTurnEnd { reason })
                            .await
                        {
                            break 'turn_loop (Err(error), TurnStatus::Denied);
                        }
                    }
                    AgentEvent::Error { message } => {
                        // Hold protocol failures until the sealed response attempt has
                        // ended. This keeps a failed partial response out of the
                        // transcript and gives the bounded recovery assessor one chance
                        // to classify it, just like dispatch-time failures.
                        stream_protocol_error = Some(message);
                        break;
                    }
                    AgentEvent::ReasoningComplete { blocks } => {
                        if turn_private_replay.is_some() {
                            break 'turn_loop (
                                Err(AgentError::UnexpectedEvent(
                                    "mixed durable and private replay context".into(),
                                )),
                                TurnStatus::UnexpectedEvent,
                            );
                        }
                        turn_reasoning_blocks = Some(blocks);
                    }
                    AgentEvent::TurnStart
                    | AgentEvent::ProviderProgress { .. }
                    | AgentEvent::ToolResult { .. } => {}
                    _ => {}
                }
            }

            let _ = self
                .run_hook(
                    &hook_ctx,
                    HookEvent::AfterProviderCall {
                        tokens_in: usage.input_tokens,
                        tokens_out: usage.output_tokens,
                    },
                )
                .await;

            if let Some(message) = stream_protocol_error {
                let provider_error = ProviderError::InvalidResponse(message.clone());
                let disposition = classify_protocol_failure(&provider_error);
                let decision = if !correcting
                    && !terminal_diagnostic
                    && rejected.is_empty()
                    && is_protocol_recovery_eligible(&message)
                    && matches!(disposition, ProtocolFailureDisposition::HumanReview)
                    && protocol_recovery_attempts == 0
                {
                    protocol_recovery_attempts = 1;
                    self.assess_protocol_recovery(
                        hook_ctx.turn_id,
                        plan.tool_protocol,
                        &message,
                        &event_tx,
                    )
                    .await
                } else {
                    None
                };
                if matches!(
                    decision,
                    Some(ProtocolFailureDisposition::Correct)
                        | Some(ProtocolFailureDisposition::Fallback)
                ) {
                    if matches!(decision, Some(ProtocolFailureDisposition::Fallback)) {
                        protocol_override = Some(talos_core::tool::ToolProtocol::Compat);
                    } else {
                        protocol_override = Some(plan.tool_protocol);
                    }
                    continue 'turn_loop;
                }
                let _ = self
                    .run_hook(
                        &hook_ctx,
                        HookEvent::OnProviderError {
                            error: &provider_error,
                        },
                    )
                    .await;
                break 'turn_loop (
                    Err(AgentError::UnexpectedEvent(message)),
                    TurnStatus::UnexpectedEvent,
                );
            }

            if !saw_turn_end {
                break 'turn_loop (
                    Err(AgentError::UnexpectedEvent(
                        "channel closed before TurnEnd".into(),
                    )),
                    TurnStatus::UnexpectedEvent,
                );
            }

            if let Err(error) = recovery.review(
                &plan,
                turn_stop_reason.as_ref(),
                &turn_tool_calls,
                rejected,
                &messages[persist_start..],
                event_tx.as_ref(),
            ) {
                break (Err(error), TurnStatus::UnexpectedEvent);
            }
            let bound_batch = recovery.pending();
            if bound_batch && turn_private_replay.is_some() {
                break (
                    Err(recovery.rejected(event_tx.as_ref())),
                    TurnStatus::Denied,
                );
            }
            if bound_batch && !correcting {
                if self.execution_ledger.unconfirmed(hook_ctx.turn_id) {
                    break (
                        Err(recovery.verify(event_tx.as_ref())),
                        TurnStatus::UnexpectedEvent,
                    );
                }
                // A failed-only response creates no synthetic assistant/tool pair.
                if turn_tool_calls.is_empty() {
                    continue 'turn_loop;
                }
                turn_text.clear();
                turn_reasoning_blocks = None;
            }
            if matches!(turn_stop_reason, Some(StopReason::ToolUse)) && turn_tool_calls.is_empty() {
                break 'turn_loop (
                    Err(AgentError::UnexpectedEvent(
                        "provider ended with tool_use but emitted no tool calls".into(),
                    )),
                    TurnStatus::UnexpectedEvent,
                );
            }

            if !turn_tool_calls.is_empty() {
                let mut seen_ids: HashSet<&str> = HashSet::new();
                let duplicate_id = turn_tool_calls
                    .iter()
                    .find(|pending| !seen_ids.insert(pending.call.id.as_str()))
                    .map(|pending| pending.call.id.clone());
                if let Some(id) = duplicate_id {
                    break 'turn_loop (
                        Err(AgentError::UnexpectedEvent(format!(
                            "provider emitted duplicate tool call id: {id}"
                        ))),
                        TurnStatus::UnexpectedEvent,
                    );
                }

                // Defensive invariant: every emitted ToolCall must carry a
                // non-empty id and name. The OpenAI-compatible SSE parser
                // already synthesizes ids and skips empty names, but other
                // providers (Anthropic, MCP bridging, future runtimes) must
                // not be able to silently push a degenerate ToolCall that
                // would later fail tool lookup or produce ambiguous
                // request/response pairing on the next provider turn.
                let degenerate = turn_tool_calls.iter().find(|pending| {
                    pending.call.id.trim().is_empty() || pending.call.name.trim().is_empty()
                });
                if let Some(pending) = degenerate {
                    break 'turn_loop (
                        Err(AgentError::UnexpectedEvent(format!(
                            "provider emitted tool call with empty id or name (id={:?}, name={:?})",
                            pending.call.id, pending.call.name
                        ))),
                        TurnStatus::UnexpectedEvent,
                    );
                }
            }

            // Only a complete, structurally valid provider response acknowledges
            // tool results retained in the exact dispatched request plan.
            let _ = crate::background_consumption::TURN_CONSUMPTION.try_with(|evidence| {
                evidence.confirm_messages(&plan.messages);
            });

            if turn_tool_calls.is_empty() {
                let reasoning = turn_reasoning_blocks
                    .take()
                    .map(|blocks| AssistantReasoning {
                        provider: self.provider_key.clone().unwrap_or_default(),
                        model: self.model_id.clone().unwrap_or_default(),
                        blocks,
                    });
                let mut assistant = Message::Assistant {
                    content: turn_text.clone(),
                    tool_calls: vec![],
                    reasoning,
                };
                if let Some(replay) = turn_private_replay.take()
                    && let Err(error) = self.install_private_replay(
                        &private_replays,
                        replay,
                        &mut assistant,
                        &private_tokens,
                        &messages,
                    )
                {
                    break 'turn_loop (Err(error), TurnStatus::Denied);
                }
                messages.push(assistant);
                break (Ok(private_tokens.project(&turn_text)), TurnStatus::Success);
            }

            if desktop.as_ref().is_some_and(computer_task::Turn::stopped) {
                break 'turn_loop (
                    Err(AgentError::ToolError(
                        "Computer task stopped. No further tools were run.".into(),
                    )),
                    TurnStatus::Denied,
                );
            }
            let proposed_tool_calls: Vec<ToolCall> = turn_tool_calls
                .iter()
                .map(|pending| pending.call.clone())
                .collect();
            let projected_tool_calls = proposed_tool_calls
                .iter()
                .map(|call| {
                    let mut projected = self.project_tool_call(call);
                    private_tokens.project_value(&mut projected.input);
                    projected
                })
                .collect::<Vec<_>>();

            let effective_tool_calls = match self
                .run_hook(
                    &hook_ctx,
                    HookEvent::BeforeToolBatch {
                        calls: &projected_tool_calls,
                    },
                )
                .await
            {
                Ok(HookOutcome::Continue(HookEvent::BeforeToolBatch { calls })) => {
                    if calls == projected_tool_calls.as_slice() {
                        proposed_tool_calls
                    } else if bound_batch {
                        break 'turn_loop (
                            Err(recovery.rejected(event_tx.as_ref())),
                            TurnStatus::Denied,
                        );
                    } else if projected_tool_calls
                        .iter()
                        .chain(calls.iter())
                        .any(|c| c.name == command_output::NAME)
                        || !projected_tool_calls
                            .iter()
                            .filter(|c| command_output::producer(&self.tools, &c.name))
                            .map(|c| (&c.id, &c.name))
                            .eq(calls
                                .iter()
                                .filter(|c| command_output::producer(&self.tools, &c.name))
                                .map(|c| (&c.id, &c.name)))
                    {
                        break 'turn_loop (
                            Err(AgentError::ToolError(
                                "Command output batch changed by a hook.".into(),
                            )),
                            TurnStatus::Denied,
                        );
                    } else {
                        let mut calls = calls.to_vec();
                        if recovery.attempts != 0 {
                            for call in &mut calls {
                                call.input = permission_pipeline::normalize_permission_input(
                                    &call.name,
                                    std::mem::take(&mut call.input),
                                );
                            }
                        }
                        calls
                    }
                }
                Ok(HookOutcome::Skip(_)) if bound_batch => {
                    break 'turn_loop (
                        Err(recovery.rejected(event_tx.as_ref())),
                        TurnStatus::Denied,
                    );
                }
                Ok(HookOutcome::Skip(_)) => Vec::new(),
                Ok(_) => proposed_tool_calls,
                Err(error) => {
                    break 'turn_loop (Err(error), TurnStatus::Denied);
                }
            };

            let denied_desktop_batch = desktop
                .as_mut()
                .is_some_and(|turn| !turn.admit(&projected_tool_calls, &effective_tool_calls));
            // A hook cannot rename or suppress the request whose refusal
            // must reach the provider, including private signed replays.
            let effective_tool_calls = if denied_desktop_batch {
                projected_tool_calls
            } else {
                effective_tool_calls
            };
            failures.plan(&effective_tool_calls, &original_tool_names);
            let mut proposed = repeats.clone();
            let mut repeat_keys = Vec::with_capacity(effective_tool_calls.len());
            for call in &effective_tool_calls {
                if failures.skipped(call).is_some() {
                    repeat_keys.push(None);
                    continue;
                }
                let original = original_calls.get(&call.id).map(|(_, args)| args);
                let key = repetition::Key::new(call, original);
                if let Some(signature) = proposed.preview(&key, &call.id) {
                    let _ = self
                        .run_hook(
                            &hook_ctx,
                            HookEvent::OnDoomLoopDetected {
                                signature: &signature,
                            },
                        )
                        .await;
                    break 'turn_loop (
                        Ok(format!(
                            "Detected a repeated call pattern ({signature}). Paused for \
                                 review — all results are preserved above. Adjust your approach \
                                 and reply \"continue\" to resume."
                        )),
                        TurnStatus::DoomLoopDetected,
                    );
                }
                repeat_keys.push(Some(key));
            }

            if let Err(error) =
                recovery.check_batch(&effective_tool_calls, &repeat_keys, event_tx.as_ref())
            {
                break (Err(error), TurnStatus::UnexpectedEvent);
            }
            let cleaned_turn_text = talos_core::message::strip_tool_syntax(&turn_text);
            let reasoning = turn_reasoning_blocks
                .take()
                .map(|blocks| AssistantReasoning {
                    provider: self.provider_key.clone().unwrap_or_default(),
                    model: self.model_id.clone().unwrap_or_default(),
                    blocks,
                });
            let mut assistant_msg = Message::Assistant {
                content: cleaned_turn_text,
                tool_calls: effective_tool_calls.clone(),
                reasoning,
            };
            if let Some(replay) = turn_private_replay.take()
                && let Err(error) = self.install_private_replay(
                    &private_replays,
                    replay,
                    &mut assistant_msg,
                    &private_tokens,
                    &messages,
                )
            {
                break 'turn_loop (Err(error), TurnStatus::Denied);
            }
            let preparation = if let (Ok(execution), Some(source)) = (
                checkpoint_tools::EXECUTION.try_with(Clone::clone),
                history_source.as_mut(),
            ) {
                let deadline =
                    tokio::time::Instant::now() + crate::checkpoint_request::CHECKPOINT_TIMEOUT;
                let valid = tokio::time::timeout(
                    std::time::Duration::from_secs(2),
                    source.bind_continuation_until(&messages, persist_start, deadline),
                )
                .await
                .unwrap_or(false);
                Some(checkpoint_tools::BatchPreparation {
                    execution,
                    source: valid.then_some(&*source),
                    calls: &effective_tool_calls,
                    message_count: messages.len(),
                    ready: Default::default(),
                })
            } else {
                None
            };
            let assistant_index = messages.len();
            messages.push(assistant_msg);

            // ADR-051 applies to the whole response even when cancellation
            // snapshots require processing its calls one at a time.
            let read_image_quota = std::sync::atomic::AtomicUsize::new(0);
            let tool_results = if denied_desktop_batch {
                let mut results = Vec::new();
                for call in &effective_tool_calls {
                    let result = talos_core::tool::PreparedInvocationError::Denied
                        .into_output()
                        .result;
                    match self
                        .observe_tool_result(
                            &hook_ctx,
                            call,
                            result,
                            &mut failures,
                            event_tx.as_ref(),
                            &mut messages,
                            &mut private_tokens,
                            true,
                        )
                        .await
                    {
                        Ok(result) => results.push(result),
                        Err(error) => break 'turn_loop (Err(error), TurnStatus::Denied),
                    }
                }
                results
            } else if bound_batch || !original_calls.is_empty() {
                // Use the same ordered admission path for direct and UI recovery.
                // Commit only closed call/result pairs. A cancelled approval
                // must leave the preceding siblings available after reopen.
                if bound_batch
                    && let Message::Assistant { tool_calls, .. } = &mut messages[assistant_index]
                {
                    tool_calls.clear();
                }
                let user_intent = messages.iter().rev().find_map(|message| match message {
                    Message::User { content } => Some(content.clone()),
                    _ => None,
                });
                let (silent_tx, _silent_rx) = mpsc::unbounded_channel();
                let tx = event_tx.as_ref().unwrap_or(&silent_tx);
                let mut results = Vec::new();
                for call in &effective_tool_calls {
                    let outcome = if let Some((name, arguments)) = original_calls.remove(&call.id) {
                        let mut visible_call = call.clone();
                        private_tokens.project_value(&mut visible_call.input);
                        let _ =
                            tx.send(self.tool_call_event(&visible_call, &ToolProvenance::Native));
                        let unchanged = name == call.name
                            && turn_tool_calls.iter().any(|pending| pending.call == *call);
                        let output = if unchanged {
                            self.execute_original_tool(
                                &hook_ctx,
                                call,
                                arguments,
                                computer.as_ref(),
                                desktop.as_ref(),
                            )
                            .await
                        } else {
                            talos_core::tool::PreparedInvocationError::Failure {
                                code: talos_core::tool::PreparedFailureCode::InvalidReference,
                                operation: arguments.operation(),
                            }
                            .into_output()
                            .into()
                        };
                        if call.name == "computer"
                            && output.output.result.is_error
                            && let Some(turn) = &mut desktop
                        {
                            turn.revoke();
                        }
                        self.observe_tool_result(
                            &hook_ctx,
                            call,
                            output.output.result,
                            &mut failures,
                            Some(tx),
                            &mut messages,
                            &mut private_tokens,
                            desktop.is_some() && call.name == "computer",
                        )
                        .await
                        .map(|result| {
                            pending_continuation_parts.extend(output.output.next_provider_parts);
                            pending_images.extend(output.images);
                            results.push(result);
                        })
                    } else {
                        let pending = self.pending_calls_with_provenance(
                            std::slice::from_ref(call),
                            &turn_tool_calls,
                        );
                        self.execute_tools_for_ui_with_presentation(
                            preparation.as_ref(),
                            &hook_ctx,
                            &pending,
                            &mut failures,
                            tx,
                            &mut messages,
                            user_intent.as_deref(),
                            &active_tool_presentation_policy,
                            &active_presented_tool_names,
                            &mut private_tokens,
                            &read_image_quota,
                        )
                        .await
                        .map(|(result, parts)| {
                            results.extend(result);
                            pending_continuation_parts.extend(parts);
                        })
                    };
                    let withheld = match outcome {
                        Ok(()) => None,
                        Err(error) if !bound_batch => {
                            break 'turn_loop (Err(error), TurnStatus::Denied);
                        }
                        Err(error) => {
                            // A hook may reject a receipt after dispatch. The
                            // ledger alone determines whether a pair exists.
                            let Some(result) = self
                                .execution_ledger
                                .withheld_receipt(hook_ctx.turn_id, call)
                            else {
                                break 'turn_loop (Err(error), TurnStatus::Denied);
                            };
                            messages.push(Message::Tool {
                                result: result.clone(),
                            });
                            let _ = tx.send(AgentEvent::ToolResult {
                                result,
                                todo_presentation: None,
                            });
                            Some(AgentError::HookDenied(
                                "tool receipt rejected. Check the recorded outcome before continuing.".into(),
                            ))
                        }
                    };
                    if bound_batch {
                        if let Message::Assistant { tool_calls, .. } =
                            &mut messages[assistant_index]
                        {
                            tool_calls.push(call.clone());
                        }
                        if let Some(snapshot_tx) = &snapshot_tx {
                            let _ = snapshot_tx.send(self.persistence_snapshot(
                                &messages[persist_start..],
                                &private_tokens,
                                Some(&private_replays),
                            ));
                        }
                        if self.execution_ledger.unconfirmed(hook_ctx.turn_id) {
                            break 'turn_loop (
                                Err(recovery.verify(event_tx.as_ref())),
                                TurnStatus::UnexpectedEvent,
                            );
                        }
                    }
                    if let Some(error) = withheld {
                        break 'turn_loop (Err(error), TurnStatus::Denied);
                    }
                }
                results
            } else if let Some(ref tx) = event_tx {
                let effective_pending =
                    self.pending_calls_with_provenance(&effective_tool_calls, &turn_tool_calls);
                let user_intent = messages
                    .iter()
                    .rev()
                    .find_map(|message| match message {
                        Message::User { content } => Some(content.as_str()),
                        _ => None,
                    })
                    .map(str::to_owned);
                match self
                    .execute_tools_for_ui_with_presentation(
                        preparation.as_ref(),
                        &hook_ctx,
                        &effective_pending,
                        &mut failures,
                        tx,
                        &mut messages,
                        user_intent.as_deref(),
                        &active_tool_presentation_policy,
                        &active_presented_tool_names,
                        &mut private_tokens,
                        &read_image_quota,
                    )
                    .await
                {
                    Ok((results, parts)) => {
                        for (call, result) in effective_tool_calls.iter().zip(&results) {
                            if let Some(tool) = self.tools.get(&call.name) {
                                private_tokens.extend(tool.model_private_tokens(result));
                            }
                        }
                        pending_continuation_parts.extend(parts);
                        results
                    }
                    Err(error) => {
                        break 'turn_loop (Err(error), TurnStatus::Denied);
                    }
                }
            } else {
                let user_intent = messages.iter().rev().find_map(|message| match message {
                    Message::User { content } => Some(content.as_str()),
                    _ => None,
                });
                let dispatch: Vec<_> = effective_tool_calls
                    .iter()
                    .filter(|call| failures.skipped(call).is_none())
                    .cloned()
                    .collect();
                let (tool_results, parts) = match self
                    .execute_tools_with_presentation(
                        preparation
                            .as_ref()
                            .map(|batch| (batch, messages.as_slice())),
                        &hook_ctx,
                        &dispatch,
                        user_intent,
                        &active_tool_presentation_policy,
                        &active_presented_tool_names,
                        &private_tokens,
                    )
                    .await
                {
                    Ok((results, parts)) => (results, parts),
                    Err(error) => {
                        break 'turn_loop (Err(error), TurnStatus::Denied);
                    }
                };
                pending_continuation_parts.extend(parts);

                let mut executed = tool_results.into_iter();
                let mut results = Vec::with_capacity(effective_tool_calls.len());
                for call in &effective_tool_calls {
                    let result = match failures.skipped(call) {
                        Some(feedback) => talos_core::tool::ToolResult::error(feedback),
                        None => executed.next().expect("one result per dispatched call"),
                    };
                    match self
                        .observe_tool_result(
                            &hook_ctx,
                            call,
                            result,
                            &mut failures,
                            None,
                            &mut messages,
                            &mut private_tokens,
                            false,
                        )
                        .await
                    {
                        Ok(result) => results.push(result),
                        Err(error) => break 'turn_loop (Err(error), TurnStatus::Denied),
                    }
                }
                results
            };

            for ((call, outcome), key) in effective_tool_calls
                .iter()
                .zip(&tool_results)
                .zip(repeat_keys)
            {
                if let Some(key) = key {
                    repeats.record(key, &call.id, outcome.is_error);
                }
            }
            let mut changed = self.apply_tool_continuations(
                &tool_results,
                &mut active_tool_presentation_policy,
                &mut active_tool_definitions,
                &mut active_presented_tool_names,
            );
            changed |= desktop.as_ref().is_some_and(|turn| {
                turn.refresh_schema(&mut active_tool_definitions, self.image_input_supported)
            });
            // The actor can observe and budget the next request at this boundary.
            if (changed || prompt.protocol != self.tool_protocol)
                && let Err(error) = self.refresh_turn_prompt(
                    &mut messages,
                    &mut prompt,
                    &active_tool_definitions,
                    self.tool_protocol,
                )
            {
                break (Err(error), TurnStatus::Denied);
            }

            let projected_batch = effective_tool_calls
                .iter()
                .zip(tool_results.iter())
                .map(|(call, result)| {
                    let mut projected = self.project_tool_result(&call.name, result);
                    projected.content = private_tokens.project(&projected.content);
                    projected
                })
                .collect::<Vec<_>>();
            let _ = self
                .run_hook(
                    &hook_ctx,
                    HookEvent::AfterToolBatch {
                        results: &projected_batch,
                    },
                )
                .await;
            if let Some(snapshot_tx) = &snapshot_tx {
                // This is the first safe boundary after a complete tool batch:
                // the projection excludes private fields and incomplete calls.
                let _ = snapshot_tx.send(self.persistence_snapshot(
                    &messages[persist_start..],
                    &private_tokens,
                    Some(&private_replays),
                ));
            }
            if correcting {
                recovery.accepted();
            }
            if let Some(boundary_tx) = &boundary_tx {
                let (response, injected) = tokio::sync::oneshot::channel();
                let (compact, compact_job) = tokio::sync::oneshot::channel();
                if boundary_tx
                    .send(AgentActorRequest::Boundary(SteeringBoundaryRequest {
                        response,
                        compact,
                        submitted: None,
                    }))
                    .is_ok()
                    && let Ok(Some(mut job)) = compact_job.await
                {
                    let deadline =
                        tokio::time::Instant::now() + crate::checkpoint_request::CHECKPOINT_TIMEOUT;
                    let mut measured_before = None;
                    let preparation = async {
                        let Some(limit) = request_context_limit else {
                            return checkpoint_manual::ManualCheckpointResult::Outcome(
                                talos_core::session::CompactOutcome::Failed,
                            );
                        };
                        let Some(source) = history_source.as_mut() else {
                            return checkpoint_manual::ManualCheckpointResult::Outcome(
                                talos_core::session::CompactOutcome::Failed,
                            );
                        };
                        if !source
                            .bind_continuation_until(&messages, persist_start, deadline)
                            .await
                        {
                            return checkpoint_manual::ManualCheckpointResult::Outcome(
                                talos_core::session::CompactOutcome::Failed,
                            );
                        }
                        let mut parts = pending_continuation_parts.clone();
                        // Once observation starts, failure/cancellation must not retry
                        // a potentially effectful or explicitly denying hook.
                        boundary_observation_error = Some(AgentError::ToolError(
                            "continuation request observation did not complete".into(),
                        ));
                        let Ok(mut plan) = self
                            .observe_provider_request_plan(
                                &hook_ctx,
                                &messages,
                                &active_tool_definitions,
                                &mut parts,
                                &private_tokens,
                                Some(&private_replays),
                                Some(source),
                            )
                            .await
                        else {
                            return checkpoint_manual::ManualCheckpointResult::Outcome(
                                talos_core::session::CompactOutcome::Failed,
                            );
                        };
                        // Preserve exactly the hook-observed request even when folding
                        // fails or is cancelled. Actor application is a separate decision.
                        boundary_observation_error = None;
                        boundary_observed_plan = Some(plan.clone());
                        if self
                            .reserve_ephemeral_images(&mut plan, &pending_images)
                            .is_err()
                        {
                            return checkpoint_manual::ManualCheckpointResult::Outcome(
                                talos_core::session::CompactOutcome::Failed,
                            );
                        }
                        measured_before = Some(plan.estimated_tokens);
                        if let Ok(mut value) = job.measurement.lock() {
                            *value = measured_before;
                        }
                        if let Some(submitted) = &job.submitted_checkpoint {
                            if !submitted
                                .matches_source(source, messages.len(), deadline)
                                .await
                            {
                                return checkpoint_manual::ManualCheckpointResult::Outcome(
                                    talos_core::session::CompactOutcome::FailedWithEstimate {
                                        before: plan.estimated_tokens,
                                        reason:
                                            talos_core::session::CompactFailureReason::Preparation,
                                    },
                                );
                            }
                            tracing::info!(
                                stage = "submitted_checkpoint_budget",
                                current_source_expired = source
                                    .deadline()
                                    .is_some_and(|bound| tokio::time::Instant::now() >= bound),
                                submitted_source_expired = submitted
                                    .source
                                    .deadline()
                                    .is_some_and(|bound| tokio::time::Instant::now() >= bound),
                                "checking submitted checkpoint preparation budget"
                            );
                            let deadline = source
                                .deadline()
                                .map_or(deadline, |bound| bound.min(deadline));
                            // The submitted binding describes source identity, not a
                            // lease on the earlier discovery's preparation budget.
                            // matches_source revalidated that identity above under this
                            // operation's deadline; live authority is checked at commit.
                            // Do not expire a new operation because reading those sources
                            // took longer than an earlier operation's work budget.
                            let before = plan.estimated_tokens;
                            let mut projection = None;
                            let result = self
                                .checkpoint_submitted_deferred(
                                    &mut plan,
                                    limit,
                                    &private_tokens,
                                    source,
                                    deadline,
                                    &submitted.payload,
                                    submitted.covered_end,
                                    &mut projection,
                                )
                                .await;
                            if let Err(error) = &result {
                                tracing::warn!(
                                    stage = "submitted_checkpoint_preparation",
                                    reason = crate::checkpoint_progress::failure_diagnostic(error),
                                    "submitted checkpoint rejected; canonical history retained"
                                );
                            }
                            match (result, projection) {
                                (Ok(()), Some(projection)) => {
                                    checkpoint_manual::ManualCheckpointResult::Candidate {
                                        projection: Box::new(projection),
                                        before,
                                        after: plan.estimated_tokens,
                                        deadline,
                                    }
                                }
                                _ => checkpoint_manual::ManualCheckpointResult::Outcome(
                                    talos_core::session::CompactOutcome::FailedWithEstimate {
                                        before,
                                        reason:
                                            talos_core::session::CompactFailureReason::Preparation,
                                    },
                                ),
                            }
                        } else {
                            self.prepare_manual_checkpoint(
                                &mut plan,
                                limit,
                                &private_tokens,
                                source,
                                deadline,
                            )
                            .await
                        }
                    };
                    tokio::select! { biased;
                        () = job.result.closed() => {},
                        result = tokio::time::timeout_at(deadline, preparation) => {
                            let result = result.unwrap_or(checkpoint_manual::ManualCheckpointResult::Outcome(
                                match measured_before {
                                    Some(before) => talos_core::session::CompactOutcome::FailedWithEstimate {
                                        before,
                                        reason: talos_core::session::CompactFailureReason::Timeout,
                                    },
                                    None => talos_core::session::CompactOutcome::Failed,
                                }));
                            let _ = job.result.send(result);
                        },
                    }
                }
                if let Ok(Some(batch)) = injected.await {
                    // New steering input creates a different request and must be observed.
                    boundary_observed_plan = None;
                    boundary_observation_error = None;
                    let injected_messages = Self::structured_session_inputs(&batch.items);
                    pending_images.retain(|image| image.disclosure().is_none());
                    drop(desktop.take());
                    desktop = begin_task(
                        computer_task::actionable(&injected_messages),
                        Some(batch.submission_id.as_str()),
                    );
                    messages.extend(injected_messages);
                    if let Some(snapshot_tx) = &snapshot_tx {
                        let _ = snapshot_tx.send(self.persistence_snapshot(
                            &messages[persist_start..],
                            &private_tokens,
                            Some(&private_replays),
                        ));
                    }
                    if let Some(boundary_ack_tx) = &boundary_ack_tx {
                        let (projected, confirmation) = tokio::sync::oneshot::channel();
                        if boundary_ack_tx
                            .send(SteeringBoundaryAcknowledgement {
                                submission_id: batch.submission_id,
                                projected,
                            })
                            .is_ok()
                        {
                            let _ = confirmation.await;
                        }
                    }
                }
            }
            if let Ok(execution) = checkpoint_tools::EXECUTION.try_with(Clone::clone)
                && let Some((receipt, applied)) = execution.terminal().await
            {
                if applied && self.tools.is_builtin_instance("history_search") {
                    repeats.checkpoint_applied();
                }
                pending_checkpoint_receipt = Some(receipt);
            }
        };

        recovery.report_unattempted(event_tx.as_ref());
        drop(desktop);
        let (result, final_status) = if let Some(error) = computer_error() {
            (Err(error), TurnStatus::Denied)
        } else {
            (result, final_status)
        };
        if final_status == TurnStatus::DoomLoopDetected
            && let Ok(reason) = &result
        {
            let content = private_tokens.project(reason);
            if let Some(tx) = &event_tx {
                let _ = tx.send(AgentEvent::TextDelta {
                    delta: content.clone(),
                });
            }
            messages.push(Message::Assistant {
                content,
                tool_calls: vec![],
                reasoning: None,
            });
        }
        self.emit_turn_complete(&hook_ctx, final_status).await;

        // Always extract the normalized partial messages from persist_start.
        // On success, these are the complete turn messages. On error, they may
        // contain valid completed tool exchanges that the session layer should
        // persist. Incomplete streamed assistant fragments are never pushed to
        // `messages` — only finalized assistant messages with complete tool
        // calls are (SESSION-006 / I135).
        let final_snapshot = self.persistence_snapshot(
            &messages[persist_start..],
            &private_tokens,
            Some(&private_replays),
        );
        let partial_messages = final_snapshot.messages.clone();
        if let Some(snapshot_tx) = &snapshot_tx {
            let _ = snapshot_tx.send(final_snapshot);
        }
        if let (Some(observer), Some(limit), Some((mut plan, appended_start))) = (
            checkpoint_observer.as_ref(),
            request_context_limit,
            maintenance_plan,
        ) {
            // Retain the last actual request's prompt, schemas, projection and
            // image reserve. Add only finalized output since that dispatch;
            // never rerun hooks or issue a post-turn summarization request.
            plan.messages
                .extend(self.persistence_projection_with_tokens(
                    &messages[appended_start..],
                    &private_tokens,
                    Some(&private_replays),
                ));
            let estimated = self
                .estimate_provider_request_tokens(&plan.messages, &plan.tool_definitions)
                .saturating_add(plan.ephemeral_image_tokens);
            observer.post_turn_pressure.record(estimated, limit);
        }
        (result, partial_messages)
    }

    fn persistence_projection_with_tokens(
        &self,
        messages: &[Message],
        private_tokens: &transient_text::PrivateTokens,
        private_replays: Option<&private_replay::PrivateReplayStore>,
    ) -> Vec<Message> {
        let mut tool_names = HashMap::<String, String>::new();
        messages
            .iter()
            .map(|message| match message {
                Message::Assistant { tool_calls, .. }
                    if private_replays.is_some_and(|store| store.owns_projection(message)) =>
                {
                    for call in tool_calls {
                        tool_names.insert(call.id.clone(), call.name.clone());
                    }
                    message.clone()
                }
                Message::Assistant {
                    content,
                    tool_calls,
                    reasoning,
                } => Message::Assistant {
                    content: private_tokens.project(content),
                    tool_calls: tool_calls
                        .iter()
                        .map(|call| {
                            tool_names.insert(call.id.clone(), call.name.clone());
                            let mut projected = call.clone();
                            if let Some(tool) = self.tools.get(&call.name) {
                                projected.input = tool.project_input(&call.input);
                            }
                            private_tokens.project_value(&mut projected.input);
                            projected
                        })
                        .collect(),
                    reasoning: reasoning.as_ref().map(|reasoning| {
                        let mut projected = reasoning.clone();
                        for block in &mut projected.blocks {
                            if let talos_core::message::ReasoningBlock::Plain { text } = block {
                                *text = private_tokens.project(text);
                            }
                        }
                        projected.blocks.retain(|block| match block {
                            ReasoningBlock::Thinking { text, .. } => {
                                private_tokens.project(text) == *text
                            }
                            _ => true,
                        });
                        projected
                    }),
                },
                Message::Tool { result } => {
                    let content = tool_names
                        .get(&result.tool_use_id)
                        .and_then(|name| self.tools.get(name))
                        .map(|tool| {
                            let execution = talos_core::tool::ToolResult {
                                content: result.content.clone(),
                                is_error: result.is_error,
                                continuations: Vec::new(),
                                todo_presentation: None,
                            };
                            tool.project_result(&execution).persistence_content
                        })
                        .unwrap_or_else(|| result.content.clone());
                    Message::Tool {
                        result: MessageToolResult {
                            tool_use_id: result.tool_use_id.clone(),
                            content: private_tokens.project(&content),
                            is_error: result.is_error,
                        },
                    }
                }
                _ => message.clone(),
            })
            .collect()
    }

    // Reuse the existing dynamic suffix and hook output. Rebuilding the whole
    // message would read a new Todo snapshot and rerun potentially effectful hooks.
    fn refresh_turn_prompt(
        &self,
        messages: &mut [Message],
        prompt: &mut TurnPrompt,
        definitions: &[talos_core::provider::ToolDefinition],
        protocol: talos_core::tool::ToolProtocol,
    ) -> AgentResult<()> {
        let Some(Message::System {
            content,
            cache_markers,
        }) = messages.get_mut(prompt.index)
        else {
            return Err(AgentError::UnexpectedEvent("missing turn prompt".into()));
        };
        if !content.is_char_boundary(prompt.prefix_len) {
            return Err(AgentError::UnexpectedEvent(
                "invalid turn prompt boundary".into(),
            ));
        }
        let mut builder = self.prompt_builder.clone().with_protocol(protocol);
        builder.sync_presented_tools(&self.tools, &self.tool_definitions, definitions);
        let prefix = builder.build_stable_prefix();
        content.replace_range(..prompt.prefix_len, &prefix);
        if let Some(marker) = cache_markers.first_mut() {
            marker.length = prefix.len();
        }
        prompt.prefix_len = prefix.len();
        prompt.protocol = protocol;
        Ok(())
    }

    fn apply_tool_continuations(
        &self,
        results: &[talos_core::tool::ToolResult],
        policy: &mut ToolPresentationPolicy,
        tool_definitions: &mut Vec<talos_core::provider::ToolDefinition>,
        presented_tool_names: &mut HashSet<String>,
    ) -> bool {
        let mut changed = false;
        for continuation in results
            .iter()
            .flat_map(|result| result.continuations.iter())
        {
            if continuation.is_tool_disclosure() {
                if !policy.tools.iter().any(|tool| tool == &continuation.tool) {
                    policy.tools.push(continuation.tool.clone());
                    changed = true;
                }
            } else {
                let backend = &continuation.backend;
                if !policy.allows_backend(&continuation.tool, backend) {
                    policy
                        .backends
                        .push(talos_core::tool::ToolBackendDisclosure::new(
                            continuation.tool.clone(),
                            backend.clone(),
                        ));
                    changed = true;
                }
            }
        }

        if changed {
            let (_, mut definitions, mut names) =
                describe_presented_tools(&self.tools, policy, self.image_input_supported);
            // A disclosure for another tool cannot add, remove or retarget
            // the desktop bound to this turn's prompt and original calls.
            if self
                .tools
                .get("computer")
                .is_some_and(|t| t.session_computer().is_some())
            {
                definitions.retain(|d| d.name != "computer");
                names.remove("computer");
                if let Some(selected) = tool_definitions.iter().find(|d| d.name == "computer") {
                    names.insert(selected.name.clone());
                    definitions.push(selected.clone());
                    definitions.sort_by(|a, b| a.name.cmp(&b.name));
                }
            }
            if *tool_definitions == definitions {
                return false;
            }
            *tool_definitions = definitions;
            *presented_tool_names = names;
        }
        changed
    }
}

fn sanitize_protocol_error_text(text: &str) -> String {
    let mut bounded = text.chars().take(240).collect::<String>();
    for secret in ["token", "authorization", "api_key", "password"] {
        if bounded.to_ascii_lowercase().contains(secret) {
            bounded = "provider protocol response was invalid".to_owned();
            break;
        }
    }
    bounded
}

fn is_protocol_recovery_eligible(message: &str) -> bool {
    let lower = message.to_ascii_lowercase();
    [
        "protocol",
        "malformed tool",
        "invalid tool call",
        "tool arguments",
        "tool frame",
    ]
    .iter()
    .any(|marker| lower.contains(marker))
}

fn sanitize_protocol_error(error: &ProviderError) -> String {
    sanitize_protocol_error_text(&error.to_string())
}

#[allow(warnings)]
#[cfg(test)]
mod tests;

#[cfg(test)]
mod i169_shell_compression_regression {
    use super::should_compress_shell_output;

    #[test]
    fn production_shell_compression_predicate_covers_bash_and_powershell_only() {
        assert!(should_compress_shell_output("bash"));
        assert!(should_compress_shell_output("powershell"));
        assert!(!should_compress_shell_output("read"));
        assert!(!should_compress_shell_output("fetch_url"));
    }
}
