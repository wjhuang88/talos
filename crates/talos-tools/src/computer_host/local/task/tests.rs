use super::*;
use talos_core::computer::ObservationRef;
use uuid::Uuid;

const ACCESS: &[u8] = br#"{"application":"Example","intent":"inspect"}"#;

fn setup() -> (ComputerTasks, mpsc::Receiver<ComputerEvent>) {
    let (events, rx) = mpsc::channel(8);
    let tasks = ComputerTasks(Arc::new(Session {
        home: PathBuf::new(),
        package: PathBuf::new(),
        digest: String::new(),
        package_target: ComputerPackageTarget::Host,
        events,
        owner: OnceLock::new(),
        sealed: CancellationToken::new(),
        active: Mutex::default(),
        exclusive: Arc::default(),
        failed: CancellationToken::new(),
        pending: CancellationToken::new(),
    }));
    (tasks, rx)
}

fn window() -> WindowRef {
    WindowRef {
        session: Uuid::new_v4(),
        window: Uuid::new_v4(),
    }
}

fn element() -> ElementRef {
    ElementRef {
        observation: ObservationRef {
            observation: Uuid::new_v4(),
            window: window(),
        },
        element: Uuid::new_v4(),
    }
}

#[test]
fn task_schema_only_advertises_supported_steps() {
    let schema = ComputerTasks::request_schema();
    assert_eq!(schema["type"], "object");
    for name in ["application", "intent", "version", "operation"] {
        assert!(schema["properties"][name].is_object(), "{name} {schema}");
    }
    assert!(schema.get("anyOf").is_none());
    assert!(schema.get("required").is_none());
    let text = schema.to_string();
    for key in [
        "application",
        "intent",
        "list_windows",
        "observe_semantic",
        "set_value",
        "close_session",
    ] {
        assert!(text.contains(key), "{key}");
    }
    for key in [
        "package_target",
        "open_session",
        "type_text",
        "click",
        "press_key",
        "list_applications",
        "InputTarget",
    ] {
        assert!(!text.contains(key), "{key}");
    }
}

#[test]
fn model_cannot_choose_the_package_target() {
    let (host, mut events) = setup();
    let task = host.begin_computer_task(Uuid::new_v4()).expect("task");
    let request = br#"{"application":"Example","intent":"inspect","package_target":"StaticMusl"}"#;
    assert!(matches!(task.clone().prepare(request), Err(Error::Denied)));
    assert!(task.revoked());
    assert!(events.try_recv().is_err());
}

#[test]
fn exact_inventory_is_consumed_by_a_write_and_rejects_ambiguity() {
    let mut inventory = Inventory::default();
    let target = element();
    let window = target.observation.window.clone();
    let write = Op::SetValue {
        target: target.clone(),
        value: "x".into(),
    };
    let observe = Op::ObserveSemantic(window.clone());
    assert!(!inventory.permits(&observe));
    inventory.record(ComputerSuccess::SessionOpened(window.session));
    assert!(inventory.permits(&Op::ListWindows {
        session: window.session
    }));
    assert!(!inventory.permits(&Op::ListWindows {
        session: Uuid::new_v4()
    }));
    assert!(!inventory.permits(&write));
    for (windows, elements) in [(2, 1), (1, 0), (1, 2), (1, 1)] {
        let mut list = vec![window.clone()];
        if windows == 2 {
            list.push(WindowRef {
                session: window.session,
                window: Uuid::new_v4(),
            });
        }
        inventory.record(ComputerSuccess::Windows(list));
        assert!(inventory.permits(&observe));
        inventory.record(ComputerSuccess::SemanticObserved {
            observation: target.observation.clone(),
            elements: [target.element, Uuid::new_v4()][..elements].to_vec(),
        });
        assert_eq!(inventory.permits(&write), windows == 1 && elements == 1);
        assert!(!inventory.permits(&Op::SetValue {
            target: element(),
            value: "x".into()
        }));
        inventory.record(ComputerSuccess::Completed {});
        assert!(!inventory.permits(&write));
    }
}

#[tokio::test]
async fn manual_and_unscoped_calls_are_closed_and_tasks_do_not_overlap() {
    let (host, mut events) = setup();
    assert!(host.execute(serde_json::json!({})).await.is_error);
    assert!(host.prepare_computer_invocation(ACCESS).await.is_err());
    let session = Uuid::new_v4();
    let first = host.begin_computer_task(session).expect("first");
    let old = first.clone().prepare(ACCESS).expect("prepared");
    assert!(events.try_recv().is_err());
    assert!(
        host.begin_computer_task(session)
            .expect("concurrent")
            .revoked()
    );
    host.take_over();
    assert!(first.revoked());
    assert!(old.authorize().await.is_err());
    assert!(
        host.begin_computer_task(Uuid::new_v4())
            .expect("other runtime")
            .revoked()
    );
    let next = host.begin_computer_task(session).expect("second");
    assert!(!next.revoked());
    let call = next.clone().prepare(ACCESS).expect("preparation");
    assert!(next.clone().prepare(ACCESS).is_err());
    assert!(call.authorize().await.is_err());
    assert!(next.revoked());
    assert!(events.try_recv().is_err());
    host.shutdown().await.expect("shutdown");
    assert!(host.begin_computer_task(session).expect("sealed").revoked());
}

#[tokio::test]
async fn seal_blocks_new_admissions_and_disable_revokes_immediately() {
    let (host, _events) = setup();
    let session = Uuid::new_v4();
    let task = host.begin_computer_task(session).expect("task");
    host.cleanup_receipt().expect("owner").seal();
    assert!(!host.available());
    assert!(!task.revoked());
    assert!(task.clone().prepare(ACCESS).is_err());
    assert!(task.revoked());

    let (host, _events) = setup();
    let task = host.begin_computer_task(session).expect("task");
    let prepared = task.clone().prepare(ACCESS).expect("prepared");
    host.disable();
    assert!(task.revoked());
    assert!(prepared.authorize().await.is_err());
}

#[tokio::test(start_paused = true)]
async fn ready_reply_cannot_outrun_an_elapsed_review_timer() {
    let (host, mut events) = setup();
    let question = host.0.ask(|reply| ComputerEvent::Choose {
        candidates: vec![],
        reply,
    });
    tokio::pin!(question);
    let reply = tokio::select! {
        biased;
        _ = &mut question => panic!("no answer yet"),
        Some(ComputerEvent::Choose { reply, .. }) = events.recv() => reply,
    };
    // Keep the receiver unpolled until both its timer and reply are ready.
    tokio::time::advance(REVIEW).await;
    reply.send(0).expect("receiver was not polled");
    assert!(question.await.is_err());
}

#[tokio::test(start_paused = true)]
async fn expired_reviews_and_slow_or_disconnected_clients_fail_closed() {
    let (host, mut events) = setup();
    let (result, late) = tokio::join!(
        host.0.ask(|reply| ComputerEvent::Choose {
            candidates: vec![],
            reply
        }),
        async {
            let Some(ComputerEvent::Choose { reply, .. }) = events.recv().await else {
                panic!("prompt")
            };
            tokio::time::sleep(REVIEW + Duration::from_secs(1)).await;
            reply
        }
    );
    assert!(result.is_err());
    assert!(late.send(0).is_err());
    let outcome = host.0.reserve_event().expect("outcome");
    let idle = host.0.reserve_event().expect("idle");
    while host
        .0
        .events
        .try_send(ComputerEvent::Notice("queued"))
        .is_ok()
    {}
    assert!(host.0.reserve_event().is_err());
    outcome.send(ComputerEvent::Notice(RECOVERY));
    idle.send(ComputerEvent::Idle);
    while let Ok(ComputerEvent::Notice(text)) = events.try_recv() {
        if text == RECOVERY {
            break;
        }
    }
    assert!(matches!(events.try_recv(), Ok(ComputerEvent::Idle)));
    let task = host.begin_computer_task(Uuid::new_v4()).expect("task");
    drop(events);
    assert!(task.revoked());
    assert!(!host.available());
}

#[tokio::test]
async fn dropped_reply_and_expired_authority_never_grant_a_write() {
    let (host, mut events) = setup();
    let mut policy = Policy {
        app: Arc::new(LocalApplication::inspect(std::process::id()).expect("current")),
        session: host.0.clone(),
        intent: ComputerIntent::Inspect,
        task: CancellationToken::new(),
        expires: Instant::now() + SCOPE,
        stop: CancellationToken::new(),
    };
    let request = ComputerRequest::new(Op::SetValue {
        target: element(),
        value: "new text".into(),
    })
    .expect("valid");
    assert!(policy.request_grant(&request).await.is_none());
    let open = ComputerRequest::new(Op::OpenSession {}).expect("open");
    let grant = policy.request_grant(&open).await.expect("one read");
    assert!(matches!(
        events.recv().await,
        Some(ComputerEvent::Activity { .. })
    ));
    assert!(grant.expires <= policy.expires);
    assert!(
        policy
            .request_grant(
                &ComputerRequest::new(Op::ListApplications {
                    session: Uuid::new_v4()
                })
                .expect("operation")
            )
            .await
            .is_none()
    );
    policy.intent = ComputerIntent::Replace;
    let empty = ComputerRequest::new(Op::SetValue {
        target: element(),
        value: String::new(),
    })
    .expect("valid");
    assert!(policy.request_grant(&empty).await.is_none());
    for accept in [false, true] {
        let (result, ()) = tokio::join!(policy.request_grant(&request), async {
            let Some(ComputerEvent::Replace {
                target,
                request: shown,
                approve,
            }) = events.recv().await
            else {
                panic!("private review")
            };
            assert_eq!(target.pid, std::process::id());
            assert!(shown == request);
            if accept {
                approve.send(()).expect("respond");
            }
        });
        assert_eq!(result.is_some(), accept);
    }
    assert!(matches!(
        events.recv().await,
        Some(ComputerEvent::Activity { .. })
    ));
    policy.expires = Instant::now();
    assert!(policy.request_grant(&request).await.is_none());
    policy.expires = Instant::now() + SCOPE;
    let (result, ()) = tokio::join!(policy.request_grant(&request), async {
        let Some(ComputerEvent::Replace { approve, .. }) = events.recv().await else {
            panic!("review")
        };
        policy.stop.cancel();
        let _ = approve.send(());
    });
    assert!(result.is_none());
    assert!(grant.revoked.is_cancelled());
    assert!(events.try_recv().is_err());
}

#[tokio::test]
async fn failed_cleanup_is_sticky_and_pending_requires_explicit_recovery() {
    let (host, _events) = setup();
    host.0.pending.cancel();
    assert!(!host.available());
    assert!(matches!(
        host.shutdown().await,
        Err(SelectionError::Pending)
    ));
    host.0.failed.cancel();
    for _ in 0..2 {
        assert!(matches!(
            host.shutdown().await,
            Err(SelectionError::Shutdown)
        ));
    }
}
