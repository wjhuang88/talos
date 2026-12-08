//! Host-maintained recovery projection cache inside the existing Session index.

use super::{IndexError, IndexStoreError, SessionIndex};
use crate::{SessionEntry, history_projection::recovery_index_text};
use rusqlite::params;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::time::{Duration, Instant};

/// Failure to read one recovery candidate within a shared page allowance.
#[derive(Debug, thiserror::Error)]
pub enum RecoveryReadError {
    /// Retry this candidate on a fresh page; no candidate may be skipped.
    #[error("recovery page source allowance exhausted")]
    PageBudgetExhausted,
    /// Invalid, stale, cancelled or unavailable source/index evidence.
    #[error(transparent)]
    Index(#[from] IndexError),
}

/// Cooperative cancellation and deadline for one recovery database operation.
#[derive(Clone)]
pub struct RecoveryWorkBudget {
    cancelled: Arc<AtomicBool>,
    deadline_interrupted: Arc<AtomicBool>,
    external_stop: Option<Arc<dyn Fn() -> bool + Send + Sync>>,
    deadline: Instant,
}

impl RecoveryWorkBudget {
    /// Create a work budget capped at ten seconds, even if the caller asks longer.
    pub fn new(timeout: Duration) -> Self {
        Self {
            cancelled: Arc::new(AtomicBool::new(false)),
            deadline_interrupted: Arc::new(AtomicBool::new(false)),
            external_stop: None,
            deadline: Instant::now() + timeout.min(Duration::from_secs(10)),
        }
    }
    /// Observe a host cancellation signal in SQLite progress and source reads.
    /// The callback must be nonblocking; a panic is treated as cancellation.
    pub fn with_cancellation_check(
        timeout: Duration,
        stopped: impl Fn() -> bool + Send + Sync + 'static,
    ) -> Self {
        let mut budget = Self::new(timeout);
        budget.external_stop = Some(Arc::new(stopped));
        budget
    }
    /// Bound SQLite work by the caller's absolute deadline and the ten-second maximum.
    pub fn until_with_cancellation_check(
        deadline: Instant,
        stopped: impl Fn() -> bool + Send + Sync + 'static,
    ) -> Self {
        let mut budget = Self::with_cancellation_check(Duration::from_secs(10), stopped);
        budget.deadline = budget.deadline.min(deadline);
        budget
    }
    /// Stop all clones of this operation's budget.
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::Release);
    }
    /// Whether a budget check actually stopped this operation at its deadline.
    /// This records an observed stop, not elapsed wall time. Only use to retry
    /// failed transactional maintenance; it never establishes source validity.
    pub fn deadline_interrupted(&self) -> bool {
        self.deadline_interrupted.load(Ordering::Acquire)
    }
    fn stopped(&self) -> bool {
        if self.cancelled.load(Ordering::Acquire)
            || self.external_stop.as_ref().is_some_and(|check| {
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| check())).unwrap_or(true)
            })
        {
            return true;
        }
        if Instant::now() >= self.deadline {
            self.deadline_interrupted.store(true, Ordering::Release);
            return true;
        }
        false
    }
    pub(crate) fn check(&self) -> Result<(), IndexError> {
        if self.stopped() {
            Err(IndexError::Store(IndexStoreError::Database(
                "recovery work stopped".into(),
            )))
        } else {
            Ok(())
        }
    }
}

pub(crate) struct ProgressGuard<'a>(&'a mut rusqlite::Connection, Duration);
impl std::ops::Deref for ProgressGuard<'_> {
    type Target = rusqlite::Connection;

    fn deref(&self) -> &Self::Target {
        self.0
    }
}

impl Drop for ProgressGuard<'_> {
    fn drop(&mut self) {
        let _ = self.0.progress_handler(0, None::<fn() -> bool>);
        let _ = self.0.busy_timeout(self.1);
    }
}

pub(crate) fn install_budget<'a>(
    conn: &'a mut rusqlite::Connection,
    budget: &RecoveryWorkBudget,
) -> Result<ProgressGuard<'a>, IndexError> {
    budget.check()?;
    // Do not wait behind database locks while holding a cancellation-insensitive
    // SQLite busy handler. The host can retry a database-busy error.
    let prior_busy_ms: u32 = conn.query_row("PRAGMA busy_timeout", [], |r| r.get(0))?;
    conn.busy_timeout(Duration::ZERO)?;
    let guard = ProgressGuard(conn, Duration::from_millis(u64::from(prior_busy_ms)));
    let observed = budget.clone();
    guard
        .0
        .progress_handler(1000, Some(move || observed.stopped()))?;
    Ok(guard)
}

fn native_boundary<T>(operation: impl FnOnce() -> Result<T, IndexError>) -> Result<T, IndexError> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(operation)).unwrap_or_else(|_| {
        Err(IndexError::Store(IndexStoreError::Database(
            "recovery database operation panicked".into(),
        )))
    })
}

/// One source verified by the host against the authorized branch snapshot.
/// The index is a cache, not a source of branch authority.
pub struct RecoveryIndexSource<'a> {
    /// Original persisted entry, never an index-generated transcript copy.
    pub entry: &'a SessionEntry,
    /// Matching committed terminal marker for tool provenance, when needed.
    pub terminal: Option<&'a SessionEntry>,
    /// Stable source order in this snapshot.
    pub ordinal: u64,
    /// Exact original-record span, when supplied by the bounded source reader.
    /// Missing locations cannot support bounded source disclosure.
    pub record_range: Option<std::ops::Range<u64>>,
}

/// Untrusted cache candidate requiring authoritative source and scope revalidation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecoveryCandidate {
    /// Original entry identity; never an authorization capability by itself.
    pub entry_id: String,
    /// Snapshot order used for bounded keyset pagination.
    pub ordinal: u64,
    /// Exact original-record span, when supplied by the bounded source reader.
    /// Missing locations cannot support bounded source disclosure.
    pub record_range: Option<std::ops::Range<u64>>,
}

/// Persisted scan position for one immutable, host-authorized source snapshot.
/// This is cache progress, not proof of source or branch authority.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecoveryBuildCursor {
    source_end: u64,
    next_offset: u64,
    next_ordinal: u64,
}

impl RecoveryBuildCursor {
    /// Captured byte cutoff; later appends are outside this build.
    pub fn source_end(&self) -> u64 {
        self.source_end
    }
    /// Byte position from which host maintenance resumes.
    pub fn next_offset(&self) -> u64 {
        self.next_offset
    }
    /// Ordinal of the next scanned entry, including ineligible entries.
    pub fn next_ordinal(&self) -> u64 {
        self.next_ordinal
    }
    /// Whether all bytes through the captured cutoff have been scanned.
    pub fn complete(&self) -> bool {
        self.next_offset == self.source_end
    }
}

/// One bounded host-authorized scan page with its next source position.
pub struct RecoveryBuildPage<'a> {
    /// Byte offset after the complete records parsed in this page.
    pub next_offset: u64,
    /// Number of scanned records, including records ineligible for recovery.
    pub scanned_entries: u64,
    /// Eligible sources and their original scan ordinals.
    pub sources: &'a [RecoveryIndexSource<'a>],
}

struct RecoveryPageAdvance<'a> {
    prior: &'a RecoveryBuildCursor,
    next_offset: u64,
    scanned_entries: u64,
}

/// Untrusted host continuation metadata, bound to an exact committed build cursor.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecoveryContinuation {
    /// Existing host scope; not model-provided authority.
    pub scope: String,
    /// Byte offset matching the committed cache cursor.
    pub offset: u64,
    /// Source ordinal matching the committed cache cursor.
    pub ordinal: u64,
    /// Last scanned source entry, for linear parent validation.
    pub parent: Option<String>,
    /// Previously sealed source prefix, requiring full revalidation on reopen.
    pub prefix: crate::RecoveryPrefixExpectation,
}

impl SessionIndex {
    /// Save bounded continuation metadata only for the exact current owner/cursor.
    /// A crash between page commit and this write causes resume refusal, not drift.
    pub fn save_recovery_continuation(
        &mut self,
        owner: &str,
        value: &RecoveryContinuation,
        budget: &RecoveryWorkBudget,
    ) -> Result<(), IndexError> {
        native_boundary(|| {
            let encoded = serde_json::to_string(value).map_err(|_| invalid_build())?;
            if encoded.len() > 4096
                || owner.len() > 128
                || value.offset > i64::MAX as u64
                || value.ordinal > i64::MAX as u64
                || value.prefix.cutoff() > i64::MAX as u64
            {
                return Err(invalid_build());
            }
            let conn = install_budget(&mut self.conn, budget)?;
            let tx = conn.unchecked_transaction()?;
            let valid: bool = tx.query_row("SELECT EXISTS(SELECT 1 FROM recovery_host_scopes h JOIN recovery_builds b ON b.scope=h.scope WHERE h.owner=?1 AND h.scope=?2 AND b.next_offset=?3 AND b.next_ordinal=?4 AND b.source_end=?5)", params![owner,value.scope,value.offset as i64,value.ordinal as i64,value.prefix.cutoff() as i64], |row| row.get(0))?;
            if !valid {
                return Err(invalid_build());
            }
            tx.execute("INSERT INTO recovery_continuations(scope,payload) VALUES(?1,?2) ON CONFLICT(scope) DO UPDATE SET payload=excluded.payload", params![value.scope,encoded])?;
            budget.check()?;
            tx.commit()?;
            Ok(())
        })
    }

    /// Load only metadata whose owner and persisted cursor still match exactly.
    /// The caller must verify the prefix and configured source before reuse.
    pub fn recovery_continuation(
        &mut self,
        owner: &str,
        budget: &RecoveryWorkBudget,
    ) -> Result<Option<RecoveryContinuation>, IndexError> {
        native_boundary(|| {
            let conn = install_budget(&mut self.conn, budget)?;
            let row: Option<(String,String,i64,i64,i64)> = conn.query_row("SELECT c.scope,c.payload,b.next_offset,b.next_ordinal,b.source_end FROM recovery_continuations c JOIN recovery_host_scopes h ON h.scope=c.scope JOIN recovery_builds b ON b.scope=c.scope WHERE h.owner=?1 AND length(c.payload)<=4096", [owner], |row| Ok((row.get(0)?,row.get(1)?,row.get(2)?,row.get(3)?,row.get(4)?))).optional()?;
            row.map(|(scope, payload, offset, ordinal, end)| {
                let value: RecoveryContinuation =
                    serde_json::from_str(&payload).map_err(|_| invalid_build())?;
                if end < 0
                    || value.prefix.cutoff() != end as u64
                    || value.scope != scope
                    || offset < 0
                    || ordinal < 0
                    || value.offset != offset as u64
                    || value.ordinal != ordinal as u64
                    || value.parent.as_ref().is_some_and(|p| p.len() > 1024)
                {
                    return Err(invalid_build());
                }
                Ok(value)
            })
            .transpose()
        })
    }

    /// Retire restart metadata after completion or failed source validation.
    pub fn clear_recovery_continuation(
        &mut self,
        scope: &str,
        budget: &RecoveryWorkBudget,
    ) -> Result<(), IndexError> {
        native_boundary(|| {
            let conn = install_budget(&mut self.conn, budget)?;
            conn.execute("DELETE FROM recovery_continuations WHERE scope=?1", [scope])?;
            Ok(())
        })
    }

    /// Replace a host owner's previous transient recovery scope atomically.
    /// This bounds retained per-owner cache copies; concurrent older readers
    /// fail closed as their candidate mappings disappear. Host maintenance only.
    pub fn replace_recovery_owner_scope(
        &mut self,
        owner: &str,
        scope: &str,
        budget: &RecoveryWorkBudget,
    ) -> Result<(), IndexError> {
        native_boundary(|| {
            if owner.is_empty() || owner.len() > 128 || scope.is_empty() || scope.len() > 128 {
                return Err(invalid_build());
            }
            let conn = install_budget(&mut self.conn, budget)?;
            let tx = conn.unchecked_transaction()?;
            let old: Option<String> = tx
                .query_row(
                    "SELECT scope FROM recovery_host_scopes WHERE owner=?1",
                    [owner],
                    |row| row.get(0),
                )
                .optional()?;
            if let Some(old) = old {
                tx.execute("DELETE FROM recovery_projection_fts WHERE rowid IN (SELECT id FROM recovery_sources WHERE scope=?1)",[&old])?;
                tx.execute("DELETE FROM recovery_locations WHERE source_id IN (SELECT id FROM recovery_sources WHERE scope=?1)",[&old])?;
                for table in [
                    "recovery_continuations",
                    "recovery_sources",
                    "recovery_terminals",
                    "recovery_pending",
                    "recovery_builds",
                ] {
                    tx.execute(&format!("DELETE FROM {table} WHERE scope=?1"), [&old])?;
                }
            }
            tx.execute("INSERT INTO recovery_host_scopes(owner,scope) VALUES(?1,?2) ON CONFLICT(owner) DO UPDATE SET scope=excluded.scope",params![owner,scope])?;
            budget.check()?;
            tx.commit()?;
            Ok(())
        })
    }

    /// Check that a completed transient scope still belongs to its host owner.
    /// Unlike an empty candidate list, absence is not a completed empty index.
    pub fn recovery_owner_scope_ready(
        &mut self,
        owner: &str,
        scope: &str,
        budget: &RecoveryWorkBudget,
    ) -> Result<bool, IndexError> {
        native_boundary(|| {
            if owner.is_empty() || owner.len() > 128 || scope.is_empty() || scope.len() > 128 {
                return Err(invalid_build());
            }
            let conn = install_budget(&mut self.conn, budget)?;
            let ready=conn.query_row("SELECT EXISTS(SELECT 1 FROM recovery_host_scopes h JOIN recovery_builds b ON b.scope=h.scope WHERE h.owner=?1 AND h.scope=?2 AND b.next_offset=b.source_end AND NOT EXISTS(SELECT 1 FROM recovery_pending p WHERE p.scope=h.scope))",params![owner,scope],|row|row.get(0))?;
            budget.check()?;
            Ok(ready)
        })
    }

    /// Begin host maintenance for a fresh opaque snapshot scope. Existing state
    /// is never replaced: resume it or issue a new scope after revalidation.
    pub fn begin_recovery_build(
        &mut self,
        scope: &str,
        source_end: u64,
        budget: &RecoveryWorkBudget,
    ) -> Result<RecoveryBuildCursor, IndexError> {
        native_boundary(|| {
            if scope.is_empty() || scope.len() > 128 || source_end > i64::MAX as u64 {
                return Err(invalid_build());
            }
            let conn = install_budget(&mut self.conn, budget)?;
            let tx = conn.unchecked_transaction()?;
            let existing: i64 = tx.query_row(
                "SELECT (SELECT count(*) FROM recovery_sources WHERE scope=?1) + (SELECT count(*) FROM recovery_terminals WHERE scope=?1)",
                [scope],
                |r| r.get(0),
            )?;
            if existing != 0 {
                return Err(invalid_build());
            }
            tx.execute("INSERT INTO recovery_builds(scope,source_end,next_offset,next_ordinal) VALUES(?1,?2,0,0)", params![scope, source_end as i64])?;
            budget.check()?;
            tx.commit()?;
            Ok(RecoveryBuildCursor {
                source_end,
                next_offset: 0,
                next_ordinal: 0,
            })
        })
    }

    /// Read persisted maintenance progress without initializing or repairing it.
    /// A complete cursor still requires current source/branch revalidation.
    pub fn recovery_build_cursor(
        &mut self,
        scope: &str,
        budget: &RecoveryWorkBudget,
    ) -> Result<Option<RecoveryBuildCursor>, IndexError> {
        native_boundary(|| {
            if scope.is_empty() || scope.len() > 128 {
                return Err(invalid_build());
            }
            let conn = install_budget(&mut self.conn, budget)?;
            let row: Option<(i64, i64, i64)> = conn.query_row(
                "SELECT source_end,next_offset,next_ordinal FROM recovery_builds WHERE scope=?1",
                [scope], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?)),
            ).optional()?;
            budget.check()?;
            row.map(|(end, offset, ordinal)| {
                if end < 0 || offset < 0 || offset > end || ordinal < 0 {
                    return Err(invalid_build());
                }
                Ok(RecoveryBuildCursor {
                    source_end: end as u64,
                    next_offset: offset as u64,
                    next_ordinal: ordinal as u64,
                })
            })
            .transpose()
        })
    }

    /// Atomically cache an authorized page and advance its resumable scan cursor.
    /// `scanned_entries` includes entries omitted from eligible projections.
    /// Source parsing, immutable-prefix verification and branch membership are
    /// host responsibilities. A stale/concurrent cursor rolls back the whole page.
    pub fn advance_recovery_build(
        &mut self,
        scope: &str,
        prior: &RecoveryBuildCursor,
        page: RecoveryBuildPage<'_>,
        budget: &RecoveryWorkBudget,
    ) -> Result<(), IndexError> {
        native_boundary(|| {
            self.cache_page_inner(
                scope,
                page.sources,
                budget,
                Some(RecoveryPageAdvance {
                    prior,
                    next_offset: page.next_offset,
                    scanned_entries: page.scanned_entries,
                }),
            )
        })
    }

    /// Run one bounded host maintenance step for an already initialized scope.
    /// First scan all source pages, then resolve persisted tool/receipt pairs.
    /// Reopening the index resumes from committed progress; true means both
    /// phases completed, not that branch/prefix or disclosure authority is valid.
    /// The host must authorize this source and scope before every call.
    pub fn maintain_recovery_source(
        &mut self,
        scope: &str,
        source: &crate::DurableRecoverySource,
        budget: &RecoveryWorkBudget,
    ) -> Result<bool, IndexError> {
        let cursor = self
            .recovery_build_cursor(scope, budget)?
            .ok_or_else(invalid_build)?;
        if cursor.source_end() != source.source_end() {
            return Err(invalid_build());
        }
        if cursor.complete() {
            return self.resolve_recovery_pending(scope, source, budget);
        }
        let page = source
            .read_page(cursor.next_offset(), budget.deadline, || budget.stopped())
            .map_err(|_| invalid_build())?;
        let sources: Vec<_> = page
            .entries
            .iter()
            .enumerate()
            .map(|(i, entry)| RecoveryIndexSource {
                entry,
                terminal: None,
                ordinal: cursor.next_ordinal() + i as u64,
                record_range: Some(page.record_ranges[i].clone()),
            })
            .collect();
        self.advance_recovery_build(
            scope,
            &cursor,
            RecoveryBuildPage {
                next_offset: page.next_offset,
                scanned_entries: page.entries.len() as u64,
                sources: &sources,
            },
            budget,
        )?;
        // The next step resolves pending receipts (if any) before reporting done.
        Ok(false)
    }

    /// Resolve one persisted cross-page tool candidate after the source scan.
    /// Returns true when no candidates remain. Work is host-only and bounded by
    /// two original records totaling at most 2 MiB. Source and branch authority
    /// must be established by the host; matching cutoffs alone are not authority.
    /// Failed reads, cancellation and transaction failure leave progress intact.
    pub fn resolve_recovery_pending(
        &mut self,
        scope: &str,
        source: &crate::DurableRecoverySource,
        budget: &RecoveryWorkBudget,
    ) -> Result<bool, IndexError> {
        native_boundary(|| {
            let cursor = self
                .recovery_build_cursor(scope, budget)?
                .ok_or_else(invalid_build)?;
            if !cursor.complete() || cursor.source_end() != source.source_end() {
                return Err(invalid_build());
            }
            let conn = install_budget(&mut self.conn, budget)?;
            let tx = conn.unchecked_transaction()?;
            let row: Option<(String,String,i64,i64,i64)> = tx.query_row(
                "SELECT entry_id,turn_id,ordinal,start,end FROM recovery_pending WHERE scope=?1 ORDER BY ordinal LIMIT 1",
                [scope], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?)),
            ).optional()?;
            let Some((id, turn, ordinal, start, end)) = row else {
                return Ok(true);
            };
            if id.len() > 1024
                || turn.len() > 1024
                || ordinal < 0
                || start < 0
                || end <= start
                || end as u64 > source.source_end()
            {
                return Err(invalid_build());
            }
            let marker: Option<(String,i64,i64)> = tx.query_row(
                "SELECT entry_id,start,end FROM recovery_terminals WHERE scope=?1 AND turn_id=?2",
                params![scope,turn], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?)),
            ).optional()?;
            let mut bytes = (end - start) as u64;
            if let Some((marker_id, a, b)) = &marker {
                if marker_id.len() > 1024 || *a < 0 || b <= a || *b as u64 > source.source_end() {
                    return Err(invalid_build());
                }
                bytes = bytes
                    .checked_add((b - a) as u64)
                    .ok_or_else(invalid_build)?;
            }
            if bytes > crate::history_page::HISTORY_PAGE_BYTES as u64 {
                return Err(invalid_build());
            }
            let entry = source
                .read_record(start as u64..end as u64, budget.deadline, || {
                    budget.stopped()
                })
                .map_err(|_| invalid_build())?;
            if entry.role != "system"
                || entry.id != id
                || entry.metadata.turn_id.as_deref() != Some(turn.as_str())
            {
                return Err(invalid_build());
            }
            let terminal = marker
                .map(|(id, a, b)| {
                    let entry = source
                        .read_record(a as u64..b as u64, budget.deadline, || budget.stopped())
                        .map_err(|_| invalid_build())?;
                    if entry.role != "system"
                        || entry.id != id
                        || entry.metadata.turn_id.as_deref() != Some(turn.as_str())
                    {
                        return Err(invalid_build());
                    }
                    Ok(entry)
                })
                .transpose()?;
            if let Some(text) =
                recovery_index_text(&entry, terminal.as_ref()).filter(|text| !text.is_empty())
            {
                tx.execute(
                    "INSERT INTO recovery_sources(scope,entry_id,ordinal) VALUES(?1,?2,?3)",
                    params![scope, id, ordinal],
                )?;
                let rowid = tx.last_insert_rowid();
                tx.execute(
                    "INSERT INTO recovery_locations(source_id,start,end) VALUES(?1,?2,?3)",
                    params![rowid, start, end],
                )?;
                tx.execute(
                    "INSERT INTO recovery_projection_fts(rowid,content) VALUES(?1,?2)",
                    params![rowid, text],
                )?;
            }
            tx.execute(
                "DELETE FROM recovery_pending WHERE scope=?1 AND entry_id=?2",
                params![scope, id],
            )?;
            let remaining: bool = tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM recovery_pending WHERE scope=?1)",
                [scope],
                |r| r.get(0),
            )?;
            budget.check()?;
            tx.commit()?;
            Ok(!remaining)
        })
    }

    /// Find at most twenty candidates in a host-selected snapshot scope.
    /// An empty query discovers entries in source order. Nonempty queries use FTS
    /// only over eligible projection text, without global rank/statistics.
    /// This never initializes/repairs storage or returns raw text. The caller
    /// must verify index completeness and reread authorized sources before use.
    pub fn recovery_candidates(
        &mut self,
        scope: &str,
        query: &str,
        after: Option<u64>,
        limit: usize,
        budget: &RecoveryWorkBudget,
    ) -> Result<Vec<RecoveryCandidate>, IndexError> {
        self.recovery_candidates_bounded(scope, query, after, limit, budget, 1024)
    }

    /// Search eligible projection text using a plain-text, tokenized FTS phrase.
    /// Accepts at most 1024 UTF-8 bytes before escaping; operators are text.
    /// Empty input retains bounded browsing. Source verification requirements,
    /// scope, pagination, result limits and deadlines match [`Self::recovery_candidates`].
    pub fn recovery_text_candidates(
        &mut self,
        scope: &str,
        query: &str,
        after: Option<u64>,
        limit: usize,
        budget: &RecoveryWorkBudget,
    ) -> Result<Vec<RecoveryCandidate>, IndexError> {
        if query.len() > 1024 {
            return Err(IndexError::Store(IndexStoreError::Database(
                "invalid recovery query bounds".into(),
            )));
        }
        let phrase = if query.is_empty() {
            String::new()
        } else {
            format!("\"{}\"", query.replace('"', "\"\""))
        };
        // At most every input byte is a quote that doubles, plus outer quotes.
        self.recovery_candidates_bounded(scope, &phrase, after, limit, budget, 2050)
    }

    fn recovery_candidates_bounded(
        &mut self,
        scope: &str,
        query: &str,
        after: Option<u64>,
        limit: usize,
        budget: &RecoveryWorkBudget,
        encoded_limit: usize,
    ) -> Result<Vec<RecoveryCandidate>, IndexError> {
        native_boundary(|| {
            if scope.is_empty()
                || scope.len() > 128
                || query.len() > encoded_limit
                || limit == 0
                || limit > 20
                || after.is_some_and(|n| n > i64::MAX as u64)
            {
                return Err(IndexError::Store(IndexStoreError::Database(
                    "invalid recovery query bounds".into(),
                )));
            }
            let local = RecoveryWorkBudget {
                cancelled: budget.cancelled.clone(),
                deadline_interrupted: budget.deadline_interrupted.clone(),
                external_stop: budget.external_stop.clone(),
                deadline: budget.deadline.min(Instant::now() + Duration::from_secs(2)),
            };
            let conn = install_budget(&mut self.conn, &local)?;
            let building: bool = conn.query_row(
                "SELECT EXISTS(SELECT 1 FROM recovery_builds WHERE scope=?1 AND next_offset<>source_end) OR EXISTS(SELECT 1 FROM recovery_pending WHERE scope=?1)",
                [scope], |r| r.get(0),
            )?;
            if building {
                return Err(IndexError::Store(IndexStoreError::Database(
                    "recovery index is building".into(),
                )));
            }
            let sql = if query.is_empty() {
                "SELECT s.entry_id,s.ordinal,l.start,l.end FROM recovery_sources s LEFT JOIN recovery_locations l ON l.source_id=s.id WHERE s.scope=?1 AND s.ordinal>?2 ORDER BY s.ordinal LIMIT ?3"
            } else {
                "SELECT s.entry_id,s.ordinal,l.start,l.end FROM recovery_sources s JOIN recovery_projection_fts f ON f.rowid=s.id LEFT JOIN recovery_locations l ON l.source_id=s.id WHERE s.scope=?1 AND s.ordinal>?2 AND recovery_projection_fts MATCH ?4 ORDER BY s.ordinal LIMIT ?3"
            };
            let mut statement = conn.prepare(sql)?;
            let cursor = after.map_or(-1, |n| n as i64);
            let mut rows = if query.is_empty() {
                statement.query(params![scope, cursor, limit as i64])?
            } else {
                statement.query(params![scope, cursor, limit as i64, query])?
            };
            let mut candidates = Vec::with_capacity(limit);
            while let Some(row) = rows.next()? {
                local.check()?;
                let id: String = row.get(0)?;
                let ordinal: i64 = row.get(1)?;
                if id.len() > 1024 || ordinal < 0 {
                    return Err(IndexError::Store(IndexStoreError::Database(
                        "invalid recovery cache row".into(),
                    )));
                }
                let start: Option<i64> = row.get(2)?;
                let end: Option<i64> = row.get(3)?;
                let record_range = match (start, end) {
                    (None, None) => None,
                    (Some(start), Some(end))
                        if start >= 0
                            && end > start
                            && end - start <= crate::history_page::HISTORY_PAGE_BYTES as i64 =>
                    {
                        Some(start as u64..end as u64)
                    }
                    _ => return Err(invalid_build()),
                };
                candidates.push(RecoveryCandidate {
                    entry_id: id,
                    ordinal: ordinal as u64,
                    record_range,
                });
            }
            local.check()?;
            Ok(candidates)
        })
    }

    /// Reread a scoped index candidate and its terminal receipt through a fully
    /// verified source. Returns bounded eligible text, never raw cache text.
    /// The caller must authorize scope/branch before calling and recheck the
    /// seal, generation and permission inside its final result-delivery fence.
    pub fn recovery_candidate_text(
        &mut self,
        scope: &str,
        candidate: &RecoveryCandidate,
        seal: &crate::RecoveryPrefixSeal,
        kind: crate::history_projection::RecoveryTextKind,
        budget: &RecoveryWorkBudget,
    ) -> Result<Option<crate::history_projection::RecoveryText>, IndexError> {
        self.recovery_candidate_text_with_source_budget(
            scope,
            candidate,
            seal,
            kind,
            budget,
            &mut (crate::history_page::HISTORY_PAGE_BYTES as u64),
        )
        .map_err(|error| match error {
            RecoveryReadError::Index(error) => error,
            RecoveryReadError::PageBudgetExhausted => invalid_build(),
        })
    }

    /// As candidate_text, sharing a source-byte allowance across one result page.
    /// Bytes are charged before each original read, including repeated terminals.
    pub fn recovery_candidate_text_with_source_budget(
        &mut self,
        scope: &str,
        candidate: &RecoveryCandidate,
        seal: &crate::RecoveryPrefixSeal,
        kind: crate::history_projection::RecoveryTextKind,
        budget: &RecoveryWorkBudget,
        remaining: &mut u64,
    ) -> Result<Option<crate::history_projection::RecoveryText>, RecoveryReadError> {
        let local = RecoveryWorkBudget {
            cancelled: budget.cancelled.clone(),
            deadline_interrupted: budget.deadline_interrupted.clone(),
            external_stop: budget.external_stop.clone(),
            deadline: budget.deadline.min(Instant::now() + Duration::from_secs(2)),
        };
        local.check()?;
        let indexed =
            self.recovery_candidates(scope, "", candidate.ordinal.checked_sub(1), 1, &local)?;
        if indexed.first() != Some(candidate) {
            return Err(invalid_build().into());
        }
        let range = candidate.record_range.clone().ok_or_else(invalid_build)?;
        let source_bytes = range
            .end
            .checked_sub(range.start)
            .ok_or_else(invalid_build)?;
        *remaining = remaining
            .checked_sub(source_bytes)
            .ok_or(RecoveryReadError::PageBudgetExhausted)?;
        let entry = seal
            .read_record(range, local.deadline, || local.stopped())
            .map_err(|_| invalid_build())?;
        if entry.id != candidate.entry_id {
            return Err(invalid_build().into());
        }
        let terminal = if entry.role == "system" {
            if let Some(turn) = &entry.metadata.turn_id {
                self.recovery_terminal_candidate(scope, turn, &local)?
            } else {
                None
            }
        } else {
            None
        };
        let terminal = terminal
            .map(
                |candidate| -> Result<crate::SessionEntry, RecoveryReadError> {
                    let range = candidate.record_range.ok_or_else(invalid_build)?;
                    let total = source_bytes
                        .checked_add(
                            range
                                .end
                                .checked_sub(range.start)
                                .ok_or_else(invalid_build)?,
                        )
                        .ok_or_else(invalid_build)?;
                    if total > crate::history_page::HISTORY_PAGE_BYTES as u64 {
                        return Err(invalid_build().into());
                    }
                    *remaining = remaining
                        .checked_sub(range.end - range.start)
                        .ok_or(RecoveryReadError::PageBudgetExhausted)?;
                    let entry = seal
                        .read_record(range, local.deadline, || local.stopped())
                        .map_err(|_| invalid_build())?;
                    if entry.id != candidate.entry_id || entry.role != "system" {
                        return Err(invalid_build().into());
                    }
                    Ok(entry)
                },
            )
            .transpose()?;
        let result =
            crate::history_projection::recovery_response_text(&entry, terminal.as_ref(), kind);
        seal.check_current().map_err(|_| invalid_build())?;
        local.check()?;
        Ok(result)
    }

    /// Locate an original terminal marker during host maintenance, including one
    /// encountered on a later scan page. This returns an untrusted locator only;
    /// reread and verify the original marker and branch scope before disclosure.
    pub fn recovery_terminal_candidate(
        &mut self,
        scope: &str,
        turn_id: &str,
        budget: &RecoveryWorkBudget,
    ) -> Result<Option<RecoveryCandidate>, IndexError> {
        native_boundary(|| {
            if scope.is_empty() || scope.len() > 128 || turn_id.is_empty() || turn_id.len() > 1024 {
                return Err(invalid_build());
            }
            let conn = install_budget(&mut self.conn, budget)?;
            let row: Option<(String, i64, i64, i64)> = conn.query_row(
                "SELECT entry_id,ordinal,start,end FROM recovery_terminals WHERE scope=?1 AND turn_id=?2",
                params![scope,turn_id], |row| Ok((row.get(0)?,row.get(1)?,row.get(2)?,row.get(3)?))).optional()?;
            budget.check()?;
            row.map(|(entry_id, ordinal, start, end)| {
                if entry_id.len() > 1024
                    || ordinal < 0
                    || start < 0
                    || end <= start
                    || end - start > crate::history_page::HISTORY_PAGE_BYTES as i64
                {
                    return Err(invalid_build());
                }
                Ok(RecoveryCandidate {
                    entry_id,
                    ordinal: ordinal as u64,
                    record_range: Some(start as u64..end as u64),
                })
            })
            .transpose()
        })
    }

    /// Initialize the additive recovery cache schema during authorized host maintenance.
    /// Model queries must never call this method implicitly.
    pub fn init_recovery_schema(&mut self) -> Result<(), IndexError> {
        self.init_recovery_schema_with_budget(&RecoveryWorkBudget::new(Duration::from_secs(10)))
    }

    /// Initialize recovery cache tables atomically under the host's work budget.
    pub fn init_recovery_schema_with_budget(
        &mut self,
        budget: &RecoveryWorkBudget,
    ) -> Result<(), IndexError> {
        native_boundary(|| {
            let conn = install_budget(&mut self.conn, budget)?;
            let tx = conn.unchecked_transaction()?;
            tx.execute_batch(
                "CREATE TABLE IF NOT EXISTS recovery_continuations (scope TEXT PRIMARY KEY, payload TEXT NOT NULL);
                 CREATE TABLE IF NOT EXISTS recovery_host_scopes (owner TEXT PRIMARY KEY, scope TEXT NOT NULL);
                 CREATE TABLE IF NOT EXISTS recovery_sources (
                    id INTEGER PRIMARY KEY, scope TEXT NOT NULL, entry_id TEXT NOT NULL,
                    ordinal INTEGER NOT NULL, UNIQUE(scope, entry_id), UNIQUE(scope, ordinal));
                 CREATE VIRTUAL TABLE IF NOT EXISTS recovery_projection_fts USING fts5(content);
                 CREATE TABLE IF NOT EXISTS recovery_builds (
                    scope TEXT PRIMARY KEY, source_end INTEGER NOT NULL,
                    next_offset INTEGER NOT NULL, next_ordinal INTEGER NOT NULL);
                 CREATE TABLE IF NOT EXISTS recovery_locations (
                    source_id INTEGER PRIMARY KEY, start INTEGER NOT NULL, end INTEGER NOT NULL);
                 CREATE TABLE IF NOT EXISTS recovery_terminals (
                    scope TEXT NOT NULL, turn_id TEXT NOT NULL, entry_id TEXT NOT NULL,
                    ordinal INTEGER NOT NULL, start INTEGER NOT NULL, end INTEGER NOT NULL,
                    PRIMARY KEY(scope, turn_id), UNIQUE(scope, entry_id));
                 CREATE TABLE IF NOT EXISTS recovery_pending (
                    scope TEXT NOT NULL, entry_id TEXT NOT NULL, turn_id TEXT NOT NULL,
                    ordinal INTEGER NOT NULL, start INTEGER NOT NULL, end INTEGER NOT NULL,
                    PRIMARY KEY(scope,entry_id));",
            )?;
            budget.check()?;
            tx.commit()?;
            Ok(())
        })
    }

    /// Atomically cache one bounded page of host-authorized projection sources.
    /// `scope` must be a fresh opaque host-issued snapshot identity, never a model
    /// supplied session ID. This does not mark indexing complete or authorize query.
    /// Retries replace only the same scope/entry mapping. Raw-only text never enters
    /// the recovery FTS table, including for ineligible tool results.
    pub fn cache_recovery_page(
        &mut self,
        scope: &str,
        sources: &[RecoveryIndexSource<'_>],
    ) -> Result<(), IndexError> {
        self.cache_recovery_page_with_budget(
            scope,
            sources,
            &RecoveryWorkBudget::new(Duration::from_secs(10)),
        )
    }

    /// Cache a page with cancellation checked during projection and SQLite work.
    /// SQLite's VM progress callback interrupts work; no detached query keeps
    /// running after the caller stops waiting. Kernel I/O remains synchronous.
    pub fn cache_recovery_page_with_budget(
        &mut self,
        scope: &str,
        sources: &[RecoveryIndexSource<'_>],
        budget: &RecoveryWorkBudget,
    ) -> Result<(), IndexError> {
        native_boundary(|| self.cache_page_inner(scope, sources, budget, None))
    }

    fn cache_page_inner(
        &mut self,
        scope: &str,
        sources: &[RecoveryIndexSource<'_>],
        budget: &RecoveryWorkBudget,
        advance: Option<RecoveryPageAdvance<'_>>,
    ) -> Result<(), IndexError> {
        let conn = install_budget(&mut self.conn, budget)?;
        let invalid = || {
            IndexError::Store(IndexStoreError::Database(
                "invalid recovery cache page".into(),
            ))
        };
        if scope.is_empty() || scope.len() > 128 || sources.len() > 8192 {
            return Err(invalid());
        }
        let mut bytes = 0usize;
        let mut projected = Vec::with_capacity(sources.len());
        for source in sources {
            budget.check()?;
            bytes = bytes
                .checked_add(source.entry.content.len())
                .and_then(|n| n.checked_add(source.terminal.map_or(0, |e| e.content.len())))
                .ok_or_else(invalid)?;
            if bytes > 2 * 1024 * 1024
                || source.entry.id.len() > 1024
                || source.ordinal > i64::MAX as u64
            {
                return Err(invalid());
            }
            if source.record_range.as_ref().is_some_and(|r| {
                r.start >= r.end
                    || r.end > i64::MAX as u64
                    || r.end - r.start > crate::history_page::HISTORY_PAGE_BYTES as u64
            }) {
                return Err(invalid());
            }
            projected.push((source, recovery_index_text(source.entry, source.terminal)));
        }
        let tx = conn.unchecked_transaction()?;
        let append_only = advance.is_some();
        if let Some(advance) = advance {
            let prior = advance.prior;
            let ordinal = prior
                .next_ordinal
                .checked_add(advance.scanned_entries)
                .filter(|n| *n <= i64::MAX as u64)
                .ok_or_else(invalid_build)?;
            if prior.complete()
                || advance.next_offset <= prior.next_offset
                || advance.next_offset > prior.source_end
                || advance.next_offset - prior.next_offset
                    > crate::history_page::HISTORY_PAGE_BYTES as u64
                || advance.scanned_entries > crate::history_page::HISTORY_PAGE_ENTRIES as u64
                || sources.len() as u64 > advance.scanned_entries
                || sources.iter().any(|s| {
                    s.ordinal < prior.next_ordinal
                        || s.ordinal >= ordinal
                        || s.record_range.as_ref().is_some_and(|r| {
                            r.start < prior.next_offset || r.end > advance.next_offset
                        })
                })
            {
                return Err(invalid_build());
            }
            let changed = tx.execute(
                "UPDATE recovery_builds SET next_offset=?1,next_ordinal=?2 WHERE scope=?3 AND source_end=?4 AND next_offset=?5 AND next_ordinal=?6",
                params![advance.next_offset as i64, ordinal as i64, scope, prior.source_end as i64, prior.next_offset as i64, prior.next_ordinal as i64],
            )?;
            if changed != 1 {
                return Err(invalid_build());
            }
        } else {
            let tracked: bool = tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM recovery_builds WHERE scope=?1)",
                [scope],
                |r| r.get(0),
            )?;
            if tracked {
                return Err(invalid_build());
            }
        }
        for (source, content) in projected {
            budget.check()?;
            if !append_only {
                tx.execute(
                    "DELETE FROM recovery_terminals WHERE scope=?1 AND entry_id=?2",
                    params![scope, source.entry.id],
                )?;
            }
            if source.entry.role == "system"
                && let Some(marker) =
                    crate::turn_outcome::decode_turn_transcript_outcome(&source.entry.content)
                && marker.version == 1
                && source.entry.metadata.turn_id.as_deref() == Some(marker.turn_id.as_str())
                && let Some(range) = &source.record_range
            {
                if marker.turn_id.is_empty() || marker.turn_id.len() > 1024 {
                    return Err(invalid_build());
                }
                // Duplicate terminal authority is ambiguous, even across pages.
                // UNIQUE conflicts roll back the page and its cursor together.
                tx.execute("INSERT INTO recovery_terminals(scope,turn_id,entry_id,ordinal,start,end) VALUES(?1,?2,?3,?4,?5,?6)",
                    params![scope,marker.turn_id,source.entry.id,source.ordinal as i64,range.start as i64,range.end as i64])?;
            }
            if append_only
                && source.entry.role == "system"
                && crate::turn_outcome::decode_turn_transcript_outcome(&source.entry.content)
                    .is_none()
                && source.terminal.is_none()
                && let Some(turn) = &source.entry.metadata.turn_id
                && let Some(range) = &source.record_range
            {
                if turn.len() > 1024 {
                    return Err(invalid_build());
                }
                tx.execute("INSERT INTO recovery_pending(scope,entry_id,turn_id,ordinal,start,end) VALUES(?1,?2,?3,?4,?5,?6)",
                    params![scope,source.entry.id,turn,source.ordinal as i64,range.start as i64,range.end as i64])?;
            }
            let old: Option<i64> = tx
                .query_row(
                    "SELECT id FROM recovery_sources WHERE scope=?1 AND entry_id=?2",
                    params![scope, source.entry.id],
                    |r| r.get(0),
                )
                .optional()?;
            if let Some(id) = old {
                if append_only {
                    return Err(invalid_build());
                }
                tx.execute("DELETE FROM recovery_locations WHERE source_id=?1", [id])?;
                tx.execute("DELETE FROM recovery_projection_fts WHERE rowid=?1", [id])?;
                tx.execute("DELETE FROM recovery_sources WHERE id=?1", [id])?;
            }
            if let Some(content) = content.filter(|s| !s.is_empty()) {
                tx.execute(
                    "INSERT INTO recovery_sources(scope,entry_id,ordinal) VALUES(?1,?2,?3)",
                    params![scope, source.entry.id, source.ordinal as i64],
                )?;
                let id = tx.last_insert_rowid();
                if let Some(range) = &source.record_range {
                    tx.execute(
                        "INSERT INTO recovery_locations(source_id,start,end) VALUES(?1,?2,?3)",
                        params![id, range.start as i64, range.end as i64],
                    )?;
                }
                tx.execute(
                    "INSERT INTO recovery_projection_fts(rowid,content) VALUES(?1,?2)",
                    params![id, content],
                )?;
            }
        }
        budget.check()?;
        tx.commit()?;
        Ok(())
    }
}

fn invalid_build() -> IndexError {
    IndexError::Store(IndexStoreError::Database(
        "invalid or stale recovery build cursor".into(),
    ))
}

use rusqlite::OptionalExtension;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deadline_interruption_records_observed_stop_not_elapsed_time_or_cancellation() {
        let budget = RecoveryWorkBudget::new(Duration::ZERO);
        assert!(!budget.deadline_interrupted());
        assert!(budget.check().is_err());
        assert!(budget.deadline_interrupted());
        let cancelled = RecoveryWorkBudget::new(Duration::ZERO);
        cancelled.cancel();
        assert!(cancelled.check().is_err());
        assert!(!cancelled.deadline_interrupted());
    }

    #[test]
    fn filtered_tool_source_has_one_index_projection_after_reopen_and_retry() {
        use talos_core::message::{Message, MessageToolResult, ToolCall};
        let dir = tempfile::tempdir().expect("directory");
        let session =
            crate::DurableSession::open_or_create(dir.path(), "filtered").expect("durable session");
        let filtered = "[first 20 lines omitted]\nrow-049";
        let commit = session
            .finalize_turn_with_recovery(
                "turn",
                &[
                    Message::Assistant {
                        content: String::new(),
                        reasoning: None,
                        tool_calls: vec![ToolCall {
                            id: "call".into(),
                            name: "bash".into(),
                            input: serde_json::json!({}),
                        }],
                    },
                    Message::Tool {
                        result: MessageToolResult {
                            tool_use_id: "call".into(),
                            content: filtered.into(),
                            is_error: false,
                        },
                    },
                ],
                &crate::PersistencePolicy::default(),
                crate::TurnTranscriptOutcome::Success,
                &[crate::RecoveryProjection {
                    message_index: 1,
                    tool_call_id: "call".into(),
                    tool_name: "bash".into(),
                    content: filtered.into(),
                }],
            )
            .expect("atomic filtered turn");
        let original = session.session().snapshot_bytes().expect("raw transcript");
        let source = session.capture_recovery_source().expect("source");
        let path = dir.path().join("index.db");
        {
            let mut host = SessionIndex::new(&path).expect("index");
            host.init_recovery_schema().expect("schema");
            host.begin_recovery_build(
                "scope",
                source.source_end(),
                &RecoveryWorkBudget::new(Duration::from_secs(10)),
            )
            .expect("begin");
        }
        {
            let mut host = SessionIndex::new(&path).expect("retry host");
            let budget = RecoveryWorkBudget::new(Duration::from_secs(10));
            let before = host
                .recovery_build_cursor("scope", &budget)
                .expect("cursor");
            let blocker = rusqlite::Connection::open(&path).expect("independent connection");
            blocker
                .execute_batch("BEGIN IMMEDIATE")
                .expect("hold writer lock");
            let busy = host
                .maintain_recovery_source("scope", &source, &budget)
                .expect_err("writer lock must prevent maintenance");
            assert!(busy.to_string().contains("database is locked"), "{busy}");
            assert_eq!(
                host.recovery_build_cursor("scope", &budget)
                    .expect("unchanged cursor"),
                before
            );
            blocker
                .execute_batch("ROLLBACK")
                .expect("release writer lock");
            let cancelled = RecoveryWorkBudget::new(Duration::from_secs(10));
            cancelled.cancel();
            assert!(
                host.maintain_recovery_source("scope", &source, &cancelled)
                    .is_err()
            );
            assert_eq!(
                host.recovery_build_cursor("scope", &budget)
                    .expect("cancelled cursor"),
                before
            );
        }
        for _ in 0..3 {
            let mut host = SessionIndex::new(&path).expect("reopen index");
            let budget = RecoveryWorkBudget::new(Duration::from_secs(10));
            while !host
                .maintain_recovery_source("scope", &source, &budget)
                .expect("bounded maintenance")
            {}
            let (sources, projections, locations): (i64, i64, i64) = host.conn.query_row(
                "SELECT (SELECT count(*) FROM recovery_sources WHERE scope='scope' AND entry_id=?1),
                        (SELECT count(*) FROM recovery_projection_fts f JOIN recovery_sources s ON s.id=f.rowid WHERE s.scope='scope' AND s.entry_id=?1 AND f.content=?2),
                        (SELECT count(*) FROM recovery_locations l JOIN recovery_sources s ON s.id=l.source_id WHERE s.scope='scope' AND s.entry_id=?1)",
                params![commit.entry_ids[1], filtered],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            ).expect("physical index rows");
            assert_eq!((sources, projections, locations), (1, 1, 1));
            let hidden: i64 = host
                .conn
                .query_row(
                    "SELECT count(*) FROM recovery_projection_fts WHERE content LIKE '%row-000%'",
                    [],
                    |row| row.get(0),
                )
                .expect("hidden rows");
            assert_eq!(hidden, 0);
            assert_eq!(
                session.session().snapshot_bytes().expect("preserved raw"),
                original
            );
        }
    }

    #[test]
    fn actual_tlog_later_page_marker_recovers_committed_tool_fact() {
        use talos_core::message::{Message, MessageToolResult, ToolCall};
        let dir = tempfile::tempdir().expect("directory");
        let session =
            crate::DurableSession::open_or_create(dir.path(), "recovery").expect("session");
        let mut messages = vec![
            Message::Assistant {
                content: String::new(),
                reasoning: None,
                tool_calls: vec![ToolCall {
                    id: "call".into(),
                    name: "read".into(),
                    input: serde_json::json!({}),
                }],
            },
            Message::Tool {
                result: MessageToolResult {
                    tool_use_id: "call".into(),
                    content: "original tool fact".into(),
                    is_error: false,
                },
            },
        ];
        messages.extend((0..600).map(|_| Message::User {
            content: "padding ".repeat(600),
        }));
        let commit = session
            .finalize_turn_with_recovery(
                "turn",
                &messages,
                &crate::PersistencePolicy::default(),
                crate::TurnTranscriptOutcome::Success,
                &[crate::RecoveryProjection {
                    message_index: 1,
                    tool_call_id: "call".into(),
                    tool_name: "read".into(),
                    content: "original tool fact".into(),
                }],
            )
            .expect("atomic turn");
        let source = session.capture_recovery_source().expect("source");
        assert!(source.source_end() > crate::history_page::HISTORY_PAGE_BYTES as u64);
        let path = dir.path().join("index.db");
        let mut host = SessionIndex::new(&path).expect("index");
        host.init_recovery_schema().expect("schema");
        let budget = RecoveryWorkBudget::new(Duration::from_secs(10));
        let mut cursor = host
            .begin_recovery_build("scope", source.source_end(), &budget)
            .expect("begin");
        let mut tool = None;
        let mut pages = 0;
        while !cursor.complete() {
            let page = source
                .read_page(cursor.next_offset(), budget.deadline, || budget.stopped())
                .expect("bounded source page");
            for (i, entry) in page.entries.iter().enumerate() {
                if entry.id == commit.entry_ids[1] {
                    tool = Some(
                        source
                            .capture_record(page.record_ranges[i].clone(), budget.deadline, || {
                                budget.stopped()
                            })
                            .expect("tool source"),
                    );
                }
            }
            assert!(
                !host
                    .maintain_recovery_source("scope", &source, &budget)
                    .expect("host scan step")
            );
            cursor = host
                .recovery_build_cursor("scope", &budget)
                .expect("cursor")
                .expect("present");
            pages += 1;
            if pages == 1 {
                assert!(
                    host.recovery_terminal_candidate("scope", "turn", &budget)
                        .expect("lookup")
                        .is_none()
                );
            }
        }
        assert!(pages > 1);
        assert!(
            host.recovery_candidates("scope", "original", None, 20, &budget)
                .is_err()
        );
        drop(host);
        // A fresh host recovers pending work from SQLite, without the early tool
        // record retained by the separate source-reread assertion below.
        let mut host = SessionIndex::new(&path).expect("host restart");
        let cancelled = RecoveryWorkBudget::new(Duration::from_secs(10));
        cancelled.cancel();
        assert!(
            host.resolve_recovery_pending("scope", &source, &cancelled)
                .is_err()
        );
        assert!(
            host.recovery_candidates("scope", "original", None, 20, &budget)
                .is_err()
        );
        let raw = std::fs::read(session.file_path()).expect("raw source");
        let pending_start: i64 = host
            .conn
            .query_row(
                "SELECT start FROM recovery_pending WHERE scope='scope' ORDER BY ordinal LIMIT 1",
                [],
                |row| row.get(0),
            )
            .expect("pending tool range");
        for &role in b"01" {
            let mut replaced = raw.clone();
            assert_eq!(replaced[pending_start as usize + 2], b'2');
            replaced[pending_start as usize + 2] = role;
            std::fs::write(session.file_path(), replaced).expect("replace role");
            assert!(
                host.maintain_recovery_source("scope", &source, &budget)
                    .is_err()
            );
            let pending: i64 = host
                .conn
                .query_row(
                    "SELECT count(*) FROM recovery_pending WHERE scope='scope'",
                    [],
                    |row| row.get(0),
                )
                .expect("pending retained");
            assert_eq!(pending, 1);
            let inserted: i64 = host
                .conn
                .query_row(
                    "SELECT count(*) FROM recovery_sources WHERE scope='scope' AND entry_id=?1",
                    [&commit.entry_ids[1]],
                    |row| row.get(0),
                )
                .expect("no index insertion");
            assert_eq!(inserted, 0);
        }
        std::fs::write(session.file_path(), raw).expect("restore original source");
        while !host
            .maintain_recovery_source("scope", &source, &budget)
            .expect("resolve persisted work")
        {}
        drop(host);
        let mut reader = SessionIndex::open_read_only(&path).expect("read-only reopen");
        let hits = reader
            .recovery_candidates("scope", "original", None, 20, &budget)
            .expect("search backfilled text");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].entry_id, commit.entry_ids[1]);
        #[cfg(unix)]
        {
            let mut scan = source.begin_prefix_seal().expect("seal source");
            while !scan
                .step(budget.deadline, || budget.stopped())
                .expect("prefix chunk")
            {}
            let seal = scan.finish().expect("verified prefix");
            let recovered = reader
                .recovery_candidate_text(
                    "scope",
                    &hits[0],
                    &seal,
                    crate::history_projection::RecoveryTextKind::Detail,
                    &budget,
                )
                .expect("composed read")
                .expect("eligible fact");
            assert_eq!(recovered.text, "original tool fact");
            assert!(!recovered.truncated);
            // The original record fits, but its authorization terminal does not.
            // Exhaustion must remain retryable and charge the original read.
            let range = hits[0].record_range.as_ref().expect("record range");
            let mut allowance = range.end - range.start;
            assert!(matches!(
                reader.recovery_candidate_text_with_source_budget(
                    "scope",
                    &hits[0],
                    &seal,
                    crate::history_projection::RecoveryTextKind::Detail,
                    &budget,
                    &mut allowance,
                ),
                Err(RecoveryReadError::PageBudgetExhausted)
            ));
            assert_eq!(allowance, 0);
            let mut allowance = crate::history_page::HISTORY_PAGE_BYTES as u64;
            assert_eq!(
                reader
                    .recovery_candidate_text_with_source_budget(
                        "scope",
                        &hits[0],
                        &seal,
                        crate::history_projection::RecoveryTextKind::Detail,
                        &budget,
                        &mut allowance,
                    )
                    .expect("fresh page retry")
                    .expect("authorized text")
                    .text,
                "original tool fact"
            );
            assert!(
                reader
                    .recovery_candidate_text(
                        "other-scope",
                        &hits[0],
                        &seal,
                        crate::history_projection::RecoveryTextKind::Detail,
                        &budget
                    )
                    .is_err()
            );
            let stopped = RecoveryWorkBudget::new(Duration::from_secs(2));
            stopped.cancel();
            assert!(
                reader
                    .recovery_candidate_text(
                        "scope",
                        &hits[0],
                        &seal,
                        crate::history_projection::RecoveryTextKind::Detail,
                        &stopped
                    )
                    .is_err()
            );

            let mut raw = std::fs::read(session.file_path()).expect("source");
            let original_bytes = raw.clone();
            let offset = raw
                .windows(b"original tool fact".len())
                .position(|bytes| bytes == b"original tool fact")
                .expect("fact");
            raw[offset] = b'X';
            std::fs::write(session.file_path(), raw).expect("replace after seal");
            assert!(
                reader
                    .recovery_candidate_text(
                        "scope",
                        &hits[0],
                        &seal,
                        crate::history_projection::RecoveryTextKind::Detail,
                        &budget
                    )
                    .is_err()
            );
            std::fs::write(session.file_path(), original_bytes).expect("restore source");
        }
        let original = source
            .read_record(
                hits[0].record_range.clone().expect("locator"),
                budget.deadline,
                || budget.stopped(),
            )
            .expect("original search hit");
        assert!(original.content.contains("original tool fact"));
        let marker = reader
            .recovery_terminal_candidate("scope", "turn", &budget)
            .expect("lookup")
            .expect("later marker");
        let marker = source
            .capture_record(marker.record_range.expect("range"), budget.deadline, || {
                budget.stopped()
            })
            .expect("marker reread");
        let text = tool
            .expect("early tool")
            .recover_text(
                Some(&marker),
                crate::history_projection::RecoveryTextKind::Detail,
                budget.deadline,
                || budget.stopped(),
            )
            .expect("verified source and receipt")
            .expect("eligible");
        assert_eq!(text.text, "original tool fact");
    }

    #[test]
    fn later_page_terminal_locator_survives_reopen_and_duplicate_rolls_back_cursor() {
        let dir = tempfile::tempdir().expect("directory");
        let path = dir.path().join("index.db");
        let mut host = SessionIndex::new(&path).expect("host");
        host.init_recovery_schema().expect("schema");
        let budget = RecoveryWorkBudget::new(Duration::from_secs(2));
        let first = host
            .begin_recovery_build("scope", 300, &budget)
            .expect("begin");
        host.advance_recovery_build(
            "scope",
            &first,
            RecoveryBuildPage {
                next_offset: 100,
                scanned_entries: 1,
                sources: &[],
            },
            &budget,
        )
        .expect("first page");
        assert!(
            host.recovery_terminal_candidate("scope", "turn", &budget)
                .expect("lookup")
                .is_none()
        );
        let marker = SessionEntry {
            id: "terminal".into(),
            parent_id: None,
            timestamp: chrono::Utc::now(),
            role: "system".into(),
            content: crate::turn_outcome::encode_turn_transcript_outcome(
                &crate::TurnTranscriptOutcomeRecord::new(
                    "turn",
                    crate::TurnTranscriptOutcome::Success,
                ),
            )
            .expect("marker"),
            metadata: crate::SessionMetadata {
                turn_id: Some("turn".into()),
                ..Default::default()
            },
        };
        let prior = host
            .recovery_build_cursor("scope", &budget)
            .expect("cursor")
            .expect("present");
        host.advance_recovery_build(
            "scope",
            &prior,
            RecoveryBuildPage {
                next_offset: 200,
                scanned_entries: 1,
                sources: &[RecoveryIndexSource {
                    entry: &marker,
                    terminal: None,
                    ordinal: 1,
                    record_range: Some(100..200),
                }],
            },
            &budget,
        )
        .expect("terminal page");
        drop(host);
        let mut host = SessionIndex::new(&path).expect("reopen");
        let found = host
            .recovery_terminal_candidate("scope", "turn", &budget)
            .expect("lookup")
            .expect("locator");
        assert_eq!(found.record_range, Some(100..200));
        assert_eq!(found.entry_id, "terminal");
        assert!(
            host.recovery_terminal_candidate("sibling", "turn", &budget)
                .expect("scoped")
                .is_none()
        );
        let prior = host
            .recovery_build_cursor("scope", &budget)
            .expect("cursor")
            .expect("present");
        let mut duplicate = marker;
        duplicate.id = "duplicate".into();
        assert!(
            host.advance_recovery_build(
                "scope",
                &prior,
                RecoveryBuildPage {
                    next_offset: 300,
                    scanned_entries: 1,
                    sources: &[RecoveryIndexSource {
                        entry: &duplicate,
                        terminal: None,
                        ordinal: 2,
                        record_range: Some(200..300)
                    }]
                },
                &budget
            )
            .is_err()
        );
        assert_eq!(
            host.recovery_build_cursor("scope", &budget)
                .expect("cursor"),
            Some(prior)
        );
        assert_eq!(
            host.recovery_terminal_candidate("scope", "turn", &budget)
                .expect("locator"),
            Some(found)
        );
    }

    #[test]
    fn model_query_connection_never_creates_or_repairs_index() {
        let dir = tempfile::tempdir().expect("directory");
        let path = dir.path().join("index.db");
        assert!(SessionIndex::open_read_only(&path).is_err());
        assert!(!path.exists());
        let mut index = SessionIndex::new(&path).expect("host creates index");
        index.init_recovery_schema().expect("host schema");
        let budget = RecoveryWorkBudget::new(Duration::from_secs(2));
        let mut reader = SessionIndex::open_read_only(&path).expect("reader");
        assert!(
            reader
                .recovery_candidates("scope", "", None, 20, &budget)
                .expect("read query")
                .is_empty()
        );
        assert!(reader.begin_recovery_build("scope", 10, &budget).is_err());
        assert!(
            reader
                .conn
                .execute_batch("CREATE TABLE forbidden_write(value TEXT)")
                .is_err()
        );
        let no_schema = dir.path().join("empty.db");
        let _host = SessionIndex::new(&no_schema).expect("empty host database");
        let mut empty = SessionIndex::open_read_only(&no_schema).expect("read empty database");
        assert!(
            empty
                .recovery_candidates("scope", "", None, 20, &budget)
                .is_err()
        );
        let count: i64 = empty
            .conn
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE name='recovery_sources'",
                [],
                |row| row.get(0),
            )
            .expect("schema query");
        assert_eq!(count, 0, "query never repairs missing schema");
    }

    #[test]
    fn read_only_recovery_queries_observe_host_pages_and_refuse_incomplete_or_corrupt_cache() {
        let dir = tempfile::tempdir().expect("directory");
        let path = dir.path().join("index.db");
        let mut host = SessionIndex::new(&path).expect("host");
        host.init_recovery_schema().expect("schema");
        let budget = RecoveryWorkBudget::new(Duration::from_secs(2));
        let prior = host
            .begin_recovery_build("authorized", 100, &budget)
            .expect("begin");
        let mut reader = SessionIndex::open_read_only(&path).expect("reader");
        assert!(
            reader
                .recovery_candidates("authorized", "fact", None, 20, &budget)
                .is_err()
        );
        let entry = SessionEntry {
            id: "original".into(),
            parent_id: None,
            timestamp: chrono::Utc::now(),
            role: "user".into(),
            content: "retained fact".into(),
            metadata: Default::default(),
        };
        host.advance_recovery_build(
            "authorized",
            &prior,
            RecoveryBuildPage {
                next_offset: 100,
                scanned_entries: 1,
                sources: &[RecoveryIndexSource {
                    entry: &entry,
                    terminal: None,
                    ordinal: 0,
                    record_range: Some(0..100),
                }],
            },
            &budget,
        )
        .expect("host finishes build");
        let hits = reader
            .recovery_candidates("authorized", "fact", None, 20, &budget)
            .expect("read completed cache");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].entry_id, "original");
        assert!(
            reader
                .recovery_candidates("sibling", "fact", None, 20, &budget)
                .expect("other scope")
                .is_empty()
        );
        budget.cancel();
        assert!(
            reader
                .recovery_candidates("authorized", "fact", None, 20, &budget)
                .is_err()
        );
        let corrupt = dir.path().join("corrupt.db");
        let bytes = b"not a sqlite database";
        std::fs::write(&corrupt, bytes).expect("corrupt fixture");
        if let Ok(mut reader) = SessionIndex::open_read_only(&corrupt) {
            assert!(
                reader
                    .recovery_candidates(
                        "authorized",
                        "fact",
                        None,
                        20,
                        &RecoveryWorkBudget::new(Duration::from_secs(2))
                    )
                    .is_err()
            );
        }
        assert_eq!(
            std::fs::read(&corrupt).expect("unchanged corrupt file"),
            bytes
        );
    }

    #[test]
    fn build_cursor_resumes_across_reopen_and_commits_with_page_atomically() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("index.db");
        let mut index = SessionIndex::new(&path).expect("index");
        index.init_recovery_schema().expect("schema");
        let budget = RecoveryWorkBudget::new(Duration::from_secs(10));
        let page_bytes = crate::history_page::HISTORY_PAGE_BYTES as u64;
        let first = index
            .begin_recovery_build("scope", page_bytes * 2, &budget)
            .expect("start");
        let entry = SessionEntry {
            id: "first".into(),
            parent_id: None,
            timestamp: chrono::Utc::now(),
            role: "user".into(),
            content: "recoverable fact".into(),
            metadata: Default::default(),
        };
        let sources = [RecoveryIndexSource {
            record_range: None,
            entry: &entry,
            terminal: None,
            ordinal: 0,
        }];
        index
            .advance_recovery_build(
                "scope",
                &first,
                RecoveryBuildPage {
                    next_offset: page_bytes,
                    scanned_entries: 8192,
                    sources: &sources,
                },
                &budget,
            )
            .expect("first page");
        drop(index);
        let mut index = SessionIndex::new(&path).expect("reopen");
        let resumed = index
            .recovery_build_cursor("scope", &budget)
            .expect("cursor")
            .expect("present");
        assert_eq!(resumed.next_offset(), page_bytes);
        assert_eq!(resumed.next_ordinal(), 8192);
        assert!(!resumed.complete());
        assert!(
            index
                .recovery_candidates("scope", "recoverable", None, 20, &budget)
                .is_err()
        );
        assert!(
            index
                .begin_recovery_build("scope", page_bytes * 2, &budget)
                .is_err()
        );
        assert!(
            index
                .advance_recovery_build(
                    "scope",
                    &first,
                    RecoveryBuildPage {
                        next_offset: page_bytes,
                        scanned_entries: 8192,
                        sources: &sources,
                    },
                    &budget
                )
                .is_err()
        );
        // A repeated source ID must roll back even the cursor UPDATE executed
        // earlier in the transaction. It cannot erase the prior eligible fact.
        let duplicate = [RecoveryIndexSource {
            record_range: None,
            entry: &entry,
            terminal: None,
            ordinal: 8192,
        }];
        assert!(
            index
                .advance_recovery_build(
                    "scope",
                    &resumed,
                    RecoveryBuildPage {
                        next_offset: page_bytes * 2,
                        scanned_entries: 1,
                        sources: &duplicate,
                    },
                    &budget
                )
                .is_err()
        );
        assert_eq!(
            index
                .recovery_build_cursor("scope", &budget)
                .expect("cursor"),
            Some(resumed.clone())
        );
        assert!(index.cache_recovery_page("scope", &sources).is_err());
        index
            .advance_recovery_build(
                "scope",
                &resumed,
                RecoveryBuildPage {
                    next_offset: page_bytes * 2,
                    scanned_entries: 8192,
                    sources: &[],
                },
                &budget,
            )
            .expect("second page including ineligible entries");
        let done = index
            .recovery_build_cursor("scope", &budget)
            .expect("cursor")
            .expect("present");
        assert!(done.complete());
        assert_eq!(done.next_ordinal(), 16384);
        assert_eq!(
            index
                .recovery_candidates("scope", "recoverable", None, 20, &budget)
                .expect("candidates")[0]
                .entry_id,
            "first"
        );
    }

    #[test]
    fn actual_source_pages_rebuild_beyond_single_page_limits() {
        use std::io::Write;
        for content in ["fact".to_string(), "fact ".repeat(70)] {
            let dir = tempfile::tempdir().expect("tempdir");
            let path = dir.path().join("source.jsonl");
            let mut file = std::io::BufWriter::new(std::fs::File::create(&path).expect("source"));
            for n in 0..10_000 {
                let entry = SessionEntry {
                    id: n.to_string(),
                    parent_id: None,
                    timestamp: chrono::Utc::now(),
                    role: "user".into(),
                    content: content.clone(),
                    metadata: Default::default(),
                };
                serde_json::to_writer(&mut file, &entry).expect("record");
                writeln!(file).expect("newline");
            }
            file.flush().expect("flush");
            // Recovery read leases intentionally refuse an outstanding writer.
            drop(file);
            let end = std::fs::metadata(&path).expect("metadata").len();
            let mut index = SessionIndex::new(&dir.path().join("index.db")).expect("index");
            index.init_recovery_schema().expect("schema");
            let budget = RecoveryWorkBudget::new(Duration::from_secs(10));
            let mut cursor = index
                .begin_recovery_build("scope", end, &budget)
                .expect("start");
            let mut pages = 0;
            while !cursor.complete() {
                let page = crate::history_page::read_history_page(
                    &path,
                    crate::history_page::HistoryEncoding::Jsonl,
                    cursor.next_offset(),
                    end,
                    budget.deadline,
                    || budget.stopped(),
                )
                .expect("bounded source read");
                let sources: Vec<_> = page
                    .entries
                    .iter()
                    .enumerate()
                    .map(|(n, entry)| RecoveryIndexSource {
                        record_range: Some(page.record_ranges[n].clone()),
                        entry,
                        terminal: None,
                        ordinal: cursor.next_ordinal() + n as u64,
                    })
                    .collect();
                index
                    .advance_recovery_build(
                        "scope",
                        &cursor,
                        RecoveryBuildPage {
                            next_offset: page.next_offset,
                            scanned_entries: page.entries.len() as u64,
                            sources: &sources,
                        },
                        &budget,
                    )
                    .expect("atomic page");
                cursor = index
                    .recovery_build_cursor("scope", &budget)
                    .expect("progress")
                    .expect("cursor");
                pages += 1;
            }
            assert!(pages > 1);
            assert_eq!(cursor.next_ordinal(), 10_000);
            let tail = index
                .recovery_candidates("scope", "fact", Some(9998), 20, &budget)
                .expect("last fact");
            assert_eq!(tail.len(), 1);
            assert_eq!(tail[0].entry_id, "9999");
            let recovered = crate::history_page::read_history_record(
                &path,
                crate::history_page::HistoryEncoding::Jsonl,
                tail[0].record_range.clone().expect("original locator"),
                budget.deadline,
                || budget.stopped(),
            )
            .expect("bounded authoritative reread");
            assert_eq!(recovered.id, tail[0].entry_id);
            assert_eq!(recovered.content, content);
            let detail = crate::history_projection::recovery_response_text(
                &recovered,
                None,
                crate::history_projection::RecoveryTextKind::Detail,
            )
            .expect("eligible reread detail");
            assert_eq!(detail.text, content);
            assert!(!detail.truncated);
            let snippet = crate::history_projection::recovery_response_text(
                &recovered,
                None,
                crate::history_projection::RecoveryTextKind::Snippet,
            )
            .expect("bounded snippet");
            assert!(snippet.text.len() <= 512);
            assert_eq!(snippet.truncated, content.len() > 512);
        }
    }

    #[test]
    fn locator_replacement_clears_old_span_and_corrupt_cache_fails_closed() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut index = SessionIndex::new(&dir.path().join("index.db")).expect("index");
        index.init_recovery_schema().expect("schema");
        let entry = SessionEntry {
            id: "entry".into(),
            parent_id: None,
            timestamp: chrono::Utc::now(),
            role: "user".into(),
            content: "fact".into(),
            metadata: Default::default(),
        };
        let budget = RecoveryWorkBudget::new(Duration::from_secs(2));
        let mut source = RecoveryIndexSource {
            entry: &entry,
            terminal: None,
            ordinal: 0,
            record_range: Some(10..20),
        };
        index
            .cache_recovery_page("scope", std::slice::from_ref(&source))
            .expect("cache");
        assert_eq!(
            index
                .recovery_candidates("scope", "fact", None, 1, &budget)
                .expect("candidate")[0]
                .record_range,
            Some(10..20)
        );
        source.record_range = None;
        index
            .cache_recovery_page("scope", std::slice::from_ref(&source))
            .expect("replace");
        assert!(
            index
                .recovery_candidates("scope", "fact", None, 1, &budget)
                .expect("candidate")[0]
                .record_range
                .is_none()
        );
        source.record_range = Some(10..20);
        index
            .cache_recovery_page("scope", &[source])
            .expect("restore locator");
        index
            .conn
            .execute("UPDATE recovery_locations SET start=-1", [])
            .expect("corrupt cache");
        assert!(
            index
                .recovery_candidates("scope", "fact", None, 1, &budget)
                .is_err()
        );
    }

    #[test]
    fn progress_budget_interrupts_actual_sqlite_work_and_clears_handler() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut index = SessionIndex::new(&dir.path().join("index.db")).expect("index");
        let external = Arc::new(AtomicBool::new(false));
        let signal = external.clone();
        let budget =
            RecoveryWorkBudget::with_cancellation_check(Duration::from_secs(2), move || {
                signal.load(Ordering::Acquire)
            });
        let guard = install_budget(&mut index.conn, &budget).expect("install");
        let cancel = external;
        let task = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(10));
            cancel.store(true, Ordering::Release);
        });
        let result = guard.query_row("WITH RECURSIVE n(x) AS (VALUES(1) UNION ALL SELECT x+1 FROM n WHERE x<1000000000) SELECT sum(x) FROM n", [], |r| r.get::<_, i64>(0));
        task.join().expect("cancel thread");
        assert!(
            matches!(result, Err(rusqlite::Error::SqliteFailure(ref e, _)) if e.code == rusqlite::ErrorCode::OperationInterrupted)
        );
        drop(guard);
        assert_eq!(
            index
                .conn
                .query_row("SELECT 1", [], |r| r.get::<_, i64>(0))
                .expect("next query"),
            1
        );
    }

    #[test]
    fn actual_sql_deadline_interrupt_rolls_back_progress_and_allows_retry() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut index = SessionIndex::new(&dir.path().join("index.db")).expect("index");
        index.init_recovery_schema().expect("schema");
        let setup = RecoveryWorkBudget::new(Duration::from_secs(2));
        index
            .begin_recovery_build("scope", 100, &setup)
            .expect("begin");
        let budget = RecoveryWorkBudget::new(Duration::from_millis(50));
        {
            let guard = install_budget(&mut index.conn, &budget).expect("install");
            let tx = guard.unchecked_transaction().expect("transaction");
            tx.execute(
                "UPDATE recovery_builds SET next_offset=50,next_ordinal=1 WHERE scope='scope'",
                [],
            )
            .expect("uncommitted progress");
            let result = tx.query_row("WITH RECURSIVE n(x) AS (VALUES(1) UNION ALL SELECT x+1 FROM n WHERE x<1000000000) SELECT sum(x) FROM n", [], |row| row.get::<_, i64>(0));
            assert!(
                matches!(result, Err(rusqlite::Error::SqliteFailure(ref error, _)) if error.code == rusqlite::ErrorCode::OperationInterrupted)
            );
            assert!(budget.deadline_interrupted());
            // Drop the failed transaction before restoring the progress handler.
        }
        let retry = RecoveryWorkBudget::new(Duration::from_secs(2));
        let cursor = index
            .recovery_build_cursor("scope", &retry)
            .expect("cursor")
            .expect("scope");
        assert_eq!(cursor.next_offset(), 0);
        assert_eq!(cursor.next_ordinal(), 0);
        {
            let guard = install_budget(&mut index.conn, &retry).expect("retry guard");
            let tx = guard.unchecked_transaction().expect("retry transaction");
            tx.execute(
                "UPDATE recovery_builds SET next_offset=50,next_ordinal=1 WHERE scope='scope'",
                [],
            )
            .expect("retry progress");
            tx.commit().expect("retry commit");
        }
        let cursor = index
            .recovery_build_cursor("scope", &retry)
            .expect("cursor")
            .expect("scope");
        assert_eq!(cursor.next_offset(), 50);
        assert_eq!(cursor.next_ordinal(), 1);
        assert!(!retry.deadline_interrupted());
    }

    #[test]
    fn panic_rolls_back_and_restores_connection_settings() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut index = SessionIndex::new(&dir.path().join("index.db")).expect("index");
        index.init_recovery_schema().expect("schema");
        index
            .conn
            .busy_timeout(Duration::from_millis(123))
            .expect("timeout");
        let result: Result<(), IndexError> = native_boundary(|| {
            let budget = RecoveryWorkBudget::new(Duration::from_secs(1));
            let guard = install_budget(&mut index.conn, &budget)?;
            let tx = guard.unchecked_transaction()?;
            tx.execute(
                "INSERT INTO recovery_sources(scope,entry_id,ordinal) VALUES('scope','partial',0)",
                [],
            )?;
            panic!("injected fixture panic");
        });
        assert!(
            result
                .expect_err("caught panic")
                .to_string()
                .contains("operation panicked")
        );
        assert_eq!(
            index
                .conn
                .query_row("SELECT count(*) FROM recovery_sources", [], |r| r
                    .get::<_, i64>(0))
                .expect("count"),
            0
        );
        assert_eq!(
            index
                .conn
                .query_row("PRAGMA busy_timeout", [], |r| r.get::<_, u32>(0))
                .expect("restored"),
            123
        );
    }

    #[test]
    fn expired_schema_budget_creates_no_tables() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut index = SessionIndex::new(&dir.path().join("index.db")).expect("index");
        assert!(
            index
                .init_recovery_schema_with_budget(&RecoveryWorkBudget::new(Duration::ZERO))
                .is_err()
        );
        assert_eq!(
            index
                .conn
                .query_row(
                    "SELECT count(*) FROM sqlite_master WHERE name LIKE 'recovery_%'",
                    [],
                    |r| r.get::<_, i64>(0)
                )
                .expect("tables"),
            0
        );
    }

    #[test]
    fn scoped_query_filters_before_limit_and_ignores_sibling_rank() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut index = SessionIndex::new(&dir.path().join("index.db")).expect("index");
        index.init_recovery_schema().expect("schema");
        let source = |id: &str, content: &str| SessionEntry {
            id: id.into(),
            parent_id: None,
            timestamp: chrono::Utc::now(),
            role: "user".into(),
            content: content.into(),
            metadata: Default::default(),
        };
        let first = source("first", "needle");
        let second = source("second", "needle needle");
        index
            .cache_recovery_page(
                "current",
                &[
                    RecoveryIndexSource {
                        record_range: None,
                        entry: &first,
                        terminal: None,
                        ordinal: 1,
                    },
                    RecoveryIndexSource {
                        record_range: None,
                        entry: &second,
                        terminal: None,
                        ordinal: 2,
                    },
                ],
            )
            .expect("current");
        let budget = RecoveryWorkBudget::new(Duration::from_secs(2));
        let before = index
            .recovery_candidates("current", "needle", None, 1, &budget)
            .expect("query");
        let sibling = source("foreign", "needle ".repeat(100).as_str());
        index
            .cache_recovery_page(
                "sibling",
                &[RecoveryIndexSource {
                    record_range: None,
                    entry: &sibling,
                    terminal: None,
                    ordinal: 0,
                }],
            )
            .expect("sibling");
        assert_eq!(
            index
                .recovery_candidates("current", "needle", None, 1, &budget)
                .expect("query"),
            before
        );
        assert_eq!(before[0].entry_id, "first");
        let page = index
            .recovery_candidates("current", "needle", Some(1), 1, &budget)
            .expect("next");
        assert_eq!(page[0].entry_id, "second");
        assert_eq!(
            index
                .recovery_candidates("current", "", None, 20, &budget)
                .expect("discover")
                .len(),
            2
        );
        let changes = index.conn.total_changes();
        assert!(
            index
                .recovery_candidates("current", "needle", None, 21, &budget)
                .is_err()
        );
        assert_eq!(index.conn.total_changes(), changes);
    }

    #[test]
    fn queries_do_not_repair_missing_schema_or_mutate_on_failure() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut index = SessionIndex::new(&dir.path().join("index.db")).expect("index");
        let budget = RecoveryWorkBudget::new(Duration::from_secs(2));
        assert!(
            index
                .recovery_candidates("scope", "", None, 1, &budget)
                .is_err()
        );
        let tables: i64 = index
            .conn
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE name LIKE 'recovery_%'",
                [],
                |r| r.get(0),
            )
            .expect("tables");
        assert_eq!(tables, 0);
        index.init_recovery_schema().expect("host maintenance");
        // Populate the selected scope so SQLite evaluates MATCH rather than
        // short-circuiting the join on an empty source table.
        index.conn.execute("INSERT INTO recovery_sources(id,scope,entry_id,ordinal) VALUES(1,'scope','entry',0)", []).expect("source");
        index
            .conn
            .execute(
                "INSERT INTO recovery_projection_fts(rowid,content) VALUES(1,'public')",
                [],
            )
            .expect("projection");
        let changes = index.conn.total_changes();
        assert_eq!(
            index
                .recovery_text_candidates("scope", "public", None, 1, &budget)
                .expect("text match")
                .len(),
            1
        );
        for text in [
            "x".repeat(1024),
            "\"".repeat(1024),
            format!("{}a", "中".repeat(341)),
        ] {
            assert_eq!(text.len(), 1024);
            assert!(
                index
                    .recovery_text_candidates("scope", &text, None, 1, &budget)
                    .expect("maximum text input")
                    .is_empty()
            );
        }
        let too_long = "x".repeat(1025);
        assert!(
            index
                .recovery_text_candidates("scope", &too_long, None, 1, &budget)
                .is_err()
        );
        assert!(
            index
                .recovery_candidates("scope", &too_long, None, 1, &budget)
                .is_err()
        );
        let cancelled = RecoveryWorkBudget::new(Duration::from_secs(2));
        cancelled.cancel();
        for stopped in [cancelled, RecoveryWorkBudget::new(Duration::ZERO)] {
            assert!(
                index
                    .recovery_candidates("scope", "", None, 1, &stopped)
                    .is_err()
            );
        }
        assert!(
            index
                .recovery_candidates("scope", "\"", None, 1, &budget)
                .is_err()
        );
        assert_eq!(index.conn.total_changes(), changes);
        assert!(
            index
                .recovery_candidates("scope", "", None, 1, &budget)
                .expect("connection usable after failure")
                .len()
                == 1
        );
    }

    #[test]
    fn cancelled_page_does_not_mutate_cache() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut index = SessionIndex::new(&dir.path().join("index.db")).expect("index");
        index.init_recovery_schema().expect("schema");
        let budget = RecoveryWorkBudget::new(Duration::from_secs(1));
        budget.cancel();
        assert!(
            index
                .cache_recovery_page_with_budget("scope", &[], &budget)
                .is_err()
        );
        assert_eq!(
            index
                .conn
                .query_row("SELECT count(*) FROM recovery_sources", [], |r| r
                    .get::<_, i64>(0))
                .expect("count"),
            0
        );
    }

    #[test]
    fn cache_excludes_raw_only_text_and_rolls_back_conflicting_pages() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut index = SessionIndex::new(&dir.path().join("index.db")).expect("index");
        index.init_recovery_schema().expect("schema");
        let entry = |id: &str, role: &str, content: &str| SessionEntry {
            id: id.into(),
            parent_id: None,
            timestamp: chrono::Utc::now(),
            role: role.into(),
            content: content.into(),
            metadata: Default::default(),
        };
        let public = entry("one", "user", "public fact");
        let hidden = entry("two", "system", "__OK__:call__\nHIDDEN_ONLY");
        index
            .cache_recovery_page(
                "scope",
                &[
                    RecoveryIndexSource {
                        record_range: None,
                        entry: &public,
                        terminal: None,
                        ordinal: 0,
                    },
                    RecoveryIndexSource {
                        record_range: None,
                        entry: &hidden,
                        terminal: None,
                        ordinal: 1,
                    },
                ],
            )
            .expect("cache");
        let count: i64 = index.conn.query_row("SELECT count(*) FROM recovery_projection_fts WHERE recovery_projection_fts MATCH 'HIDDEN_ONLY'", [], |r| r.get(0)).expect("count");
        assert_eq!(count, 0);
        let other = entry("other", "user", "rollback");
        assert!(
            index
                .cache_recovery_page(
                    "scope",
                    &[RecoveryIndexSource {
                        record_range: None,
                        entry: &other,
                        terminal: None,
                        ordinal: 0
                    }]
                )
                .is_err()
        );
        let text: String = index
            .conn
            .query_row("SELECT content FROM recovery_projection_fts", [], |r| {
                r.get(0)
            })
            .expect("retained");
        assert_eq!(text, "public fact");
        index
            .cache_recovery_page(
                "scope",
                &[RecoveryIndexSource {
                    record_range: None,
                    entry: &public,
                    terminal: None,
                    ordinal: 0,
                }],
            )
            .expect("retry");
        let count: i64 = index
            .conn
            .query_row("SELECT count(*) FROM recovery_sources", [], |r| r.get(0))
            .expect("count");
        assert_eq!(count, 1);
    }
}

#[cfg(test)]
mod deadline_tests {
    use super::*;

    #[test]
    fn sqlite_budget_inherits_absolute_caller_deadline() {
        let deadline = Instant::now() + Duration::from_millis(250);
        let budget = RecoveryWorkBudget::until_with_cancellation_check(deadline, || false);
        assert_eq!(budget.deadline, deadline);
    }
}
