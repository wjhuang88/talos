//! Offline #1550 reproductions through the public SDK, including the approval path.
use super::*;
use serde_json::json;
use talos_core::message::{StopReason, ToolCall};
use talos_core::session::{AutomaticCompactState, TurnEventPayload};

const LIMIT: u32 = 36_500;

struct Readback(AtomicUsize);

#[async_trait]
impl AgentTool for Readback {
    fn name(&self) -> &str {
        "synthetic_read"
    }
    fn description(&self) -> &str {
        "Synthetic read"
    }
    fn parameters(&self) -> Value {
        json!({"type":"object","properties":{"seq":{"type":"integer"},"bytes":{"type":"integer"}},"required":["seq","bytes"]})
    }
    async fn execute(&self, input: Value) -> ToolResult {
        let n = self.0.fetch_add(1, Ordering::SeqCst);
        assert_eq!(n, input["seq"].as_u64().expect("sequence") as usize);
        ToolResult::success("a".repeat(input["bytes"].as_u64().expect("length") as usize))
    }
    fn is_read_only(&self) -> bool {
        true
    }
}

#[derive(Clone, Copy)]
enum Scenario {
    ShortFirst,
    LongFirst,
    WriteThenRead,
}

impl Scenario {
    fn calls(self) -> usize {
        match self {
            Self::WriteThenRead => 201,
            _ => 85,
        }
    }
    fn step(self, i: usize) -> ToolCall {
        let id = format!("step-{i}");
        if matches!(self, Self::WriteThenRead) && i == 0 {
            return ToolCall {
                name: "record_write".into(),
                id,
                input: json!({"message":"once"}),
            };
        }
        let (seq, bytes) = match self {
            Self::WriteThenRead => (i - 1, 1000),
            _ if i == 84 => (i, 16_000),
            Self::ShortFirst if i < 64 => (i, 2),
            Self::LongFirst if i >= 20 => (i, 2),
            _ => (i, 4000),
        };
        ToolCall {
            name: "synthetic_read".into(),
            id,
            input: json!({"seq":seq,"bytes":bytes}),
        }
    }
}

struct Steps {
    scenario: Scenario,
    ordinary: AtomicUsize,
    summaries: AtomicUsize,
}

impl Steps {
    fn summarize(&self, prompt: &str) -> String {
        self.summaries.fetch_add(1, Ordering::SeqCst);
        let (prior, sources) = prompt
            .split_once("Prior checkpoint: ")
            .expect("checkpoint")
            .1
            .split_once("\nSources: ")
            .expect("sources");
        assert!(!sources.contains("one task"));
        assert!(!sources.contains("\"seq\""));
        let sources: Vec<Value> = serde_json::from_str(sources).expect("source records");
        let item = json!({"text":"CHECKPOINT_ONLY","sources":[sources[0]["source"]]});
        let mut checkpoint = if prior.is_empty() {
            json!({"schema_version":1,"summary":item,"goal":item,"next_step":item,
                "constraints":[],"completed":[],"in_progress":[],"pending":[],"decisions":[],
                "facts":[],"assumptions":[],"resources":[],"open_loops":[]})
        } else {
            serde_json::from_str(prior).expect("incremental checkpoint")
        };
        for entry in sources {
            if entry.to_string().contains("recorded: once") {
                checkpoint["completed"] =
                    json!([{"text":"WRITE_DONE","sources":[entry["source"]]}]);
            }
        }
        checkpoint.to_string()
    }

    fn check_dispatch(&self, messages: &[Message], i: usize) {
        assert!(
            messages
                .iter()
                .any(|m| matches!(m,Message::User{content} if content=="one task"))
        );
        let mut pending = std::collections::HashSet::new();
        let mut latest = None;
        let mut checkpoint = None;
        for message in messages {
            match message {
                Message::Assistant { tool_calls, .. } => {
                    assert!(pending.is_empty());
                    pending.extend(tool_calls.iter().map(|call| &call.id));
                }
                Message::Tool { result } => {
                    assert!(pending.remove(&result.tool_use_id));
                    latest = Some(&result.tool_use_id);
                }
                Message::Context { content } if content.contains("CHECKPOINT_ONLY") => {
                    assert!(checkpoint.replace(content).is_none());
                }
                _ => {}
            }
        }
        assert!(pending.is_empty());
        if i > self.scenario.calls() {
            assert!(
                matches!(messages.iter().rev().find(|m| matches!(m,Message::Tool {..})),
                Some(Message::Tool {result}) if result.is_error && result.tool_use_id == "step-0" && result.content.contains("refusing replay"))
            );
        } else if i > 0 {
            assert_eq!(latest, Some(&format!("step-{}", i - 1)));
        }
        if self.summaries.load(Ordering::SeqCst) > 0 {
            let summary = checkpoint.expect("reuse the installed checkpoint");
            if matches!(self.scenario, Scenario::WriteThenRead) {
                assert!(summary.contains("WRITE_DONE"));
            }
        }
    }
}

#[async_trait]
impl LanguageModel for Steps {
    async fn stream(
        &self,
        messages: &[Message],
    ) -> ProviderResult<tokio::sync::mpsc::Receiver<AgentEvent>> {
        let (tx, rx) = tokio::sync::mpsc::channel(3);
        let (event, stop_reason) = if let [Message::User { content }] = messages
            && content.starts_with("Produce only a JSON checkpoint")
        {
            (
                AgentEvent::TextDelta {
                    delta: self.summarize(content),
                },
                StopReason::EndTurn,
            )
        } else {
            let i = self.ordinary.fetch_add(1, Ordering::SeqCst);
            self.check_dispatch(messages, i);
            if i == self.scenario.calls() && matches!(self.scenario, Scenario::WriteThenRead) {
                // Simulate a provider resend after the write has left the live request.
                (
                    AgentEvent::ToolCall {
                        call: self.scenario.step(0),
                        provenance: ToolProvenance::Native,
                        summary_fields: vec![],
                    },
                    StopReason::ToolUse,
                )
            } else if i >= self.scenario.calls() {
                (
                    AgentEvent::TextDelta {
                        delta: "done".into(),
                    },
                    StopReason::EndTurn,
                )
            } else {
                if i == 84 && self.scenario.calls() == 85 {
                    tx.send(AgentEvent::TextDelta {
                        delta: "b".repeat(8000),
                    })
                    .await
                    .expect("text");
                }
                (
                    AgentEvent::ToolCall {
                        call: self.scenario.step(i),
                        provenance: talos_core::tool::ToolProvenance::Native,
                        summary_fields: vec![],
                    },
                    StopReason::ToolUse,
                )
            }
        };
        tx.send(event).await.expect("payload");
        tx.send(AgentEvent::TurnEnd {
            stop_reason,
            usage: Default::default(),
        })
        .await
        .expect("end");
        Ok(rx)
    }
}

async fn run_turn(scenario: Scenario) {
    let root = tempfile::tempdir().expect("isolated workspace");
    let model = Arc::new(Steps {
        scenario,
        ordinary: AtomicUsize::new(0),
        summaries: AtomicUsize::new(0),
    });
    let reads = Arc::new(Readback(AtomicUsize::new(0)));
    let writes = Arc::new(AtomicUsize::new(0));
    let approvals = Arc::new(StdMutex::new(Vec::new()));
    let mut builder = RuntimeBuilder::new()
        .workspace_root(root.path())
        .provider(model.clone())
        .model_context_limit(LIMIT)
        .tool(reads.clone());
    let write = matches!(scenario, Scenario::WriteThenRead);
    if write {
        builder = builder
            .tool(Arc::new(RecordingWriteTool {
                executions: writes.clone(),
            }))
            .approval_handler(Arc::new(RecordingApprovalHandler::new(
                ApprovalChoice::ApproveOnce,
                approvals.clone(),
            )));
    }
    let mut rt = builder.build().expect("runtime");
    rt.submit("one task").await.expect("submit");
    let mut attempts = 0;
    let mut applied = 0;
    let mut crossed_limit = false;
    let status = tokio::time::timeout(Duration::from_secs(120), async {
        loop {
            match rt.next_event().await.expect("event") {
                SessionEvent::AutomaticCompactStatus { state, .. } => match state {
                    AutomaticCompactState::Started { before } => {
                        assert!(before >= LIMIT * 95 / 100);
                        crossed_limit |= before > LIMIT;
                        attempts += 1;
                    }
                    AutomaticCompactState::Applied { before, after } => {
                        assert!(after < before && after <= LIMIT);
                        applied += 1;
                    }
                    _ => panic!("unexpected checkpoint state {state:?}"),
                },
                SessionEvent::TurnEvent {
                    payload:
                        TurnEventPayload::Progress {
                            event: AgentEvent::ContextBudget { budget },
                        },
                    ..
                } => {
                    assert!(budget.estimated_tokens <= LIMIT);
                    assert_eq!(budget.omitted_tool_exchanges, 0);
                }
                SessionEvent::TurnEvent {
                    payload: TurnEventPayload::Completed { status },
                    ..
                } => break status,
                _ => {}
            }
        }
    })
    .await
    .expect("turn deadline");
    let TurnCompletionStatus::Success {
        final_text,
        new_messages,
    } = status
    else {
        panic!("turn failed: {status:?}")
    };
    assert_eq!(final_text, "done");
    assert_eq!(
        model.ordinary.load(Ordering::SeqCst),
        scenario.calls() + 1 + usize::from(write)
    );
    assert_eq!(
        reads.0.load(Ordering::SeqCst),
        scenario.calls() - usize::from(write)
    );
    assert_eq!(writes.load(Ordering::SeqCst), usize::from(write));
    assert_eq!(
        approvals.lock().expect("approvals").len(),
        usize::from(write)
    );
    assert_eq!(
        new_messages
            .iter()
            .filter(|m| matches!(m, Message::Tool {result} if !result.is_error))
            .count(),
        scenario.calls()
    );
    assert!(
        !serde_json::to_string(&new_messages)
            .expect("raw history")
            .contains("CHECKPOINT_ONLY")
    );
    if !write {
        assert!(crossed_limit, "the final batch must jump over capacity");
    }
    assert_eq!(attempts, applied);
    assert!(applied >= if write { 2 } else { 1 });
    rt.shutdown().await.expect("shutdown");
}

#[tokio::test]
async fn both_result_orders_finish_through_a_checkpoint() {
    run_turn(Scenario::ShortFirst).await;
    run_turn(Scenario::LongFirst).await;
}

#[tokio::test]
async fn repeated_checkpoints_keep_one_write_and_one_approval() {
    run_turn(Scenario::WriteThenRead).await;
}
