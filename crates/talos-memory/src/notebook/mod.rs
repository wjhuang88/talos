//! The notebook contains no transcript, prompt or authorization data.
//! Each store must be private to one authenticated principal.
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

mod storage_contracts;
pub use storage_contracts::*;
#[cfg(feature = "sqlite")]
use storage_contracts::{digest, safe};

#[cfg(feature = "sqlite")]
use rusqlite::{Connection, OpenFlags, OptionalExtension, TransactionBehavior, params};
#[cfg(feature = "sqlite")]
use std::path::{Path, PathBuf};
#[cfg(feature = "sqlite")]
use std::time::Duration;
#[cfg(feature = "sqlite")]
mod legacy;
#[cfg(feature = "sqlite")]
mod pages;
#[cfg(feature = "sqlite")]
mod sqlite;
#[cfg(feature = "sqlite")]
pub use legacy::Migration;
#[cfg(feature = "sqlite")]
pub use sqlite::{Notebook, Status};
#[cfg(all(test, feature = "sqlite"))]
mod tests;

/// Maximum UTF-8 body bytes, small enough to return a complete page.
pub const MAX_BODY: usize = 8192;
/// Maximum title bytes.
pub const MAX_TITLE: usize = 160;
/// Maximum result count per directory or search page.
pub const MAX_RESULTS: usize = 10;
/// Maximum page count per book.
pub const MAX_PAGES: usize = 256;
/// Maximum number of model mutation receipts retained in one book.
pub const MAX_RECEIPTS: usize = 100_000;
/// Maximum combined title and body bytes per book.
pub const MAX_BYTES: usize = 1024 * 1024;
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
    /// Work was abandoned before the transaction committed.
    #[error("notebook operation cancelled")]
    Cancelled,
    /// The host denied reading an existing legacy database on first activation.
    #[error("notebook operation denied by policy")]
    LegacyDenied,
    /// Storage cannot be safely accessed.
    #[error("notebook unavailable; check integrity, permissions and busy writers")]
    Storage,
    /// Unsupported database.
    #[error("incompatible notebook or legacy schema; preserve the original database")]
    Schema,
}

pub(super) type Result<T> = std::result::Result<T, Error>;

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

fn protect<T>(operation: impl FnOnce() -> Result<T>) -> Result<T> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(operation)).unwrap_or(Err(Error::Storage))
}

/// JSON schema for the model tool. No paths, principals, session IDs or provenance fields.
pub fn parameters() -> serde_json::Value {
    // Common provider tool dialect. The tagged Action remains the authoritative
    // decoder and rejects fields from other operations as well as unknown ones.
    serde_json::json!({
        "type":"object", "additionalProperties":false, "required":["action","scope"],
        "properties":{
            "action":{"type":"string","enum":["list","search","read","write","delete"]},
            "scope":{"type":"string","enum":["global","session"]},
            "query":{"type":"string","description":"Required literal substring for search, 1-256 UTF-8 bytes."},
            "cursor":{"type":"string","description":"Use next_cursor for the same book and query."},
            "limit":{"type":"integer","minimum":1,"maximum":MAX_RESULTS},
            "id":{"type":"string","description":"Page ID for read, replacement or delete. Omit when creating."},
            "expected_revision":{"type":"integer","minimum":1,"description":"Current revision required with id for replacement or delete."},
            "title":{"type":"string","description":"Optional short heading. Omit for global quotes."},
            "content":{"type":"string","description":"Full Markdown for write, at most 8192 UTF-8 bytes."}
        }
    })
}
