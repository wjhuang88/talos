//! Bundled SQLite implementation and explicit local owner controls.
use super::*;

pub(super) const SCHEMA: i64 = 1;
pub(super) const APPLICATION: i64 = 0x544e4231;

impl From<rusqlite::Error> for Error {
    fn from(_: rusqlite::Error) -> Self {
        Self::Storage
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
    pub(super) root: PathBuf,
    pub(super) session: Option<Uuid>,
}

struct SqliteAccess {
    notebook: Notebook,
    epoch: String,
}

pub(super) fn open(path: &Path, write: bool) -> Result<Connection> {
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

pub(super) fn identity(db: &Connection) -> Result<(i64, i64)> {
    Ok((
        db.query_row("PRAGMA application_id", [], |row| row.get(0))?,
        db.query_row("PRAGMA user_version", [], |row| row.get(0))?,
    ))
}

pub(super) fn check(db: &Connection) -> Result<()> {
    if identity(db)? != (APPLICATION, SCHEMA) {
        return Err(Error::Schema);
    }
    Ok(())
}

pub(super) fn epoch(db: &Connection) -> Result<Option<String>> {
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

    /// Pin the resource used by an authorization decision to its physical
    /// profile directory. Never resolve or follow a database leaf symlink.
    /// For first use, resolve the existing ancestor without creating files.
    pub fn resolved(&self) -> Result<Self> {
        let root = std::path::absolute(&self.root).map_err(|_| Error::Storage)?;
        let mut candidate = root.as_path();
        loop {
            match candidate.canonicalize() {
                Ok(parent) => {
                    let relative = root.strip_prefix(candidate).map_err(|_| Error::Storage)?;
                    if relative
                        .components()
                        .any(|c| !matches!(c, std::path::Component::Normal(_)))
                    {
                        return Err(Error::Storage);
                    }
                    return Ok(Self::new(parent.join(relative), self.session));
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                    if std::fs::symlink_metadata(candidate).is_ok() {
                        return Err(Error::Storage);
                    }
                    candidate = candidate.parent().ok_or(Error::Storage)?;
                }
                Err(_) => return Err(Error::Storage),
            }
        }
    }

    /// Host-side location for configuring storage and path-bound permission checks.
    pub fn database_path(&self) -> PathBuf {
        self.path()
    }

    /// Source for permission checks on classification and owner-only review.
    pub fn legacy_path(&self) -> PathBuf {
        self.root.join("memory.db")
    }

    pub(super) fn path(&self) -> PathBuf {
        self.root.join("notebook.db")
    }

    pub(super) fn book(&self, scope: Scope) -> Result<String> {
        match scope {
            Scope::Global => Ok(String::new()),
            Scope::Session => self
                .session
                .filter(|id| !id.is_nil())
                .map(|id| id.to_string())
                .ok_or(Error::Session),
        }
    }

    pub(super) fn exists(&self) -> Result<bool> {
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
        Access::bind(self, self.session)
    }

    // Publish only an intact, disabled store. Deletion can then fence an ID
    // without ever reading the legacy source or opting the profile in.
    fn open_or_initialize(&self) -> Result<Connection> {
        if !self.exists()? {
            std::fs::create_dir_all(&self.root).map_err(|_| Error::Storage)?;
            let staged = tempfile::NamedTempFile::new_in(&self.root).map_err(|_| Error::Storage)?;
            {
                let mut db = open(staged.path(), true)?;
                let tx = db.transaction()?;
                tx.pragma_update(None, "application_id", APPLICATION)?;
                tx.execute_batch(include_str!("schema.sql"))?;
                tx.pragma_update(None, "user_version", SCHEMA)?;
                tx.commit()?;
            }
            if let Err(e) = staged.persist_noclobber(self.path())
                && e.error.kind() != std::io::ErrorKind::AlreadyExists
            {
                return Err(Error::Storage);
            }
        }
        open(&self.path(), true)
    }

    /// Explicit owner opt-in. Legacy classification and activation share a transaction.
    pub fn enable(&self) -> Result<()> {
        self.enable_with_legacy_access(true)
    }

    /// Enable with the host's read decision for the legacy source. A denial
    /// blocks first classification of an existing source. It cannot suppress
    /// classification or prevent reactivation after a successful cutover.
    pub fn enable_with_legacy_access(&self, allow_read: bool) -> Result<()> {
        protect(|| {
            let mut db = self.open_or_initialize()?;
            let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
            check(&tx)?;
            let classified: bool = tx.query_row(
                "SELECT classified FROM consent WHERE singleton=1",
                [],
                |r| r.get(0),
            )?;
            let snapshot = if classified {
                None
            } else {
                legacy::Snapshot::acquire(&self.legacy_path(), allow_read)?
            };
            if let Some(source) = &snapshot {
                source.reconcile(&tx)?;
            }
            if tx.execute(
                "UPDATE consent SET classified=1,epoch=coalesce(epoch,?1) WHERE singleton=1",
                [Uuid::new_v4().to_string()],
            )? != 1
            {
                return Err(Error::Schema);
            }
            if let Some(source) = &snapshot {
                source.verify()?;
            }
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
            if db.execute("UPDATE consent SET epoch=NULL WHERE singleton=1", [])? != 1 {
                return Err(Error::Schema);
            }
            Ok(())
        })
    }

    /// Checkpoint an existing live notebook without creating a database.
    pub fn checkpoint(&self) -> Result<()> {
        protect(|| {
            if !self.exists()? {
                return Ok(());
            }
            let db = open(&self.path(), true)?;
            check(&db)?;
            let busy: i64 =
                db.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| row.get(0))?;
            if busy != 0 {
                return Err(Error::Storage);
            }
            Ok(())
        })
    }

    /// Reclaim unused space in an existing notebook only.
    pub fn vacuum(&self) -> Result<()> {
        protect(|| {
            if !self.exists()? {
                return Ok(());
            }
            let db = open(&self.path(), true)?;
            check(&db)?;
            db.execute_batch("VACUUM")?;
            Ok(())
        })
    }

    /// Retire a durable session before deleting its transcript. Safe to retry.
    pub fn retire_session(&self) -> Result<()> {
        protect(|| {
            let book = self.book(Scope::Session)?;
            let mut db = self.open_or_initialize()?;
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
        let action = storage_contracts::validated(action, None)?;
        let value = self.apply(&action, None)?;
        serde_json::to_value(value).map_err(|_| Error::Storage)
    }

    fn apply(
        &self,
        action: &Action,
        model: Option<(&str, &NotebookRequest<'_>)>,
    ) -> Result<NotebookResult> {
        protect(|| {
            let book = self.book(action.scope())?;
            if !self.exists()? {
                return Err(Error::Disabled);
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
                && let Some((_, request)) = model
            {
                let request = request.request_id();
                if tx.execute(
                    "INSERT OR IGNORE INTO requests(book,request) VALUES(?1,?2)",
                    params![book, request],
                )? == 0
                {
                    return Err(Error::Conflict);
                }
                // An over-quota insert rolls back with the transaction. A
                // duplicate above must still report Conflict at capacity.
                if tx.query_row(
                    "SELECT count(*) FROM requests WHERE book=?1",
                    [&book],
                    |row| row.get::<_, i64>(0),
                )? > MAX_RECEIPTS as i64
                {
                    return Err(Error::Quota);
                }
            }
            let value = pages::apply(&tx, &book, action, model.is_some())?;
            // Losing the caller while waiting for a SQLite writer must not leave
            // a detached write or consume a replay receipt.
            if model.is_some_and(|(_, request)| request.cancelled()) {
                return Err(Error::Cancelled);
            }
            tx.commit()?;
            Ok(value)
        })
    }
}

impl NotebookStore for Notebook {
    fn bind(
        &self,
        session: Option<SessionId>,
    ) -> Result<Option<std::sync::Arc<dyn NotebookPersistence>>> {
        protect(|| {
            if self.session.is_some() && self.session != session {
                return Err(Error::Session);
            }
            if !self.exists()? {
                return Ok(None);
            }
            let mut notebook = self.resolved()?;
            notebook.session = session;
            let db = open(&notebook.path(), false)?;
            Ok(epoch(&db)?.map(|epoch| {
                std::sync::Arc::new(SqliteAccess { notebook, epoch })
                    as std::sync::Arc<dyn NotebookPersistence>
            }))
        })
    }

    fn retire_session(&self, id: SessionId) -> Result<()> {
        if self.session.is_some_and(|selected| selected != id) {
            return Err(Error::Session);
        }
        Self::new(&self.root, Some(id)).retire_session()
    }
}

impl NotebookPersistence for SqliteAccess {
    fn apply(&self, request: &NotebookRequest<'_>) -> Result<NotebookResult> {
        self.notebook
            .apply(request.action(), Some((&self.epoch, request)))
    }
}
