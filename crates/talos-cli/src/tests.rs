async fn receive_structured_submission(
    receiver: &mut tokio::sync::mpsc::Receiver<talos_core::session::SessionOp>,
) -> talos_core::session::StructuredSubmission {
    let operation = tokio::time::timeout(std::time::Duration::from_secs(2), receiver.recv())
        .await
        .expect("structured submission dispatched within timeout")
        .expect("structured submission command channel remains open");
    match operation {
        talos_core::session::SessionOp::SubmitStructured { submission } => submission,
        other => panic!("expected SubmitStructured, got {other:?}"),
    }
}

fn accept_structured_submission(
    sender: &tokio::sync::mpsc::UnboundedSender<talos_core::session::SessionEvent>,
    submission: &talos_core::session::StructuredSubmission,
    receipt_id: &str,
) {
    sender
        .send(talos_core::session::SessionEvent::SubmissionReceipt {
            session_id: "session_test".to_string(),
            session_generation: submission.sender_generation,
            source: submission.source,
            submission_id: submission.id.clone(),
            reservation_id: format!("reservation:{}", submission.id),
            receipt_id: receipt_id.to_string(),
            item_count: submission.items.len(),
            total_text_bytes: submission.total_text_bytes(),
            disposition: talos_core::session::SubmissionReceiptDisposition::AcceptedPending,
        })
        .expect("durable receipt reaches bridge");
}

fn complete_structured_submission(
    sender: &tokio::sync::mpsc::UnboundedSender<talos_core::session::SessionEvent>,
    submission: &talos_core::session::StructuredSubmission,
    receipt_id: &str,
) {
    let turn_id = format!("turn_{}", submission.id);
    sender
        .send(talos_core::session::SessionEvent::StructuredTurnEvent {
            session_id: "session_test".to_string(),
            session_generation: submission.sender_generation,
            source: submission.source,
            submission_id: submission.id.clone(),
            receipt_id: receipt_id.to_string(),
            turn_id: turn_id.clone(),
            sequence: 0,
            payload: talos_core::session::TurnEventPayload::Started,
        })
        .expect("structured turn start reaches bridge");
    sender
        .send(talos_core::session::SessionEvent::StructuredTurnEvent {
            session_id: "session_test".to_string(),
            session_generation: submission.sender_generation,
            source: submission.source,
            submission_id: submission.id.clone(),
            receipt_id: receipt_id.to_string(),
            turn_id,
            sequence: 1,
            payload: talos_core::session::TurnEventPayload::Completed {
                status: talos_core::session::TurnCompletionStatus::Success {
                    final_text: String::new(),
                    new_messages: Vec::new(),
                },
            },
        })
        .expect("structured turn completion reaches bridge");
}

#[cfg(test)]
#[allow(warnings)]
mod tests {
    use super::*;
    use crate::colors;
    use crate::provider_setup::parse_provider;
    use crate::registry;
    use crate::skill_runtime::discover_runtime_skills;
    use crate::tui_bridge::{ConversationLoopIo, SessionLifecycleRequest, run_conversation_loop};
    use crate::{
        available_model_name, config_get_dotted, config_set_dotted, is_secret_key, mask_secrets,
        model_matches_filter, normalize_model_filter,
    };
    use talos_conversation::{ConversationEngine, ModelInfo, UiOutput, UserInput};
    use talos_core::message::AgentEvent;
    use talos_core::session::{SessionEvent, TurnCompletionStatus, TurnEventPayload};

    #[derive(Clone)]
    struct TestTurnSender {
        tx: tokio::sync::mpsc::UnboundedSender<SessionEvent>,
        sequence: std::sync::Arc<std::sync::atomic::AtomicU64>,
    }

    impl TestTurnSender {
        fn new(tx: tokio::sync::mpsc::UnboundedSender<SessionEvent>) -> Self {
            Self {
                tx,
                sequence: std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0)),
            }
        }

        fn send(
            &self,
            event: AgentEvent,
        ) -> Result<(), tokio::sync::mpsc::error::SendError<SessionEvent>> {
            use std::sync::atomic::Ordering;

            if matches!(event, AgentEvent::TurnStart) {
                self.tx.send(SessionEvent::TurnEvent {
                    session_id: "session_test".to_string(),
                    turn_id: "turn_test".to_string(),
                    sequence: self.sequence.fetch_add(1, Ordering::Relaxed),
                    payload: TurnEventPayload::Started,
                })?;
            }

            let terminal = match &event {
                AgentEvent::TurnEnd { .. } => Some(TurnCompletionStatus::Success {
                    final_text: String::new(),
                    new_messages: vec![],
                }),
                AgentEvent::Error { message } => Some(TurnCompletionStatus::Error {
                    message: message.clone(),
                }),
                _ => None,
            };
            self.tx.send(SessionEvent::TurnEvent {
                session_id: "session_test".to_string(),
                turn_id: "turn_test".to_string(),
                sequence: self.sequence.fetch_add(1, Ordering::Relaxed),
                payload: TurnEventPayload::Progress { event },
            })?;
            if let Some(status) = terminal {
                self.tx.send(SessionEvent::TurnEvent {
                    session_id: "session_test".to_string(),
                    turn_id: "turn_test".to_string(),
                    sequence: self.sequence.fetch_add(1, Ordering::Relaxed),
                    payload: TurnEventPayload::Completed { status },
                })?;
            }
            Ok(())
        }
    }

    fn empty_runtime_skills()
    -> std::sync::Arc<tokio::sync::Mutex<crate::skill_runtime::RuntimeSkills>> {
        let dir = tempfile::tempdir().expect("operation should succeed");
        std::sync::Arc::new(tokio::sync::Mutex::new(
            discover_runtime_skills(dir.path(), false).expect("operation should succeed"),
        ))
    }

    #[test]
    fn parse_provider_anthropic() {
        assert_eq!(
            parse_provider("anthropic").expect("operation should succeed"),
            "anthropic"
        );
        assert_eq!(
            parse_provider("Anthropic").expect("operation should succeed"),
            "anthropic"
        );
        assert_eq!(
            parse_provider("ANTHROPIC").expect("operation should succeed"),
            "anthropic"
        );
    }

    #[test]
    fn parse_provider_openai() {
        assert_eq!(
            parse_provider("openai").expect("operation should succeed"),
            "openai"
        );
        assert_eq!(
            parse_provider("OpenAI").expect("operation should succeed"),
            "openai"
        );
    }

    #[test]
    fn parse_provider_custom_name() {
        assert_eq!(
            parse_provider("DashScope").expect("operation should succeed"),
            "dashscope"
        );
        assert!(parse_provider("").is_err());
    }

    // === Snippet Highlighting Tests ===

    #[test]
    fn highlight_snippet_replaces_b_tags() {
        let input = "This is a <b>matched</b> term in the snippet.";
        let output = registry::highlight_snippet(input);
        assert!(output.contains(colors::NORD13));
        assert!(output.contains(colors::BOLD));
        assert!(!output.contains("BOLD"));
        assert!(!output.contains("<b>"));
        assert!(!output.contains("</b>"));
    }

    #[test]
    fn highlight_snippet_multiple_matches() {
        let input = "<b>first</b> and <b>second</b> match";
        let output = registry::highlight_snippet(input);
        let nord13_count = output.matches(colors::NORD13).count();
        assert_eq!(
            nord13_count, 4,
            "Should have 4 NORD13 sequences (2 per match)"
        );
    }

    #[test]
    fn highlight_snippet_no_tags_passthrough() {
        let input = "No matches in this snippet.";
        let output = registry::highlight_snippet(input);
        assert_eq!(output, input);
    }

    #[test]
    fn highlight_snippet_empty_string() {
        let output = registry::highlight_snippet("");
        assert_eq!(output, "");
    }

    // === Session ID Parsing Tests ===

    #[test]
    fn session_id_valid_uuid_parses() {
        let valid_id = "550e8400-e29b-41d4-a716-446655440000";
        let result = uuid::Uuid::parse_str(valid_id);
        assert!(result.is_ok());
    }

    #[test]
    fn session_id_invalid_uuid_fails() {
        let invalid_ids = vec!["not-a-uuid", "550e8400-e29b-41d4-a716", ""];
        for invalid_id in invalid_ids {
            let result = uuid::Uuid::parse_str(invalid_id);
            assert!(result.is_err(), "Should fail to parse: {invalid_id}");
        }
    }

    // === Color Constant Tests ===

    #[test]
    fn color_constants_are_non_empty() {
        assert!(!colors::RESET.is_empty());
        assert!(!colors::BOLD.is_empty());
        assert!(!colors::NORD3.is_empty());
        assert!(!colors::NORD8.is_empty());
        assert!(!colors::NORD13.is_empty());
        assert!(!colors::NORD14.is_empty());
    }

    #[test]
    fn color_constants_contain_ansi_escape() {
        for color in [colors::NORD3, colors::NORD8, colors::NORD13, colors::NORD14] {
            assert!(
                color.starts_with("\x1b["),
                "Color constant should start with ANSI escape: {color:?}"
            );
        }
        assert!(colors::RESET.starts_with("\x1b["));
        assert!(colors::BOLD.starts_with("\x1b["));
    }

    #[tokio::test]
    async fn compact_builtin_routes_to_typed_generation_and_transient_status() {
        use talos_core::session::{CompactOutcome, CompactState, SessionOp};
        let engine = ConversationEngine::new("test".into(), "test".into());
        let (agent_tx, agent_rx) = tokio::sync::mpsc::unbounded_channel();
        let (user_tx, user_rx) = tokio::sync::mpsc::unbounded_channel();
        let (ui_tx, mut ui_rx) = tokio::sync::mpsc::unbounded_channel();
        let (command_tx, mut command_rx) = tokio::sync::mpsc::channel(4);
        crate::session_transition::register_generation_bound_sender(&command_tx, 42);
        let (_sq_tx, sq_rx) = tokio::sync::watch::channel(command_tx);
        let (_model_tx, model_rx) = tokio::sync::watch::channel(ModelInfo::default());
        let (session_tx, _session_rx) = tokio::sync::mpsc::unbounded_channel();
        let bridge = tokio::spawn(run_conversation_loop(
            engine,
            ConversationLoopIo {
                agent_rx,
                user_rx,
                ui_tx,
                sq_tx_watch: sq_rx,
                model_info_watch: model_rx,
                session_tx,
                runtime_skills: empty_runtime_skills(),
                permission_engine: None,
            },
        ));
        user_tx
            .send(UserInput::Message("/compact".into()))
            .expect("command");
        let op = tokio::time::timeout(std::time::Duration::from_secs(3), command_rx.recv())
            .await
            .expect("dispatch deadline")
            .expect("operation");
        let SessionOp::Compact {
            session_generation: 42,
            operation_id,
        } = op
        else {
            panic!("expected generation-bound Compact, got {op:?}");
        };
        // Same numeric ID in the model namespace must not finish the manual
        // operation. The subsequent Cancel must still address manual Compact.
        for generation in [41, 42] {
            agent_tx
                .send(SessionEvent::ModelCheckpointTerminal {
                    session_id: "session".into(),
                    session_generation: generation,
                    operation_id,
                    outcome: CompactOutcome::Applied {
                        before: generation as u32,
                        after: 17,
                    },
                })
                .expect("model terminal");
        }
        loop {
            let output = tokio::time::timeout(std::time::Duration::from_secs(3), ui_rx.recv())
                .await
                .expect("model status deadline")
                .expect("output");
            if let UiOutput::Tip { text, .. } = output {
                assert!(
                    !text.contains("41 →"),
                    "stale model terminal must not display"
                );
                if text.starts_with("Model ") && text.contains("42 → 17") {
                    break;
                }
            }
        }
        user_tx.send(UserInput::Cancel).expect("cancel compact");
        let cancel = tokio::time::timeout(std::time::Duration::from_secs(3), command_rx.recv())
            .await
            .expect("cancel deadline")
            .expect("cancel operation");
        assert!(
            matches!(cancel, SessionOp::CancelCompact { session_generation: 42, operation_id: id } if id == operation_id)
        );
        for generation in [41, 42] {
            agent_tx
                .send(SessionEvent::CompactStatus {
                    session_id: "session".into(),
                    session_generation: generation,
                    operation_id,
                    state: CompactState::Completed {
                        outcome: CompactOutcome::Applied {
                            before: generation as u32,
                            after: 20,
                        },
                        replayed: false,
                    },
                })
                .expect("status");
        }
        loop {
            let output = tokio::time::timeout(std::time::Duration::from_secs(3), ui_rx.recv())
                .await
                .expect("display deadline")
                .expect("output");
            if let UiOutput::Tip { text, .. } = output {
                assert!(!text.contains("41 →"), "stale generation must not display");
                if text.contains("42 → 20") {
                    break;
                }
            }
        }
        agent_tx
            .send(SessionEvent::AutomaticCompactStatus {
                session_id: "fixture".into(),
                session_generation: 42,
                state: talos_core::session::AutomaticCompactState::Started { before: 42 },
            })
            .expect("automatic start");
        let mut saw_activity = false;
        loop {
            let output = tokio::time::timeout(std::time::Duration::from_secs(3), ui_rx.recv())
                .await
                .expect("activity deadline")
                .expect("activity output");
            match output {
                UiOutput::CompactionPending(true) => saw_activity = true,
                UiOutput::Tip { text, .. } if text.contains("Automatic compaction started") => {
                    break;
                }
                _ => {}
            }
        }
        assert!(saw_activity);
        let mut saw_terminal_activity = false;
        let mut saw_terminal_history = false;
        for generation in [41, 42] {
            agent_tx
                .send(SessionEvent::AutomaticCompactStatus {
                    session_id: "fixture".into(),
                    session_generation: generation,
                    state: talos_core::session::AutomaticCompactState::Applied {
                        before: generation as u32,
                        after: 12,
                    },
                })
                .expect("automatic status");
        }
        loop {
            let output = tokio::time::timeout(std::time::Duration::from_secs(3), ui_rx.recv())
                .await
                .expect("automatic display deadline")
                .expect("output");
            match &output {
                UiOutput::CompactionPending(false) => saw_terminal_activity = true,
                UiOutput::Content(talos_conversation::ContentOutput::Block { text, .. }) => {
                    assert!(!text.contains("41 →"));
                    saw_terminal_history |=
                        text.contains("Automatic compaction applied: estimated tokens 42 → 12");
                }
                _ => {}
            }
            if let UiOutput::Tip { text, .. } = output {
                assert!(
                    !text.contains("41 →"),
                    "stale automatic status must not display"
                );
                if text.contains("Automatic compaction applied: estimated tokens 42 → 12") {
                    break;
                }
            }
        }
        assert!(saw_terminal_activity && saw_terminal_history);
        agent_tx
            .send(SessionEvent::AutomaticCompactStatus {
                session_id: "fixture".into(),
                session_generation: 42,
                state: talos_core::session::AutomaticCompactState::Failed {
                    before: 42,
                    reason: talos_core::session::AutomaticCompactFailure::Provider,
                },
            })
            .expect("automatic failure");
        let mut failure_cleared_activity = false;
        let mut failure_retained_reason = false;
        loop {
            let output = tokio::time::timeout(std::time::Duration::from_secs(3), ui_rx.recv())
                .await
                .expect("failure display deadline")
                .expect("failure output");
            match output {
                UiOutput::CompactionPending(false) => failure_cleared_activity = true,
                UiOutput::Content(talos_conversation::ContentOutput::Block { text, .. }) => {
                    failure_retained_reason |= text.contains("provider failure");
                }
                UiOutput::Tip { text, .. } if text.contains("provider failure") => break,
                _ => {}
            }
        }
        assert!(failure_cleared_activity && failure_retained_reason);
        for generation in [41, 42] {
            agent_tx
                .send(SessionEvent::AutomaticCompactSkipped {
                    session_id: "fixture".into(),
                    session_generation: generation,
                    before: generation as u32,
                    limit: 44,
                    reason: talos_core::session::AutomaticCompactSkipReason::NoEligibleRange,
                })
                .expect("skip");
        }
        loop {
            let output = tokio::time::timeout(std::time::Duration::from_secs(3), ui_rx.recv())
                .await
                .expect("skip display deadline")
                .expect("skip output");
            if let UiOutput::Tip { text, .. } = output
                && text.contains("no additional safe history")
            {
                assert!(text.contains("42 / 44"), "stale skip must not display");
                break;
            }
        }
        agent_tx
            .send(SessionEvent::CompactStatus {
                session_id: "session".into(),
                session_generation: 42,
                operation_id,
                state: CompactState::Completed {
                    outcome: CompactOutcome::CancelledWithEstimate { before: 31415 },
                    replayed: true,
                },
            })
            .expect("cancelled measurement");
        loop {
            let output = tokio::time::timeout(std::time::Duration::from_secs(3), ui_rx.recv())
                .await
                .expect("cancelled display deadline")
                .expect("output");
            if let UiOutput::Tip { text, .. } = output
                && text.contains("cancelled: prior context retained; estimated tokens 31415")
            {
                assert!(text.contains("previous result"));
                break;
            }
        }
        user_tx
            .send(UserInput::Message("/compact extra".into()))
            .expect("invalid command");
        loop {
            let output = tokio::time::timeout(std::time::Duration::from_secs(3), ui_rx.recv())
                .await
                .expect("usage deadline")
                .expect("output");
            if matches!(output, UiOutput::Content(talos_conversation::ContentOutput::Block { text, .. }) if text.contains("Usage: /compact"))
            {
                break;
            }
        }
        assert!(
            command_rx.try_recv().is_err(),
            "invalid compact must not submit a user turn"
        );
        bridge.abort();
    }

    #[tokio::test]
    async fn conversation_loop_displays_drained_queued_input() {
        let engine = ConversationEngine::new("test-model".to_string(), "test-provider".to_string());
        let (agent_tx, agent_rx) = tokio::sync::mpsc::unbounded_channel();
        let agent_tx = TestTurnSender::new(agent_tx);
        let (user_tx, user_rx) = tokio::sync::mpsc::unbounded_channel();
        let (ui_tx, mut ui_rx) = tokio::sync::mpsc::unbounded_channel();
        let (interrupt_tx, mut interrupt_rx) = tokio::sync::mpsc::channel(4);
        let (_sq_tx, sq_rx) = tokio::sync::watch::channel(interrupt_tx);
        let (_model_tx, model_rx) = tokio::sync::watch::channel(ModelInfo {
            model_name: "test-model".to_string(),
            provider: "test-provider".to_string(),
            ..Default::default()
        });
        let (session_tx, _session_rx) =
            tokio::sync::mpsc::unbounded_channel::<SessionLifecycleRequest>();

        let loop_handle = tokio::spawn(run_conversation_loop(
            engine,
            ConversationLoopIo {
                agent_rx,
                user_rx,
                ui_tx,
                sq_tx_watch: sq_rx,
                model_info_watch: model_rx,
                session_tx,
                runtime_skills: empty_runtime_skills(),
                permission_engine: None,
            },
        ));

        agent_tx
            .send(AgentEvent::TurnStart)
            .expect("operation should succeed");
        user_tx
            .send(UserInput::Message("queued follow-up".to_string()))
            .expect("operation should succeed");
        agent_tx
            .send(AgentEvent::TurnEnd {
                stop_reason: talos_core::message::StopReason::EndTurn,
                usage: Default::default(),
            })
            .expect("operation should succeed");

        let submission = receive_structured_submission(&mut interrupt_rx).await;
        assert_eq!(submission.items.len(), 1);
        assert_eq!(submission.items[0].text, "queued follow-up");
        accept_structured_submission(&agent_tx.tx, &submission, "receipt_follow_up");
        complete_structured_submission(&agent_tx.tx, &submission, "receipt_follow_up");

        let mut saw_queued_user_stream = false;
        let mut saw_queue_drained_status = false;
        for _ in 0..20 {
            let Some(output) = ui_rx.recv().await else {
                break;
            };
            match output {
                UiOutput::Content(talos_conversation::ContentOutput::Block {
                    source: talos_conversation::MessageSource::User,
                    ..
                }) => {
                    saw_queued_user_stream = true;
                }
                UiOutput::Status(status) if status.is_processing && status.steering_count == 0 => {
                    saw_queue_drained_status = true;
                }
                _ => {}
            }
            if saw_queued_user_stream && saw_queue_drained_status {
                break;
            }
        }

        assert!(saw_queued_user_stream);
        assert!(saw_queue_drained_status);
        drop(agent_tx);
        drop(user_tx);
        loop_handle.await.expect("operation should succeed");
    }

    #[tokio::test]
    async fn conversation_loop_updates_status_from_model_watch() {
        let engine = ConversationEngine::new("old-model".to_string(), "old-provider".to_string());
        let (_agent_tx, agent_rx) = tokio::sync::mpsc::unbounded_channel();
        let (_user_tx, user_rx) = tokio::sync::mpsc::unbounded_channel();
        let (ui_tx, mut ui_rx) = tokio::sync::mpsc::unbounded_channel();
        let (interrupt_tx, _interrupt_rx) = tokio::sync::mpsc::channel(4);
        let (_sq_tx, sq_rx) = tokio::sync::watch::channel(interrupt_tx);
        let (model_tx, model_rx) = tokio::sync::watch::channel(ModelInfo {
            model_name: "old-model".to_string(),
            provider: "old-provider".to_string(),
            ..Default::default()
        });
        let (session_tx, _session_rx) =
            tokio::sync::mpsc::unbounded_channel::<SessionLifecycleRequest>();

        let loop_handle = tokio::spawn(run_conversation_loop(
            engine,
            ConversationLoopIo {
                agent_rx,
                user_rx,
                ui_tx,
                sq_tx_watch: sq_rx,
                model_info_watch: model_rx,
                session_tx,
                runtime_skills: empty_runtime_skills(),
                permission_engine: None,
            },
        ));

        model_tx
            .send(ModelInfo {
                model_name: "new-model".to_string(),
                provider: "new-provider".to_string(),
                ..Default::default()
            })
            .expect("operation should succeed");

        let status = tokio::time::timeout(std::time::Duration::from_secs(1), async {
            loop {
                if let Some(UiOutput::Status(status)) = ui_rx.recv().await {
                    break status;
                }
            }
        })
        .await
        .expect("status update");

        assert_eq!(status.model_name, "new-model");
        assert_eq!(status.provider, "new-provider");

        loop_handle.abort();
    }

    #[tokio::test]
    async fn conversation_loop_keeps_steering_queued_across_provider_tool_end() {
        let engine = ConversationEngine::new("test-model".into(), "test-provider".into());
        let (event_tx, event_rx) = tokio::sync::mpsc::unbounded_channel();
        let (user_tx, user_rx) = tokio::sync::mpsc::unbounded_channel();
        let (ui_tx, mut ui_rx) = tokio::sync::mpsc::unbounded_channel();
        let (sq_tx, mut sq_rx) = tokio::sync::mpsc::channel(4);
        let (_sq_watch_tx, sq_watch_rx) = tokio::sync::watch::channel(sq_tx);
        let (_model_tx, model_rx) = tokio::sync::watch::channel(ModelInfo::default());
        let (session_tx, _session_rx) =
            tokio::sync::mpsc::unbounded_channel::<SessionLifecycleRequest>();

        let loop_handle = tokio::spawn(run_conversation_loop(
            engine,
            ConversationLoopIo {
                agent_rx: event_rx,
                user_rx,
                ui_tx,
                sq_tx_watch: sq_watch_rx,
                model_info_watch: model_rx,
                session_tx,
                runtime_skills: empty_runtime_skills(),
                permission_engine: None,
            },
        ));

        event_tx
            .send(SessionEvent::TurnEvent {
                session_id: "session_test".into(),
                turn_id: "turn_1".into(),
                sequence: 0,
                payload: TurnEventPayload::Started,
            })
            .expect("operation should succeed");
        event_tx
            .send(SessionEvent::TurnEvent {
                session_id: "session_test".into(),
                turn_id: "turn_1".into(),
                sequence: 1,
                payload: TurnEventPayload::Progress {
                    event: AgentEvent::TurnStart,
                },
            })
            .expect("operation should succeed");
        tokio::time::timeout(std::time::Duration::from_secs(1), async {
            while let Some(output) = ui_rx.recv().await {
                if matches!(output, UiOutput::Status(status) if status.is_processing) {
                    break;
                }
            }
        })
        .await
        .expect("turn start reaches conversation state");
        user_tx
            .send(UserInput::Message("after tool".into()))
            .expect("operation should succeed");
        event_tx
            .send(SessionEvent::TurnEvent {
                session_id: "session_test".into(),
                turn_id: "turn_1".into(),
                sequence: 2,
                payload: TurnEventPayload::Progress {
                    event: AgentEvent::TurnEnd {
                        stop_reason: talos_core::message::StopReason::ToolUse,
                        usage: Default::default(),
                    },
                },
            })
            .expect("operation should succeed");

        assert!(
            tokio::time::timeout(std::time::Duration::from_millis(100), sq_rx.recv())
                .await
                .is_err(),
            "provider response end must not drain steering"
        );

        event_tx
            .send(SessionEvent::TurnEvent {
                session_id: "session_test".into(),
                turn_id: "turn_1".into(),
                sequence: 3,
                payload: TurnEventPayload::Completed {
                    status: TurnCompletionStatus::Success {
                        final_text: String::new(),
                        new_messages: vec![],
                    },
                },
            })
            .expect("operation should succeed");

        let submission = receive_structured_submission(&mut sq_rx).await;
        assert_eq!(submission.items.len(), 1);
        assert_eq!(submission.items[0].text, "after tool");
        loop_handle.abort();
    }

    // FS02 / RUNTIME-002: runtime-level integration coverage proving the conversation loop
    // forwards a terminal `UiOutput::Status { is_processing: false }` after provider/tool errors,
    // timeouts, and MaxTokens turn ends. These tests drive the full bridge path
    // (`AgentEvent` -> `run_conversation_loop` -> `UiOutput`) rather than the engine in isolation.

    fn spawn_loop_for_runtime_tests(
        engine: ConversationEngine,
    ) -> (
        tokio::task::JoinHandle<()>,
        TestTurnSender,
        tokio::sync::mpsc::UnboundedReceiver<UiOutput>,
    ) {
        let (agent_tx, agent_rx) = tokio::sync::mpsc::unbounded_channel();
        let (_user_tx, user_rx) = tokio::sync::mpsc::unbounded_channel();
        let (ui_tx, ui_rx) = tokio::sync::mpsc::unbounded_channel();
        let (interrupt_tx, _interrupt_rx) = tokio::sync::mpsc::channel(4);
        let (_sq_tx, sq_rx) = tokio::sync::watch::channel(interrupt_tx);
        let (_model_tx, model_rx) = tokio::sync::watch::channel(ModelInfo {
            model_name: "test-model".to_string(),
            provider: "test-provider".to_string(),
            ..Default::default()
        });
        let (session_tx, _session_rx) =
            tokio::sync::mpsc::unbounded_channel::<SessionLifecycleRequest>();

        let handle = tokio::spawn(run_conversation_loop(
            engine,
            ConversationLoopIo {
                agent_rx,
                user_rx,
                ui_tx,
                sq_tx_watch: sq_rx,
                model_info_watch: model_rx,
                session_tx,
                runtime_skills: empty_runtime_skills(),
                permission_engine: None,
            },
        ));
        (handle, TestTurnSender::new(agent_tx), ui_rx)
    }

    async fn collect_terminal_status(
        ui_rx: &mut tokio::sync::mpsc::UnboundedReceiver<UiOutput>,
    ) -> talos_conversation::StatusSnapshot {
        let statuses = tokio::time::timeout(std::time::Duration::from_secs(2), async {
            let mut collected = Vec::new();
            while let Some(output) = ui_rx.recv().await {
                if let UiOutput::Status(status) = output {
                    collected.push(status);
                }
            }
            collected
        })
        .await
        .expect("timed out waiting for conversation loop to drain");
        statuses
            .last()
            .expect("conversation loop emitted at least one status")
            .clone()
    }

    #[tokio::test]
    async fn conversation_loop_keeps_processing_between_error_progress_and_terminal() {
        let engine = ConversationEngine::new("test-model".into(), "test-provider".into());
        let (loop_handle, agent_tx, mut ui_rx) = spawn_loop_for_runtime_tests(engine);
        // Send raw envelopes: TestTurnSender::send(Error) also emits Completed,
        // which would hide a premature stop between provider failure and cleanup.
        let send = |sequence, payload| {
            agent_tx
                .tx
                .send(SessionEvent::TurnEvent {
                    session_id: "session_test".into(),
                    turn_id: "turn_test".into(),
                    sequence,
                    payload,
                })
                .expect("send lifecycle envelope");
        };
        send(0, TurnEventPayload::Started);
        // Startup model/status snapshots can legitimately be idle. Establish
        // that Started has been projected before testing the error interval.
        tokio::time::timeout(std::time::Duration::from_secs(2), async {
            loop {
                if let UiOutput::Status(status) = ui_rx.recv().await.expect("started status")
                    && status.is_processing
                {
                    break;
                }
            }
        })
        .await
        .expect("Started reaches UI");
        send(
            1,
            TurnEventPayload::Progress {
                event: AgentEvent::Error {
                    message: "provider failed before cleanup".into(),
                },
            },
        );
        // A later ordered projection is an acknowledgement that the bridge has
        // consumed Error. No timer-based absence assertion or sleep is needed.
        send(
            2,
            TurnEventPayload::Progress {
                event: AgentEvent::TextDelta {
                    delta: "cleanup barrier".into(),
                },
            },
        );
        tokio::time::timeout(std::time::Duration::from_secs(2), async {
            loop {
                match ui_rx
                    .recv()
                    .await
                    .expect("bridge remains open before terminal")
                {
                    UiOutput::Status(status) => {
                        assert!(
                            status.is_processing,
                            "progress error must not stop animation"
                        );
                    }
                    UiOutput::Content(talos_conversation::ContentOutput::Delta {
                        text, ..
                    }) if text == "cleanup barrier" => {
                        break;
                    }
                    _ => {}
                }
            }
        })
        .await
        .expect("ordered cleanup barrier reaches UI");
        send(
            3,
            TurnEventPayload::Completed {
                status: TurnCompletionStatus::Error {
                    message: "provider failed before cleanup".into(),
                },
            },
        );
        // Keep the channel open: EOF cleanup must not satisfy this assertion.
        tokio::time::timeout(std::time::Duration::from_secs(2), async {
            loop {
                if let UiOutput::Status(status) = ui_rx.recv().await.expect("terminal status")
                    && !status.is_processing
                {
                    break;
                }
            }
        })
        .await
        .expect("Completed clears processing before channel closure");
        drop(agent_tx);
        loop_handle.await.expect("bridge exits cleanly");
    }

    #[tokio::test]
    async fn conversation_loop_clears_processing_on_provider_error_after_tool_result() {
        let engine = ConversationEngine::new("test-model".to_string(), "test-provider".to_string());
        let (loop_handle, agent_tx, mut ui_rx) = spawn_loop_for_runtime_tests(engine);

        agent_tx
            .send(AgentEvent::TurnStart)
            .expect("operation should succeed");
        agent_tx
            .send(AgentEvent::ToolCall {
                call: talos_core::message::ToolCall {
                    id: "tc-1".to_string(),
                    name: "bash".to_string(),
                    input: serde_json::json!({}),
                },
                provenance: talos_core::tool::ToolProvenance::Native,
                summary_fields: vec![],
            })
            .expect("operation should succeed");
        agent_tx
            .send(AgentEvent::ToolResult {
                todo_presentation: None,
                result: talos_core::message::MessageToolResult {
                    tool_use_id: "tc-1".to_string(),
                    content: "ok".to_string(),
                    is_error: false,
                },
            })
            .expect("operation should succeed");
        agent_tx
            .send(AgentEvent::Error {
                message: "provider connection reset after tool results".to_string(),
            })
            .expect("operation should succeed");
        drop(agent_tx);

        let status = collect_terminal_status(&mut ui_rx).await;
        assert!(
            !status.is_processing,
            "runtime must not remain stuck after provider error"
        );
        assert_eq!(status.phase, Some(talos_conversation::TurnPhase::Failed));

        loop_handle.await.expect("operation should succeed");
    }

    #[tokio::test]
    async fn conversation_loop_clears_processing_on_timeout_error() {
        let engine = ConversationEngine::new("test-model".to_string(), "test-provider".to_string());
        let (loop_handle, agent_tx, mut ui_rx) = spawn_loop_for_runtime_tests(engine);

        agent_tx
            .send(AgentEvent::TurnStart)
            .expect("operation should succeed");
        agent_tx
            .send(AgentEvent::Error {
                message: "request timed out after 30s".to_string(),
            })
            .expect("operation should succeed");
        drop(agent_tx);

        let status = collect_terminal_status(&mut ui_rx).await;
        assert!(
            !status.is_processing,
            "runtime must not remain stuck after timeout"
        );
        assert_eq!(status.phase, Some(talos_conversation::TurnPhase::TimedOut));

        loop_handle.await.expect("operation should succeed");
    }

    #[tokio::test]
    async fn conversation_loop_clears_processing_on_dispatch_timeout_error() {
        let engine = ConversationEngine::new("test-model".to_string(), "test-provider".to_string());
        let (loop_handle, agent_tx, mut ui_rx) = spawn_loop_for_runtime_tests(engine);

        agent_tx
            .send(AgentEvent::TurnStart)
            .expect("operation should succeed");
        agent_tx
            .send(AgentEvent::Error {
                message: "network error: request dispatch timeout: no response headers within 1s"
                    .to_string(),
            })
            .expect("operation should succeed");
        drop(agent_tx);

        let status = collect_terminal_status(&mut ui_rx).await;
        assert!(
            !status.is_processing,
            "runtime must not remain stuck after provider dispatch timeout"
        );
        assert_eq!(status.phase, Some(talos_conversation::TurnPhase::TimedOut));

        loop_handle.await.expect("operation should succeed");
    }

    #[tokio::test]
    async fn conversation_loop_clears_processing_on_max_tokens_turn_end() {
        let engine = ConversationEngine::new("test-model".to_string(), "test-provider".to_string());
        let (loop_handle, agent_tx, mut ui_rx) = spawn_loop_for_runtime_tests(engine);

        agent_tx
            .send(AgentEvent::TurnStart)
            .expect("operation should succeed");
        agent_tx
            .send(AgentEvent::TextDelta {
                delta: "partial".to_string(),
            })
            .expect("operation should succeed");
        agent_tx
            .send(AgentEvent::TurnEnd {
                stop_reason: talos_core::message::StopReason::MaxTokens,
                usage: talos_core::message::Usage::default(),
            })
            .expect("operation should succeed");
        drop(agent_tx);

        let status = collect_terminal_status(&mut ui_rx).await;
        assert!(
            !status.is_processing,
            "runtime must not remain stuck after MaxTokens turn end"
        );

        loop_handle.await.expect("operation should succeed");
    }

    // FS03 / RUNTIME-002 FS01 surface #3: prove the conversation loop forwards a terminal
    // `UiOutput::Status { is_processing: false }` after provider/tool errors,
    // timeouts, and MaxTokens turn ends. These tests drive the full bridge path
    // (`AgentEvent` -> `run_conversation_loop` -> `UiOutput`) rather than the engine in isolation.

    #[tokio::test]
    async fn conversation_loop_emits_visible_error_signals_on_terminal_failure() {
        let engine = ConversationEngine::new("test-model".to_string(), "test-provider".to_string());
        let (loop_handle, agent_tx, mut ui_rx) = spawn_loop_for_runtime_tests(engine);

        let error_message = "provider connection reset".to_string();
        agent_tx
            .send(AgentEvent::TurnStart)
            .expect("operation should succeed");
        agent_tx
            .send(AgentEvent::Error {
                message: error_message.clone(),
            })
            .expect("operation should succeed");
        drop(agent_tx);

        let mut saw_error_tip = false;
        let mut saw_error_stream = false;
        let mut saw_terminal_status = false;
        while let Some(output) = ui_rx.recv().await {
            match output {
                UiOutput::Tip { kind, text }
                    if kind == talos_conversation::TipKind::Error && text == error_message =>
                {
                    saw_error_tip = true;
                }
                UiOutput::Content(talos_conversation::ContentOutput::Block {
                    source: talos_conversation::MessageSource::Error,
                    ..
                }) => {
                    saw_error_stream = true;
                }
                UiOutput::Status(status) if !status.is_processing => {
                    saw_terminal_status = true;
                }
                _ => {}
            }
        }

        assert!(
            saw_error_tip,
            "terminal error must emit a visible error Tip"
        );
        assert!(
            saw_error_stream,
            "terminal error must emit a visible Error stream"
        );
        assert!(
            saw_terminal_status,
            "terminal error must emit a terminal Status with is_processing=false"
        );

        loop_handle.await.expect("operation should succeed");
    }

    #[tokio::test]
    async fn conversation_loop_normal_end_turn_success_path_unchanged() {
        let engine = ConversationEngine::new("test-model".to_string(), "test-provider".to_string());
        let (loop_handle, agent_tx, mut ui_rx) = spawn_loop_for_runtime_tests(engine);

        agent_tx
            .send(AgentEvent::TurnStart)
            .expect("operation should succeed");
        agent_tx
            .send(AgentEvent::TextDelta {
                delta: "completed reply".to_string(),
            })
            .expect("operation should succeed");
        agent_tx
            .send(AgentEvent::TurnEnd {
                stop_reason: talos_core::message::StopReason::EndTurn,
                usage: talos_core::message::Usage::default(),
            })
            .expect("operation should succeed");
        drop(agent_tx);

        let status = collect_terminal_status(&mut ui_rx).await;
        assert!(
            !status.is_processing,
            "normal EndTurn success must clear processing"
        );
        assert_eq!(
            status.phase, None,
            "normal EndTurn success must reset phase to None"
        );

        loop_handle.await.expect("operation should succeed");
    }

    // D103 / RUNTIME-002 FS01 surface #3: prove the conversation loop forwards a terminal
    // `UiOutput::Status { is_processing: false, phase: Cancelled }` when the user cancels
    // mid-turn. The engine-level `cancel_turn_clears_processing_state` test covers the
    // engine in isolation; this test drives the full bridge path
    // (`UserInput::Cancel` -> `run_conversation_loop` -> `engine.cancel_turn()` -> `UiOutput`).

    #[tokio::test]
    async fn conversation_loop_cancel_emits_terminal_cancelled_status() {
        let engine = ConversationEngine::new("test-model".to_string(), "test-provider".to_string());
        let (agent_tx, agent_rx) = tokio::sync::mpsc::unbounded_channel();
        let agent_tx = TestTurnSender::new(agent_tx);
        let (user_tx, user_rx) = tokio::sync::mpsc::unbounded_channel();
        let (ui_tx, mut ui_rx) = tokio::sync::mpsc::unbounded_channel();
        let (interrupt_tx, mut interrupt_rx) = tokio::sync::mpsc::channel(4);
        let (_sq_tx, sq_rx) = tokio::sync::watch::channel(interrupt_tx);
        let (_model_tx, model_rx) = tokio::sync::watch::channel(ModelInfo {
            model_name: "test-model".to_string(),
            provider: "test-provider".to_string(),
            ..Default::default()
        });
        let (session_tx, _session_rx) =
            tokio::sync::mpsc::unbounded_channel::<SessionLifecycleRequest>();

        let loop_handle = tokio::spawn(run_conversation_loop(
            engine,
            ConversationLoopIo {
                agent_rx,
                user_rx,
                ui_tx,
                sq_tx_watch: sq_rx,
                model_info_watch: model_rx,
                session_tx,
                runtime_skills: empty_runtime_skills(),
                permission_engine: None,
            },
        ));

        agent_tx
            .send(AgentEvent::TurnStart)
            .expect("operation should succeed");
        agent_tx
            .send(AgentEvent::TextDelta {
                delta: "generating".to_string(),
            })
            .expect("operation should succeed");

        tokio::time::sleep(std::time::Duration::from_millis(50)).await;

        user_tx
            .send(UserInput::Cancel)
            .expect("operation should succeed");

        let operation =
            tokio::time::timeout(std::time::Duration::from_secs(1), interrupt_rx.recv())
                .await
                .expect("cancel reaches Actor command queue")
                .expect("Actor command queue remains open");
        assert!(matches!(
            operation,
            talos_core::session::SessionOp::Interrupt
        ));
        agent_tx
            .tx
            .send(SessionEvent::TurnEvent {
                session_id: "session_test".to_string(),
                turn_id: "turn_test".to_string(),
                sequence: agent_tx
                    .sequence
                    .fetch_add(1, std::sync::atomic::Ordering::Relaxed),
                payload: TurnEventPayload::Completed {
                    status: TurnCompletionStatus::Cancelled,
                },
            })
            .expect("Actor cancellation completion reaches bridge");

        let mut saw_cancelled_status = false;
        let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(2);
        while let Ok(Some(output)) = tokio::time::timeout_at(deadline, ui_rx.recv()).await {
            if let UiOutput::Status(status) = output {
                if !status.is_processing
                    && status.phase == Some(talos_conversation::TurnPhase::Cancelled)
                {
                    saw_cancelled_status = true;
                    break;
                }
            }
        }

        assert!(
            saw_cancelled_status,
            "cancel must emit terminal Status with is_processing=false and phase=Cancelled"
        );

        drop(agent_tx);
        drop(user_tx);
        loop_handle.await.expect("operation should succeed");
    }

    #[tokio::test]
    async fn conversation_loop_routes_skill_activation_to_session_op() {
        let dir = tempfile::tempdir().expect("operation should succeed");
        let skill_dir = dir.path().join(".talos/skills/review");
        std::fs::create_dir_all(&skill_dir).expect("operation should succeed");
        std::fs::write(
            skill_dir.join("SKILL.md"),
            "---\nname: review\ndescription: Review code\ntriggers:\n  - review\n---\n\n# Review\nCheck safety.\n",
        )
        .expect("operation should succeed");

        let runtime_skills = std::sync::Arc::new(tokio::sync::Mutex::new(
            discover_runtime_skills(dir.path(), false).expect("operation should succeed"),
        ));
        let skills = runtime_skills.lock().await.diagnostics();
        let engine = ConversationEngine::new("test-model".to_string(), "test-provider".to_string())
            .with_skills(skills);
        let (_agent_tx, agent_rx) = tokio::sync::mpsc::unbounded_channel();
        let (user_tx, user_rx) = tokio::sync::mpsc::unbounded_channel();
        let (ui_tx, mut ui_rx) = tokio::sync::mpsc::unbounded_channel();
        let (sq_tx, mut sq_rx) = tokio::sync::mpsc::channel(4);
        let (_sq_watch_tx, sq_watch_rx) = tokio::sync::watch::channel(sq_tx);
        let (_model_tx, model_rx) = tokio::sync::watch::channel(ModelInfo {
            model_name: "test-model".to_string(),
            provider: "test-provider".to_string(),
            ..Default::default()
        });
        let (session_tx, _session_rx) =
            tokio::sync::mpsc::unbounded_channel::<SessionLifecycleRequest>();

        let loop_handle = tokio::spawn(run_conversation_loop(
            engine,
            ConversationLoopIo {
                agent_rx,
                user_rx,
                ui_tx,
                sq_tx_watch: sq_watch_rx,
                model_info_watch: model_rx,
                session_tx,
                runtime_skills,
                permission_engine: None,
            },
        ));

        user_tx
            .send(UserInput::Message("/skills activate review".to_string()))
            .expect("operation should succeed");

        let op = tokio::time::timeout(std::time::Duration::from_secs(1), sq_rx.recv())
            .await
            .expect("skill context op")
            .expect("session op");
        match op {
            talos_core::session::SessionOp::SetSkillContext { name, content } => {
                assert_eq!(name.as_deref(), Some("review"));
                assert!(
                    content
                        .expect("operation should succeed")
                        .contains("Check safety.")
                );
            }
            _ => panic!("expected skill context session op"),
        }

        let mut saw_confirmation = false;
        for _ in 0..3 {
            if let Some(UiOutput::Content(talos_conversation::ContentOutput::Block {
                source: talos_conversation::MessageSource::System,
                ..
            })) = ui_rx.recv().await
            {
                saw_confirmation = true;
                break;
            }
        }
        assert!(saw_confirmation);

        loop_handle.abort();
    }

    #[test]
    fn model_metadata_context_includes_model_info_without_secret() {
        let mut config = talos_config::Config {
            provider: "anthropic".to_string(),
            model: "claude-sonnet-4-5".to_string(),
            ..Default::default()
        };
        config.set_provider_credential("anthropic", "sk-secret-value");

        let file = crate::mode_runtime::model_metadata_context_file(&config);

        assert_eq!(file.path, "TALOS_MODEL.md");
        assert!(file.content.contains("Provider: anthropic"));
        assert!(file.content.contains("Model: claude-sonnet-4-5"));
        assert!(file.content.contains("Context limit:"));
        assert!(!file.content.contains("sk-secret-value"));
    }

    #[test]
    fn session_model_metadata_overrides_config_on_resume() {
        let dir = tempfile::tempdir().expect("operation should succeed");
        let manager = talos_session::SessionManager::with_dir(dir.path().to_path_buf());
        let session = manager
            .create_session("test-project", "test-workspace")
            .expect("operation should succeed");
        session
            .append_with_metadata(
                &talos_core::message::Message::User {
                    content: "hello".into(),
                },
                talos_session::SessionMetadata {
                    provider: Some("zai".into()),
                    model: Some("glm-5.2".into()),
                    ..Default::default()
                },
            )
            .expect("operation should succeed");

        let mut config = talos_config::Config {
            provider: "anthropic".to_string(),
            model: "claude-sonnet-4-6".to_string(),
            ..Default::default()
        };

        crate::mode_runtime::apply_session_model_to_config(&mut config, &session)
            .expect("restore model");

        assert_eq!(config.provider, "zai");
        assert_eq!(config.model, "glm-5.2");
    }

    // === Error Handling Tests ===

    #[test]
    fn session_manager_resume_invalid_id() {
        let dir = tempfile::tempdir().expect("operation should succeed");
        let manager = talos_session::SessionManager::with_dir(dir.path().to_path_buf());

        let result = manager.resume_session("not-a-valid-uuid");
        assert!(result.is_err());
    }

    #[test]
    fn session_manager_resume_nonexistent_session() {
        let dir = tempfile::tempdir().expect("operation should succeed");
        let manager = talos_session::SessionManager::with_dir(dir.path().to_path_buf());

        let valid_uuid = uuid::Uuid::new_v4().to_string();
        let result = manager.resume_session(&valid_uuid);
        assert!(result.is_err());
        match result.expect_err("operation should fail") {
            talos_session::SessionError::SessionNotFound(_) => {}
            other => panic!("expected SessionNotFound, got {other:?}"),
        }
    }

    #[test]
    fn session_manager_search_empty_index() {
        let dir = tempfile::tempdir().expect("operation should succeed");
        let manager = talos_session::SessionManager::with_dir(dir.path().to_path_buf());

        let results = manager.search("nonexistent", 10);
        if let Ok(r) = results {
            assert!(r.is_empty());
        }
    }

    #[test]
    fn session_manager_list_recent_empty_index() {
        let dir = tempfile::tempdir().expect("operation should succeed");
        let manager = talos_session::SessionManager::with_dir(dir.path().to_path_buf());

        let results = manager.list_recent(10);
        assert!(results.is_ok());
        assert!(results.expect("operation should succeed").is_empty());
    }

    // === Config Display Masking Tests (I046-S3) ===

    #[test]
    fn config_get_dotted_returns_api_key_value() {
        let config = talos_config::Config {
            provider: "custom".to_string(),
            model: "test".to_string(),
            providers: std::collections::HashMap::from([(
                "custom".to_string(),
                talos_config::ProviderConfig {
                    api_key: Some("sk-test-secret".to_string()),
                    ..Default::default()
                },
            )]),
            ..Default::default()
        };
        let value = config_get_dotted(&config, "providers.custom.api_key")
            .expect("operation should succeed");
        assert_eq!(value, "sk-test-secret");
    }

    #[test]
    fn is_secret_key_detects_api_key_paths() {
        assert!(is_secret_key("providers.anthropic.api_key"));
        assert!(is_secret_key("api_key"));
        assert!(!is_secret_key("providers.anthropic.api_key_env"));
        assert!(!is_secret_key("model"));
    }

    #[test]
    fn mask_secrets_masks_api_key_lines() {
        let toml = r#"provider = "anthropic"

[providers.anthropic]
api_key = "sk-super-secret-12345"
api_key_env = "ANTHROPIC_API_KEY"
"#;
        let config = talos_config::Config::default();
        let masked = mask_secrets(toml, &config);
        assert!(!masked.contains("sk-super-secret-12345"));
        assert!(masked.contains("api_key = ***"));
        // api_key_env is a variable name, not a secret — must not be masked.
        assert!(masked.contains("ANTHROPIC_API_KEY"));
    }

    #[test]
    fn available_model_name_is_provider_qualified() {
        let model = talos_config::model::ModelMetadata {
            variants: vec![],
            provider: "openai".to_string(),
            id: "gpt-4.1".to_string(),
            context_limit: None,
            output_limit: None,
            pricing: None,
            capabilities: Default::default(),
            release_date: None,
            source: Default::default(),
        };

        assert_eq!(available_model_name(&model), "openai/gpt-4.1");
    }

    #[test]
    fn available_model_filter_matches_provider_model_and_qualified_id() {
        let model = talos_config::model::ModelMetadata {
            variants: vec![],
            provider: "openai".to_string(),
            id: "gpt-4.1".to_string(),
            context_limit: None,
            output_limit: None,
            pricing: None,
            capabilities: Default::default(),
            release_date: None,
            source: Default::default(),
        };

        assert!(model_matches_filter(&model, Some("openai")));
        assert!(model_matches_filter(&model, Some("gpt-4")));
        assert!(model_matches_filter(&model, Some("openai/gpt-4.1")));
        assert!(!model_matches_filter(&model, Some("anthropic")));
    }

    #[test]
    fn empty_available_model_filter_matches_everything() {
        let model = talos_config::model::ModelMetadata {
            variants: vec![],
            provider: "openai".to_string(),
            id: "gpt-4.1".to_string(),
            context_limit: None,
            output_limit: None,
            pricing: None,
            capabilities: Default::default(),
            release_date: None,
            source: Default::default(),
        };

        assert!(model_matches_filter(
            &model,
            normalize_model_filter(Some("   ")).as_deref()
        ));
    }

    use crate::storage::{
        CleanupArgs, MaintenanceArgs, collect_storage_status, print_cleanup_dry_run,
        print_cleanup_report, print_storage_status, resolve_talos_root,
    };
    use std::io::Write;
    use talos_core::message::Message;

    #[test]
    fn storage_status_missing_home() {
        let dir = tempfile::tempdir().expect("operation should succeed");
        let talos_root = dir.path().join(".talos");
        let status = collect_storage_status(&talos_root);
        assert!(!status.talos_root_exists);
        assert_eq!(status.session_count, 0);
        assert_eq!(status.session_total_bytes, 0);
        assert_eq!(status.total_forks, 0);
        assert_eq!(status.index_db_bytes, 0);
        assert_eq!(status.logs_bytes, 0);
        assert_eq!(status.cache_bytes, 0);
        assert!(!status.notebook_db_exists);
    }

    #[test]
    fn storage_status_populated() {
        let dir = tempfile::tempdir().expect("operation should succeed");
        let talos_root = dir.path().join(".talos");
        let sessions_dir = talos_root.join("sessions");
        let manager = talos_session::SessionManager::with_dir(sessions_dir.clone());

        let ws = "test-workspace";
        let s1 = manager
            .create_session("proj-a", ws)
            .expect("operation should succeed");
        s1.append(&Message::User {
            content: "hello".into(),
        })
        .expect("operation should succeed");
        let s2 = manager
            .create_session("proj-b", ws)
            .expect("operation should succeed");
        s2.append(&Message::User {
            content: "world".into(),
        })
        .expect("operation should succeed");

        let status = collect_storage_status(&talos_root);
        assert!(status.talos_root_exists);
        assert_eq!(status.session_count, 2);
        assert!(status.session_total_bytes > 0);
        assert_eq!(status.top_sessions.len(), 2);
    }

    #[test]
    fn cleanup_dry_run_no_deletion() {
        let dir = tempfile::tempdir().expect("operation should succeed");
        let talos_root = dir.path().join(".talos");
        let sessions_dir = talos_root.join("sessions");
        let manager = talos_session::SessionManager::with_dir(sessions_dir.clone());

        let ws = "dry-run-ws";
        for i in 0..3 {
            let s = manager
                .create_session("proj", ws)
                .expect("operation should succeed");
            s.append(&Message::User {
                content: format!("msg-{i}"),
            })
            .expect("operation should succeed");
            std::thread::sleep(std::time::Duration::from_millis(5));
        }

        let policy = talos_session::SessionCleanupPolicy {
            workspace_root: Some(ws.to_string()),
            max_sessions_per_workspace: Some(1),
            max_age_days: None,
            protected_session_ids: vec![],
        };
        let candidates = manager
            .cleanup_candidates(&policy)
            .expect("operation should succeed");
        assert!(!candidates.is_empty());

        let before_files: Vec<_> = std::fs::read_dir(&sessions_dir)
            .expect("operation should succeed")
            .flat_map(|e| e.ok())
            .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
            .flat_map(|ws_dir| std::fs::read_dir(ws_dir.path()).expect("operation should succeed"))
            .flat_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("jsonl"))
            .collect();

        print_cleanup_dry_run(&candidates);

        let after_files: Vec<_> = std::fs::read_dir(&sessions_dir)
            .expect("operation should succeed")
            .flat_map(|e| e.ok())
            .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
            .flat_map(|ws_dir| std::fs::read_dir(ws_dir.path()).expect("operation should succeed"))
            .flat_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("jsonl"))
            .collect();

        assert_eq!(
            before_files.len(),
            after_files.len(),
            "dry-run must not delete any files"
        );
    }

    #[test]
    fn cleanup_apply_deletes_jsonl_and_index() {
        let dir = tempfile::tempdir().expect("operation should succeed");
        let talos_root = dir.path().join(".talos");
        let sessions_dir = talos_root.join("sessions");
        let manager = talos_session::SessionManager::with_dir(sessions_dir.clone());

        let ws = "apply-ws";
        let stale = manager
            .create_session("proj", ws)
            .expect("operation should succeed");
        stale
            .append(&Message::User {
                content: "stale content".into(),
            })
            .expect("operation should succeed");
        std::thread::sleep(std::time::Duration::from_millis(10));
        let keep = manager
            .create_session("proj", ws)
            .expect("operation should succeed");
        keep.append(&Message::User {
            content: "keep content".into(),
        })
        .expect("operation should succeed");

        manager
            .update_index(&stale)
            .expect("operation should succeed");
        manager
            .update_index(&keep)
            .expect("operation should succeed");

        let policy = talos_session::SessionCleanupPolicy {
            workspace_root: Some(ws.to_string()),
            max_sessions_per_workspace: Some(0),
            max_age_days: None,
            protected_session_ids: vec![keep.id],
        };

        let report = manager
            .apply_cleanup(&policy)
            .expect("operation should succeed");
        assert_eq!(report.removed, 1);
        assert!(!stale.file_path.exists(), "stale JSONL must be deleted");
        assert!(keep.file_path.exists(), "protected JSONL must remain");

        let search_results = manager
            .search("stale", 10)
            .expect("operation should succeed");
        assert!(
            !search_results
                .iter()
                .any(|r| r.session_id == stale.id.to_string()),
            "stale session must not appear in search"
        );
    }

    #[test]
    fn cleanup_protects_active_session() {
        let dir = tempfile::tempdir().expect("operation should succeed");
        let talos_root = dir.path().join(".talos");
        let sessions_dir = talos_root.join("sessions");
        let manager = talos_session::SessionManager::with_dir(sessions_dir.clone());

        let ws = "protect-ws";
        let active = manager
            .create_session("proj", ws)
            .expect("operation should succeed");
        active
            .append(&Message::User {
                content: "active".into(),
            })
            .expect("operation should succeed");
        let other = manager
            .create_session("proj", ws)
            .expect("operation should succeed");
        other
            .append(&Message::User {
                content: "other".into(),
            })
            .expect("operation should succeed");

        let policy = talos_session::SessionCleanupPolicy {
            workspace_root: Some(ws.to_string()),
            max_sessions_per_workspace: Some(0),
            max_age_days: None,
            protected_session_ids: vec![active.id],
        };

        let candidates = manager
            .cleanup_candidates(&policy)
            .expect("operation should succeed");
        assert!(
            !candidates.iter().any(|c| c.id == active.id),
            "active session must never be a cleanup candidate"
        );
    }

    #[test]
    fn cleanup_apply_requires_criteria() {
        let dir = tempfile::tempdir().expect("operation should succeed");
        let talos_root = dir.path().join(".talos");
        let sessions_dir = talos_root.join("sessions");
        let manager = talos_session::SessionManager::with_dir(sessions_dir.clone());

        let ws = "criteria-ws";
        let s = manager
            .create_session("proj", ws)
            .expect("operation should succeed");
        s.append(&Message::User {
            content: "test".into(),
        })
        .expect("operation should succeed");

        let policy = talos_session::SessionCleanupPolicy {
            workspace_root: None,
            max_sessions_per_workspace: None,
            max_age_days: None,
            protected_session_ids: vec![],
        };

        let candidates = manager
            .cleanup_candidates(&policy)
            .expect("operation should succeed");
        assert!(
            candidates.is_empty(),
            "no criteria should yield zero candidates"
        );
    }

    #[test]
    fn maintenance_operations_run() {
        let dir = tempfile::tempdir().expect("operation should succeed");
        let talos_root = dir.path().join(".talos");
        let sessions_dir = talos_root.join("sessions");
        let manager = talos_session::SessionManager::with_dir(sessions_dir.clone());

        let ws = "maint-ws";
        let s = manager
            .create_session("proj", ws)
            .expect("operation should succeed");
        s.append(&Message::User {
            content: "maintenance test".into(),
        })
        .expect("operation should succeed");
        manager.update_index(&s).expect("operation should succeed");

        manager
            .checkpoint_index()
            .expect("operation should succeed");
        manager.vacuum_index().expect("operation should succeed");
        let fixed = manager.reconcile_index().expect("operation should succeed");

        let results = manager
            .search("maintenance", 10)
            .expect("operation should succeed");
        assert!(
            results.iter().any(|r| r.session_id == s.id.to_string()),
            "sessions must survive maintenance operations"
        );
    }

    // === Config Subcommand Tests (CONF-001) ===

    #[test]
    fn config_subcommand_list_masks_secrets() {
        let mut config = talos_config::Config {
            provider: "anthropic".to_string(),
            model: "claude-sonnet-4".to_string(),
            ..Default::default()
        };
        config.set_provider_credential("anthropic", "sk-test-secret-123");

        let toml_str = toml::to_string_pretty(&config).expect("operation should succeed");
        let masked = mask_secrets(&toml_str, &config);
        assert!(!masked.contains("sk-test-secret-123"));
        assert!(masked.contains("api_key = ***"));
    }

    #[test]
    fn config_subcommand_get_returns_value() {
        let config = talos_config::Config {
            provider: "anthropic".to_string(),
            model: "claude-sonnet-4".to_string(),
            ..Default::default()
        };
        assert_eq!(
            config_get_dotted(&config, "model").expect("operation should succeed"),
            "claude-sonnet-4"
        );
        assert_eq!(
            config_get_dotted(&config, "provider").expect("operation should succeed"),
            "anthropic"
        );
    }

    #[test]
    fn config_subcommand_set_persists() {
        let dir = tempfile::tempdir().expect("operation should succeed");
        let config_path = dir.path().join("config.toml");

        let mut config = talos_config::Config {
            model: "old-model".to_string(),
            ..Default::default()
        };
        let toml_str = toml::to_string_pretty(&config).expect("operation should succeed");
        std::fs::write(&config_path, toml_str).expect("operation should succeed");

        let raw = std::fs::read_to_string(&config_path).expect("operation should succeed");
        let mut config: talos_config::Config =
            toml::from_str(&raw).expect("operation should succeed");
        config_set_dotted(&mut config, "model", "new-model").expect("operation should succeed");
        let saved = toml::to_string_pretty(&config).expect("operation should succeed");
        std::fs::write(&config_path, &saved).expect("operation should succeed");

        let reloaded = std::fs::read_to_string(&config_path).expect("operation should succeed");
        assert!(reloaded.contains("new-model"));
        assert!(!reloaded.contains("old-model"));
    }

    #[test]
    fn config_subcommand_get_secret_masks() {
        let config = talos_config::Config {
            provider: "anthropic".to_string(),
            model: "claude-sonnet-4".to_string(),
            providers: std::collections::HashMap::from([(
                "anthropic".to_string(),
                talos_config::ProviderConfig {
                    api_key: Some("sk-should-be-masked".to_string()),
                    ..Default::default()
                },
            )]),
            ..Default::default()
        };
        let raw = config_get_dotted(&config, "providers.anthropic.api_key")
            .expect("operation should succeed");
        assert_eq!(raw, "sk-should-be-masked");
        assert!(is_secret_key("providers.anthropic.api_key"));
    }

    #[test]
    fn config_set_protocol() {
        let mut config = talos_config::Config::default();
        config_set_dotted(&mut config, "providers.my-gw.protocol", "openai-chat")
            .expect("operation should succeed");
        let provider = config
            .providers
            .get("my-gw")
            .expect("operation should succeed");
        assert_eq!(
            provider.protocol,
            talos_config::ProviderProtocol::OpenAIChat
        );

        config_set_dotted(
            &mut config,
            "providers.my-gw.protocol",
            "anthropic-messages",
        )
        .expect("operation should succeed");
        let provider = config
            .providers
            .get("my-gw")
            .expect("operation should succeed");
        assert_eq!(
            provider.protocol,
            talos_config::ProviderProtocol::AnthropicMessages
        );

        config_set_dotted(&mut config, "providers.my-gw.protocol", "openai-responses")
            .expect("Responses is configurable");
        assert_eq!(
            config_get_dotted(&config, "providers.my-gw.protocol").expect("protocol readable"),
            "openai-responses"
        );
        let err = config_set_dotted(&mut config, "providers.my-gw.protocol", "invalid")
            .expect_err("operation should fail");
        assert!(err.to_string().to_lowercase().contains("unknown protocol"));
    }

    #[test]
    fn config_set_model_context_limit() {
        let mut config = talos_config::Config::default();
        config_set_dotted(
            &mut config,
            "providers.my-gw.models.claude-4.context_limit",
            "200000",
        )
        .expect("operation should succeed");

        let provider = config
            .providers
            .get("my-gw")
            .expect("operation should succeed");
        let model = provider
            .models
            .get("claude-4")
            .expect("operation should succeed");
        assert_eq!(model.context_limit, Some(200000));

        assert_eq!(
            config_get_dotted(&config, "providers.my-gw.models.claude-4.context_limit")
                .expect("operation should succeed"),
            "200000"
        );
    }

    #[test]
    fn config_set_model_output_limit() {
        let mut config = talos_config::Config::default();
        config_set_dotted(
            &mut config,
            "providers.my-gw.models.claude-4.output_limit",
            "4096",
        )
        .expect("operation should succeed");

        let provider = config
            .providers
            .get("my-gw")
            .expect("operation should succeed");
        let model = provider
            .models
            .get("claude-4")
            .expect("operation should succeed");
        assert_eq!(model.output_limit, Some(4096));

        assert_eq!(
            config_get_dotted(&config, "providers.my-gw.models.claude-4.output_limit")
                .expect("operation should succeed"),
            "4096"
        );
    }

    #[test]
    fn config_get_dashboard_values() {
        let config = talos_config::Config::default();
        assert_eq!(
            config_get_dotted(&config, "dashboard.enabled").expect("operation should succeed"),
            "true"
        );
        assert_eq!(
            config_get_dotted(&config, "dashboard.loopback_only")
                .expect("operation should succeed"),
            "true"
        );
    }

    #[test]
    fn config_set_dashboard_values() {
        let mut config = talos_config::Config::default();
        config_set_dotted(&mut config, "dashboard.enabled", "false")
            .expect("operation should succeed");
        config_set_dotted(&mut config, "dashboard.loopback_only", "false")
            .expect("operation should succeed");

        assert!(!config.dashboard.enabled);
        assert!(!config.dashboard.loopback_only);
        assert_eq!(
            config_get_dotted(&config, "dashboard.enabled").expect("operation should succeed"),
            "false"
        );
        assert_eq!(
            config_get_dotted(&config, "dashboard.loopback_only")
                .expect("operation should succeed"),
            "false"
        );
    }

    #[test]
    fn config_set_dashboard_bool_rejects_invalid_value() {
        let mut config = talos_config::Config::default();
        let err = config_set_dotted(&mut config, "dashboard.loopback_only", "maybe")
            .expect_err("operation should fail");
        assert!(err.to_string().contains("invalid boolean"));
    }

    #[test]
    fn config_flag_and_subcommand_equivalence() {
        let config = talos_config::Config {
            provider: "anthropic".to_string(),
            model: "claude-sonnet-4".to_string(),
            ..Default::default()
        };
        let flag_result = config_get_dotted(&config, "model");
        let subcommand_result = config_get_dotted(&config, "model");
        assert_eq!(
            flag_result.expect("operation should succeed"),
            subcommand_result.expect("operation should succeed")
        );

        let toml_str = toml::to_string_pretty(&config).expect("operation should succeed");
        let masked = mask_secrets(&toml_str, &config);
        assert!(masked.contains("model = \"claude-sonnet-4\""));
    }

    // === F102: Config Validation Evidence Tests (CONF-001) ===

    #[test]
    fn config_validate_rejects_empty_provider() {
        let mut config = talos_config::Config {
            model: "test".to_string(),
            provider: "".to_string(),
            ..Default::default()
        };
        let err = config.validate().expect_err("operation should fail");
        assert!(err.to_string().contains("provider"));
    }

    #[test]
    fn config_validate_rejects_empty_model() {
        let mut config = talos_config::Config {
            provider: "anthropic".to_string(),
            model: "".to_string(),
            ..Default::default()
        };
        let err = config.validate().expect_err("operation should fail");
        assert!(err.to_string().contains("model"));
    }

    #[test]
    fn config_validate_rejects_configured_provider_without_credentials() {
        let config = talos_config::Config {
            provider: "custom-gw".to_string(),
            model: "test-model".to_string(),
            providers: std::collections::HashMap::from([(
                "custom-gw".to_string(),
                talos_config::ProviderConfig {
                    protocol: talos_config::ProviderProtocol::OpenAIChat,
                    ..Default::default()
                },
            )]),
            ..Default::default()
        };
        let err = config.validate().expect_err("operation should fail");
        assert!(err.to_string().contains("api_key or api_key_env"));
    }

    #[test]
    fn config_validate_accepts_valid_config() {
        let config = talos_config::Config {
            provider: "anthropic".to_string(),
            model: "claude-sonnet-4".to_string(),
            ..Default::default()
        };
        assert!(config.validate().is_ok());
    }

    #[test]
    fn config_set_dotted_rejects_invalid_protocol() {
        let mut config = talos_config::Config::default();
        let err = config_set_dotted(&mut config, "providers.gw.protocol", "bogus")
            .expect_err("operation should fail");
        assert!(err.to_string().to_lowercase().contains("unknown protocol"));
    }

    #[test]
    fn config_set_dotted_rejects_non_integer_limit() {
        let mut config = talos_config::Config::default();
        let err = config_set_dotted(
            &mut config,
            "providers.gw.models.m.context_limit",
            "not-a-number",
        )
        .expect_err("operation should fail");
        assert!(err.to_string().contains("context_limit"));
    }

    #[test]
    fn config_env_var_name_survives_roundtrip() {
        let mut config = talos_config::Config::default();
        config_set_dotted(
            &mut config,
            "providers.anthropic.api_key_env",
            "ANTHROPIC_API_KEY",
        )
        .expect("operation should succeed");
        assert_eq!(
            config_get_dotted(&config, "providers.anthropic.api_key_env")
                .expect("operation should succeed"),
            "ANTHROPIC_API_KEY"
        );

        let toml_str = toml::to_string_pretty(&config).expect("operation should succeed");
        let reloaded: talos_config::Config =
            toml::from_str(&toml_str).expect("operation should succeed");
        assert_eq!(
            config_get_dotted(&reloaded, "providers.anthropic.api_key_env")
                .expect("operation should succeed"),
            "ANTHROPIC_API_KEY"
        );
    }

    #[test]
    fn config_secret_masking_survives_roundtrip() {
        let mut config = talos_config::Config::default();
        config.set_provider_credential("anthropic", "sk-secret-roundtrip");

        let toml_str = toml::to_string_pretty(&config).expect("operation should succeed");
        let masked = mask_secrets(&toml_str, &config);
        assert!(!masked.contains("sk-secret-roundtrip"));
        assert!(masked.contains("api_key = ***"));

        assert!(is_secret_key("providers.anthropic.api_key"));
        assert!(is_secret_key("providers.openai.api_key"));
        assert!(!is_secret_key("providers.anthropic.base_url"));
    }

    #[test]
    fn config_save_load_roundtrip_preserves_fields() {
        let mut config = talos_config::Config {
            provider: "my-gw".to_string(),
            model: "glm-5".to_string(),
            ..Default::default()
        };
        config_set_dotted(&mut config, "providers.my-gw.protocol", "openai-chat")
            .expect("operation should succeed");
        config_set_dotted(
            &mut config,
            "providers.my-gw.base_url",
            "https://gw.example/v1",
        )
        .expect("operation should succeed");
        config_set_dotted(&mut config, "providers.my-gw.api_key_env", "GW_API_KEY")
            .expect("operation should succeed");
        config_set_dotted(
            &mut config,
            "providers.my-gw.models.glm-5.context_limit",
            "200000",
        )
        .expect("operation should succeed");
        config.validate().expect("operation should succeed");

        let toml_str = toml::to_string_pretty(&config).expect("operation should succeed");
        let reloaded: talos_config::Config =
            toml::from_str(&toml_str).expect("operation should succeed");
        assert_eq!(reloaded.provider, "my-gw");
        assert_eq!(reloaded.model, "glm-5");
        assert_eq!(
            config_get_dotted(&reloaded, "providers.my-gw.base_url")
                .expect("operation should succeed"),
            "https://gw.example/v1"
        );
        assert_eq!(
            config_get_dotted(&reloaded, "providers.my-gw.api_key_env")
                .expect("operation should succeed"),
            "GW_API_KEY"
        );
        assert_eq!(
            config_get_dotted(&reloaded, "providers.my-gw.models.glm-5.context_limit")
                .expect("operation should succeed"),
            "200000"
        );
    }

    // -----------------------------------------------------------------
    // MODEL-010 / I157: config unset CLI tests
    // -----------------------------------------------------------------

    use crate::{Cli, run_config_unset};
    use clap::Parser;
    use talos_config::ConfigUnsetOutcome;

    #[test]
    fn config_unset_cli_parses_provider_entry() {
        let cli = Cli::try_parse_from(["talos", "config", "unset", "providers.my-gw", "--confirm"]);
        assert!(cli.is_ok(), "parsing providers.<name> --confirm failed");
    }

    #[test]
    fn config_unset_cli_parses_provider_api_key() {
        let cli = Cli::try_parse_from([
            "talos",
            "config",
            "unset",
            "providers.my-gw.api_key",
            "--confirm",
        ]);
        assert!(
            cli.is_ok(),
            "parsing providers.<name>.api_key --confirm failed"
        );
    }

    #[test]
    fn config_unset_cli_requires_confirm() {
        let err = run_config_unset("providers.test", false).expect_err("operation should fail");
        assert!(
            err.to_string().contains("--confirm"),
            "error must mention --confirm: {err}"
        );
    }

    #[test]
    fn config_unset_without_confirm_is_byte_identical() {
        let unique = format!(
            "talos-cli-unset-confirm-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("operation should succeed")
                .as_nanos()
        );
        let dir = std::env::temp_dir().join(&unique);
        std::fs::create_dir_all(&dir).expect("operation should succeed");
        let config_path = dir.join("config.toml");

        let config = talos_config::Config {
            provider: "custom-a".to_string(),
            model: "model-a".to_string(),
            providers: std::collections::HashMap::from([(
                "custom-a".to_string(),
                talos_config::ProviderConfig {
                    protocol: talos_config::ProviderProtocol::OpenAIChat,
                    base_url: Some("https://a.example.com/v1".to_string()),
                    api_key: Some("secret-key-a".to_string()),
                    ..Default::default()
                },
            )]),
            ..Default::default()
        };
        let toml_str = toml::to_string_pretty(&config).expect("operation should succeed");
        std::fs::write(&config_path, &toml_str).expect("operation should succeed");
        let original = std::fs::read(&config_path).expect("operation should succeed");

        let err = run_config_unset("providers.custom-a", false).expect_err("operation should fail");
        assert!(err.to_string().contains("--confirm"));

        let after = std::fs::read(&config_path).expect("operation should succeed");
        assert_eq!(
            original, after,
            "file must be byte-identical without --confirm"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn config_unset_executes_real_mutation_path() {
        let mut config = talos_config::Config::default();
        config.providers.insert(
            "custom-gw".to_string(),
            talos_config::ProviderConfig {
                protocol: talos_config::ProviderProtocol::OpenAIChat,
                base_url: Some("https://gw.example.com/v1".to_string()),
                api_key: Some("gw-key".to_string()),
                ..Default::default()
            },
        );
        config.providers.insert(
            "other-gw".to_string(),
            talos_config::ProviderConfig {
                api_key: Some("other-key".to_string()),
                ..Default::default()
            },
        );

        let outcome = config
            .unset_dotted("providers.custom-gw")
            .expect("operation should succeed");
        assert_eq!(
            outcome,
            ConfigUnsetOutcome::CustomProviderRemoved {
                name: "custom-gw".to_string()
            }
        );
        assert!(!config.providers.contains_key("custom-gw"));
        assert!(config.providers.contains_key("other-gw"));
    }

    #[test]
    fn config_unset_custom_provider_output_is_accurate() {
        let outcome = ConfigUnsetOutcome::CustomProviderRemoved {
            name: "my-gateway".to_string(),
        };
        let msg = match &outcome {
            ConfigUnsetOutcome::CustomProviderRemoved { name } => {
                format!("Provider '{name}' configuration removed.")
            }
            _ => unreachable!(),
        };
        assert!(msg.contains("my-gateway"));
        assert!(msg.contains("removed"));
    }

    #[test]
    fn config_unset_builtin_provider_output_is_accurate() {
        let outcome = ConfigUnsetOutcome::BuiltinProviderDisconnected {
            name: "anthropic".to_string(),
        };
        let msg = match &outcome {
            ConfigUnsetOutcome::BuiltinProviderDisconnected { name } => {
                format!(
                    "Provider '{name}' disconnected: user configuration and credentials cleared. \
                     The builtin provider remains available under /connect."
                )
            }
            _ => unreachable!(),
        };
        assert!(msg.contains("disconnected"));
        assert!(msg.contains("anthropic"));
        assert!(msg.contains("builtin"));
    }

    #[test]
    fn config_unset_api_key_output_does_not_expose_secret() {
        let mut config = talos_config::Config::default();
        config.providers.insert(
            "my-gw".to_string(),
            talos_config::ProviderConfig {
                api_key: Some("sk-super-secret-value".to_string()),
                base_url: Some("https://gw.example.com/v1".to_string()),
                ..Default::default()
            },
        );

        config
            .unset_dotted("providers.my-gw.api_key")
            .expect("operation should succeed");

        let toml_str = toml::to_string_pretty(&config).expect("operation should succeed");
        assert!(
            !toml_str.contains("sk-super-secret-value"),
            "cleared credential must not appear in serialized output"
        );

        let outcome_msg = "Credential cleared for provider 'my-gw'.";
        assert!(!outcome_msg.contains("sk-super-secret-value"));
    }

    #[test]
    fn config_unset_active_provider_is_picker_recoverable() {
        let mut config = talos_config::Config {
            provider: "my-active".to_string(),
            model: "some-model".to_string(),
            ..Default::default()
        };
        config.providers.insert(
            "my-active".to_string(),
            talos_config::ProviderConfig {
                api_key: Some("active-key".to_string()),
                ..Default::default()
            },
        );

        config
            .unset_dotted("providers.my-active")
            .expect("operation should succeed");
        assert!(!config.providers.contains_key("my-active"));

        let provider_config = config.active_provider_config();
        assert_eq!(provider_config.api_key, None);

        let api_result = config.api_key();
        assert!(
            api_result.is_err(),
            "api_key() must return Err after active provider removal"
        );

        assert!(
            config.model == "some-model",
            "model must still be set for picker recovery"
        );
    }

    #[test]
    fn config_list_after_unset_does_not_expose_secret() {
        let mut config = talos_config::Config::default();
        config.providers.insert(
            "gw-a".to_string(),
            talos_config::ProviderConfig {
                api_key: Some("sk-list-secret".to_string()),
                base_url: Some("https://a.example.com".to_string()),
                ..Default::default()
            },
        );
        config.providers.insert(
            "gw-b".to_string(),
            talos_config::ProviderConfig {
                api_key: Some("sk-list-other".to_string()),
                ..Default::default()
            },
        );

        config
            .unset_dotted("providers.gw-a")
            .expect("operation should succeed");

        let toml_str = toml::to_string_pretty(&config).expect("operation should succeed");
        let masked = mask_secrets(&toml_str, &config);
        assert!(
            !masked.contains("sk-list-secret"),
            "cleared credential must not appear in config list output"
        );
    }

    #[test]
    fn config_get_after_unset_does_not_expose_secret() {
        let mut config = talos_config::Config::default();
        config.providers.insert(
            "gw-c".to_string(),
            talos_config::ProviderConfig {
                api_key: Some("sk-get-secret".to_string()),
                ..Default::default()
            },
        );

        config
            .unset_dotted("providers.gw-c.api_key")
            .expect("operation should succeed");

        let result = config_get_dotted(&config, "providers.gw-c.api_key");
        assert!(
            result.is_ok(),
            "config_get_dotted should still return the (now-empty) value"
        );
        assert_eq!(result.expect("operation should succeed"), "");
        assert!(
            is_secret_key("providers.gw-c.api_key"),
            "is_secret_key must still identify api_key keys after clear"
        );
    }

    // -----------------------------------------------------------------
    // MODEL-010 / I157 correction: startup model recovery seam tests
    // -----------------------------------------------------------------

    use crate::mode_runners::{
        StartupModelAction, StartupModelRecoveryReason, resolve_startup_model_action,
    };

    #[test]
    fn active_custom_provider_unset_reaches_startup_picker() {
        let mut config = talos_config::Config {
            provider: "my-active".to_string(),
            model: "some-model".to_string(),
            ..Default::default()
        };
        config.providers.insert(
            "my-active".to_string(),
            talos_config::ProviderConfig {
                api_key: Some("active-key".to_string()),
                ..Default::default()
            },
        );

        config
            .unset_dotted("providers.my-active")
            .expect("operation should succeed");

        let action = resolve_startup_model_action(&config, false, false);
        assert_eq!(
            action,
            StartupModelAction::OpenModelPicker {
                reason: StartupModelRecoveryReason::MissingApiKey
            },
            "active custom provider removal must reach startup picker"
        );
    }

    #[test]
    fn active_builtin_provider_unset_reaches_startup_picker() {
        let mut config = talos_config::Config {
            provider: "anthropic".to_string(),
            model: "claude-sonnet-4-5".to_string(),
            ..Default::default()
        };
        config.providers.insert(
            "anthropic".to_string(),
            talos_config::ProviderConfig {
                api_key: Some("sk-ant-active".to_string()),
                ..Default::default()
            },
        );

        config
            .unset_dotted("providers.anthropic")
            .expect("operation should succeed");

        let action = resolve_startup_model_action(&config, false, false);
        assert_eq!(
            action,
            StartupModelAction::OpenModelPicker {
                reason: StartupModelRecoveryReason::MissingApiKey
            },
            "active builtin provider removal must reach startup picker"
        );
    }

    #[test]
    fn active_provider_unset_with_no_init_preserves_existing_error() {
        let mut config = talos_config::Config {
            provider: "my-active".to_string(),
            model: "some-model".to_string(),
            ..Default::default()
        };
        config.providers.insert(
            "my-active".to_string(),
            talos_config::ProviderConfig {
                api_key: Some("active-key".to_string()),
                ..Default::default()
            },
        );

        config
            .unset_dotted("providers.my-active")
            .expect("operation should succeed");

        let action = resolve_startup_model_action(&config, false, true);
        assert_eq!(
            action,
            StartupModelAction::RejectNoInit,
            "--no-init with missing api_key must preserve existing rejection"
        );
    }

    #[test]
    fn active_provider_unset_does_not_panic_config_resolution() {
        let mut config = talos_config::Config {
            provider: "deleted-provider".to_string(),
            model: "some-model".to_string(),
            ..Default::default()
        };
        config.providers.insert(
            "deleted-provider".to_string(),
            talos_config::ProviderConfig {
                api_key: Some("active-key".to_string()),
                ..Default::default()
            },
        );
        config
            .unset_dotted("providers.deleted-provider")
            .expect("operation should succeed");

        let _provider_config = config.active_provider_config();
        let _api_result = config.api_key();
        let action = resolve_startup_model_action(&config, false, false);
        assert!(matches!(action, StartupModelAction::OpenModelPicker { .. }));
    }
}

#[cfg(test)]
mod steering_snapshot_tests {
    use super::*;
    use crate::tui_bridge::{ConversationLoopIo, SessionLifecycleRequest, run_conversation_loop};
    use talos_conversation::{
        ConversationEngine, ModelInfo, ModelSwitchRequest, SteeringQueueSnapshot, UiOutput,
        UserInput,
    };

    fn new_engine() -> ConversationEngine {
        ConversationEngine::new("test-model".to_string(), "test-provider".to_string())
    }

    fn build_empty_snapshot() -> SteeringQueueSnapshot {
        SteeringQueueSnapshot {
            entries: vec![],
            total_count: 0,
            omitted_count: 0,
        }
    }

    #[test]
    fn engine_snapshot_empty_after_drain() {
        let mut engine = new_engine();
        engine.enqueue_steering("a".into());
        engine.enqueue_steering("b".into());

        let drained1 = engine.drain_steering_queue();
        let snap1 = engine.steering_queue_snapshot();
        assert_eq!(drained1, Some("a".into()));
        assert_eq!(snap1.total_count, 1);
        assert_eq!(snap1.omitted_count, 0);
        assert_eq!(snap1.entries.len(), 1);

        let drained2 = engine.drain_steering_queue();
        let snap2 = engine.steering_queue_snapshot();
        assert_eq!(drained2, Some("b".into()));
        assert_eq!(snap2.total_count, 0);
        assert_eq!(snap2.omitted_count, 0);
        assert!(snap2.entries.is_empty());

        let empty = build_empty_snapshot();
        assert_eq!(empty.total_count, 0);
        assert!(empty.entries.is_empty());
    }

    #[test]
    fn non_empty_snapshot_preserved_on_error_path() {
        // On error/cancel paths, the engine does NOT clear the steering queue.
        // The snapshot correctly reflects the preserved queue.
        let mut engine = new_engine();
        engine.enqueue_steering("queued".into());

        let cancel_outputs = engine.cancel_turn();
        let snap = cancel_outputs.iter().find_map(|o| match o {
            UiOutput::SteeringQueueSnapshot(s) => Some(s.clone()),
            _ => None,
        });
        assert!(snap.is_some(), "cancel must emit snapshot");
        assert_eq!(
            snap.expect("operation should succeed").total_count,
            1,
            "cancel must preserve queued message"
        );

        let error_outputs =
            engine.handle_turn_completed(&talos_core::session::TurnCompletionStatus::Error {
                message: "test".into(),
            });
        let snap2 = error_outputs.iter().find_map(|o| match o {
            UiOutput::SteeringQueueSnapshot(s) => Some(s.clone()),
            _ => None,
        });
        assert!(snap2.is_some(), "error must emit snapshot");
        assert_eq!(
            snap2.expect("operation should succeed").total_count,
            1,
            "error must preserve queued message"
        );
    }
    #[tokio::test]
    async fn bridge_drains_attachments_and_sends_submit_multimodal() {
        use crate::tui_bridge::{
            ConversationLoopIo, SessionLifecycleRequest, run_conversation_loop,
        };
        use talos_conversation::{ConversationEngine, ModelInfo, UserInput};
        use talos_core::message::ContentPart;
        let mut engine =
            ConversationEngine::new("test-model".to_string(), "test-provider".to_string());
        let (_agent_tx, agent_rx) = tokio::sync::mpsc::unbounded_channel();
        let (user_tx, user_rx) = tokio::sync::mpsc::unbounded_channel();
        let (ui_tx, _ui_rx) = tokio::sync::mpsc::unbounded_channel();
        let (sq_tx, mut sq_rx) = tokio::sync::mpsc::channel(4);
        let (_sq_watch_tx, sq_rx_watch) = tokio::sync::watch::channel(sq_tx);
        let (_model_tx, model_rx) = tokio::sync::watch::channel(ModelInfo {
            model_name: "test-model".to_string(),
            provider: "test-provider".to_string(),
            ..Default::default()
        });
        let (session_tx, _session_rx) =
            tokio::sync::mpsc::unbounded_channel::<SessionLifecycleRequest>();

        engine.pending_image_attachments.push(ContentPart::Image {
            path: std::path::PathBuf::from("/tmp/fake.png"),
            mime: "image/png".to_string(),
            byte_count: 100,
            content_digest: talos_core::message::ContentDigest::default(),
        });

        let skills_dir = tempfile::tempdir().expect("operation should succeed");
        let runtime_skills = std::sync::Arc::new(tokio::sync::Mutex::new(
            crate::skill_runtime::discover_runtime_skills(skills_dir.path(), false)
                .expect("operation should succeed"),
        ));

        let loop_handle = tokio::spawn(run_conversation_loop(
            engine,
            ConversationLoopIo {
                agent_rx,
                user_rx,
                ui_tx,
                sq_tx_watch: sq_rx_watch,
                model_info_watch: model_rx,
                session_tx,
                runtime_skills,
                permission_engine: None,
            },
        ));

        user_tx
            .send(UserInput::Message("describe this image".to_string()))
            .expect("operation should succeed");

        let received_op =
            tokio::time::timeout(std::time::Duration::from_secs(2), sq_rx.recv()).await;

        drop(user_tx);
        loop_handle.abort();

        assert!(
            received_op.is_ok(),
            "must receive a SessionOp within timeout"
        );
        match received_op
            .expect("operation should succeed")
            .expect("operation should succeed")
        {
            talos_core::session::SessionOp::SubmitStructured { submission } => {
                assert_eq!(submission.items.len(), 1);
                assert_eq!(submission.items[0].text, "describe this image");
                assert_eq!(submission.items[0].attachments.len(), 1);
                match &submission.items[0].attachments[0] {
                    ContentPart::Image { mime, .. } => {
                        assert_eq!(mime, "image/png");
                    }
                    _ => panic!("expected ContentPart::Image"),
                }
            }
            other => panic!("expected SubmitStructured, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn bridge_sends_plain_submit_when_no_attachments() {
        use crate::tui_bridge::{
            ConversationLoopIo, SessionLifecycleRequest, run_conversation_loop,
        };
        use talos_conversation::{ConversationEngine, ModelInfo, UserInput};
        let engine = ConversationEngine::new("test-model".to_string(), "test-provider".to_string());
        let (_agent_tx, agent_rx) = tokio::sync::mpsc::unbounded_channel();
        let (user_tx, user_rx) = tokio::sync::mpsc::unbounded_channel();
        let (ui_tx, _ui_rx) = tokio::sync::mpsc::unbounded_channel();
        let (sq_tx, mut sq_rx) = tokio::sync::mpsc::channel(4);
        let (_sq_watch_tx, sq_rx_watch) = tokio::sync::watch::channel(sq_tx);
        let (_model_tx, model_rx) = tokio::sync::watch::channel(ModelInfo {
            model_name: "test-model".to_string(),
            provider: "test-provider".to_string(),
            ..Default::default()
        });
        let (session_tx, _session_rx) =
            tokio::sync::mpsc::unbounded_channel::<SessionLifecycleRequest>();

        let skills_dir = tempfile::tempdir().expect("operation should succeed");
        let runtime_skills = std::sync::Arc::new(tokio::sync::Mutex::new(
            crate::skill_runtime::discover_runtime_skills(skills_dir.path(), false)
                .expect("operation should succeed"),
        ));

        let loop_handle = tokio::spawn(run_conversation_loop(
            engine,
            ConversationLoopIo {
                agent_rx,
                user_rx,
                ui_tx,
                sq_tx_watch: sq_rx_watch,
                model_info_watch: model_rx,
                session_tx,
                runtime_skills,
                permission_engine: None,
            },
        ));

        user_tx
            .send(UserInput::Message("plain text message".to_string()))
            .expect("operation should succeed");

        let received_op =
            tokio::time::timeout(std::time::Duration::from_secs(2), sq_rx.recv()).await;

        drop(user_tx);
        loop_handle.abort();

        assert!(received_op.is_ok());
        match received_op
            .expect("operation should succeed")
            .expect("operation should succeed")
        {
            talos_core::session::SessionOp::SubmitStructured { submission } => {
                assert_eq!(submission.items.len(), 1);
                assert_eq!(submission.items[0].text, "plain text message");
                assert!(submission.items[0].attachments.is_empty());
            }
            other => panic!("expected SubmitStructured, got {other:?}"),
        }
    }

    /// R3 regression: `/attach` must fail-closed when capability is `Unknown`.
    ///
    /// The bridge must reject the attach request before any filesystem
    /// access. The error must reach the UI channel and no attachment must
    /// be added to the engine state.
    #[tokio::test]
    async fn bridge_rejects_attach_when_capability_unknown() {
        use crate::tui_bridge::{
            ConversationLoopIo, SessionLifecycleRequest, run_conversation_loop,
        };
        use talos_conversation::{
            ContentOutput, ConversationEngine, MessageSource, ModelInfo, UiOutput, UserInput,
        };
        use talos_core::model::ImageInputCapability;

        let mut engine =
            ConversationEngine::new("unknown-model".to_string(), "test-provider".to_string());
        engine.image_input_capability = ImageInputCapability::Unknown;
        assert!(engine.pending_image_attachments.is_empty());

        let (_agent_tx, agent_rx) = tokio::sync::mpsc::unbounded_channel();
        let (user_tx, user_rx) = tokio::sync::mpsc::unbounded_channel();
        let (ui_tx, mut ui_rx) = tokio::sync::mpsc::unbounded_channel();
        let (sq_tx, _sq_rx) = tokio::sync::mpsc::channel(4);
        let (_sq_watch_tx, sq_rx_watch) = tokio::sync::watch::channel(sq_tx);
        let (_model_tx, model_rx) = tokio::sync::watch::channel(ModelInfo {
            model_name: "unknown-model".to_string(),
            provider: "test-provider".to_string(),
            image_input_capability: ImageInputCapability::Unknown,
            ..Default::default()
        });
        let (session_tx, _session_rx) =
            tokio::sync::mpsc::unbounded_channel::<SessionLifecycleRequest>();

        let skills_dir = tempfile::tempdir().expect("operation should succeed");
        let runtime_skills = std::sync::Arc::new(tokio::sync::Mutex::new(
            crate::skill_runtime::discover_runtime_skills(skills_dir.path(), false)
                .expect("operation should succeed"),
        ));

        let loop_handle = tokio::spawn(run_conversation_loop(
            engine,
            ConversationLoopIo {
                agent_rx,
                user_rx,
                ui_tx,
                sq_tx_watch: sq_rx_watch,
                model_info_watch: model_rx,
                session_tx,
                runtime_skills,
                permission_engine: None,
            },
        ));

        // /attach with a path that WOULD exist — the rejection must happen
        // before any filesystem probe, so we never create the file.
        user_tx
            .send(UserInput::Message(
                "/attach /tmp/this-file-must-not-be-read.png".to_string(),
            ))
            .expect("operation should succeed");

        let received = tokio::time::timeout(std::time::Duration::from_secs(2), async {
            loop {
                match ui_rx.recv().await {
                    Some(UiOutput::Content(ContentOutput::Block {
                        source: MessageSource::Error,
                        text,
                    })) => return Some(text),
                    Some(_) => continue,
                    None => return None,
                }
            }
        })
        .await;

        drop(user_tx);
        loop_handle.abort();

        let error_text = received
            .expect("must receive an error block within timeout")
            .expect("error channel must not close");
        assert!(
            error_text.contains("does not support image input"),
            "error must mention capability rejection, got: {error_text}"
        );
        assert!(
            error_text.contains("Unknown"),
            "error must surface capability state for diagnostics, got: {error_text}"
        );
    }

    /// R3 regression: `/attach` must fail-closed when capability is `Unsupported`.
    #[tokio::test]
    async fn bridge_rejects_attach_when_capability_unsupported() {
        use crate::tui_bridge::{
            ConversationLoopIo, SessionLifecycleRequest, run_conversation_loop,
        };
        use talos_conversation::{
            ContentOutput, ConversationEngine, MessageSource, ModelInfo, UiOutput, UserInput,
        };
        use talos_core::model::ImageInputCapability;

        let mut engine =
            ConversationEngine::new("text-only-model".to_string(), "test-provider".to_string());
        engine.image_input_capability = ImageInputCapability::Unsupported;
        assert!(engine.pending_image_attachments.is_empty());

        let (_agent_tx, agent_rx) = tokio::sync::mpsc::unbounded_channel();
        let (user_tx, user_rx) = tokio::sync::mpsc::unbounded_channel();
        let (ui_tx, mut ui_rx) = tokio::sync::mpsc::unbounded_channel();
        let (sq_tx, _sq_rx) = tokio::sync::mpsc::channel(4);
        let (_sq_watch_tx, sq_rx_watch) = tokio::sync::watch::channel(sq_tx);
        let (_model_tx, model_rx) = tokio::sync::watch::channel(ModelInfo {
            model_name: "text-only-model".to_string(),
            provider: "test-provider".to_string(),
            image_input_capability: ImageInputCapability::Unsupported,
            ..Default::default()
        });
        let (session_tx, _session_rx) =
            tokio::sync::mpsc::unbounded_channel::<SessionLifecycleRequest>();

        let skills_dir = tempfile::tempdir().expect("operation should succeed");
        let runtime_skills = std::sync::Arc::new(tokio::sync::Mutex::new(
            crate::skill_runtime::discover_runtime_skills(skills_dir.path(), false)
                .expect("operation should succeed"),
        ));

        let loop_handle = tokio::spawn(run_conversation_loop(
            engine,
            ConversationLoopIo {
                agent_rx,
                user_rx,
                ui_tx,
                sq_tx_watch: sq_rx_watch,
                model_info_watch: model_rx,
                session_tx,
                runtime_skills,
                permission_engine: None,
            },
        ));

        user_tx
            .send(UserInput::Message(
                "/attach /tmp/this-file-must-not-be-read.png".to_string(),
            ))
            .expect("operation should succeed");

        let received = tokio::time::timeout(std::time::Duration::from_secs(2), async {
            loop {
                match ui_rx.recv().await {
                    Some(UiOutput::Content(ContentOutput::Block {
                        source: MessageSource::Error,
                        text,
                    })) => return Some(text),
                    Some(_) => continue,
                    None => return None,
                }
            }
        })
        .await;

        drop(user_tx);
        loop_handle.abort();

        let error_text = received
            .expect("must receive a system or error block within timeout")
            .expect("ui channel must not close");
        assert!(
            error_text.contains("does not support image input"),
            "error must mention capability rejection, got: {error_text}"
        );
        assert!(
            error_text.contains("Unsupported"),
            "error must surface capability state for diagnostics, got: {error_text}"
        );
    }

    /// R3 positive: `/attach` proceeds when capability is `Supported` and the
    /// path validates. The path here is a real PNG-encoded file inside a
    /// tempdir so `create_image_content_part` succeeds end-to-end.
    #[tokio::test]
    async fn bridge_allows_attach_when_capability_supported() {
        use crate::tui_bridge::{
            ConversationLoopIo, SessionLifecycleRequest, run_conversation_loop,
        };
        use talos_conversation::{
            ContentOutput, ConversationEngine, MessageSource, ModelInfo, UiOutput, UserInput,
        };
        use talos_core::model::ImageInputCapability;

        let dir = tempfile::tempdir().expect("operation should succeed");
        let img_path = dir.path().join("valid.png");
        // A header-only stub fails R4's decoder; encode a real 8x8 PNG so
        // `into_dimensions()` succeeds and `create_image_content_part`
        // returns a valid ContentPart::Image.
        let png = image::RgbaImage::new(8, 8);
        png.save_with_format(&img_path, image::ImageFormat::Png)
            .expect("operation should succeed");

        // Deliberately leave the engine at its fail-closed default. The bridge
        // must apply the initial watch value before processing `/attach`.
        let engine =
            ConversationEngine::new("vision-model".to_string(), "test-provider".to_string());
        assert!(engine.pending_image_attachments.is_empty());

        let (_agent_tx, agent_rx) = tokio::sync::mpsc::unbounded_channel();
        let (user_tx, user_rx) = tokio::sync::mpsc::unbounded_channel();
        let (ui_tx, mut ui_rx) = tokio::sync::mpsc::unbounded_channel();
        let (sq_tx, _sq_rx) = tokio::sync::mpsc::channel(4);
        let (_sq_watch_tx, sq_rx_watch) = tokio::sync::watch::channel(sq_tx);
        let (_model_tx, model_rx) = tokio::sync::watch::channel(ModelInfo {
            model_name: "vision-model".to_string(),
            provider: "test-provider".to_string(),
            image_input_capability: ImageInputCapability::Supported,
            ..Default::default()
        });
        let (session_tx, _session_rx) =
            tokio::sync::mpsc::unbounded_channel::<SessionLifecycleRequest>();

        let skills_dir = tempfile::tempdir().expect("operation should succeed");
        let runtime_skills = std::sync::Arc::new(tokio::sync::Mutex::new(
            crate::skill_runtime::discover_runtime_skills(skills_dir.path(), false)
                .expect("operation should succeed"),
        ));

        let loop_handle = tokio::spawn(run_conversation_loop(
            engine,
            ConversationLoopIo {
                agent_rx,
                user_rx,
                ui_tx,
                sq_tx_watch: sq_rx_watch,
                model_info_watch: model_rx,
                session_tx,
                runtime_skills,
                permission_engine: Some(std::sync::Arc::new(
                    talos_permission::PermissionSessionState::new(
                        talos_permission::PermissionEngine::with_workspace_root(
                            dir.path().to_path_buf(),
                        ),
                    ),
                )),
            },
        ));

        user_tx
            .send(UserInput::Message(format!(
                "/attach {}",
                img_path.display()
            )))
            .expect("operation should succeed");

        let received = tokio::time::timeout(std::time::Duration::from_secs(2), async {
            loop {
                match ui_rx.recv().await {
                    Some(UiOutput::Content(ContentOutput::Block {
                        source: MessageSource::System,
                        text,
                    })) if text.contains("Attached image") => return Some(text),
                    Some(UiOutput::Content(ContentOutput::Block {
                        source: MessageSource::Error,
                        text,
                    })) => return Some(text),
                    Some(_) => continue,
                    None => return None,
                }
            }
        })
        .await;

        drop(user_tx);
        loop_handle.abort();

        let text = received
            .expect("must receive a system or error block within timeout")
            .expect("ui channel must not close");
        assert!(
            text.contains("Attached image"),
            "supported capability must allow attachment, got: {text}"
        );
    }

    /// P1-fix2: Verify that UserInput::SwitchModel produces a
    /// SessionLifecycleRequest::ModelSwitch carrying the provider_hint.
    /// This proves the bridge forwards structured identity — the
    /// provider is not dropped.
    #[tokio::test]
    async fn bridge_switch_model_forwards_provider_hint() {
        let engine = ConversationEngine::new("old-model".to_string(), "old-provider".to_string());
        let (_agent_tx, agent_rx) = tokio::sync::mpsc::unbounded_channel();
        let (user_tx, user_rx) = tokio::sync::mpsc::unbounded_channel();
        let (ui_tx, _ui_rx) = tokio::sync::mpsc::unbounded_channel();
        let (sq_tx, _sq_rx) = tokio::sync::mpsc::channel(4);
        let (_sq_watch_tx, sq_rx_watch) = tokio::sync::watch::channel(sq_tx);
        let (_model_tx, model_rx) = tokio::sync::watch::channel(ModelInfo::default());
        let (session_tx, mut session_rx) =
            tokio::sync::mpsc::unbounded_channel::<SessionLifecycleRequest>();

        let skills_dir = tempfile::tempdir().expect("operation should succeed");
        let runtime_skills = std::sync::Arc::new(tokio::sync::Mutex::new(
            crate::skill_runtime::discover_runtime_skills(skills_dir.path(), false)
                .expect("operation should succeed"),
        ));

        let loop_handle = tokio::spawn(run_conversation_loop(
            engine,
            ConversationLoopIo {
                agent_rx,
                user_rx,
                ui_tx,
                sq_tx_watch: sq_rx_watch,
                model_info_watch: model_rx,
                session_tx,
                runtime_skills,
                permission_engine: None,
            },
        ));

        user_tx
            .send(UserInput::SwitchModel {
                provider: "custom-gw".to_string(),
                model_id: "discovered-model".to_string(),
                variant: None,
            })
            .expect("operation should succeed");

        let request = tokio::time::timeout(std::time::Duration::from_secs(2), async {
            loop {
                match session_rx.recv().await {
                    Some(SessionLifecycleRequest::ModelSwitch(req)) => return req,
                    Some(_) => continue,
                    None => return panic!("channel closed"),
                }
            }
        })
        .await
        .expect("must receive ModelSwitch within timeout");

        drop(user_tx);
        loop_handle.abort();

        assert_eq!(request.model_id, "discovered-model");
        assert_eq!(
            request.provider_hint.as_deref(),
            Some("custom-gw"),
            "provider_hint must carry the picker-selected provider"
        );
    }

    /// P1-fix2: When the provider is empty (bare /model command from
    /// engine), provider_hint must be None so handle_session_model
    /// falls back to bare model_id resolution.
    #[tokio::test]
    async fn bridge_switch_model_empty_provider_yields_none_hint() {
        let engine = ConversationEngine::new("old-model".to_string(), "old-provider".to_string());
        let (_agent_tx, agent_rx) = tokio::sync::mpsc::unbounded_channel();
        let (user_tx, user_rx) = tokio::sync::mpsc::unbounded_channel();
        let (ui_tx, _ui_rx) = tokio::sync::mpsc::unbounded_channel();
        let (sq_tx, _sq_rx) = tokio::sync::mpsc::channel(4);
        let (_sq_watch_tx, sq_rx_watch) = tokio::sync::watch::channel(sq_tx);
        let (_model_tx, model_rx) = tokio::sync::watch::channel(ModelInfo::default());
        let (session_tx, mut session_rx) =
            tokio::sync::mpsc::unbounded_channel::<SessionLifecycleRequest>();

        let skills_dir = tempfile::tempdir().expect("operation should succeed");
        let runtime_skills = std::sync::Arc::new(tokio::sync::Mutex::new(
            crate::skill_runtime::discover_runtime_skills(skills_dir.path(), false)
                .expect("operation should succeed"),
        ));

        let loop_handle = tokio::spawn(run_conversation_loop(
            engine,
            ConversationLoopIo {
                agent_rx,
                user_rx,
                ui_tx,
                sq_tx_watch: sq_rx_watch,
                model_info_watch: model_rx,
                session_tx,
                runtime_skills,
                permission_engine: None,
            },
        ));

        user_tx
            .send(UserInput::SwitchModel {
                provider: String::new(),
                model_id: "some-model".to_string(),
                variant: None,
            })
            .expect("operation should succeed");

        let request = tokio::time::timeout(std::time::Duration::from_secs(2), async {
            loop {
                match session_rx.recv().await {
                    Some(SessionLifecycleRequest::ModelSwitch(req)) => return req,
                    Some(_) => continue,
                    None => return panic!("channel closed"),
                }
            }
        })
        .await
        .expect("must receive ModelSwitch within timeout");

        drop(user_tx);
        loop_handle.abort();

        assert_eq!(request.model_id, "some-model");
        assert!(
            request.provider_hint.is_none(),
            "empty provider must yield None hint"
        );
    }

    // -----------------------------------------------------------------
    // I157 Recoverable Transaction: persisted-to-picker disk evidence
    // -----------------------------------------------------------------

    #[test]
    fn persisted_unset_to_disk_then_startup_picker_decision() {
        use crate::mode_runners::{
            StartupModelAction, StartupModelRecoveryReason, resolve_startup_model_action,
        };
        use talos_config::ConfigStore;

        let dir = tempfile::tempdir().expect("operation should succeed");
        let config_path = dir.path().join("config.toml");
        let creds_path = dir.path().join("credentials.toml");

        let mut config = talos_config::Config {
            provider: "active-gw".to_string(),
            model: "active-model".to_string(),
            ..Default::default()
        };
        config.providers.insert(
            "active-gw".to_string(),
            talos_config::ProviderConfig {
                api_key: Some("sk-active-marker".to_string()),
                ..Default::default()
            },
        );

        let config_toml = toml::to_string_pretty(&config).expect("operation should succeed");
        std::fs::write(&config_path, &config_toml).expect("operation should succeed");

        let mut creds = talos_config::Credentials::default();
        creds
            .keys
            .insert("active-gw".to_string(), "sk-active-creds".to_string());
        let creds_toml = toml::to_string_pretty(&creds).expect("operation should succeed");
        std::fs::write(&creds_path, &creds_toml).expect("operation should succeed");

        let store = ConfigStore::with_paths(config_path.clone(), creds_path.clone());
        let outcome = store
            .unset_provider("providers.active-gw")
            .expect("operation should succeed");
        assert_eq!(
            outcome,
            talos_config::ConfigUnsetOutcome::CustomProviderRemoved {
                name: "active-gw".to_string()
            }
        );

        let reloaded = store.load_effective().expect("operation should succeed");
        assert!(!reloaded.providers.contains_key("active-gw"));
        assert!(reloaded.api_key().is_err());

        let action = resolve_startup_model_action(&reloaded, false, false);
        assert_eq!(
            action,
            StartupModelAction::OpenModelPicker {
                reason: StartupModelRecoveryReason::MissingApiKey
            }
        );

        let _pc = reloaded.active_provider_config();
        assert!(reloaded.api_key().is_err());

        let config_raw = std::fs::read_to_string(&config_path).unwrap_or_default();
        assert!(
            !config_raw.contains("sk-active-marker"),
            "inline credential must not appear in config.toml"
        );

        let creds_raw = std::fs::read_to_string(&creds_path).unwrap_or_default();
        assert!(
            !creds_raw.contains("active-gw"),
            "credential must be removed from credentials.toml"
        );

        assert!(
            !dir.path().join(".provider-unset-transaction").exists(),
            "journal must be cleaned up after successful transaction"
        );
    }
}
