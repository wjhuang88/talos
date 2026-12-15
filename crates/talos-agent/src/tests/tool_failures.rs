use super::*;
use std::sync::atomic::{AtomicUsize, Ordering};

struct FailingTool(Arc<AtomicUsize>);

#[async_trait]
impl AgentTool for FailingTool {
    fn name(&self) -> &str {
        "attempt"
    }
    fn description(&self) -> &str {
        "Record a real attempt"
    }
    fn parameters(&self) -> Value {
        serde_json::json!({})
    }
    fn is_read_only(&self) -> bool {
        true
    }

    async fn execute(&self, input: Value) -> ToolExecutionResult {
        let attempt = self.0.fetch_add(1, Ordering::SeqCst);
        match input["value"].as_str() {
            Some("fixed") => ToolExecutionResult::success("corrected"),
            Some("transient") if attempt >= 2 => ToolExecutionResult::success("recovered"),
            Some("transient") => ToolExecutionResult::error(r#"{"code":"Timeout"}"#),
            _ => ToolExecutionResult::error(format!(
                r#"{{"code":"InvalidInput","detail":"failure {attempt}"}}"#
            )),
        }
    }
}

fn registry(counter: &Arc<AtomicUsize>) -> ToolRegistry {
    let mut tools = ToolRegistry::new();
    tools.register(Arc::new(FailingTool(counter.clone())));
    tools.register(Arc::new(TimedMockTool {
        tool_name: "alternative".into(),
        read_only: false,
        delay_ms: 0,
        result: ToolExecutionResult::success("alternative worked"),
        execution_log: Arc::new(Mutex::new(Vec::new())),
    }));
    tools
}

fn batch(requests: &[(usize, &str)]) -> Vec<AgentEvent> {
    let mut events = vec![AgentEvent::TurnStart];
    for (id, value) in requests {
        events.push(AgentEvent::ToolCall {
            call: ToolCall {
                id: format!("try_{id}"),
                name: if *value == "other" {
                    "alternative"
                } else {
                    "attempt"
                }
                .into(),
                input: serde_json::json!({"value":value}),
            },
            provenance: Default::default(),
            summary_fields: vec![],
        });
    }
    events.push(AgentEvent::TurnEnd {
        stop_reason: StopReason::ToolUse,
        usage: Default::default(),
    });
    events
}

fn finish() -> Vec<AgentEvent> {
    vec![
        AgentEvent::TextDelta {
            delta: "done".into(),
        },
        AgentEvent::TurnEnd {
            stop_reason: StopReason::EndTurn,
            usage: Default::default(),
        },
    ]
}

fn results(messages: &[Message]) -> Vec<&MessageToolResult> {
    messages
        .iter()
        .filter_map(|m| match m {
            Message::Tool { result } => Some(result),
            _ => None,
        })
        .collect()
}

#[tokio::test]
async fn third_failure_guides_the_next_request_and_duplicates_never_stop_recovery() {
    for streaming in [false, true] {
        let counter = Arc::new(AtomicUsize::new(0));
        const REPEATS: usize = 55;
        let mut script: Vec<_> = (0..REPEATS)
            .map(|id| batch(&[(id, "private-input")]))
            .collect();
        script.extend([
            batch(&[(REPEATS, "fixed")]),
            batch(&[(REPEATS + 1, "private-input")]),
            finish(),
        ]);
        let (model, requests) = CapturingMockModel::new(script);
        let agent = Agent::new(Arc::new(model), registry(&counter));
        let answer = if streaming {
            let (tx, _rx) = mpsc::unbounded_channel();
            let (answer, history) = agent
                .run_streaming("work".into(), vec![], tx)
                .await
                .expect("turn");
            assert_eq!(results(&history).len(), REPEATS + 2);
            answer
        } else {
            agent.run("work".into()).await.expect("turn")
        };
        assert_eq!(answer, "done");
        assert_eq!(counter.load(Ordering::SeqCst), 5);
        let requests = requests.lock().await;
        let third = results(&requests[3])[2];
        assert!(third.is_error && third.content.contains("3 consecutive failures"));
        assert!(third.content.contains("invalid input"));
        assert!(third.content.contains("change"));
        let all = results(requests.last().expect("last request"));
        assert_eq!(all.len(), REPEATS + 2);
        for (i, result) in all.iter().enumerate() {
            assert_eq!(result.tool_use_id, format!("try_{i}"));
            assert!(!result.content.contains("private-input"));
            assert_eq!(
                result.content.contains("3 consecutive failures"),
                (2..REPEATS).contains(&i)
            );
            assert_eq!(
                result.content.contains("suppressed"),
                (3..REPEATS).contains(&i)
            );
        }
        assert_eq!(all[REPEATS].content, "corrected");
        assert!(all[REPEATS + 1].is_error);
    }
}

#[tokio::test]
async fn mixed_batch_keeps_ids_and_an_independent_success_resets_the_streak() {
    for streaming in [false, true] {
        let counter = Arc::new(AtomicUsize::new(0));
        let (model, requests) = CapturingMockModel::new(vec![
            batch(&[(0, "bad")]),
            batch(&[(1, "bad"), (2, "bad")]),
            batch(&[(3, "bad"), (4, "bad"), (5, "other")]),
            batch(&[(6, "bad")]),
            finish(),
        ]);
        let agent = Agent::new(Arc::new(model), registry(&counter))
            .with_tool_failure_threshold(std::num::NonZeroU32::new(2).expect("threshold"));
        if streaming {
            let (tx, _rx) = mpsc::unbounded_channel();
            let (answer, _) = agent
                .run_streaming("work".into(), vec![], tx)
                .await
                .expect("turn");
            assert_eq!(answer, "done");
        } else {
            assert_eq!(agent.run("work".into()).await.expect("turn"), "done");
        }
        assert_eq!(counter.load(Ordering::SeqCst), 3);
        let requests = requests.lock().await;
        let all = results(requests.last().expect("last request"));
        assert_eq!(all.len(), 7);
        for (i, result) in all.iter().enumerate() {
            assert_eq!(result.tool_use_id, format!("try_{i}"));
            assert_eq!(result.content.contains("suppressed"), (2..5).contains(&i));
        }
        assert!(all[1].content.contains("2 consecutive failures"));
        assert!(all[2].content.contains("2 consecutive failures"));
        assert!(all[3].content.contains("2 consecutive failures"));
        assert_eq!(all[5].content, "alternative worked");
        assert!(!all[6].content.contains("consecutive failures"));
    }
}

#[tokio::test]
async fn bounded_timeout_retries_can_succeed_and_new_turns_start_fresh() {
    let counter = Arc::new(AtomicUsize::new(0));
    let (model, requests) = CapturingMockModel::new(vec![
        batch(&[(0, "transient")]),
        batch(&[(1, "transient")]),
        batch(&[(2, "transient")]),
        batch(&[(3, "bad")]),
        batch(&[(4, "bad")]),
        batch(&[(5, "bad")]),
        finish(),
        batch(&[(6, "bad")]),
        finish(),
    ]);
    let agent = Agent::new(Arc::new(model), registry(&counter));
    for _ in 0..2 {
        assert_eq!(agent.run("work".into()).await.expect("turn"), "done");
    }
    assert_eq!(counter.load(Ordering::SeqCst), 7);
    let requests = requests.lock().await;
    assert_eq!(results(&requests[3])[2].content, "recovered");
    let last = results(requests.last().expect("request"));
    assert_eq!(last.len(), 1);
    assert!(!last[0].content.contains("consecutive failures"));
    assert!(!last[0].content.contains("suppressed"));
}

#[tokio::test]
async fn windows_environment_failures_across_commands_allow_changed_arguments() {
    const CAUSE: &str =
        "process start: NotStarted; Windows environment contains an invalid name or NUL";
    let invocations = Arc::new(Mutex::new(Vec::new()));
    let mut tools = ToolRegistry::new();
    for name in ["exec", "powershell"] {
        tools.register(Arc::new(TimedMockTool {
            tool_name: name.into(),
            read_only: false,
            delay_ms: 0,
            result: ToolExecutionResult::error(CAUSE),
            execution_log: invocations.clone(),
        }));
    }
    let calls = [
        ("exec", "one"),
        ("powershell", "two"),
        ("exec", "three"),
        ("exec", "three"),
        ("exec", "changed"),
    ];
    let mut script: Vec<_> = calls
        .into_iter()
        .enumerate()
        .map(|(id, (name, value))| {
            let mut events = batch(&[(id, value)]);
            if let AgentEvent::ToolCall { call, .. } = &mut events[1] {
                call.name = name.into();
                call.input = serde_json::json!({"command":value});
            }
            events
        })
        .collect();
    script.push(finish());
    let (model, requests) = CapturingMockModel::new(script);
    let agent = Agent::new(Arc::new(model), tools);
    assert_eq!(agent.run("work".into()).await.expect("turn"), "done");
    let requests = requests.lock().await;
    let all = results(requests.last().expect("last request"));
    assert_eq!(all.len(), 5);
    assert!(all[2].content.contains("3 consecutive failures"));
    assert!(
        all[2]
            .content
            .contains("invalid Windows process environment")
    );
    assert!(all[3].content.contains("suppressed"));
    assert!(all[4].content.contains("4 consecutive failures"));
    assert_eq!(
        invocations
            .lock()
            .await
            .iter()
            .filter(|line| line.starts_with("start:"))
            .count(),
        4
    );
}

#[tokio::test]
async fn changed_input_starts_a_new_streak_even_before_success() {
    let counter = Arc::new(AtomicUsize::new(0));
    let (model, requests) = CapturingMockModel::new(vec![
        batch(&[(0, "bad")]),
        batch(&[(1, "different")]),
        batch(&[(2, "different")]),
        finish(),
    ]);
    let agent = Agent::new(Arc::new(model), registry(&counter))
        .with_tool_failure_threshold(std::num::NonZeroU32::new(2).expect("threshold"));
    assert_eq!(agent.run("work".into()).await.expect("turn"), "done");
    let requests = requests.lock().await;
    let all = results(requests.last().expect("request"));
    assert!(!all[1].content.contains("consecutive failures"));
    assert!(all[2].content.contains("2 consecutive failures"));
    assert_eq!(counter.load(Ordering::SeqCst), 3);
}
