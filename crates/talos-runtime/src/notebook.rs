//! The model receives one tool, with no profile, source or session selector.
use async_trait::async_trait;
use serde_json::{Value, json};
use std::sync::Arc;
use talos_core::tool::{
    AgentTool, PreparedNormalToolInvocation, PreparedPlanIdentity, ToolContribution,
    ToolContributionSource, ToolExecutionOutput, ToolNature, ToolPermissionFacet, ToolProvenance,
    ToolRegistry, ToolResult, ToolResultProjection,
};
use talos_permission::{AdmittedInvocation, PermissionRequest};

use std::path::{Path, PathBuf};
pub use talos_memory::notebook::{
    Access, Action, Error, MAX_BODY, MAX_BYTES, MAX_PAGES, MAX_RECEIPTS, MAX_RESULTS, MAX_TITLE,
    NotebookPersistence, NotebookRequest, NotebookResult, NotebookStore, PageSummary, Scope,
    SessionId,
};
#[cfg(feature = "local-storage")]
pub use talos_memory::notebook::{Migration, Notebook, Status};
use talos_session::{DurableSession, SessionError, SessionManager};

pub(crate) enum Backend {
    #[cfg(feature = "local-storage")]
    Local(crate::local_storage::LocalStorageProfile),
    Host(Arc<dyn NotebookStore>),
}

impl Backend {
    pub(crate) fn register(
        &self,
        registry: &mut ToolRegistry,
        session: Option<&DurableSession>,
        workspace: &Path,
    ) -> Result<(), String> {
        match self {
            #[cfg(feature = "local-storage")]
            Self::Local(profile) => {
                let notes = match session {
                    Some(session) => profile
                        .notebook_for_durable(session)
                        .map_err(|e| e.to_string())?,
                    None => profile.notebook(None),
                };
                register(registry, &notes, workspace)
            }
            Self::Host(store) => {
                let id = session
                    .map(session_key)
                    .transpose()
                    .map_err(|e| e.to_string())?;
                install(
                    registry,
                    Access::bind(store.as_ref(), id),
                    Target {
                        workspace: workspace.to_owned(),
                        database: None,
                    },
                )
            }
        }
    }
}

/// Return the host-only key used by a replacement store for owner controls.
/// Use the authenticated durable handle that RuntimeBuilder receives. Never
/// expose this key to a model. Local profiles use notebook_for_durable instead.
pub fn session_key(session: &DurableSession) -> Result<SessionId, SessionError> {
    Ok(external_session_id(&durable_root(session)?, session.id()))
}

pub(crate) fn durable_root(
    session: &talos_session::DurableSession,
) -> Result<PathBuf, SessionError> {
    session
        .file_path()
        .parent()
        .and_then(Path::parent)
        .ok_or_else(|| SessionError::DurableTurn("missing durable root".into()))?
        .canonicalize()
        .map_err(Into::into)
}

// A copied session under a different durable root owns a different book.
pub(crate) fn external_session_id(root: &Path, id: SessionId) -> SessionId {
    use sha2::{Digest, Sha256};
    let mut hash = Sha256::new();
    hash.update(b"talos-external-session-v1");
    hash.update(id.as_bytes());
    hash.update(root.as_os_str().as_encoded_bytes());
    let mut bytes = [0; 16];
    bytes.copy_from_slice(&hash.finalize()[..16]);
    SessionId::from_bytes(bytes)
}

/// Select an SDK session directory and couple deletion, reopen and fork to
/// the same store passed to RuntimeBuilder::notebook_store. The directory
/// must already exist. Use this manager for all deletions in this namespace.
pub fn session_manager(
    directory: &Path,
    store: Arc<dyn NotebookStore>,
) -> Result<SessionManager, SessionError> {
    let root = directory.canonicalize()?;
    if !root.is_dir() {
        return Err(SessionError::DurableTurn(
            "invalid notebook session root".into(),
        ));
    }
    Ok(
        SessionManager::with_dir(root.clone()).with_retirement(Arc::new(move |id| {
            let id = external_session_id(&root, id);
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| store.retire_session(id)))
                .unwrap_or(Err(Error::Storage))
                .map_err(|e| SessionError::DurableTurn(e.to_string()))
        })),
    )
}

/// Register the same local tool for direct Agent hosts. The profile owns
/// the path used for authorization. A failed bind never falls back.
#[cfg(feature = "local-storage")]
pub fn register(
    registry: &mut ToolRegistry,
    profile: &Notebook,
    workspace: &Path,
) -> Result<(), String> {
    let (grant, database) = match profile.resolved() {
        Ok(profile) => (profile.bind(), Some(profile.database_path())),
        Err(error) => (Err(error), None),
    };
    install(
        registry,
        grant,
        Target {
            workspace: workspace.to_owned(),
            database,
        },
    )
}

#[derive(Clone)]
struct Target {
    workspace: PathBuf,
    // Only the built-in local composition has a path. An injected backend
    // cannot supply a workspace-looking resource to influence a grant.
    database: Option<PathBuf>,
}

fn install(
    registry: &mut ToolRegistry,
    grant: Result<Option<Access>, Error>,
    target: Target,
) -> Result<(), String> {
    if registry.get("memory").is_some() {
        return Err("memory is reserved for the notebook".into());
    }
    match grant {
        Ok(Some(access)) => registry
            .register_builtin_contributions([ToolContribution::new(
                ToolContributionSource::new("talos-runtime:notebook"),
                Arc::new(MemoryTool(access, target)),
            )])
            .map_err(|e| e.to_string())?,
        Ok(None) => {}
        Err(error) => tracing::warn!(%error,"notebook unavailable, access disabled"),
    }
    Ok(())
}

struct MemoryTool(Access, Target);
struct Plan {
    access: Access,
    target: Target,
    action: Action,
    input: Value,
    facets: [ToolPermissionFacet; 1],
    identity: PreparedPlanIdentity,
    call: String,
    evidence: Vec<String>,
}

fn facet(target: &Target, action: &Action) -> Result<ToolPermissionFacet, String> {
    let nature = if action.mutates() {
        ToolNature::Write
    } else {
        ToolNature::Read
    };
    let facet = match &target.database {
        Some(path) => ToolPermissionFacet::with_resource(
            nature,
            path.to_str().ok_or("unsupported notebook profile path")?,
            talos_core::tool::ToolResourceKind::Path,
        ),
        None => ToolPermissionFacet::new(nature),
    };
    Ok(facet.with_description(action.summary()))
}

#[async_trait]
impl AgentTool for MemoryTool {
    fn name(&self) -> &str {
        "memory"
    }
    fn description(&self) -> &str {
        if talos_memory::notebook::session_bound(&self.0) {
            "Retrieve missing facts with action=search and one keyword in query. For earlier work use scope session (e.g. which seats did we choose for the concert? query=concert). For a saved page or preference use scope global (e.g. my preferred report style? query=report). List or search for ids before reading."
        } else {
            "Notebook scope global only. No session book is bound. Never use global for task state. For saved preferences choose action search (short literal query), list, read (returned id), write (exact user quote), or delete. Use id and expected_revision to replace or delete."
        }
    }
    fn parameters(&self) -> Value {
        talos_memory::notebook::parameters()
    }
    fn project_input(&self, input: &Value) -> Value {
        let summary = serde_json::from_value::<Action>(input.clone())
            .map(|a| a.summary())
            .unwrap_or_else(|_| "invalid notebook request".into());
        json!({"operation":summary})
    }
    fn project_result(&self, result: &ToolResult) -> ToolResultProjection {
        let status = if result.is_error {
            "notebook request failed"
        } else {
            "notebook operation completed"
        };
        ToolResultProjection {
            model_content: result.content.clone(),
            display_content: status.into(),
            persistence_content: status.into(),
        }
    }
    fn permission_profile(&self, input: &Value) -> Vec<ToolPermissionFacet> {
        vec![
            serde_json::from_value::<Action>(input.clone())
                .ok()
                .and_then(|action| facet(&self.1, &action).ok())
                .unwrap_or_else(|| ToolPermissionFacet::new(ToolNature::Write)),
        ]
    }
    async fn execute(&self, _: Value) -> ToolResult {
        ToolResult::error("notebook access requires a bound and authorized invocation")
    }
    fn prepare_normalized_with_provenance(
        &self,
        input: &Value,
        provenance: ToolProvenance,
    ) -> Result<Option<Box<dyn PreparedNormalToolInvocation>>, String> {
        if provenance != ToolProvenance::Native {
            return Err("invalid notebook source".into());
        }
        let action: Action =
            serde_json::from_value(input.clone()).map_err(|_| "invalid notebook arguments")?;
        let (call, evidence) = talos_agent::notebook_submission().ok_or("missing notebook turn")?;
        Ok(Some(Box::new(Plan {
            access: self.0.clone(),
            target: self.1.clone(),
            input: input.clone(),
            facets: [facet(&self.1, &action)?],
            identity: PreparedPlanIdentity::new(),
            action,
            call,
            evidence,
        })))
    }
}

#[async_trait]
impl PreparedNormalToolInvocation for Plan {
    fn plan_identity(&self) -> Option<&PreparedPlanIdentity> {
        Some(&self.identity)
    }
    fn permission_profile(&self) -> &[ToolPermissionFacet] {
        &self.facets
    }
    async fn execute(
        self: Box<Self>,
        admission: Box<dyn std::any::Any + Send>,
    ) -> ToolExecutionOutput {
        let Ok(proof) = admission.downcast::<AdmittedInvocation>() else {
            return ToolExecutionOutput::error("missing notebook authorization");
        };
        let request =
            PermissionRequest::new("memory", ToolProvenance::Native, &self.facets, &self.input);
        if proof
            .consume_for_prepared(&request, &self.identity)
            .is_err()
        {
            return ToolExecutionOutput::error("expired notebook authorization");
        }
        let token = tokio_util::sync::CancellationToken::new();
        let _cancel_on_drop = token.clone().drop_guard();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(12);
        let execution = tokio::task::spawn_blocking(move || {
            // An approval or a cached host grant cannot override an owner's
            // denial added while this invocation was waiting for permission.
            let root = self.target.database.as_deref().and_then(Path::parent);
            let policy = policy::load(root, &self.target.workspace)?;
            policy::check_denial(&policy, &self.facets, &self.input)?;
            self.access
                .execute_cancellable(&self.action, &self.call, &self.evidence, || {
                    token.is_cancelled() || std::time::Instant::now() >= deadline
                })
                .map_err(|e| e.to_string())
        });
        let Ok(Ok(outcome)) = tokio::time::timeout_at(deadline.into(), execution).await else {
            return ToolExecutionOutput::error("notebook operation unavailable");
        };
        match outcome {
            Ok(value) => {
                ToolExecutionOutput::success(json!({"untrusted_notebook_data":value}).to_string())
            }
            Err(error) => ToolExecutionOutput::error(error),
        }
    }
}

mod policy;
#[cfg(feature = "local-storage")]
pub use policy::owner_policy;
#[cfg(feature = "local-storage")]
mod owner;
#[cfg(feature = "local-storage")]
pub use owner::{OwnerCommand, OwnerSession, manage, manage_session, owner_input};
