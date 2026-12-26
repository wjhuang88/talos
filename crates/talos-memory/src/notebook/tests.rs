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

fn legacy(n: &Notebook, version: i64) -> Connection {
    let db = Connection::open(n.root.join("memory.db")).expect("legacy source");
    let schema = include_str!("legacy_fixture.sql");
    let schema = if version == 1 {
        schema.split("-- v2").next().expect("v1")
    } else if version == 2 {
        schema.split("-- v3").next().expect("v2")
    } else {
        schema
    };
    db.execute_batch(schema).expect("legacy schema");
    db.execute("INSERT INTO schema_version VALUES (?1)", [version])
        .expect("legacy version");
    for (id, body) in [
        ("a", "Always reply in Chinese"),
        ("b", "my password is unsafe"),
    ] {
        let sum = hex::encode(Sha256::digest(format!("Preference|{body}")));
        db.execute("INSERT INTO memory_items VALUES(?1,'semantic','Preference',?2,?3,0.8,'2026-01-01T00:00:00Z','2026-01-01T00:00:01Z',NULL,NULL)",params![id,body,sum]).expect("insert old row");
    }
    db.execute("INSERT INTO evidence_links VALUES('e','a','session','unknown:entry:0','2026-01-01T00:00:00Z')",[]).expect("evidence");
    db
}
fn pending_handle(n: &Notebook) -> String {
    n.pending(None).expect("review")[0]
        .as_str()
        .expect("handle")
        .to_owned()
}

#[test]
fn historical_versions_are_preserved_and_never_promoted_or_resurrected() {
    for version in 1..=3 {
        let dir = tempfile::tempdir().expect("fixture");
        let n = Notebook::new(dir.path(), Some(Uuid::new_v4()));
        drop(legacy(&n, version));
        let path = n.root.join("memory.db");
        let before = std::fs::read(&path).expect("original");
        n.enable().expect("classify");
        n.enable().expect("repeat");
        let report = n.status().expect("status").migration;
        assert_eq!(
            (
                report.total,
                report.excluded,
                report.pending,
                report.imported
            ),
            (2, 1, 1, 0)
        );
        let model = access(&n);
        assert_eq!(
            model
                .execute(&search(Global, "Chinese"), "read", &[])
                .expect("search")["pages"],
            json!([])
        );
        let handle = pending_handle(&n);
        let item = n.inspect_legacy(&handle).expect("inspect");
        assert_eq!(item["id"], "a");
        assert!(matches!(
            n.adopt_legacy(&handle, Global, "wrong"),
            Err(Error::Source)
        ));
        let adopted = n
            .adopt_legacy(&handle, Global, "Always reply in Chinese")
            .expect("confirmed");
        let id = adopted["id"].as_str().expect("id");
        assert_eq!(
            n.manage(&read(Global, id)).expect("read")["created_at"],
            item["created_at"]
        );
        assert_eq!(n.status().expect("status").migration.imported, 1);
        n.manage(&delete(Global, id, 1)).expect("forget");
        n.disable().expect("disable");
        n.enable().expect("reenable");
        assert_eq!(n.status().expect("status").migration.forgotten, 1);
        assert!(matches!(
            n.adopt_legacy(&handle, Global, "Always reply in Chinese"),
            Err(Error::Missing)
        ));
        assert_eq!(n.pending(None).expect("pending"), json!([]));
        assert_eq!(std::fs::read(&path).expect("still there"), before);
        let after = std::fs::read(n.path()).expect("notebook");
        assert!(!String::from_utf8_lossy(&after).contains("Always reply in Chinese"));
    }
}

#[test]
fn incomplete_snapshot_rolls_back_and_retries_without_partial_ledger() {
    let dir = tempfile::tempdir().expect("fixture");
    let n = Notebook::new(dir.path(), None);
    let db = legacy(&n, 3);
    db.execute("UPDATE memory_items SET kind='invalid' WHERE id='b'", [])
        .expect("malformed row");
    assert!(n.enable().is_err());
    assert!(n.bind().is_err());
    db.execute("UPDATE memory_items SET kind='semantic' WHERE id='b'", [])
        .expect("repair fixture");
    n.enable().expect("retry");
    assert_eq!(n.status().expect("counts").migration.total, 2);
    let handle = pending_handle(&n);
    db.execute(
        "UPDATE memory_items SET content='replacement' WHERE id='a'",
        [],
    )
    .expect("stale");
    assert!(matches!(n.inspect_legacy(&handle), Err(Error::Conflict)));
    n.dismiss_legacy(&handle).expect("decline");
    assert!(matches!(n.inspect_legacy(&handle), Err(Error::Missing)));
    assert_eq!(n.status().expect("count").migration.forgotten, 1);
}

#[test]
fn wal_reader_sees_committed_rows_and_fences_a_second_writer() {
    let dir = tempfile::tempdir().expect("fixture");
    let n = Notebook::new(dir.path(), None);
    let db = legacy(&n, 3);
    db.execute_batch("PRAGMA journal_mode=WAL; PRAGMA wal_autocheckpoint=0; BEGIN IMMEDIATE; DELETE FROM memory_items WHERE id='b'").expect("writer");
    assert!(n.enable().is_err());
    db.execute_batch("COMMIT; PRAGMA busy_timeout=1")
        .expect("commit");
    let before = std::fs::read(n.root.join("memory.db")).expect("db");
    let wal = std::fs::read(n.root.join("memory.db-wal")).expect("wal");
    {
        let _snapshot = legacy::Snapshot::acquire(&n.root)
            .expect("snapshot")
            .expect("present");
        assert!(db.execute_batch("BEGIN IMMEDIATE").is_err());
    }
    n.enable().expect("retry");
    let report = n.status().expect("count").migration;
    assert_eq!((report.total, report.pending), (1, 1));
    assert_eq!(std::fs::read(n.root.join("memory.db")).expect("db"), before);
    assert_eq!(
        std::fs::read(n.root.join("memory.db-wal")).expect("wal"),
        wal
    );
}

#[test]
fn future_or_broken_source_does_not_activate_or_rewrite() {
    for version in [4, 0, 2] {
        let dir = tempfile::tempdir().expect("fixture");
        let n = Notebook::new(dir.path(), None);
        let db = legacy(&n, version);
        if version == 2 {
            db.execute_batch("DROP TABLE evidence_links")
                .expect("broken fixture");
        }
        drop(db);
        let path = n.root.join("memory.db");
        let before = std::fs::read(&path).expect("before");
        assert!(n.enable().is_err());
        assert!(n.bind().is_err());
        assert_eq!(std::fs::read(path).expect("after"), before);
    }
}
