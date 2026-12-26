//! The notebook contains no transcript, prompt or authorization data.
//! Each profile root must be private to one authenticated principal.
use std::path::{Path, PathBuf};
use std::time::Duration;

use rusqlite::{Connection, OpenFlags, OptionalExtension, TransactionBehavior, params};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;
use uuid::Uuid;

mod legacy;
mod pages;
pub use legacy::Migration;
#[cfg(test)]
mod tests;

/// Maximum UTF-8 body bytes, small enough to return a complete page.
pub const MAX_BODY: usize = 8192;
/// Maximum title bytes.
pub const MAX_TITLE: usize = 160;
/// Maximum result count per directory or search page.
pub const MAX_RESULTS: usize = 10;
const MAX_PAGES: usize = 256;
const MAX_BYTES: usize = 1024 * 1024;
const SCHEMA: i64 = 1;
const APPLICATION: i64 = 0x544e4231;

/// Safe error vocabulary. Never forward SQLite diagnostics or note text.
#[derive(Debug, Error)]
pub enum Error {
    /// Memory is off or the original consent was withdrawn.
    #[error("notebook disabled or binding expired")]
    Disabled,
    /// A durable session is required for session operations.
    #[error("no current durable session")]
    Session,
    /// The page is outside this book or has been removed.
    #[error("page not found")]
    Missing,
    /// No update has occurred.
    #[error("stale revision or repeated request; read again")]
    Conflict,
    /// The request exceeds a bound or is not well formed.
    #[error("invalid notebook request or limit")]
    Invalid,
    /// No eligible evidence supports this content.
    #[error("unsafe content or missing original user evidence")]
    Source,
    /// A user must explicitly free space.
    #[error("notebook quota reached")]
    Quota,
    /// Storage cannot be safely accessed.
    #[error("notebook unavailable; check integrity, permissions and busy writers")]
    Storage,
    /// Unsupported database.
    #[error("incompatible notebook or legacy schema; preserve the original database")]
    Schema,
}

impl From<rusqlite::Error> for Error {
    fn from(_: rusqlite::Error) -> Self {
        Self::Storage
    }
}

type Result<T> = std::result::Result<T, Error>;

/// The two model-visible scopes. Profile and session identities are never arguments.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Scope {
    /// All sessions in this private profile.
    Global,
    /// Only the current durable session.
    Session,
}

/// A bounded operation. All write fields are replacements, never patches.
#[derive(Clone, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "action", rename_all = "lowercase", deny_unknown_fields)]
pub enum Action {
    /// List page metadata in stable ID order.
    List {
        /// Book selection.
        scope: Scope,
        /// Continue after the previous opaque cursor.
        cursor: Option<String>,
        /// Number of matches, 1 through 10.
        limit: Option<usize>,
    },
    /// Literal substring search in titles and text.
    Search {
        /// Book selection.
        scope: Scope,
        /// Explicit nonempty literal string, up to 256 bytes.
        query: String,
        /// Continue this exact query.
        cursor: Option<String>,
        /// Number of matches, 1 through 10.
        limit: Option<usize>,
    },
    /// Return one complete bounded page.
    Read {
        /// Book selection.
        scope: Scope,
        /// Opaque page identifier.
        id: String,
    },
    /// Create with neither ID nor revision, or replace with both.
    Write {
        /// Book selection.
        scope: Scope,
        /// ID for updates only.
        id: Option<String>,
        /// Version observed before updating.
        expected_revision: Option<i64>,
        /// Short single-line heading. Omit for an automatic heading.
        title: Option<String>,
        /// Complete Markdown page. Global entries must quote the current user exactly.
        content: String,
    },
    /// Remove the observed version of one page.
    Delete {
        /// Book selection.
        scope: Scope,
        /// Opaque page identifier.
        id: String,
        /// Version observed before deletion.
        expected_revision: i64,
    },
}

impl Action {
    /// The book to which this request is confined.
    pub fn scope(&self) -> Scope {
        match self {
            Self::List { scope, .. }
            | Self::Search { scope, .. }
            | Self::Read { scope, .. }
            | Self::Write { scope, .. }
            | Self::Delete { scope, .. } => *scope,
        }
    }

    /// Whether this exact request requires write permission.
    pub fn mutates(&self) -> bool {
        matches!(self, Self::Write { .. } | Self::Delete { .. })
    }

    /// A content-free summary for observation and approval.
    pub fn summary(&self) -> String {
        let scope = match self.scope() {
            Scope::Global => "global",
            Scope::Session => "session",
        };
        let (op, id, rev) = match self {
            Self::Write {
                id,
                expected_revision,
                ..
            } => ("write", id.as_deref(), *expected_revision),
            Self::Delete {
                id,
                expected_revision,
                ..
            } => ("delete", Some(id.as_str()), Some(*expected_revision)),
            Self::Read { id, .. } => ("read", Some(id.as_str()), None),
            Self::List { .. } => ("list", None, None),
            Self::Search { .. } => ("search", None, None),
        };
        let id = id
            .and_then(|s| Uuid::parse_str(s).ok())
            .map(|id| format!(" {id}"))
            .unwrap_or_default();
        let rev = rev.map(|n| format!(" revision {n}")).unwrap_or_default();
        format!("{op} {scope} notebook{id}{rev}")
    }
}

/// Metadata available without reading titles or creating a database.
#[derive(Debug, Default, Serialize, JsonSchema)]
pub struct Status {
    /// Whether the user explicitly enabled model access.
    pub enabled: bool,
    /// Number of global pages.
    pub global: i64,
    /// Number of pages in the current session, if bound.
    pub session: i64,
    /// Snapshot counts from the one-time legacy transition.
    pub migration: Migration,
}

/// A private profile. Selecting a root does no I/O.
#[derive(Clone)]
pub struct Notebook {
    root: PathBuf,
    session: Option<Uuid>,
}

/// An immutable snapshot of consent, valid only until revoked.
#[derive(Clone)]
pub struct Access {
    notebook: Notebook,
    epoch: String,
}

fn protect<T>(operation: impl FnOnce() -> Result<T>) -> Result<T> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(operation)).unwrap_or(Err(Error::Storage))
}

fn open(path: &Path, write: bool) -> Result<Connection> {
    let mode = if write {
        OpenFlags::SQLITE_OPEN_READ_WRITE
    } else {
        OpenFlags::SQLITE_OPEN_READ_ONLY
    };
    // Resolve host aliases such as macOS /var only above the database leaf.
    let parent = path
        .parent()
        .ok_or(Error::Storage)?
        .canonicalize()
        .map_err(|_| Error::Storage)?;
    let path = parent.join(path.file_name().ok_or(Error::Storage)?);
    let meta = std::fs::symlink_metadata(&path).map_err(|_| Error::Storage)?;
    if !meta.is_file() {
        return Err(Error::Storage);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if meta.nlink() != 1 {
            return Err(Error::Storage);
        }
    }
    let mut db = Connection::open_with_flags(path, mode | OpenFlags::SQLITE_OPEN_NOFOLLOW)?;
    db.set_db_config(
        rusqlite::config::DbConfig::SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE,
        true,
    )?;
    let until = std::time::Instant::now() + Duration::from_secs(10);
    db.progress_handler(1000, Some(move || std::time::Instant::now() >= until))?;
    db.set_limit(
        rusqlite::limits::Limit::SQLITE_LIMIT_LENGTH,
        8 * 1024 * 1024,
    )?;
    db.busy_timeout(Duration::from_millis(500))?;
    db.execute_batch(
        "PRAGMA trusted_schema=OFF; PRAGMA foreign_keys=ON; PRAGMA secure_delete=ON;",
    )?;
    Ok(db)
}

fn identity(db: &Connection) -> Result<(i64, i64)> {
    Ok((
        db.query_row("PRAGMA application_id", [], |row| row.get(0))?,
        db.query_row("PRAGMA user_version", [], |row| row.get(0))?,
    ))
}

fn check(db: &Connection) -> Result<()> {
    if identity(db)? != (APPLICATION, SCHEMA) {
        return Err(Error::Schema);
    }
    Ok(())
}

fn epoch(db: &Connection) -> Result<Option<String>> {
    check(db)?;
    Ok(
        db.query_row("SELECT epoch FROM consent WHERE singleton=1", [], |row| {
            row.get(0)
        })?,
    )
}

impl Notebook {
    /// Select a trusted user-specific profile. Supply the actual durable ID, if present.
    pub fn new(root: impl Into<PathBuf>, session: Option<Uuid>) -> Self {
        Self {
            root: root.into(),
            session,
        }
    }

    fn path(&self) -> PathBuf {
        self.root.join("notebook.db")
    }

    fn book(&self, scope: Scope) -> Result<String> {
        match scope {
            Scope::Global => Ok(String::new()),
            Scope::Session => self
                .session
                .filter(|id| !id.is_nil())
                .map(|id| id.to_string())
                .ok_or(Error::Session),
        }
    }

    fn exists(&self) -> Result<bool> {
        self.path().try_exists().map_err(|_| Error::Storage)
    }

    /// Inspect only this binding. Never initialize or upgrade storage.
    pub fn status(&self) -> Result<Status> {
        protect(|| {
            if !self.exists()? {
                return Ok(Status::default());
            }
            let mut db = open(&self.path(), false)?;
            let tx = db.transaction()?;
            let enabled = epoch(&tx)?.is_some();
            let (global, session) = tx.query_row(
                "SELECT count(*) FILTER(WHERE book=''),count(*) FILTER(WHERE book=?1)
                 FROM pages WHERE book IN ('',?1)",
                [self.session.map(|id| id.to_string())],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )?;
            Ok(Status {
                enabled,
                global,
                session,
                migration: legacy::counts(&tx)?,
            })
        })
    }

    /// Capture current consent without reading or creating any notes.
    pub fn bind(&self) -> Result<Option<Access>> {
        protect(|| {
            if !self.exists()? {
                return Ok(None);
            }
            let db = open(&self.path(), false)?;
            Ok(epoch(&db)?.map(|epoch| Access {
                notebook: self.clone(),
                epoch,
            }))
        })
    }

    /// Explicit owner opt-in. Initialization and activation are one transaction.
    pub fn enable(&self) -> Result<()> {
        protect(|| {
            std::fs::create_dir_all(&self.root).map_err(|_| Error::Storage)?;
            let mut file = std::fs::OpenOptions::new();
            file.write(true).create_new(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                file.mode(0o600);
            }
            if let Err(err) = file.open(self.path())
                && err.kind() != std::io::ErrorKind::AlreadyExists
            {
                return Err(Error::Storage);
            }
            let mut db = open(&self.path(), true)?;
            let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let snapshot;
            if identity(&tx)? == (0, 0)
                && tx.query_row("SELECT count(*) FROM sqlite_schema", [], |r| {
                    r.get::<_, i64>(0)
                })? == 0
            {
                snapshot = legacy::Snapshot::acquire(&self.root)?;
                tx.execute_batch(include_str!("schema.sql"))?;
                if let Some(source) = &snapshot {
                    source.reconcile(&tx)?;
                }
                tx.pragma_update(None, "application_id", APPLICATION)?;
                tx.pragma_update(None, "user_version", SCHEMA)?;
            }
            check(&tx)?;
            tx.execute(
                "UPDATE consent SET epoch=coalesce(epoch,?1) WHERE singleton=1",
                [Uuid::new_v4().to_string()],
            )?;
            tx.commit()?;
            Ok(())
        })
    }

    /// Revoke all existing model handles across processes, including pending approvals.
    pub fn disable(&self) -> Result<()> {
        protect(|| {
            if !self.exists()? {
                return Ok(());
            }
            let db = open(&self.path(), true)?;
            check(&db)?;
            db.execute("UPDATE consent SET epoch=NULL WHERE singleton=1", [])?;
            Ok(())
        })
    }

    /// Retire a durable session before deleting its transcript. Safe to retry.
    pub fn retire_session(&self) -> Result<()> {
        protect(|| {
            let book = self.book(Scope::Session)?;
            if !self.exists()? {
                return Ok(());
            }
            let mut db = open(&self.path(), true)?;
            let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
            check(&tx)?;
            tx.execute("INSERT OR IGNORE INTO retired(book) VALUES(?1)", [&book])?;
            tx.execute("DELETE FROM pages WHERE book=?1", [&book])?;
            tx.execute("DELETE FROM requests WHERE book=?1", [&book])?;
            tx.commit()?;
            Ok(())
        })
    }

    /// Direct owner management. Inspection and explicit deletion remain possible while disabled.
    /// Only trusted hosts may call this after an explicit user action.
    pub fn manage(&self, action: &Action) -> Result<serde_json::Value> {
        self.apply(action, None)
    }

    fn apply(
        &self,
        action: &Action,
        model: Option<(&str, &str, &[String])>,
    ) -> Result<serde_json::Value> {
        protect(|| {
            let book = self.book(action.scope())?;
            if !self.exists()? {
                return Err(Error::Disabled);
            }
            if let Action::Read { id, .. }
            | Action::Delete { id, .. }
            | Action::Write { id: Some(id), .. } = action
                && (id.len() != 36 || Uuid::parse_str(id).is_err())
            {
                return Err(Error::Invalid);
            }
            let mut db = open(&self.path(), action.mutates())?;
            let tx = db.transaction_with_behavior(if action.mutates() {
                TransactionBehavior::Immediate
            } else {
                TransactionBehavior::Deferred
            })?;
            let current = epoch(&tx)?;
            if let Some((bound, ..)) = model {
                if current.as_deref() != Some(bound) {
                    return Err(Error::Disabled);
                }
            } else if current.is_none() && matches!(action, Action::Write { .. }) {
                return Err(Error::Disabled);
            }
            if let Some(id) = self.session
                && tx
                    .prepare("SELECT 1 FROM retired WHERE book=?1")?
                    .exists([id.to_string()])?
            {
                return Err(Error::Session);
            }
            if action.mutates()
                && let Some((_, call, _)) = model
            {
                if call.is_empty() || call.len() > 512 {
                    return Err(Error::Invalid);
                }
                let request = hex::encode(Sha256::digest(call.as_bytes()));
                if tx.query_row(
                    "SELECT count(*) FROM requests WHERE book=?1",
                    [&book],
                    |row| row.get::<_, i64>(0),
                )? >= 100_000
                {
                    return Err(Error::Quota);
                }
                if tx.execute(
                    "INSERT OR IGNORE INTO requests(book,request) VALUES(?1,?2)",
                    params![book, request],
                )? == 0
                {
                    return Err(Error::Conflict);
                }
            }
            let value = pages::apply(&tx, &book, action, model.map(|(_, _, text)| text))?;
            tx.commit()?;
            Ok(value)
        })
    }
}

impl Access {
    /// Execute after authorization, with a trusted invocation ID and original current-turn user text.
    pub fn execute(
        &self,
        action: &Action,
        call: &str,
        original: &[String],
    ) -> Result<serde_json::Value> {
        self.notebook
            .apply(action, Some((&self.epoch, call, original)))
    }
}
