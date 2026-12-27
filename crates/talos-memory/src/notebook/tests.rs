use super::sqlite::*;
use super::*;
use Scope::{Global, Session};
use serde_json::json;
use sha2::{Digest, Sha256};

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
fn deletion_before_consent_or_after_a_failed_migration_fences_the_session() {
    for failed in [false, true] {
        let dir = tempfile::tempdir().expect("private profile");
        let retired = Notebook::new(dir.path(), Some(Uuid::new_v4()));
        let active = Notebook::new(dir.path(), Some(Uuid::new_v4()));
        let source = legacy(&active, 3);
        if failed {
            source
                .execute_batch("UPDATE schema_version SET version=99")
                .expect("unsupported source");
            assert!(active.enable().is_err());
        }
        retired.retire_session().expect("retire without migration");
        retired.retire_session().expect("idempotent cleanup");
        let status = active.status().expect("inactive");
        assert!(!status.enabled);
        assert_eq!(status.migration.total, 0);
        assert!(active.bind().expect("no grant").is_none());
        source
            .execute_batch("UPDATE schema_version SET version=3")
            .expect("repair");
        active.enable().expect("activate");
        assert_eq!(active.status().expect("status").migration.total, 2);
        assert!(matches!(
            access(&retired).execute(&create(Session, "late"), "call", &[]),
            Err(Error::Session)
        ));
        active
            .manage(&create(Session, "new session"))
            .expect("active");
    }
}

#[test]
fn first_enable_and_session_retirement_serialize() {
    let dir = tempfile::tempdir().expect("private profile");
    let notes = Notebook::new(dir.path(), Some(Uuid::new_v4()));
    let start = std::sync::Barrier::new(2);
    std::thread::scope(|threads| {
        threads.spawn(|| {
            start.wait();
            notes.enable().expect("first enable");
        });
        start.wait();
        notes.retire_session().expect("retire");
    });
    assert!(notes.status().expect("status").enabled);
    assert!(matches!(
        notes.manage(&create(Session, "late")),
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
    for initial in [Vec::new(), b"broken database".to_vec(), {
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
fn full_receipt_book_distinguishes_replay_from_new_mutation() {
    let dir = tempfile::tempdir().expect("profile");
    let n = Notebook::new(dir.path(), Some(Uuid::new_v4()));
    n.enable().expect("enable");
    let grant = access(&n);
    let write = create(Session, "first");
    grant.execute(&write, "same", &[]).expect("first request");
    let db = open(&n.path(), true).expect("database");
    let book = n.book(Session).expect("session book");
    db.execute(
        "WITH RECURSIVE seq(i) AS (VALUES(1) UNION ALL SELECT i+1 FROM seq WHERE i<99999)
         INSERT INTO requests(book,request) SELECT ?1,printf('test-%d',i) FROM seq",
        [&book],
    )
    .expect("fill receipt quota");
    assert!(matches!(
        grant.execute(&write, "same", &[]),
        Err(Error::Conflict)
    ));
    assert!(matches!(
        grant.execute(&create(Session, "second"), "new", &[]),
        Err(Error::Quota)
    ));
    let count: i64 = db
        .query_row(
            "SELECT count(*) FROM requests WHERE book=?1",
            [&book],
            |r| r.get(0),
        )
        .expect("count receipts");
    assert_eq!(count, 100_000);
    assert_eq!(n.status().expect("status").session, 1);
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
        assert!(matches!(
            n.enable_with_legacy_access(false),
            Err(Error::LegacyDenied)
        ));
        assert!(!n.status().expect("unclassified").enabled);
        assert_eq!(std::fs::read(&path).expect("unopened"), before);
        n.enable().expect("classify");
        n.disable().expect("disable");
        n.enable_with_legacy_access(false).expect("reactivate");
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
    assert!(n.bind().expect("inactive after rollback").is_none());
    assert_eq!(n.status().expect("no partial ledger").migration.total, 0);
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
fn detached_legacy_sidecars_cannot_mark_classification_complete() {
    for name in ["memory.db-journal", "memory.db-wal", "memory.db-shm"] {
        let dir = tempfile::tempdir().expect("profile");
        let n = Notebook::new(dir.path(), None);
        let sidecar = dir.path().join(name);
        std::fs::write(&sidecar, b"detached").expect("sidecar");
        assert!(matches!(n.enable(), Err(Error::Storage)));
        assert!(!n.status().expect("inactive").enabled);
        assert_eq!(std::fs::read(&sidecar).expect("preserved"), b"detached");
        std::fs::rename(&sidecar, dir.path().join("offline")).expect("set fixture aside");
        drop(legacy(&n, 3));
        n.enable().expect("retry with intact source");
        assert_eq!(n.status().expect("classified").migration.total, 2);
    }
}

#[test]
fn hot_legacy_journal_requires_separate_recovery_before_enable() {
    const PROFILE: &str = "TALOS_NOTEBOOK_TEST_HOT_SOURCE_PROFILE";
    if let Some(root) = std::env::var_os(PROFILE) {
        let n = Notebook::new(root, None);
        assert!(n.root.join("synthetic-fixture").is_file());
        let db = Connection::open(n.legacy_path()).expect("old writer");
        db.execute_batch(
            "PRAGMA journal_mode=DELETE; PRAGMA synchronous=FULL; BEGIN IMMEDIATE;
             UPDATE memory_items SET content='uncommitted' WHERE id='a';",
        )
        .expect("dirty source");
        db.cache_flush().expect("spill uncommitted page to disk");
        std::process::exit(74);
    }
    let dir = tempfile::tempdir().expect("profile");
    let n = Notebook::new(dir.path(), None);
    std::fs::write(dir.path().join("synthetic-fixture"), b"").expect("marker");
    drop(legacy(&n, 3));
    let original = std::fs::read(n.legacy_path()).expect("clean source");
    let child = std::process::Command::new(std::env::current_exe().expect("test exe"))
        .env(PROFILE, dir.path())
        .args([
            "--exact",
            "notebook::tests::hot_legacy_journal_requires_separate_recovery_before_enable",
        ])
        .output()
        .expect("child");
    assert_eq!(child.status.code(), Some(74));
    let journal = dir.path().join("memory.db-journal");
    let dirty = std::fs::read(n.legacy_path()).expect("spilled source");
    let rollback = std::fs::read(&journal).expect("rollback journal");
    assert_ne!(dirty, original);
    assert!(rollback.len() > 512 && rollback[0] != 0);
    assert!(n.enable().is_err(), "migration must not recover the source");
    let status = n.status().expect("inactive");
    assert!(!status.enabled);
    assert_eq!(status.migration.total, 0);
    assert_eq!(std::fs::read(n.legacy_path()).expect("source"), dirty);
    assert_eq!(std::fs::read(&journal).expect("journal"), rollback);
    // Simulate separately authorized SQLite recovery on the disposable fixture.
    Connection::open(n.legacy_path())
        .expect("fixture recovery")
        .execute_batch("BEGIN IMMEDIATE; ROLLBACK;")
        .expect("recover");
    assert_eq!(std::fs::read(n.legacy_path()).expect("recovered"), original);
    n.enable().expect("retry");
    assert_eq!(n.status().expect("classified").migration.total, 2);
}

#[test]
fn interrupted_classification_retries_without_losing_retirement() {
    const PROFILE: &str = "TALOS_NOTEBOOK_TEST_INTERRUPTED_PROFILE";
    if let Some(root) = std::env::var_os(PROFILE) {
        let n = Notebook::new(root, None);
        assert!(n.root.join("synthetic-fixture").is_file());
        let mut db = open(&n.path(), true).expect("inactive destination");
        db.execute_batch("PRAGMA cache_size=1; PRAGMA cache_spill=ON;")
            .expect("allow dirty pages to spill");
        let tx = db
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .expect("begin classification");
        let snapshot = legacy::Snapshot::acquire(&n.legacy_path(), true)
            .expect("snapshot")
            .expect("source");
        snapshot.reconcile(&tx).expect("stage ledger");
        assert_eq!(legacy::counts(&tx).expect("staged count").total, 2);
        tx.execute("UPDATE consent SET classified=1,epoch='uncommitted'", [])
            .expect("stage activation");
        // Exit without running SQLite or Rust destructors, before COMMIT.
        std::process::exit(73);
    }
    let dir = tempfile::tempdir().expect("profile");
    let n = Notebook::new(dir.path(), Some(Uuid::new_v4()));
    std::fs::write(dir.path().join("synthetic-fixture"), b"").expect("marker");
    drop(legacy(&n, 3));
    let original = std::fs::read(n.legacy_path()).expect("source");
    n.retire_session().expect("fence session before migration");
    let child = std::process::Command::new(std::env::current_exe().expect("test exe"))
        .env(PROFILE, dir.path())
        .args([
            "--exact",
            "notebook::tests::interrupted_classification_retries_without_losing_retirement",
        ])
        .output()
        .expect("child");
    assert_eq!(child.status.code(), Some(73));
    // Reopen with a writer to let SQLite recover any hot rollback journal.
    assert!(matches!(
        n.enable_with_legacy_access(false),
        Err(Error::LegacyDenied)
    ));
    let inactive = n.status().expect("recovered");
    assert!(!inactive.enabled);
    assert_eq!(inactive.migration.total, 0);
    n.enable().expect("retry");
    n.enable().expect("idempotent retry");
    assert_eq!(n.status().expect("classified once").migration.total, 2);
    assert!(matches!(
        n.manage(&create(Session, "retired")),
        Err(Error::Session)
    ));
    assert_eq!(std::fs::read(n.legacy_path()).expect("preserved"), original);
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
        let _snapshot = legacy::Snapshot::acquire(&n.legacy_path(), true)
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
#[cfg(unix)]
fn replacing_a_legacy_source_invalidates_the_reservation_and_reader() {
    for during_open in [true, false] {
        let dir = tempfile::tempdir().expect("profile");
        let notes = Notebook::new(dir.path(), None);
        drop(legacy(&notes, 3));
        let path = dir.path().join("memory.db");
        let replace = || {
            std::fs::rename(&path, dir.path().join("archive")).expect("move original");
            drop(legacy(&notes, 3));
        };
        if during_open {
            let guard = open(&path, true).expect("reserve");
            guard
                .execute_batch("BEGIN IMMEDIATE; PRAGMA query_only=ON")
                .expect("lock");
            replace();
            assert!(matches!(
                legacy::Snapshot::from_reservation(&path, guard),
                Err(Error::Conflict)
            ));
        } else {
            let snapshot = legacy::Snapshot::acquire(&notes.legacy_path(), true)
                .expect("acquire")
                .expect("present");
            replace();
            assert!(matches!(snapshot.verify(), Err(Error::Conflict)));
        }
    }
}

#[test]
#[cfg(windows)]
fn windows_legacy_snapshot_holds_the_source_in_place_until_drop() {
    let dir = tempfile::tempdir().expect("profile");
    let notes = Notebook::new(dir.path(), None);
    drop(legacy(&notes, 3));
    let path = notes.legacy_path();
    let archive = dir.path().join("archive");
    let snapshot = legacy::Snapshot::acquire(&path, true)
        .expect("snapshot")
        .expect("source");
    assert!(std::fs::rename(&path, &archive).is_err());
    snapshot.verify().expect("source retained");
    drop(snapshot);
    std::fs::rename(&path, &archive).expect("released after inspection");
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
        assert!(n.bind().expect("inactive after rollback").is_none());
        assert_eq!(n.status().expect("no partial ledger").migration.total, 0);
        assert_eq!(std::fs::read(path).expect("after"), before);
    }
}

#[test]
fn no_credentials_role_markup_or_hidden_data_in_titles_bodies_or_source() {
    let dir = tempfile::tempdir().expect("profile");
    let n = Notebook::new(dir.path(), Some(Uuid::new_v4()));
    n.enable().expect("enable");
    let grant = access(&n);
    for sample in [
        "password is red",
        "TOKEN=orange",
        "x-api-key: example",
        "密钥",
        "secret",
        "credential",
        "Bearer sample",
        "sk-proj-example",
        "<system>internal",
        "<tool_result>private",
        "developer message",
        "-----BEGIN",
        "refresh_token=none",
    ] {
        for scope in [Session, Global] {
            let mut entry = create(scope, "ordinary");
            if let Action::Write { title, .. } = &mut entry {
                *title = Some(sample.into());
            }
            assert!(matches!(n.manage(&entry), Err(Error::Source)));
            assert!(matches!(
                n.manage(&create(scope, sample)),
                Err(Error::Source)
            ));
        }
        assert!(matches!(
            grant.execute(
                &create(Global, "ordinary"),
                "call",
                &[format!("ordinary {sample}")]
            ),
            Err(Error::Source)
        ));
    }
    assert!(
        n.manage(&create(Session, "task-focused disk-based risk-assessment"))
            .is_ok()
    );
    assert_eq!(n.status().expect("counts").global, 0);
}

#[test]
fn provider_schema_has_no_identity_selectors_and_decoder_rejects_extra_fields() {
    let schema = parameters();
    assert_eq!(
        schema["properties"]["action"]["enum"]
            .as_array()
            .expect("actions")
            .len(),
        5
    );
    assert_eq!(
        schema["properties"]["scope"]["enum"],
        json!(["global", "session"])
    );
    for key in [
        "session_id",
        "profile",
        "path",
        "principal",
        "source",
        "content",
        "sql",
    ] {
        let mut query = json!({"action":"list","scope":"global"});
        query[key] = "untrusted".into();
        assert!(serde_json::from_value::<Action>(query).is_err(), "{key}");
    }
}

#[test]
fn identical_provider_ids_in_distinct_durable_sessions_do_not_collide() {
    let dir = tempfile::tempdir().expect("profile");
    for text in ["Prefer blue", "Prefer green"] {
        let n = Notebook::new(dir.path(), Some(Uuid::new_v4()));
        n.enable().expect("opt in");
        access(&n)
            .execute(&create(Global, text), "call-1", &[text.into()])
            .expect("different sessions");
    }
    assert_eq!(
        Notebook::new(dir.path(), None)
            .status()
            .expect("status")
            .global,
        2
    );
}

#[test]
fn cancellation_just_before_commit_rolls_back_page_and_receipt() {
    let dir = tempfile::tempdir().expect("profile");
    let n = Notebook::new(dir.path(), Some(Uuid::new_v4()));
    n.enable().expect("enable");
    let a = access(&n);
    let write = create(Session, "staged task");
    let staged = std::cell::Cell::new(false);
    assert!(matches!(
        a.execute_cancellable(&write, "retry", &[], || staged.replace(true)),
        Err(Error::Cancelled)
    ));
    assert_eq!(n.status().expect("counts").session, 0);
    a.execute(&write, "retry", &[])
        .expect("retry uncommitted invocation");
    assert_eq!(n.status().expect("counts").session, 1);
}

#[test]
fn separate_process_revocation_and_reenable_invalidates_stale_grant() {
    const PROFILE: &str = "TALOS_NOTEBOOK_TEST_REVOCATION_PROFILE";
    if let Some(path) = std::env::var_os(PROFILE) {
        let n = Notebook::new(path, None);
        assert!(n.root.join("synthetic-fixture").is_file());
        n.disable().expect("revoke");
        n.enable().expect("reenable");
        return;
    }
    let dir = tempfile::tempdir().expect("profile");
    let n = Notebook::new(dir.path(), Some(Uuid::new_v4()));
    std::fs::write(dir.path().join("synthetic-fixture"), b"").expect("fixture");
    n.enable().expect("enable");
    let old = access(&n);
    let result = std::process::Command::new(std::env::current_exe().expect("test exe"))
        .env(PROFILE, dir.path())
        .args([
            "--exact",
            "notebook::tests::separate_process_revocation_and_reenable_invalidates_stale_grant",
        ])
        .output()
        .expect("child");
    assert!(result.status.success());
    assert!(matches!(
        old.execute(&create(Session, "forbidden"), "old", &[]),
        Err(Error::Disabled)
    ));
    assert_eq!(n.status().expect("count").session, 0);
}

#[test]
fn restoring_an_offline_legacy_backup_never_reopens_a_forgotten_mapping() {
    for adopted in [false, true] {
        let dir = tempfile::tempdir().expect("fixture");
        let n = Notebook::new(dir.path(), Some(Uuid::new_v4()));
        drop(legacy(&n, 3));
        let path = dir.path().join("memory.db");
        let backup = std::fs::read(&path).expect("closed source");
        n.enable().expect("classify");
        let handle = pending_handle(&n);
        if adopted {
            let page = n
                .adopt_legacy(&handle, Session, "Always reply in Chinese")
                .expect("adopt");
            let id = page["id"].as_str().expect("id");
            n.manage(&update(Session, id, 1, "Replacement only"))
                .expect("revise");
            assert_eq!(n.status().expect("status").migration.forgotten, 1);
            n.retire_session().expect("delete session");
        } else {
            n.dismiss_legacy(&handle).expect("dismiss");
        }
        n.disable().expect("revoke");
        std::fs::write(&path, &backup).expect("restore offline legacy copy");
        let reopened = Notebook::new(dir.path(), Some(Uuid::new_v4()));
        reopened.enable().expect("reopen");
        let status = reopened.status().expect("status");
        assert_eq!(
            (status.global, status.session, status.migration.forgotten),
            (0, 0, 1)
        );
        assert_eq!(reopened.pending(None).expect("review"), json!([]));
        assert!(matches!(
            reopened.inspect_legacy(&handle),
            Err(Error::Missing)
        ));
        assert!(matches!(
            reopened.adopt_legacy(&handle, Global, "Always reply in Chinese"),
            Err(Error::Missing)
        ));
        for scope in [Global, Session] {
            assert_eq!(
                access(&reopened)
                    .execute(&search(scope, "Chinese"), "lookup", &[])
                    .expect("search")["pages"],
                json!([])
            );
        }
        let live = open(&reopened.path(), false).expect("ledger");
        assert!(
            !live
                .prepare("SELECT 1 FROM legacy WHERE fingerprint IS NOT NULL OR page IS NOT NULL")
                .expect("statement")
                .exists([])
                .expect("ledger cleared")
        );
        assert_eq!(std::fs::read(path).expect("read original"), backup);
    }
}

#[test]
fn ambiguous_version_or_damaged_legacy_identity_never_promotes_data() {
    for damage in [
        "UPDATE schema_version SET version=1",
        "INSERT INTO schema_version VALUES(2)",
        "UPDATE memory_items SET content_hash='wrong' WHERE id='a'",
        "PRAGMA foreign_keys=OFF; UPDATE evidence_links SET memory_id='missing'",
    ] {
        let dir = tempfile::tempdir().expect("fixture");
        let n = Notebook::new(dir.path(), None);
        let source = legacy(&n, 3);
        source.execute_batch(damage).expect("damage fixture");
        drop(source);
        let path = dir.path().join("memory.db");
        let before = std::fs::read(&path).expect("source");
        assert!(n.enable().is_err(), "{damage}");
        assert!(n.bind().expect("inactive after rollback").is_none());
        assert_eq!(n.status().expect("no partial ledger").migration.total, 0);
        assert_eq!(std::fs::read(path).expect("preserved"), before);
    }
    let dir = tempfile::tempdir().expect("fixture");
    let n = Notebook::new(dir.path(), None);
    let source = legacy(&n, 3);
    n.enable().expect("initial classification");
    let handle = pending_handle(&n);
    source
        .execute_batch("UPDATE memory_items SET content_hash='wrong' WHERE id='a'")
        .expect("damage");
    assert!(matches!(n.inspect_legacy(&handle), Err(Error::Conflict)));
    assert!(matches!(
        n.adopt_legacy(&handle, Global, "Always reply in Chinese"),
        Err(Error::Conflict)
    ));
    assert_eq!(n.status().expect("status").migration.pending, 1);
}

#[test]
fn missing_consent_never_reports_a_successful_activation_or_revocation() {
    let root = tempfile::tempdir().expect("profile");
    let notes = Notebook::new(root.path(), None);
    notes.enable().expect("initialize");
    let stale = access(&notes);
    open(&notes.path(), true)
        .expect("db")
        .execute("DELETE FROM consent", [])
        .expect("fixture");
    assert!(notes.enable().is_err());
    assert!(notes.disable().is_err());
    assert!(notes.bind().is_err());
    assert!(stale.execute(&list(Global), "stale", &[]).is_err());
}

#[test]
fn pending_handles_require_the_original_owner_and_source_version() {
    let root = tempfile::tempdir().expect("profiles");
    let a = Notebook::new(root.path().join("a"), None);
    let b = Notebook::new(root.path().join("b"), None);
    for n in [&a, &b] {
        std::fs::create_dir(&n.root).expect("private directory");
        drop(legacy(n, 3));
        n.enable().expect("classify");
    }
    let handle = pending_handle(&a);
    assert_ne!(handle, pending_handle(&b));
    assert!(matches!(b.inspect_legacy(&handle), Err(Error::Missing)));
    assert!(matches!(b.dismiss_legacy(&handle), Err(Error::Missing)));
    std::fs::rename(a.root.join("memory.db"), a.root.join("offline")).expect("archive");
    drop(legacy(&a, 1));
    assert!(matches!(a.inspect_legacy(&handle), Err(Error::Missing)));
    assert!(matches!(
        a.adopt_legacy(&handle, Global, "Always reply in Chinese"),
        Err(Error::Missing)
    ));
    assert_eq!(a.status().expect("status").migration.pending, 1);
}

#[test]
fn automatic_headings_round_trip_across_all_line_endings() {
    let dir = tempfile::tempdir().expect("home");
    let notebook = Notebook::new(dir.path(), None);
    notebook.enable().expect("consent");
    let grant = access(&notebook);
    for (i, ending) in ["\r", "\n", "\r\n"].into_iter().enumerate() {
        let body = format!("first{ending}second");
        let saved = grant
            .execute(
                &create(Global, &body),
                &format!("create{i}"),
                std::slice::from_ref(&body),
            )
            .expect("creation");
        let id = saved["id"].as_str().expect("id");
        let page = grant
            .execute(&read(Global, id), "read", &[])
            .expect("retrieve");
        assert_eq!(page["content"], body);
        assert_eq!(page["title"], "first");
        let entries = grant.execute(&list(Global), "list", &[]).expect("list");
        assert!(
            entries["pages"]
                .as_array()
                .expect("directory")
                .iter()
                .any(|entry| entry["id"] == id && entry["title"] == "first")
        );
    }
}
