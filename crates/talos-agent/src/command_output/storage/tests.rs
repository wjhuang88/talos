use super::*;
use crate::command_output::{Cache, OUTPUTS, Reader, commit_for_test, read, retain, source, store};
use serde_json::json;
use std::sync::Arc;

fn binding() -> Binding {
    let tool: Arc<dyn talos_core::tool::AgentTool> = Arc::new(Reader);
    Binding {
        instance: Arc::downgrade(&tool),
        scope: [0; 32],
    }
}

async fn add(text: &str) -> Result<String, &'static str> {
    retain(
        &ToolCall {
            id: "a".into(),
            name: "exec".into(),
            input: json!({"command":"test"}),
        },
        binding(),
        text,
    )
    .await
}

async fn deliver(id: &str, offset: usize, release: bool) -> Result<String, &'static str> {
    let (result, receipt) =
        read(&json!({"output":id,"offset":offset,"release":release}), 260).await?;
    commit_for_test(receipt).await?;
    Ok(result.content)
}

#[tokio::test]
async fn gaps_and_unobserved_reads_stay_protected_and_complete_reports_go_first() {
    OUTPUTS
        .scope(Cache::default(), async {
            let unread = add("未读").await.expect("unread");
            let a = add("abcdefghijkl").await.expect("A");
            let done = add("done").await.expect("done");
            for _ in 3..MAX_ENTRIES {
                add("other").await.expect("filler");
            }
            assert_eq!(add("overflow").await, Err(MEMORY_ONLY));
            for offset in [8, 0, 0, 2, 8] {
                deliver(&a, offset, false).await.expect("unordered");
            }
            // Prepared but never delivered, as with a failed result hook.
            drop(
                read(&json!({"output":a,"offset":4}), 260)
                    .await
                    .expect("prepared"),
            );
            assert_eq!(add("overflow").await, Err(MEMORY_ONLY));
            deliver(&done, 0, false).await.expect("complete");
            add("new").await.expect("reuse complete");
            assert_eq!(deliver(&done, 0, false).await, Err(UNAVAILABLE));
            assert!(source(&json!({"output":unread,"offset":0})).await.is_ok());
            assert_eq!(deliver(&a, 1, true).await, Err(OFFSET));
            deliver(&a, 5, false)
                .await
                .expect("bridge overlapping pages");
            add("reuse A").await.expect("merged coverage");
            assert_eq!(deliver(&a, 0, false).await, Err(UNAVAILABLE));
            deliver(&unread, 0, true).await.expect("release");
            assert_eq!(deliver(&unread, 0, false).await, Err(UNAVAILABLE));
            add("after release").await.expect("new");
        })
        .await;
}

#[tokio::test]
async fn page_racing_spill_and_release_cannot_resurrect_or_replace_a_report() {
    OUTPUTS
        .scope(
            Cache::new(CommandOutputStorage::ProtectedTemporary),
            async {
                let a = add("😄中abc").await.expect("A");
                for _ in 1..MAX_ENTRIES {
                    add("other").await.expect("filler");
                }
                let input = json!({"output":a,"offset":4});
                let first = json!({"output":a,"offset":0});
                let (migrated, left, right) = tokio::join!(biased;
                    add("pressure"), read(&input, 260), read(&first,260)
                );
                migrated.expect("spill");
                let (left, receipt) = left.expect("left");
                assert!(left.content.contains("中a"));
                assert!(right.expect("right").0.content.contains("😄"));
                assert_eq!(deliver(&a, 1, false).await, Err(OFFSET));
                assert_eq!(deliver(&a, 10, false).await, Err(OFFSET));
                assert_eq!(store().expect("turn").lock().await.usage().files, 1);
                deliver(&a, 0, true).await.expect("release");
                assert_eq!(commit_for_test(receipt).await, Err(UNAVAILABLE));
                assert_eq!(store().expect("turn").lock().await.usage().files, 0);
            },
        )
        .await;
}

#[tokio::test]
async fn source_stays_resident_when_both_an_old_and_new_report_must_spill() {
    OUTPUTS
        .scope(
            Cache::new(CommandOutputStorage::ProtectedTemporary),
            async {
                let a = add(&"a".repeat(2_000_000)).await.expect("A");
                let b = add(&"b".repeat(2_000_000)).await.expect("B");
                let call = ToolCall {
                    id: "big".into(),
                    name: "host".into(),
                    input: json!({"command": "x".repeat(250_000)}),
                };
                let c = retain(&call, binding(), &"c".repeat(4_000_000))
                    .await
                    .expect("C");
                let storage = store().expect("turn");
                let used = storage.lock().await.usage();
                assert_eq!((used.files, used.disk), (2, 6_000_000));
                assert!(used.memory <= MAX_BYTES && used.memory >= 2_250_000);
                for (id, expected) in [(&a, "aaaa"), (&b, "bbbb"), (&c, "cccc")] {
                    let page = deliver(id, 0, false).await.expect("read");
                    assert_eq!(page.lines().nth(1), Some(expected));
                }
                assert_eq!(storage.lock().await.source(&c).expect("source").call, call);
            },
        )
        .await;
}

#[tokio::test]
async fn hard_limits_bound_files_bytes_and_references_and_io_fails_closed() {
    OUTPUTS
        .scope(
            Cache::new(CommandOutputStorage::ProtectedTemporary),
            async {
                let a = add(&"a".repeat(MAX_DISK_BYTES)).await.expect("disk");
                assert_eq!(add(&"b".repeat(MAX_BYTES)).await, Err(CAPACITY));
                let state = store().expect("turn");
                {
                    let mut cache = state.lock().await;
                    assert_eq!(cache.usage().disk, MAX_DISK_BYTES);
                    let Report::Temporary { file, .. } = &mut cache.entries[0].report else {
                        panic!("expected spill")
                    };
                    #[cfg(unix)]
                    {
                        use std::os::unix::fs::MetadataExt;
                        assert_eq!(file.metadata().await.expect("metadata").nlink(), 0);
                    }
                    file.set_len(0).await.expect("simulate short read");
                }
                assert_eq!(deliver(&a, 0, false).await, Err(STORAGE));
                deliver(&a, 0, true).await.expect("release damaged report");
                for _ in 0..MAX_ENTRIES + MAX_FILES {
                    add("a").await.expect("space");
                }
                assert_eq!(add("full").await, Err(CAPACITY));
                let mut cache = state.lock().await;
                let used = cache.usage();
                assert_eq!((used.files, used.reports), (MAX_FILES, MAX_ENTRIES));
                assert!(used.memory <= MAX_BYTES && used.disk <= MAX_DISK_BYTES);
                cache.issued = MAX_ISSUED;
                drop(cache);
                assert!(
                    add("limit")
                        .await
                        .expect_err("limit")
                        .contains("reference limit")
                );
            },
        )
        .await;
}

#[test]
fn timed_out_page_cannot_recycle_a_file_still_held_by_a_worker() {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .max_blocking_threads(1)
        .build()
        .expect("isolated runtime");
    runtime.block_on(OUTPUTS.scope(
        Cache::new(CommandOutputStorage::ProtectedTemporary),
        async {
            let mut ids = Vec::new();
            for _ in 0..MAX_ENTRIES + MAX_FILES {
                ids.push(add("abcdef").await.expect("fill both tiers"));
            }
            let reports = store().expect("turn");
            assert_eq!(reports.lock().await.usage().files, MAX_FILES);
            // Hold the only blocking worker so Tokio queues a real file seek.
            let (resume, wait) = std::sync::mpsc::channel();
            let busy = tokio::task::spawn_blocking(move || wait.recv_timeout(IO_TIMEOUT * 4));
            assert_eq!(deliver(&ids[0], 0, false).await, Err(STORAGE));
            assert!(reports.lock().await.entries[0].covered.is_empty());
            deliver(&ids[0], 0, true).await.expect("release");
            assert_eq!(deliver(&ids[0], 0, false).await, Err(UNAVAILABLE));
            assert_eq!(add("new").await, Err(MEMORY_ONLY));
            assert!(!busy.is_finished());
            resume.send(()).expect("resume");
            busy.await.expect("worker").expect("resumed");
            let page = deliver(&ids[1], 0, false).await.expect("other spill");
            assert!(page.contains("abcd"));
            assert_eq!(add("still disabled").await, Err(MEMORY_ONLY));
            deliver(&ids[MAX_FILES], 0, true)
                .await
                .expect("free memory");
            add("resident").await.expect("memory remains usable");
        },
    ));
}

#[tokio::test]
async fn cancelling_pending_io_keeps_spill_disabled_for_the_turn() {
    let mut policy = CommandOutputStorage::ProtectedTemporary;
    let pending = std::future::pending::<std::io::Result<()>>();
    tokio::select! {
        biased;
        _ = bounded_io(&mut policy, pending) => panic!("unexpected completion"),
        () = std::future::ready(()) => {}
    }
    assert_eq!(policy, CommandOutputStorage::MemoryOnly);
}

#[tokio::test]
async fn normal_return_and_cancellation_drop_the_last_storage_owner() {
    for cancel in [false, true] {
        let cache = Cache::new(CommandOutputStorage::ProtectedTemporary);
        let weak = Arc::downgrade(&cache.store);
        let (tx, rx) = tokio::sync::oneshot::channel();
        let task = tokio::spawn(OUTPUTS.scope(cache, async move {
            let id = add("first").await.expect("saved");
            for _ in 0..MAX_ENTRIES {
                add("other").await.expect("pressure");
            }
            assert_eq!(store().expect("turn").lock().await.usage().files, 1);
            tx.send(id).expect("send");
            if cancel {
                std::future::pending::<()>().await;
            }
        }));
        let id = rx.await.expect("saved");
        if cancel {
            task.abort();
            assert!(task.await.expect_err("abort").is_cancelled());
        } else {
            task.await.expect("finished");
        }
        assert!(weak.upgrade().is_none());
        OUTPUTS
            .scope(Cache::default(), async {
                assert_eq!(deliver(&id, 0, false).await, Err(UNAVAILABLE));
            })
            .await;
    }
}

// A separate process gives the test its own temporary directory without
// mutating process-wide environment variables in a parallel Rust test.
#[tokio::test]
async fn process_termination_and_unwritable_storage() {
    const CHILD: &str = "TALOS_I444_STORAGE_FIXTURE";
    if let Some(mode) = std::env::var_os(CHILD) {
        OUTPUTS
            .scope(
                Cache::new(CommandOutputStorage::ProtectedTemporary),
                async {
                    let id = add("first").await.expect("first");
                    for _ in 1..MAX_ENTRIES {
                        add("other").await.expect("filler");
                    }
                    let result = add("spill").await;
                    if mode == "failure" {
                        assert_eq!(result, Err(STORAGE));
                        assert!(
                            deliver(&id, 0, false)
                                .await
                                .expect("preserved")
                                .contains("firs")
                        );
                    } else {
                        result.expect("protected spill");
                        assert_eq!(store().expect("turn").lock().await.usage().files, 1);
                        // Exit with live handles and skip all Rust destructors.
                        std::process::exit(47);
                    }
                },
            )
            .await;
        return;
    }
    for mode in ["failure", "exit"] {
        let temp = tempfile::tempdir().expect("test directory");
        let dir = temp.path().join("test");
        if mode == "failure" {
            std::fs::write(&dir, b"file").expect("non-directory");
        } else {
            std::fs::create_dir(&dir).expect("directory");
        }
        let mut child =
            tokio::process::Command::new(std::env::current_exe().expect("test program"));
        let child = child
            .kill_on_drop(true)
            .args([
                "--exact",
                "command_output::storage::tests::process_termination_and_unwritable_storage",
            ])
            .env(CHILD, mode)
            .env("TMPDIR", &dir)
            .env("TEMP", &dir)
            .env("TMP", &dir);
        let result = timeout(Duration::from_secs(30), child.output())
            .await
            .expect("deadline")
            .expect("child");
        assert_eq!(
            result.status.code(),
            Some(if mode == "failure" { 0 } else { 47 }),
            "{result:?}"
        );
        if mode == "exit" {
            assert_eq!(std::fs::read_dir(&dir).expect("files").count(), 0);
        }
    }
}
