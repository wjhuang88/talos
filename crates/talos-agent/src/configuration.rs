//! Agent construction and runtime configuration.

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;

use talos_core::provider::ToolDefinition;
use talos_core::tool::{AgentTool, ToolPresentationPolicy, ToolProtocol, ToolRegistry};
use talos_permission::{
    InteractionCapability, PermissionContext, PermissionEngine, PermissionMode,
    PermissionSessionState,
};
use talos_plugin::HookRegistry;
use talos_sandbox::SandboxProvider;
use talos_skill::SkillIndex;
use tokio_util::sync::CancellationToken;

use crate::prompt::{ActivatedSkillContext, ContextFile, SystemPromptBuilder, ToolDescription};
use crate::{
    Agent, RequestBudgetSpec, SandboxFallbackHandler, SandboxFallbackPolicy,
    TodoSectionProviderCallback,
};

impl Agent {
    /// Selects the per-turn storage policy for authorized command output.
    /// The default keeps reports in memory only.
    #[must_use]
    pub fn with_command_output_storage(mut self, storage: crate::CommandOutputStorage) -> Self {
        self.command_output_storage = storage;
        self
    }

    /// Default number of consecutive equivalent failures before the model gets guidance.
    pub const DEFAULT_TOOL_FAILURE_THRESHOLD: std::num::NonZeroU32 =
        std::num::NonZeroU32::new(3).expect("three is positive");

    /// Sends guidance in the result that reaches this threshold. Exact repeats
    /// receive feedback without execution until the model changes course.
    /// The streak resets on success and at the start of each turn.
    #[must_use]
    pub fn with_tool_failure_threshold(mut self, threshold: std::num::NonZeroU32) -> Self {
        self.tool_failure_threshold = threshold;
        self
    }

    /// Sets the total budget for one permission decision and final hook gate.
    /// Prepared normal-tool continuations share one absolute admission deadline;
    /// admitted execution has a separate cumulative wall-clock budget.
    #[must_use]
    pub fn with_permission_deadline(mut self, deadline: std::time::Duration) -> Self {
        self.permission_deadline = deadline;
        self
    }
    /// Installs the authoritative permission Session and optional surface resolver.
    #[must_use]
    pub fn with_permission_pipeline(
        mut self,
        state: Arc<PermissionSessionState>,
        context: PermissionContext,
        resolver: Option<Arc<dyn crate::permission_pipeline::ApprovalResolver>>,
    ) -> Self {
        self.permission_pipeline = Some(Arc::new(
            crate::permission_pipeline::PermissionPipeline::new(state, context, resolver),
        ));
        self
    }

    /// Attaches a bounded surface approval resolver to the Agent-owned pipeline.
    #[must_use]
    pub fn with_approval_resolver(
        mut self,
        resolver: Arc<dyn crate::permission_pipeline::ApprovalResolver>,
    ) -> Self {
        let state = self
            .permission_pipeline
            .as_ref()
            .map(|pipeline| pipeline.state());
        if let Some(state) = state {
            let context = PermissionContext::new(
                PermissionMode::Interactive,
                InteractionCapability::Available,
            );
            self = self.with_permission_pipeline(state, context, Some(resolver));
        }
        self
    }

    /// Creates a new agent with the given language model provider and tool
    /// registry.
    ///
    /// # Security
    ///
    /// **This constructor is unsafe-by-policy**: no permission engine and no
    /// sandbox are configured. Every tool call is executed directly without
    /// any security gating. It exists **for unit tests only**; production
    /// run paths must use [`Agent::with_security`] to attach a permission
    /// engine and a sandbox provider.
    ///
    /// See `docs/decisions/007-process-hardening-unsafe.md` and the ARCH
    /// remediation review (R0 #ARCH-S2) for context.
    #[deprecated(
        note = "Agent::new() has NO permission engine and NO sandbox; use Agent::with_security(). See docs/decisions/007-process-hardening-unsafe.md and ARCH review."
    )]
    #[must_use]
    pub fn new(
        provider: Arc<dyn talos_core::provider::LanguageModel>,
        tools: ToolRegistry,
    ) -> Self {
        let tool_presentation_policy = ToolPresentationPolicy::full();
        let (descriptions, tool_definitions, presented_tool_names) =
            describe_presented_tools(&tools, &tool_presentation_policy, false);
        let prompt_builder = SystemPromptBuilder::new()
            .with_workspace_info("Workspace root: .")
            .with_notebook_binding(tools.is_builtin_instance("memory"))
            .with_tools(descriptions);
        Self {
            provider,
            tool_protocol: ToolProtocol::Native,
            tools,
            permission_pipeline: None,
            permission_deadline: std::time::Duration::from_secs(300),
            sandbox: None,
            sandbox_fallback_policy: SandboxFallbackPolicy::Deny,
            sandbox_fallback_handler: None,
            workspace_root: PathBuf::from("."),
            prompt_builder,
            hook_registry: Arc::new(HookRegistry::new()),
            workspace_context: None,
            tool_definitions,
            presented_tool_names,
            enforce_tool_presentation_policy: false,
            tool_presentation_policy,
            cached_stable_prefix: std::sync::Mutex::new(None),
            todo_section_provider: None,
            provider_key: None,
            model_id: None,
            replay_reasoning: true,
            bash_compression_enabled: false,
            tool_output_threshold: 4000,
            command_output_storage: crate::CommandOutputStorage::default(),
            tool_failure_threshold: Self::DEFAULT_TOOL_FAILURE_THRESHOLD,
            image_input_supported: false,
            request_budget_spec: RequestBudgetSpec::default(),
            checkpoint_session: Default::default(),
            checkpoint_sequence: std::sync::atomic::AtomicU64::new(0),
            checkpoint_attempts: std::sync::Mutex::new(Default::default()),
            checkpoint_projection_state: std::sync::Mutex::new(None),
            checkpoint_result_receipts: std::sync::Mutex::new(Default::default()),
            background_jobs: None,
            protocol_capability_cache: talos_core::tool::ProtocolCapabilityCache::new(),
            execution_ledger: crate::execution_ledger::ExecutionLedger::default(),
            computer_session: uuid::Uuid::new_v4(),
            tool_cleanup: crate::tool_cleanup::ToolCleanup::default(),
        }
    }

    /// Creates a new agent with security controls enabled.
    ///
    /// # Arguments
    ///
    /// * `provider` — The language model provider.
    /// * `tools` — Registry of tools available to the agent.
    /// * `permission_engine` — Optional permission engine for gating tool calls.
    ///   When `Some`, every tool call is evaluated before execution.
    /// * `sandbox` — Optional sandbox provider for bash tool execution.
    ///   When `Some`, bash commands run within the sandbox environment.
    /// * `workspace_root` — The workspace root directory, used for sandbox
    ///   configuration and path resolution.
    #[must_use]
    pub fn with_security(
        provider: Arc<dyn talos_core::provider::LanguageModel>,
        tools: ToolRegistry,
        permission_engine: Option<Arc<PermissionEngine>>,
        sandbox: Option<Box<dyn SandboxProvider>>,
        workspace_root: PathBuf,
    ) -> Self {
        Self::with_security_and_hooks(
            provider,
            tools,
            permission_engine,
            sandbox,
            workspace_root,
            Arc::new(HookRegistry::new()),
        )
    }

    /// Creates an agent with an explicit sandbox fallback policy.
    #[must_use]
    pub fn with_security_and_sandbox_fallback(
        provider: Arc<dyn talos_core::provider::LanguageModel>,
        tools: ToolRegistry,
        permission_engine: Option<Arc<PermissionEngine>>,
        sandbox: Option<Box<dyn SandboxProvider>>,
        workspace_root: PathBuf,
        sandbox_fallback_policy: SandboxFallbackPolicy,
        sandbox_fallback_handler: Option<Arc<dyn SandboxFallbackHandler>>,
    ) -> Self {
        Self::with_security_and_hooks_and_sandbox_fallback(
            provider,
            tools,
            permission_engine,
            sandbox,
            workspace_root,
            Arc::new(HookRegistry::new()),
            sandbox_fallback_policy,
            sandbox_fallback_handler,
        )
    }

    /// Creates a new agent with security controls and a shared hook registry.
    #[must_use]
    pub fn with_security_and_hooks(
        provider: Arc<dyn talos_core::provider::LanguageModel>,
        tools: ToolRegistry,
        permission_engine: Option<Arc<PermissionEngine>>,
        sandbox: Option<Box<dyn SandboxProvider>>,
        workspace_root: PathBuf,
        hook_registry: Arc<HookRegistry>,
    ) -> Self {
        Self::with_security_and_hooks_and_sandbox_fallback(
            provider,
            tools,
            permission_engine,
            sandbox,
            workspace_root,
            hook_registry,
            SandboxFallbackPolicy::Deny,
            None,
        )
    }

    /// Creates an agent with security controls, hooks, and sandbox fallback.
    #[must_use]
    #[allow(clippy::too_many_arguments)]
    pub fn with_security_and_hooks_and_sandbox_fallback(
        provider: Arc<dyn talos_core::provider::LanguageModel>,
        tools: ToolRegistry,
        permission_engine: Option<Arc<PermissionEngine>>,
        sandbox: Option<Box<dyn SandboxProvider>>,
        workspace_root: PathBuf,
        hook_registry: Arc<HookRegistry>,
        sandbox_fallback_policy: SandboxFallbackPolicy,
        sandbox_fallback_handler: Option<Arc<dyn SandboxFallbackHandler>>,
    ) -> Self {
        let mut tools = tools;
        crate::command_output::register(&mut tools);
        let tool_presentation_policy = ToolPresentationPolicy::runtime_default();
        let (descriptions, tool_definitions, presented_tool_names) =
            describe_presented_tools(&tools, &tool_presentation_policy, false);

        let prompt_builder = SystemPromptBuilder::new()
            .with_workspace_info(format!("Workspace root: {}", workspace_root.display()))
            .with_notebook_binding(tools.is_builtin_instance("memory"))
            .with_tools(descriptions);

        let permission_pipeline = permission_engine.map(|engine| {
            Arc::new(crate::permission_pipeline::PermissionPipeline::new(
                Arc::new(PermissionSessionState::new((*engine).clone())),
                PermissionContext::new(
                    PermissionMode::Headless,
                    InteractionCapability::Unavailable,
                ),
                None,
            ))
        });

        Self {
            provider,
            tool_protocol: ToolProtocol::Native,
            tools,
            permission_pipeline,
            permission_deadline: std::time::Duration::from_secs(300),
            sandbox: sandbox.map(Arc::from),
            sandbox_fallback_policy,
            sandbox_fallback_handler,
            workspace_root,
            prompt_builder,
            hook_registry,
            workspace_context: None,
            tool_definitions,
            presented_tool_names,
            enforce_tool_presentation_policy: true,
            tool_presentation_policy,
            cached_stable_prefix: std::sync::Mutex::new(None),
            todo_section_provider: None,
            provider_key: None,
            model_id: None,
            replay_reasoning: true,
            bash_compression_enabled: false,
            tool_output_threshold: 4000,
            command_output_storage: crate::CommandOutputStorage::default(),
            tool_failure_threshold: Self::DEFAULT_TOOL_FAILURE_THRESHOLD,
            image_input_supported: false,
            request_budget_spec: RequestBudgetSpec::default(),
            checkpoint_session: Default::default(),
            checkpoint_sequence: std::sync::atomic::AtomicU64::new(0),
            checkpoint_attempts: std::sync::Mutex::new(Default::default()),
            checkpoint_projection_state: std::sync::Mutex::new(None),
            checkpoint_result_receipts: std::sync::Mutex::new(Default::default()),
            background_jobs: None,
            protocol_capability_cache: talos_core::tool::ProtocolCapabilityCache::new(),
            execution_ledger: crate::execution_ledger::ExecutionLedger::default(),
            computer_session: uuid::Uuid::new_v4(),
            tool_cleanup: crate::tool_cleanup::ToolCleanup::default(),
        }
    }

    /// Configures reasoning origin identity and replay behavior (ADR-034).
    #[must_use]
    pub fn with_reasoning_identity(
        mut self,
        provider_key: Option<String>,
        model_id: Option<String>,
        replay: bool,
    ) -> Self {
        self.invalidate_checkpoint_projection();
        self.provider_key = provider_key;
        self.model_id = model_id;
        self.replay_reasoning = replay;
        self
    }

    /// Applies the exact Provider output reserve and conservative input policy.
    pub fn set_request_budget_spec(&mut self, spec: RequestBudgetSpec) {
        self.invalidate_checkpoint_projection();
        self.request_budget_spec = spec;
    }

    #[must_use]
    pub fn request_budget_spec(&self) -> RequestBudgetSpec {
        self.request_budget_spec
    }

    /// Sets a callback for injecting bounded active session todos into the dynamic prompt suffix.
    ///
    /// The callback returns already-formatted advisory text. Each new prompt
    /// assembly reads one snapshot. Retries and tool continuations in the same
    /// turn retain that snapshot outside the stable prefix.
    pub fn set_todo_section_provider(&mut self, provider: Arc<TodoSectionProviderCallback>) {
        self.todo_section_provider = Some(provider);
    }

    /// Enables or disables bash output compression for model context.
    ///
    /// When enabled, keep the last 30 lines of successful shell output and
    /// mark earlier omissions. Built-in results over the byte budget use a
    /// preview of both streams. The UI receives the original display projection.
    ///
    /// Default: disabled (false).
    #[must_use]
    pub fn with_bash_compression(mut self, enabled: bool) -> Self {
        self.bash_compression_enabled = enabled;
        self
    }

    /// Enables or disables the `read_image` tool presentation based on the
    /// active model's image input capability (ADR-051 / I154).
    ///
    /// When `true`, `read_image` is included in the tool definitions sent to
    /// the provider. When `false` (default), the tool is registered but not
    /// presented — model calls to it are rejected by the presentation policy.
    #[must_use]
    pub fn with_image_input_supported(mut self, supported: bool) -> Self {
        if self.image_input_supported != supported {
            self.set_image_input_supported(supported);
        }
        self
    }

    /// Sets image input capability on an existing agent (ADR-051 / I154).
    /// Rebuilds `presented_tool_names` and `tool_definitions` to reflect
    /// the new capability state.
    pub fn set_image_input_supported(&mut self, supported: bool) {
        self.image_input_supported = supported;
        self.set_tools(Vec::new());
    }

    /// Overrides descriptions of currently presented tools in the system prompt.
    ///
    /// The registry and presentation policy determine membership, tool families
    /// and parameters. Omitted tools retain their descriptions. The notebook
    /// always describes its bound scopes.
    pub fn set_tools(&mut self, tools: Vec<ToolDescription>) {
        self.enforce_tool_presentation_policy = true;
        self.refresh_presented_tools(&tools);
    }

    pub(crate) fn refresh_presented_tools(&mut self, overrides: &[ToolDescription]) {
        self.invalidate_checkpoint_projection();
        let (mut descriptions, definitions, names) = describe_presented_tools(
            &self.tools,
            &self.tool_presentation_policy,
            self.image_input_supported,
        );
        self.tool_definitions = definitions;
        self.presented_tool_names = names;
        for entry in &mut descriptions {
            if entry.name == "memory" && self.tools.is_builtin_instance("memory") {
                continue;
            }
            if let Some(host) = overrides.iter().find(|host| host.name == entry.name)
                && !host.description.trim().is_empty()
            {
                entry.description.clone_from(&host.description);
            }
        }
        self.update_prompt_builder(true, |builder| builder.with_tools(descriptions));
    }

    /// Sets which registered tool families are presented to the model.
    ///
    /// The executable [`ToolRegistry`] is unchanged. Calls to registered tools
    /// that were not presented return a recoverable tool error instead of
    /// executing silently.
    pub fn set_tool_presentation_policy(&mut self, policy: ToolPresentationPolicy) {
        self.tool_presentation_policy = policy;
        self.set_tools(Vec::new());
    }

    /// Sets the provider tool-call protocol.
    ///
    /// Automatic selection is resolved here, before constructing any request prompt.
    /// The prompt and sealed request retain the same selection until reconfigured.
    pub fn set_tool_protocol(&mut self, protocol: ToolProtocol) {
        let protocol = self.resolve_tool_protocol(protocol);
        self.invalidate_checkpoint_projection();
        self.tool_protocol = protocol;
        self.update_prompt_builder(true, |builder| builder.with_protocol(protocol));
    }

    /// Resolves an automatic protocol selection against this agent's scoped capability cache.
    ///
    /// The returned value is always concrete (never [`ToolProtocol::Auto`]), so callers can
    /// seal it into a request plan and use the same protocol for prompt, serialization and
    /// response parsing. Unknown capability evidence deliberately falls back to compatibility.
    pub(crate) fn resolve_tool_protocol(&self, protocol: ToolProtocol) -> ToolProtocol {
        if protocol == ToolProtocol::Auto {
            let probe = if let Some(scope) = self.provider.protocol_capability_scope() {
                if let Some(cached) = self.protocol_capability_cache.get(&scope) {
                    cached
                } else {
                    let probe = self.provider.protocol_capabilities();
                    self.protocol_capability_cache.insert(scope, probe);
                    probe
                }
            } else {
                self.provider.protocol_capabilities()
            };
            probe.select()
        } else {
            protocol
        }
    }

    pub(crate) async fn resolve_tool_protocol_for_definitions(
        &self,
        protocol: ToolProtocol,
        definitions: &[talos_core::provider::ToolDefinition],
    ) -> ToolProtocol {
        if protocol != ToolProtocol::Auto {
            return protocol;
        }
        let probe = if let Some(scope) = self.provider.protocol_capability_scope() {
            if let Some(cached) = self.protocol_capability_cache.get(&scope) {
                cached
            } else {
                let value = self.provider.probe_protocol_capabilities(definitions).await;
                self.protocol_capability_cache.insert(scope, value);
                value
            }
        } else {
            self.provider.probe_protocol_capabilities(definitions).await
        };
        probe.select()
    }

    /// Sets the skill index for the system prompt builder.
    ///
    /// Only Level 0 metadata (name, description, triggers) is included.
    pub fn set_skill_index(&mut self, skills: Vec<SkillIndex>) {
        self.update_prompt_builder(true, |builder| builder.with_skill_index(skills));
    }

    /// Sets explicitly activated Level 1/2 Skill content for the system prompt.
    ///
    /// The caller must load, bound, and validate this content before passing it
    /// here. Changing activated Skill content invalidates the stable prefix.
    pub fn set_activated_skill_context(&mut self, context: Option<ActivatedSkillContext>) {
        self.update_prompt_builder(true, |builder| builder.with_activated_skill(context));
    }

    /// Sets the context files for the system prompt builder.
    ///
    /// Typically loaded from `AGENTS.md` files via [`crate::context::ContextLoader`].
    pub fn set_context_files(&mut self, files: Vec<ContextFile>) {
        self.update_prompt_builder(false, |builder| builder.with_context_files(files));
    }

    /// Sets user-specific instructions for the system prompt builder.
    pub fn set_user_preferences(&mut self, prefs: String) {
        self.update_prompt_builder(false, |builder| builder.with_user_preferences(prefs));
    }

    /// Sets a custom prompt that replaces the default identity.
    pub fn set_custom_prompt(&mut self, prompt: String) {
        self.update_prompt_builder(true, |builder| builder.with_custom_prompt(prompt));
    }

    /// Sets an append prompt that is added at the end of the system prompt.
    pub fn set_append_prompt(&mut self, prompt: String) {
        self.update_prompt_builder(false, |builder| builder.with_append_prompt(prompt));
    }

    /// Clears the append prompt, removing any previously set value.
    pub fn clear_append_prompt(&mut self) {
        self.prompt_builder.clear_append_prompt();
    }

    /// Sets the append prompt to an optional value.
    ///
    /// Use `None` to clear the append prompt, or `Some(prompt)` to set it.
    pub fn set_append_prompt_opt(&mut self, prompt: Option<String>) {
        self.prompt_builder.set_append_prompt_opt(prompt);
    }

    /// Assembles and returns the full system prompt from all configured components.
    ///
    /// Components are assembled in the optimal order for caching:
    /// identity, tools, skill index, context files, user preferences,
    /// and append prompt (if provided).
    #[must_use]
    pub fn build_system_prompt(&self) -> String {
        let (_, presented, _) = describe_presented_tools(
            &self.tools,
            &self.tool_presentation_policy,
            self.image_input_supported,
        );
        let (builder, _) = self.prompt_for_request(self.tool_protocol, &presented);
        builder.build()
    }

    /// The flag indicates whether the configured prefix cache is still valid.
    pub(crate) fn prompt_for_request(
        &self,
        protocol: ToolProtocol,
        presented: &[ToolDefinition],
    ) -> (SystemPromptBuilder, bool) {
        let mut builder = self.prompt_builder.clone().with_protocol(protocol);
        if let Some(provider) = &self.todo_section_provider {
            builder = builder.with_todo_section(provider());
        }
        let changed = builder.sync_presented_tools(&self.tools, &self.tool_definitions, presented);
        (builder, !changed && protocol == self.tool_protocol)
    }

    /// Returns a [`CancellationToken`] that can be used to cancel the current
    /// turn. The caller is responsible for storing and triggering this token.
    ///
    /// Note: The token itself does not interrupt the provider stream; it is
    /// provided for the caller to coordinate cancellation at a higher level.
    #[must_use]
    pub fn cancellation_token(&self) -> CancellationToken {
        CancellationToken::new()
    }

    pub(crate) fn update_prompt_builder(
        &mut self,
        invalidate_stable_prefix: bool,
        update: impl FnOnce(SystemPromptBuilder) -> SystemPromptBuilder,
    ) {
        self.prompt_builder = update(std::mem::take(&mut self.prompt_builder));
        if invalidate_stable_prefix {
            self.invalidate_stable_prefix_cache();
        }
    }

    pub(crate) fn invalidate_stable_prefix_cache(&self) {
        *self
            .cached_stable_prefix
            .lock()
            .expect("cache lock poisoned") = None;
    }
}

pub(crate) fn describe_presented_tools(
    tools: &ToolRegistry,
    policy: &ToolPresentationPolicy,
    image_input_supported: bool,
) -> (Vec<ToolDescription>, Vec<ToolDefinition>, HashSet<String>) {
    let mut selected: Vec<&dyn AgentTool> = tools
        .list()
        .into_iter()
        .filter(|tool| image_input_supported || tool.name() != "read_image")
        .filter(|tool| policy.allows_tool(*tool))
        .collect();
    selected.sort_by(|a, b| a.name().cmp(b.name()));

    let descriptions: Vec<ToolDescription> = selected
        .iter()
        .map(|tool| {
            let backends = policy.backend_set_for(tool.name());
            ToolDescription {
                name: tool.name().to_string(),
                description: tool.description_for_backends(&backends),
                parameters: if tool.name() == "computer" {
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        tool.computer_access_schema(image_input_supported)
                    }))
                    .unwrap_or_else(|_| {
                        Some(serde_json::json!({
                            "type": "object", "additionalProperties": false, "properties": {}
                        }))
                    })
                    .unwrap_or_else(|| tool.parameters_for_backends(&backends))
                } else {
                    tool.parameters_for_backends(&backends)
                },
                family: tool.family(),
            }
        })
        .collect();

    let tool_definitions = descriptions
        .iter()
        .map(|tool| ToolDefinition {
            name: tool.name.clone(),
            description: tool.description.clone(),
            parameters: tool.parameters.clone(),
        })
        .collect();
    let presented_tool_names = descriptions.iter().map(|tool| tool.name.clone()).collect();

    (descriptions, tool_definitions, presented_tool_names)
}
