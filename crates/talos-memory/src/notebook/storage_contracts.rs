//! STORE-002 domain operations. SQL, files and host permission policy live outside this contract.
use super::*;
use sha2::{Digest, Sha256};
use std::sync::Arc;

pub(super) fn digest(parts: &[&str]) -> String {
    let mut hash = Sha256::new();
    for part in parts {
        hash.update((part.len() as u64).to_be_bytes());
        hash.update(part.as_bytes());
    }
    hex::encode(hash.finalize())
}

pub(super) fn safe(text: &str) -> bool {
    !text.trim().is_empty() && safe_fragment(text)
}

// A bounded excerpt may be all whitespace even when the full page is not.
fn safe_fragment(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    !text
        .chars()
        .any(|c| c.is_control() && !matches!(c, '\n' | '\t' | '\r'))
        && !lower
            .split(|c: char| !c.is_ascii_alphanumeric() && c != '-')
            .any(|word| word.starts_with("sk-") && word.len() > 10)
        && !crate::is_sensitive_content(text)
        && ![
            "<system",
            "<tool",
            "<developer",
            "<thinking",
            "<analysis",
            "<|",
            "system prompt",
            "developer message",
            "tool_result",
            "provider metadata",
            "api-key",
            "api key",
            "ghp_",
            "github_pat_",
            "xoxb-",
            "xoxp-",
            "密码",
            "密钥",
            "令牌",
        ]
        .iter()
        .any(|s| lower.contains(s))
}

/// Opaque host-derived session identity within one private store.
pub type SessionId = Uuid;

/// One trusted principal's notebook. Binding checks existing opt-in, never
/// creates data or grants consent. Hosts supply owner management separately.
/// Implementations must bound all blocking work and use content-free errors.
pub trait NotebookStore: Send + Sync {
    /// Capture a revocable grant for exactly this session (or global only).
    /// Return None when disabled. Never reuse an old grant after re-enabling.
    fn bind(&self, session: Option<SessionId>) -> Result<Option<Arc<dyn NotebookPersistence>>>;

    /// Revoke outstanding grants for this session, remove its pages and
    /// receipts and fence future writes before transcript removal. Idempotent.
    fn retire_session(&self, session: SessionId) -> Result<()>;
}

/// Operational contract of one grant. The store owns atomicity. Recheck the
/// captured consent and retirement in the operation transaction. Scope before
/// pagination, compare revisions, bound book size and atomically record each
/// mutation's request ID or return Conflict on replay. Check cancellation
/// before commit. Never use a second store as an implicit fallback.
pub trait NotebookPersistence: Send + Sync {
    /// Execute one validated notebook action using this grant alone.
    fn apply(&self, request: &NotebookRequest<'_>) -> Result<NotebookResult>;
}

/// A checked operation, with no raw user turn, provider ID or host path.
pub struct NotebookRequest<'a> {
    action: Action,
    request_id: String,
    cancelled: &'a dyn Fn() -> bool,
}

impl NotebookRequest<'_> {
    /// Global writes are verified user quotes. Session writes are task data.
    /// The title is always populated for a write.
    pub fn action(&self) -> &Action {
        &self.action
    }

    /// Stable receipt key within the selected book, including session identity.
    pub fn request_id(&self) -> &str {
        &self.request_id
    }

    /// Whether the caller abandoned this operation or its deadline elapsed.
    pub fn cancelled(&self) -> bool {
        (self.cancelled)()
    }
}

/// Bounded directory entry. Only literal searches can include an excerpt.
#[derive(Serialize, JsonSchema)]
pub struct PageSummary {
    /// Opaque UUID.
    pub id: String,
    /// One-line page heading.
    pub title: String,
    /// Current optimistic concurrency version.
    pub revision: i64,
    /// Up to 144 characters from a matching page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub excerpt: Option<String>,
}

/// The only response shapes exposed to the model. No backend diagnostics.
#[derive(Serialize, JsonSchema)]
#[serde(untagged)]
pub enum NotebookResult {
    /// Stable ID-ordered page of list or search results.
    Directory {
        /// At most the requested limit.
        pages: Vec<PageSummary>,
        /// Opaque continuation for the same scope and literal query only.
        next_cursor: Option<String>,
    },
    /// A complete page returned by ID.
    Page {
        /// Requested UUID.
        id: String,
        /// Heading.
        title: String,
        /// Markdown body.
        content: String,
        /// Current version.
        revision: i64,
        /// Creation time in RFC 3339.
        created_at: String,
        /// Last modification time in RFC 3339.
        updated_at: String,
    },
    /// Newly created or replaced page.
    Written {
        /// Stable page UUID.
        id: String,
        /// Committed version.
        revision: i64,
    },
    /// Confirmation of revision-checked erasure.
    Deleted {
        /// Removed page UUID.
        deleted: String,
    },
}

fn valid_id(id: &str) -> bool {
    id.len() == 36 && Uuid::parse_str(id).is_ok_and(|id| !id.is_nil())
}

fn valid_cursor(cursor: &Option<String>) -> bool {
    cursor
        .as_ref()
        .is_none_or(|c| !c.is_empty() && c.len() <= 256 && !c.contains(char::is_control) && safe(c))
}

fn valid_title(title: &str) -> bool {
    title.len() <= MAX_TITLE && !title.contains(['\n', '\r']) && safe(title)
}

pub(super) fn valid_timestamp(value: &str) -> bool {
    value.len() <= 64 && chrono::DateTime::parse_from_rfc3339(value).is_ok()
}

impl NotebookResult {
    fn checked(self, action: &Action) -> Result<serde_json::Value> {
        let valid = match (&self, action) {
            (
                Self::Directory { pages, next_cursor },
                Action::List { limit, .. } | Action::Search { limit, .. },
            ) => {
                pages.len() <= limit.unwrap_or(MAX_RESULTS)
                    && valid_cursor(next_cursor)
                    && pages.windows(2).all(|p| p[0].id < p[1].id)
                    && pages.iter().all(|p| {
                        valid_id(&p.id)
                            && p.revision > 0
                            && valid_title(&p.title)
                            && p.excerpt.as_ref().is_none_or(|s| {
                                matches!(action, Action::Search { .. })
                                    && s.chars().take(145).count() <= 144
                                    && safe_fragment(s)
                            })
                    })
            }
            (
                Self::Page {
                    id,
                    title,
                    content,
                    revision,
                    created_at,
                    updated_at,
                },
                Action::Read { id: requested, .. },
            ) => {
                id == requested
                    && *revision > 0
                    && valid_title(title)
                    && content.len() <= MAX_BODY
                    && safe(content)
                    && valid_timestamp(created_at)
                    && valid_timestamp(updated_at)
            }
            (
                Self::Written { id, revision },
                Action::Write {
                    id: requested,
                    expected_revision,
                    ..
                },
            ) => {
                valid_id(id)
                    && requested.as_ref().is_none_or(|old| old == id)
                    && expected_revision.unwrap_or(0).checked_add(1) == Some(*revision)
            }
            (Self::Deleted { deleted }, Action::Delete { id, .. }) => deleted == id,
            _ => false,
        };
        if !valid {
            return Err(Error::Storage);
        }
        serde_json::to_value(self).map_err(|_| Error::Storage)
    }
}

pub(super) fn validated(action: &Action, original: Option<&[String]>) -> Result<Action> {
    match action {
        Action::List { limit, cursor, .. } | Action::Search { limit, cursor, .. } => {
            if !(1..=MAX_RESULTS).contains(&limit.unwrap_or(MAX_RESULTS)) || !valid_cursor(cursor) {
                return Err(Error::Invalid);
            }
            if let Action::Search { query, .. } = action
                && (query.trim().is_empty() || query.len() > 256 || query.contains('\0'))
            {
                return Err(Error::Invalid);
            }
        }
        Action::Read { id, .. } | Action::Delete { id, .. } => {
            if !valid_id(id) {
                return Err(Error::Invalid);
            }
            if matches!(action, Action::Delete{expected_revision,..} if *expected_revision<1) {
                return Err(Error::Invalid);
            }
        }
        Action::Write {
            scope,
            title,
            content,
            id,
            expected_revision,
        } => {
            if content.len() > MAX_BODY
                || title
                    .as_ref()
                    .is_some_and(|v| v.len() > MAX_TITLE || v.contains(['\n', '\r']))
                || id.is_some() != expected_revision.is_some()
                || id.as_ref().is_some_and(|s| !valid_id(s))
                || expected_revision.is_some_and(|r| r < 1)
            {
                return Err(Error::Invalid);
            }
            let heading = title.clone().unwrap_or_else(|| {
                content
                    .trim()
                    .split(['\r', '\n'])
                    .next()
                    .unwrap_or_default()
                    .chars()
                    .take(40)
                    .collect()
            });
            if !valid_title(&heading) || !safe(content) {
                return Err(Error::Source);
            }
            if *scope == Scope::Global
                && let Some(text) = original
                && !text
                    .iter()
                    .any(|t| t.contains(content) && content.contains(&heading) && safe(t))
            {
                return Err(Error::Source);
            }
            return Ok(Action::Write {
                scope: *scope,
                title: Some(heading),
                content: content.clone(),
                id: id.clone(),
                expected_revision: *expected_revision,
            });
        }
    }
    Ok(action.clone())
}

/// Immutable grant selected by the host. The caller supplies permission
/// admission and original user evidence. The store receives only checked data.
#[derive(Clone)]
pub struct Access {
    session: Option<SessionId>,
    persistence: Arc<dyn NotebookPersistence>,
}

/// Whether this grant was bound to a durable session. This neither
/// checks current consent nor accesses the store.
#[must_use]
pub fn session_bound(access: &Access) -> bool {
    access.session.is_some()
}

impl Access {
    /// Bind the principal's store to the real durable session, if available.
    pub fn bind(store: &dyn NotebookStore, session: Option<SessionId>) -> Result<Option<Self>> {
        if session.is_some_and(|id| id.is_nil()) {
            return Err(Error::Session);
        }
        protect(|| {
            Ok(store.bind(session)?.map(|persistence| Self {
                session,
                persistence,
            }))
        })
    }

    /// Execute after authorization with the trusted invocation ID and user text.
    pub fn execute(
        &self,
        action: &Action,
        call: &str,
        original: &[String],
    ) -> Result<serde_json::Value> {
        self.execute_cancellable(action, call, original, || false)
    }

    /// Check scope, provenance, request bounds and result shape for every backend.
    pub fn execute_cancellable(
        &self,
        action: &Action,
        call: &str,
        original: &[String],
        cancelled: impl Fn() -> bool,
    ) -> Result<serde_json::Value> {
        protect(|| {
            if cancelled() {
                return Err(Error::Cancelled);
            }
            if action.scope() == Scope::Session && self.session.is_none() {
                return Err(Error::Session);
            }
            if call.is_empty() || call.len() > 512 {
                return Err(Error::Invalid);
            }
            let request = NotebookRequest {
                action: validated(action, Some(original))?,
                request_id: digest(&[
                    &self.session.map(|id| id.to_string()).unwrap_or_default(),
                    call,
                ]),
                cancelled: &cancelled,
            };
            self.persistence.apply(&request)?.checked(action)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scope_discovery_never_reads_pages_or_grants_access() {
        struct Store;
        impl NotebookStore for Store {
            fn bind(&self, _: Option<SessionId>) -> Result<Option<Arc<dyn NotebookPersistence>>> {
                Ok(Some(Arc::new(Store)))
            }
            fn retire_session(&self, _: SessionId) -> Result<()> {
                panic!("unexpected retirement")
            }
        }
        impl NotebookPersistence for Store {
            fn apply(&self, _: &NotebookRequest<'_>) -> Result<NotebookResult> {
                panic!("unexpected notebook operation")
            }
        }
        for id in [None, Some(SessionId::new_v4())] {
            let grant = Access::bind(&Store, id).expect("bind").expect("enabled");
            assert_eq!(session_bound(&grant), id.is_some());
            if id.is_none() {
                let list = Action::List {
                    scope: Scope::Session,
                    cursor: None,
                    limit: None,
                };
                assert!(matches!(
                    grant.execute(&list, "probe", &[]),
                    Err(Error::Session)
                ));
            }
        }
    }

    #[test]
    fn reject_mismatched_or_unsafe_adapter_output_before_model_delivery() {
        let id = Uuid::new_v4().to_string();
        let read = Action::Read {
            scope: Scope::Global,
            id: id.clone(),
        };
        let page = |page_id: &str, created: &str| NotebookResult::Page {
            id: page_id.to_owned(),
            title: "Report".into(),
            content: "Task in progress".into(),
            revision: 1,
            created_at: created.into(),
            updated_at: "2026-01-02T00:00:00Z".into(),
        };
        let now = "2026-01-01T00:00:00Z";
        assert!(page(&id, now).checked(&read).is_ok());
        for result in [
            page(&Uuid::new_v4().to_string(), now),
            page(&id, "invalid timestamp"),
            NotebookResult::Deleted {
                deleted: id.clone(),
            },
        ] {
            assert!(matches!(result.checked(&read), Err(Error::Storage)));
        }
        let search = Action::Search {
            scope: Scope::Global,
            query: "report".into(),
            limit: Some(1),
            cursor: None,
        };
        let directory = |text: &str, cursor: Option<&str>| NotebookResult::Directory {
            pages: vec![PageSummary {
                id: id.clone(),
                title: "Report".into(),
                revision: 1,
                excerpt: Some(text.to_owned()),
            }],
            next_cursor: cursor.map(str::to_owned),
        };
        assert!(directory("  ", None).checked(&search).is_ok());
        for result in [
            directory("tool_result", None),
            directory("report", Some("<system>")),
            directory(&"字".repeat(145), None),
        ] {
            assert!(matches!(result.checked(&search), Err(Error::Storage)));
        }
    }
}
