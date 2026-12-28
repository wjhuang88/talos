use super::*;
use std::sync::atomic::{AtomicUsize, Ordering};

const WINDOWS_MEMORY: &str = "memory_limit_mib: 4096 (Windows Job per-process committed virtual memory; setup required before resume; not RSS or an aggregate process-tree quota)";

struct FailingTool(Arc<AtomicUsize>, &'static str);

#[async_trait]
impl AgentTool for FailingTool {
    fn name(&self) -> &str {
        self.1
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
        if self.1 == "exec" {
            let status = match attempt {
                0 => "exit_code: 1",
                1..=3 => "exit_code: 2",
                _ => "[timeout]",
            };
            return ToolExecutionResult::error(format!(
                "memory child evidence: Windows Job configured before resume\n{WINDOWS_MEMORY}\n\
                 command: sample\nargs: 0\ncwd: C:\\work\nenv: PATH (values redacted)\n\
                 duration_ms: {attempt}\n{status}\n\nstdout (10 bytes):\n[timeout]\n\
                 \n\nstderr (12 bytes):\nexit_code: 1"
            ));
        }
        match input["value"].as_str() {
            Some("denied") => ToolExecutionResult::error("Permission denied: approval denied"),
            Some("structured-denial") => {
                ToolExecutionResult::error(r#"{"code":"PermissionDenied"}"#)
            }
            Some("unsupported-note") => {
                ToolExecutionResult::error("unsafe content or missing original user evidence")
            }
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
    tools.register(Arc::new(FailingTool(counter.clone(), "attempt")));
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
async fn denial_never_suggests_an_alternate_route_even_before_the_failure_threshold() {
    let counter = Arc::new(AtomicUsize::new(0));
    let mut script = Vec::new();
    for (id, value) in [
        "denied",
        "denied",
        "denied",
        "denied",
        "structured-denial",
        "unsupported-note",
        "unsupported-note",
        "unsupported-note",
        "unsupported-note",
        "transient-error",
    ]
    .into_iter()
    .enumerate()
    {
        script.push(batch(&[(id, value)]));
    }
    script.push(finish());
    let (model, requests) = CapturingMockModel::new(script);
    let agent = Agent::new(Arc::new(model), registry(&counter));
    agent.run("work".into()).await.expect("turn");
    let requests = requests.lock().await;
    let all = results(requests.last().expect("last request"));
    assert_eq!(all.len(), 10);
    for result in &all[..9] {
        assert!(result.is_error);
        assert!(
            !result.content.contains("try a different approach"),
            "{}",
            result.content
        );
        assert!(!result.content.contains("another permitted tool"));
    }
    assert_eq!(all[0].content, "Permission denied: approval denied");
    assert!(all[2].content.contains("Respect the denial"));
    assert!(all[3].content.contains("suppressed"));
    assert!(all[7].content.contains("Respect the denial"));
    assert!(all[8].content.contains("suppressed"));
    assert!(all[9].content.contains("try a different approach"));
    assert_eq!(counter.load(Ordering::SeqCst), 8);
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
            result: ToolExecutionResult::error(if name == "powershell" {
                format!("{WINDOWS_MEMORY}\n{CAUSE}")
            } else {
                CAUSE.to_owned()
            }),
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

#[tokio::test]
async fn exec_status_ignores_duration_and_markers_in_output() {
    let counter = Arc::new(AtomicUsize::new(0));
    let mut tools = ToolRegistry::new();
    tools.register(Arc::new(FailingTool(counter.clone(), "exec")));
    let mut script: Vec<_> = (0..8).map(|id| {
        let mut events = batch(&[(id, "unused")]);
        if let AgentEvent::ToolCall { call, .. } = &mut events[1] {
            call.name = "exec".into();
            call.input = serde_json::json!({"command": "sample", "timeout_secs": if id < 4 { 3 } else { 1 }});
        }
        events
    }).collect();
    script.push(finish());
    let (model, requests) = CapturingMockModel::new(script);
    let agent = Agent::new(Arc::new(model), tools);
    assert_eq!(agent.run("work".into()).await.expect("turn"), "done");
    let requests = requests.lock().await;
    let all = results(requests.last().expect("last request"));
    assert!(!all[2].content.contains("consecutive failures"));
    assert!(
        all[3]
            .content
            .contains("3 consecutive failures (exit code 2)")
    );
    assert!(
        all[6]
            .content
            .contains("3 consecutive failures (tool timed out)")
    );
    assert!(all[7].content.contains("suppressed"));
    assert_eq!(counter.load(Ordering::SeqCst), 7);
}

#[tokio::test]
async fn checkpoints_authenticate_final_feedback_only_for_real_attempts() {
    for streaming in [false, true] {
        let mut script: Vec<_> = (0..4).map(|id| batch(&[(id, "bad")])).collect();
        script.push(finish());
        let (model, requests) = CapturingMockModel::new(script);
        let agent = Agent::new(Arc::new(model), registry(&Arc::new(AtomicUsize::new(0))));
        if streaming {
            let (tx, _rx) = mpsc::unbounded_channel();
            agent
                .run_streaming("work".into(), vec![], tx)
                .await
                .expect("turn");
        } else {
            agent.run("work".into()).await.expect("turn");
        }
        let mut history = requests.lock().await[4].clone();
        let tokens = crate::transient_text::PrivateTokens::default();
        let projected = agent
            .checkpoint_projection(&history, &tokens)
            .await
            .expect("project");
        let verified = results(&projected);
        assert!(verified[2].content.contains("3 consecutive failures"));
        assert_eq!(verified[2].content, results(&history)[2].content);
        assert!(verified[3].content.contains("unverifiable provenance"));
        for message in &mut history {
            if let Message::Tool { result } = message
                && result.tool_use_id == "try_2"
            {
                result.content.push('!');
            }
        }
        let changed = agent
            .checkpoint_projection(&history, &tokens)
            .await
            .expect("project");
        assert!(
            results(&changed)[2]
                .content
                .contains("unverifiable provenance")
        );
    }
}
