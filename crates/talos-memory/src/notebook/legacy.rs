//! Isolated read-only legacy snapshot and owner-only disposition ledger.
//! The legacy formats never recorded both author and intended scope.
use super::sqlite::*;
use super::*;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

/// Reconciled dispositions. The original data remains under the owner's control.
#[derive(Default, Debug, Serialize, JsonSchema)]
pub struct Migration {
    /// Rows in the original snapshot.
    pub total: i64,
    /// Waiting for an explicit owner decision.
    pub pending: i64,
    /// Rows linked to a live page.
    pub imported: i64,
    /// Prohibited or unsupported content.
    pub excluded: i64,
    /// Explicitly dismissed, erased or replaced.
    pub forgotten: i64,
}

pub(super) fn counts(db: &Connection) -> Result<Migration> {
    let report = db.query_row(
        "SELECT count(*),count(*) FILTER(WHERE state='pending'),
        count(*) FILTER(WHERE state='imported'),count(*) FILTER(WHERE state='excluded'),
        count(*) FILTER(WHERE state='forgotten') FROM legacy",
        [],
        |r| {
            Ok(Migration {
                total: r.get(0)?,
                pending: r.get(1)?,
                imported: r.get(2)?,
                excluded: r.get(3)?,
                forgotten: r.get(4)?,
            })
        },
    )?;
    if report.total != report.pending + report.imported + report.excluded + report.forgotten {
        return Err(Error::Schema);
    }
    Ok(report)
}

fn validate(db: &Connection) -> Result<i64> {
    let version = db
        .query_row(
            "SELECT CASE WHEN count(*)=1 THEN min(version) ELSE 0 END FROM schema_version",
            [],
            |row| row.get::<_, i64>(0),
        )
        .map_err(|_| Error::Schema)?;
    if !(1..=3).contains(&version) {
        return Err(Error::Schema);
    }
    for (min, table, columns) in [
        (1, "schema_version", "version"),
        (
            1,
            "memory_items",
            "id,kind,key,content,content_hash,confidence,created_at,last_reinforced,last_accessed,contradiction_ref",
        ),
        (
            1,
            "evidence_links",
            "id,memory_id,source_type,source_ref,created_at",
        ),
        (1, "memory_fts", "memory_id,content"),
        (2, "entities", "id,name,kind,created_at"),
        (2, "memory_entities", "memory_id,entity_id"),
        (
            3,
            "memory_graph_nodes",
            "id,kind,label,impression_strength,weight,created_at,last_accessed_at,access_count",
        ),
        (
            3,
            "memory_graph_edges",
            "source_id,target_id,relation_type,weight,created_at,last_reinforced_at",
        ),
    ] {
        let kind: Option<String> = db
            .query_row(
                "SELECT type FROM sqlite_schema WHERE name=?1",
                [table],
                |r| r.get(0),
            )
            .optional()?;
        if version < min {
            if kind.is_some() {
                return Err(Error::Schema);
            }
            continue;
        }
        let names: Option<String> = db.query_row(
            "SELECT group_concat(name,',') FROM pragma_table_info(?1)",
            [table],
            |r| r.get(0),
        )?;
        if kind.as_deref() != Some("table") || names.as_deref() != Some(columns) {
            return Err(Error::Schema);
        }
    }
    let orphan = db
        .prepare(
            "SELECT 1 FROM evidence_links e LEFT JOIN memory_items m
         ON e.memory_id=m.id WHERE m.id IS NULL",
        )?
        .exists([])?;
    if orphan
        || db.query_row("PRAGMA quick_check(1)", [], |row| row.get::<_, String>(0))? != "ok"
        || db.prepare("PRAGMA foreign_key_check")?.exists([])?
    {
        return Err(Error::Schema);
    }
    Ok(version)
}

/// A read-only handle alone cannot exclude concurrent WAL writers. Reserve
/// the writer slot without issuing DML, disable last-close checkpointing,
/// and keep it through the destination commit. All reads use a separate
/// SQLITE_OPEN_READ_ONLY connection. Never open the old store or copy WAL.
pub(super) struct Snapshot {
    reader: Connection,
    version: i64,
    reservation: Connection,
}

impl Snapshot {
    pub(super) fn acquire(path: &Path, allow_read: bool) -> Result<Option<Self>> {
        let present = match std::fs::symlink_metadata(path) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => false,
            Err(_) => return Err(Error::Storage),
            Ok(_) if !allow_read => return Err(Error::LegacyDenied),
            Ok(meta) if meta.len() == 0 => return Err(Error::Schema),
            Ok(_) => true,
        };
        // SQLite can recover a hot rollback journal on the first read by a
        // writable connection. Never let inspection do that recovery, even
        // when the source is empty or absent after an interrupted creation.
        let require_absent = |sidecar| match std::fs::symlink_metadata(path.with_file_name(sidecar))
        {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            _ => Err(Error::Storage),
        };
        require_absent("memory.db-journal")?;
        if !present {
            require_absent("memory.db-wal")?;
            require_absent("memory.db-shm")?;
            return Ok(None);
        }
        // A deferred BEGIN alone acquires no lock. Pin a read-only snapshot
        // before opening the writer slot, so a rollback-mode writer cannot
        // spill data between the journal check and the reservation. WAL
        // writers can still commit, so take a fresh reader under the guard.
        let pin = open(path, false)?;
        pin.execute_batch("BEGIN; PRAGMA query_only=ON;")?;
        pin.query_row("PRAGMA schema_version", [], |row| row.get::<_, i64>(0))?;
        verify_binding(&pin)?;
        let guard = open(path, true)?;
        verify_binding(&guard)?;
        guard.execute_batch("BEGIN IMMEDIATE; PRAGMA query_only=ON;")?;
        verify_binding(&pin)?;
        Self::from_reservation(path, guard).map(Some)
    }

    pub(super) fn from_reservation(path: &Path, reservation: Connection) -> Result<Self> {
        let reader = open(path, false)?;
        reader.execute_batch("BEGIN; PRAGMA query_only=ON;")?;
        let mut snapshot = Self {
            reader,
            reservation,
            version: 0,
        };
        snapshot.verify()?;
        snapshot.version = validate(&snapshot.reader)?;
        Ok(snapshot)
    }

    // The Unix VFS compares each open file's device and inode with the
    // pathname. The bundled Windows VFS opens without FILE_SHARE_DELETE.
    pub(super) fn verify(&self) -> Result<()> {
        for db in [&self.reservation, &self.reader] {
            verify_binding(db)?;
            if db.is_autocommit() {
                return Err(Error::Storage);
            }
        }
        Ok(())
    }

    fn handle(&self, profile: &str, id: &str) -> String {
        digest(&["memory.db", &self.version.to_string(), profile, id])
    }

    pub(super) fn reconcile(&self, db: &Connection) -> Result<()> {
        let profile: String =
            db.query_row("SELECT profile FROM consent WHERE singleton=1", [], |r| {
                r.get(0)
            })?;
        let mut scan = self.reader.prepare(
            "SELECT id,kind,key,content,content_hash,created_at,last_reinforced,
            contradiction_ref IS NOT NULL FROM memory_items ORDER BY id",
        )?;
        let mut rows = scan.query([])?;
        let mut total = 0i64;
        while let Some(row) = rows.next()? {
            total += 1;
            let id: String = row.get(0)?;
            let kind: String = row.get(1)?;
            let title: String = row.get(2)?;
            let body: String = row.get(3)?;
            let checksum: String = row.get(4)?;
            let created: String = row.get(5)?;
            let updated: String = row.get(6)?;
            let conflict: bool = row.get(7)?;
            if id.is_empty()
                || id.len() > 512
                || !matches!(kind.as_str(), "semantic" | "procedural")
                || checksum != hex::encode(Sha256::digest(format!("{title}|{body}")))
                || !storage_contracts::valid_timestamp(&created)
                || !storage_contracts::valid_timestamp(&updated)
            {
                return Err(Error::Schema);
            }
            let state = if !safe(&id)
                || body.len() > MAX_BODY
                || title.len() > MAX_TITLE
                || !safe(&body)
                || !safe(&title)
                || title.contains(['\n', '\r'])
            {
                "excluded"
            } else {
                "pending"
            };
            let key = self.handle(&profile, &id);
            let fingerprint = (state == "pending").then(|| {
                digest(&[
                    &id,
                    &kind,
                    &title,
                    &body,
                    &created,
                    &updated,
                    if conflict { "conflict" } else { "single" },
                ])
            });
            db.execute(
                "INSERT INTO legacy(origin,fingerprint,state) VALUES(?1,?2,?3)",
                params![key, fingerprint, state],
            )?;
        }
        if counts(db)?.total != total {
            return Err(Error::Schema);
        }
        Ok(())
    }
}

fn verify_binding(_db: &Connection) -> Result<()> {
    #[cfg(unix)]
    {
        let mut moved = -1;
        _db.file_control(
            rusqlite::DEFAULT_NAME,
            rusqlite::FileControl::HasMoved(&mut moved),
        )?;
        if moved != 0 {
            return Err(Error::Conflict);
        }
    }
    Ok(())
}

impl Notebook {
    /// List bounded owner-only review handles. No content or IDs are copied into the ledger.
    pub fn pending(&self, after: Option<&str>) -> Result<Value> {
        protect(|| {
            let db = open(&self.path(), false)?;
            check(&db)?;
            let mut stmt = db.prepare(
                "SELECT origin FROM legacy WHERE state='pending' AND origin>?1
                 ORDER BY origin LIMIT 10",
            )?;
            let handles = stmt
                .query_map([after.unwrap_or_default()], |r| r.get::<_, String>(0))?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            Ok(json!(handles))
        })
    }

    /// Inspect or export one eligible pending entry. Never expose this interface to the model.
    pub fn inspect_legacy(&self, handle: &str) -> Result<Value> {
        protect(|| {
            let db = open(&self.path(), false)?;
            check(&db)?;
            let source = Snapshot::acquire(&self.legacy_path(), true)?.ok_or(Error::Missing)?;
            let entry = legacy_entry(&db, &source, handle)?;
            source.verify()?;
            Ok(
                json!({"id":entry.id,"title":entry.title,"content":entry.body,"created_at":entry.created,
                "updated_at":entry.updated,"conflict":entry.conflict}),
            )
        })
    }

    /// Decline a quarantined row permanently. Leaves its original offline copy intact.
    pub fn dismiss_legacy(&self, handle: &str) -> Result<()> {
        protect(|| {
            let db = open(&self.path(), true)?;
            check(&db)?;
            let changed = db.execute(
                "UPDATE legacy SET state='forgotten',fingerprint=NULL
                 WHERE origin=?1 AND state='pending'",
                [handle],
            )?;
            if changed != 1 {
                return Err(Error::Missing);
            }
            Ok(())
        })
    }

    /// Explicitly re-author a reviewed row, with the exact original body supplied by the user.
    /// The heading is derived from user text, never from an unverified generated key.
    pub fn adopt_legacy(&self, handle: &str, scope: Scope, confirmed: &str) -> Result<Value> {
        protect(|| {
            let book = self.book(scope)?;
            let mut db = open(&self.path(), true)?;
            let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
            if epoch(&tx)?.is_none() {
                return Err(Error::Disabled);
            }
            if tx
                .prepare("SELECT 1 FROM retired WHERE book=?1")?
                .exists([&book])?
            {
                return Err(Error::Session);
            }
            let source = Snapshot::acquire(&self.legacy_path(), true)?.ok_or(Error::Missing)?;
            let row = legacy_entry(&tx, &source, handle)?;
            if row.body != confirmed {
                return Err(Error::Source);
            }
            let action = Action::Write {
                scope,
                id: None,
                expected_revision: None,
                title: None,
                content: row.body,
            };
            let action = storage_contracts::validated(&action, None)?;
            let result = serde_json::to_value(pages::apply(&tx, &book, &action, false)?)
                .map_err(|_| Error::Storage)?;
            let page = result["id"].as_str().ok_or(Error::Storage)?;
            tx.execute(
                "UPDATE pages SET source='owner-confirmed',created=?1,updated=?2 WHERE id=?3",
                params![row.created, row.updated, page],
            )?;
            tx.execute(
                "UPDATE legacy SET state='imported',page=?1 WHERE origin=?2",
                params![page, handle],
            )?;
            source.verify()?;
            tx.commit()?;
            Ok(result)
        })
    }
}

struct Entry {
    id: String,
    title: String,
    body: String,
    created: String,
    updated: String,
    conflict: bool,
}
fn legacy_entry(db: &Connection, source: &Snapshot, handle: &str) -> Result<Entry> {
    let profile: String =
        db.query_row("SELECT profile FROM consent WHERE singleton=1", [], |r| {
            r.get(0)
        })?;
    let expected: String = db
        .query_row(
            "SELECT fingerprint FROM legacy WHERE origin=?1 AND state='pending'",
            [handle],
            |r| r.get(0),
        )
        .optional()?
        .ok_or(Error::Missing)?;
    let mut stmt = source.reader.prepare(
        "SELECT id,kind,key,content,created_at,last_reinforced,
         contradiction_ref IS NOT NULL,content_hash FROM memory_items",
    )?;
    let mut rows = stmt.query([])?;
    while let Some(r) = rows.next()? {
        let id: String = r.get(0)?;
        if source.handle(&profile, &id) != handle {
            continue;
        }
        let kind: String = r.get(1)?;
        let entry = Entry {
            id,
            title: r.get(2)?,
            body: r.get(3)?,
            created: r.get(4)?,
            updated: r.get(5)?,
            conflict: r.get(6)?,
        };
        let checksum: String = r.get(7)?;
        if checksum != hex::encode(Sha256::digest(format!("{}|{}", entry.title, entry.body)))
            || expected
                != digest(&[
                    &entry.id,
                    &kind,
                    &entry.title,
                    &entry.body,
                    &entry.created,
                    &entry.updated,
                    if entry.conflict { "conflict" } else { "single" },
                ])
            || !safe(&entry.body)
            || !safe(&entry.title)
            || !safe(&entry.id)
        {
            return Err(Error::Conflict);
        }
        return Ok(entry);
    }
    Err(Error::Missing)
}
