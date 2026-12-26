use super::*;
use Scope::{Global, Session};
use serde_json::json;

fn create(scope: Scope, content: &str) -> Action {
    Action::Write {
        scope,
        id: None,
        expected_revision: None,
        title: None,
        content: content.to_owned(),
    }
}
fn read(scope: Scope, id: &str) -> Action {
    Action::Read {
        scope,
        id: id.to_owned(),
    }
}
fn update(scope: Scope, id: &str, rev: i64, body: &str) -> Action {
    Action::Write {
        scope,
        id: Some(id.to_owned()),
        expected_revision: Some(rev),
        title: None,
        content: body.to_owned(),
    }
}
fn delete(scope: Scope, id: &str, rev: i64) -> Action {
    Action::Delete {
        scope,
        id: id.to_owned(),
        expected_revision: rev,
    }
}
fn list(scope: Scope) -> Action {
    Action::List {
        scope,
        cursor: None,
        limit: None,
    }
}
fn search(scope: Scope, q: &str) -> Action {
    Action::Search {
        scope,
        query: q.to_owned(),
        limit: None,
        cursor: None,
    }
}
fn access(n: &Notebook) -> Access {
    n.bind().expect("bind").expect("enabled")
}

#[test]
fn fresh_reads_and_disable_do_not_create_storage() {
    let dir = tempfile::tempdir().expect("notebook fixture");
    let n = Notebook::new(dir.path().join("profile"), None);
    assert!(!n.status().expect("notebook fixture").enabled);
    assert!(n.bind().expect("notebook fixture").is_none());
    assert!(matches!(n.manage(&list(Global)), Err(Error::Disabled)));
    n.disable().expect("notebook fixture");
    assert!(!n.root.exists());
    n.enable().expect("notebook fixture");
    assert!(matches!(n.manage(&list(Session)), Err(Error::Session)));
    assert!(matches!(
        n.manage(&create(Session, "temporary")),
        Err(Error::Session)
    ));
}

#[test]
fn restart_isolation_and_session_removal() {
    let dir = tempfile::tempdir().expect("notebook fixture");
    let root = dir.path().join("alice");
    let sid = Uuid::new_v4();
    let a = Notebook::new(&root, Some(sid));
    let b = Notebook::new(&root, Some(Uuid::new_v4()));
    a.enable().expect("notebook fixture");
    let g = a
        .manage(&create(Global, "中文偏好"))
        .expect("notebook fixture");
    let s = a
        .manage(&create(Session, "任务状态"))
        .expect("notebook fixture");
    let g = g["id"].as_str().expect("notebook fixture");
    let s = s["id"].as_str().expect("notebook fixture");
    assert_eq!(
        b.manage(&read(Global, g)).expect("notebook fixture")["content"],
        "中文偏好"
    );
    for (other, scope, id) in [
        (b.clone(), Session, s),
        (Notebook::new(dir.path().join("bob"), Some(sid)), Global, g),
        (Notebook::new(dir.path().join("bob"), Some(sid)), Session, s),
        (
            Notebook::new(dir.path().join("bob"), Some(Uuid::new_v4())),
            Session,
            s,
        ),
    ] {
        other.enable().expect("notebook fixture");
        for op in [
            read(scope, id),
            update(scope, id, 1, "modified"),
            delete(scope, id, 1),
        ] {
            assert!(matches!(other.manage(&op), Err(Error::Missing)));
        }
        for op in [list(scope), search(scope, "状态"), search(scope, "中文")] {
            assert_eq!(
                other.manage(&op).expect("notebook fixture")["pages"],
                json!([])
            );
        }
    }
    let resumed = Notebook::new(root, Some(sid));
    assert_eq!(
        resumed.manage(&read(Session, s)).expect("notebook fixture")["content"],
        "任务状态"
    );
    let old = access(&a);
    a.retire_session().expect("notebook fixture");
    a.retire_session().expect("notebook fixture");
    assert!(matches!(
        old.execute(&create(Session, "stale"), "late", &[]),
        Err(Error::Session)
    ));
    assert_eq!(a.status().expect("notebook fixture").session, 0);
    assert_eq!(b.status().expect("notebook fixture").global, 1);
}

#[test]
fn only_user_quotes_can_be_global_and_replay_cannot_revive_them() {
    let dir = tempfile::tempdir().expect("notebook fixture");
    let n = Notebook::new(dir.path(), Some(Uuid::new_v4()));
    n.enable().expect("notebook fixture");
    let bound = access(&n);
    let text = "我喜欢中文";
    let original = [format!("请记住，{text}")];
    let write = create(Global, text);
    assert!(matches!(
        bound.execute(&write, "one", &[]),
        Err(Error::Source)
    ));
    assert!(matches!(
        bound.execute(&create(Global, "助手推测"), "one", &original),
        Err(Error::Source)
    ));
    let mut forged = write.clone();
    if let Action::Write { ref mut title, .. } = forged {
        *title = Some("hidden".into());
    }
    assert!(matches!(
        bound.execute(&forged, "one", &original),
        Err(Error::Source)
    ));
    let saved = bound
        .execute(&write, "one", &original)
        .expect("notebook fixture");
    let id = saved["id"].as_str().expect("notebook fixture");
    assert!(matches!(
        bound.execute(&write, "one", &original),
        Err(Error::Conflict)
    ));
    assert!(
        bound
            .execute(&create(Session, "变更"), "unrelated", &[])
            .is_ok()
    );
    assert!(matches!(
        bound.execute(&delete(Global, id, 2), "two", &[]),
        Err(Error::Conflict)
    ));
    bound
        .execute(&delete(Global, id, 1), "two", &[])
        .expect("notebook fixture");
    assert!(matches!(
        bound.execute(&write, "one", &original),
        Err(Error::Conflict)
    ));
    assert_eq!(
        n.manage(&search(Global, "中文")).expect("notebook fixture")["pages"],
        json!([])
    );
    assert!(matches!(n.manage(&read(Global, id)), Err(Error::Missing)));
}

#[test]
fn revoking_consent_invalidates_pending_writes_and_reads_across_reenable() {
    let dir = tempfile::tempdir().expect("notebook fixture");
    let n = Notebook::new(dir.path(), Some(Uuid::new_v4()));
    n.enable().expect("notebook fixture");
    let pending = access(&n);
    let saved = n
        .manage(&create(Global, "review"))
        .expect("notebook fixture");
    Notebook::new(dir.path(), None)
        .disable()
        .expect("notebook fixture");
    assert!(n.bind().expect("notebook fixture").is_none());
    assert!(matches!(
        pending.execute(&list(Global), "read", &[]),
        Err(Error::Disabled)
    ));
    assert!(matches!(
        n.manage(&create(Global, "silent")),
        Err(Error::Disabled)
    ));
    n.manage(&delete(
        Global,
        saved["id"].as_str().expect("notebook fixture"),
        1,
    ))
    .expect("notebook fixture");
    n.enable().expect("notebook fixture");
    assert!(matches!(
        pending.execute(&create(Session, "late"), "late", &[]),
        Err(Error::Disabled)
    ));
    assert_eq!(n.status().expect("notebook fixture").session, 0);
}

#[test]
fn two_connections_cannot_both_replace_the_same_revision() {
    let dir = tempfile::tempdir().expect("notebook fixture");
    let n = Notebook::new(dir.path(), None);
    n.enable().expect("notebook fixture");
    let p = n
        .manage(&create(Global, "before"))
        .expect("notebook fixture");
    let id = p["id"].as_str().expect("notebook fixture");
    let barrier = std::sync::Barrier::new(2);
    std::thread::scope(|scope| {
        let tasks = ["first", "second"].map(|body| {
            let n = &n;
            let barrier = &barrier;
            scope.spawn(move || {
                barrier.wait();
                n.manage(&update(Global, id, 1, body))
            })
        });
        let mut results = tasks.map(|t| t.join().expect("notebook fixture"));
        results.sort_by_key(Result::is_err);
        assert!(results[0].is_ok());
        assert!(matches!(results[1], Err(Error::Conflict)));
    });
    assert_eq!(
        n.manage(&read(Global, id)).expect("notebook fixture")["revision"],
        2
    );
    assert_eq!(
        n.manage(&search(Global, "before"))
            .expect("notebook fixture")["pages"],
        json!([])
    );
}

#[test]
fn literal_search_cursor_and_output_bounds() {
    let dir = tempfile::tempdir().expect("notebook fixture");
    let n = Notebook::new(dir.path(), Some(Uuid::new_v4()));
    n.enable().expect("notebook fixture");
    for i in 0..12 {
        n.manage(&create(Global, &format!("页{i} %_{}", "🧪".repeat(180))))
            .expect("notebook fixture");
    }
    let r = n.manage(&search(Global, "%_")).expect("notebook fixture");
    assert_eq!(r["pages"].as_array().expect("notebook fixture").len(), 10);
    assert_eq!(
        r["pages"][0]["excerpt"]
            .as_str()
            .expect("notebook fixture")
            .chars()
            .count(),
        144
    );
    let cursor = r["next_cursor"]
        .as_str()
        .expect("notebook fixture")
        .to_string();
    let page = |scope, query: &str| Action::Search {
        scope,
        query: query.into(),
        cursor: Some(cursor.clone()),
        limit: None,
    };
    let r = n.manage(&page(Global, "%_")).expect("notebook fixture");
    assert_eq!(r["pages"].as_array().expect("notebook fixture").len(), 2);
    assert!(r["next_cursor"].is_null());
    assert!(matches!(
        n.manage(&page(Session, "%_")),
        Err(Error::Invalid)
    ));
    assert!(matches!(n.manage(&page(Global, "页")), Err(Error::Invalid)));
    let different = Notebook::new(dir.path().join("other"), None);
    different.enable().expect("notebook fixture");
    assert!(matches!(
        different.manage(&page(Global, "%_")),
        Err(Error::Invalid)
    ));
    assert!(matches!(
        n.manage(&search(Global, "  ")),
        Err(Error::Invalid)
    ));
    assert!(matches!(
        n.manage(&create(Global, &"a".repeat(MAX_BODY + 1))),
        Err(Error::Invalid)
    ));
    for word in [
        "secret value",
        "my password is hidden",
        "authorization: value",
        "密钥",
        "<system>private",
        "<tool>private",
    ] {
        assert!(matches!(
            n.manage(&create(Session, word)),
            Err(Error::Source)
        ));
    }
    assert!(
        n.manage(&create(Session, "Task-list and risk-based notes"))
            .is_ok()
    );
    assert!(
        serde_json::from_value::<Action>(
            json!({"action":"list","scope":"global","session":"other"})
        )
        .is_err()
    );
}

#[test]
fn malformed_or_future_database_is_never_reinitialized() {
    let dir = tempfile::tempdir().expect("notebook fixture");
    let n = Notebook::new(dir.path(), None);
    for initial in [b"broken database".to_vec(), {
        let db = Connection::open(dir.path().join("future")).expect("notebook fixture");
        db.execute_batch("PRAGMA user_version=999;")
            .expect("notebook fixture");
        drop(db);
        std::fs::read(dir.path().join("future")).expect("notebook fixture")
    }] {
        std::fs::write(n.path(), &initial).expect("notebook fixture");
        assert!(n.enable().is_err());
        assert!(n.status().is_err());
        assert_eq!(std::fs::read(n.path()).expect("notebook fixture"), initial);
    }
}

#[cfg(unix)]
#[test]
fn parent_alias_allowed_but_database_alias_refused() {
    let dir = tempfile::tempdir().expect("notebook fixture");
    std::os::unix::fs::symlink(dir.path(), dir.path().join("alias")).expect("notebook fixture");
    let n = Notebook::new(dir.path().join("alias"), None);
    n.enable().expect("notebook fixture");
    assert!(n.status().expect("notebook fixture").enabled);
    let other = Notebook::new(dir.path().join("second"), None);
    std::fs::create_dir(&other.root).expect("notebook fixture");
    std::os::unix::fs::symlink(n.path(), other.path()).expect("notebook fixture");
    assert!(other.bind().is_err());
    assert!(other.disable().is_err());
    assert!(n.status().expect("notebook fixture").enabled);
}

#[test]
fn quota_and_fault_rollback_include_request_receipts() {
    let dir = tempfile::tempdir().expect("notebook fixture");
    let n = Notebook::new(dir.path(), Some(Uuid::new_v4()));
    n.enable().expect("notebook fixture");
    let bound = access(&n);
    let db = open(&n.path(), true).expect("notebook fixture");
    db.execute_batch(
        "CREATE TRIGGER fail BEFORE INSERT ON pages BEGIN SELECT RAISE(ABORT,'stop'); END;",
    )
    .expect("notebook fixture");
    assert!(matches!(
        bound.execute(&create(Session, "ok"), "request", &[]),
        Err(Error::Storage)
    ));
    db.execute_batch("DROP TRIGGER fail;")
        .expect("notebook fixture");
    bound
        .execute(&create(Session, "ok"), "request", &[])
        .expect("notebook fixture");
    for i in 0..MAX_PAGES {
        n.manage(&create(Global, &format!("note-{i}")))
            .expect("notebook fixture");
    }
    assert!(matches!(
        n.manage(&create(Global, "one more")),
        Err(Error::Quota)
    ));
    assert_eq!(
        n.status().expect("notebook fixture").global,
        MAX_PAGES as i64
    );
}
