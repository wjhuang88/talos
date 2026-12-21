use super::*;
use std::time::Duration;
use talos_agent::permission_pipeline::{ApprovalAttribution, PermissionBinding};
use talos_core::tool::{ToolNature, ToolProvenance, ToolResourceKind};
use talos_permission::{PermissionContext, PermissionRequest};

fn request(handler: &TuiApprovalHandler, root: &Path) -> PermissionApprovalRequest {
    let input = serde_json::json!({"path": root.join("note.txt")});
    let facets = [ToolPermissionFacet::with_resource(
        ToolNature::Write,
        root.join("note.txt").to_string_lossy(),
        ToolResourceKind::Path,
    )];
    let raw = PermissionRequest::new("write", ToolProvenance::Native, &facets, &input);
    let context = PermissionContext::new(
        PermissionMode::Interactive,
        InteractionCapability::Available,
    );
    let proposal = handler
        .state
        .propose(&raw, &context, GrantScope::Session)
        .expect("proposal");
    let snapshot = handler.state.state_snapshot().expect("snapshot");
    PermissionApprovalRequest {
        tool_name: "write".into(),
        provenance: ToolProvenance::Native,
        arguments: input,
        summary_fields: vec!["path".into()],
        preview: proposal.preview().clone(),
        binding: PermissionBinding {
            session_id: snapshot.session_id.stable_id(),
            revisions: snapshot.revisions.as_array(),
            mode: context.mode(),
            interaction: context.interaction(),
        },
    }
}

#[tokio::test]
async fn typed_tui_disconnection_and_publication_invalidation_are_unavailable() {
    for invalidate in [false, true] {
        let root = tempfile::tempdir().expect("root");
        let (legacy_tx, mut legacy_rx) = mpsc::unbounded_channel();
        let (typed_tx, mut typed_rx) = mpsc::unbounded_channel();
        let handler = TuiApprovalHandler::new(legacy_tx, root.path().into())
            .with_observed_transport(typed_tx);
        let completed = tokio::sync::Notify::new();
        let pending = handler.resolve_observed(
            request(&handler, root.path()),
            Duration::from_secs(10),
            Some("public explanation"),
        );
        let driver = async {
            let displayed = typed_rx.recv().await.expect("one typed request");
            assert!(
                legacy_rx.try_recv().is_err(),
                "no placeholder legacy request"
            );
            if invalidate {
                handler.approval_binding.invalidate();
                // Keep the responder alive: invalidation itself must wake the waiter.
                completed.notified().await;
            }
            drop(displayed);
        };
        let consumer = async {
            let result = pending.await;
            completed.notify_one();
            result
        };
        let (result, ()) = tokio::time::timeout(Duration::from_secs(2), async {
            tokio::join!(consumer, driver)
        })
        .await
        .expect("invalidation wakes before timeout or responder drop");
        let result = result.expect("observation");
        assert_eq!(result.attribution(), ApprovalAttribution::Unavailable);
        assert_eq!(result.choice(), &ApprovalChoice::Deny);
    }
}

#[tokio::test]
async fn stale_permission_session_is_refused_before_entering_tui_queue() {
    let root = tempfile::tempdir().expect("root");
    let (legacy_tx, _legacy_rx) = mpsc::unbounded_channel();
    let (typed_tx, mut typed_rx) = mpsc::unbounded_channel();
    let handler =
        TuiApprovalHandler::new(legacy_tx, root.path().into()).with_observed_transport(typed_tx);
    let stale = request(&handler, root.path());
    handler.state.rebind_session().expect("rebind");
    let result = handler
        .resolve_observed(stale, Duration::from_secs(1), None)
        .await
        .expect("stale observation");
    assert_eq!(result.attribution(), ApprovalAttribution::Unavailable);
    assert!(typed_rx.try_recv().is_err());
}

#[tokio::test]
async fn legacy_tui_response_keeps_unknown_attribution() {
    let root = tempfile::tempdir().expect("root");
    let (tx, mut rx) = mpsc::unbounded_channel();
    let handler = TuiApprovalHandler::new(tx, root.path().into());
    let pending =
        handler.resolve_observed(request(&handler, root.path()), Duration::from_secs(1), None);
    let driver = async {
        let UiOutput::ToolApprovalRequest { response, .. } =
            rx.recv().await.expect("legacy request")
        else {
            panic!("legacy");
        };
        response
            .send(ApprovalChoice::ApproveOnce)
            .expect("response");
    };
    let (result, ()) = tokio::join!(pending, driver);
    let result = result.expect("observation");
    assert_eq!(result.choice(), &ApprovalChoice::ApproveOnce);
    assert_eq!(result.attribution(), ApprovalAttribution::LegacyHostUnknown);
}

struct I334RecordingWrite {
    executions: Arc<std::sync::atomic::AtomicUsize>,
}

#[async_trait]
impl AgentTool for I334RecordingWrite {
    fn name(&self) -> &str {
        "i334_record_write"
    }

    fn description(&self) -> &str {
        "Records one permission-gated fixture execution"
    }

    fn parameters(&self) -> serde_json::Value {
        serde_json::json!({"type": "object", "properties": {}})
    }

    fn nature(&self) -> ToolNature {
        ToolNature::Write
    }

    fn permission_profile(&self, _: &serde_json::Value) -> Vec<ToolPermissionFacet> {
        vec![ToolPermissionFacet::with_resource(
            ToolNature::Write,
            "i334-fixture.txt",
            ToolResourceKind::Path,
        )]
    }

    async fn execute(&self, _: serde_json::Value) -> ToolResult {
        self.executions
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        ToolResult::success("i334 write executed")
    }
}

#[tokio::test]
async fn i334_cli_actor_permission_and_rebind_fencing() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use talos_core::message::{AgentEvent, Message};
    use talos_core::session::{
        RuntimePolicy, SessionConfig, SessionEvent, SessionOp, TurnCompletionStatus,
        TurnEventPayload,
    };
    use talos_session::SessionRuntimeLease;

    for mode in ["deny", "approve", "rebind", "invalidate"] {
        let root = tempfile::tempdir().expect("isolated CLI workspace");
        let manager = SessionManager::with_dir(root.path().join("sessions"));
        let workspace = root.path().to_string_lossy();
        let session = manager
            .create_session("i334", &workspace)
            .expect("selected ordinary Session");
        let foreign = manager
            .create_session("i334-foreign", &workspace)
            .expect("foreign Session");
        foreign
            .append(&Message::User {
                content: "foreign sentinel".into(),
            })
            .expect("foreign transcript");
        let foreign_bytes = foreign.snapshot_bytes().expect("foreign original bytes");
        let lease = SessionRuntimeLease::acquire(&session.file_path).expect("host lease");
        let (legacy_tx, mut legacy_rx) = mpsc::unbounded_channel();
        let (typed_tx, mut typed_rx) = mpsc::unbounded_channel();
        let handler = TuiApprovalHandler::new_with_trust(
            legacy_tx,
            root.path().to_owned(),
            &root.path().join("talos"),
        );
        let handler = Arc::new(if mode == "invalidate" {
            handler.with_observed_transport(typed_tx)
        } else {
            handler
        });
        let state = handler.shared_engine();
        let original = state
            .state_snapshot()
            .expect("original permission identity");
        let executions = Arc::new(AtomicUsize::new(0));
        let mut registry = ToolRegistry::new();
        registry.register(Arc::new(I334RecordingWrite {
            executions: executions.clone(),
        }));
        let provider = Arc::new(
            talos_provider::mock::MockProvider::new()
                .with_tool_call("i334_record_write", serde_json::json!({}))
                .with_response("i334 actor settled"),
        );
        let agent = talos_agent::Agent::with_security_and_hooks(
            provider,
            registry,
            None,
            None,
            root.path().to_owned(),
            Arc::new(talos_plugin::registry::HookRegistry::default()),
        )
        .with_permission_pipeline(
            state.clone(),
            PermissionContext::new(
                PermissionMode::Interactive,
                InteractionCapability::Available,
            ),
            Some(handler.clone()),
        );
        let (mut handle, mut actor) = talos_agent::session::AppServerSession::new(
            agent,
            SessionConfig {
                runtime_policy: RuntimePolicy::interactive(),
                workspace_root: root.path().to_owned(),
                initial_history: vec![],
                model_context_limit: 128_000,
            },
        );
        actor.set_persistence(session.clone(), Default::default());
        actor
            .adopt_runtime_lease(lease)
            .expect("adopt selected lease");
        let selected_id = session.id.to_string();
        handle
            .sq_tx
            .send(SessionOp::Submit {
                message: "i334 permission request".into(),
            })
            .await
            .expect("submit");
        let drive = async {
            // Keep the typed request alive through completion: invalidation,
            // not a dropped responder, must release the actor's approval wait.
            let held = if mode == "invalidate" {
                let request = typed_rx.recv().await.expect("typed approval");
                assert!(legacy_rx.try_recv().is_err());
                assert_eq!(executions.load(Ordering::SeqCst), 0);
                handler.approval_binding().invalidate();
                Some(request)
            } else {
                let UiOutput::ToolApprovalRequest {
                    tool_name,
                    arguments,
                    response,
                    ..
                } = legacy_rx.recv().await.expect("legacy approval")
                else {
                    panic!("expected approval request");
                };
                assert_eq!(tool_name, "i334_record_write");
                assert_eq!(arguments, serde_json::json!({}));
                assert_eq!(executions.load(Ordering::SeqCst), 0);
                assert!(typed_rx.try_recv().is_err());
                if mode == "rebind" {
                    state.rebind_session().expect("replace permission identity");
                    assert_ne!(
                        state.state_snapshot().expect("new identity").session_id,
                        original.session_id
                    );
                }
                let choice = if mode == "deny" {
                    ApprovalChoice::Deny
                } else {
                    ApprovalChoice::ApproveOnce
                };
                response.send(choice).expect("deliver legacy choice");
                None
            };
            let mut observed = None;
            let messages = loop {
                let event = handle.eq_rx.recv().await.expect("actor event");
                if let SessionEvent::TurnEvent {
                    session_id,
                    payload,
                    ..
                } = event
                {
                    assert_eq!(session_id, selected_id);
                    match payload {
                        TurnEventPayload::Progress {
                            event: AgentEvent::ToolResult { result, .. },
                        } => {
                            assert!(observed.replace(result).is_none());
                        }
                        TurnEventPayload::Completed { status } => {
                            let TurnCompletionStatus::Success {
                                final_text,
                                new_messages,
                            } = status
                            else {
                                panic!("unexpected turn status: {status:?}");
                            };
                            assert_eq!(final_text, "i334 actor settled");
                            break new_messages;
                        }
                        _ => {}
                    }
                }
            };
            drop(held);
            assert!(SessionRuntimeLease::acquire(&session.file_path).is_err());
            assert_eq!(state.grant_count().expect("grant count"), 0);
            assert!(legacy_rx.try_recv().is_err());
            assert!(typed_rx.try_recv().is_err());
            handle
                .sq_tx
                .send(SessionOp::Shutdown)
                .await
                .expect("shutdown");
            (observed.expect("actual tool result"), messages)
        };
        let ((), (result, messages)) = tokio::time::timeout(Duration::from_secs(30), async {
            tokio::join!(actor.run(), drive)
        })
        .await
        .expect("bounded actor and approval driver");
        let expected = match mode {
            "approve" => "i334 write executed",
            "rebind" => "Permission denied: permission state error: permission approval is stale",
            _ => "Permission denied: approval denied",
        };
        assert_eq!(result.content, expected, "{mode}");
        assert_eq!(result.is_error, mode != "approve");
        assert_eq!(
            executions.load(Ordering::SeqCst),
            usize::from(mode == "approve")
        );
        assert!(messages.iter().any(|message| matches!(
            message,
            Message::Assistant { tool_calls, .. }
                if tool_calls.iter().any(|call| call.id == result.tool_use_id
                    && call.name == "i334_record_write")
        )));
        assert!(messages.iter().any(|message| matches!(
            message,
            Message::Tool { result: stored }
                if stored.tool_use_id == result.tool_use_id
                    && stored.is_error == result.is_error
        )));
        let reopened = manager.get_session(&session.id).expect("reopen selected");
        assert_eq!(reopened.file_path, session.file_path);
        assert_eq!(reopened.id, session.id);
        let history = reopened.read_messages().expect("reopen tool history");
        let calls: Vec<_> = history
            .iter()
            .filter_map(|message| match message {
                Message::Assistant { tool_calls, .. } => Some(tool_calls),
                _ => None,
            })
            .flatten()
            .collect();
        let results: Vec<_> = history
            .iter()
            .filter_map(|message| match message {
                Message::Tool { result } => Some(result),
                _ => None,
            })
            .collect();
        assert_eq!(calls.len(), 1, "{mode}");
        assert_eq!(results.len(), 1, "{mode}");
        assert_eq!(calls[0].name, "i334_record_write");
        assert_eq!(calls[0].id, result.tool_use_id);
        assert_eq!(results[0].tool_use_id, calls[0].id);
        let persisted_content = if mode == "approve" {
            expected.to_owned()
        } else {
            format!("{expected}\n\n[Analyze the error above and try a different approach.]")
        };
        assert_eq!(results[0].content, persisted_content, "{mode}");
        assert_eq!(results[0].is_error, mode != "approve");
        assert!(
            reopened
                .read_entries()
                .expect("selected transcript")
                .iter()
                .any(|entry| entry.content == "i334 actor settled")
        );
        assert_eq!(
            foreign.snapshot_bytes().expect("unchanged foreign"),
            foreign_bytes
        );
        assert_eq!(manager.list_sessions().expect("session inventory").len(), 2);
        SessionRuntimeLease::acquire(&session.file_path).expect("released actor lease");
    }
}

#[tokio::test]
async fn i334_cli_startup_binds_history_and_actor_to_selected_lease() {
    use crate::history_restore::read_session_history_owned;
    use crate::tui_runtime_builder::TuiRuntimeBuilder;
    use talos_core::message::Message;
    use talos_core::session::{SessionEvent, SessionOp, TurnCompletionStatus, TurnEventPayload};
    use talos_session::SessionRuntimeLease;

    let root = tempfile::tempdir().expect("workspace");
    let manager = SessionManager::with_dir(root.path().join("sessions"));
    let workspace = root.path().to_string_lossy();
    let selected = manager
        .create_session("selected", &workspace)
        .expect("create session should succeed");
    let foreign = manager
        .create_session("foreign", &workspace)
        .expect("create session should succeed");
    for (session, label) in [(&selected, "selected seed"), (&foreign, "foreign seed")] {
        session
            .append(&Message::User {
                content: label.into(),
            })
            .expect("append should succeed");
    }
    let foreign_bytes = foreign
        .snapshot_bytes()
        .expect("snapshot bytes should succeed");
    let selected_bytes = selected
        .snapshot_bytes()
        .expect("snapshot bytes should succeed");
    let (tx, _rx) = mpsc::unbounded_channel();
    let handler =
        TuiApprovalHandler::new_with_trust(tx, root.path().to_owned(), &root.path().join("talos"));
    let builder = TuiRuntimeBuilder::new(
        Arc::new(talos_plugin::HookRegistry::default()),
        root.path().to_owned(),
        manager.clone(),
        Arc::new(handler),
        Vec::new(),
        false,
        true,
    );
    let mut config = talos_config::Config::default();
    config
        .set_active_model("openai/o3")
        .expect("set active model should succeed");
    config.skills.discover_shared = false;

    tokio::time::timeout(Duration::from_secs(30), async {
        let owner =
            SessionRuntimeLease::acquire(&selected.file_path).expect("acquire should succeed");
        assert!(SessionRuntimeLease::acquire(&selected.file_path).is_err());
        let other =
            SessionRuntimeLease::acquire(&foreign.file_path).expect("acquire should succeed");
        assert!(read_session_history_owned(&selected, &other).await.is_err());
        let history = read_session_history_owned(&selected, &owner)
            .await
            .expect("read session history owned should succeed");
        assert!(
            history
                .iter()
                .any(|m| matches!(m, Message::User { content } if content == "selected seed"))
        );
        let mut built = builder
            .build(&config, &selected, history)
            .await
            .expect("build should succeed");
        assert!(built.actor.adopt_runtime_lease(other).is_err());
        assert_eq!(
            selected
                .snapshot_bytes()
                .expect("snapshot bytes should succeed"),
            selected_bytes
        );
        built
            .actor
            .adopt_runtime_lease(owner)
            .expect("adopt runtime lease should succeed");
        built
            .handle
            .sq_tx
            .send(SessionOp::Submit {
                message: "i334 startup probe".into(),
            })
            .await
            .expect("send should succeed");
        let drive = async {
            loop {
                if let SessionEvent::TurnEvent {
                    session_id,
                    payload: TurnEventPayload::Completed { status },
                    ..
                } = built.handle.eq_rx.recv().await.expect("actor event")
                {
                    assert_eq!(session_id, selected.id.to_string());
                    let TurnCompletionStatus::Success { final_text, .. } = status else {
                        panic!("startup probe failed: {status:?}");
                    };
                    assert!(!final_text.is_empty());
                    built
                        .handle
                        .sq_tx
                        .send(SessionOp::Shutdown)
                        .await
                        .expect("send should succeed");
                    break final_text;
                }
            }
        };
        let ((), final_text) = tokio::join!(built.actor.run(), drive);
        drop(built);
        let reopened = manager
            .get_session(&selected.id)
            .expect("get session should succeed");
        assert_eq!(reopened.file_path, selected.file_path);
        assert!(
            reopened
                .read_entries()
                .expect("read entries should succeed")
                .iter()
                .any(|e| e.content == final_text)
        );
        assert_eq!(
            foreign
                .snapshot_bytes()
                .expect("snapshot bytes should succeed"),
            foreign_bytes
        );
        SessionRuntimeLease::acquire(&selected.file_path).expect("released selected lease");
    })
    .await
    .expect("bounded startup and shutdown");
}

#[tokio::test]
async fn i334_cli_actor_interrupts_selected_turn() {
    use talos_core::message::{AgentEvent, Message};
    use talos_core::provider::{LanguageModel, ProviderResult};
    use talos_core::session::{
        RuntimePolicy, SessionConfig, SessionEvent, SessionOp, TurnCompletionStatus,
        TurnEventPayload,
    };
    use talos_session::SessionRuntimeLease;

    struct HeldStream(mpsc::UnboundedSender<mpsc::Sender<AgentEvent>>);

    #[async_trait]
    impl LanguageModel for HeldStream {
        async fn stream(&self, _: &[Message]) -> ProviderResult<mpsc::Receiver<AgentEvent>> {
            let (tx, rx) = mpsc::channel(1);
            self.0.send(tx).expect("signal provider entry");
            Ok(rx)
        }
    }

    let root = tempfile::tempdir().expect("isolated CLI workspace");
    let manager = SessionManager::with_dir(root.path().join("sessions"));
    let workspace = root.path().to_string_lossy();
    let session = manager
        .create_session("i334", &workspace)
        .expect("selected ordinary Session");
    let foreign = manager
        .create_session("i334-foreign", &workspace)
        .expect("foreign Session");
    foreign
        .append(&Message::User {
            content: "foreign sentinel".into(),
        })
        .expect("foreign transcript");
    let foreign_bytes = foreign.snapshot_bytes().expect("foreign original bytes");
    let lease = SessionRuntimeLease::acquire(&session.file_path).expect("host lease");
    let (entered, mut streams) = mpsc::unbounded_channel();
    let agent = talos_agent::Agent::with_security_and_hooks(
        Arc::new(HeldStream(entered)),
        ToolRegistry::new(),
        None,
        None,
        root.path().to_owned(),
        Arc::new(talos_plugin::registry::HookRegistry::default()),
    );
    let (mut handle, mut actor) = talos_agent::session::AppServerSession::new(
        agent,
        SessionConfig {
            runtime_policy: RuntimePolicy::interactive(),
            workspace_root: root.path().to_owned(),
            initial_history: vec![],
            model_context_limit: 128_000,
        },
    );
    actor.set_persistence(session.clone(), Default::default());
    actor
        .adopt_runtime_lease(lease)
        .expect("adopt selected lease");
    let session_generation = actor.generation();
    let selected_id = session.id.to_string();
    let drive = async {
        handle
            .sq_tx
            .send(SessionOp::Submit {
                message: "interrupt selected turn".into(),
            })
            .await
            .expect("submit");
        // Keep the stream open so EOF cannot settle the turn.
        let _held = streams.recv().await.expect("provider entered");
        let mut started = None;
        let cancelled = loop {
            let SessionEvent::TurnEvent {
                session_id,
                turn_id,
                sequence,
                payload,
            } = handle.eq_rx.recv().await.expect("actor event")
            else {
                continue;
            };
            assert_eq!(session_id, selected_id);
            match payload {
                TurnEventPayload::Started => {
                    assert!(started.replace((turn_id.clone(), sequence)).is_none());
                    handle
                        .sq_tx
                        .send(SessionOp::InterruptTurn {
                            session_generation,
                            turn_id,
                        })
                        .await
                        .expect("interrupt selected turn");
                }
                TurnEventPayload::Completed { status } => {
                    let (target, first) = started.expect("started before completion");
                    assert_eq!(turn_id, target);
                    assert!(sequence > first);
                    assert!(matches!(status, TurnCompletionStatus::Cancelled));
                    break turn_id;
                }
                _ => {}
            }
        };
        assert!(SessionRuntimeLease::acquire(&session.file_path).is_err());
        handle
            .sq_tx
            .send(SessionOp::Shutdown)
            .await
            .expect("shutdown");
        cancelled
    };
    let ((), cancelled) = tokio::time::timeout(Duration::from_secs(30), async {
        tokio::join!(actor.run(), drive)
    })
    .await
    .expect("bounded CLI interrupt");

    let _lease = SessionRuntimeLease::acquire(&session.file_path).expect("released actor lease");
    let reopened = manager.get_session(&session.id).expect("reopen selected");
    assert_eq!(reopened.file_path, session.file_path);
    let history = reopened.read_messages().expect("read history");
    assert!(matches!(
        history.as_slice(),
        [Message::User { content }, Message::Assistant { content: notice, tool_calls, .. }]
            if content == "interrupt selected turn"
                && notice.starts_with("[Runtime notice: this turn was interrupted by the user.")
                && tool_calls.is_empty()
    ));
    let outcomes = reopened
        .read_turn_transcript_outcomes()
        .expect("read outcomes");
    assert_eq!(
        outcomes,
        [talos_session::TurnTranscriptOutcomeRecord::new(
            cancelled,
            talos_session::TurnTranscriptOutcome::Cancelled,
        )]
    );
    let after = foreign.snapshot_bytes().expect("foreign bytes");
    assert_eq!(after, foreign_bytes);
}

#[tokio::test]
async fn i334_cli_actor_preserves_selected_turn_receipts() {
    use talos_core::message::{AgentEvent, Message, StopReason, Usage};
    use talos_core::provider::{LanguageModel, ProviderResult};
    use talos_core::session::{
        RuntimePolicy, SessionConfig, SessionEvent, SessionOp, TurnCompletionStatus,
        TurnEventPayload,
    };
    use talos_core::submission::{
        PendingSubmissionState, StructuredSubmission, SubmissionItem, SubmissionKind,
        SubmissionReceipt, SubmissionReceiptDisposition, SubmissionRejectionReason,
        SubmissionSource,
    };
    use talos_session::SessionRuntimeLease;

    struct HeldStream(mpsc::UnboundedSender<mpsc::Sender<AgentEvent>>);

    #[async_trait]
    impl LanguageModel for HeldStream {
        async fn stream(&self, _: &[Message]) -> ProviderResult<mpsc::Receiver<AgentEvent>> {
            let (tx, rx) = mpsc::channel(8);
            self.0.send(tx).expect("provider entry");
            Ok(rx)
        }
    }

    let root = tempfile::tempdir().expect("workspace");
    let manager = SessionManager::with_dir(root.path().join("sessions"));
    let session = manager
        .create_session("i334-receipts", &root.path().to_string_lossy())
        .expect("selected Session");
    let (entered, mut streams) = mpsc::unbounded_channel();
    let agent = talos_agent::Agent::with_security_and_hooks(
        Arc::new(HeldStream(entered)),
        ToolRegistry::new(),
        None,
        None,
        root.path().to_owned(),
        Arc::new(talos_plugin::registry::HookRegistry::default()),
    );
    let (mut handle, mut actor) = talos_agent::session::AppServerSession::new(
        agent,
        SessionConfig {
            runtime_policy: RuntimePolicy::interactive(),
            workspace_root: root.path().to_owned(),
            initial_history: vec![],
            model_context_limit: 128_000,
        },
    );
    actor.set_persistence(session.clone(), Default::default());
    actor
        .adopt_runtime_lease(SessionRuntimeLease::acquire(&session.file_path).expect("lease"))
        .expect("adopt lease");
    let generation = actor.generation();
    let sibling = manager
        .create_session("i334-sibling", &root.path().to_string_lossy())
        .expect("sibling Session");
    sibling
        .append(&Message::User {
            content: "sibling sentinel".into(),
        })
        .expect("seed sibling");
    let sibling_bytes = sibling.snapshot_bytes().expect("sibling bytes");
    let (sibling_entered, mut sibling_streams) = mpsc::unbounded_channel();
    let sibling_agent = talos_agent::Agent::with_security_and_hooks(
        Arc::new(HeldStream(sibling_entered)),
        ToolRegistry::new(),
        None,
        None,
        root.path().to_owned(),
        Arc::new(talos_plugin::registry::HookRegistry::default()),
    );
    let (sibling_handle, mut sibling_actor) = talos_agent::session::AppServerSession::new(
        sibling_agent,
        SessionConfig {
            runtime_policy: RuntimePolicy::interactive(),
            workspace_root: root.path().to_owned(),
            initial_history: sibling.read_messages().expect("sibling history"),
            model_context_limit: 128_000,
        },
    );
    sibling_actor.set_persistence(sibling.clone(), Default::default());
    sibling_actor
        .adopt_runtime_lease(
            SessionRuntimeLease::acquire(&sibling.file_path).expect("sibling lease"),
        )
        .expect("adopt sibling lease");
    assert_eq!(sibling_actor.generation(), generation);
    let batch = |id: &str, kind| StructuredSubmission {
        id: id.into(),
        sender_generation: generation,
        source: SubmissionSource::User,
        items: vec![SubmissionItem {
            id: format!("item-{id}"),
            enqueue_sequence: 1,
            kind,
            text: id.into(),
            attachments: vec![],
        }],
    };
    let sq = handle.sq_tx.clone();
    let tracked = |submission: StructuredSubmission, reconcile: bool| {
        let sq = sq.clone();
        async move {
            let (tx, mut rx) = mpsc::unbounded_channel::<SubmissionReceipt>();
            let op = if reconcile {
                SessionOp::ReconcileStructuredTracked {
                    submission,
                    receipt_tx: Some(tx),
                }
            } else {
                SessionOp::SubmitStructuredTracked {
                    submission,
                    receipt_tx: Some(tx),
                }
            };
            sq.send(op).await.expect("tracked operation");
            rx.recv().await.expect("receipt")
        }
    };
    let drive = async {
        let initial = tracked(batch("initial", SubmissionKind::UserTurn), false).await;
        let stream = streams.recv().await.expect("active provider");
        let steering = batch(
            "supplement",
            SubmissionKind::SelectedTurn(initial.receipt_id.parse().expect("turn receipt")),
        );
        let accepted = tracked(steering.clone(), false).await;
        assert_eq!(
            accepted.disposition,
            SubmissionReceiptDisposition::AcceptedPending
        );
        let retry = tracked(steering.clone(), false).await;
        assert_eq!(retry.receipt_id, accepted.receipt_id);
        assert_eq!(
            retry.disposition,
            SubmissionReceiptDisposition::AlreadyAccepted {
                state: PendingSubmissionState::AcceptedPending,
                turn_id: None,
            }
        );
        let (tx, mut rx) = mpsc::unbounded_channel::<SubmissionReceipt>();
        sibling_handle
            .sq_tx
            .send(SessionOp::SubmitStructuredTracked {
                submission: steering.clone(),
                receipt_tx: Some(tx),
            })
            .await
            .expect("submit selected receipt to sibling");
        assert_eq!(
            rx.recv().await.expect("sibling rejection").disposition,
            SubmissionReceiptDisposition::Rejected {
                reason: SubmissionRejectionReason::TargetTurnUnavailable
            }
        );
        assert!(sibling_streams.try_recv().is_err());
        let mut conflict = steering.clone();
        conflict.items[0].kind = SubmissionKind::SelectedTurn(uuid::Uuid::new_v4());
        assert_eq!(
            tracked(conflict, false).await.disposition,
            SubmissionReceiptDisposition::Rejected {
                reason: SubmissionRejectionReason::IdentityConflict
            }
        );
        for event in [
            AgentEvent::TurnStart,
            AgentEvent::TextDelta {
                delta: "finished".into(),
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::EndTurn,
                usage: Usage::default(),
            },
        ] {
            stream.send(event).await.expect("finish provider");
        }
        drop(stream);
        loop {
            if let SessionEvent::TurnEvent {
                session_id,
                payload: TurnEventPayload::Completed { status },
                ..
            } = handle.eq_rx.recv().await.expect("actor event")
            {
                assert_eq!(session_id, session.id.to_string());
                assert!(matches!(status, TurnCompletionStatus::Success { .. }));
                break;
            }
        }
        let terminal = SubmissionReceiptDisposition::AlreadyAccepted {
            state: PendingSubmissionState::TerminalCancelled,
            turn_id: None,
        };
        assert_eq!(tracked(steering.clone(), true).await.disposition, terminal);
        assert_eq!(tracked(steering.clone(), false).await.disposition, terminal);
        assert!(streams.try_recv().is_err());
        let resumed = tracked(batch("explicit resume", SubmissionKind::UserTurn), false).await;
        assert_eq!(
            resumed.disposition,
            SubmissionReceiptDisposition::AcceptedPending
        );
        let stream = streams.recv().await.expect("explicit resume provider");
        for event in [
            AgentEvent::TurnStart,
            AgentEvent::TextDelta {
                delta: "resumed".into(),
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::EndTurn,
                usage: Usage::default(),
            },
        ] {
            stream.send(event).await.expect("finish resumed provider");
        }
        drop(stream);
        loop {
            if let SessionEvent::StructuredTurnEvent {
                session_id,
                session_generation,
                submission_id,
                receipt_id,
                payload: TurnEventPayload::Completed { status },
                ..
            } = handle.eq_rx.recv().await.expect("resume event")
            {
                if receipt_id == initial.receipt_id {
                    continue;
                }
                assert_eq!(session_id, session.id.to_string());
                assert_eq!(session_generation, generation);
                assert_eq!(submission_id, "explicit resume");
                assert_eq!(receipt_id, resumed.receipt_id);
                assert!(matches!(
                    status,
                    TurnCompletionStatus::Success { final_text, .. } if final_text == "resumed"
                ));
                break;
            }
        }
        assert!(streams.try_recv().is_err());
        assert!(SessionRuntimeLease::acquire(&session.file_path).is_err());
        sq.send(SessionOp::Shutdown).await.expect("shutdown");
        sibling_handle
            .sq_tx
            .send(SessionOp::Shutdown)
            .await
            .expect("sibling shutdown");
        (steering, accepted.receipt_id)
    };
    let (_, _, (steering, receipt_id)) = tokio::time::timeout(Duration::from_secs(30), async {
        tokio::join!(actor.run(), sibling_actor.run(), drive)
    })
    .await
    .expect("bounded receipt settlement");
    assert!(sibling_streams.try_recv().is_err());
    let _sibling_lease =
        SessionRuntimeLease::acquire(&sibling.file_path).expect("released sibling lease");
    assert_eq!(
        sibling.snapshot_bytes().expect("sibling after shutdown"),
        sibling_bytes
    );
    let lease = SessionRuntimeLease::acquire(&session.file_path).expect("released lease");
    let reopened = manager.get_session(&session.id).expect("reopen Session");
    assert_eq!(reopened.file_path, session.file_path);
    let history = reopened.read_messages().expect("history");
    assert!(
        history
            .iter()
            .any(|message| matches!(message, Message::User { content } if content == "initial"))
    );
    assert_eq!(
        history
            .iter()
            .filter(|message| matches!(message, Message::User { content } if content == "explicit resume"))
            .count(),
        1
    );
    assert!(!history.iter().any(
        |message| matches!(message, Message::User { content } if content.contains("supplement"))
    ));
    let settled_bytes = reopened.snapshot_bytes().expect("settled transcript");
    let (restart_entered, mut restart_streams) = mpsc::unbounded_channel();
    let restart_agent = talos_agent::Agent::with_security_and_hooks(
        Arc::new(HeldStream(restart_entered)),
        ToolRegistry::new(),
        None,
        None,
        root.path().to_owned(),
        Arc::new(talos_plugin::registry::HookRegistry::default()),
    );
    let (mut restart_handle, mut restart_actor) = talos_agent::session::AppServerSession::new(
        restart_agent,
        SessionConfig {
            runtime_policy: RuntimePolicy::interactive(),
            workspace_root: root.path().to_owned(),
            initial_history: history,
            model_context_limit: 128_000,
        },
    );
    restart_actor.set_persistence(reopened.clone(), Default::default());
    restart_actor
        .adopt_runtime_lease(lease)
        .expect("restart lease");
    let reconcile = async {
        let (tx, mut rx) = mpsc::unbounded_channel::<SubmissionReceipt>();
        restart_handle
            .sq_tx
            .send(SessionOp::ReconcileStructuredTracked {
                submission: steering,
                receipt_tx: Some(tx),
            })
            .await
            .expect("restart reconciliation");
        let receipt = rx.recv().await.expect("restart receipt");
        assert_eq!(receipt.session_id, session.id.to_string());
        assert_eq!(receipt.session_generation, generation);
        assert_eq!(receipt.submission_id, "supplement");
        assert_eq!(receipt.receipt_id, receipt_id);
        assert_eq!(
            receipt.disposition,
            SubmissionReceiptDisposition::AlreadyAccepted {
                state: PendingSubmissionState::TerminalCancelled,
                turn_id: None,
            }
        );
        assert!(restart_streams.try_recv().is_err());
        assert!(SessionRuntimeLease::acquire(&reopened.file_path).is_err());
        restart_handle
            .sq_tx
            .send(SessionOp::Shutdown)
            .await
            .expect("restart shutdown");
    };
    tokio::time::timeout(Duration::from_secs(30), async {
        tokio::join!(restart_actor.run(), reconcile);
    })
    .await
    .expect("bounded restart reconciliation");
    assert!(restart_streams.try_recv().is_err());
    while let Ok(event) = restart_handle.eq_rx.try_recv() {
        assert!(!matches!(
            event,
            SessionEvent::Error { .. }
                | SessionEvent::TurnEvent { .. }
                | SessionEvent::StructuredTurnEvent { .. }
        ));
    }
    let _lease = SessionRuntimeLease::acquire(&reopened.file_path).expect("restart released lease");
    assert_eq!(
        reopened.snapshot_bytes().expect("reconciled transcript"),
        settled_bytes
    );
}

#[tokio::test]
async fn i334_cli_actor_provider_fault_allows_explicit_recovery() {
    use talos_core::message::{AgentEvent, Message, StopReason, Usage};
    use talos_core::provider::{LanguageModel, ProviderError, ProviderResult};
    use talos_core::session::{
        RuntimePolicy, SessionConfig, SessionEvent, SessionOp, TurnCompletionStatus,
        TurnEventPayload,
    };
    use talos_session::SessionRuntimeLease;

    struct FaultThenSuccess(std::sync::atomic::AtomicUsize);

    #[async_trait]
    impl LanguageModel for FaultThenSuccess {
        async fn stream(&self, _: &[Message]) -> ProviderResult<mpsc::Receiver<AgentEvent>> {
            if self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 0 {
                return Err(ProviderError::InvalidResponse("i334 injected fault".into()));
            }
            let (tx, rx) = mpsc::channel(8);
            for event in [
                AgentEvent::TurnStart,
                AgentEvent::TextDelta {
                    delta: "recovered".into(),
                },
                AgentEvent::TurnEnd {
                    stop_reason: StopReason::EndTurn,
                    usage: Usage::default(),
                },
            ] {
                tx.send(event).await.expect("recovery event");
            }
            Ok(rx)
        }
    }

    let root = tempfile::tempdir().expect("isolated CLI workspace");
    let manager = SessionManager::with_dir(root.path().join("sessions"));
    let workspace = root.path().to_string_lossy();
    let session = manager
        .create_session("i334", &workspace)
        .expect("selected ordinary Session");
    let foreign = manager
        .create_session("i334-foreign", &workspace)
        .expect("foreign Session");
    foreign
        .append(&Message::User {
            content: "foreign sentinel".into(),
        })
        .expect("foreign transcript");
    let foreign_bytes = foreign.snapshot_bytes().expect("foreign original bytes");
    let lease = SessionRuntimeLease::acquire(&session.file_path).expect("host lease");
    let model = Arc::new(FaultThenSuccess(std::sync::atomic::AtomicUsize::new(0)));
    let agent = talos_agent::Agent::with_security_and_hooks(
        model.clone(),
        ToolRegistry::new(),
        None,
        None,
        root.path().to_owned(),
        Arc::new(talos_plugin::registry::HookRegistry::default()),
    );
    let (mut handle, mut actor) = talos_agent::session::AppServerSession::new(
        agent,
        SessionConfig {
            runtime_policy: RuntimePolicy::interactive(),
            workspace_root: root.path().to_owned(),
            initial_history: vec![],
            model_context_limit: 128_000,
        },
    );
    actor.set_persistence(session.clone(), Default::default());
    actor
        .adopt_runtime_lease(lease)
        .expect("adopt selected lease");
    let selected_id = session.id.to_string();
    let drive = async {
        let mut turns = Vec::new();
        for prompt in ["fault probe", "explicit recovery"] {
            handle
                .sq_tx
                .send(SessionOp::Submit {
                    message: prompt.into(),
                })
                .await
                .expect("submit");
            loop {
                if let SessionEvent::TurnEvent {
                    session_id,
                    turn_id,
                    payload: TurnEventPayload::Completed { status },
                    ..
                } = handle.eq_rx.recv().await.expect("actor event")
                {
                    assert_eq!(session_id, selected_id);
                    if prompt == "fault probe" {
                        assert!(matches!(
                            status,
                            TurnCompletionStatus::Error { message }
                                if message.contains("i334 injected fault")
                        ));
                    } else {
                        assert!(matches!(
                            status,
                            TurnCompletionStatus::Success { final_text, .. }
                                if final_text == "recovered"
                        ));
                    }
                    turns.push(turn_id);
                    break;
                }
            }
            assert!(SessionRuntimeLease::acquire(&session.file_path).is_err());
            assert_eq!(
                model.0.load(std::sync::atomic::Ordering::SeqCst),
                turns.len()
            );
        }
        handle
            .sq_tx
            .send(SessionOp::Shutdown)
            .await
            .expect("shutdown");
        turns
    };
    let ((), turns) = tokio::time::timeout(Duration::from_secs(30), async {
        tokio::join!(actor.run(), drive)
    })
    .await
    .expect("bounded CLI fault recovery");
    assert_ne!(turns[0], turns[1]);
    let _lease = SessionRuntimeLease::acquire(&session.file_path).expect("released actor lease");
    let reopened = manager.get_session(&session.id).expect("reopen selected");
    assert_eq!(reopened.file_path, session.file_path);
    let outcomes = reopened
        .read_turn_transcript_outcomes()
        .expect("read outcomes");
    assert_eq!(
        outcomes,
        [
            talos_session::TurnTranscriptOutcomeRecord::new(
                turns[0].clone(),
                talos_session::TurnTranscriptOutcome::Error,
            ),
            talos_session::TurnTranscriptOutcomeRecord::new(
                turns[1].clone(),
                talos_session::TurnTranscriptOutcome::Success,
            ),
        ]
    );
    let history = reopened.read_messages().expect("read history");
    assert_eq!(
        history
            .iter()
            .filter(|message| matches!(message, Message::User { content } if content == "explicit recovery"))
            .count(),
        1
    );
    assert!(history.iter().any(
        |message| matches!(message, Message::Assistant { content, .. } if content == "recovered")
    ));
    assert_eq!(
        foreign.snapshot_bytes().expect("foreign bytes"),
        foreign_bytes
    );
}
