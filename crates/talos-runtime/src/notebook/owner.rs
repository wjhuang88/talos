//! Explicit local management. Never install this interface as a model tool.
use super::policy::check_denial;
use super::{Action, Notebook, Scope};
use serde_json::{Value, json};
use talos_core::tool::{ToolNature, ToolPermissionFacet, ToolResourceKind};
use talos_permission::PermissionEngine;

/// An operation submitted directly by the owner in a trusted host control.
pub enum OwnerCommand {
    /// Inspect counts and consent without opening an absent database.
    Status,
    /// Enable the tool for newly opened runtimes.
    Enable,
    /// Revoke consent including pending invocations.
    Disable,
    /// Inspect, export, edit or delete a page.
    Page(Action),
    /// Review a bounded batch of opaque legacy handles.
    Pending(Option<String>),
    /// Inspect or export one quarantined record.
    Inspect(String),
    /// Permanently exclude one pending record.
    Dismiss(String),
    /// Confirm a reviewed body and choose a new book.
    Adopt(String, Scope, String),
    /// Checkpoint the live store only.
    Checkpoint,
    /// Reclaim unused space in the live store only.
    Vacuum,
}

/// Handle a deliberate local owner action. Explicit submission answers Ask for
/// this one command only. Denials stand and no session grant is created.
pub fn manage(
    notebook: &Notebook,
    permissions: &PermissionEngine,
    command: OwnerCommand,
) -> Result<Value, String> {
    manage_inner(notebook, permissions, command, None)
}

/// Lightweight identity for a queued local action. No transcript, branches
/// or project contents are copied into the owner command queue.
pub struct OwnerSession {
    id: uuid::Uuid,
    path: std::path::PathBuf,
    persisted: bool,
}

impl From<&talos_session::Session> for OwnerSession {
    fn from(session: &talos_session::Session) -> Self {
        Self {
            id: session.id,
            path: session.file_path.clone(),
            persisted: session.persisted,
        }
    }
}

impl OwnerSession {
    /// The durable ID at submission time, for routing a local result.
    pub fn id(&self) -> uuid::Uuid {
        self.id
    }

    fn verify(&self, root: &std::path::Path) -> Result<(), String> {
        // Exactly one workspace directory and one known transcript name.
        // The manager chooses the root. Never derive it from the session.
        let relative = self
            .path
            .strip_prefix(root)
            .map_err(|_| "session does not belong to this profile")?;
        let mut parts = relative.components();
        use std::path::Component::Normal;
        let (Some(Normal(folder)), Some(Normal(name)), None) =
            (parts.next(), parts.next(), parts.next())
        else {
            return Err("invalid session location".into());
        };
        if self.id.is_nil()
            || !["tlog", "jsonl"]
                .iter()
                .any(|ext| name.to_str() == Some(&format!("{}.{ext}", self.id)))
        {
            return Err("invalid session identity".into());
        }
        for path in [root.to_owned(), root.join(folder), self.path.clone()] {
            match std::fs::symlink_metadata(&path) {
                Ok(meta)
                    if (path == self.path && meta.is_file())
                        || (path != self.path && meta.is_dir()) => {}
                Err(e) if !self.persisted && e.kind() == std::io::ErrorKind::NotFound => {}
                _ => return Err("invalid session location".into()),
            }
        }
        Ok(())
    }
}

/// Handle a local owner command on a possibly deferred terminal session.
/// A session-only page must have a durable identity even before the first
/// conversational turn. Persist only the empty session file, never the command.
pub fn manage_session(
    profile: &crate::local_storage::LocalStorageProfile,
    session: &OwnerSession,
    permissions: &PermissionEngine,
    command: OwnerCommand,
) -> Result<Value, String> {
    session.verify(&profile.sessions_dir())?;
    manage_inner(
        &profile.notebook(Some(session.id)),
        permissions,
        command,
        Some(session),
    )
}

fn manage_inner(
    notebook: &Notebook,
    permissions: &PermissionEngine,
    command: OwnerCommand,
    session: Option<&OwnerSession>,
) -> Result<Value, String> {
    use OwnerCommand::*;
    let notebook = notebook.resolved().map_err(|e| e.to_string())?;
    let (input, write) = match &command {
        Page(action) => (
            serde_json::to_value(action).map_err(|_| "invalid page request")?,
            action.mutates(),
        ),
        Status => (json!({"action":"status"}), false),
        Enable => (json!({"action":"enable"}), true),
        Disable => (json!({"action":"disable"}), true),
        Pending(after) => (json!({"action":"pending","after":after}), false),
        Inspect(id) => (json!({"action":"inspect","handle":id}), false),
        Dismiss(id) => (json!({"action":"dismiss","handle":id}), true),
        Adopt(id, scope, body) => (
            json!({"action":"adopt","handle":id,"scope":scope,"content":body}),
            true,
        ),
        Checkpoint => (json!({"action":"checkpoint"}), true),
        Vacuum => (json!({"action":"vacuum"}), true),
    };
    let nature = if write {
        ToolNature::Write
    } else {
        ToolNature::Read
    };
    let path = notebook.database_path();
    let resource = path.to_str().ok_or("unsupported notebook profile path")?;
    let facets = [ToolPermissionFacet::with_resource(
        nature,
        resource,
        ToolResourceKind::Path,
    )];
    check_denial(permissions, &facets, &input)?;
    let check_legacy_read = || {
        let path = notebook.legacy_path();
        let resource = path.to_str().ok_or("unsupported notebook profile path")?;
        check_denial(
            permissions,
            &[ToolPermissionFacet::with_resource(
                ToolNature::Read,
                resource,
                ToolResourceKind::Path,
            )],
            &input,
        )
    };
    if matches!(&command, Inspect(_) | Adopt(..)) {
        check_legacy_read()?;
    }
    if matches!(
        &command,
        Page(Action::Write {
            scope: Scope::Session,
            ..
        }) | Adopt(_, Scope::Session, _)
    ) && let Some(session) = session
        && !session.persisted
    {
        if notebook.bind().map_err(|e| e.to_string())?.is_none() {
            return Err("notebook disabled".into());
        }
        let resource = session.path.to_str().ok_or("unsupported session path")?;
        check_denial(
            permissions,
            &[ToolPermissionFacet::with_resource(
                ToolNature::Write,
                resource,
                ToolResourceKind::Path,
            )],
            &input,
        )?;
        talos_session::Session::new_deferred(
            session.id,
            String::new(),
            String::new(),
            session.path.clone(),
        )
        .ensure_persisted()
        .map_err(|_| "cannot persist the current session")?;
    }
    let result = match command {
        Status => notebook.status().map(|value| json!(value)),
        Enable => notebook
            .enable_with_legacy_access(check_legacy_read().is_ok())
            .map(|()| json!({"enabled":true,"reopen_runtime":true})),
        Disable => notebook.disable().map(|()| json!({"enabled":false})),
        Page(action) => notebook.manage(&action),
        Pending(after) => notebook.pending(after.as_deref()),
        Inspect(id) => notebook.inspect_legacy(&id),
        Dismiss(id) => notebook
            .dismiss_legacy(&id)
            .map(|()| json!({"dismissed":true})),
        Adopt(id, scope, body) => notebook.adopt_legacy(&id, scope, &body),
        Checkpoint => notebook.checkpoint().map(|()| json!({"checkpoint":true})),
        Vacuum => notebook.vacuum().map(|()| json!({"vacuum":true})),
    };
    result.map_err(|e| e.to_string())
}

/// Parse the local /memory control after the host has intercepted it before
/// submission, command expansion, transcript persistence and model dispatch.
pub fn owner_input(text: &str) -> Result<OwnerCommand, String> {
    let text = text.trim();
    match text {
        "" | "status" => Ok(OwnerCommand::Status),
        "enable" => Ok(OwnerCommand::Enable),
        "disable" => Ok(OwnerCommand::Disable),
        "list" | "list global" | "list session" => {
            let scope = if text == "list session" { Scope::Session } else { Scope::Global };
            Ok(OwnerCommand::Page(Action::List { scope, cursor: None, limit: None }))
        }
        _ if text.len() <= 64 * 1024 => serde_json::from_str(text).map(OwnerCommand::Page)
            .map_err(|_| "Use /memory status, enable, disable, list [global|session] or a JSON page action with scope.".into()),
        _ => Err("notebook command too large".into()),
    }
}
