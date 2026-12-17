//! Interactive approval prompt for tool calls requiring permission.
//!
//! When a tool call triggers [`PermissionDecision::Ask`], this module presents
//! a prompt to the user in the terminal. The permission-aware wrapper owns
//! authority compilation and commit; this module only renders the choice.
//!
//! # Print Mode Behavior
//!
//! In print mode (`-p` flag), interactive prompts are not available. The caller
//! should treat [`PermissionDecision::Ask`] as [`PermissionDecision::Deny`]
//! without invoking [`ApprovalPrompt::prompt`].

use std::io::{self, Write};
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result};
use async_trait::async_trait;
#[cfg(test)]
use talos_agent::permission_pipeline::PermissionBinding;
use talos_agent::permission_pipeline::{
    ApprovalObservation, ApprovalResolver, ApprovalResolverError, PermissionApprovalRequest,
};
use talos_core::ApprovalChoice;
use talos_core::tool::ToolNature;
use talos_permission::{GrantPreview, PermissionEngine, PermissionSessionState};

#[cfg(test)]
use std::io::BufRead;

/// Maximum length for formatted tool input before truncation.
const MAX_INPUT_LENGTH: usize = 200;

/// Truncation suffix appended when input is truncated.
const TRUNCATION_SUFFIX: &str = "... (truncated)";

/// Interactive approval prompt for tool calls requiring user permission.
///
/// Provides a terminal-based choice renderer and owns the in-memory
/// permission Session shared by wrappers in this composition root.
///
/// # Thread Safety
///
/// This struct is designed to be shared across threads via `Arc<Mutex<ApprovalPrompt>>`.
/// The in-memory [`PermissionSessionState`] owns explicit Session grants; configured policy
/// remains separate and is never mutated by an approval choice.
pub struct ApprovalPrompt {
    state: Arc<PermissionSessionState>,
}

/// One approval request consumed by the interactive event loop's sole stdin reader.
pub(crate) struct TerminalApprovalRequest {
    pub(crate) id: uuid::Uuid,
    pub(crate) request: PermissionApprovalRequest,
    pub(crate) response: tokio::sync::oneshot::Sender<ApprovalObservation>,
}

/// Terminal adapter that delegates input ownership to the interactive event loop.
pub(crate) struct TerminalApprovalResolver {
    request_tx: tokio::sync::mpsc::UnboundedSender<TerminalApprovalRequest>,
}

pub(crate) fn terminal_approval_channel() -> (
    Arc<TerminalApprovalResolver>,
    tokio::sync::mpsc::UnboundedReceiver<TerminalApprovalRequest>,
) {
    let (request_tx, request_rx) = tokio::sync::mpsc::unbounded_channel();
    (
        Arc::new(TerminalApprovalResolver { request_tx }),
        request_rx,
    )
}

#[async_trait]
impl ApprovalResolver for TerminalApprovalResolver {
    async fn resolve_with_explanation(
        &self,
        request: PermissionApprovalRequest,
        remaining: Duration,
        explanation: &str,
    ) -> Result<ApprovalChoice, ApprovalResolverError> {
        self.resolve_observed(request, remaining, Some(explanation))
            .await
            .map(ApprovalObservation::into_choice)
    }

    async fn resolve(
        &self,
        request: PermissionApprovalRequest,
        remaining: Duration,
    ) -> Result<ApprovalChoice, ApprovalResolverError> {
        self.resolve_observed(request, remaining, None)
            .await
            .map(ApprovalObservation::into_choice)
    }

    async fn resolve_observed(
        &self,
        request: PermissionApprovalRequest,
        remaining: Duration,
        explanation: Option<&str>,
    ) -> Result<ApprovalObservation, ApprovalResolverError> {
        // Presentation only; never used as execution input or permission evidence.
        if let Some(explanation) = explanation.filter(|text| !text.is_empty()) {
            eprintln!("Auto review:\n{explanation}");
        }
        let (response, response_rx) = tokio::sync::oneshot::channel();
        self.request_tx
            .send(TerminalApprovalRequest {
                id: uuid::Uuid::new_v4(),
                request,
                response,
            })
            .map_err(|_| ApprovalResolverError::new("terminal approval channel unavailable"))?;
        tokio::time::timeout(remaining, response_rx)
            .await
            .map_err(|_| ApprovalResolverError::new("terminal approval deadline exceeded"))?
            .map_err(|_| ApprovalResolverError::new("terminal approval channel closed"))
    }
}

impl ApprovalPrompt {
    pub(crate) fn render_choice_prompt(
        tool_name: &str,
        input: &serde_json::Value,
        preview: &GrantPreview,
    ) -> Result<()> {
        let formatted = Self::format_input(input);
        eprintln!();
        eprintln!("⚠ Tool requires approval: {tool_name}");
        eprintln!("Arguments: {formatted}");
        if !preview.facets().is_empty() {
            eprintln!("Approval scope ({:?}):", preview.scope());
            for facet in preview.facets() {
                eprintln!(
                    "  - allow: {:?} {:?} `{}`; configured deny rules still win",
                    facet.nature, facet.resource_kind, facet.normalized_scope
                );
            }
        }
        if let Some(scope) = preview.network_scope() {
            eprintln!("{}", format_network_scope(scope));
        }
        for note in preview.notes() {
            eprintln!("{note}");
        }
        if preview.scope() == talos_permission::GrantScope::Once {
            eprintln!(
                "This scope is invocation-only; Always approve also authorizes this invocation only."
            );
        }
        eprintln!();
        eprintln!("[1] Approve once  [2] Always approve  [3] Deny");
        eprint!("> ");
        io::stderr().flush().context("failed to flush stderr")?;
        Ok(())
    }

    /// Creates a new approval prompt with the given permission engine.
    pub fn new(engine: PermissionEngine) -> Self {
        Self {
            state: Arc::new(PermissionSessionState::new(engine)),
        }
    }

    /// Returns the shared in-memory permission Session.
    pub(crate) fn session_state(&self) -> Arc<PermissionSessionState> {
        self.state.clone()
    }

    /// Presents an approval prompt for a multi-facet tool permission profile.
    ///
    /// Prints a formatted prompt to stderr showing the tool name, arguments,
    /// and available actions. Reads a single character from stdin:
    /// - `1` — approve once, returns [`PermissionDecision::Allow`]
    /// - `2` — always approve, installs an in-memory Session grant for all facets and returns
    ///   [`PermissionDecision::Allow`]
    /// - `3` — deny, returns [`PermissionDecision::Deny`]
    ///
    /// Invalid input causes the prompt to be re-displayed.
    ///
    /// # Errors
    ///
    /// Returns an error if reading from stdin fails.
    #[cfg(test)]
    pub fn prompt_choice(
        tool_name: &str,
        input: &serde_json::Value,
        preview: &GrantPreview,
    ) -> Result<ApprovalChoice> {
        loop {
            Self::render_choice_prompt(tool_name, input, preview)?;

            let mut line = String::new();
            io::stdin()
                .lock()
                .read_line(&mut line)
                .context("failed to read from stdin")?;

            match line.trim() {
                "1" => return Ok(ApprovalChoice::ApproveOnce),
                "2" => return Ok(ApprovalChoice::AlwaysApprove),
                "3" => return Ok(ApprovalChoice::Deny),
                _ => {
                    eprintln!("Invalid input. Please enter 1, 2, or 3.");
                    continue;
                }
            }
        }
    }

    /// Formats a JSON value for display in the approval prompt.
    ///
    /// Pretty-prints the JSON value. If the formatted output exceeds
    /// [`MAX_INPUT_LENGTH`] characters, it is truncated with a suffix.
    ///
    /// # Examples
    ///
    /// ```
    /// use talos_cli::approval::ApprovalPrompt;
    ///
    /// let input = serde_json::json!({"path": "src/main.rs", "content": "hello"});
    /// let formatted = ApprovalPrompt::format_input(&input);
    /// assert!(formatted.contains("path"));
    /// ```
    pub fn format_input(input: &serde_json::Value) -> String {
        let pretty = serde_json::to_string_pretty(input).unwrap_or_else(|_| input.to_string());

        if pretty.len() <= MAX_INPUT_LENGTH {
            pretty
        } else {
            let truncated = pretty.chars().take(MAX_INPUT_LENGTH).collect::<String>();
            format!("{truncated}{TRUNCATION_SUFFIX}")
        }
    }

    /// Returns approval info for TUI mode without blocking.
    ///
    /// The TUI renders the approval overlay and handles user interaction.
    /// This method simply returns the tool name and formatted arguments
    /// so the TUI can display them.
    #[allow(dead_code)]
    pub fn prompt_tui(
        tool_name: &str,
        nature: ToolNature,
        input: &serde_json::Value,
    ) -> (String, String, ToolNature) {
        let formatted = Self::format_input(input);
        (tool_name.to_string(), formatted, nature)
    }
}

/// Builds display-only checkout context from the trusted request and compiled scope.
/// Exact facets remain the authorization source; no directory grant is synthesized.
pub(crate) fn operation_approval_presentation(
    request: &PermissionApprovalRequest,
) -> Option<talos_conversation::ApprovalPresentation> {
    use talos_core::tool::{ToolProvenance, ToolResourceKind};
    if request.provenance != ToolProvenance::Native || request.tool_name != "git_checkout" {
        return None;
    }
    let facets = request.preview.facets();
    let execution = facets.iter().any(|f| {
        f.nature == ToolNature::Execute
            && f.resource_kind == ToolResourceKind::Remote
            && f.normalized_scope == "git:checkout-command"
    });
    let discovery = facets.iter().any(|f| {
        f.resource_kind == ToolResourceKind::Remote
            && f.normalized_scope == "git:configuration-chain"
    });
    // Target-configuration, deletion and child-worktree frontiers intentionally
    // retain only Read facets: neither configuration discovery nor execution
    // capability survives. The auxiliary-resolution capability still identifies
    // these native checkout inspection stages, without authorizing mutation.
    let read_frontier = facets.iter().all(|f| f.nature == ToolNature::Read)
        && facets.iter().any(|f| {
            f.resource_kind == ToolResourceKind::Remote
                && f.normalized_scope == "git:auxiliary-path-resolution"
        });
    if !execution && !discovery && !read_frontier {
        return None;
    }
    // Native Checkout emits the repository root before metadata/source facets.
    let root = &facets
        .iter()
        .find(|f| f.nature == ToolNature::Read && f.resource_kind == ToolResourceKind::Path)?
        .normalized_scope;
    let branch = request.arguments.get("branch")?.as_str()?;
    let create = request
        .arguments
        .get("create")
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false);
    let reads = facets
        .iter()
        .filter(|f| f.nature == ToolNature::Read && f.resource_kind == ToolResourceKind::Path)
        .count();
    let outside = facets
        .iter()
        .filter(|f| {
            f.resource_kind == ToolResourceKind::Path
                && !std::path::Path::new(&f.normalized_scope).starts_with(root)
        })
        .count();
    let writes = facets
        .iter()
        .filter(|f| f.nature == ToolNature::Write)
        .count();
    let programs = facets
        .iter()
        .filter(|f| f.nature == ToolNature::Execute && f.resource_kind == ToolResourceKind::Command)
        .count();
    let operation = if create {
        "Create and switch branch"
    } else {
        "Switch branch"
    };
    Some(talos_conversation::ApprovalPresentation {
        once_only: true,
        summary: vec![
            format!(
                "{operation}: {}",
                serde_json::Value::String(branch.to_owned())
            ),
            format!("Repository: {}", root.escape_debug()),
            if execution {
                "Stage: execute the prepared checkout".into()
            } else {
                "Stage: inspect repository/configuration; checkout not yet authorized".into()
            },
            format!(
                "Evidence: {reads} read paths; {outside} paths outside repository; {programs} programs"
            ),
            if execution {
                format!("Effects: branch/HEAD, Git metadata and worktree; {writes} write scopes")
            } else {
                "Effects: inspect sources; additional effects require subsequent approval".into()
            },
            if execution {
                "Configured programs may access files/network; no rollback guarantee".into()
            } else {
                "Source snapshots detect changes before execution".into()
            },
            "Approve this request once; exact evidence is optional under [d]".into(),
        ],
    })
}

pub(crate) fn format_grant_preview(preview: &GrantPreview) -> String {
    let mut formatted = preview
        .facets()
        .iter()
        .map(|facet| {
            format!(
                "{:?} {:?}: {}",
                facet.nature, facet.resource_kind, facet.normalized_scope
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    if let Some(scope) = preview.network_scope() {
        formatted.push('\n');
        formatted.push_str(&format_network_scope(scope));
    }
    for note in preview.notes() {
        formatted.push('\n');
        formatted.push_str(note);
    }
    if preview.scope() == talos_permission::GrantScope::Once {
        formatted.push_str(
            "\nInvocation-only scope; Always approve also authorizes this invocation only.",
        );
    }
    formatted
}

fn format_network_scope(scope: &talos_core::tool::ToolNetworkScope) -> String {
    let mut lines = vec![
        "Exact network scope (includes probes, fallbacks and allowed redirect destinations):"
            .to_string(),
    ];
    for endpoint in scope.endpoints() {
        lines.push(format!(
            "  - {} {}://{}:{}{}",
            endpoint.method(),
            endpoint.scheme(),
            endpoint.host(),
            endpoint.port(),
            endpoint.path()
        ));
    }
    if let Some(proxy) = scope.proxy() {
        lines.push(format!(
            "  - explicit proxy: {} {}://{}:{}{}",
            proxy.method(),
            proxy.scheme(),
            proxy.host(),
            proxy.port(),
            proxy.path()
        ));
    }
    lines.push(format!(
        "  - manual redirect limit: {}; private address exceptions: {:?}",
        scope.redirect_limit(),
        scope.private_addresses()
    ));
    lines.push(
        "  - session reuse requires the same complete destination and tool configuration scope"
            .to_string(),
    );
    lines.join("\n")
}

pub(crate) fn format_explained_grant_preview(
    preview: &GrantPreview,
    explanation: Option<&str>,
) -> String {
    let scope = format_grant_preview(preview);
    match explanation.filter(|text| !text.is_empty()) {
        Some(text) => format!("Auto review:\n{text}\n\nPermission scope:\n{scope}"),
        None => scope,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use talos_core::tool::{ToolNature, ToolPermissionFacet, ToolProvenance, ToolResourceKind};
    use talos_permission::{
        InteractionCapability, PermissionContext, PermissionInvocation, PermissionMode,
        PermissionRequest,
    };

    fn network_approval_request() -> PermissionApprovalRequest {
        use talos_core::tool::{ToolNetworkEndpoint, ToolNetworkManifest, ToolNetworkScope};
        let scope = ToolNetworkScope::new(
            uuid::Uuid::new_v4(),
            0,
            vec![
                ToolNetworkEndpoint::new("https", "search.example", 8443, "POST", "/search")
                    .expect("search"),
                ToolNetworkEndpoint::new("https", "fallback.example", 443, "GET", "/fallback")
                    .expect("fallback"),
            ],
            Some(
                ToolNetworkEndpoint::new("https", "proxy.example", 443, "CONNECT", "/")
                    .expect("proxy"),
            ),
            vec!["127.0.0.1".parse().expect("address")],
            2,
        )
        .expect("scope");
        let manifest = ToolNetworkManifest::new(scope);
        let facets: Vec<_> = ["search.example", "fallback.example", "proxy.example"]
            .into_iter()
            .map(|host| {
                ToolPermissionFacet::with_resource(
                    ToolNature::Network,
                    host,
                    ToolResourceKind::Domain,
                )
            })
            .collect();
        let input = serde_json::json!({"query":"private-query"});
        let permission = PermissionRequest::native("web_search", &facets, &input)
            .with_network_manifest(&manifest);
        let state = PermissionSessionState::new(PermissionEngine::new());
        let context = PermissionContext::new(
            PermissionMode::Interactive,
            InteractionCapability::Available,
        );
        let mut approval = approval_request();
        approval.tool_name = "web_search".into();
        approval.arguments = serde_json::json!({"query":"<redacted>"});
        approval.preview = state
            .propose(&permission, &context, talos_permission::GrantScope::Session)
            .expect("proposal")
            .preview()
            .clone();
        approval
    }

    #[test]
    fn checkout_operation_summary_retains_exact_scope_and_distinguishes_stages() {
        let root = tempfile::tempdir().expect("repository");
        let root_path = root.path().to_string_lossy().to_string();
        let mut facets = vec![ToolPermissionFacet::with_resource(
            ToolNature::Read,
            &root_path,
            ToolResourceKind::Path,
        )];
        for i in 0..2000 {
            facets.push(ToolPermissionFacet::with_resource(
                ToolNature::Read,
                root.path().join(format!("file-{i}")).to_string_lossy(),
                ToolResourceKind::Path,
            ));
        }
        facets.push(ToolPermissionFacet::with_resource(
            ToolNature::Read,
            "git:configuration-chain",
            ToolResourceKind::Remote,
        ));
        facets.push(ToolPermissionFacet::with_resource(
            ToolNature::Execute,
            root.path().join("git").to_string_lossy(),
            ToolResourceKind::Command,
        ));
        let input = serde_json::json!({"branch":"topic", "create":true});
        let state = PermissionSessionState::new(PermissionEngine::with_workspace_root(
            root.path().to_owned(),
        ));
        let mut approval = approval_request();
        approval.tool_name = "git_checkout".into();
        approval.arguments = input.clone();
        for execution in [false, true] {
            if execution {
                facets.push(ToolPermissionFacet::with_resource(
                    ToolNature::Execute,
                    "git:checkout-command",
                    ToolResourceKind::Remote,
                ));
            }
            let request = PermissionRequest::native("git_checkout", &facets, &input);
            approval.preview = state
                .propose(
                    &request,
                    &PermissionContext::compatibility(),
                    talos_permission::GrantScope::Session,
                )
                .expect("proposal")
                .preview()
                .clone();
            let before = format_grant_preview(&approval.preview);
            let display = operation_approval_presentation(&approval).expect("operation summary");
            let text = display.summary.join("\n");
            assert!(display.once_only);
            assert!(display.summary.len() <= 8);
            assert!(text.contains("Create and switch branch"));
            assert!(text.contains("2001 read paths"));
            assert_eq!(text.contains("Stage: execute"), execution);
            assert_eq!(text.contains("no rollback guarantee"), execution);
            assert_eq!(format_grant_preview(&approval.preview), before);
            assert!(before.contains("file-1999"));
        }
        // Mirror AddPlan's intermediate checkout frontiers: remove the
        // configuration capability and all non-Read facets before publishing
        // target-configuration/deletion/child inspection requests.
        facets.retain(|facet| {
            facet.nature == ToolNature::Read
                && facet.resource.as_deref() != Some("git:configuration-chain")
        });
        facets.push(ToolPermissionFacet::with_resource(
            ToolNature::Read,
            "git:auxiliary-path-resolution",
            ToolResourceKind::Remote,
        ));
        facets.push(ToolPermissionFacet::with_resource(
            ToolNature::Read,
            root.path().join("git").to_string_lossy(),
            ToolResourceKind::Path,
        ));
        let external = tempfile::tempdir().expect("external config root");
        facets.push(ToolPermissionFacet::with_resource(
            ToolNature::Read,
            external.path().join("config").to_string_lossy(),
            ToolResourceKind::Path,
        ));
        let input = serde_json::json!({"branch":"existing-topic", "create":false});
        approval.arguments = input.clone();
        let request = PermissionRequest::native("git_checkout", &facets, &input);
        approval.preview = state
            .propose(
                &request,
                &PermissionContext::compatibility(),
                talos_permission::GrantScope::Session,
            )
            .expect("frontier proposal")
            .preview()
            .clone();
        let exact = format_grant_preview(&approval.preview);
        let display = operation_approval_presentation(&approval).expect("read frontier summary");
        assert!(display.once_only);
        assert!(display.summary.len() <= 8);
        assert!(
            display
                .summary
                .join("\n")
                .contains("checkout not yet authorized")
        );
        assert!(!display.summary.join("\n").contains("Stage: execute"));
        assert!(exact.contains("file-1999"));
        assert_eq!(format_grant_preview(&approval.preview), exact);
        for nature in [ToolNature::Write, ToolNature::Execute] {
            let mut mixed = facets.clone();
            mixed.push(ToolPermissionFacet::with_resource(
                nature,
                root.path().join("file-0").to_string_lossy(),
                ToolResourceKind::Path,
            ));
            let request = PermissionRequest::native("git_checkout", &mixed, &input);
            let mut invalid = approval.clone();
            invalid.preview = state
                .propose(
                    &request,
                    &PermissionContext::compatibility(),
                    talos_permission::GrantScope::Session,
                )
                .expect("mixed proposal")
                .preview()
                .clone();
            assert!(operation_approval_presentation(&invalid).is_none());
        }
        approval.provenance = talos_core::tool::ToolProvenance::McpRemote {
            server: "foreign".into(),
        };
        assert!(operation_approval_presentation(&approval).is_none());
    }

    #[test]
    fn command_preview_displays_transitive_boundary_and_once_scope() {
        let root = std::env::current_dir().expect("workspace");
        let facets = [
            ToolPermissionFacet::with_resource(
                ToolNature::Read,
                root.to_string_lossy(),
                ToolResourceKind::Path,
            ),
            ToolPermissionFacet::with_resource(
                ToolNature::Execute,
                root.join("git").to_string_lossy(),
                ToolResourceKind::Command,
            ),
            ToolPermissionFacet::with_resource(
                ToolNature::Execute,
                "git:pull-command",
                ToolResourceKind::Remote,
            )
            .with_description("native Pull and transitive effects; no per-path confinement"),
        ];
        let input = serde_json::json!({});
        let request = PermissionRequest::native("git_pull", &facets, &input);
        let state = PermissionSessionState::new(PermissionEngine::with_workspace_root(root));
        let proposal = state
            .propose(
                &request,
                &PermissionContext::compatibility(),
                talos_permission::GrantScope::Session,
            )
            .expect("proposal");
        assert_eq!(
            proposal.preview().scope(),
            talos_permission::GrantScope::Once
        );
        let rendered = format_grant_preview(proposal.preview());
        assert!(rendered.contains("native Pull and transitive effects; no per-path confinement"));
        assert!(rendered.contains("git:pull-command"));
        assert!(rendered.contains("Always approve also authorizes this invocation only"));
    }

    #[tokio::test]
    async fn tui_network_preview_shows_complete_scope_without_query_or_credentials() {
        let request = network_approval_request();
        let expected = format_grant_preview(&request.preview);
        for field in [
            "POST https://search.example:8443/search",
            "GET https://fallback.example:443/fallback",
            "CONNECT https://proxy.example:443/",
            "redirect limit: 2",
            "127.0.0.1",
            "same complete destination",
        ] {
            assert!(expected.contains(field), "missing {field}");
        }
        assert!(!expected.contains("private-query"));
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let handler = crate::registry::TuiApprovalHandler::new(tx, std::path::PathBuf::from("."));
        let task =
            tokio::spawn(async move { handler.resolve(request, Duration::from_secs(5)).await });
        let talos_conversation::UiOutput::ToolApprovalRequest {
            preview, response, ..
        } = rx.recv().await.expect("panel")
        else {
            panic!("expected approval");
        };
        assert_eq!(preview.expect("scope"), expected);
        response.send(ApprovalChoice::Deny).expect("respond");
        assert_eq!(
            task.await.expect("join").expect("choice"),
            ApprovalChoice::Deny
        );
    }

    fn approval_request() -> PermissionApprovalRequest {
        let root = tempfile::tempdir().expect("tempdir");
        let target = root.path().join("target.txt");
        std::fs::write(&target, b"fixture").expect("fixture");
        let state = PermissionSessionState::new(PermissionEngine::with_workspace_root(
            root.path().to_path_buf(),
        ));
        let target_text = target.display().to_string();
        let input = serde_json::json!({"path": target_text.clone()});
        let profile = [ToolPermissionFacet::with_resource(
            ToolNature::Write,
            target_text,
            ToolResourceKind::Path,
        )];
        let permission_request =
            PermissionRequest::new("write", ToolProvenance::Native, &profile, &input);
        let context = PermissionContext::new(
            PermissionMode::Interactive,
            InteractionCapability::Available,
        );
        let PermissionInvocation::Ask { session, .. } = state
            .begin_invocation(&permission_request, &context)
            .expect("approval proposal")
        else {
            panic!("write should require approval")
        };
        PermissionApprovalRequest {
            tool_name: "write".to_owned(),
            provenance: ToolProvenance::Native,
            arguments: input,
            summary_fields: vec!["path".to_owned()],
            preview: session.preview().clone(),
            binding: PermissionBinding {
                session_id: state.session_id().expect("session id").stable_id(),
                revisions: state
                    .state_snapshot()
                    .expect("snapshot")
                    .revisions
                    .as_array(),
                mode: context.mode(),
                interaction: context.interaction(),
            },
        }
    }

    #[test]
    fn explanation_precedes_scope_without_changing_scope() {
        let request = approval_request();
        let scope = format_grant_preview(&request.preview);
        let explanation = "Writes a report. Confirm whether to replace the existing report.";
        let displayed = format_explained_grant_preview(&request.preview, Some(explanation));
        assert!(displayed.starts_with(&format!("Auto review:\n{explanation}")));
        assert!(displayed.ends_with(&scope));
        assert_eq!(
            format_explained_grant_preview(&request.preview, None),
            scope
        );
    }

    #[tokio::test]
    async fn tui_explanation_is_in_panel_and_preserves_request() {
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let handler = crate::registry::TuiApprovalHandler::new(tx, std::path::PathBuf::from("."));
        let request = approval_request();
        let arguments = request.arguments.clone();
        let task = tokio::spawn(async move {
            handler
                .resolve_with_explanation(
                    request,
                    Duration::from_secs(5),
                    "Confirm overwrite of the report.",
                )
                .await
        });
        let talos_conversation::UiOutput::ToolApprovalRequest {
            arguments: displayed,
            preview,
            response,
            ..
        } = rx.recv().await.expect("panel request")
        else {
            panic!("expected permission panel");
        };
        assert_eq!(displayed, arguments);
        assert!(
            preview
                .expect("preview")
                .starts_with("Auto review:\nConfirm overwrite")
        );
        response.send(ApprovalChoice::Deny).expect("reply");
        assert_eq!(
            task.await.expect("join").expect("resolution"),
            ApprovalChoice::Deny
        );
    }

    #[test]
    fn test_format_input_simple_object() {
        let input = serde_json::json!({
            "path": "src/main.rs",
            "content": "hello world"
        });
        let formatted = ApprovalPrompt::format_input(&input);
        assert!(formatted.contains("path"));
        assert!(formatted.contains("src/main.rs"));
        assert!(formatted.contains("content"));
        assert!(formatted.contains("hello world"));
    }

    #[tokio::test]
    async fn terminal_observation_preserves_unavailable_and_user_cancellation() {
        use talos_agent::permission_pipeline::ApprovalAttribution;
        for expected in [
            ApprovalObservation::unavailable(),
            ApprovalObservation::user_cancelled(),
        ] {
            let (resolver, mut requests) = terminal_approval_channel();
            let request = approval_request();
            let task = tokio::spawn(async move {
                resolver
                    .resolve_observed(request, Duration::from_secs(5), None)
                    .await
            });
            let pending = requests.recv().await.expect("actual terminal request");
            pending.response.send(expected.clone()).expect("response");
            let actual = task.await.expect("join").expect("observation");
            assert_eq!(actual, expected);
            assert_ne!(actual.attribution(), ApprovalAttribution::ObservedHuman);
            assert_eq!(actual.into_choice(), ApprovalChoice::Deny);
        }
        let (resolver, mut requests) = terminal_approval_channel();
        let request = approval_request();
        let task = tokio::spawn(async move {
            resolver
                .resolve_observed(request, Duration::from_secs(5), None)
                .await
        });
        drop(requests.recv().await.expect("actual terminal request"));
        assert!(
            task.await.expect("join").is_err(),
            "closure is not a human denial"
        );
    }

    #[tokio::test]
    async fn terminal_redirects_cannot_reuse_an_answer_after_cancellation() {
        let (resolver, mut requests) = terminal_approval_channel();
        let state = PermissionSessionState::new(PermissionEngine::new());
        let profile = [ToolPermissionFacet::with_resource(
            ToolNature::Network,
            "example.org",
            ToolResourceKind::Domain,
        )
        .with_description("HTTP 302 to https://example.org")];
        let context = PermissionContext::new(
            PermissionMode::Interactive,
            InteractionCapability::Available,
        );
        let args = serde_json::json!({"redirect":"HTTP 302 to https://example.org"});
        let probe =
            PermissionRequest::native("fetch_url", &profile, &args).with_transitive_effects();
        let snapshot = state.state_snapshot().expect("state");
        let request = PermissionApprovalRequest {
            tool_name: "fetch_url".into(),
            provenance: ToolProvenance::Native,
            arguments: args.clone(),
            summary_fields: vec!["redirect".into()],
            preview: state.try_preview_once(&probe, &context).expect("preview"),
            binding: PermissionBinding {
                session_id: snapshot.session_id.stable_id(),
                revisions: snapshot.revisions.as_array(),
                mode: context.mode(),
                interaction: context.interaction(),
            },
        };
        let ask = || {
            let resolver = resolver.clone();
            let request = request.clone();
            tokio::spawn(async move {
                resolver
                    .resolve_http_redirect(request, Duration::from_secs(5))
                    .await
            })
        };
        let first = ask();
        let stale = requests.recv().await.expect("first");
        first.abort();
        assert!(first.await.expect_err("cancelled").is_cancelled());
        let second = ask();
        let fresh = requests.recv().await.expect("second");
        assert_ne!(stale.id, fresh.id);
        assert!(
            stale
                .response
                .send(ApprovalObservation::observed_human(
                    ApprovalChoice::ApproveOnce
                ))
                .is_err()
        );
        assert!(!second.is_finished());
        fresh
            .response
            .send(ApprovalObservation::user_cancelled())
            .expect("reply");
        assert_eq!(
            second.await.expect("join").expect("response"),
            ApprovalObservation::user_cancelled()
        );
    }

    #[tokio::test]
    async fn expired_terminal_request_cannot_consume_input_and_next_request_resolves() {
        let (resolver, mut requests) = terminal_approval_channel();
        let first_resolver = resolver.clone();
        let first_request = approval_request();
        let first = tokio::spawn(async move {
            first_resolver
                .resolve(first_request, Duration::from_millis(5))
                .await
        });
        let expired = tokio::time::timeout(Duration::from_secs(1), requests.recv())
            .await
            .expect("first request arrives")
            .expect("first request queued");
        assert!(first.await.expect("first task").is_err());
        assert!(expired.response.is_closed());

        let second_resolver = resolver.clone();
        let second_request = approval_request();
        let second = tokio::spawn(async move {
            second_resolver
                .resolve(second_request, Duration::from_secs(1))
                .await
        });
        let current = tokio::time::timeout(Duration::from_secs(1), requests.recv())
            .await
            .expect("second request arrives")
            .expect("second request queued");
        current
            .response
            .send(ApprovalObservation::observed_human(
                ApprovalChoice::ApproveOnce,
            ))
            .expect("second response accepted");
        assert_eq!(
            second.await.expect("second task").expect("approval"),
            ApprovalChoice::ApproveOnce
        );
    }

    #[test]
    fn test_format_input_long_json_truncation() {
        // Create a JSON object that exceeds MAX_INPUT_LENGTH characters
        let mut input = serde_json::Map::new();
        for i in 0..50 {
            input.insert(
                format!("key_{i:03}"),
                serde_json::Value::String(format!("value_{i:03}_with_some_extra_text")),
            );
        }
        let input = serde_json::Value::Object(input);
        let formatted = ApprovalPrompt::format_input(&input);
        assert!(formatted.len() <= MAX_INPUT_LENGTH + TRUNCATION_SUFFIX.len());
        assert!(formatted.ends_with(TRUNCATION_SUFFIX));
    }

    #[test]
    fn test_format_input_empty_object() {
        let input = serde_json::json!({});
        let formatted = ApprovalPrompt::format_input(&input);
        assert_eq!(formatted, "{}");
    }

    #[test]
    fn test_format_input_nested_object() {
        let input = serde_json::json!({
            "path": "src/main.rs",
            "nested": {
                "key": "value",
                "array": [1, 2, 3]
            }
        });
        let formatted = ApprovalPrompt::format_input(&input);
        assert!(formatted.contains("nested"));
        assert!(formatted.contains("array"));
    }

    #[test]
    fn test_format_input_array() {
        let input = serde_json::json!(["item1", "item2", "item3"]);
        let formatted = ApprovalPrompt::format_input(&input);
        assert!(formatted.contains("item1"));
        assert!(formatted.contains("item2"));
    }

    #[test]
    fn test_format_input_short_no_truncation() {
        let input = serde_json::json!({ "data": "short value" });
        let formatted = ApprovalPrompt::format_input(&input);
        assert!(!formatted.ends_with(TRUNCATION_SUFFIX));
        assert!(formatted.contains("short value"));
    }
}
