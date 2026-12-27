//! Independent one-page-per-book test store. No Talos imports beyond the SDK.
//! The one-page quota makes this deliberately smaller than a production store.
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use talos_runtime::{
    AgentEvent, LanguageModel, Message, PermissionDecision, PermissionRule, ProviderResult,
    Receiver, RuntimeBuilder, RuntimeTurnCompletionStatus, collect_until_turn_completed,
    notebook::{
        self, Action, Error, MAX_RECEIPTS, NotebookPersistence, NotebookRequest, NotebookResult,
        NotebookStore, PageSummary, Scope, SessionId,
    },
};

use crate::provider::FixtureProvider;

struct Page {
    id: String,
    title: String,
    body: String,
    revision: i64,
}

type Book = Option<SessionId>;

#[derive(Default)]
struct State {
    consent: Option<u64>,
    retired: HashSet<SessionId>,
    pages: HashMap<Book, Page>,
    receipts: HashSet<(Book, String)>,
    calls: usize,
}

#[derive(Clone, Default)]
struct Store(Arc<Mutex<State>>);

struct Grant {
    store: Store,
    epoch: u64,
    session: Book,
}

impl NotebookStore for Store {
    fn bind(&self, session: Book) -> Result<Option<Arc<dyn NotebookPersistence>>, Error> {
        let state = self.0.lock().map_err(|_| Error::Storage)?;
        Ok(state.consent.map(|epoch| {
            Arc::new(Grant {
                store: self.clone(),
                epoch,
                session,
            }) as Arc<dyn NotebookPersistence>
        }))
    }

    fn retire_session(&self, id: SessionId) -> Result<(), Error> {
        let mut state = self.0.lock().map_err(|_| Error::Storage)?;
        state.retired.insert(id);
        state.pages.remove(&Some(id));
        state.receipts.retain(|(book, _)| *book != Some(id));
        Ok(())
    }
}

impl NotebookPersistence for Grant {
    fn apply(&self, request: &NotebookRequest<'_>) -> Result<NotebookResult, Error> {
        let mut state = self.store.0.lock().map_err(|_| Error::Storage)?;
        state.calls += 1;
        if state.consent != Some(self.epoch) {
            return Err(Error::Disabled);
        }
        if self.session.is_some_and(|id| state.retired.contains(&id)) {
            return Err(Error::Session);
        }
        let action = request.action();
        let book = match action.scope() {
            Scope::Session => Some(self.session.ok_or(Error::Session)?),
            Scope::Global => None,
        };
        let key = (book, request.request_id().to_owned());
        if action.mutates() {
            if state.receipts.contains(&key) {
                return Err(Error::Conflict);
            }
            if state
                .receipts
                .iter()
                .filter(|(scope, _)| *scope == book)
                .count()
                >= MAX_RECEIPTS
            {
                return Err(Error::Quota);
            }
        }
        let current = state.pages.get(&book);
        let find = |id: &str| current.filter(|p| p.id == id).ok_or(Error::Missing);
        let result = match action {
            Action::Write {
                id,
                expected_revision,
                content,
                title,
                ..
            } => {
                let (id, revision) = match id {
                    None if current.is_none() => (SessionId::new_v4().to_string(), 1),
                    None => return Err(Error::Quota),
                    Some(id) if Some(find(id)?.revision) == *expected_revision => (
                        id.clone(),
                        find(id)?.revision.checked_add(1).ok_or(Error::Conflict)?,
                    ),
                    _ => return Err(Error::Conflict),
                };
                let title = title.clone().ok_or(Error::Invalid)?;
                if request.cancelled() {
                    return Err(Error::Cancelled);
                }
                state.pages.insert(
                    book,
                    Page {
                        id: id.clone(),
                        title,
                        body: content.clone(),
                        revision,
                    },
                );
                NotebookResult::Written { id, revision }
            }
            Action::Delete {
                id,
                expected_revision,
                ..
            } => {
                if find(id)?.revision != *expected_revision {
                    return Err(Error::Conflict);
                }
                if request.cancelled() {
                    return Err(Error::Cancelled);
                }
                state.pages.remove(&book);
                NotebookResult::Deleted {
                    deleted: id.clone(),
                }
            }
            Action::Read { id, .. } => {
                let p = find(id)?;
                NotebookResult::Page {
                    id: id.clone(),
                    title: p.title.clone(),
                    content: p.body.clone(),
                    revision: p.revision,
                    created_at: "2026-01-01T00:00:00Z".into(),
                    updated_at: "2026-01-02T00:00:00Z".into(),
                }
            }
            Action::List { cursor, .. } | Action::Search { cursor, .. } => {
                if cursor.is_some() {
                    return Err(Error::Invalid);
                }
                let pages = current
                    .into_iter()
                    .filter(|p| match action {
                        Action::Search { query, .. } => {
                            let needle = query.to_ascii_lowercase();
                            p.body.to_ascii_lowercase().contains(&needle)
                                || p.title.to_ascii_lowercase().contains(&needle)
                        }
                        _ => true,
                    })
                    .map(|p| PageSummary {
                        id: p.id.clone(),
                        title: p.title.clone(),
                        revision: p.revision,
                        excerpt: matches!(action, Action::Search { .. })
                            .then(|| p.body.chars().take(144).collect()),
                    })
                    .collect();
                NotebookResult::Directory {
                    pages,
                    next_cursor: None,
                }
            }
        };
        if action.mutates() {
            state.receipts.insert(key);
        }
        Ok(result)
    }
}

struct Probe {
    model: FixtureProvider,
    result: Mutex<Option<String>>,
}

#[async_trait::async_trait]
impl LanguageModel for Probe {
    async fn stream(&self, messages: &[Message]) -> ProviderResult<Receiver<AgentEvent>> {
        if let Some(Message::Tool { result }) = messages.last() {
            *self.result.lock().expect("capture") = Some(result.content.clone());
        }
        self.model.stream(messages).await
    }
}

pub(crate) async fn verify() -> anyhow::Result<()> {
    let home = tempfile::tempdir()?;
    let store = Arc::new(Store::default());
    let sessions = notebook::session_manager(home.path(), store.clone())?;
    let run = async |name: Option<&str>,
                     input: Value,
                     decision: PermissionDecision|
           -> anyhow::Result<String> {
        let probe = Arc::new(Probe {
            model: FixtureProvider::new()
                .with_tool_call("memory", input)
                .with_response("ok"),
            result: Mutex::default(),
        });
        let mut builder = RuntimeBuilder::new()
            .workspace_root(home.path())
            .notebook_store(store.clone())
            .provider(probe.clone())
            .permission_rule(PermissionRule::new("memory", None, decision));
        if let Some(name) = name {
            builder = builder.durable_session(sessions.create_or_open_session(name)?);
        }
        let mut runtime = builder.build_async().await?;
        runtime.submit("I prefer green. I prefer purple.").await?;
        assert!(matches!(
            collect_until_turn_completed(&mut runtime).await,
            Some(RuntimeTurnCompletionStatus::Success { .. })
        ));
        runtime.shutdown().await?;
        Ok(probe
            .result
            .lock()
            .expect("capture")
            .take()
            .unwrap_or_default())
    };
    let ok = async |name, input| -> anyhow::Result<Value> {
        let response = run(Some(name), input, PermissionDecision::Allow).await?;
        let result: Value = serde_json::from_str(&response)
            .unwrap_or_else(|_| panic!("expected notebook response, received {response}"));
        assert!(result["untrusted_notebook_data"].is_object());
        Ok(result["untrusted_notebook_data"].clone())
    };
    let write = json!({"scope":"global","action":"write","content":"I prefer green."});
    let task = json!({"scope":"session","action":"write","content":"current task state"});
    let list = json!({"scope":"session","action":"list"});
    use PermissionDecision::Allow;
    // Opt-in is explicit. A missing session or bad evidence cannot reach the backend.
    run(None, write.clone(), Allow).await?;
    store.0.lock().expect("state").consent = Some(1);
    run(None, task.clone(), Allow).await?;
    run(
        None,
        json!({"scope":"global","action":"write","content":"inferred"}),
        Allow,
    )
    .await?;
    run(None, write.clone(), PermissionDecision::Deny("test".into())).await?;
    assert_eq!(store.0.lock().expect("state").calls, 0);
    let page = ok("one", write).await?;
    let id = &page["id"];
    let read = json!({"scope":"global","action":"read","id":id});
    assert_eq!(ok("two", read.clone()).await?["content"], "I prefer green.");
    let update = json!({"scope":"global","action":"write","id":id,"expected_revision":1,"content":"I prefer purple."});
    assert_eq!(ok("two", update.clone()).await?["revision"], 2);
    assert!(
        run(Some("one"), update, Allow)
            .await?
            .contains("stale revision")
    );
    assert_eq!(
        ok("one", read.clone()).await?["content"],
        "I prefer purple."
    );
    ok("one", task).await?;
    let owner = sessions.create_or_open_session("one")?;
    let key = notebook::session_key(&owner)?;
    {
        let state = store.0.lock().expect("owner inspection");
        assert_eq!(state.pages[&Some(key)].body, "current task state");
        assert_eq!(state.pages[&None].body, "I prefer purple.");
    }
    let grant = notebook::Access::bind(store.as_ref(), Some(key))?.expect("active");
    let listing = Action::List {
        scope: Scope::Session,
        cursor: None,
        limit: None,
    };
    assert_eq!(
        grant.execute(&listing, "before", &[])?["pages"]
            .as_array()
            .expect("list")
            .len(),
        1
    );
    assert_eq!(ok("two", list.clone()).await?["pages"], json!([]));
    let matches = ok(
        "one",
        json!({"scope":"session","action":"search","query":"TaSk"}),
    )
    .await?;
    assert_eq!(matches["pages"][0]["excerpt"], "current task state");
    let reopened = sessions.create_or_open_session("one")?;
    assert_eq!(notebook::session_key(&reopened)?, key);
    reopened.delete()?;
    assert!(matches!(
        grant.execute(&listing, "after", &[]),
        Err(Error::Session)
    ));
    assert!(store.0.lock().expect("state").retired.contains(&key));
    assert_eq!(store.0.lock().expect("state").pages.len(), 1);
    assert_ne!(
        notebook::session_key(&sessions.create_or_open_session("one")?)?,
        key
    );
    assert_eq!(ok("one", list).await?["pages"], json!([]));
    let deletion = json!({"scope":"global","action":"delete","id":id,"expected_revision":2});
    assert_eq!(ok("two", deletion).await?["deleted"], *id);
    assert!(
        run(Some("one"), read, Allow)
            .await?
            .contains("page not found")
    );
    assert!(store.0.lock().expect("state").pages.is_empty());
    let old = notebook::Access::bind(store.as_ref(), None)?.expect("active");
    let quote = "I prefer green.".to_owned();
    let write: Action = serde_json::from_value(json!({
        "action":"write","scope":"global","content":quote
    }))?;
    let execute = |grant: &notebook::Access| {
        grant.execute(&write, "same-mutation", std::slice::from_ref(&quote))
    };
    store.0.lock().expect("state").consent = None;
    assert!(matches!(execute(&old), Err(Error::Disabled)));
    assert!(notebook::Access::bind(store.as_ref(), None)?.is_none());
    store.0.lock().expect("state").consent = Some(2);
    assert!(matches!(execute(&old), Err(Error::Disabled)));
    let fresh = notebook::Access::bind(store.as_ref(), None)?.expect("new consent");
    assert!(matches!(
        fresh.execute_cancellable(
            &write,
            "same-mutation",
            std::slice::from_ref(&quote),
            || true
        ),
        Err(Error::Cancelled)
    ));
    let created = execute(&fresh)?;
    assert_eq!(created["revision"], 1);
    assert!(matches!(execute(&fresh), Err(Error::Conflict)));
    {
        let mut state = store.0.lock().expect("fixture");
        let occupied = state
            .receipts
            .iter()
            .filter(|(book, _)| book.is_none())
            .count();
        state
            .receipts
            .extend((occupied..MAX_RECEIPTS).map(|i| (None, format!("fixture-{i}"))));
    }
    assert!(matches!(execute(&fresh), Err(Error::Conflict)));
    // Replacing this page needs no extra page slot. Only the receipt
    // ceiling can return Quota for this otherwise valid revision.
    let revised = "I prefer purple.".to_owned();
    let replace: Action = serde_json::from_value(json!({
        "action":"write","scope":"global","content":revised,
        "id":created["id"],"expected_revision":1
    }))?;
    let replace_once = || fresh.execute(&replace, "new-at-limit", std::slice::from_ref(&revised));
    assert!(matches!(replace_once(), Err(Error::Quota)));
    {
        let mut state = store.0.lock().expect("fixture");
        assert_eq!(state.pages.len(), 1);
        assert_eq!(state.pages[&None].revision, 1);
        assert_eq!(state.pages[&None].body, quote);
        assert_eq!(
            state
                .receipts
                .iter()
                .filter(|(book, _)| book.is_none())
                .count(),
            MAX_RECEIPTS
        );
        // Free one synthetic receipt and retry the exact request.
        assert!(
            state
                .receipts
                .remove(&(None, format!("fixture-{}", MAX_RECEIPTS - 1)))
        );
    }
    assert_eq!(replace_once()?["revision"], 2);
    assert_eq!(store.0.lock().expect("state").pages[&None].body, revised);
    assert!(matches!(replace_once(), Err(Error::Conflict)));
    assert!(!home.path().join("notebook.db").exists());
    println!("replacement notebook passed through SDK-only tool dispatch");
    Ok(())
}
