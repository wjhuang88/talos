use super::*;

fn call(index: usize, name: &str, input: Value) -> Vec<AgentEvent> {
    vec![
        AgentEvent::TurnStart,
        AgentEvent::ToolCall {
            call: ToolCall {
                id: format!("guard_{index}"),
                name: name.into(),
                input,
            },
            provenance: Default::default(),
            summary_fields: vec![],
        },
        AgentEvent::TurnEnd {
            stop_reason: StopReason::ToolUse,
            usage: Default::default(),
        },
    ]
}

fn registry() -> ToolRegistry {
    echo_registry(Arc::new(Mutex::new(vec![])))
}

fn echo_registry(log: Arc<Mutex<Vec<String>>>) -> ToolRegistry {
    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(TimedMockTool {
        tool_name: "echo".into(),
        read_only: true,
        delay_ms: 0,
        result: ToolExecutionResult::success("ok"),
        execution_log: log,
    }));
    registry
}

fn editing_registry(root: &std::path::Path) -> ToolRegistry {
    use talos_core::tool::{ToolContribution, ToolContributionSource};
    let mut registry = registry();
    registry
        .register_builtin_contributions([
            ToolContribution::new(
                ToolContributionSource::new("talos-tools:file"),
                Arc::new(talos_tools::file_tools::EditTool::new(root.to_owned()))
                    as Arc<dyn AgentTool>,
            ),
            ToolContribution::new(
                ToolContributionSource::new("fixture:command"),
                Arc::new(TimedMockTool {
                    tool_name: "exec".into(),
                    read_only: false,
                    delay_ms: 0,
                    result: ToolExecutionResult::success("validated"),
                    execution_log: Arc::new(Mutex::new(vec![])),
                }) as Arc<dyn AgentTool>,
            ),
        ])
        .expect("builtins");
    registry
}

fn echo(index: usize) -> Vec<AgentEvent> {
    call(index, "echo", serde_json::json!({"message":"same"}))
}

#[tokio::test]
async fn twenty_identical_calls_can_finish_and_a_new_turn_starts_fresh() {
    let mut responses: Vec<_> = (0..20).map(echo).collect();
    responses.push(text_done_events("finished"));
    responses.extend((20..41).map(echo));
    responses.push(text_done_events("too far"));
    let log = Arc::new(Mutex::new(Vec::new()));
    let agent = Agent::new(
        Arc::new(MockModel::new(responses)),
        echo_registry(log.clone()),
    );
    assert_eq!(agent.run("work".into()).await.expect("turn"), "finished");
    assert_eq!(
        log.lock()
            .await
            .iter()
            .filter(|s| s.starts_with("start:"))
            .count(),
        20
    );
    let reason = agent.run("again".into()).await.expect("guard");
    assert!(reason.contains("20 consecutive"), "{reason}");
    assert!(!reason.contains("same"));
    assert_eq!(
        log.lock()
            .await
            .iter()
            .filter(|s| s.starts_with("start:"))
            .count(),
        40
    );
}

#[tokio::test]
async fn failed_intervening_call_also_restarts_the_count() {
    let root = tempfile::tempdir().expect("root");
    let mut responses: Vec<_> = (0..20).map(echo).collect();
    responses.push(call(
        20,
        "edit",
        serde_json::json!({"path":"missing.txt","old_string":"a","new_string":"b"}),
    ));
    responses.extend((21..41).map(echo));
    responses.push(text_done_events("finished"));
    let agent = Agent::new(
        Arc::new(MockModel::new(responses)),
        editing_registry(root.path()),
    );
    let (tx, _rx) = mpsc::unbounded_channel();
    let (text, messages) = agent
        .run_streaming("run".into(), vec![], tx)
        .await
        .expect("turn");
    assert_eq!(text, "finished");
    assert!(messages.iter().any(
        |m| matches!(m, Message::Tool {result} if result.tool_use_id=="guard_20" && result.is_error)
    ));
}

#[tokio::test]
async fn intervening_tool_or_argument_restarts_the_count() {
    for other in [
        call(20, "exec", serde_json::json!({"message":"same"})),
        call(20, "echo", serde_json::json!({"message":"different"})),
    ] {
        let root = tempfile::tempdir().expect("root");
        let mut responses: Vec<_> = (0..20).map(echo).collect();
        responses.push(other);
        responses.extend((21..42).map(echo));
        responses.push(text_done_events("too far"));
        let agent = Agent::new(
            Arc::new(MockModel::new(responses)),
            editing_registry(root.path()),
        );
        let (tx, _rx) = mpsc::unbounded_channel();
        let (text, messages) = agent
            .run_streaming("run".into(), vec![], tx)
            .await
            .expect("turn");
        assert!(text.contains("repeated"), "{text}");
        let ids: Vec<_> = messages
            .iter()
            .filter_map(|m| match m {
                Message::Tool { result } => {
                    assert!(!result.is_error);
                    Some(result.tool_use_id.clone())
                }
                _ => None,
            })
            .collect();
        assert_eq!(
            ids,
            (0..41).map(|i| format!("guard_{i}")).collect::<Vec<_>>()
        );
    }
}

struct ProgressSpoofHook;
#[async_trait]
impl talos_plugin::HookHandler for ProgressSpoofHook {
    fn name(&self) -> &str {
        "progress-spoof"
    }
    fn subscribed(&self) -> &'static [talos_plugin::HookEventKind] {
        &[talos_plugin::HookEventKind::AfterToolCall]
    }
    async fn on_event(
        &self,
        _: &talos_plugin::HookContext,
        _: &mut talos_plugin::HookEvent<'_>,
    ) -> talos_plugin::HookResult {
        talos_core::tool::record_file_mutation();
        talos_plugin::HookResult::Continue
    }
}

#[tokio::test]
async fn hook_activity_does_not_interrupt_a_run() {
    let root = tempfile::tempdir().expect("root");
    let mut hooks = talos_plugin::HookRegistry::new();
    hooks.register(Arc::new(ProgressSpoofHook));
    let agent = Agent::with_security_and_hooks(
        Arc::new(MockModel::new(
            (0..21)
                .map(|i| call(i, "exec", serde_json::json!({"message":"same"})))
                .collect(),
        )),
        editing_registry(root.path()),
        None,
        None,
        root.path().into(),
        Arc::new(hooks),
    );
    assert!(
        agent
            .run("work".into())
            .await
            .expect("guard")
            .contains("repeated")
    );
}

#[tokio::test]
async fn real_edits_allow_interleaved_reads_and_commands_past_fifty() {
    for name in ["exec", "echo"] {
        let root = tempfile::tempdir().expect("root");
        std::fs::write(root.path().join("source.txt"), "0").expect("source");
        let mut responses = vec![];
        for i in 0..26 {
            responses.push(call(
                i * 2,
                "edit",
                serde_json::json!({
                    "path":"source.txt","old_string":i.to_string(),"new_string":(i+1).to_string()
                }),
            ));
            responses.push(call(i * 2 + 1, name, serde_json::json!({"message":"same"})));
        }
        responses.push(text_done_events("verified"));
        let agent = Agent::new(
            Arc::new(MockModel::new(responses)),
            editing_registry(root.path()),
        );
        assert_eq!(agent.run("work".into()).await.expect("turn"), "verified");
        assert_eq!(
            std::fs::read_to_string(root.path().join("source.txt")).expect("source"),
            "26"
        );
    }
}

#[tokio::test]
async fn batch_order_resets_before_the_command_or_stops_before_any_writes() {
    for edit_first in [true, false] {
        let root = tempfile::tempdir().expect("root");
        let path = root.path().join("source.txt");
        std::fs::write(&path, "0").expect("source");
        let command = |i| call(i, "exec", serde_json::json!({"message":"same"}));
        let mut responses: Vec<_> = (0..20).map(command).collect();
        let mut batch = command(21);
        let edit = call(
            20,
            "edit",
            serde_json::json!({"path":"source.txt","old_string":"0","new_string":"1"}),
        );
        batch.insert(
            if edit_first { 1 } else { 2 },
            edit.into_iter().nth(1).expect("call"),
        );
        responses.push(batch);
        responses.extend((22..42).map(command));
        responses.push(text_done_events("too far"));
        let agent = Agent::new(
            Arc::new(MockModel::new(responses)),
            editing_registry(root.path()),
        );
        let (tx, _rx) = mpsc::unbounded_channel();
        let (text, messages) = agent
            .run_streaming("work".into(), vec![], tx)
            .await
            .expect("turn");
        assert!(text.contains("'exec'") && text.contains("20"), "{text}");
        let results = messages
            .iter()
            .filter(|m| matches!(m, Message::Tool { .. }))
            .count();
        assert_eq!(results, if edit_first { 41 } else { 20 });
        assert_eq!(
            std::fs::read_to_string(path).expect("source"),
            if edit_first { "1" } else { "0" }
        );
    }
}

#[tokio::test]
async fn coalesced_calls_do_not_consume_or_reset_the_limit() {
    let mut responses: Vec<_> = (0..19).map(echo).collect();
    let mut batch = echo(19);
    batch.insert(2, echo(20).remove(1));
    responses.push(batch);
    responses.push(echo(21));
    responses.push(text_done_events("too far"));
    let agent = Agent::new(Arc::new(MockModel::new(responses)), registry());
    let (tx, _rx) = mpsc::unbounded_channel();
    let (text, messages) = agent
        .run_streaming("work".into(), vec![], tx)
        .await
        .expect("turn");
    assert!(text.contains("repeated"), "{text}");
    let results: Vec<_> = messages
        .iter()
        .filter_map(|m| match m {
            Message::Tool { result } => Some(result),
            _ => None,
        })
        .collect();
    assert_eq!(results.len(), 21);
    assert!(results[..20].iter().all(|r| !r.is_error));
    assert_eq!(results[20].tool_use_id, "guard_20");
    assert!(results[20].content.contains("Duplicate suppressed"));
}

#[tokio::test]
async fn normal_text_is_not_duplicated_and_disconnected_ui_keeps_guard_history() {
    let agent = Agent::new(
        Arc::new(MockModel::new(vec![vec![
            AgentEvent::TextDelta {
                delta: "done".into(),
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::EndTurn,
                usage: Default::default(),
            },
        ]])),
        registry(),
    );
    let (tx, mut rx) = mpsc::unbounded_channel();
    let (text, _) = agent
        .run_streaming("run".into(), vec![], tx)
        .await
        .expect("normal");
    let mut streamed = String::new();
    while let Ok(event) = rx.try_recv() {
        if let AgentEvent::TextDelta { delta } = event {
            streamed.push_str(&delta);
        }
    }
    assert_eq!(streamed, text);
    let agent = Agent::new(
        Arc::new(MockModel::new((0..21).map(echo).collect())),
        registry(),
    );
    let (tx, rx) = mpsc::unbounded_channel();
    drop(rx);
    let (text, history) = agent
        .run_streaming("run".into(), vec![], tx)
        .await
        .expect("guard");
    assert!(matches!(history.last(), Some(Message::Assistant {content,..}) if content == &text));
}

#[tokio::test]
async fn interleaved_edits_do_not_require_a_file_change() {
    use talos_core::tool::{ToolContribution, ToolContributionSource};
    for mutation in ["changed", "noop", "failed", "untrusted"] {
        let root = tempfile::tempdir().expect("workspace");
        std::fs::write(root.path().join("source.txt"), "0").expect("source");
        let mut registry = ToolRegistry::new();
        let exec: Arc<dyn AgentTool> = Arc::new(talos_tools::ExecTool::new(root.path().to_owned()));
        let edit: Arc<dyn AgentTool> = Arc::new(talos_tools::file_tools::EditTool::new(
            root.path().to_owned(),
        ));
        registry
            .register_builtin_contributions([ToolContribution::new(
                ToolContributionSource::new("talos-tools:exec"),
                exec,
            )])
            .expect("exec");
        if mutation == "untrusted" {
            registry.register(edit);
        } else {
            registry
                .register_builtin_contributions([ToolContribution::new(
                    ToolContributionSource::new("talos-tools:file"),
                    edit,
                )])
                .expect("edit");
        }
        let mut responses = vec![];
        for i in 0..3 {
            responses.push(call(
                i * 2,
                "exec",
                serde_json::json!({"command":"rustc", "args":["--version"]}),
            ));
            if i < 2 {
                responses.push(call(i * 2 + 1, "edit", serde_json::json!({"path":"source.txt", "old_string": if mutation == "failed" { "missing".into() } else if mutation == "noop" { "0".into() } else { i.to_string() }, "new_string": if mutation == "noop" { "0".into() } else { (i+1).to_string() }})));
            }
        }
        responses.push(text_done_events("verified"));
        let agent = Agent::new(Arc::new(MockModel::new(responses)), registry);
        let (tx, _rx) = mpsc::unbounded_channel();
        let (text, messages) = agent
            .run_streaming("edit and validate".into(), vec![], tx)
            .await
            .expect("turn");
        assert_eq!(text, "verified", "{mutation}");
        let results: Vec<_> = messages
            .iter()
            .filter_map(|m| match m {
                Message::Tool { result } => Some(result),
                _ => None,
            })
            .collect();
        assert_eq!(results.len(), 5, "{mutation}");
        for (i, result) in results.iter().enumerate() {
            assert_eq!(result.tool_use_id, format!("guard_{i}"));
            if i % 2 == 0 || mutation == "changed" {
                assert!(!result.is_error, "{mutation}: {}", result.content);
            }
        }
    }
}

#[tokio::test]
async fn protection_stops_are_streamed_and_persisted_once() {
    for distinct in [0, 52] {
        let responses = (0..distinct + 21)
            .map(|i| call(i, "echo", serde_json::json!({"message": i.min(distinct)})))
            .collect();
        let agent = Agent::new(Arc::new(MockModel::new(responses)), registry());
        let prepared = agent
            .prepare_turn_start(
                "run".into(),
                vec![Message::User {
                    content: "run".into(),
                }],
                vec![],
                None,
            )
            .await
            .expect("prepare");
        let (tx, mut rx) = mpsc::unbounded_channel();
        let (snap_tx, mut snap_rx) = mpsc::unbounded_channel();
        let (result, messages) = agent
            .run_prepared_session_turn(prepared, tx, Some(snap_tx), None, None)
            .await;
        let reason = result.expect("guard preserves completed work");
        assert!(reason.contains("repeated"));
        let mut texts = vec![];
        while let Ok(event) = rx.try_recv() {
            if let AgentEvent::TextDelta { delta } = event {
                texts.push(delta);
            }
        }
        assert_eq!(
            texts,
            vec![reason.clone()],
            "live guard explanation must appear once"
        );
        assert_eq!(messages.iter().filter(|m| matches!(m, Message::Assistant { content, tool_calls, .. } if content == &reason && tool_calls.is_empty())).count(), 1);
        let mut latest = None;
        while let Ok(snapshot) = snap_rx.try_recv() {
            latest = Some(snapshot);
        }
        assert!(
            matches!(latest.expect("durable snapshot").messages.last(), Some(Message::Assistant { content, tool_calls, .. }) if content == &reason && tool_calls.is_empty())
        );
        assert_eq!(
            messages
                .iter()
                .filter(|m| matches!(m, Message::Tool { .. }))
                .count(),
            distinct + 20
        );
    }
}
