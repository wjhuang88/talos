//! Single production construction boundary for TUI Session runtimes.
//!
//! Every initial or replacement Actor is built from the same authoritative
//! Config and shared permission state. Derived credentials, model limits,
//! provider options, MCP topology, plugins and capabilities are resolved at the
//! moment of construction rather than cached by the lifecycle loop.

use std::path::PathBuf;
use std::sync::Arc;

use anyhow::{Context, Result, anyhow};
use talos_agent::{
    Agent, PendingSchedulerActor,
    auto_resolver::{
        AutoPermissionControl, AutoPermissionResolver, ManagedWorkspaceLease,
        ProviderAutoPermissionAssessor,
    },
    session::AppServerSession,
};
use talos_config::Config;
use talos_conversation::LoadedPluginDiagnostic;
use talos_core::message::Message;
use talos_core::session::{RuntimePolicy, SessionConfig, SessionHandle};
use talos_core::tool::ToolPresentationPolicy;
use talos_plugin::HookRegistry;
use talos_session::{Session, SessionManager};

use crate::mcp_runtime::McpSessionRuntime;
use crate::mode_runtime::{
    context_files_for_agent, session_metadata_for_model, set_image_input_capability,
    set_request_budget_spec, set_todo_prompt_provider,
};
use crate::model_lifecycle::materialize_runtime_model_config;
use crate::provider_setup::ProviderOwner;
use crate::registry::{
    TuiApprovalHandler, prepare_session_plugins, register_loaded_plugins,
    register_tui_permission_aware_tools,
};
use crate::session_transition::SessionPlugins;
use crate::skill_runtime::{RuntimeSkills, apply_runtime_skills, discover_runtime_skills};
use talos_tools::CapStdAtomicCreateCapability;

/// Supplies a managed tool for the session being prepared, including after a session switch.
pub(crate) type SessionComputerTool = Arc<
    dyn Fn(uuid::Uuid) -> Option<Arc<talos_tools::computer_host::ManagedComputerTool>>
        + Send
        + Sync,
>;

/// Inputs that are stable across all runtime reconstructions in one TUI process.
#[derive(Clone)]
pub(crate) struct TuiRuntimeBuilder {
    #[cfg(test)]
    provider_override: Option<Arc<dyn talos_core::provider::LanguageModel>>,
    computer: Option<SessionComputerTool>,
    hooks: Arc<HookRegistry>,
    workspace_root: PathBuf,
    session_manager: SessionManager,
    notebook_profile: Option<talos_runtime::local_storage::LocalStorageProfile>,
    approval_handler: Arc<TuiApprovalHandler>,
    plugin_packages: Arc<Vec<PathBuf>>,
    session_languages: crate::bundle::SessionChoices,
    include_workspace_context: bool,
    mock: bool,
    auto_control: Option<AutoPermissionControl>,
    auto_report_sink:
        Option<Arc<dyn Fn(talos_agent::auto_resolver::AutoDecisionReport) + Send + Sync>>,
}

pub(crate) struct PreparedTuiRuntime {
    agent: Agent,
    pending_scheduler: PendingSchedulerActor,
    provider_owner: ProviderOwner,
    mcp_runtime: McpSessionRuntime,
    runtime_config: Config,
    runtime_skills: RuntimeSkills,
    plugins: SessionPlugins,
    session: Session,
    workspace_root: PathBuf,
}

impl PreparedTuiRuntime {
    pub(crate) fn finish(self, initial_history: Vec<Message>) -> BuiltTuiRuntime {
        let (model_context_limit, _) = self.runtime_config.resolve_model_limits();
        let session_config = SessionConfig {
            runtime_policy: RuntimePolicy::interactive(),
            workspace_root: self.workspace_root,
            initial_history,
            model_context_limit,
        };
        let (handle, mut actor) = AppServerSession::new(self.agent, session_config);
        crate::session_transition::attach_session_plugins(&handle.sq_tx, self.plugins.clone());
        actor.set_persistence(
            self.session,
            session_metadata_for_model(&self.runtime_config.model, &self.runtime_config.provider),
        );
        BuiltTuiRuntime {
            handle,
            actor,
            pending_scheduler: self.pending_scheduler,
            provider_owner: self.provider_owner,
            mcp_runtime: self.mcp_runtime,
            runtime_skills: self.runtime_skills,
            loaded_plugin_diagnostics: self.plugins.loaded,
        }
    }
}

pub(crate) struct BuiltTuiRuntime {
    pub handle: SessionHandle,
    pub actor: AppServerSession,
    pub pending_scheduler: PendingSchedulerActor,
    pub provider_owner: ProviderOwner,
    pub mcp_runtime: McpSessionRuntime,
    pub runtime_skills: RuntimeSkills,
    pub loaded_plugin_diagnostics: Arc<[LoadedPluginDiagnostic]>,
}

impl TuiRuntimeBuilder {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new(
        hooks: Arc<HookRegistry>,
        workspace_root: PathBuf,
        session_manager: SessionManager,
        approval_handler: Arc<TuiApprovalHandler>,
        plugin_packages: Vec<PathBuf>,
        include_workspace_context: bool,
        mock: bool,
    ) -> Self {
        Self {
            #[cfg(test)]
            provider_override: None,
            computer: None,
            hooks,
            workspace_root,
            session_manager,
            notebook_profile: None,
            approval_handler,
            plugin_packages: Arc::new(plugin_packages),
            session_languages: Default::default(),
            include_workspace_context,
            mock,
            auto_control: None,
            auto_report_sink: None,
        }
    }

    pub(crate) fn with_notebook_profile(
        mut self,
        profile: talos_runtime::local_storage::LocalStorageProfile,
    ) -> Self {
        self.notebook_profile = Some(profile);
        self
    }

    pub(crate) fn with_session_languages(mut self, choices: crate::bundle::SessionChoices) -> Self {
        self.session_languages = choices;
        self
    }

    pub(crate) fn with_computer(mut self, computer: Option<SessionComputerTool>) -> Self {
        self.computer = computer;
        self
    }

    pub(crate) fn with_auto_control(mut self, control: AutoPermissionControl) -> Self {
        self.auto_control = Some(control);
        self
    }

    pub(crate) fn with_auto_report_sink(
        mut self,
        sink: Arc<dyn Fn(talos_agent::auto_resolver::AutoDecisionReport) + Send + Sync>,
    ) -> Self {
        self.auto_report_sink = Some(sink);
        self
    }

    #[must_use]
    pub(crate) fn workspace_root(&self) -> &std::path::Path {
        &self.workspace_root
    }

    /// Prepares Provider, MCP, tools, plugins, permissions and prompt policy
    /// without crossing a Session generation fence.
    pub(crate) async fn prepare(
        &self,
        config: &Config,
        session: &Session,
    ) -> Result<PreparedTuiRuntime> {
        let (runtime_config, resolution) = materialize_runtime_model_config(config);
        if let Some(diagnostic) = resolution.diagnostic.as_deref() {
            tracing::warn!(
                provider = %config.provider,
                model = %config.model,
                variant = ?config.variant,
                "{diagnostic}"
            );
        }

        let api_key = match runtime_config.api_key() {
            Ok(key) => key,
            Err(error) if self.mock => {
                tracing::warn!(%error, "using empty mock credential for TUI runtime construction");
                String::new()
            }
            Err(error) => return Err(anyhow!(error.to_string())),
        };
        let mut provider_owner = ProviderOwner::default();
        let provider = provider_owner.build(&runtime_config, &api_key, self.mock)?;

        #[cfg(test)]
        let provider = self.provider_override.clone().unwrap_or(provider);

        let mcp_runtime = McpSessionRuntime::start(&runtime_config.mcp, self.hooks.clone())
            .await
            .context("failed to start MCP runtime")?;
        mcp_runtime.report_startup_failures();

        let atomic_create_capability = CapStdAtomicCreateCapability::open(&self.workspace_root)
            .ok()
            .map(|value| Arc::new(value) as talos_core::tool::SharedAtomicCreateCapability);
        let search =
            crate::mode_print::search_configuration::project_search_configuration(&runtime_config)?;
        let mut registry =
            crate::mode_print::configured_registry::build_product_tool_registry_with_search(
                self.workspace_root.clone(),
                session.id,
                self.computer
                    .as_ref()
                    .and_then(|bind| bind(session.id))
                    .into_iter()
                    .map(|tool| tool as Arc<dyn talos_core::tool::AgentTool>)
                    .collect(),
                atomic_create_capability.clone(),
                None,
                search,
            )?;
        crate::registry::bind_session_worktrees(
            &mut registry,
            &self.workspace_root,
            session.id,
            self.session_manager.sessions_dir(),
            self.approval_handler.shared_engine(),
        )
        .map_err(anyhow::Error::msg)?;
        let pending_scheduler = crate::registry::register_builtin_scheduler(&mut registry)?;
        // Unchecked legacy MCP registration must never shadow an injected
        // Computer or supply a substitute when its host declines to bind.
        if mcp_runtime
            .tools()
            .iter()
            .any(|tool| tool.name() == "computer")
        {
            anyhow::bail!("Computer is reserved for a host-managed desktop");
        }
        register_tui_permission_aware_tools(
            &mut registry,
            mcp_runtime.tools(),
            self.approval_handler.clone(),
        );
        let (loaded_plugins, languages) = prepare_session_plugins(
            &mut registry,
            &self.workspace_root,
            &self.plugin_packages,
            &self.session_languages,
        )
        .await?;
        let loaded_plugin_packages =
            register_loaded_plugins(&mut registry, loaded_plugins).map_err(anyhow::Error::msg)?;

        // Reserve the protected name after loading other sources. Never
        // replace an explicit embedding or let a second tool impersonate it.
        #[cfg(any(target_os = "linux", target_os = "macos", windows))]
        let computer = if self.computer.is_none() {
            Some(crate::computer::tui::Binding::reserve(&mut registry)?)
        } else {
            None
        };

        if let Some(profile) = &self.notebook_profile {
            talos_runtime::notebook::register(
                &mut registry,
                &profile.notebook(Some(session.id)),
                &self.workspace_root,
            )
            .map_err(anyhow::Error::msg)?;
        }
        let discovery_sources = crate::registry::discovery_sources(
            &registry,
            &self.plugin_packages,
            &loaded_plugin_packages,
        );
        let fallback = self.approval_handler.clone();
        let auto_control = self
            .auto_control
            .clone()
            .unwrap_or_else(|| AutoPermissionControl::new(runtime_config.auto.enabled));
        // Shell classification only needs a managed workspace lease. Keep it available even
        // when the optional atomic-create capability cannot be opened; that capability is
        // required by the bounded write path, not by read-only shell assessment.
        let permission_state = self.approval_handler.shared_engine();
        let resolver: Arc<dyn talos_agent::permission_pipeline::ApprovalResolver> =
            ManagedWorkspaceLease::for_permission_session(
                &self.workspace_root,
                permission_state.clone(),
            )
            .ok()
            .map(|lease| {
                tracing::info!(
                    session_id = %session.id,
                    permission_session_id = %lease.session_id(),
                    provider = %runtime_config.provider,
                    model = %runtime_config.model,
                    "Auto review session binding"
                );
                let lease = atomic_create_capability
                    .clone()
                    .map_or(lease.clone(), |capability| {
                        lease.with_atomic_create_capability(capability)
                    });
                let resolver = AutoPermissionResolver::new(
                    Arc::new(ProviderAutoPermissionAssessor::new(provider.clone())),
                    fallback.clone(),
                    lease,
                    std::time::Duration::MAX,
                    auto_control,
                )
                .with_locale(runtime_config.auto.locale.as_deref());
                let resolver = if let Some(sink) = self.auto_report_sink.as_ref() {
                    resolver.with_report_sink(sink.clone())
                } else {
                    resolver
                };
                Arc::new(resolver) as Arc<dyn talos_agent::permission_pipeline::ApprovalResolver>
            })
            .unwrap_or(fallback);
        let mut agent = Agent::with_security_and_hooks(
            provider,
            registry,
            None,
            None,
            self.workspace_root.clone(),
            self.hooks.clone(),
        )
        .with_permission_pipeline(
            self.approval_handler.shared_engine(),
            talos_permission::PermissionContext::new(
                talos_permission::PermissionMode::Interactive,
                talos_permission::InteractionCapability::Available,
            ),
            Some(resolver),
        );
        agent.enable_model_checkpoint_tools()?;
        agent.set_tool_protocol(runtime_config.tool_protocol());
        set_image_input_capability(&mut agent, &runtime_config);
        set_request_budget_spec(&mut agent, &runtime_config);
        if !loaded_plugin_packages.is_empty() {
            let mut policy = ToolPresentationPolicy::runtime_default();
            for capability in loaded_plugin_packages
                .iter()
                .flat_map(|package| package.capabilities.iter())
            {
                policy = policy.disclose_tool(capability.clone());
            }
            agent.set_tool_presentation_policy(policy);
        }
        let runtime_skills =
            discover_runtime_skills(&self.workspace_root, runtime_config.skills.discover_shared)?;
        apply_runtime_skills(&mut agent, &runtime_skills);
        set_todo_prompt_provider(&mut agent, &self.session_manager, session);
        agent.set_context_files(context_files_for_agent(
            &runtime_config,
            &self.workspace_root,
            self.include_workspace_context,
        )?);

        Ok(PreparedTuiRuntime {
            provider_owner,
            agent,
            pending_scheduler,
            mcp_runtime,
            runtime_config,
            runtime_skills,
            plugins: SessionPlugins {
                #[cfg(any(target_os = "linux", target_os = "macos", windows))]
                computer,
                retired: Default::default(),
                languages,
                sources: discovery_sources,
                loaded: loaded_plugin_packages
                    .into_iter()
                    .map(|package| LoadedPluginDiagnostic {
                        name: package.name,
                        version: package.version,
                        carrier: package.carrier,
                        capabilities: package.capabilities,
                    })
                    .collect(),
            },
            session: session.clone(),
            workspace_root: self.workspace_root.clone(),
        })
    }

    /// Builds one complete TUI Actor contract from the current authoritative Config.
    pub(crate) async fn build(
        &self,
        config: &Config,
        session: &Session,
        initial_history: Vec<Message>,
    ) -> Result<BuiltTuiRuntime> {
        Ok(self.prepare(config, session).await?.finish(initial_history))
    }
}

#[cfg(test)]
#[path = "../../../tests/fixtures/notebook_scenario.rs"]
mod notebook_scenario;

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn tui_notebook_shared_scenario() {
        let workspace = tempfile::tempdir().expect("workspace");
        let home = tempfile::tempdir().expect("home");
        let root = workspace.path().to_owned();
        let profile =
            talos_runtime::local_storage::LocalStorageProfile::under_home_dir(home.path());
        profile.notebook(None).enable().expect("enable");
        let manager = profile.custom_session_manager();
        let a = manager.create_session("alpha", "workspace").expect("first");
        let b = manager.create_session("beta", "workspace").expect("second");
        let (ui, mut outputs) = tokio::sync::mpsc::unbounded_channel();
        let approvals = tokio::spawn(async move {
            let mut count = 0;
            while let Some(message) = outputs.recv().await {
                if let talos_conversation::UiOutput::ToolApprovalRequest {
                    tool_name,
                    arguments,
                    response,
                    ..
                } = message
                {
                    assert_eq!(tool_name, "memory");
                    assert!(!arguments.to_string().contains("reports in"));
                    response
                        .send(talos_core::ApprovalChoice::ApproveOnce)
                        .expect("approve");
                    count += 1;
                }
            }
            count
        });
        let approval = Arc::new(TuiApprovalHandler::new(ui, root.clone()));
        let template = TuiRuntimeBuilder::new(
            Arc::new(HookRegistry::new()),
            root,
            manager,
            approval,
            Vec::new(),
            false,
            true,
        )
        .with_notebook_profile(profile.clone());
        let config = Config::default();
        super::notebook_scenario::exercise(
            &profile,
            || a.clone(),
            async |name, provider, text| {
                let mut builder = template.clone();
                builder.provider_override = Some(provider);
                let session = if name == "alpha" { &a } else { &b };
                let prepared = builder
                    .prepare(&config, session)
                    .await
                    .expect("TUI prepare");
                let answer = tokio::time::timeout(
                    std::time::Duration::from_secs(15),
                    prepared.agent.run(text.into()),
                )
                .await
                .expect("TUI approval")
                .expect("turn");
                assert_eq!(answer, "done");
            },
        )
        .await;
        drop(template);
        assert!(approvals.await.expect("approvals") > 0);
    }

    #[tokio::test]
    async fn preparing_each_session_resolves_its_own_computer_binding() {
        let workspace = tempfile::tempdir().expect("workspace");
        let root = workspace.path().to_owned();
        let manager = SessionManager::with_dir(root.join("sessions"));
        let first = manager
            .create_session("first", "workspace")
            .expect("first session");
        let second = manager
            .create_session("second", "workspace")
            .expect("second session");
        let (ui, _outputs) = tokio::sync::mpsc::unbounded_channel();
        let approval = Arc::new(TuiApprovalHandler::new(ui, root.clone()));
        let (bindings, mut requests) = tokio::sync::mpsc::unbounded_channel();
        let selected = first.id;
        let mut builder = TuiRuntimeBuilder::new(
            Arc::new(HookRegistry::new()),
            root,
            manager,
            approval,
            Vec::new(),
            false,
            true,
        )
        .with_computer(Some(Arc::new(move |id| {
            bindings.send(id).expect("test receiver");
            (id == selected).then(crate::computer_entry::managed_tool)
        })));
        let config = Config::default();
        for session in [&first, &second, &first] {
            builder.provider_override = Some(Arc::new(crate::computer_entry::InspectDefinitions {
                registered: session.id == selected,
            }));
            let prepared = builder
                .prepare(&config, session)
                .await
                .expect("prepare session");
            #[cfg(any(target_os = "linux", target_os = "macos", windows))]
            assert!(
                prepared.plugins.computer.is_none(),
                "do not override an embedding"
            );
            assert_eq!(
                prepared
                    .agent
                    .run("text only".into())
                    .await
                    .expect("TUI turn"),
                "done"
            );
            assert_eq!(
                requests.try_recv().expect("one binding request"),
                session.id
            );
            assert!(matches!(
                requests.try_recv(),
                Err(tokio::sync::mpsc::error::TryRecvError::Empty)
            ));
        }
    }
}
