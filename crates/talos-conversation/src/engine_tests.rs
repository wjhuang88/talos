#![allow(warnings)]
use futures::StreamExt;
use talos_core::message::{AgentEvent, MessageToolResult, StopReason, ToolCall, Usage};
use talos_core::provider::ProviderProgress;
use talos_core::tool::ToolProvenance;

use crate::engine::ConversationEngine;
use crate::types::{
    ChatMessage, ContentOutput, LoadedPluginDiagnostic, McpServerDiagnostic, MessageRole,
    MessageSource, MessageStatus, ModelInfo, ModelPickerItem, PluginObservation,
    SkillCommandRequest, SkillDiagnostic, TipKind, TodoCommandAction, TodoExportFormat,
    ToolCallDisplay, ToolResultDisplay, TurnPhase, UiOutput,
};

fn new_engine() -> ConversationEngine {
    ConversationEngine::new("claude-sonnet-4".to_string(), "anthropic".to_string())
}

#[test]
fn protection_stop_after_tool_use_is_visible_once_without_false_completion_text() {
    let reason = "Detected a repeated call pattern. Paused for review.";
    let mut engine = new_engine();
    engine.handle_turn_started();
    engine.handle_agent_event(&AgentEvent::TurnStart);
    engine.handle_agent_event(&AgentEvent::ToolCallStarted {
        name: "exec".into(),
    });
    engine.handle_agent_event(&AgentEvent::TurnEnd {
        stop_reason: StopReason::ToolUse,
        usage: Default::default(),
    });
    let mut outputs = engine.handle_agent_event(&AgentEvent::TextDelta {
        delta: reason.into(),
    });
    outputs.extend(engine.handle_turn_completed(
        &talos_core::session::TurnCompletionStatus::Success {
            final_text: reason.into(),
            new_messages: vec![talos_core::message::Message::Assistant {
                content: reason.into(),
                tool_calls: vec![],
                reasoning: None,
            }],
        },
    ));
    assert_eq!(outputs.iter().filter(|output| matches!(output, UiOutput::Content(ContentOutput::Delta { text }) if text == reason)).count(), 1);
    assert_eq!(engine.transcript_markdown().matches(reason).count(), 1);
    assert!(!engine.status_snapshot().is_processing);
}

#[test]
fn admission_budget_is_independent_of_billing_and_resets_with_session() {
    let mut engine = new_engine();
    assert_eq!(engine.status_snapshot().context_budget, None);
    let budget = talos_core::message::ContextBudget {
        estimated_tokens: 128006,
        limit: Some(128000),
        omitted_tool_exchanges: 0,
    };
    engine.handle_agent_event(&AgentEvent::ContextBudget { budget });
    engine.handle_agent_event(&AgentEvent::TurnStart);
    engine.handle_agent_event(&AgentEvent::TurnEnd {
        stop_reason: StopReason::EndTurn,
        usage: Usage::default(),
    });
    assert_eq!(engine.status_snapshot().context_budget, Some(budget));
    assert!(!engine.transcript_markdown().contains("128006"));
    engine.handle_turn_started();
    assert_eq!(engine.status_snapshot().context_budget, None);
    engine.handle_agent_event(&AgentEvent::ContextBudget { budget });
    engine.reset_auto_override();
    assert_eq!(engine.status_snapshot().context_budget, None);
}

#[test]
fn reasoning_presentation_does_not_change_copy_and_export_defaults() {
    let mut engine = new_engine();
    engine.handle_agent_event(&AgentEvent::TurnStart);
    engine.handle_agent_event(&AgentEvent::ThinkingDelta {
        delta: "DISPLAYABLE_REASONING_SENTINEL".into(),
    });
    engine.handle_agent_event(&AgentEvent::TextDelta {
        delta: "visible answer".into(),
    });
    engine.handle_agent_event(&AgentEvent::TurnEnd {
        stop_reason: StopReason::EndTurn,
        usage: Usage::default(),
    });
    let copy = engine.handle_slash_command("/copy all");
    let copied = copy
        .iter()
        .find_map(|output| match output {
            UiOutput::CopyToClipboard { text, .. } => Some(text),
            _ => None,
        })
        .expect("copy payload");
    assert!(copied.contains("visible answer"));
    assert!(!copied.contains("DISPLAYABLE_REASONING_SENTINEL"));
    assert!(
        !engine
            .transcript_markdown()
            .contains("DISPLAYABLE_REASONING_SENTINEL")
    );
    let last = engine.handle_slash_command("/copy last");
    assert!(last.iter().any(|output| matches!(output,
        UiOutput::CopyToClipboard { text, .. } if text == "visible answer"
    )));
    for (command, includes_reasoning) in [
        ("/export fixture.md", false),
        ("/export fixture.md --include-thinking", true),
    ] {
        let outputs = engine.handle_slash_command(command);
        let content = outputs
            .iter()
            .find_map(|output| match output {
                UiOutput::ExportToFile { content, .. } => Some(content),
                _ => None,
            })
            .expect("export payload only; no file is written");
        assert!(content.contains("visible answer"));
        assert_eq!(
            content.contains("DISPLAYABLE_REASONING_SENTINEL"),
            includes_reasoning
        );
    }
}

#[test]
fn mission_gate_projection_uses_the_canonical_ui_output_path() {
    let mission = talos_core::work::WorkIdentity {
        id: uuid::Uuid::new_v4(),
        kind: talos_core::work::WorkKind::Mission,
        revision: 1,
    };
    let result = talos_core::work::MissionGateResult {
        mission,
        delivery: talos_core::work::DeliveryEligibility::Eligible,
        events: vec![
            talos_core::work::WorkProjectionEvent::DeliveryEligibilityChanged { eligible: true },
        ],
    };
    let output = new_engine().project_mission_gate(result.clone());
    assert!(matches!(
        output,
        UiOutput::WorkProjection(projected) if projected == result
    ));
}

fn make_tool_call(name: &str, _provenance: ToolProvenance) -> ToolCall {
    make_tool_call_with_input(name, serde_json::json!({}))
}

fn make_tool_call_with_input(name: &str, input: serde_json::Value) -> ToolCall {
    ToolCall {
        id: "tc-1".to_string(),
        name: name.to_string(),
        input,
    }
}

fn make_tool_result(content: &str, is_error: bool) -> MessageToolResult {
    MessageToolResult {
        tool_use_id: "tc-1".to_string(),
        content: content.to_string(),
        is_error,
    }
}

#[test]
fn todo_metadata_is_invocation_local_and_never_restored_from_serialized_events() {
    use talos_core::tool::{TodoDisplaySpan, TodoDisplayStatus, TodoPresentation};
    let content = "[~] item";
    let metadata = TodoPresentation::new(
        content,
        [0; 32],
        vec![TodoDisplaySpan {
            status_range: 0..3,
            item_range: 0..content.len(),
            status: TodoDisplayStatus::InProgress,
        }],
    )
    .expect("fixture geometry")
    .bind_visible_content(content.into(), [0; 32])
    .expect("fixture binding");
    let mut engine = new_engine();
    for id in ["first", "second"] {
        engine.handle_agent_event(&AgentEvent::ToolCall {
            call: ToolCall {
                id: id.into(),
                name: "todo_query".into(),
                input: serde_json::json!({}),
            },
            provenance: ToolProvenance::Native,
            summary_fields: vec![],
        });
    }
    for (id, supplied) in [("second", Some(metadata.clone())), ("first", None)] {
        let outputs = engine.handle_agent_event(&AgentEvent::ToolResult {
            result: MessageToolResult {
                tool_use_id: id.into(),
                content: content.into(),
                is_error: false,
            },
            todo_presentation: supplied.clone(),
        });
        let display = outputs
            .iter()
            .find_map(|output| match output {
                UiOutput::ToolResult(display) => Some(display),
                _ => None,
            })
            .expect("result display");
        assert_eq!(display.todo_presentation.is_some(), supplied.is_some());
        assert_eq!(display.content, content);
    }
    let event = AgentEvent::ToolResult {
        result: make_tool_result(content, false),
        todo_presentation: Some(metadata),
    };
    let encoded = serde_json::to_value(&event).expect("serialize event");
    assert!(encoded.get("todo_presentation").is_none());
    let restored: AgentEvent = serde_json::from_value(encoded).expect("restore event");
    assert!(matches!(
        restored,
        AgentEvent::ToolResult {
            todo_presentation: None,
            ..
        }
    ));
}

#[test]
fn activity_preserves_same_name_call_ids_and_reverse_result_order() {
    use crate::ToolActivity;
    let mut engine = new_engine();
    for id in ["first", "second"] {
        let outputs = engine.handle_agent_event(&AgentEvent::ToolCall {
            call: ToolCall {
                id: id.into(),
                name: "bash".into(),
                input: serde_json::json!({}),
            },
            provenance: ToolProvenance::Native,
            summary_fields: vec![],
        });
        assert!(
            matches!(&outputs[0], UiOutput::ToolActivity(ToolActivity::Requested { call_id, name, body }) if call_id == id && name == "bash" && body == "{}")
        );
        assert_eq!(
            outputs
                .iter()
                .filter(|event| matches!(event, UiOutput::ToolCall(_)))
                .count(),
            1
        );
    }
    for (id, is_error) in [("second", true), ("first", false)] {
        let outputs = engine.handle_agent_event(&AgentEvent::ToolResult {
            todo_presentation: None,
            result: MessageToolResult {
                tool_use_id: id.into(),
                content: id.into(),
                is_error,
            },
        });
        assert!(
            matches!(&outputs[0], UiOutput::ToolActivity(ToolActivity::Finished { call_id, is_error: failed, body }) if call_id == id && *failed == is_error && body == id)
        );
        assert_eq!(
            outputs
                .iter()
                .filter(|event| matches!(event, UiOutput::ToolResult(_)))
                .count(),
            1
        );
    }
    for (index, id) in ["first", "second"].iter().enumerate() {
        let result = engine.messages[index]
            .tool_call
            .as_ref()
            .expect("call")
            .result
            .as_ref()
            .expect("result");
        assert_eq!(&result.tool_use_id, id);
        assert_eq!(&result.content, id);
    }
}

/// Extract the first logical content block from ordered or legacy outputs.
async fn collect_stream(outputs: Vec<UiOutput>) -> Option<(MessageSource, String)> {
    let mut ordered_source = None;
    let mut ordered_text = String::new();
    for output in outputs {
        match output {
            UiOutput::Content(ContentOutput::Block { source, text }) => {
                return Some((source, text));
            }
            UiOutput::Content(ContentOutput::Start { source }) => {
                ordered_source = Some(source);
            }
            UiOutput::Content(ContentOutput::Delta { text }) => ordered_text.push_str(&text),
            UiOutput::Content(ContentOutput::End) if ordered_source.is_some() => {
                return ordered_source.map(|source| (source, ordered_text));
            }
            UiOutput::Stream(msg) => {
                let source = msg.source.clone();
                let chunks: Vec<String> = msg.stream.collect().await;
                return Some((source, chunks.join("")));
            }
            _ => {}
        }
    }
    ordered_source.map(|source| (source, ordered_text))
}

fn find_tool_call(outputs: &[UiOutput]) -> Option<&ToolCallDisplay> {
    outputs.iter().find_map(|o| match o {
        UiOutput::ToolCall(d) => Some(d),
        _ => None,
    })
}

fn find_tool_result(outputs: &[UiOutput]) -> Option<&ToolResultDisplay> {
    outputs.iter().find_map(|o| match o {
        UiOutput::ToolResult(d) => Some(d),
        _ => None,
    })
}

/// Extract the first `UiOutput::Status` from outputs.
fn find_status(outputs: &[UiOutput]) -> Option<&crate::types::StatusSnapshot> {
    outputs.iter().find_map(|o| match o {
        UiOutput::Status(s) => Some(s),
        _ => None,
    })
}

// ---------------------------------------------------------------------------
// handle_agent_event: TurnStart
// ---------------------------------------------------------------------------

#[test]
fn turn_start_creates_status_and_defers_content_until_delta() {
    let mut engine = new_engine();
    engine.current_turn_text = "leftover".to_string();
    engine.is_processing = false;

    let outputs = engine.handle_agent_event(&AgentEvent::TurnStart);

    assert_eq!(outputs.len(), 2);
    assert!(matches!(
        &outputs[0],
        UiOutput::ToolActivity(crate::ToolActivity::ResponseStarted)
    ));
    assert!(matches!(&outputs[1], UiOutput::Status(_)));

    assert!(engine.current_turn_text.is_empty());
    assert!(engine.is_processing);
}

#[test]
fn provider_progress_projects_connecting_and_reconnecting_without_history() {
    let mut engine = new_engine();
    engine.handle_agent_event(&AgentEvent::TurnStart);

    let connecting = engine.handle_agent_event(&AgentEvent::ProviderProgress {
        progress: ProviderProgress::FirstPacketWait {
            attempt: 0,
            max_attempts: 3,
        },
    });
    assert_eq!(
        find_status(&connecting).and_then(|s| s.phase.clone()),
        Some(TurnPhase::Connecting)
    );

    let reconnecting = engine.handle_agent_event(&AgentEvent::ProviderProgress {
        progress: ProviderProgress::ScheduledBackoff {
            attempt: 2,
            max_attempts: 3,
            delay_ms: 700,
        },
    });
    assert_eq!(
        find_status(&reconnecting).and_then(|s| s.phase.clone()),
        Some(TurnPhase::Reconnecting {
            attempt: 2,
            max_attempts: 3,
        })
    );
    assert!(
        engine.messages.is_empty(),
        "progress must not create transcript messages"
    );

    let protocol_start = engine.handle_agent_event(&AgentEvent::TurnStart);
    assert_eq!(
        find_status(&protocol_start).and_then(|s| s.phase.clone()),
        Some(TurnPhase::Reconnecting {
            attempt: 2,
            max_attempts: 3,
        }),
        "provider protocol start must not regress a retry to initial connecting"
    );

    let content = engine.handle_agent_event(&AgentEvent::TextDelta { delta: "ok".into() });
    assert_eq!(
        find_status(&content).and_then(|s| s.phase.clone()),
        Some(TurnPhase::Generating)
    );
}

// ---------------------------------------------------------------------------
// handle_agent_event: TextDelta
// ---------------------------------------------------------------------------

#[tokio::test]
async fn text_delta_sends_chunks_to_stream() {
    let mut engine = new_engine();
    engine.handle_agent_event(&AgentEvent::TurnStart);

    let outputs = engine.handle_agent_event(&AgentEvent::TextDelta {
        delta: "Hello".to_string(),
    });
    assert!(matches!(
        outputs[0],
        UiOutput::Content(ContentOutput::Start { .. })
    ));
    assert!(
        matches!(&outputs[1], UiOutput::Content(ContentOutput::Delta { text }) if text == "Hello")
    );
    assert!(find_status(&outputs).is_some());
    assert_eq!(engine.current_turn_text, "Hello");

    let outputs = engine.handle_agent_event(&AgentEvent::TextDelta {
        delta: " World".to_string(),
    });
    assert!(
        matches!(&outputs[0], UiOutput::Content(ContentOutput::Delta { text }) if text == " World")
    );
    assert_eq!(engine.current_turn_text, "Hello World");

    let outputs = engine.handle_agent_event(&AgentEvent::TurnEnd {
        stop_reason: StopReason::EndTurn,
        usage: Usage::default(),
    });
    assert!(matches!(outputs[0], UiOutput::Content(ContentOutput::End)));
}

#[tokio::test]
async fn text_delta_accumulates_multiline() {
    let mut engine = new_engine();
    engine.handle_agent_event(&AgentEvent::TurnStart);

    engine.handle_agent_event(&AgentEvent::TextDelta {
        delta: "line1\nline2\n".to_string(),
    });
    assert_eq!(engine.current_turn_text, "line1\nline2\n");

    engine.handle_agent_event(&AgentEvent::TextDelta {
        delta: "line3".to_string(),
    });
    assert_eq!(engine.current_turn_text, "line1\nline2\nline3");

    engine.handle_agent_event(&AgentEvent::TurnEnd {
        stop_reason: StopReason::EndTurn,
        usage: Usage::default(),
    });
}

#[tokio::test]
async fn text_delta_empty_delta_noop() {
    let mut engine = new_engine();
    engine.handle_agent_event(&AgentEvent::TurnStart);

    let outputs = engine.handle_agent_event(&AgentEvent::TextDelta {
        delta: "".to_string(),
    });
    assert_eq!(outputs.len(), 1);
    assert!(find_status(&outputs).is_some());
    assert!(engine.current_turn_text.is_empty());
}

// ---------------------------------------------------------------------------
// handle_agent_event: ToolCall
// ---------------------------------------------------------------------------

#[tokio::test]
async fn tool_call_produces_stream_and_message() {
    let mut engine = new_engine();

    let outputs = engine.handle_agent_event(&AgentEvent::ToolCall {
        call: make_tool_call("bash", ToolProvenance::Native),
        provenance: ToolProvenance::Native,
        summary_fields: vec![],
    });

    assert_eq!(outputs.len(), 3);
    assert!(
        matches!(&outputs[0], UiOutput::ToolActivity(crate::ToolActivity::Requested { name, .. }) if name == "bash")
    );
    let display = find_tool_call(&outputs).expect("operation should succeed");
    assert_eq!(display.tool_name, "bash");
    assert_eq!(display.provenance, ToolProvenance::Native);
    let status = find_status(&outputs).expect("tool call status");
    assert_eq!(
        status.phase,
        Some(TurnPhase::RunningTool {
            name: "bash".to_string()
        })
    );

    assert_eq!(engine.messages.len(), 1);
    let msg = &engine.messages[0];
    assert_eq!(msg.role, MessageRole::Assistant);
    assert_eq!(msg.status, MessageStatus::Completed);
    assert!(msg.content.is_empty());
    let tc = msg.tool_call.as_ref().expect("operation should succeed");
    assert_eq!(tc.tool_name, "bash");
    assert_eq!(tc.provenance, ToolProvenance::Native);
    assert!(tc.result.is_none());
}

#[tokio::test]
async fn tool_call_closes_previous_stream() {
    let mut engine = new_engine();

    engine.handle_agent_event(&AgentEvent::TurnStart);

    engine.handle_agent_event(&AgentEvent::TextDelta {
        delta: "partial".to_string(),
    });

    let outputs = engine.handle_agent_event(&AgentEvent::ToolCall {
        call: make_tool_call("read", ToolProvenance::Native),
        provenance: ToolProvenance::Native,
        summary_fields: vec![],
    });

    assert!(matches!(outputs[0], UiOutput::Content(ContentOutput::End)));
    assert_eq!(outputs.len(), 4);
    let display = find_tool_call(&outputs).expect("operation should succeed");
    assert!(matches!(display.provenance, ToolProvenance::Native));
}

// ---------------------------------------------------------------------------
// handle_agent_event: ToolResult
// ---------------------------------------------------------------------------

#[tokio::test]
async fn tool_result_produces_stream_and_updates_message() {
    let mut engine = new_engine();

    engine.handle_agent_event(&AgentEvent::ToolCall {
        call: make_tool_call("read_file", ToolProvenance::Native),
        provenance: ToolProvenance::Native,
        summary_fields: vec![],
    });

    let outputs = engine.handle_agent_event(&AgentEvent::ToolResult {
        todo_presentation: None,
        result: make_tool_result("file contents", false),
    });

    assert_eq!(outputs.len(), 3);
    assert!(matches!(
        &outputs[0],
        UiOutput::ToolActivity(crate::ToolActivity::Finished {
            is_error: false,
            ..
        })
    ));
    let display = find_tool_result(&outputs).expect("operation should succeed");
    assert_eq!(display.tool_name.as_deref(), Some("read_file"));
    assert!(!display.is_error);
    assert_eq!(display.content, "file contents");
    let status = find_status(&outputs).expect("tool result status");
    assert_eq!(status.phase, Some(TurnPhase::Generating));

    let msg = &engine.messages[0];
    let tc = msg.tool_call.as_ref().expect("operation should succeed");
    let result = tc.result.as_ref().expect("operation should succeed");
    assert_eq!(result.content, "file contents");
    assert!(!result.is_error);
}

#[tokio::test]
async fn tool_result_error_flag_propagates() {
    let mut engine = new_engine();

    engine.handle_agent_event(&AgentEvent::ToolCall {
        call: make_tool_call("bash", ToolProvenance::Native),
        provenance: ToolProvenance::Native,
        summary_fields: vec![],
    });

    let outputs = engine.handle_agent_event(&AgentEvent::ToolResult {
        todo_presentation: None,
        result: make_tool_result("command not found", true),
    });

    let tc = engine.messages[0]
        .tool_call
        .as_ref()
        .expect("operation should succeed");
    let result = tc.result.as_ref().expect("operation should succeed");
    assert!(result.is_error);

    let display = find_tool_result(&outputs).expect("operation should succeed");
    assert!(display.is_error);
    assert!(display.content.contains("command not found"));
}

#[test]
fn tool_result_marks_only_explicit_background_calls_without_changing_public_shape() {
    let cases = [
        (
            "bash",
            serde_json::json!({"command": "sleep 1", "background": true}),
            "background:bash",
        ),
        (
            "exec",
            serde_json::json!({"command": "sleep", "args": ["1"], "background": true}),
            "background:exec",
        ),
        (
            "process",
            serde_json::json!({"action": "status", "job_id": "job_1"}),
            "background:process",
        ),
        (
            "bash",
            serde_json::json!({"command": "printf done"}),
            "bash",
        ),
    ];

    for (tool_name, input, expected_display_name) in cases {
        let mut engine = new_engine();
        engine.handle_agent_event(&AgentEvent::ToolCall {
            call: make_tool_call_with_input(tool_name, input),
            provenance: ToolProvenance::Native,
            summary_fields: vec![],
        });
        let outputs = engine.handle_agent_event(&AgentEvent::ToolResult {
            todo_presentation: None,
            result: make_tool_result(r#"{"job_id":"job_1","state":"running"}"#, false),
        });

        let display = find_tool_result(&outputs).expect("tool result display");
        assert_eq!(display.tool_name.as_deref(), Some(expected_display_name));
    }
}

#[test]
fn interleaved_tool_results_pair_by_tool_use_id() {
    let mut engine = new_engine();
    for (id, name, input) in [
        (
            "background-1",
            "bash",
            serde_json::json!({"command": "server", "background": true}),
        ),
        (
            "foreground-1",
            "read_file",
            serde_json::json!({"path": "README.md"}),
        ),
    ] {
        engine.handle_agent_event(&AgentEvent::ToolCall {
            call: ToolCall {
                id: id.into(),
                name: name.into(),
                input,
            },
            provenance: ToolProvenance::Native,
            summary_fields: vec![],
        });
    }

    let background_outputs = engine.handle_agent_event(&AgentEvent::ToolResult {
        todo_presentation: None,
        result: MessageToolResult {
            tool_use_id: "background-1".into(),
            content: r#"{"job_id":"job_1","state":"running"}"#.into(),
            is_error: false,
        },
    });
    assert_eq!(
        find_tool_result(&background_outputs).and_then(|display| display.tool_name.as_deref()),
        Some("background:bash")
    );

    let foreground_outputs = engine.handle_agent_event(&AgentEvent::ToolResult {
        todo_presentation: None,
        result: MessageToolResult {
            tool_use_id: "foreground-1".into(),
            content: "file contents".into(),
            is_error: false,
        },
    });
    assert_eq!(
        find_tool_result(&foreground_outputs).and_then(|display| display.tool_name.as_deref()),
        Some("read_file")
    );
    assert!(
        engine.messages[0]
            .tool_call
            .as_ref()
            .unwrap()
            .result
            .is_some()
    );
    assert!(
        engine.messages[1]
            .tool_call
            .as_ref()
            .unwrap()
            .result
            .is_some()
    );
}

fn assert_reused_tool_id_binds_only_to_new_turn(terminalize: impl FnOnce(&mut ConversationEngine)) {
    let mut engine = new_engine();
    engine.handle_agent_event(&AgentEvent::ToolCall {
        call: ToolCall {
            id: "reused-id".into(),
            name: "bash".into(),
            input: serde_json::json!({"command": "old", "background": true}),
        },
        provenance: ToolProvenance::Native,
        summary_fields: vec![],
    });
    terminalize(&mut engine);

    engine.handle_agent_event(&AgentEvent::ToolCall {
        call: ToolCall {
            id: "reused-id".into(),
            name: "read_file".into(),
            input: serde_json::json!({"path": "README.md"}),
        },
        provenance: ToolProvenance::Native,
        summary_fields: vec![],
    });
    let outputs = engine.handle_agent_event(&AgentEvent::ToolResult {
        todo_presentation: None,
        result: MessageToolResult {
            tool_use_id: "reused-id".into(),
            content: "new result".into(),
            is_error: false,
        },
    });

    assert_eq!(
        find_tool_result(&outputs).and_then(|display| display.tool_name.as_deref()),
        Some("read_file")
    );
    assert!(
        engine.messages[0]
            .tool_call
            .as_ref()
            .unwrap()
            .result
            .is_none(),
        "stale call must not consume the new result"
    );
    assert_eq!(
        engine
            .messages
            .last()
            .unwrap()
            .tool_call
            .as_ref()
            .unwrap()
            .result
            .as_ref()
            .unwrap()
            .content,
        "new result"
    );
}

#[test]
fn cancelled_turn_discards_unresolved_tool_identity_before_id_reuse() {
    assert_reused_tool_id_binds_only_to_new_turn(|engine| {
        engine.cancel_turn();
    });
}

#[test]
fn failed_turn_discards_unresolved_tool_identity_before_id_reuse() {
    assert_reused_tool_id_binds_only_to_new_turn(|engine| {
        engine.handle_agent_event(&AgentEvent::Error {
            message: "provider failed".into(),
        });
    });
}

#[test]
fn completed_turn_discards_unresolved_tool_identity_before_id_reuse() {
    assert_reused_tool_id_binds_only_to_new_turn(|engine| {
        engine.handle_turn_completed(&talos_core::session::TurnCompletionStatus::Success {
            final_text: "done".into(),
            new_messages: vec![],
        });
    });
}

#[test]
fn authoritative_new_turn_defensively_discards_unresolved_tool_identity() {
    assert_reused_tool_id_binds_only_to_new_turn(|engine| {
        engine.handle_agent_event(&AgentEvent::TurnStart);
    });
}

#[test]
fn tool_use_stop_preserves_pending_identity_but_terminal_stop_discards_it() {
    let mut engine = new_engine();
    engine.handle_agent_event(&AgentEvent::ToolCall {
        call: ToolCall {
            id: "call-1".into(),
            name: "bash".into(),
            input: serde_json::json!({"command": "echo ok"}),
        },
        provenance: ToolProvenance::Native,
        summary_fields: vec![],
    });
    engine.handle_agent_event(&AgentEvent::TurnEnd {
        stop_reason: StopReason::ToolUse,
        usage: Usage::default(),
    });
    let result = engine.handle_agent_event(&AgentEvent::ToolResult {
        todo_presentation: None,
        result: MessageToolResult {
            tool_use_id: "call-1".into(),
            content: "ok".into(),
            is_error: false,
        },
    });
    assert_eq!(
        find_tool_result(&result).and_then(|display| display.tool_name.as_deref()),
        Some("bash")
    );

    assert_reused_tool_id_binds_only_to_new_turn(|engine| {
        engine.handle_agent_event(&AgentEvent::TurnEnd {
            stop_reason: StopReason::EndTurn,
            usage: Usage::default(),
        });
    });
}

// ---------------------------------------------------------------------------
// handle_agent_event: TurnEnd
// ---------------------------------------------------------------------------

#[tokio::test]
async fn turn_end_finalizes_and_produces_status() {
    let mut engine = new_engine();
    engine.handle_agent_event(&AgentEvent::TurnStart);
    engine.handle_agent_event(&AgentEvent::TextDelta {
        delta: "Done.\n".to_string(),
    });

    let usage = Usage {
        input_tokens: 100,
        output_tokens: 50,
        ..Default::default()
    };
    let outputs = engine.handle_agent_event(&AgentEvent::TurnEnd {
        stop_reason: StopReason::EndTurn,
        usage: usage.clone(),
    });
    let completed =
        engine.handle_turn_completed(&talos_core::session::TurnCompletionStatus::Success {
            final_text: "Done.\n".to_string(),
            new_messages: vec![],
        });

    assert!(!engine.is_processing);
    assert_eq!(engine.messages.len(), 1);
    assert_eq!(engine.messages[0].role, MessageRole::Assistant);
    assert_eq!(engine.messages[0].content, "Done.\n");
    assert_eq!(engine.usage, usage);

    let snapshot = find_status(&completed).expect("operation should succeed");
    assert_eq!(snapshot.model_name, "claude-sonnet-4");
    assert_eq!(snapshot.usage.input_tokens, 100);
    assert_eq!(snapshot.usage.output_tokens, 50);
    assert!(!snapshot.is_processing);
    assert!(find_status(&outputs).is_some());
}

#[tokio::test]
async fn turn_end_with_empty_text_still_produces_status() {
    let mut engine = new_engine();
    engine.handle_agent_event(&AgentEvent::TurnStart);

    let usage = Usage::default();
    let outputs = engine.handle_agent_event(&AgentEvent::TurnEnd {
        stop_reason: StopReason::EndTurn,
        usage: usage.clone(),
    });

    assert!(engine.is_processing);
    assert_eq!(engine.messages.len(), 0);
    assert_eq!(engine.usage, usage);

    assert_eq!(outputs.len(), 1);
    assert!(find_status(&outputs).is_some());

    let completed =
        engine.handle_turn_completed(&talos_core::session::TurnCompletionStatus::Success {
            final_text: String::new(),
            new_messages: vec![],
        });
    assert!(
        !find_status(&completed)
            .expect("operation should succeed")
            .is_processing
    );
}

#[test]
fn terminal_max_tokens_is_visible_and_processing_clears_after_completion() {
    let mut engine = new_engine();
    engine.handle_agent_event(&AgentEvent::TurnStart);
    engine.handle_agent_event(&AgentEvent::TextDelta {
        delta: "partial response cut off".to_string(),
    });
    assert!(engine.is_processing);

    let outputs = engine.handle_agent_event(&AgentEvent::TurnEnd {
        stop_reason: StopReason::MaxTokens,
        usage: Usage::default(),
    });

    assert!(engine.is_processing);
    assert_eq!(engine.current_phase, None);
    let status = find_status(&outputs).expect("max-tokens turn end must emit status");
    assert!(status.is_processing);
    let truncation = outputs.iter().find_map(|output| match output {
        UiOutput::Tip { text, kind } if *kind == TipKind::Error => Some(text.as_str()),
        _ => None,
    });
    let truncation = truncation.expect("MaxTokens must emit a visible truncation tip");
    assert!(truncation.contains("truncated"));
    assert!(truncation.contains("Partial response preserved"));
    assert!(
        engine
            .messages
            .iter()
            .any(|m| m.role == MessageRole::Assistant && m.content == "partial response cut off")
    );

    let completed =
        engine.handle_turn_completed(&talos_core::session::TurnCompletionStatus::Success {
            final_text: "partial response cut off".to_string(),
            new_messages: vec![],
        });
    assert!(
        !find_status(&completed)
            .expect("operation should succeed")
            .is_processing
    );
}

#[test]
fn turn_end_tool_use_keeps_processing_for_continuation() {
    let mut engine = new_engine();
    engine.handle_agent_event(&AgentEvent::TurnStart);
    assert!(engine.is_processing);

    let _ = engine.handle_agent_event(&AgentEvent::TurnEnd {
        stop_reason: StopReason::ToolUse,
        usage: Usage::default(),
    });

    assert!(
        engine.is_processing,
        "ToolUse stop reason must keep processing so the following ToolCall continuation is not lost"
    );
}

#[tokio::test]
async fn error_clears_turn_and_produces_stream_and_status() {
    let mut engine = new_engine();
    engine.handle_agent_event(&AgentEvent::TurnStart);
    engine.current_turn_text = "partial response".to_string();
    engine.is_processing = true;

    let outputs = engine.handle_agent_event(&AgentEvent::Error {
        message: "rate limited".to_string(),
    });

    assert!(!engine.is_processing);
    assert!(engine.current_turn_text.is_empty());
    assert_eq!(engine.messages.len(), 1);
    assert_eq!(engine.messages[0].role, MessageRole::Error);
    assert_eq!(engine.messages[0].content, "[Error] rate limited");

    assert_eq!(outputs.len(), 4);
    let tip = outputs.iter().find_map(|o| match o {
        UiOutput::Tip { kind, text } => Some((kind.clone(), text.clone())),
        _ => None,
    });
    assert_eq!(tip, Some((TipKind::Error, "rate limited".to_string())));
    let snapshot = find_status(&outputs).expect("operation should succeed");
    assert!(!snapshot.is_processing);
    let (source, text) = collect_stream(outputs)
        .await
        .expect("operation should succeed");
    assert_eq!(source, MessageSource::Error);
    assert_eq!(text, "[Error] rate limited");
}

// ---------------------------------------------------------------------------
// handle_user_message
// ---------------------------------------------------------------------------

#[tokio::test]
async fn handle_user_message_creates_stream_with_prefix() {
    let mut engine = new_engine();

    let outputs = engine.handle_user_message("hello world");

    assert_eq!(engine.messages.len(), 1);
    let msg = &engine.messages[0];
    assert_eq!(msg.role, MessageRole::User);
    assert_eq!(msg.status, MessageStatus::Completed);
    assert_eq!(msg.content, "hello world\n");
    assert!(msg.tool_call.is_none());

    assert_eq!(outputs.len(), 1);
    let (source, text) = collect_stream(outputs)
        .await
        .expect("operation should succeed");
    assert_eq!(source, MessageSource::User);
    assert_eq!(text, "hello world");
}

#[tokio::test]
async fn handle_user_message_multiline_single_stream() {
    let mut engine = new_engine();

    let outputs = engine.handle_user_message("line1\nline2");

    assert_eq!(engine.messages.len(), 1);
    assert_eq!(engine.messages[0].content, "line1\nline2\n");

    let (_, text) = collect_stream(outputs)
        .await
        .expect("operation should succeed");
    assert_eq!(text, "line1\nline2");
}

// ---------------------------------------------------------------------------
// handle_slash_command: /help
// ---------------------------------------------------------------------------

#[tokio::test]
async fn slash_help_returns_all_commands() {
    let mut engine = new_engine();

    let outputs = engine.handle_slash_command("/help");

    assert_eq!(outputs.len(), 1);
    let (_, text) = collect_stream(outputs)
        .await
        .expect("operation should succeed");
    assert!(text.contains("/help"));
    assert!(text.contains("/quit"));
    assert!(text.contains("/status"));
    assert!(text.contains("/plugins"));
    assert!(text.contains("/mcp"));
    assert!(text.contains("/skills"));
    assert!(text.contains("/copy"));
    assert!(text.contains("/export"));
    assert!(text.contains("/new"));
    assert!(text.contains("/resume"));
    assert!(text.contains("/fork"));
    assert!(text.contains("/compact"));
    assert!(!text.contains("/mock-request"));
}

// ---------------------------------------------------------------------------
// handle_slash_command: /quit and /exit
// ---------------------------------------------------------------------------

#[test]
fn slash_quit_produces_exit() {
    let mut engine = new_engine();

    let outputs = engine.handle_slash_command("/quit");

    assert_eq!(outputs.len(), 1);
    match &outputs[0] {
        UiOutput::Exit => {}
        _ => panic!("expected Exit"),
    }
}

#[test]
fn slash_exit_produces_exit() {
    let mut engine = new_engine();

    let outputs = engine.handle_slash_command("/exit");

    assert_eq!(outputs.len(), 1);
    match &outputs[0] {
        UiOutput::Exit => {}
        _ => panic!("expected Exit"),
    }
}

// ---------------------------------------------------------------------------
// handle_slash_command: /status
// ---------------------------------------------------------------------------

#[tokio::test]
async fn slash_status_shows_model_and_tokens() {
    let mut engine = new_engine();
    engine.usage = Usage {
        input_tokens: 42,
        output_tokens: 17,
        ..Default::default()
    };

    let outputs = engine.handle_slash_command("/status");

    assert_eq!(outputs.len(), 1);
    let (_, text) = collect_stream(outputs)
        .await
        .expect("operation should succeed");
    assert!(text.contains("claude-sonnet-4"));
    assert!(text.contains("42"));
    assert!(text.contains("17"));
}

#[tokio::test]
async fn slash_auto_is_session_only_and_rejects_invalid_arguments() {
    let mut engine = new_engine().with_auto_enabled(false);

    let (_, text) = collect_stream(engine.handle_slash_command("/auto"))
        .await
        .expect("status should render");
    assert!(text.contains("disabled"));

    let (_, text) = collect_stream(engine.handle_slash_command("/auto on"))
        .await
        .expect("toggle should render");
    assert!(text.contains("session only"));

    let (_, text) = collect_stream(engine.handle_slash_command("/auto"))
        .await
        .expect("status should render");
    assert!(text.contains("enabled"));

    let (_, text) = collect_stream(engine.handle_slash_command("/auto maybe"))
        .await
        .expect("invalid command should render");
    assert!(text.contains("Usage: /auto"));
    let (_, text) = collect_stream(engine.handle_slash_command("/auto"))
        .await
        .expect("status should render");
    assert!(text.contains("enabled"));
}

#[tokio::test]
async fn slash_auto_reports_configured_evaluator_when_runtime_provides_one() {
    let mut engine = new_engine().with_auto_evaluator_available(true);
    let (_, text) = collect_stream(engine.handle_slash_command("/auto"))
        .await
        .expect("status should render");
    assert!(text.contains("evaluator: configured-model"));
    assert!(!text.contains("unavailable in this slice"));
}

#[tokio::test]
async fn auto_override_resets_when_session_runtime_is_replaced() {
    let mut engine = new_engine().with_auto_enabled(false);
    let _ = engine.handle_slash_command("/auto on");
    let (_, text) = collect_stream(engine.handle_slash_command("/auto"))
        .await
        .expect("status should render");
    assert!(text.contains("enabled"));
    engine.reset_auto_override();
    let (_, text) = collect_stream(engine.handle_slash_command("/auto"))
        .await
        .expect("status should render");
    assert!(text.contains("disabled"));
}

#[tokio::test]
async fn auto_override_notifies_permission_runtime_control() {
    use std::sync::{
        Arc,
        atomic::{AtomicI8, Ordering},
    };

    let observed = Arc::new(AtomicI8::new(-1));
    let callback_observed = observed.clone();
    let mut engine = new_engine()
        .with_auto_enabled(true)
        .with_auto_mode_callback(Arc::new(move |enabled| {
            callback_observed.store(enabled as i8, Ordering::Release);
        }));

    let _ = engine.handle_slash_command("/auto off");
    assert_eq!(observed.load(Ordering::Acquire), 0);
    let _ = engine.handle_slash_command("/auto on");
    assert_eq!(observed.load(Ordering::Acquire), 1);
    engine.reset_auto_override();
    assert_eq!(observed.load(Ordering::Acquire), 1);
}

// ---------------------------------------------------------------------------
// handle_slash_command: /plugins (transition notice) and /mcp
// ---------------------------------------------------------------------------

#[tokio::test]
async fn slash_plugins_shows_diagnostics() {
    let mut engine = new_engine();
    engine.plugin_observations.push(PluginObservation {
        key: "native".to_string(),
        count: 5,
    });

    let outputs = engine.handle_slash_command("/plugins");

    assert_eq!(outputs.len(), 1);
    let (_, text) = collect_stream(outputs)
        .await
        .expect("operation should succeed");
    assert!(text.contains("WASM plugin packages: none loaded"));
    assert!(text.contains("Use /mcp for MCP detail"));
    assert!(text.contains("Provenance observations: 1"));
}

#[tokio::test]
async fn slash_plugins_notice_does_not_leak_mcp_status() {
    let mut engine = new_engine().with_mcp_servers(vec![McpServerDiagnostic {
        name: "github".to_string(),
        connected: true,
        tool_count: 3,
        error: None,
    }]);

    let outputs = engine.handle_slash_command("/plugins");

    let (_, text) = collect_stream(outputs)
        .await
        .expect("operation should succeed");
    assert!(!text.contains("MCP servers (startup snapshot)"));
    assert!(
        !text.contains("github"),
        "individual server names must not appear in /plugins: {text}"
    );
}

#[tokio::test]
async fn slash_plugins_shows_loaded_plugin_packages() {
    let mut engine = new_engine().with_loaded_plugins(vec![LoadedPluginDiagnostic {
        name: "demo".to_string(),
        version: "0.1.0".to_string(),
        carrier: "wasm".to_string(),
        capabilities: vec!["demo.greet".to_string()],
    }]);

    let outputs = engine.handle_slash_command("/plugins");

    let (_, text) = collect_stream(outputs)
        .await
        .expect("operation should succeed");
    assert!(
        text.contains("WASM plugin packages: 1 loaded"),
        "/plugins must show loaded packages: {text}"
    );
    assert!(
        text.contains("demo@0.1.0/wasm"),
        "/plugins must show package identity: {text}"
    );
    assert!(
        text.contains("capabilities: demo.greet"),
        "/plugins must show declared capability: {text}"
    );
}

#[tokio::test]
async fn plugin_diagnostics_use_only_the_requested_observation() {
    let engine = new_engine().with_loaded_plugins(vec![LoadedPluginDiagnostic {
        name: "startup".into(),
        version: "1".into(),
        carrier: "wasm".into(),
        capabilities: vec![],
    }]);
    let before = engine.extension_snapshot();
    let current = [LoadedPluginDiagnostic {
        name: "current".into(),
        version: "2".into(),
        carrier: "wasm".into(),
        capabilities: vec!["current.answer".into()],
    }];
    for (observation, expected) in [
        (None, "WASM plugin packages: unknown"),
        (Some([].as_slice()), "WASM plugin packages: none loaded"),
        (Some(current.as_slice()), "current@2/wasm"),
    ] {
        let (_, text) = collect_stream(vec![engine.plugin_diagnostics(observation)])
            .await
            .expect("local diagnostics");
        assert!(text.contains(expected) && text.contains("MCP servers"));
        assert!(!text.contains("startup"));
        assert_eq!(engine.extension_snapshot(), before);
    }
}

#[tokio::test]
async fn slash_mcp_shows_observations() {
    let mut engine = new_engine();
    engine.plugin_observations.push(PluginObservation {
        key: "native".to_string(),
        count: 5,
    });
    engine.plugin_observations.push(PluginObservation {
        key: "mcp:github".to_string(),
        count: 2,
    });

    let outputs = engine.handle_slash_command("/mcp");

    assert_eq!(outputs.len(), 1);
    let (_, text) = collect_stream(outputs)
        .await
        .expect("operation should succeed");
    assert!(text.contains("Observed tool provenance"));
    assert!(text.contains("native") && text.contains("5 calls"));
    assert!(text.contains("mcp:github") && text.contains("2 calls"));
}

#[tokio::test]
async fn slash_mcp_empty_shows_no_tools_message() {
    let mut engine = new_engine();

    let outputs = engine.handle_slash_command("/mcp");

    assert_eq!(outputs.len(), 1);
    let (_, text) = collect_stream(outputs)
        .await
        .expect("operation should succeed");
    assert!(text.contains("No MCP servers configured"));
}

#[tokio::test]
async fn slash_mcp_shows_startup_mcp_status_before_any_call() {
    let mut engine = new_engine().with_mcp_servers(vec![McpServerDiagnostic {
        name: "github".to_string(),
        connected: true,
        tool_count: 3,
        error: None,
    }]);

    let outputs = engine.handle_slash_command("/mcp");

    let (_, text) = collect_stream(outputs)
        .await
        .expect("operation should succeed");
    assert!(text.contains("MCP servers (startup snapshot)"));
    assert!(text.contains("github (connected, 3 tools)"));
}

#[tokio::test]
async fn slash_hooks_shows_read_only_diagnostics() {
    let mut engine = new_engine();

    let outputs = engine.handle_slash_command("/hooks");

    assert_eq!(outputs.len(), 1);
    let (_, text) = collect_stream(outputs)
        .await
        .expect("operation should succeed");
    assert!(text.contains("Hooks diagnostics"));
    assert!(text.contains("config-introduced hooks: none declared"));
    assert!(text.contains("executable hook carriers: disabled"));
    assert!(text.contains("BeforeProviderCall"));
    assert!(text.contains("TurnComplete"));
}

// ---------------------------------------------------------------------------
// handle_slash_command: /skills
// ---------------------------------------------------------------------------

#[tokio::test]
async fn slash_skills_empty_shows_no_skills_message() {
    let mut engine = new_engine();

    let outputs = engine.handle_slash_command("/skills");

    assert_eq!(outputs.len(), 1);
    let (_, text) = collect_stream(outputs)
        .await
        .expect("operation should succeed");
    assert!(text.contains("No skills available"));
}

#[tokio::test]
async fn slash_skills_lists_runtime_skill_metadata() {
    let mut engine = new_engine().with_skills(vec![SkillDiagnostic {
        name: "review".to_string(),
        description: "Review code".to_string(),
        active: false,
        source: "project".to_string(),
    }]);

    let outputs = engine.handle_slash_command("/skills");

    assert_eq!(outputs.len(), 1);
    let (_, text) = collect_stream(outputs)
        .await
        .expect("operation should succeed");
    assert!(text.contains("Available skills"));
    assert!(text.contains("review"));
    assert!(text.contains("Review code"));
    assert!(text.contains("/skills activate"));
}

#[tokio::test]
async fn slash_skills_activate_emits_typed_request() {
    let mut engine = new_engine().with_skills(vec![SkillDiagnostic {
        name: "review".to_string(),
        description: "Review code".to_string(),
        active: false,
        source: "project".to_string(),
    }]);

    let outputs = engine.handle_slash_command("/skills activate review");

    assert_eq!(outputs.len(), 1);
    match &outputs[0] {
        UiOutput::SkillCommand(SkillCommandRequest::Activate { name }) => {
            assert_eq!(name, "review");
        }
        _ => panic!("expected skill activation request"),
    }
}

#[tokio::test]
async fn slash_skills_reference_emits_typed_request() {
    let mut engine = new_engine().with_skills(vec![SkillDiagnostic {
        name: "review".to_string(),
        description: "Review code".to_string(),
        active: true,
        source: "project".to_string(),
    }]);

    let outputs = engine.handle_slash_command("/skills reference references/rules.md");

    assert_eq!(outputs.len(), 1);
    match &outputs[0] {
        UiOutput::SkillCommand(SkillCommandRequest::Reference { path }) => {
            assert_eq!(path, "references/rules.md");
        }
        _ => panic!("expected skill reference request"),
    }
}

#[tokio::test]
async fn slash_skills_activate_requires_name() {
    let mut engine = new_engine();

    let outputs = engine.handle_slash_command("/skills activate");

    let (source, text) = collect_stream(outputs)
        .await
        .expect("operation should succeed");
    assert_eq!(source, MessageSource::Error);
    assert!(text.contains("Usage: /skills activate <name>"));
}

#[tokio::test]
async fn slash_skills_output_shows_source() {
    let mut engine = new_engine().with_skills(vec![SkillDiagnostic {
        name: "git-skill".to_string(),
        description: "Git operations".to_string(),
        active: false,
        source: "project".to_string(),
    }]);

    let outputs = engine.handle_slash_command("/skills");

    let (_, text) = collect_stream(outputs)
        .await
        .expect("operation should succeed");
    assert!(text.contains("git-skill (project)"));
    assert!(text.contains("Git operations"));
}

#[tokio::test]
async fn slash_skills_shared_shows_shared_source() {
    let mut engine = new_engine().with_skills(vec![SkillDiagnostic {
        name: "shared-skill".to_string(),
        description: "Shared tooling".to_string(),
        active: false,
        source: "shared".to_string(),
    }]);

    let outputs = engine.handle_slash_command("/skills");

    let (_, text) = collect_stream(outputs)
        .await
        .expect("operation should succeed");
    assert!(text.contains("shared-skill (shared)"));
}

#[tokio::test]
async fn slash_skills_output_does_not_leak_body() {
    let mut engine = new_engine().with_skills(vec![SkillDiagnostic {
        name: "secret-skill".to_string(),
        description: "Does secret things".to_string(),
        active: false,
        source: "user".to_string(),
    }]);

    let outputs = engine.handle_slash_command("/skills");

    let (_, text) = collect_stream(outputs)
        .await
        .expect("operation should succeed");
    assert!(text.contains("secret-skill (user)"));
    assert!(text.contains("Does secret things"));
    assert!(!text.contains("## Skill Body"));
    assert!(!text.contains("skill body content"));
}

// ---------------------------------------------------------------------------
// handle_slash_command: unknown
// ---------------------------------------------------------------------------

#[tokio::test]
async fn unknown_command_returns_error_stream() {
    let mut engine = new_engine();

    let outputs = engine.handle_slash_command("/foobar");

    assert_eq!(outputs.len(), 1);
    let (source, text) = collect_stream(outputs)
        .await
        .expect("operation should succeed");
    assert_eq!(source, MessageSource::Error);
    assert!(text.contains("Unknown command"));
    assert!(text.contains("/foobar"));
}

#[test]
fn mock_request_is_model_passthrough_slash_command() {
    assert!(ConversationEngine::is_model_passthrough_slash_command(
        "/mock-request explain this code"
    ));
    assert!(ConversationEngine::is_model_passthrough_slash_command(
        "/mock-request\nexplain this code"
    ));
    assert!(ConversationEngine::is_model_passthrough_slash_command(
        "  /mock-request"
    ));
    assert!(!ConversationEngine::is_model_passthrough_slash_command(
        "/mock-requested"
    ));
    assert!(!ConversationEngine::is_model_passthrough_slash_command(
        "/help"
    ));
}

// ---------------------------------------------------------------------------
// drain_steering_queue / structured steering transaction
// ---------------------------------------------------------------------------

#[tokio::test]
async fn start_user_message_marks_processing_and_streams_user_input() {
    let mut engine = new_engine();

    let outputs = engine.start_user_message("hello");
    let (source, text) = collect_stream(outputs)
        .await
        .expect("operation should succeed");

    assert_eq!(source, MessageSource::User);
    assert_eq!(text, "hello");
    assert!(engine.is_processing());
    assert!(engine.status_snapshot().is_processing);
}

#[test]
fn enqueue_steering_records_queue_and_status() {
    let mut engine = new_engine();

    let outputs = engine.enqueue_steering("queued".to_string());

    assert_eq!(engine.drain_steering_queue(), Some("queued".to_string()));
    assert!(outputs.iter().any(|output| matches!(
        output,
        UiOutput::Tip {
            kind: TipKind::QueueHint,
            ..
        }
    )));
    assert!(outputs.iter().any(|output| matches!(
        output,
        UiOutput::Tip { text, .. } if text.contains("will send after current turn")
            && !text.contains("Esc")
    )));
    assert!(outputs.iter().any(|output| {
        matches!(
            output,
            UiOutput::Status(status) if status.steering_count == 1
        )
    }));
}

#[test]
fn cancel_turn_clears_processing_state() {
    let mut engine = new_engine();
    engine.handle_agent_event(&AgentEvent::TurnStart);
    engine.handle_agent_event(&AgentEvent::TextDelta {
        delta: "partial".to_string(),
    });

    let outputs = engine.cancel_turn();

    assert!(!engine.is_processing());
    assert!(engine.current_turn_text.is_empty());
    assert!(outputs.iter().any(|output| {
        matches!(
            output,
            UiOutput::Status(status) if !status.is_processing && status.phase == Some(TurnPhase::Cancelled)
        )
    }));
}

#[test]
fn phase_transitions_turnstart_to_thinking_to_generating_to_end() {
    let mut engine = new_engine();

    let start = engine.handle_agent_event(&AgentEvent::TurnStart);
    let start_status = find_status(&start).expect("turn start status");
    assert_eq!(start_status.phase, Some(TurnPhase::Connecting));

    let thinking = engine.handle_agent_event(&AgentEvent::ThinkingDelta {
        delta: "analyzing".to_string(),
    });
    let thinking_status = find_status(&thinking).expect("thinking status");
    assert_eq!(thinking_status.phase, Some(TurnPhase::Thinking));

    let generating = engine.handle_agent_event(&AgentEvent::TextDelta {
        delta: "result".to_string(),
    });
    let generating_status = find_status(&generating).expect("text delta status");
    assert_eq!(generating_status.phase, Some(TurnPhase::Generating));

    let end = engine.handle_agent_event(&AgentEvent::TurnEnd {
        usage: Usage::default(),
        stop_reason: StopReason::EndTurn,
    });
    let end_status = find_status(&end).expect("turn end status");
    assert_eq!(end_status.phase, None);
}

#[test]
fn timeout_error_sets_timed_out_phase() {
    let mut engine = new_engine();
    engine.handle_agent_event(&AgentEvent::TurnStart);

    let outputs = engine.handle_agent_event(&AgentEvent::Error {
        message: "request timed out after 30s".to_string(),
    });
    let status = find_status(&outputs).expect("error status");
    assert_eq!(status.phase, Some(TurnPhase::TimedOut));
}

#[test]
fn drain_steering_queue_preserves_legacy_single_item_fifo_behavior() {
    let mut engine = new_engine();
    engine.enqueue_steering("first".to_string());
    engine.enqueue_steering("second".to_string());

    assert_eq!(engine.drain_steering_queue(), Some("first".to_string()));
    assert_eq!(engine.drain_steering_queue(), Some("second".to_string()));
    assert_eq!(engine.drain_steering_queue(), None);
}

// ---------------------------------------------------------------------------
// Plugin provenance
// ---------------------------------------------------------------------------

#[test]
fn provenance_native_key() {
    let mut engine = new_engine();

    engine.handle_agent_event(&AgentEvent::ToolCall {
        call: make_tool_call("bash", ToolProvenance::Native),
        provenance: ToolProvenance::Native,
        summary_fields: vec![],
    });

    assert_eq!(engine.plugin_observations.len(), 1);
    assert_eq!(engine.plugin_observations[0].key, "native");
    assert_eq!(engine.plugin_observations[0].count, 1);
}

#[test]
fn provenance_mcp_remote_key() {
    let mut engine = new_engine();

    engine.handle_agent_event(&AgentEvent::ToolCall {
        call: make_tool_call(
            "search",
            ToolProvenance::McpRemote {
                server: "github".to_string(),
            },
        ),
        provenance: ToolProvenance::McpRemote {
            server: "github".to_string(),
        },
        summary_fields: vec![],
    });

    assert_eq!(engine.plugin_observations.len(), 1);
    assert_eq!(engine.plugin_observations[0].key, "mcp:github");
    assert_eq!(engine.plugin_observations[0].count, 1);
}

#[test]
fn provenance_truncates_long_server_names() {
    let mut engine = new_engine();
    let long_name = "a".repeat(30); // 30 chars, > 24

    engine.handle_agent_event(&AgentEvent::ToolCall {
        call: make_tool_call(
            "tool",
            ToolProvenance::McpRemote {
                server: long_name.clone(),
            },
        ),
        provenance: ToolProvenance::McpRemote {
            server: long_name.clone(),
        },
        summary_fields: vec![],
    });

    assert_eq!(engine.plugin_observations.len(), 1);
    let key = &engine.plugin_observations[0].key;
    assert!(key.starts_with("mcp:"));
    // "mcp:" + 23 chars + "…" = 28 chars
    assert_eq!(key.chars().count(), 4 + 23 + 1); // "mcp:" + 23 + ellipsis
    assert!(key.ends_with('…'));
}

#[test]
fn provenance_increment_existing() {
    let mut engine = new_engine();

    engine.handle_agent_event(&AgentEvent::ToolCall {
        call: make_tool_call("bash", ToolProvenance::Native),
        provenance: ToolProvenance::Native,
        summary_fields: vec![],
    });
    engine.handle_agent_event(&AgentEvent::ToolCall {
        call: make_tool_call("bash", ToolProvenance::Native),
        provenance: ToolProvenance::Native,
        summary_fields: vec![],
    });
    engine.handle_agent_event(&AgentEvent::ToolCall {
        call: make_tool_call("bash", ToolProvenance::Native),
        provenance: ToolProvenance::Native,
        summary_fields: vec![],
    });

    assert_eq!(engine.plugin_observations.len(), 1);
    assert_eq!(engine.plugin_observations[0].count, 3);
}

#[test]
fn provenance_groups_mcp_servers() {
    let mut engine = new_engine();

    engine.handle_agent_event(&AgentEvent::ToolCall {
        call: make_tool_call(
            "search",
            ToolProvenance::McpRemote {
                server: "github".to_string(),
            },
        ),
        provenance: ToolProvenance::McpRemote {
            server: "github".to_string(),
        },
        summary_fields: vec![],
    });
    engine.handle_agent_event(&AgentEvent::ToolCall {
        call: make_tool_call(
            "list",
            ToolProvenance::McpRemote {
                server: "filesystem".to_string(),
            },
        ),
        provenance: ToolProvenance::McpRemote {
            server: "filesystem".to_string(),
        },
        summary_fields: vec![],
    });
    engine.handle_agent_event(&AgentEvent::ToolCall {
        call: make_tool_call(
            "search2",
            ToolProvenance::McpRemote {
                server: "github".to_string(),
            },
        ),
        provenance: ToolProvenance::McpRemote {
            server: "github".to_string(),
        },
        summary_fields: vec![],
    });

    assert_eq!(engine.plugin_observations.len(), 2);
    let github = engine
        .plugin_observations
        .iter()
        .find(|e| e.key == "mcp:github")
        .expect("operation should succeed");
    let fs = engine
        .plugin_observations
        .iter()
        .find(|e| e.key == "mcp:filesystem")
        .expect("operation should succeed");
    assert_eq!(github.count, 2);
    assert_eq!(fs.count, 1);
}

#[test]
fn provenance_plugin_key() {
    let mut engine = new_engine();
    let provenance = ToolProvenance::Plugin {
        name: "my-plugin".to_string(),
        version: "0.1.0".to_string(),
        carrier: "wasm".to_string(),
    };

    engine.handle_agent_event(&AgentEvent::ToolCall {
        call: make_tool_call("custom_tool", provenance.clone()),
        provenance,
        summary_fields: vec![],
    });

    assert_eq!(engine.plugin_observations.len(), 1);
    assert_eq!(
        engine.plugin_observations[0].key,
        "plugin:my-plugin@0.1.0/wasm"
    );
    assert_eq!(engine.plugin_observations[0].count, 1);
}

#[test]
fn provenance_truncates_long_plugin_names() {
    let mut engine = new_engine();
    let long_name = "a".repeat(30);
    let provenance = ToolProvenance::Plugin {
        name: long_name.clone(),
        version: "0.1.0".to_string(),
        carrier: "wasm".to_string(),
    };

    engine.handle_agent_event(&AgentEvent::ToolCall {
        call: make_tool_call("tool", provenance.clone()),
        provenance,
        summary_fields: vec![],
    });

    assert_eq!(engine.plugin_observations.len(), 1);
    let key = &engine.plugin_observations[0].key;
    assert!(key.starts_with("plugin:"));
    assert!(key.contains('…'));
    assert!(key.ends_with("@0.1.0/wasm"));
}

#[test]
fn provenance_groups_plugin_packages_separately_from_mcp() {
    let mut engine = new_engine();

    engine.handle_agent_event(&AgentEvent::ToolCall {
        call: make_tool_call(
            "search",
            ToolProvenance::McpRemote {
                server: "github".to_string(),
            },
        ),
        provenance: ToolProvenance::McpRemote {
            server: "github".to_string(),
        },
        summary_fields: vec![],
    });
    engine.handle_agent_event(&AgentEvent::ToolCall {
        call: make_tool_call(
            "custom",
            ToolProvenance::Plugin {
                name: "my-plugin".to_string(),
                version: "0.1.0".to_string(),
                carrier: "wasm".to_string(),
            },
        ),
        provenance: ToolProvenance::Plugin {
            name: "my-plugin".to_string(),
            version: "0.1.0".to_string(),
            carrier: "wasm".to_string(),
        },
        summary_fields: vec![],
    });

    assert_eq!(engine.plugin_observations.len(), 2);
    assert!(
        engine
            .plugin_observations
            .iter()
            .any(|e| e.key == "mcp:github")
    );
    assert!(
        engine
            .plugin_observations
            .iter()
            .any(|e| e.key == "plugin:my-plugin@0.1.0/wasm")
    );
}

// ---------------------------------------------------------------------------
// Transcript tests
// ---------------------------------------------------------------------------

#[test]
fn last_assistant_text_returns_latest() {
    let mut engine = new_engine();

    assert!(engine.last_assistant_text().is_none());

    engine.handle_user_message("hello");
    assert!(engine.last_assistant_text().is_none());

    engine.messages.push(ChatMessage {
        role: MessageRole::Assistant,
        status: MessageStatus::Completed,
        content: "I can help!".to_string(),
        tool_call: None,
        created_at: std::time::Instant::now(),
    });
    assert_eq!(
        engine.last_assistant_text(),
        Some("I can help!".to_string())
    );

    engine.messages.push(ChatMessage {
        role: MessageRole::Assistant,
        status: MessageStatus::Completed,
        content: "Updated answer.".to_string(),
        tool_call: None,
        created_at: std::time::Instant::now(),
    });
    assert_eq!(
        engine.last_assistant_text(),
        Some("Updated answer.".to_string())
    );
}

#[test]
fn last_assistant_text_skips_tool_calls() {
    let mut engine = new_engine();

    engine.messages.push(ChatMessage {
        role: MessageRole::Assistant,
        status: MessageStatus::Completed,
        content: String::new(),
        tool_call: Some(crate::types::ToolCallInfo {
            tool_name: "bash".to_string(),
            arguments: "{}".to_string(),
            provenance: ToolProvenance::Native,
            result: None,
        }),
        created_at: std::time::Instant::now(),
    });
    assert!(engine.last_assistant_text().is_none());

    engine.messages.push(ChatMessage {
        role: MessageRole::Assistant,
        status: MessageStatus::Completed,
        content: "Here's the result.".to_string(),
        tool_call: None,
        created_at: std::time::Instant::now(),
    });
    assert_eq!(
        engine.last_assistant_text(),
        Some("Here's the result.".to_string())
    );
}

#[test]
fn transcript_plain_text_concatenates_messages() {
    let mut engine = new_engine();
    engine.handle_user_message("hello");
    engine.messages.push(ChatMessage {
        role: MessageRole::Assistant,
        status: MessageStatus::Completed,
        content: "Hi there!".to_string(),
        tool_call: None,
        created_at: std::time::Instant::now(),
    });

    let plain = engine.transcript_plain_text();
    assert!(plain.contains("hello"));
    assert!(plain.contains("Hi there!"));
}

#[test]
fn transcript_markdown_concatenates_messages() {
    let mut engine = new_engine();
    engine.handle_user_message("hello");
    engine.messages.push(ChatMessage {
        role: MessageRole::Assistant,
        status: MessageStatus::Completed,
        content: "Hi there!".to_string(),
        tool_call: None,
        created_at: std::time::Instant::now(),
    });

    let md = engine.transcript_markdown();
    assert!(md.contains("hello"));
    assert!(md.contains("Hi there!"));
}

#[tokio::test]
async fn transcript_plain_text_includes_tool_call_details() {
    let mut engine = new_engine();
    engine.handle_agent_event(&AgentEvent::ToolCall {
        call: make_tool_call("bash", ToolProvenance::Native),
        provenance: ToolProvenance::Native,
        summary_fields: vec![],
    });
    engine.handle_agent_event(&AgentEvent::ToolResult {
        todo_presentation: None,
        result: make_tool_result("output", false),
    });

    let plain = engine.transcript_plain_text();
    assert!(plain.contains("bash"));
    assert!(plain.contains("[native]"));
    assert!(plain.contains("✓ output"));
}

#[tokio::test]
async fn transcript_markdown_includes_tool_call_details() {
    let mut engine = new_engine();
    engine.handle_agent_event(&AgentEvent::ToolCall {
        call: make_tool_call("bash", ToolProvenance::Native),
        provenance: ToolProvenance::Native,
        summary_fields: vec![],
    });
    engine.handle_agent_event(&AgentEvent::ToolResult {
        todo_presentation: None,
        result: make_tool_result("output", false),
    });

    let md = engine.transcript_markdown();
    assert!(md.contains("bash"));
    assert!(md.contains("[native]"));
    assert!(md.contains("```json"));
    assert!(md.contains("**Result:**"));
    assert!(md.contains("output"));
}

// ---------------------------------------------------------------------------
// complete_slash_command
// ---------------------------------------------------------------------------

#[test]
fn complete_slash_command_empty_prefix_returns_all() {
    let engine = new_engine();

    let completions = engine.complete_slash_command("");

    assert!(completions.contains(&"/help"));
    assert!(completions.contains(&"/quit"));
    assert!(completions.contains(&"/exit"));
    assert!(completions.contains(&"/status"));
    assert!(completions.contains(&"/plugins"));
    assert!(completions.contains(&"/skills"));
    assert!(completions.contains(&"/copy"));
    assert!(completions.contains(&"/export"));
    assert_eq!(completions, ConversationEngine::slash_commands());
}

#[test]
fn complete_slash_command_matches_prefix() {
    let engine = new_engine();

    let completions = engine.complete_slash_command("/h");

    assert_eq!(completions, vec!["/help", "/hooks"]);
}

#[test]
fn complete_slash_command_no_match_returns_empty() {
    let engine = new_engine();

    let completions = engine.complete_slash_command("/zzz");

    assert!(completions.is_empty());
}

#[test]
fn complete_slash_command_multiple_matches() {
    let engine = new_engine();

    let completions = engine.complete_slash_command("/c");

    assert_eq!(completions, vec!["/compact", "/copy", "/connect"]);
}

#[test]
fn complete_slash_command_hides_mock_request_diagnostics() {
    let engine = new_engine();

    let completions = engine.complete_slash_command("/mock");

    assert!(completions.is_empty());
}

#[tokio::test]
async fn every_visible_slash_command_has_an_execution_path() {
    let mut engine = new_engine();
    let commands: Vec<String> = engine
        .complete_slash_command("")
        .into_iter()
        .map(str::to_owned)
        .collect();

    for command in commands {
        let outputs = engine.handle_slash_command(&command);
        assert!(!outputs.is_empty(), "{command} produced no output");
        if let Some((_, text)) = collect_stream(outputs).await {
            assert!(
                !text.contains("Unknown command"),
                "{command} is only a placeholder"
            );
        }
    }
}

#[test]
fn slash_todo_list_produces_read_only_request() {
    let mut engine = new_engine();

    let outputs = engine.handle_slash_command("/todo list --status blocked --sort created");

    assert_eq!(outputs.len(), 1);
    match &outputs[0] {
        UiOutput::TodoCommand(req) => {
            assert_eq!(req.action, TodoCommandAction::List);
            assert_eq!(req.status_filter.as_deref(), Some("blocked"));
            assert_eq!(req.sort.as_deref(), Some("created"));
        }
        _ => panic!("expected todo command request"),
    }
}

#[test]
fn slash_todo_show_produces_read_only_request() {
    let mut engine = new_engine();

    let outputs = engine.handle_slash_command("/todo show abc123");

    match &outputs[0] {
        UiOutput::TodoCommand(req) => {
            assert_eq!(
                req.action,
                TodoCommandAction::Show {
                    id: "abc123".to_string()
                }
            );
        }
        _ => panic!("expected todo command request"),
    }
}

#[test]
fn slash_todo_export_json_produces_read_only_request() {
    let mut engine = new_engine();

    let outputs = engine.handle_slash_command("/todo export json --priority high");

    match &outputs[0] {
        UiOutput::TodoCommand(req) => {
            assert_eq!(
                req.action,
                TodoCommandAction::Export {
                    format: TodoExportFormat::Json
                }
            );
            assert_eq!(req.priority_filter.as_deref(), Some("high"));
        }
        _ => panic!("expected todo command request"),
    }
}

#[test]
fn slash_todo_delete_with_confirm_parses_request() {
    let mut engine = new_engine();

    let outputs = engine.handle_slash_command("/todo delete abc12345 --confirm");

    match &outputs[0] {
        UiOutput::TodoCommand(req) => {
            assert_eq!(
                req.action,
                TodoCommandAction::Delete {
                    id: "abc12345".to_string(),
                    confirm: true,
                }
            );
        }
        _ => panic!("expected todo command request"),
    }
}

#[test]
fn slash_todo_delete_without_confirm_parses_request() {
    let mut engine = new_engine();

    let outputs = engine.handle_slash_command("/todo delete abc12345");

    match &outputs[0] {
        UiOutput::TodoCommand(req) => {
            assert_eq!(
                req.action,
                TodoCommandAction::Delete {
                    id: "abc12345".to_string(),
                    confirm: false,
                }
            );
        }
        _ => panic!("expected todo command request"),
    }
}

#[tokio::test]
async fn slash_todo_delete_without_id_returns_error() {
    let mut engine = new_engine();

    let outputs = engine.handle_slash_command("/todo delete");

    let (source, text) = collect_stream(outputs)
        .await
        .expect("operation should succeed");
    assert_eq!(source, MessageSource::Error);
    assert!(text.contains("Usage: /todo delete"));
}

#[test]
fn thinking_delta_updates_preview_without_history() {
    let mut engine = new_engine();
    engine.handle_agent_event(&AgentEvent::TurnStart);

    let outputs = engine.handle_agent_event(&AgentEvent::ThinkingDelta {
        delta: "checking constraints".to_string(),
    });

    assert!(matches!(
        &outputs[0],
        UiOutput::ThinkingPreview { text: Some(text) } if text == "checking constraints"
    ));
    assert!(engine.messages.is_empty());

    let outputs = engine.handle_agent_event(&AgentEvent::TurnEnd {
        usage: Usage::default(),
        stop_reason: StopReason::EndTurn,
    });
    assert!(
        outputs
            .iter()
            .any(|output| matches!(output, UiOutput::ThinkingPreview { text: None }))
    );
    assert!(
        outputs.iter().any(|output| matches!(
            output,
            UiOutput::Content(ContentOutput::Block {
                source: MessageSource::Reasoning,
                text,
            }) if text == "Thinking: checking constraints\n"
        )),
        "finalized thinking must use the non-streaming output path"
    );
    assert_eq!(engine.messages.len(), 1);
    assert_eq!(engine.messages[0].role, MessageRole::Reasoning);
    assert_eq!(engine.messages[0].content, "checking constraints");
}

// ---------------------------------------------------------------------------

#[tokio::test]
async fn slash_agile_without_workspace_returns_unavailable() {
    let mut engine = new_engine();
    let outputs = engine.handle_slash_command("/agile status");
    assert_eq!(outputs.len(), 1);
    if let Some((_, text)) = collect_stream(outputs).await {
        assert!(text.contains("unavailable") || text.contains("no workspace"));
    }
}

#[tokio::test]
async fn slash_agile_with_workspace_returns_governance_summary() {
    let dir = tempfile::tempdir().expect("operation should succeed");
    let docs_dir = dir.path().join("docs");
    std::fs::create_dir_all(docs_dir.join("iterations")).expect("operation should succeed");
    std::fs::write(
        docs_dir.join("BOARD.md"),
        "# Board\n\n## Now\n\n| Item | State | Owner Doc | Gate |\n|---|---|---|---|\n| I080 Test | Active | [x](x.md) | Gate |\n\n## Next\n\n| Item | State | Owner Doc | Gate |\n|---|---|---|---|\n| I081 Next | Planned | [x](x.md) | Evidence |\n",
    )
    .expect("operation should succeed");
    std::fs::write(
        docs_dir.join("iterations").join("README.md"),
        "## Current Iterations\n\n| ID | Codename | State | Verified |\n|---|---|---|---|\n| I080 | Frontline | Planned | no |\n",
    )
    .expect("operation should succeed");

    let mut engine = ConversationEngine::new("test".to_string(), "test".to_string())
        .with_workspace_root(dir.path().to_path_buf());
    let outputs = engine.handle_slash_command("/agile status");
    assert_eq!(outputs.len(), 1);
    if let Some((_, text)) = collect_stream(outputs).await {
        assert!(text.contains("Governance Status"));
        assert!(text.contains("I080 Test"));
        assert!(text.contains("I081 Next"));
        assert!(text.contains("Frontline"));
    }
}

#[tokio::test]
async fn slash_validate_without_workspace_returns_unavailable() {
    let mut engine = new_engine();
    let outputs = engine.handle_slash_command("/validate governance");
    assert_eq!(outputs.len(), 1);
    let (_, text) = collect_stream(outputs)
        .await
        .expect("operation should succeed");
    assert!(text.contains("unavailable") || text.contains("no workspace"));
}

#[tokio::test]
async fn slash_validate_governance_uses_internal_profile() {
    let dir = tempfile::tempdir().expect("operation should succeed");
    let gov_dir = dir.path().join(".agent-governance");
    std::fs::create_dir_all(&gov_dir).expect("operation should succeed");
    std::fs::write(gov_dir.join("manifest.yaml"), "profile: product\n")
        .expect("operation should succeed");
    let script_dir = dir.path().join("scripts");
    std::fs::create_dir_all(&script_dir).expect("operation should succeed");
    std::fs::write(
        script_dir.join("validate_project_governance.sh"),
        "#!/usr/bin/env bash\ntouch executed-marker\n",
    )
    .expect("operation should succeed");

    let mut engine = ConversationEngine::new("test".to_string(), "test".to_string())
        .with_workspace_root(dir.path().to_path_buf());
    let outputs = engine.handle_slash_command("/validate governance");

    assert_eq!(outputs.len(), 1);
    let (_, text) = collect_stream(outputs)
        .await
        .expect("operation should succeed");
    assert!(text.contains("Talos Validation Evidence"));
    assert!(text.contains("internal:governance_validation"));
    assert!(text.contains("execution") || text.contains("allowlisted validation profile"));
    assert!(!dir.path().join("executed-marker").exists());
}

#[tokio::test]
async fn slash_validate_rejects_host_tool_profiles() {
    let mut engine = new_engine();
    let outputs = engine.handle_slash_command("/validate workspace");
    assert_eq!(outputs.len(), 1);
    let (_, text) = collect_stream(outputs)
        .await
        .expect("operation should succeed");
    assert!(text.contains("Unsupported internal validation profile"));
}

// ---------------------------------------------------------------------------
// Status snapshot
// ---------------------------------------------------------------------------

#[test]
fn status_snapshot_reflects_current_state() {
    let mut engine = new_engine();
    engine.enqueue_steering("steer".to_string());
    engine.followup_queue.push("follow".to_string());
    engine.followup_queue.push("up".to_string());
    engine.is_processing = true;
    engine.branch_id = Some("b-123".to_string());
    engine.set_model_info(&ModelInfo {
        model_name: "claude-sonnet-4".to_string(),
        provider: "anthropic".to_string(),
        variant: Some("medium-reasoning".to_string()),
        ..Default::default()
    });

    let snapshot = engine.status_snapshot();

    assert_eq!(snapshot.model_name, "claude-sonnet-4");
    assert_eq!(snapshot.steering_count, 1);
    assert_eq!(snapshot.followup_count, 2);
    assert!(snapshot.is_processing);
    assert_eq!(snapshot.branch_id, Some("b-123".to_string()));
    assert_eq!(snapshot.variant.as_deref(), Some("medium-reasoning"));
}

// ---------------------------------------------------------------------------
// Full turn integration
// ---------------------------------------------------------------------------

#[tokio::test]
async fn full_turn_lifecycle() {
    let mut engine = new_engine();

    let outputs = engine.handle_user_message("What is 2+2?");
    let (_, text) = collect_stream(outputs)
        .await
        .expect("operation should succeed");
    assert_eq!(text, "What is 2+2?");

    engine.handle_agent_event(&AgentEvent::TurnStart);

    let text_outputs = engine.handle_agent_event(&AgentEvent::TextDelta {
        delta: "2+2 equals 4.\n".to_string(),
    });
    assert!(matches!(
        &text_outputs[1],
        UiOutput::Content(ContentOutput::Delta { text }) if text == "2+2 equals 4.\n"
    ));

    let outputs = engine.handle_agent_event(&AgentEvent::ToolCall {
        call: make_tool_call("calculator", ToolProvenance::Native),
        provenance: ToolProvenance::Native,
        summary_fields: vec![],
    });
    let display = find_tool_call(&outputs).expect("operation should succeed");
    assert_eq!(display.tool_name, "calculator");

    let outputs = engine.handle_agent_event(&AgentEvent::ToolResult {
        todo_presentation: None,
        result: make_tool_result("4", false),
    });
    let result_display = find_tool_result(&outputs).expect("operation should succeed");
    assert!(result_display.content.contains("4"));

    let outputs = engine.handle_agent_event(&AgentEvent::TurnEnd {
        stop_reason: StopReason::EndTurn,
        usage: Usage {
            input_tokens: 200,
            output_tokens: 30,
            ..Default::default()
        },
    });
    let completed =
        engine.handle_turn_completed(&talos_core::session::TurnCompletionStatus::Success {
            final_text: "2+2 equals 4.\n".to_string(),
            new_messages: vec![],
        });

    assert!(!engine.is_processing);
    assert_eq!(engine.messages.len(), 3);

    let last = &engine.messages[engine.messages.len() - 1];
    assert_eq!(last.role, MessageRole::Assistant);
    assert_eq!(last.content, "2+2 equals 4.\n");

    assert!(outputs.iter().any(|o| matches!(o, UiOutput::Status(_))));
    assert!(
        !find_status(&completed)
            .expect("operation should succeed")
            .is_processing
    );
}

#[test]
fn canonical_tool_loop_uses_one_fifo_content_protocol_without_legacy_streams() {
    let mut engine = new_engine();
    let mut outputs = engine.handle_turn_started();
    outputs.extend(engine.handle_agent_event(&AgentEvent::TurnStart));
    outputs.extend(engine.handle_agent_event(&AgentEvent::ThinkingDelta {
        delta: "inspect first".into(),
    }));
    outputs.extend(engine.handle_agent_event(&AgentEvent::TextDelta {
        delta: "before tool\n".into(),
    }));
    outputs.extend(engine.handle_agent_event(&AgentEvent::ToolCallStarted {
        name: "read".into(),
    }));
    outputs.extend(engine.handle_agent_event(&AgentEvent::ToolCall {
        call: make_tool_call("read", ToolProvenance::Native),
        provenance: ToolProvenance::Native,
        summary_fields: vec![],
    }));
    outputs.extend(engine.handle_agent_event(&AgentEvent::TurnEnd {
        stop_reason: StopReason::ToolUse,
        usage: Usage::default(),
    }));
    outputs.extend(engine.handle_agent_event(&AgentEvent::ToolResult {
        todo_presentation: None,
        result: make_tool_result("tool output", false),
    }));
    outputs.extend(engine.handle_agent_event(&AgentEvent::TurnStart));
    outputs.extend(engine.handle_agent_event(&AgentEvent::TextDelta {
        delta: "after tool\n".into(),
    }));
    outputs.extend(engine.handle_agent_event(&AgentEvent::TurnEnd {
        stop_reason: StopReason::EndTurn,
        usage: Usage::default(),
    }));
    outputs.extend(engine.handle_turn_completed(
        &talos_core::session::TurnCompletionStatus::Success {
            final_text: "after tool\n".into(),
            new_messages: vec![],
        },
    ));

    assert!(
        outputs
            .iter()
            .all(|output| !matches!(output, UiOutput::Stream(_))),
        "canonical runtime path must not create nested stream receivers"
    );
    let content = outputs
        .iter()
        .filter_map(|output| match output {
            UiOutput::Content(ContentOutput::Block { source, text })
                if *source == MessageSource::Reasoning =>
            {
                Some(text.as_str())
            }
            UiOutput::Content(ContentOutput::Delta { text }) => Some(text.as_str()),
            _ => None,
        })
        .collect::<String>();
    assert_eq!(
        content,
        "Thinking: inspect first\nbefore tool\nafter tool\n"
    );
    assert!(!engine.is_processing());
}

// ---------------------------------------------------------------------------
// Edge cases
// ---------------------------------------------------------------------------

#[test]
fn turn_end_resets_scrolled_line_count() {
    let mut engine = new_engine();
    engine.handle_agent_event(&AgentEvent::TurnStart);
    engine.scrollback.scrolled_line_count = 5;

    engine.handle_agent_event(&AgentEvent::TurnEnd {
        stop_reason: StopReason::EndTurn,
        usage: Usage::default(),
    });

    assert_eq!(engine.scrollback.scrolled_line_count, 0);
}

#[test]
fn tool_call_records_provenance() {
    let mut engine = new_engine();

    engine.handle_agent_event(&AgentEvent::ToolCall {
        call: make_tool_call(
            "search",
            ToolProvenance::McpRemote {
                server: "github".to_string(),
            },
        ),
        provenance: ToolProvenance::McpRemote {
            server: "github".to_string(),
        },
        summary_fields: vec![],
    });

    assert_eq!(engine.plugin_observations.len(), 1);
    assert_eq!(engine.plugin_observations[0].key, "mcp:github");
}

#[test]
fn append_message_plain_adds_newline_if_missing() {
    let msg = ChatMessage {
        role: MessageRole::User,
        status: MessageStatus::Completed,
        content: "no trailing newline".to_string(),
        tool_call: None,
        created_at: std::time::Instant::now(),
    };

    let mut out = String::new();
    ConversationEngine::append_message_plain(&mut out, &msg);
    assert!(out.ends_with('\n'));
}

#[test]
fn append_message_plain_preserves_existing_newline() {
    let msg = ChatMessage {
        role: MessageRole::User,
        status: MessageStatus::Completed,
        content: "has trailing newline\n".to_string(),
        tool_call: None,
        created_at: std::time::Instant::now(),
    };

    let mut out = String::new();
    ConversationEngine::append_message_plain(&mut out, &msg);
    assert_eq!(out, "has trailing newline\n");
    // Should not add a second newline
    assert!(!out.ends_with("\n\n"));
}

#[test]
fn followup_queue_not_affected_by_conversation_engine() {
    let mut engine = new_engine();
    engine.followup_queue.push("task1".to_string());

    engine.handle_user_message("hello");
    engine.handle_agent_event(&AgentEvent::TurnStart);

    assert_eq!(engine.followup_queue.len(), 1);
    assert_eq!(engine.followup_queue[0], "task1");
}

// ---------------------------------------------------------------------------
// Stream source verification
// ---------------------------------------------------------------------------

#[tokio::test]
async fn user_message_stream_source_is_user() {
    let mut engine = new_engine();
    let outputs = engine.handle_user_message("test");
    let (source, _) = collect_stream(outputs)
        .await
        .expect("operation should succeed");
    assert_eq!(source, MessageSource::User);
}

#[tokio::test]
async fn error_stream_source_is_error() {
    let mut engine = new_engine();
    let outputs = engine.handle_agent_event(&AgentEvent::Error {
        message: "test error".to_string(),
    });
    let (source, _) = collect_stream(outputs)
        .await
        .expect("operation should succeed");
    assert_eq!(source, MessageSource::Error);
}

#[tokio::test]
async fn slash_help_stream_source_is_system() {
    let mut engine = new_engine();
    let outputs = engine.handle_slash_command("/help");
    let (source, _) = collect_stream(outputs)
        .await
        .expect("operation should succeed");
    assert_eq!(source, MessageSource::System);
}

#[tokio::test]
async fn slash_status_stream_source_is_system() {
    let mut engine = new_engine();
    let outputs = engine.handle_slash_command("/status");
    let (source, _) = collect_stream(outputs)
        .await
        .expect("operation should succeed");
    assert_eq!(source, MessageSource::System);
}

#[tokio::test]
async fn unknown_command_stream_source_is_error() {
    let mut engine = new_engine();
    let outputs = engine.handle_slash_command("/unknown");
    let (source, _) = collect_stream(outputs)
        .await
        .expect("operation should succeed");
    assert_eq!(source, MessageSource::Error);
}

// ---------------------------------------------------------------------------
// handle_slash_command: /fork
// ---------------------------------------------------------------------------

#[tokio::test]
async fn slash_fork_produces_session_fork_output() {
    let mut engine = new_engine();
    let outputs = engine.handle_slash_command("/fork");
    assert_eq!(outputs.len(), 1);
    assert!(matches!(outputs[0], UiOutput::SessionFork(_)));
}

#[tokio::test]
async fn slash_fork_refuses_while_processing() {
    let mut engine = new_engine();
    engine.is_processing = true;
    let outputs = engine.handle_slash_command("/fork");
    assert_eq!(outputs.len(), 1);
    let (source, text) = collect_stream(outputs)
        .await
        .expect("operation should succeed");
    assert_eq!(source, MessageSource::System);
    assert!(text.contains("Cannot fork a session while a turn is active"));
}

#[tokio::test]
async fn slash_fork_stream_source_is_system() {
    let mut engine = new_engine();
    engine.is_processing = true;
    let outputs = engine.handle_slash_command("/fork");
    let (source, _) = collect_stream(outputs)
        .await
        .expect("operation should succeed");
    assert_eq!(source, MessageSource::System);
}

// ---------------------------------------------------------------------------
// handle_slash_command: /model
// ---------------------------------------------------------------------------

#[test]
fn slash_model_no_arg_emits_switch_request_with_empty_id() {
    let mut engine = new_engine();
    let outputs = engine.handle_slash_command("/model");
    assert_eq!(outputs.len(), 1);
    match &outputs[0] {
        UiOutput::ModelSwitchRequest(req) => {
            assert_eq!(req.model_id, "");
            assert!(!req.provider_needs_credential);
        }
        _ => panic!("expected ModelSwitchRequest"),
    }
}

#[test]
fn slash_model_with_id_emits_switch_request_with_model_id() {
    let mut engine = new_engine();
    let outputs = engine.handle_slash_command("/model gpt-4o");
    assert_eq!(outputs.len(), 1);
    match &outputs[0] {
        UiOutput::ModelSwitchRequest(req) => {
            assert_eq!(req.model_id, "gpt-4o");
            assert!(!req.provider_needs_credential);
        }
        _ => panic!("expected ModelSwitchRequest"),
    }
}

#[test]
fn slash_connect_no_arg_emits_connect_request_with_empty_provider() {
    let mut engine = new_engine();
    let outputs = engine.handle_slash_command("/connect");
    assert_eq!(outputs.len(), 1);
    match &outputs[0] {
        UiOutput::ConnectProviderRequest { provider } => {
            assert_eq!(provider, "");
        }
        _ => panic!("expected ConnectProviderRequest"),
    }
}

#[test]
fn slash_connect_with_arg_emits_connect_request_with_provider() {
    let mut engine = new_engine();
    let outputs = engine.handle_slash_command("/connect openai");
    assert_eq!(outputs.len(), 1);
    match &outputs[0] {
        UiOutput::ConnectProviderRequest { provider } => {
            assert_eq!(provider, "openai");
        }
        _ => panic!("expected ConnectProviderRequest"),
    }
}

#[test]
fn model_and_connect_commands_have_no_arg_hint() {
    let registry = crate::command_registry();
    let model = registry.find("/model").expect("/model registered");
    let connect = registry.find("/connect").expect("/connect registered");
    assert!(
        model.arg_hint.is_none(),
        "/model must have no arg_hint (TUI-033 parameterless)"
    );
    assert!(
        connect.arg_hint.is_none(),
        "/connect must have no arg_hint (TUI-033 parameterless)"
    );
    assert!(!model.accepts_inline_arguments());
    assert!(!connect.accepts_inline_arguments());
}

#[tokio::test]
async fn slash_model_refuses_while_processing() {
    let mut engine = new_engine();
    engine.is_processing = true;
    let outputs = engine.handle_slash_command("/model");
    assert_eq!(outputs.len(), 1);
    let (source, text) = collect_stream(outputs)
        .await
        .expect("operation should succeed");
    assert_eq!(source, MessageSource::System);
    assert!(text.contains("Cannot switch models while a turn is active"));
}

#[tokio::test]
async fn slash_model_stream_source_is_system_when_processing() {
    let mut engine = new_engine();
    engine.is_processing = true;
    let outputs = engine.handle_slash_command("/model claude-sonnet-4");
    let (source, _) = collect_stream(outputs)
        .await
        .expect("operation should succeed");
    assert_eq!(source, MessageSource::System);
}

#[test]
fn model_picker_item_fields_accessible() {
    let item = ModelPickerItem {
        command: "/model".to_string(),
        model_id: "claude-sonnet-4-20250514".to_string(),
        provider: "anthropic".to_string(),
        label: "claude-sonnet-4-20250514   Anthropic  200K  $3/$15".to_string(),
        context_limit: Some(200_000),
        pricing: Some("$3/$15 per 1M".to_string()),
        authenticated: true,
        is_current: false,
        variants: vec![],
        variant: None,
    };
    assert_eq!(item.command, "/model");
    assert_eq!(item.model_id, "claude-sonnet-4-20250514");
    assert_eq!(item.provider, "anthropic");
    assert_eq!(item.context_limit, Some(200_000));
    assert_eq!(item.pricing.as_deref(), Some("$3/$15 per 1M"));
    assert!(item.authenticated);
}

#[test]
fn model_picker_item_unauthenticated_flag() {
    let item = ModelPickerItem {
        command: "/model".to_string(),
        model_id: "gpt-4o".to_string(),
        provider: "openai".to_string(),
        label: "gpt-4o   OpenAI  128K".to_string(),
        context_limit: Some(128_000),
        pricing: None,
        authenticated: false,
        is_current: false,
        variants: vec![],
        variant: None,
    };
    assert!(!item.authenticated);
    assert!(item.pricing.is_none());
}

// --- RUNTIME-002: is_processing clears on terminal error paths ---

#[test]
fn error_after_tool_call_clears_processing() {
    let mut engine = new_engine();
    // Simulate: TurnStart → ToolCall → Error (provider failure after tool use)
    engine.handle_agent_event(&AgentEvent::TurnStart);

    // Emit a ToolCall (phase becomes RunningTool, processing stays true).
    engine.handle_agent_event(&AgentEvent::ToolCall {
        call: make_tool_call("bash", ToolProvenance::Native),
        provenance: ToolProvenance::Native,
        summary_fields: vec![],
    });
    assert!(engine.is_processing(), "still processing after ToolCall");

    // Provider error after tool call — is_processing must clear.
    let outputs = engine.handle_agent_event(&AgentEvent::Error {
        message: "provider connection reset after tool call".to_string(),
    });
    assert!(
        !engine.is_processing(),
        "is_processing should be false after Error"
    );
    assert_eq!(engine.current_phase, Some(TurnPhase::Failed));
    // Verify a Status output is emitted with is_processing=false.
    let status = find_status(&outputs).expect("error must emit status");
    assert!(!status.is_processing);
}

#[test]
fn error_after_tool_result_clears_processing() {
    let mut engine = new_engine();
    // Simulate: TurnStart → ToolCall → ToolResult → Error (provider failure after results)
    engine.handle_agent_event(&AgentEvent::TurnStart);

    engine.handle_agent_event(&AgentEvent::ToolCall {
        call: make_tool_call("bash", ToolProvenance::Native),
        provenance: ToolProvenance::Native,
        summary_fields: vec![],
    });
    engine.handle_agent_event(&AgentEvent::ToolResult {
        todo_presentation: None,
        result: make_tool_result("ok", false),
    });
    assert!(engine.is_processing(), "still processing after ToolResult");

    // Provider error after tool result — is_processing must clear.
    let outputs = engine.handle_agent_event(&AgentEvent::Error {
        message: "provider internal error after tool results".to_string(),
    });
    assert!(
        !engine.is_processing(),
        "is_processing should be false after Error"
    );
    assert_eq!(engine.current_phase, Some(TurnPhase::Failed));
    let status = find_status(&outputs).expect("error must emit status");
    assert!(!status.is_processing);
}

#[test]
fn error_without_prior_turn_clears_processing() {
    let mut engine = new_engine();
    // Error event may arrive without any prior TurnStart (edge case).
    engine.is_processing = true;

    let outputs = engine.handle_agent_event(&AgentEvent::Error {
        message: "unexpected error before turn start".to_string(),
    });
    assert!(
        !engine.is_processing(),
        "is_processing should clear even without prior turn"
    );
    assert_eq!(engine.current_phase, Some(TurnPhase::Failed));
    let status = find_status(&outputs).expect("error must emit status");
    assert!(!status.is_processing);
}

#[test]
fn error_sets_visible_terminal_phase() {
    let mut engine = new_engine();
    engine.handle_agent_event(&AgentEvent::TurnStart);
    engine.handle_agent_event(&AgentEvent::ToolResult {
        todo_presentation: None,
        result: make_tool_result("done", false),
    });

    // Generic provider error → Failed
    let outputs = engine.handle_agent_event(&AgentEvent::Error {
        message: "provider error".to_string(),
    });
    assert_eq!(engine.current_phase, Some(TurnPhase::Failed));

    // Timeout error → TimedOut
    engine.is_processing = true; // reset for test
    let outputs = engine.handle_agent_event(&AgentEvent::Error {
        message: "request timed out after 10s".to_string(),
    });
    assert_eq!(engine.current_phase, Some(TurnPhase::TimedOut));
}

#[test]
fn error_message_becomes_tip_and_error_stream() {
    let mut engine = new_engine();
    let outputs = engine.handle_agent_event(&AgentEvent::Error {
        message: "connection reset by peer".to_string(),
    });
    // Must include a Tip with the error message
    let has_tip = outputs.iter().any(|o| {
        matches!(o, UiOutput::Tip { text, kind: TipKind::Error } if text == "connection reset by peer")
    });
    assert!(has_tip, "error must emit a Tip with the error message");
    // Must include an ordered error content block.
    let has_error_stream = outputs.iter().any(|o| {
        matches!(
            o,
            UiOutput::Content(ContentOutput::Block {
                source: MessageSource::Error,
                ..
            })
        )
    });
    assert!(has_error_stream, "error must emit an Error stream");
}

#[test]
fn extension_snapshot_empty() {
    let engine = new_engine();
    let snap = engine.extension_snapshot();
    assert!(snap.mcp_servers.is_empty());
    assert!(snap.hooks.declarations.is_empty());
    assert!(!snap.hooks.executable_carriers_enabled);
    assert!(snap.provenance.is_empty());
    assert!(snap.collisions.is_empty());
}

#[test]
fn extension_snapshot_with_mcp_servers() {
    let engine = new_engine().with_mcp_servers(vec![
        McpServerDiagnostic {
            name: "filesystem".to_string(),
            connected: true,
            tool_count: 3,
            error: None,
        },
        McpServerDiagnostic {
            name: "remote".to_string(),
            connected: false,
            tool_count: 0,
            error: Some("timeout".to_string()),
        },
    ]);
    let snap = engine.extension_snapshot();
    assert_eq!(snap.mcp_servers.len(), 2);
    assert!(
        snap.mcp_servers
            .iter()
            .any(|s| s.name == "filesystem" && s.connected)
    );
    assert!(
        snap.mcp_servers
            .iter()
            .any(|s| s.name == "remote" && !s.connected)
    );
}

#[test]
fn extension_snapshot_with_hooks() {
    let mut engine = new_engine();
    engine.set_hook_declarations(vec![
        ("pre-turn".to_string(), "TurnStart".to_string(), true),
        ("post-tool".to_string(), "AfterToolCall".to_string(), false),
    ]);
    let snap = engine.extension_snapshot();
    assert_eq!(snap.hooks.declarations.len(), 2);
    assert!(
        snap.hooks
            .declarations
            .iter()
            .any(|d| d.name == "pre-turn" && d.enabled)
    );
    assert!(
        snap.hooks
            .declarations
            .iter()
            .any(|d| d.name == "post-tool" && !d.enabled)
    );
    assert!(!snap.hooks.event_catalog.is_empty());
}

#[test]
fn extension_snapshot_detects_mcp_name_collision() {
    let engine = new_engine().with_mcp_servers(vec![
        McpServerDiagnostic {
            name: "dup".to_string(),
            connected: true,
            tool_count: 1,
            error: None,
        },
        McpServerDiagnostic {
            name: "dup".to_string(),
            connected: false,
            tool_count: 0,
            error: Some("conflict".to_string()),
        },
    ]);
    let snap = engine.extension_snapshot();
    assert!(
        snap.collisions.iter().any(|c| c == "mcp:dup"),
        "collisions: {:?}",
        snap.collisions
    );
}

#[test]
fn extension_snapshot_detects_hook_name_collision() {
    let mut engine = new_engine();
    engine.set_hook_declarations(vec![
        ("my-hook".to_string(), "TurnStart".to_string(), true),
        ("my-hook".to_string(), "AfterToolCall".to_string(), true),
    ]);
    let snap = engine.extension_snapshot();
    assert!(
        snap.collisions.iter().any(|c| c == "hook:my-hook"),
        "collisions: {:?}",
        snap.collisions
    );
}

#[test]
fn extension_snapshot_serializes_to_valid_json() {
    let mut engine = new_engine();
    engine.set_hook_declarations(vec![("h".to_string(), "TurnStart".to_string(), true)]);
    let engine = engine.with_mcp_servers(vec![McpServerDiagnostic {
        name: "s".to_string(),
        connected: true,
        tool_count: 2,
        error: None,
    }]);
    let snap = engine.extension_snapshot();
    let json = serde_json::to_string(&snap).expect("serialize");
    let value: serde_json::Value = serde_json::from_str(&json).expect("parse");
    assert!(value["mcp_servers"].is_array());
    assert!(value["hooks"].is_object());
    assert!(value["provenance"].is_array());
    assert!(value["collisions"].is_array());
}

#[test]
fn extension_snapshot_no_secrets() {
    let engine = new_engine().with_mcp_servers(vec![McpServerDiagnostic {
        name: "server".to_string(),
        connected: true,
        tool_count: 1,
        error: None,
    }]);
    let snap = engine.extension_snapshot();
    let json = serde_json::to_string(&snap).expect("serialize");
    assert!(!json.to_lowercase().contains("api_key"));
    assert!(!json.to_lowercase().contains("secret"));
    assert!(!json.to_lowercase().contains("token"));
    assert!(!json.to_lowercase().contains("password"));
}

#[tokio::test]
async fn slash_mcp_shows_unavailable_server_error() {
    let mut engine = new_engine().with_mcp_servers(vec![McpServerDiagnostic {
        name: "broken-server".to_string(),
        connected: false,
        tool_count: 0,
        error: Some("connection refused".to_string()),
    }]);
    let outputs = engine.handle_slash_command("/mcp");
    let (_, text) = collect_stream(outputs)
        .await
        .expect("operation should succeed");
    assert!(text.contains("broken-server"), "server name must appear");
    assert!(
        text.contains("unavailable"),
        "unavailable status must appear"
    );
    assert!(
        text.contains("connection_failed"),
        "bounded error category must appear instead of raw text: {text}"
    );
}

#[tokio::test]
async fn slash_hooks_shows_disabled_hook() {
    let mut engine = new_engine();
    engine.set_hook_declarations(vec![(
        "my-hook".to_string(),
        "TurnStart".to_string(),
        false,
    )]);
    let outputs = engine.handle_slash_command("/hooks");
    let (_, text) = collect_stream(outputs)
        .await
        .expect("operation should succeed");
    assert!(text.contains("my-hook"), "hook name must appear");
    assert!(text.contains("disabled"), "disabled status must appear");
}

#[tokio::test]
async fn slash_plugins_shows_summary_counts() {
    let mut engine = new_engine();
    engine.set_hook_declarations(vec![("h".to_string(), "TurnStart".to_string(), true)]);
    let mut engine = engine.with_mcp_servers(vec![
        McpServerDiagnostic {
            name: "s1".to_string(),
            connected: true,
            tool_count: 2,
            error: None,
        },
        McpServerDiagnostic {
            name: "s2".to_string(),
            connected: false,
            tool_count: 0,
            error: Some("timeout".to_string()),
        },
    ]);
    let outputs = engine.handle_slash_command("/plugins");
    let (_, text) = collect_stream(outputs)
        .await
        .expect("operation should succeed");
    assert!(text.contains("MCP servers: 2"), "total count: {text}");
    assert!(text.contains("1 connected"), "connected count: {text}");
    assert!(text.contains("Hook declarations: 1"), "hook count: {text}");
}

#[tokio::test]
async fn slash_mcp_shows_collision_warning() {
    let mut engine = new_engine().with_mcp_servers(vec![
        McpServerDiagnostic {
            name: "dup".to_string(),
            connected: true,
            tool_count: 1,
            error: None,
        },
        McpServerDiagnostic {
            name: "dup".to_string(),
            connected: false,
            tool_count: 0,
            error: Some("conflict".to_string()),
        },
    ]);
    let outputs = engine.handle_slash_command("/mcp");
    let (_, text) = collect_stream(outputs)
        .await
        .expect("operation should succeed");
    assert!(
        text.contains("collision"),
        "collision must be visible: {text}"
    );
    assert!(
        text.contains("mcp:dup"),
        "collision identifier must appear: {text}"
    );
}

#[test]
fn extension_snapshot_no_crash_on_empty_state() {
    let engine = new_engine();
    let snap = engine.extension_snapshot();
    assert!(snap.mcp_servers.is_empty());
    assert!(snap.collisions.is_empty());
    assert!(
        snap.hooks.event_catalog.len() > 0,
        "event catalog should always be populated"
    );
}

#[test]
fn extension_snapshot_categorizes_api_key_error() {
    let engine = new_engine().with_mcp_servers(vec![McpServerDiagnostic {
        name: "leaky".to_string(),
        connected: false,
        tool_count: 0,
        error: Some(
            "failed to connect to https://api.example.com/v1?api_key=sk-secret-key".to_string(),
        ),
    }]);
    let snap = engine.extension_snapshot();
    let error = snap.mcp_servers[0]
        .error
        .as_ref()
        .expect("operation should succeed");
    assert!(
        !error.contains("sk-secret-key") && !error.contains("api_key"),
        "no raw substring of error text may appear: {error}"
    );
}

#[test]
fn extension_snapshot_categorizes_bearer_token_error() {
    let engine = new_engine().with_mcp_servers(vec![McpServerDiagnostic {
        name: "auth".to_string(),
        connected: false,
        tool_count: 0,
        error: Some("Authorization: Bearer abc123token failed".to_string()),
    }]);
    let snap = engine.extension_snapshot();
    let error = snap.mcp_servers[0]
        .error
        .as_ref()
        .expect("operation should succeed");
    assert!(
        !error.contains("abc123token") && !error.contains("Bearer"),
        "no raw substring of error text may appear: {error}"
    );
}

#[test]
fn extension_snapshot_categorizes_url_query_secret() {
    let engine = new_engine().with_mcp_servers(vec![McpServerDiagnostic {
        name: "url".to_string(),
        connected: false,
        tool_count: 0,
        error: Some("request to https://mcp.example.com/sse?token=hidden&ok=1 failed".to_string()),
    }]);
    let snap = engine.extension_snapshot();
    let error = snap.mcp_servers[0]
        .error
        .as_ref()
        .expect("operation should succeed");
    assert!(
        !error.contains("hidden")
            && !error.contains("token=")
            && !error.contains("mcp.example.com"),
        "no raw substring of error text may appear: {error}"
    );
}

#[test]
fn extension_snapshot_categorizes_multiple_secrets_in_one_error() {
    let raw = "MCP failed: token=first token=second api_key=third secret=fourth";
    let engine = new_engine().with_mcp_servers(vec![McpServerDiagnostic {
        name: "multi".to_string(),
        connected: false,
        tool_count: 0,
        error: Some(raw.to_string()),
    }]);
    let snap = engine.extension_snapshot();
    let error = snap.mcp_servers[0]
        .error
        .as_ref()
        .expect("operation should succeed");
    assert!(
        !error.contains("first")
            && !error.contains("second")
            && !error.contains("third")
            && !error.contains("fourth"),
        "no secret value may appear: {error}"
    );
    assert!(
        !error.contains("token=") && !error.contains("api_key=") && !error.contains("secret="),
        "no pattern name may appear: {error}"
    );
}

#[test]
fn extension_snapshot_error_is_bounded_category() {
    let cases = [
        ("MCP server 'x' timed out after 30s", "timeout"),
        (
            "invalid MCP config: missing transport",
            "invalid_configuration",
        ),
        ("failed to spawn MCP server 'x': not found", "spawn_failed"),
        ("MCP server 'x' disconnected", "disconnected"),
        ("connection refused by host", "connection_failed"),
        ("MCP RPC error from 'x': boom", "protocol_error"),
        ("initialization failed at step 1", "initialization_failed"),
        ("MCP HTTP error: status 500", "network_error"),
        ("something completely unknown", "unavailable"),
    ];
    for (raw, expected) in cases {
        let engine = new_engine().with_mcp_servers(vec![McpServerDiagnostic {
            name: "t".to_string(),
            connected: false,
            tool_count: 0,
            error: Some(raw.to_string()),
        }]);
        let snap = engine.extension_snapshot();
        let error = snap.mcp_servers[0]
            .error
            .as_ref()
            .expect("operation should succeed");
        assert_eq!(
            error, expected,
            "raw {raw:?} should categorize as {expected:?}, got {error:?}"
        );
    }
}

#[test]
fn build_extension_snapshot_matches_engine_snapshot() {
    let mut engine = new_engine();
    engine.set_hook_declarations(vec![("h".to_string(), "TurnStart".to_string(), true)]);
    let engine = engine.with_mcp_servers(vec![McpServerDiagnostic {
        name: "s".to_string(),
        connected: true,
        tool_count: 1,
        error: None,
    }]);

    let from_engine = engine.extension_snapshot();
    let from_builder = crate::build_extension_snapshot(
        &[McpServerDiagnostic {
            name: "s".to_string(),
            connected: true,
            tool_count: 1,
            error: None,
        }],
        &[("h".to_string(), "TurnStart".to_string(), true)],
        &[],
    );

    assert_eq!(from_engine.mcp_servers, from_builder.mcp_servers);
    assert_eq!(
        from_engine.hooks.declarations,
        from_builder.hooks.declarations
    );
    assert_eq!(from_engine.collisions, from_builder.collisions);
}

#[test]
fn steering_queue_snapshot_empty() {
    let engine = new_engine();
    let snap = engine.steering_queue_snapshot();
    assert_eq!(snap.total_count, 0);
    assert_eq!(snap.omitted_count, 0);
    assert!(snap.entries.is_empty());
}

#[test]
fn steering_queue_snapshot_fifo_order_and_bounds() {
    let mut engine = new_engine();
    engine.enqueue_steering("msg1".into());
    engine.enqueue_steering("msg2".into());
    engine.enqueue_steering("msg3".into());

    let snap = engine.steering_queue_snapshot();
    assert_eq!(snap.total_count, 3);
    assert_eq!(snap.omitted_count, 0);
    assert_eq!(snap.entries.len(), 3);
    assert_eq!(snap.entries[0].text, "msg1");
    assert_eq!(snap.entries[1].text, "msg2");
    assert_eq!(snap.entries[2].text, "msg3");
    assert!(!snap.entries[0].truncated);
}

#[test]
fn steering_queue_snapshot_caps_at_8_entries() {
    let mut engine = new_engine();
    for i in 0..12 {
        engine.enqueue_steering(format!("msg{i}"));
    }
    let snap = engine.steering_queue_snapshot();
    assert_eq!(snap.total_count, 12);
    assert_eq!(snap.omitted_count, 4);
    assert_eq!(snap.entries.len(), 8);
    assert_eq!(snap.entries[0].text, "msg0");
    assert_eq!(snap.entries[7].text, "msg7");
}

#[test]
fn steering_queue_snapshot_truncates_over_4kib() {
    let mut engine = new_engine();
    let big = "x".repeat(5000);
    engine.enqueue_steering(big);

    let snap = engine.steering_queue_snapshot();
    assert_eq!(snap.entries.len(), 1);
    assert!(snap.entries[0].truncated);
    assert!(snap.entries[0].text.ends_with('…'));
    assert!(
        snap.entries[0].text.len() <= 4096,
        "truncated entry must be <= 4096 bytes, got {}",
        snap.entries[0].text.len()
    );
}

#[test]
fn steering_queue_snapshot_reflects_legacy_single_drain() {
    let mut engine = new_engine();
    engine.enqueue_steering("first".into());
    engine.enqueue_steering("second".into());

    let drained = engine.drain_steering_queue();
    assert_eq!(drained, Some("first".to_string()));

    let snap = engine.steering_queue_snapshot();
    assert_eq!(snap.total_count, 1);
    assert_eq!(snap.entries.len(), 1);
    assert_eq!(snap.entries[0].text, "second");
}

#[test]
fn prepared_submission_is_transactional_and_preserves_item_boundaries() {
    let mut engine = new_engine();
    engine.enqueue_steering("first".into());
    engine.enqueue_steering("second".into());

    let submission = engine
        .prepare_steering_submission()
        .expect("prepared batch");
    assert_eq!(submission.items.len(), 2);
    assert_eq!(submission.items[0].text, "first");
    assert_eq!(submission.items[1].text, "second");
    assert_eq!(engine.steering_queue_snapshot().total_count, 2);

    assert!(engine.rollback_prepared_steering(&submission.id));
    assert_eq!(engine.steering_queue_snapshot().total_count, 2);

    let retry = engine.prepare_steering_submission().expect("retry batch");
    assert!(engine.commit_prepared_steering(&retry.id));
    assert_eq!(engine.steering_queue_snapshot().total_count, 0);
}

#[test]
fn prepared_submission_stops_before_incompatible_preview_and_binds_attachments() {
    let mut engine = new_engine();
    let attachment = talos_core::message::ContentPart::Image {
        path: "bound.png".into(),
        mime: "image/png".into(),
        byte_count: 42,
        content_digest: Default::default(),
    };
    engine.enqueue_structured_steering(
        "image turn".into(),
        talos_core::session::SubmissionKind::UserTurn,
        vec![attachment.clone()],
    );
    engine.enqueue_structured_steering(
        "preview".into(),
        talos_core::session::SubmissionKind::PreviewRequest,
        Vec::new(),
    );

    let first = engine.prepare_steering_submission().expect("user batch");
    assert_eq!(first.items.len(), 1);
    assert_eq!(first.items[0].attachments, vec![attachment]);
    assert!(engine.commit_prepared_steering(&first.id));

    let second = engine.prepare_steering_submission().expect("preview batch");
    assert_eq!(second.items.len(), 1);
    assert_eq!(
        second.items[0].kind,
        talos_core::session::SubmissionKind::PreviewRequest
    );
}

#[test]
fn inline_images_project_the_queued_item_even_after_the_composer_changes() {
    use talos_core::message::ContentPart;
    use talos_core::submission::{MAX_SUBMISSION_ITEM_BYTES, SubmissionKind};
    let mut engine = new_engine();
    push_test_attachment(&mut engine, "hidden.png", 7);
    let image = engine.pending_image_attachments.remove(0);
    let tail = |text: &str| ContentPart::Text {
        text: text.to_owned(),
    };
    let (accepted, _) = engine.enqueue_structured_steering(
        "a".repeat(MAX_SUBMISSION_ITEM_BYTES),
        SubmissionKind::UserTurn,
        vec![image.clone(), tail("文")],
    );
    assert!(!accepted && !engine.has_steering());
    let (accepted, _) = engine.enqueue_structured_steering(
        "看".into(),
        SubmissionKind::UserTurn,
        vec![image.clone(), tail("和"), image, tail("[Image #1]")],
    );
    assert!(accepted);
    let expected = "看[Image #1]和[Image #2][Image #1]";
    assert_eq!(engine.steering_queue_snapshot().entries[0].text, expected);
    let queued = engine.prepare_steering_submission().expect("prepared");
    assert!(queued.validate().is_ok());
    push_test_attachment(&mut engine, "later.png", 12);
    assert!(engine.commit_prepared_steering(&queued.id));
    let UiOutput::UserImages { text, markers } = engine.start_submission_item(&queued.items[0])
    else {
        panic!("expected submitted images")
    };
    assert_eq!(text, expected);
    assert_eq!(markers, [3..13, 16..26]);
    assert_eq!(engine.pending_image_attachments.len(), 1);
    assert_eq!(
        engine.messages.last().expect("message").content,
        format!("{expected}\n")
    );
}

#[test]
fn transactional_queue_fixed_seed_stress_has_no_loss_or_reordering() {
    let mut engine = new_engine();
    let mut expected = Vec::<String>::new();
    let mut seed = 0x5eed_u64;
    for index in 0..1_000_u32 {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        if seed % 3 != 0 && expected.len() < 64 {
            let text = format!("item_{index}");
            let (accepted, _) = engine.enqueue_structured_steering(
                text.clone(),
                talos_core::session::SubmissionKind::UserTurn,
                Vec::new(),
            );
            assert!(accepted);
            expected.push(text);
        } else if let Some(submission) = engine.prepare_steering_submission() {
            let count = submission.items.len();
            if seed & 1 == 0 {
                assert!(engine.commit_prepared_steering(&submission.id));
                expected.drain(..count);
            } else {
                assert!(engine.rollback_prepared_steering(&submission.id));
            }
        }
        assert_eq!(
            engine
                .steering_queue
                .iter()
                .map(|item| item.text.as_str())
                .collect::<Vec<_>>(),
            expected.iter().map(String::as_str).collect::<Vec<_>>()
        );
    }
}

#[test]
fn enqueue_steering_emits_snapshot_in_outputs() {
    let mut engine = new_engine();
    let outputs = engine.enqueue_steering("hello".into());
    let has_snapshot = outputs
        .iter()
        .any(|o| matches!(o, UiOutput::SteeringQueueSnapshot(s) if s.total_count == 1));
    assert!(
        has_snapshot,
        "enqueue outputs must include SteeringQueueSnapshot"
    );
}

#[test]
fn cancel_turn_emits_snapshot_preserving_queue() {
    let mut engine = new_engine();
    engine.enqueue_steering("queued".into());
    let outputs = engine.cancel_turn();
    let has_snapshot = outputs
        .iter()
        .any(|o| matches!(o, UiOutput::SteeringQueueSnapshot(s) if s.total_count == 1));
    assert!(
        has_snapshot,
        "cancel_turn must emit snapshot showing preserved queue"
    );
}

#[test]
fn handle_turn_completed_cancelled_emits_snapshot() {
    let mut engine = new_engine();
    engine.enqueue_steering("queued".into());
    let outputs =
        engine.handle_turn_completed(&talos_core::session::TurnCompletionStatus::Cancelled);
    let has_snapshot = outputs
        .iter()
        .any(|o| matches!(o, UiOutput::SteeringQueueSnapshot(s) if s.total_count == 1));
    assert!(
        has_snapshot,
        "handle_turn_completed(Cancelled) must emit snapshot"
    );
}

#[test]
fn handle_turn_completed_error_emits_snapshot() {
    let mut engine = new_engine();
    engine.enqueue_steering("queued".into());
    let outputs = engine.handle_turn_completed(&talos_core::session::TurnCompletionStatus::Error {
        message: "test error".into(),
    });
    let has_snapshot = outputs
        .iter()
        .any(|o| matches!(o, UiOutput::SteeringQueueSnapshot(s) if s.total_count == 1));
    assert!(
        has_snapshot,
        "handle_turn_completed(Error) must emit snapshot"
    );
}

#[test]
fn handle_turn_completed_success_emits_snapshot() {
    let mut engine = new_engine();
    engine.enqueue_steering("queued".into());
    let outputs =
        engine.handle_turn_completed(&talos_core::session::TurnCompletionStatus::Success {
            final_text: "done".to_string(),
            new_messages: Vec::new(),
        });
    let has_snapshot = outputs
        .iter()
        .any(|o| matches!(o, UiOutput::SteeringQueueSnapshot(s) if s.total_count == 1));
    assert!(
        has_snapshot,
        "handle_turn_completed(Success) must emit snapshot"
    );
}

fn push_test_attachment(engine: &mut ConversationEngine, name: &str, bytes: u64) {
    engine
        .pending_image_attachments
        .push(talos_core::message::ContentPart::Image {
            path: std::path::PathBuf::from(format!("/tmp/{name}")),
            mime: "image/png".to_string(),
            byte_count: bytes,
            content_digest: talos_core::message::ContentDigest::default(),
        });
}

#[test]
fn attachments_command_lists_pending_attachments() {
    let mut engine = new_engine();
    let outputs = engine.handle_slash_command("/attachments");
    let text = outputs
        .iter()
        .find_map(|o| match o {
            UiOutput::Content(ContentOutput::Block { text, .. }) => Some(text),
            _ => None,
        })
        .expect("must produce a content block");
    assert!(text.contains("No pending image attachments"));

    push_test_attachment(&mut engine, "a.png", 100);
    push_test_attachment(&mut engine, "b.png", 200);
    let outputs = engine.handle_slash_command("/attachments");
    let text = outputs
        .iter()
        .find_map(|o| match o {
            UiOutput::Content(ContentOutput::Block { text, .. }) => Some(text),
            _ => None,
        })
        .expect("must produce a content block");
    assert!(text.contains("Pending image attachments (2)"));
    assert!(text.contains("a.png"));
    assert!(text.contains("b.png"));
    assert!(text.contains("[1]"));
    assert!(text.contains("[2]"));
    assert!(text.contains("/detach"));
}

#[test]
fn detach_by_index_removes_attachment_and_emits_status() {
    let mut engine = new_engine();
    push_test_attachment(&mut engine, "a.png", 100);
    push_test_attachment(&mut engine, "b.png", 200);

    let outputs = engine.handle_slash_command("/detach 1");
    let text = outputs
        .iter()
        .find_map(|o| match o {
            UiOutput::Content(ContentOutput::Block { text, .. }) => Some(text),
            _ => None,
        })
        .expect("must produce a content block");
    assert!(text.contains("Removed attachment at index 1"));
    assert_eq!(engine.pending_image_attachments.len(), 1);

    // Status update must be emitted so the TUI status line reflects the
    // new count immediately.
    let has_status = outputs
        .iter()
        .any(|o| matches!(o, UiOutput::Status(s) if s.attachment_count == 1));
    assert!(has_status, "must emit Status with updated attachment_count");
}

#[test]
fn detach_all_clears_pending_and_emits_status() {
    let mut engine = new_engine();
    push_test_attachment(&mut engine, "a.png", 100);
    push_test_attachment(&mut engine, "b.png", 200);
    push_test_attachment(&mut engine, "c.png", 300);

    let outputs = engine.handle_slash_command("/detach all");
    let text = outputs
        .iter()
        .find_map(|o| match o {
            UiOutput::Content(ContentOutput::Block { text, .. }) => Some(text),
            _ => None,
        })
        .expect("must produce a content block");
    assert!(text.contains("Removed 3 pending attachment(s)"));
    assert!(engine.pending_image_attachments.is_empty());

    let has_status = outputs
        .iter()
        .any(|o| matches!(o, UiOutput::Status(s) if s.attachment_count == 0));
    assert!(has_status, "must emit Status with attachment_count = 0");
}

#[test]
fn detach_out_of_range_returns_error_without_mutating() {
    let mut engine = new_engine();
    push_test_attachment(&mut engine, "a.png", 100);

    let outputs = engine.handle_slash_command("/detach 5");
    let text = outputs
        .iter()
        .find_map(|o| match o {
            UiOutput::Content(ContentOutput::Block { text, .. }) => Some(text),
            _ => None,
        })
        .expect("must produce a content block");
    assert!(text.contains("Index 5 out of range"));
    assert_eq!(engine.pending_image_attachments.len(), 1, "must not mutate");
}

#[test]
fn detach_invalid_arg_returns_error() {
    let mut engine = new_engine();
    push_test_attachment(&mut engine, "a.png", 100);

    let outputs = engine.handle_slash_command("/detach notanumber");
    let text = outputs
        .iter()
        .find_map(|o| match o {
            UiOutput::Content(ContentOutput::Block { text, .. }) => Some(text),
            _ => None,
        })
        .expect("must produce a content block");
    assert!(text.contains("not a valid index"));
    assert_eq!(engine.pending_image_attachments.len(), 1, "must not mutate");
}

#[test]
fn detach_no_arg_prints_usage() {
    let mut engine = new_engine();
    let outputs = engine.handle_slash_command("/detach");
    let text = outputs
        .iter()
        .find_map(|o| match o {
            UiOutput::Content(ContentOutput::Block { text, .. }) => Some(text),
            _ => None,
        })
        .expect("must produce a content block");
    assert!(text.contains("Usage: /detach"));
}

#[test]
fn status_snapshot_reflects_attachment_count() {
    let mut engine = new_engine();
    assert_eq!(engine.status_snapshot().attachment_count, 0);

    push_test_attachment(&mut engine, "a.png", 100);
    push_test_attachment(&mut engine, "b.png", 200);
    assert_eq!(engine.status_snapshot().attachment_count, 2);

    engine.pending_image_attachments.clear();
    assert_eq!(engine.status_snapshot().attachment_count, 0);

    #[test]
    fn terminal_explicit_completion_regression_is_quiet() {
        let mut engine = new_engine();
        engine.handle_agent_event(&AgentEvent::TurnStart);
        engine.handle_agent_event(&AgentEvent::TextDelta {
            delta: "complete".into(),
        });
        let outputs = engine.handle_agent_event(&AgentEvent::TurnEnd {
            stop_reason: StopReason::EndTurn,
            usage: Usage::default(),
        });

        assert!(
            outputs
                .iter()
                .all(|output| !matches!(output, UiOutput::Tip { .. }))
        );
        assert!(engine.messages.iter().any(|message| {
            message.role == MessageRole::Assistant && message.content == "complete"
        }));
    }

    #[test]
    fn terminal_provider_failure_is_not_reported_as_tool_failure() {
        let mut engine = new_engine();
        engine.handle_agent_event(&AgentEvent::TurnStart);
        engine.handle_agent_event(&AgentEvent::TextDelta {
            delta: "trailing fragment".into(),
        });
        let outputs =
            engine.handle_turn_completed(&talos_core::session::TurnCompletionStatus::Error {
                message: "provider stream closed without explicit terminal signal".into(),
            });

        let error_text = outputs.iter().find_map(|output| match output {
            UiOutput::Content(ContentOutput::Block {
                source: MessageSource::Error,
                text,
            }) => Some(text.as_str()),
            _ => None,
        });
        let error_text = error_text.expect("terminal provider failure must be visible");
        assert!(error_text.contains("provider stream closed"));
        assert!(!error_text.to_ascii_lowercase().contains("tool failed"));
        assert!(!engine.is_processing);
        assert!(engine.messages.iter().all(|message| {
            message.role != MessageRole::Assistant || message.content != "trailing fragment"
        }));
    }
}

#[test]
fn compact_command_is_builtin_typed_and_does_not_create_chat_history() {
    let mut engine = ConversationEngine::new("test".into(), "test".into());
    let command = crate::command_registry()
        .find("/compact")
        .expect("registered");
    assert_eq!(command.origin, crate::CommandOrigin::Builtin);
    assert!(matches!(
        engine.handle_slash_command("/compact").as_slice(),
        [UiOutput::CompactRequest]
    ));
    assert!(
        !engine
            .handle_slash_command("/compact extra")
            .iter()
            .any(|output| matches!(output, UiOutput::CompactRequest))
    );
}

#[test]
fn accepted_steering_preview_preserves_fifo_bounds_without_execution_custody() {
    let mut engine = new_engine();
    engine.enqueue_steering("界".repeat(2000));
    let accepted = engine.prepare_steering_submission().expect("prepared");
    assert!(engine.commit_prepared_steering_with_preview(&accepted.id));
    assert!(!engine.has_steering());
    assert!(engine.prepare_steering_submission().is_none());
    assert!(engine.drain_steering_queue().is_none());
    for i in 0..10 {
        engine.enqueue_steering(format!("later-{i}"));
    }
    let snapshot = engine.steering_queue_snapshot();
    assert_eq!(snapshot.total_count, 11);
    assert_eq!(snapshot.omitted_count, 3);
    assert_eq!(snapshot.entries.len(), 8);
    assert!(snapshot.entries[0].truncated);
    assert!(snapshot.entries[0].text.len() <= 4096);
    assert_eq!(snapshot.entries[1].text, "later-0");
    engine.clear_accepted_steering_preview("stale-id");
    assert_eq!(engine.steering_queue_snapshot().total_count, 11);
    engine.clear_accepted_steering_preview(&accepted.id);
    assert_eq!(engine.steering_queue_snapshot().total_count, 10);
    assert_eq!(engine.drain_steering_queue().as_deref(), Some("later-0"));
}
