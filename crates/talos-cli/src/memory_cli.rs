use anyhow::{Context, Result, bail};
use clap::{Args, Subcommand};
use std::io::Read;
use talos_runtime::notebook::{Action, Notebook, OwnerCommand, Scope, manage};
use uuid::Uuid;

/// Without --session, operate on the private global book.
#[derive(Args, Clone)]
pub(crate) struct Book {
    /// Use this existing local session instead of global.
    #[arg(long)]
    session: Option<Uuid>,
}

#[derive(Args, Clone)]
pub(crate) struct Directory {
    #[command(flatten)]
    book: Book,
    /// Continue a prior listing or search.
    #[arg(long)]
    cursor: Option<String>,
    /// Return 1 to 10 entries.
    #[arg(long)]
    limit: Option<usize>,
}

#[derive(Subcommand, Clone)]
pub(crate) enum MemoryCommand {
    /// Show consent and counts without reading page content.
    Status(Book),
    /// Enable model access for new runtimes and quarantine eligible legacy entries.
    Enable,
    /// Immediately revoke model access. Existing pages remain available to you.
    Disable,
    /// List IDs, revisions and headings.
    List(Directory),
    /// Search for a literal substring.
    Search {
        #[command(flatten)]
        directory: Directory,
        query: String,
    },
    /// Read a page, or export it as JSON to stdout.
    #[command(visible_alias = "export")]
    Read {
        #[command(flatten)]
        book: Book,
        id: String,
    },
    /// Create or replace a Markdown page. Read at most 8192 bytes from stdin.
    Write {
        #[command(flatten)]
        book: Book,
        #[arg(long)]
        title: Option<String>,
        #[arg(long, requires = "revision")]
        id: Option<String>,
        #[arg(long, requires = "id")]
        revision: Option<i64>,
    },
    /// Remove the observed revision. Transcripts and backups are separate.
    Delete {
        #[command(flatten)]
        book: Book,
        id: String,
        #[arg(long)]
        revision: i64,
    },
    /// Review quarantined legacy handles (use the last handle as --after).
    Pending {
        #[arg(long)]
        after: Option<String>,
    },
    /// Inspect or export one pending entry as JSON to stdout.
    #[command(visible_alias = "export-legacy")]
    Inspect { handle: String },
    /// Re-author a pending entry. Supply its exact reviewed body on stdin.
    Adopt {
        #[command(flatten)]
        book: Book,
        handle: String,
    },
    /// Permanently dismiss a pending entry without modifying its offline source.
    Dismiss { handle: String },
    /// Retired. Use explicit notebook writes.
    #[command(hide = true)]
    Consolidate {
        #[arg(long)]
        session: Option<String>,
    },
    /// Retired. Use explicit revision-checked deletion.
    #[command(hide = true)]
    Retention {
        #[arg(long)]
        min_confidence: Option<f64>,
        #[arg(long)]
        max_age_days: Option<i64>,
        #[arg(long)]
        unreinforced_only: bool,
    },
}

fn body() -> Result<String> {
    let mut value = String::new();
    std::io::stdin()
        .lock()
        .take(8193)
        .read_to_string(&mut value)
        .context("expected UTF-8 on stdin")?;
    if value.len() > 8192 {
        bail!("maximum notebook body is 8192 UTF-8 bytes")
    }
    Ok(value)
}

pub(crate) fn profile(session: Option<Uuid>) -> Result<Notebook> {
    let sessions = talos_session::SessionManager::default_sessions_dir()?;
    let root = sessions
        .parent()
        .filter(|root| root.is_absolute())
        .context("no private Talos home available")?;
    Ok(Notebook::new(root, session))
}

pub(crate) fn run_memory_command(cmd: MemoryCommand) -> Result<()> {
    use MemoryCommand::*;
    let session = match &cmd {
        Status(book)
        | Read { book, .. }
        | Write { book, .. }
        | Delete { book, .. }
        | Adopt { book, .. }
        | List(Directory { book, .. })
        | Search {
            directory: Directory { book, .. },
            ..
        } => book.session,
        _ => None,
    };
    let notes = profile(session)?;
    let scope = match session {
        Some(id) => {
            talos_session::SessionManager::new()?
                .get_session(&id)
                .context("unknown local session")?;
            Scope::Session
        }
        None => Scope::Global,
    };
    let command = match cmd {
        Status(_) => OwnerCommand::Status,
        Enable => OwnerCommand::Enable,
        Disable => OwnerCommand::Disable,
        List(Directory { cursor, limit, .. }) => OwnerCommand::Page(Action::List {
            scope,
            cursor,
            limit,
        }),
        Search {
            directory: Directory { cursor, limit, .. },
            query,
        } => OwnerCommand::Page(Action::Search {
            scope,
            cursor,
            limit,
            query,
        }),
        Read { id, .. } => OwnerCommand::Page(Action::Read { scope, id }),
        Write {
            id,
            revision,
            title,
            ..
        } => OwnerCommand::Page(Action::Write {
            scope,
            id,
            expected_revision: revision,
            title,
            content: body()?,
        }),
        Delete { id, revision, .. } => OwnerCommand::Page(Action::Delete {
            scope,
            id,
            expected_revision: revision,
        }),
        Pending { after } => OwnerCommand::Pending(after),
        Inspect { handle } => OwnerCommand::Inspect(handle),
        Adopt { handle, .. } => OwnerCommand::Adopt(handle, scope, body()?),
        Dismiss { handle } => OwnerCommand::Dismiss(handle),
        Consolidate { .. } | Retention { .. } => bail!(
            "retired command. Use 'talos memory enable', then list, write or delete. Review legacy rows with 'talos memory pending'."
        ),
    };
    let value = owner_operation(&notes, command)?;
    println!("{}", serde_json::to_string_pretty(&value)?);
    Ok(())
}

/// All standalone owner commands, including storage maintenance, load
/// the same policy and authorize the same physical notebook resource.
pub(crate) fn owner_operation(
    notes: &Notebook,
    command: OwnerCommand,
) -> Result<serde_json::Value> {
    let path = notes.database_path();
    let root = path.parent().context("no private Talos home available")?;
    let policy = talos_runtime::notebook::owner_policy(root, &std::env::current_dir()?)
        .map_err(anyhow::Error::msg)?;
    manage(notes, &policy, command).map_err(anyhow::Error::msg)
}

pub(crate) fn local(
    sessions_dir: &std::path::Path,
    session: &talos_runtime::notebook::OwnerSession,
    workspace: &std::path::Path,
    text: &str,
) -> String {
    let operation = || -> Result<String> {
        let command = talos_runtime::notebook::owner_input(text).map_err(anyhow::Error::msg)?;
        let root = sessions_dir
            .parent()
            .filter(|_| sessions_dir.is_absolute() && sessions_dir.ends_with("sessions"))
            .context("no private Talos home available")?;
        let profile = talos_runtime::local_storage::LocalStorageProfile::under_talos_root(root);
        let permissions =
            talos_runtime::notebook::owner_policy(root, workspace).map_err(anyhow::Error::msg)?;
        let output =
            talos_runtime::notebook::manage_session(&profile, session, &permissions, command)
                .map_err(anyhow::Error::msg)?;
        Ok(serde_json::to_string_pretty(&output)?)
    };
    operation().unwrap_or_else(|err| format!("Notebook unavailable. {err}"))
}
