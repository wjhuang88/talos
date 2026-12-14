//! Configured CLI composition for protected search backends and explicit languages.
//!
//! This adapter keeps persisted/config parsing above `talos-tools` while reusing the shared
//! runtime contribution inventory. Existing unconfigured registry builders remain the Auto
//! compatibility path for tests and callers that do not consume persisted search intent.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use anyhow::Result;
use talos_core::tool::{AgentTool, ToolContribution, ToolContributionSource, ToolRegistry};
use talos_runtime::composition::{
    SharedToolContributions, SharedToolProfile,
    contribution_groups_with_language_provider_and_search, contribution_groups_with_search,
};
use talos_session::{SessionManager, todo_tool_contributions_for_sessions_dir};
use talos_tools::SearchToolConfiguration;
use uuid::Uuid;

use crate::approval::ApprovalPrompt;
use crate::language_routing::SessionLanguages;
use crate::registry::{
    LoadedLanguageContext, StatusTool, load_explicit_plugin_tools, register_builtin_scheduler,
    register_loaded_plugins, register_permission_aware_tools, take_explicit_languages,
};

fn default_todo_tool_contributions(session_id: Uuid) -> Vec<ToolContribution> {
    let Ok(sessions_dir) = SessionManager::default_sessions_dir() else {
        return Vec::new();
    };
    todo_tool_contributions_for_sessions_dir(&sessions_dir, session_id)
}

fn register_builtin(
    registry: &mut ToolRegistry,
    contributions: impl IntoIterator<Item = ToolContribution>,
) -> Result<()> {
    for contribution in contributions {
        registry.register_builtin_contributions([contribution])?;
    }
    Ok(())
}

fn build_product_registry(
    shared: SharedToolContributions,
    caller_tools: Vec<Arc<dyn AgentTool>>,
    todo_contributions: Vec<ToolContribution>,
) -> Result<ToolRegistry> {
    let mut registry = ToolRegistry::new();
    register_builtin(&mut registry, shared.shell)?;
    register_builtin(&mut registry, shared.files)?;
    register_builtin(
        &mut registry,
        [shared
            .image
            .expect("product profile must include read_image")],
    )?;
    register_builtin(&mut registry, shared.workspace)?;
    register_builtin(&mut registry, shared.network)?;
    register_builtin(&mut registry, shared.symbols)?;
    register_builtin(&mut registry, shared.git_read)?;
    register_builtin(&mut registry, shared.git_mutation)?;
    register_builtin(&mut registry, todo_contributions)?;
    for tool in caller_tools {
        registry.register(tool);
    }
    Ok(registry)
}

/// Retire the selection on every runtime exit, even if an actor still has tool handles.
pub(crate) struct CliPlugins {
    packages: Vec<talos_plugin::wasm::LoadedPluginPackage>,
    languages: Option<Arc<SessionLanguages>>,
}

impl CliPlugins {
    pub(crate) fn publish(&self, agent: &mut talos_agent::Agent) {
        if !self.packages.is_empty() {
            let mut policy = talos_core::tool::ToolPresentationPolicy::runtime_default();
            for capability in self.packages.iter().flat_map(|p| &p.capabilities) {
                policy = policy.disclose_tool(capability.clone());
            }
            agent.set_tool_presentation_policy(policy);
        }
        if let Some(languages) = &self.languages {
            languages.publish();
        }
    }
}

impl Drop for CliPlugins {
    fn drop(&mut self) {
        if let Some(languages) = &self.languages {
            languages.retire();
        }
    }
}

/// Compose print, piped input, inline and RPC from a single private batch.
/// Only publish after the caller finishes session-specific registration.
pub(crate) fn build_cli_tool_registry(
    caller_tools: Vec<Arc<dyn AgentTool>>,
    workspace_root: PathBuf,
    search: SearchToolConfiguration,
    package_roots: &[PathBuf],
    mcp_tools: &[Arc<dyn AgentTool>],
    approval: Arc<Mutex<ApprovalPrompt>>,
) -> Result<(ToolRegistry, talos_agent::PendingSchedulerActor, CliPlugins)> {
    let mut batch = load_explicit_plugin_tools(package_roots).map_err(anyhow::Error::msg)?;
    let languages = take_explicit_languages(&mut batch)
        .map_err(anyhow::Error::msg)?
        .filter(|selection| selection.has_explicit_language());
    let mut registry = build_product_tool_registry_with_search(
        workspace_root,
        Uuid::new_v4(),
        caller_tools,
        None,
        languages.as_ref().map(|s| s.context.clone()),
        search,
    )?;
    let scheduler = register_builtin_scheduler(&mut registry)?;
    register_permission_aware_tools(&mut registry, mcp_tools, approval, true);
    let packages = register_loaded_plugins(&mut registry, batch).map_err(anyhow::Error::msg)?;
    Ok((
        registry,
        scheduler,
        CliPlugins {
            packages,
            languages,
        },
    ))
}

pub(crate) fn build_print_tool_registry_with_search(
    caller_tools: Vec<Arc<dyn AgentTool>>,
    workspace_root: PathBuf,
    search: SearchToolConfiguration,
) -> Result<ToolRegistry> {
    build_product_tool_registry_with_search(
        workspace_root,
        Uuid::new_v4(),
        caller_tools,
        None,
        None,
        search,
    )
}

pub(crate) fn build_product_tool_registry_with_search(
    workspace_root: PathBuf,
    session_id: Uuid,
    caller_tools: Vec<Arc<dyn AgentTool>>,
    atomic_create: Option<talos_core::tool::SharedAtomicCreateCapability>,
    language_provider: Option<LoadedLanguageContext>,
    search: SearchToolConfiguration,
) -> Result<ToolRegistry> {
    let shared = contribution_groups_with_language_provider_and_search(
        SharedToolProfile::Product,
        workspace_root,
        atomic_create,
        language_provider,
        search,
    )?;
    build_product_registry(
        shared,
        caller_tools,
        default_todo_tool_contributions(session_id),
    )
}

pub(crate) fn build_mcp_tool_registry_with_search(
    search: SearchToolConfiguration,
) -> Result<ToolRegistry> {
    let shared =
        contribution_groups_with_search(SharedToolProfile::Mcp, PathBuf::from("."), search)?;
    let mut registry = ToolRegistry::new();
    register_builtin(&mut registry, shared.shell)?;
    register_builtin(&mut registry, shared.files)?;
    register_builtin(&mut registry, shared.workspace)?;
    register_builtin(&mut registry, shared.network)?;
    register_builtin(
        &mut registry,
        [ToolContribution::new(
            ToolContributionSource::new("talos-cli:status"),
            Arc::new(StatusTool),
        )],
    )?;
    register_builtin(&mut registry, shared.symbols)?;
    register_builtin(&mut registry, shared.git_read)?;
    register_builtin(&mut registry, shared.git_mutation)?;
    Ok(registry)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn product_registries_preserve_explicit_managed_computer_registration() {
        let workspace = tempfile::tempdir().expect("workspace");
        let tool: Arc<dyn AgentTool> = crate::computer_entry::managed_tool();
        let print = build_print_tool_registry_with_search(
            vec![tool.clone()],
            workspace.path().to_owned(),
            SearchToolConfiguration::DuckDuckGo,
        )
        .expect("print/inline registry");
        let tui = build_product_tool_registry_with_search(
            workspace.path().to_owned(),
            Uuid::new_v4(),
            vec![tool.clone()],
            None,
            None,
            SearchToolConfiguration::DuckDuckGo,
        )
        .expect("TUI registry");
        for registry in [print, tui] {
            let registered = registry.get("computer").expect("explicit managed host");
            assert!(std::ptr::addr_eq(registered, tool.as_ref()));
        }
    }

    #[test]
    fn print_inline_and_tui_omit_computer_without_an_injected_host() {
        let workspace = tempfile::tempdir().expect("workspace");
        let print = build_print_tool_registry_with_search(
            Vec::new(),
            workspace.path().to_owned(),
            SearchToolConfiguration::DuckDuckGo,
        )
        .expect("print/inline registry");
        let tui = build_product_tool_registry_with_search(
            workspace.path().to_owned(),
            Uuid::new_v4(),
            Vec::new(),
            None,
            None,
            SearchToolConfiguration::DuckDuckGo,
        )
        .expect("TUI registry");
        for registry in [print, tui] {
            assert!(registry.get("computer").is_none());
            assert!(registry.get("read").is_some());
        }
    }

    #[test]
    fn configured_product_and_mcp_keep_web_search_builtin_identity() {
        let product = build_print_tool_registry_with_search(
            Vec::new(),
            PathBuf::from("."),
            SearchToolConfiguration::DuckDuckGo,
        )
        .expect("configured product registry");
        let mcp = build_mcp_tool_registry_with_search(SearchToolConfiguration::DuckDuckGo)
            .expect("configured mcp registry");
        assert!(product.is_builtin_instance("web_search"));
        assert!(mcp.is_builtin_instance("web_search"));
        assert!(mcp.is_builtin_instance("status"));
    }

    #[tokio::test]
    async fn configured_search_keeps_validation_bound_to_selected_workspace() {
        let root = tempfile::tempdir().expect("workspace");
        std::fs::create_dir(root.path().join(".agent-governance")).expect("directory");
        std::fs::write(
            root.path().join(".agent-governance/manifest.yaml"),
            "profile: minimal\n",
        )
        .expect("manifest");
        let registry = build_print_tool_registry_with_search(
            Vec::new(),
            root.path().to_owned(),
            SearchToolConfiguration::DuckDuckGo,
        )
        .expect("configured registry");
        assert!(registry.is_builtin_instance("web_search"));
        assert!(registry.get("agile_summary").is_some());
        let validation = registry.get("validate_project").expect("validation");
        assert_eq!(
            validation.execution_working_directory(),
            Some(root.path().to_owned())
        );
        let plan = validation
            .execute(serde_json::json!({"mode":"plan","profile":"governance"}))
            .await;
        assert!(!plan.is_error, "{}", plan.content);
        assert!(plan.content.contains("internal:governance_validation"));
        let empty = tempfile::tempdir().expect("empty workspace");
        let registry = build_print_tool_registry_with_search(
            Vec::new(),
            empty.path().to_owned(),
            SearchToolConfiguration::DuckDuckGo,
        )
        .expect("empty registry");
        assert!(registry.get("validate_project").is_none());
        assert!(registry.get("agile_summary").is_none());
        assert!(registry.is_builtin_instance("web_search"));
    }
}
