//! Runtime mode runner implementations for the Talos CLI.

#[path = "session_handlers.rs"]
mod session_handlers;
pub(crate) use session_handlers::*;
#[path = "mode_interactive.rs"]
mod mode_interactive;
pub(crate) use mode_interactive::run_interactive_mode;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{Context, Result, anyhow, bail};
use rmcp::ServiceExt;
use talos_agent::context::ContextLoader;
use talos_agent::prompt::ContextFile;
use talos_agent::session::AppServerSession;
use talos_agent::{Agent, auto_resolver::AutoPermissionControl};
use talos_config::Config;
use talos_conversation::{
    ContentOutput, ConversationEngine, MessageSource, ModelInfo, SessionPickerItem, TipKind,
    UiOutput, UserInput,
};
use talos_core::session::{
    RuntimePolicy, SessionConfig, SessionEvent, SessionOp, TurnEventPayload,
};
use talos_core::tool::{ToolPresentationPolicy, ToolRegistry};
use talos_mcp::server::{McpPermissionGate, TalosMcpHandler};
use talos_tools::{
    bash_tool_contribution, git_mutation_tool_contributions, git_read_tool_contributions,
    workspace_non_document_tool_contributions,
};
use talos_tui::Tui;
use tokio::sync::{mpsc, watch};

use crate::approval::ApprovalPrompt;
use crate::logging::init_logger;
use crate::mcp_runtime::McpSessionRuntime;
pub(crate) use crate::mode_runtime::apply_session_model_to_config;
use crate::mode_runtime::{
    apply_mcp_fixture_config, session_metadata_for_model, set_todo_prompt_provider,
};
use crate::model_lifecycle::{
    RebuildSessionParams, build_model_picker_data, provider_setup_target_model,
    rebuild_session_for_model,
};
use crate::provider_setup::parse_provider;
use crate::registry::{
    TuiApprovalHandler, register_explicit_permission_aware_plugins, register_permission_aware_tools,
};
use crate::runtime_adapter;
use crate::session_setup::{
    ResumeSelection, canonical_workspace_root, resolve_session_for_workspace,
    resolve_workspace_root, workspace_display_name,
};
use crate::session_transition::SessionTransition;
use crate::skill_runtime::{apply_runtime_skills, discover_runtime_skills};
use crate::todo_view;
use crate::tui_bridge::{ConversationLoopIo, SessionLifecycleRequest, run_conversation_loop};
use crate::tui_runtime_builder::TuiRuntimeBuilder;

fn format_auto_review_report(report: &talos_agent::auto_resolver::AutoDecisionReport) -> String {
    let text = match (report.outcome.as_str(), report.reason.as_str()) {
        ("allow_once", "shell_command") => "model allowed once — bounded read-only shell command",
        ("allow_once", "bounded_create") => "model allowed once — bounded workspace file creation",
        ("allow_once", "prepared_command") => {
            "model allowed once — assessed Git command with disclosed transitive effects"
        }
        ("allow_once", "file_mutation") => "model allowed once — assessed file mutation",
        ("allow_once", "builtin_network") => "model allowed once — assessed network request",
        ("allow_once", "ordinary_invocation") => "model allowed once — assessed tool invocation",
        ("allow_once", _) => "model allowed once — assessed request",
        ("human_required", "classifier_not_eligible") => {
            "model not consulted — request outside automatic review scope"
        }
        ("human_required", "execution_context_unavailable") => {
            "model not consulted — trusted execution directory unavailable"
        }
        ("human_required", "review_input_limit") => {
            "model not consulted — complete command exceeds review input limit"
        }
        ("human_required", "review_sensitive_input") => {
            "model not consulted — potentially sensitive command withheld"
        }
        ("human_required", "review_context_unavailable") => {
            "model not consulted — trusted review context unavailable"
        }
        ("human_required", "explicit_human_checkpoint") => {
            "human approval required — explicit permission rule"
        }
        ("human_required", "auto_disabled") => "model not consulted — auto mode is disabled",
        ("human_required", "circuit_open") => {
            "model not consulted — automatic review temporarily unavailable"
        }
        ("human_required", "technical_failure") => "model review failed — human approval required",
        ("human_required", "review_timeout") => "model review timed out — human approval required",
        ("human_required", "review_dispatch_failed") => {
            "model review request failed — human approval required"
        }
        ("human_required", "review_stream_failed" | "review_stream_closed") => {
            "model review stream failed — human approval required"
        }
        ("human_required", "review_output_limit") => {
            "model review exceeded byte limit — human approval required"
        }
        ("human_required", "review_incomplete") => {
            "model review response incomplete — human approval required"
        }
        ("human_required", "review_empty_output") => {
            "model review returned no text — human approval required"
        }
        ("human_required", "review_cancelled") => {
            "model review cancelled — human approval required"
        }
        ("human_required", "review_tool_use") => {
            "model review attempted tool use — human approval required"
        }
        ("human_required", "review_provider_panicked") => {
            "model review provider failed — human approval required"
        }
        ("human_required", "malformed_output") => {
            "model returned an invalid review — human approval required"
        }
        ("human_required", "human_required") => "model requested human approval",
        ("human_required", "effect_requires_human") => {
            "model reviewed the request — its effects require human approval"
        }
        ("human_required", _) => "model could not allow — human approval required",
        _ => "automatic review completed",
    };
    format!("Auto review: {text}\n")
}
use crate::{Cli, build_hook_registry, event_loop};
use tokio::sync::Mutex;

pub(crate) use crate::mode_inline::run_inline_mode;
pub(crate) use crate::mode_print::run_print_mode;

pub(crate) async fn run_rpc_mode(cli: Cli) -> Result<()> {
    let mut owner = crate::provider_setup::ProviderOwner::default();
    let result = run_rpc_mode_owned(&mut owner, cli).await;
    owner.finish(result).await
}

async fn run_rpc_mode_owned(
    owner: &mut crate::provider_setup::ProviderOwner,
    cli: Cli,
) -> Result<()> {
    // I009-S5 begin
    let mut config = Config::load().context("failed to load configuration")?;

    if let Some(ref model) = cli.model {
        config.model = model.clone();
    }
    if let Some(ref provider_str) = cli.provider {
        config.provider = parse_provider(provider_str)?;
    }

    if config.model.is_empty() && !cli.mock {
        bail!("no model configured. Set 'model' in ~/.talos/config.toml or pass --model.");
    }

    let api_key = if cli.mock {
        config.api_key().unwrap_or_default()
    } else {
        config.api_key().map_err(|e| anyhow!("{e}"))?
    };

    let hooks = build_hook_registry(true);
    let workspace_root = PathBuf::from(".");
    apply_mcp_fixture_config(&mut config, &cli);
    let mcp_runtime = McpSessionRuntime::start(&config.mcp, hooks.clone()).await?;
    mcp_runtime.report_startup_failures();
    let search = crate::mode_print::search_configuration::project_search_configuration(&config)?;
    let mcp_approval = Arc::new(std::sync::Mutex::new(ApprovalPrompt::new(
        talos_permission::PermissionEngine::with_workspace_root(workspace_root.to_path_buf()),
    )));
    let (mut registry, sched_pending, plugins) =
        crate::mode_print::configured_registry::build_cli_tool_registry(
            Vec::new(),
            workspace_root.clone(),
            search,
            &cli.plugin_packages,
            &cli.session_languages,
            mcp_runtime.tools(),
            mcp_approval,
        )
        .await?;
    let runtime_skills = discover_runtime_skills(&workspace_root, config.skills.discover_shared)?;
    let permission_engine =
        talos_permission::PermissionEngine::with_workspace_root(workspace_root.clone());
    crate::mode_runtime::register_notebook(&mut registry, None, &workspace_root)?;
    let mut agent = Agent::with_security_and_hooks(
        owner.build(&config, &api_key, cli.mock)?,
        registry,
        None,
        None,
        workspace_root.clone(),
        hooks,
    )
    .with_permission_pipeline(
        Arc::new(talos_permission::PermissionSessionState::new(
            permission_engine,
        )),
        talos_permission::PermissionContext::new(
            talos_permission::PermissionMode::Headless,
            talos_permission::InteractionCapability::Unavailable,
        ),
        None,
    );
    agent.enable_model_checkpoint_tools()?;
    agent.set_tool_protocol(config.tool_protocol());
    crate::mode_runtime::set_image_input_capability(&mut agent, &config);
    crate::mode_runtime::set_request_budget_spec(&mut agent, &config);
    plugins.publish(&mut agent);
    apply_runtime_skills(&mut agent, &runtime_skills);

    let (model_context_limit, _) = config.resolve_model_limits();
    let session_config = SessionConfig {
        runtime_policy: RuntimePolicy::headless_deny(),
        workspace_root,
        initial_history: vec![],
        model_context_limit,
    };
    let (handle, mut actor) = AppServerSession::new(agent, session_config);
    let _sched_join = sched_pending.spawn(
        handle.sq_tx.clone(),
        actor.generation(),
        tokio_util::sync::CancellationToken::new(),
    );
    let generation = actor.generation();
    tokio::spawn(async move { actor.run().await });
    let server = talos_rpc::RpcServer::new(Arc::new(runtime_adapter::AgentRuntime::new(
        handle, generation,
    )));
    server.run_stdio().await
    // I009-S5 end
}

fn send_stream(ui_tx: &mpsc::UnboundedSender<UiOutput>, source: MessageSource, text: String) {
    let _ = ui_tx.send(UiOutput::Content(ContentOutput::Block { source, text }));
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn resolve_model_info(config: &Config) -> ModelInfo {
    let all_models = config.all_models();
    let meta =
        talos_config::model::find_model_by_provider(&all_models, &config.provider, &config.model);
    let image_input_capability = config.resolved_image_input_capability();

    let (context_limit, _) = config.resolve_model_limits();

    let pricing = meta.and_then(|m| m.pricing.as_ref());
    let input_price = pricing.and_then(|p| p.input_per_1m);
    let output_price = pricing.and_then(|p| p.output_per_1m);

    ModelInfo {
        model_name: config.model.clone(),
        provider: config.provider.clone(),
        context_limit: Some(context_limit),
        input_price_per_million: input_price,
        output_price_per_million: output_price,
        variant: config.variant.clone(),
        image_input_capability,
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) async fn run_tui_mode(
    cli: Cli,
    computer: Option<crate::tui_runtime_builder::SessionComputerTool>,
    dashboard_activity: talos_dashboard::DashboardActivityFeed,
) -> Result<()> {
    if !cli.attach.is_empty() {
        bail!(
            "--attach is not supported in TUI mode. Use the /attach slash command inside the TUI \
             to attach images interactively. Print mode (-p) and inline mode (--inline) accept \
             --attach from the command line."
        );
    }

    let original_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        eprintln!("\n\n--- TALOS PANIC ---");
        eprintln!(
            "Location: {}",
            info.location().map(|l| l.to_string()).unwrap_or_default()
        );
        eprintln!("Message: {}\n", info);
        original_hook(info);
    }));

    let mut config = Config::load().context("failed to load configuration")?;

    if let Some(ref model) = cli.model {
        config.model = model.clone();
    }
    if let Some(ref provider_str) = cli.provider {
        config.provider = parse_provider(provider_str)?;
    }

    let workspace_root = resolve_workspace_root(&cli)?;
    let session_manager =
        talos_runtime::local_storage::LocalStorageProfile::default_session_manager()
            .context("failed to initialize session manager")?;
    let display_name = workspace_display_name(&workspace_root);
    let workspace_root_str = canonical_workspace_root(&workspace_root);
    let session = resolve_session_for_workspace(
        &session_manager,
        &workspace_root_str,
        &display_name,
        &cli,
        ResumeSelection::Latest,
        true,
    )?;
    let runtime_lease = talos_session::SessionRuntimeLease::acquire(&session.file_path)
        .context("cannot acquire TUI session runtime ownership")?;
    crate::mode_runtime::prepare_resumed_model(
        &mut config,
        &session,
        cli.model.is_some() || cli.provider.is_some(),
    )?;
    dashboard_activity.project_session(&session.id.to_string());
    dashboard_activity.project_model(&config.provider, &config.model);

    let startup_action = resolve_startup_model_action(&config, cli.mock, cli.no_init);
    let (needs_model_setup, needs_api_key) = match &startup_action {
        StartupModelAction::RejectNoInit => {
            bail!(
                "no model configured and --no-init was given. Set 'model' in ~/.talos/config.toml, pass --model, or remove --no-init to run the setup wizard."
            );
        }
        StartupModelAction::OpenModelPicker {
            reason: StartupModelRecoveryReason::EmptyModel,
        } => (true, false),
        StartupModelAction::OpenModelPicker {
            reason: StartupModelRecoveryReason::MissingApiKey,
        } => (false, true),
        StartupModelAction::Ready => (false, false),
    };
    let mock_for_startup = cli.mock || needs_model_setup || needs_api_key;

    let (ui_output_tx, ui_output_rx) = mpsc::unbounded_channel::<UiOutput>();
    let talos_root = crate::storage::resolve_talos_root();

    if cli.trust {
        let trust_store = talos_permission::WorkspaceTrustStore::new(&talos_root);
        if talos_permission::is_git_workspace(&workspace_root) {
            trust_store
                .grant_trust(&workspace_root)
                .context("failed to write trust file")?;
            eprintln!("Workspace trusted: {}", workspace_root.display());
        } else {
            eprintln!("--trust requires a Git workspace");
        }
    }

    let (observed_approval_tx, observed_approval_rx) = mpsc::unbounded_channel();
    let approval_handler = Arc::new(
        TuiApprovalHandler::new_with_trust(
            ui_output_tx.clone(),
            workspace_root.to_path_buf(),
            &talos_root,
        )
        .with_observed_transport(observed_approval_tx),
    );
    let auto_control = AutoPermissionControl::new(config.auto.enabled);
    let auto_report_sink: Arc<
        dyn Fn(talos_agent::auto_resolver::AutoDecisionReport) + Send + Sync,
    > = Arc::new({
        let ui_tx = ui_output_tx.clone();
        move |report| {
            let _ = ui_tx.send(UiOutput::Content(
                talos_conversation::ContentOutput::Block {
                    source: talos_conversation::MessageSource::System,
                    text: format_auto_review_report(&report),
                },
            ));
        }
    });

    let hooks = build_hook_registry(true);
    apply_mcp_fixture_config(&mut config, &cli);
    let notebook_profile = talos_runtime::local_storage::LocalStorageProfile::under_talos_root(
        session_manager
            .sessions_dir()
            .parent()
            .context("missing private profile")?,
    );
    let runtime_builder = TuiRuntimeBuilder::new(
        hooks.clone(),
        workspace_root.to_path_buf(),
        session_manager.clone(),
        approval_handler.clone(),
        cli.plugin_packages.clone(),
        !cli.no_context,
        cli.mock,
    )
    .with_notebook_profile(notebook_profile.clone())
    .with_session_languages(cli.session_languages.clone())
    .with_computer(computer.clone())
    .with_auto_control(auto_control.clone())
    .with_auto_report_sink(auto_report_sink.clone());
    let initial_runtime_builder = TuiRuntimeBuilder::new(
        hooks.clone(),
        workspace_root.to_path_buf(),
        session_manager.clone(),
        approval_handler.clone(),
        cli.plugin_packages.clone(),
        !cli.no_context,
        mock_for_startup,
    )
    .with_notebook_profile(notebook_profile.clone())
    .with_session_languages(cli.session_languages.clone())
    .with_computer(computer)
    .with_auto_control(auto_control.clone())
    .with_auto_report_sink(auto_report_sink);

    let initial_history =
        crate::history_restore::read_session_history_owned(&session, &runtime_lease).await?;
    let visible_history = initial_history.clone();
    let built_runtime = initial_runtime_builder
        .build(&config, &session, initial_history)
        .await
        .context("failed to construct initial TUI runtime")?;
    let runtime_skills = Arc::new(Mutex::new(built_runtime.runtime_skills));
    let loaded_plugin_diagnostics = built_runtime.loaded_plugin_diagnostics;
    let mcp_diagnostics = built_runtime.mcp_runtime.diagnostics().to_vec();
    let mut handle = built_runtime.handle;
    let mut actor = built_runtime.actor;
    actor.adopt_runtime_lease(runtime_lease)?;
    let sched_pending = built_runtime.pending_scheduler;
    let initial_mcp_runtime = built_runtime.mcp_runtime;

    let mut transition_owner = SessionTransition::new(handle.sq_tx.clone(), session.clone())
        .map_err(anyhow::Error::msg)?;
    transition_owner.attach_permission_state(approval_handler.shared_engine());
    transition_owner.attach_approval_binding(approval_handler.approval_binding());
    let session_generation = transition_owner.active_generation();
    actor.set_generation(session_generation);
    handle.sq_tx = transition_owner.bind_active_sender();
    let actor_join = tokio::spawn(async move { actor.run().await });
    let scheduler_cancel = tokio_util::sync::CancellationToken::new();
    let scheduler_join = sched_pending.spawn(
        handle.sq_tx.clone(),
        session_generation,
        scheduler_cancel.clone(),
    );
    transition_owner
        .attach_active_runtime(actor_join, scheduler_cancel, scheduler_join)
        .map_err(anyhow::Error::msg)?;
    transition_owner
        .attach_active_resources(initial_mcp_runtime, built_runtime.provider_owner)
        .map_err(anyhow::Error::msg)?;

    let transition = Arc::new(Mutex::new(transition_owner));
    // Shared state for persistence continuity across session switches.
    // watch channels let the bridge forwarder and user persister read the
    // CURRENTLY active session and sq_tx without owning a stale clone.
    let (session_watch_tx, session_watch_rx) = tokio::sync::watch::channel(session.clone());
    let (sq_tx_watch_tx, sq_tx_watch_rx) = tokio::sync::watch::channel(handle.sq_tx.clone());
    let signal_route = sq_tx_watch_rx.clone();
    tokio::spawn(async move {
        while tokio::signal::ctrl_c().await.is_ok() {
            // Bind an interrupt to the active Actor at receipt, never the
            // initial Actor or a replacement published while delivery waits.
            let sender = signal_route.borrow().clone();
            let _ = sender.send(SessionOp::Interrupt).await;
        }
    });
    let (model_info_tx, model_info_rx) = tokio::sync::watch::channel(resolve_model_info(&config));
    let mut dashboard_model_rx = model_info_rx.clone();
    let dashboard_activity_for_model = dashboard_activity.clone();
    tokio::spawn(async move {
        while dashboard_model_rx.changed().await.is_ok() {
            let info = dashboard_model_rx.borrow().clone();
            dashboard_activity_for_model.project_model(&info.provider, &info.model_name);
        }
    });
    // Dedicated channel for handing off the new eq_rx + old_session to the
    // bridge forwarder after a session switch. The bridge must keep persisting
    // any in-flight events for the previous session until that actor's eq_rx
    // is exhausted (SESSION-002-D).
    let (bridge_rx_update_tx, bridge_rx_update_rx) = mpsc::unbounded_channel::<(
        talos_session::Session,
        tokio::sync::mpsc::UnboundedReceiver<SessionEvent>,
    )>();

    // Session lifecycle handler: processes /new, /resume, /fork requests.
    // After commit, updates the shared watch channels and bridge_rx_update
    // so persistence follows the new session.
    let (session_tx, mut session_rx) = mpsc::unbounded_channel::<SessionLifecycleRequest>();
    let transition_for_handler = transition.clone();
    let ui_tx_for_handler = ui_output_tx.clone();
    let config_for_handler = config.clone();
    let runtime_builder_for_handler = runtime_builder.clone();
    let workspace_root_for_handler = workspace_root.to_path_buf();
    let session_manager_for_handler = session_manager.clone();
    let session_watch_tx_for_handler = session_watch_tx.clone();
    let sq_tx_watch_tx_for_handler = sq_tx_watch_tx.clone();
    let bridge_rx_update_tx_for_handler = bridge_rx_update_tx.clone();
    let session_watch_rx_for_handler = session_watch_rx.clone();
    let model_info_tx_for_handler = model_info_tx.clone();
    let ui_tx_for_wizard = ui_tx_for_handler.clone();
    tokio::spawn(async move {
        let mut config_for_handler = config_for_handler;
        while let Some(req) = session_rx.recv().await {
            match req {
                SessionLifecycleRequest::New(_) => {
                    handle_session_new(
                        &transition_for_handler,
                        &ui_tx_for_handler,
                        &config_for_handler,
                        &runtime_builder_for_handler,
                        &session_manager_for_handler,
                        &session_watch_tx_for_handler,
                        &sq_tx_watch_tx_for_handler,
                        &bridge_rx_update_tx_for_handler,
                    )
                    .await;
                }
                SessionLifecycleRequest::Resume(req) => {
                    if let Some(new_config) = handle_session_resume(
                        &transition_for_handler,
                        &ui_tx_for_handler,
                        &config_for_handler,
                        &runtime_builder_for_handler,
                        &session_manager_for_handler,
                        &session_watch_tx_for_handler,
                        &sq_tx_watch_tx_for_handler,
                        &bridge_rx_update_tx_for_handler,
                        req.session_id,
                    )
                    .await
                    {
                        let _ = model_info_tx_for_handler.send(resolve_model_info(&new_config));
                        config_for_handler = new_config;
                    }
                }
                SessionLifecycleRequest::Fork(_) => {
                    handle_session_fork(
                        &transition_for_handler,
                        &ui_tx_for_handler,
                        &config_for_handler,
                        &runtime_builder_for_handler,
                        &session_manager_for_handler,
                        &session_watch_tx_for_handler,
                        &sq_tx_watch_tx_for_handler,
                        &bridge_rx_update_tx_for_handler,
                        &session_watch_rx_for_handler,
                    )
                    .await;
                }
                SessionLifecycleRequest::Delete(req) => {
                    handle_session_delete(
                        &ui_tx_for_handler,
                        &workspace_root_for_handler,
                        &session_manager_for_handler,
                        &session_watch_rx_for_handler,
                        req.selection,
                    )
                    .await;
                }
                SessionLifecycleRequest::Todo(req) => {
                    todo_view::handle_todo_command(
                        &ui_tx_for_handler,
                        &session_manager_for_handler,
                        &session_watch_rx_for_handler,
                        req,
                    );
                }
                SessionLifecycleRequest::ModelSwitch(req) => {
                    if let Some(new_config) = handle_session_model(
                        &transition_for_handler,
                        &ui_tx_for_handler,
                        &config_for_handler,
                        &runtime_builder_for_handler,
                        &session_watch_tx_for_handler,
                        &sq_tx_watch_tx_for_handler,
                        &bridge_rx_update_tx_for_handler,
                        &session_watch_rx_for_handler,
                        req.model_id,
                        req.provider_hint,
                    )
                    .await
                    {
                        let _ = model_info_tx_for_handler.send(resolve_model_info(&new_config));
                        config_for_handler = new_config;
                    }
                }
                SessionLifecycleRequest::ModelSwitchWithCredential(resp) => {
                    if let Some(new_config) = handle_session_model_with_credential(
                        &transition_for_handler,
                        &ui_tx_for_handler,
                        &config_for_handler,
                        &runtime_builder_for_handler,
                        &session_watch_tx_for_handler,
                        &sq_tx_watch_tx_for_handler,
                        &bridge_rx_update_tx_for_handler,
                        &session_watch_rx_for_handler,
                        resp,
                    )
                    .await
                    {
                        let _ = model_info_tx_for_handler.send(resolve_model_info(&new_config));
                        config_for_handler = new_config;
                    }
                }
                SessionLifecycleRequest::ProviderSetup(provider) => {
                    handle_provider_setup(&ui_tx_for_handler, &config_for_handler, &provider).await;
                }
                SessionLifecycleRequest::ConnectRequest { provider } => {
                    handle_connect(&ui_tx_for_handler, &config_for_handler, &provider).await;
                }
                SessionLifecycleRequest::ConnectWithCredential(resp) => {
                    if let Some(new_config) = handle_connect_with_credential(
                        &ui_tx_for_handler,
                        &config_for_handler,
                        resp,
                    )
                    .await
                    {
                        config_for_handler = new_config;
                    }
                }
                SessionLifecycleRequest::RegisterCustomProvider {
                    name,
                    protocol,
                    base_url,
                    api_key,
                } => {
                    if let Some(new_config) = handle_register_custom_provider(
                        &ui_tx_for_handler,
                        &config_for_handler,
                        &name,
                        &protocol,
                        &base_url,
                        &api_key,
                    )
                    .await
                    {
                        let _ = model_info_tx_for_handler.send(resolve_model_info(&new_config));
                        config_for_handler = new_config;
                    }
                }
            }
        }
    });

    let (bridge_tx, bridge_rx) = mpsc::unbounded_channel::<SessionEvent>();
    let session_manager_for_persist = session_manager.clone();
    // Cached snapshot of the session that owns the *current* eq_rx stream.
    // Until the inner `while let` exhausts, every event arriving on
    // `bridge_forwarder` belongs to this session, even if the watch channel
    // has already been updated to the next session. This is the SESSION-002-D
    // ordering invariant: in-flight events for the old actor must persist to
    // the old actor's session.
    tokio::spawn(forward_session_events(
        session_manager_for_persist,
        session.clone(),
        handle.eq_rx,
        bridge_rx_update_rx,
        bridge_tx,
        dashboard_activity.clone(),
    ));

    let tui = if cli.plugin_packages.is_empty() && cli.session_languages.choices.is_empty() {
        Tui::new()
    } else {
        Tui::with_highlight_provider(Box::new(crate::language_routing::SessionHighlighter(
            sq_tx_watch_tx.clone(),
        )))
    }
    .context("failed to initialize TUI");
    let mut tui = match tui {
        Ok(tui) => tui,
        Err(error) => {
            transition
                .lock()
                .await
                .shutdown()
                .await
                .map_err(anyhow::Error::msg)?;
            return Err(error);
        }
    };
    if cli.plugin_packages.is_empty()
        && cli.session_languages.choices.is_empty()
        && !cli.session_languages.no_saved_languages
    {
        let routes = crate::language_routing::SessionHighlighter(sq_tx_watch_tx.clone());
        tui.set_background_highlights(move || routes.saved_routes());
    }
    tui.hydrate_history(&visible_history);
    if !visible_history.is_empty() {
        send_stream(
            &ui_output_tx,
            MessageSource::System,
            format!("[System] Continued session {}.\n", session.id),
        );
    }

    let (user_input_tx, user_input_rx) = mpsc::unbounded_channel::<UserInput>();

    tui.set_ui_output_rx(ui_output_rx);
    tui.set_observed_approval_rx(observed_approval_rx);
    tui.set_user_input_tx(user_input_tx.clone());
    let current = session_watch_rx.clone();
    let display = ui_output_tx.clone();
    let notebook_workspace = workspace_root.clone();
    let (commands, mut requests) =
        mpsc::channel::<(talos_runtime::notebook::OwnerSession, String)>(4);
    let notebook_worker = tokio::spawn(async move {
        while let Some((session, text)) = requests.recv().await {
            let id = session.id();
            let workspace = notebook_workspace.clone();
            let sessions_dir = notebook_profile.sessions_dir();
            let result = tokio::task::spawn_blocking(move || {
                crate::memory_cli::local(&sessions_dir, &session, &workspace, &text)
            })
            .await
            .unwrap_or_else(|_| "Notebook unavailable".into());
            if current.borrow().id == id {
                send_stream(&display, MessageSource::System, format!("{result}\n"));
            }
        }
    });
    let current = session_watch_rx.clone();
    let display = ui_output_tx.clone();
    tui.set_notebook_handler(move |text| {
        if commands
            .try_send(((&*current.borrow()).into(), text))
            .is_err()
        {
            send_stream(
                &display,
                MessageSource::Error,
                "Notebook busy, please retry.\n".into(),
            );
        }
    });
    crate::computer::attach(&mut tui, sq_tx_watch_tx.clone(), ui_output_tx.clone());
    tui.set_language_handler(crate::bundle::interactive::handler(sq_tx_watch_tx));
    tui.set_model_name(config.model.clone());
    tui.set_provider(config.provider.clone());
    tui.set_workspace_path(workspace_root.to_string_lossy().into_owned());
    tui.set_session_id(session.id.to_string());

    let skill_diagnostics = runtime_skills.lock().await.diagnostics();
    let hook_decls: Vec<(String, String, bool)> = config
        .hooks
        .declarations
        .iter()
        .map(|d| (d.name.clone(), d.event.clone(), d.enabled))
        .collect();
    let engine = ConversationEngine::new(config.model.clone(), config.provider.clone())
        .with_auto_enabled(config.auto.enabled)
        .with_auto_evaluator_available(true)
        .with_auto_mode_callback(Arc::new({
            let auto_control = auto_control.clone();
            move |enabled| auto_control.set_enabled(enabled)
        }))
        .with_skills(skill_diagnostics)
        .with_mcp_servers(mcp_diagnostics.clone())
        .with_hook_declarations(hook_decls.clone())
        .with_workspace_root(workspace_root.clone());
    let session_tx_for_wizard = session_tx.clone();
    let ui_output_tx_for_dashboard_failure = ui_output_tx.clone();
    tokio::spawn(async move {
        run_conversation_loop(
            engine,
            ConversationLoopIo {
                agent_rx: bridge_rx,
                user_rx: user_input_rx,
                ui_tx: ui_output_tx,
                sq_tx_watch: sq_tx_watch_rx,
                model_info_watch: model_info_rx,
                session_tx,
                runtime_skills,
                permission_engine: Some(approval_handler.shared_engine()),
            },
        )
        .await;
    });

    if needs_model_setup || needs_api_key {
        let _ = session_tx_for_wizard.send(SessionLifecycleRequest::ModelSwitch(
            talos_conversation::ModelSwitchRequest {
                model_id: String::new(),
                provider_needs_credential: false,
                provider_hint: None,
            },
        ));
        if needs_api_key {
            send_stream(
                &ui_tx_for_wizard,
                MessageSource::System,
                format!(
                    "[System] Model '{}' is configured but the API key is missing. Select a model to configure credentials.\n",
                    config.model
                ),
            );
        }
    }

    if config.dashboard.enabled {
        let ext_snapshot = talos_conversation::build_extension_snapshot_with_plugins(
            &mcp_diagnostics,
            &hook_decls,
            &[],
            &loaded_plugin_diagnostics,
        );
        let extensions = serde_json::to_value(&ext_snapshot).unwrap_or(serde_json::Value::Null);
        let snapshot = crate::dashboard_helpers::build_dashboard_snapshot(
            &config,
            &session_manager,
            &workspace_root_str,
            extensions,
        );
        let server = talos_dashboard::DashboardServer::with_activity(
            snapshot,
            config.dashboard.loopback_only,
            dashboard_activity,
        );
        match server.serve().await {
            Ok((addr, _)) => {
                let url = format!("http://{addr}/");
                let authentication_required = !config.dashboard.loopback_only;
                log_dashboard_started(&url, authentication_required);
                tui.set_dashboard_availability(addr, authentication_required);
            }
            Err(e) => {
                tracing::warn!(error = %e, "dashboard failed to start");
                let _ =
                    ui_output_tx_for_dashboard_failure.send(dashboard_failure_tip(&e.to_string()));
            }
        }
    }

    let tui_result = tui.run().await;
    drop(tui);
    let notebook_result = notebook_worker.await;
    let active_session = transition
        .lock()
        .await
        .shutdown()
        .await
        .map_err(anyhow::Error::msg)?;
    let cleanup_result = cleanup_empty_tui_session(&session_manager, &active_session);
    tui_result?;
    notebook_result.context("local notebook worker failed")?;
    cleanup_result
}

async fn forward_session_events(
    session_manager: talos_session::SessionManager,
    mut owning_session: talos_session::Session,
    mut bridge_forwarder: mpsc::UnboundedReceiver<SessionEvent>,
    mut bridge_rx_update_rx: mpsc::UnboundedReceiver<(
        talos_session::Session,
        mpsc::UnboundedReceiver<SessionEvent>,
    )>,
    bridge_tx: mpsc::UnboundedSender<SessionEvent>,
    dashboard_activity: talos_dashboard::DashboardActivityFeed,
) {
    loop {
        while let Some(session_event) = bridge_forwarder.recv().await {
            if let SessionEvent::TurnEvent {
                payload:
                    TurnEventPayload::Completed {
                        status:
                            talos_core::session::TurnCompletionStatus::Success {
                                final_text: _,
                                new_messages: _,
                            },
                    },
                ..
            } = &session_event
                && let Err(e) = session_manager.update_index(&owning_session)
            {
                eprintln!("Warning: failed to update session index: {e}");
            }
            // Keep original history in the durable head. Legacy archive recovery
            // is bounded and can refuse ambiguous provenance; it is not a reason
            // to resume automatic destructive trimming after successful turns.
            dashboard_activity
                .project_session_event(&owning_session.id.to_string(), &session_event);
            let _ = bridge_tx.send(session_event);
        }
        // The old actor's event stream must exhaust before persistence and the
        // Dashboard projection move to the replacement Session.
        match bridge_rx_update_rx.recv().await {
            Some((new_session, new_rx)) => {
                owning_session = new_session;
                dashboard_activity.project_session(&owning_session.id.to_string());
                bridge_forwarder = new_rx;
            }
            None => break,
        }
    }
}

fn cleanup_empty_tui_session(
    session_manager: &talos_session::SessionManager,
    session: &talos_session::Session,
) -> Result<()> {
    if session.file_path.exists() {
        let transcript_bytes = std::fs::metadata(&session.file_path)
            .context("failed to inspect the active Session transcript during TUI shutdown")?
            .len();
        if transcript_bytes > 0 {
            return Ok(());
        }
    }
    // Local management can create a session page with no transcript events.
    // Keep that identity discoverable even after the owner disables memory.
    if let Some(root) = session_manager.sessions_dir().parent() {
        let notes = talos_runtime::notebook::Notebook::new(root, Some(session.id));
        if notes
            .status()
            .context("cannot verify session notebook before cleanup")?
            .session
            > 0
        {
            session
                .clone()
                .ensure_persisted()
                .context("cannot retain session identity")?;
            return Ok(());
        }
    }
    let pending = talos_session::PendingSubmissionStore::for_session(session)
        .has_nonterminal_submissions()
        .context("failed to inspect pending work during TUI shutdown")?;
    if pending {
        return Ok(());
    }
    session_manager
        .rollback_session_artifacts(session)
        .context("failed to remove empty Session artifacts during TUI shutdown")?;
    Ok(())
}

pub(crate) fn log_dashboard_started(url: &str, authentication_required: bool) {
    tracing::info!(
        dashboard_url = %url,
        authentication_required,
        "dashboard started"
    );
}

pub(crate) fn dashboard_failure_tip(message: &str) -> UiOutput {
    UiOutput::Tip {
        text: format!("Dashboard failed to start: {message}"),
        kind: TipKind::Error,
    }
}

pub(crate) async fn run_mcp_server() -> Result<()> {
    let config_for_logging = Config::load().context("failed to load configuration")?;
    init_logger(Some(&config_for_logging.log), false, None);

    let search =
        crate::mode_print::search_configuration::project_search_configuration(&config_for_logging)?;
    let tool_registry = Arc::new(
        crate::mode_print::configured_registry::build_mcp_tool_registry_with_search(search)?,
    );
    let permission_engine = Arc::new(talos_permission::PermissionEngine::new());
    let hook_registry = build_hook_registry(false);
    let permission_gate = Arc::new(McpPermissionGate::new(permission_engine, hook_registry));
    let handler = Arc::new(TalosMcpHandler::new_with_owner_lifecycle(
        tool_registry,
        permission_gate,
        true,
    ));

    let running = handler
        .clone()
        .serve(rmcp::transport::stdio())
        .await
        .map_err(|e| anyhow!("failed to start mcp server: {e}"))?;
    let transport_result = running.waiting().await;
    let cleanup_result = handler.shutdown(std::time::Duration::from_secs(5)).await;
    if transport_result.is_err() && cleanup_result.is_err() {
        return Err(anyhow!(
            "mcp server transport failed and tool cleanup was not confirmed"
        ));
    }
    cleanup_result.map_err(|e| anyhow!("mcp server cleanup error: {e}"))?;
    transport_result.map_err(|e| anyhow!("mcp server join error: {e}"))?;
    Ok(())
}
// I009-S4 end

/// Handle `/new` — create a fresh session and transition to it.
#[allow(clippy::too_many_arguments)]
#[cfg(test)]
#[path = "mode_runners_tests.rs"]
mod tests;

/// Why the startup model picker needs to open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum StartupModelRecoveryReason {
    EmptyModel,
    MissingApiKey,
}

/// Startup model decision extracted from the TUI runner as a pure,
/// testable seam (MODEL-010 / I157 correction).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum StartupModelAction {
    Ready,
    OpenModelPicker { reason: StartupModelRecoveryReason },
    RejectNoInit,
}

/// Determines the startup model action from the loaded config and CLI flags.
///
/// This is the single production source for the "should we open the model
/// picker?" decision. After removing the active provider via
/// `ConfigStore::unset_provider`, the next `Config::load()` will yield a
/// config where `api_key()` returns `Err`, and this function returns
/// `OpenModelPicker { reason: MissingApiKey }`.
pub(crate) fn resolve_startup_model_action(
    config: &talos_config::Config,
    mock_mode: bool,
    no_init: bool,
) -> StartupModelAction {
    let needs_model_setup = config.model.is_empty() && !mock_mode;
    if needs_model_setup {
        return if !mock_mode && no_init {
            StartupModelAction::RejectNoInit
        } else {
            StartupModelAction::OpenModelPicker {
                reason: StartupModelRecoveryReason::EmptyModel,
            }
        };
    }

    let needs_api_key = !mock_mode && config.api_key().is_err();
    if needs_api_key {
        return if !mock_mode && no_init {
            StartupModelAction::RejectNoInit
        } else {
            StartupModelAction::OpenModelPicker {
                reason: StartupModelRecoveryReason::MissingApiKey,
            }
        };
    }

    StartupModelAction::Ready
}
