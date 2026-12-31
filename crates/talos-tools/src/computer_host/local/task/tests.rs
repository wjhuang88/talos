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
        verified_target: "fixture",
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
fn unix_actions_never_offer_or_downgrade_a_visual_access_request() {
    for intent in [
        "act_with_vision",
        "inspect_with_vision",
        "act",
        "inspect",
        "replace",
    ] {
        let (mut host, mut events) = setup();
        Arc::get_mut(&mut host.0).expect("new").package_target = ComputerPackageTarget::UnixActions;
        assert!(host.actions_enabled());
        let task = host.begin_computer_task(Uuid::new_v4()).expect("task");
        for schema in [
            host.computer_access_schema(true),
            task.parameters_for_model(true),
        ] {
            assert_eq!(
                schema.expect("actions")["properties"]["intent"]["enum"],
                serde_json::json!(["inspect", "replace", "act"])
            );
        }
        let request = serde_json::json!({"application":"Example","intent":intent});
        let result = task.clone().prepare(request.to_string().as_bytes());
        if intent.ends_with("_with_vision") {
            assert!(matches!(result, Err(Error::Denied)));
            assert!(task.revoked());
        } else {
            assert!(result.is_ok());
            assert!(!task.revoked());
        }
        assert!(events.try_recv().is_err());
    }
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
        scope: Scope::Inspect,
        actions: None,
        visual: AtomicBool::new(false),
        image_input: Arc::default(),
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
    policy.scope = Scope::Replace;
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

fn action_policy(host: &ComputerTasks, window: &WindowRef, images: bool) -> Policy {
    let actions = Arc::new(Actions::new(
        Scope::Act,
        if host.visual_enabled() {
            host.0.package_target
        } else {
            ComputerPackageTarget::WindowsActions
        },
    ));
    for (op, reply) in [
        (
            Op::Capabilities {},
            serde_json::json!({"capabilities":["capabilities","open_session","list_windows","observe_semantic","invoke_element","set_value","close_session","observe","click","scroll","type_text","press_key"]}),
        ),
        (
            Op::OpenSession {},
            serde_json::json!({"session_opened":window.session}),
        ),
        (
            Op::ListWindows {
                session: window.session,
            },
            serde_json::json!({"windows":[window]}),
        ),
    ] {
        actions
            .accept(&op, &reply.to_string(), Instant::now())
            .expect("fixture");
    }
    let task = CancellationToken::new();
    Policy {
        app: Arc::new(LocalApplication::inspect(std::process::id()).expect("current process")),
        scope: Scope::Act,
        actions: Some(actions),
        session: host.0.clone(),
        visual: AtomicBool::new(true),
        image_input: Arc::new(AtomicBool::new(images)),
        expires: Instant::now() + SCOPE,
        stop: task.child_token(),
        task,
    }
}

#[tokio::test]
async fn capture_and_disclosure_are_separate_optional_decisions() {
    for (images, capture, disclose) in [
        (false, false, false),
        (true, false, false),
        (true, true, false),
        (true, true, true),
    ] {
        let (host, mut events) = setup();
        let w = window();
        let policy = action_policy(&host, &w, images);
        let semantic = ComputerRequest::new(Op::ObserveSemantic(w.clone())).expect("semantic");
        let observe = ComputerRequest::new(Op::Observe(w.clone())).expect("observe");
        assert!(!policy.allows_image_disclosure(&observe));
        let (read, ()) = tokio::join!(policy.request_grant(&semantic), async {
            if images {
                let Some(ComputerEvent::Capture {
                    window, approve, ..
                }) = events.recv().await
                else {
                    panic!("capture")
                };
                assert!(window == w);
                if capture {
                    approve.send(()).expect("consent");
                    let Some(ComputerEvent::Disclose {
                        window, approve, ..
                    }) = events.recv().await
                    else {
                        panic!("disclosure")
                    };
                    assert!(window == w);
                    assert!(!policy.allows_image_disclosure(&observe));
                    if disclose {
                        approve.send(()).expect("consent");
                    }
                }
            }
        });
        assert!(read.is_some());
        assert!(matches!(
            events.try_recv(),
            Ok(ComputerEvent::Activity { .. })
        ));
        assert_eq!(policy.allows_image_disclosure(&observe), disclose);
        assert_eq!(policy.request_grant(&observe).await.is_some(), disclose);
        policy.image_input.store(false, Ordering::Release);
        assert!(!policy.allows_image_disclosure(&observe));
        assert!(policy.request_grant(&observe).await.is_none());
        assert!(policy.request_grant(&semantic).await.is_some());
        policy.task.cancel();
        assert!(read.expect("read").revoked.is_cancelled());
    }
}

#[tokio::test(start_paused = true)]
async fn late_effect_confirmation_cannot_reuse_expired_observation() {
    let (host, mut events) = setup();
    let w = window();
    let policy = action_policy(&host, &w, true);
    let id = ObservationRef {
        window: w.clone(),
        observation: Uuid::new_v4(),
    };
    let actions = policy.actions.as_ref().expect("actions");
    actions.allow_vision();
    let receipt = serde_json::json!({"observed":{"observation":id,"width":10,"height":10,"scale_milli":1000,"elements":[],"png_bytes":72}});
    actions
        .accept(
            &Op::Observe(w.clone()),
            &receipt.to_string(),
            Instant::now(),
        )
        .expect("observe");
    let op = Op::TypeText {
        observation: id,
        text: "中文✓".into(),
    };
    assert!(review::verification(&op) == Some(Op::Observe(w)));
    let request = ComputerRequest::new(op).expect("insert");
    let (grant, ()) = tokio::join!(policy.request_grant(&request), async {
        let Some(ComputerEvent::Action {
            request: shown,
            approve,
            ..
        }) = events.recv().await
        else {
            panic!("private review")
        };
        assert!(shown == request);
        tokio::time::advance(Duration::from_secs(31)).await;
        let _ = approve.send(());
    });
    assert!(grant.is_none());
    assert!(events.try_recv().is_err());
}

#[tokio::test]
async fn vision_downgrade_retires_preparations_grants_and_images_without_revival() {
    use crate::computer_host::{DesktopDispatch, ManagedComputerExecutor};
    use talos_core::computer::{ComputerExecutor, ComputerFailure, ComputerOutput};

    #[derive(Default)]
    struct Device(DesktopDispatch, AtomicBool);

    #[async_trait::async_trait]
    impl ComputerExecutor for Device {
        async fn execute(&self, _: ComputerRequest) -> Result<ComputerOutput, ComputerFailure> {
            self.1.store(true, Ordering::Release);
            Err(ComputerFailure::Unsupported)
        }
    }

    #[async_trait::async_trait]
    impl ManagedComputerExecutor for Device {
        fn desktop_dispatch(&self) -> &DesktopDispatch {
            &self.0
        }
        async fn execute_managed(
            &self,
            request: ComputerRequest,
            _: CancellationToken,
        ) -> Result<ComputerOutput, ComputerFailure> {
            self.execute(request).await
        }
    }

    for stage in ["idle", "prepared", "authorized", "full"] {
        let (mut host, mut events) = setup();
        Arc::get_mut(&mut host.0).expect("new").package_target = if stage == "full" {
            ComputerPackageTarget::X11Visual
        } else {
            ComputerPackageTarget::WindowsActions
        };
        let w = window();
        let policy = Arc::new(action_policy(&host, &w, true));
        let actions = policy.actions.as_ref().expect("actions");
        actions.allow_vision();
        let id = ObservationRef {
            window: w.clone(),
            observation: Uuid::new_v4(),
        };
        let receipt = serde_json::json!({"observed":{"observation":id,"width":10,"height":10,"scale_milli":1000,"elements":[],"png_bytes":72}});
        actions
            .accept(
                &Op::Observe(w.clone()),
                &receipt.to_string(),
                Instant::now(),
            )
            .expect("image");
        let op = Op::TypeText {
            observation: id.clone(),
            text: "x".into(),
        };
        let device = Arc::new(Device::default());
        let computer = Arc::new(ComputerHost::new(device.clone(), policy.clone()));
        let binding = Binding {
            host: Arc::downgrade(&computer),
            policy: policy.clone(),
            inventory: Inventory::default(),
        };
        let task = Arc::new(Task {
            session: host.0.clone(),
            image_input: policy.image_input.clone(),
            stop: policy.task.clone(),
            binding: Arc::new(tokio::sync::Mutex::new(Some(binding))),
        });
        assert!(
            task.parameters_for_model(true)
                .expect("schema")
                .to_string()
                .contains("type_text")
        );
        let downgrade = || {
            for images in [false, true] {
                let schema = task.parameters_for_model(images).expect("schema");
                assert!(!schema.to_string().contains("type_text"));
            }
        };
        if stage == "full" {
            downgrade();
            assert!(task.revoked());
            assert!(!actions.current_image(&id));
            assert!(!actions.permits(&op));
        } else if stage == "idle" {
            downgrade();
            assert!(!task.revoked());
            assert!(!policy.visual.load(Ordering::Acquire));
            assert!(!actions.current_image(&id));
            assert!(!actions.permits(&op));
            assert!(!actions.permits(&Op::Observe(w.clone())));
            let read = ComputerRequest::new(Op::ObserveSemantic(w)).expect("semantic");
            assert!(policy.request_grant(&read).await.is_some());
            assert!(matches!(
                events.try_recv(),
                Ok(ComputerEvent::Activity { .. })
            ));
        } else {
            let bytes =
                serde_json::to_vec(&ComputerRequest::new(op).expect("input")).expect("wire");
            let prepared = task.clone().prepare(&bytes).expect("prepared");
            if stage == "prepared" {
                downgrade();
                assert!(prepared.authorize().await.is_err());
            } else {
                let (approved, ()) = tokio::join!(prepared.authorize(), async {
                    let Some(ComputerEvent::Action { approve, .. }) = events.recv().await else {
                        panic!("action review")
                    };
                    approve.send(()).expect("consent");
                });
                let dispatch = approved.expect("one-use grant");
                assert!(matches!(
                    events.try_recv(),
                    Ok(ComputerEvent::Activity { .. })
                ));
                downgrade();
                assert!(policy.stop.is_cancelled());
                assert!(dispatch.execute().await.result.is_error);
            }
            assert!(task.revoked());
        }
        assert!(events.try_recv().is_err());
        assert!(!device.1.load(Ordering::Acquire));
    }
}

#[tokio::test]
async fn full_visual_routes_filter_model_support_and_require_both_decisions() {
    use ComputerPackageTarget::*;
    for route in [WindowsVisual, MacVisual, X11Visual, WaylandVisual] {
        for (capture, disclose) in [(false, false), (true, false), (true, true)] {
            let (mut host, mut events) = setup();
            Arc::get_mut(&mut host.0).expect("new").package_target = route;
            let task = host.begin_computer_task(Uuid::new_v4()).expect("task");
            for images in [true, false] {
                let schema = task.parameters_for_model(images).expect("schema");
                assert_eq!(schema.to_string().contains("act_with_vision"), images);
            }
            assert!(
                task.clone()
                    .prepare(br#"{"application":"Example","intent":"act_with_vision"}"#)
                    .is_err()
            );
            let w = window();
            let policy = Arc::new(action_policy(&host, &w, true));
            let actions = policy.actions.as_ref().expect("actions");
            let mut binding = Binding {
                host: Weak::new(),
                policy: policy.clone(),
                inventory: Inventory::default(),
            };
            let list = Op::ListWindows { session: w.session };
            let receipt = serde_json::json!({"windows":[w]}).to_string();
            let output = || ToolExecutionOutput::success(receipt.clone()).into();
            let (result, ()) = tokio::join!(binding.finish(&list, output()), async {
                let Some(ComputerEvent::Capture { approve, .. }) = events.recv().await else {
                    panic!("capture")
                };
                if capture {
                    approve.send(()).expect("capture");
                    let Some(ComputerEvent::Disclose { approve, .. }) = events.recv().await else {
                        panic!("disclose")
                    };
                    if disclose {
                        approve.send(()).expect("disclose");
                    }
                }
            });
            assert_eq!(result.is_ok(), disclose);
            assert_eq!(actions.permits(&Op::Observe(w.clone())), disclose);
            if disclose {
                actions
                    .accept(&list, &receipt, Instant::now())
                    .expect("new inventory");
                assert!(!actions.permits(&Op::Observe(w)));
                let (result, _held) = tokio::time::timeout(Duration::from_secs(2), async {
                    tokio::join!(binding.finish(&list, output()), async {
                        let Some(ComputerEvent::Capture { approve, .. }) = events.recv().await
                        else {
                            panic!("new capture")
                        };
                        policy.stop.cancel();
                        approve
                    })
                })
                .await
                .expect("stop interrupts approval");
                assert!(result.is_err());
            }
            assert!(events.try_recv().is_err());
        }
    }
}
