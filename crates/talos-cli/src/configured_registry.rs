//! Configured CLI composition for protected search backends.
//!
//! This adapter keeps persisted/config parsing above `talos-tools` while reusing the shared
//! runtime contribution inventory. Existing unconfigured registry builders remain the Auto
//! compatibility path for tests and callers that do not consume persisted search intent.

use std::path::PathBuf;
use std::sync::Arc;

use anyhow::Result;
use talos_core::tool::{AgentTool, ToolContribution, ToolContributionSource, ToolRegistry};
use talos_runtime::composition::{
    SharedToolContributions, SharedToolProfile,
    contribution_groups_with_language_provider_and_search, contribution_groups_with_search,
};
use talos_session::{SessionManager, todo_tool_contributions_for_sessions_dir};
use talos_tools::SearchToolConfiguration;
use uuid::Uuid;

use crate::registry::{LoadedLanguageContext, StatusTool};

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

pub(crate) fn build_print_tool_registry_with_search(
    caller_tools: Vec<Arc<dyn AgentTool>>,
    workspace_root: PathBuf,
    search: SearchToolConfiguration,
) -> Result<ToolRegistry> {
    let shared =
        contribution_groups_with_search(SharedToolProfile::Product, workspace_root, search)?;
    build_product_registry(
        shared,
        caller_tools,
        default_todo_tool_contributions(Uuid::new_v4()),
    )
}

pub(crate) fn build_tui_tool_registry_with_search(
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

    use async_trait::async_trait;
    use talos_core::computer::{
        ComputerExecutor, ComputerFailure, ComputerOutput, ComputerRequest,
    };
    use talos_tools::computer_host::{
        ComputerGrant, ComputerHost, ComputerPermissionResolver, DesktopDispatch,
        ManagedComputerExecutor, ManagedComputerTool,
    };
    use tokio_util::sync::CancellationToken;

    struct IdleDesktop(DesktopDispatch);

    #[async_trait]
    impl ComputerExecutor for IdleDesktop {
        async fn execute(&self, _: ComputerRequest) -> Result<ComputerOutput, ComputerFailure> {
            panic!("registration must not probe the desktop")
        }
    }

    #[async_trait]
    impl ManagedComputerExecutor for IdleDesktop {
        fn desktop_dispatch(&self) -> &DesktopDispatch {
            &self.0
        }
        async fn execute_managed(
            &self,
            _: ComputerRequest,
            _: CancellationToken,
        ) -> Result<ComputerOutput, ComputerFailure> {
            panic!("a text-only turn must not dispatch")
        }
    }

    impl ComputerPermissionResolver for IdleDesktop {
        fn take_grant(&self, _: &ComputerRequest) -> Option<ComputerGrant> {
            panic!("registration must not ask for a desktop grant")
        }
    }

    #[test]
    fn product_registries_preserve_explicit_managed_computer_registration() {
        let workspace = tempfile::tempdir().expect("workspace");
        let desktop = Arc::new(IdleDesktop(DesktopDispatch::default()));
        let host = ComputerHost::new(desktop.clone(), desktop);
        let tool: Arc<dyn AgentTool> = Arc::new(ManagedComputerTool::new(
            Arc::new(host),
            CancellationToken::new(),
            std::time::Duration::from_secs(30),
        ));
        let print = build_print_tool_registry_with_search(
            vec![tool.clone()],
            workspace.path().to_owned(),
            SearchToolConfiguration::DuckDuckGo,
        )
        .expect("print/inline registry");
        let tui = build_tui_tool_registry_with_search(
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
        let tui = build_tui_tool_registry_with_search(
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
