//! Full turns with real counted commands and a differently named host wrapper.
use super::*;
use crate::Agent;
use serde_json::json;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use talos_core::message::{AgentEvent, Message, StopReason, Usage};
use talos_core::provider::{LanguageModel, ProviderResult, ToolDefinition};
use talos_permission::{PermissionDecision, PermissionEngine, PermissionRule};
use tokio::sync::mpsc;

pub(super) struct Wrapper(pub(super) Arc<dyn AgentTool>);

#[async_trait]
impl AgentTool for Wrapper {
    fn name(&self) -> &str {
        if self.0.name() == "exec" {
            "host_exec"
        } else {
            "host_shell"
        }
    }
    fn description(&self) -> &str {
        "Execute a diagnostic"
    }
    fn parameters(&self) -> Value {
        self.0.parameters()
    }
    fn permission_profile(&self, input: &Value) -> Vec<ToolPermissionFacet> {
        self.0.permission_profile(input)
    }
    fn execution_working_directory(&self) -> Option<std::path::PathBuf> {
        self.0.execution_working_directory()
    }
    fn invocation_execution_directories(&self, input: &Value) -> Option<Vec<std::path::PathBuf>> {
        self.0.invocation_execution_directories(input)
    }
    fn invocation_review_configuration(&self) -> Option<Value> {
        self.0.invocation_review_configuration()
    }
    async fn execute(&self, input: Value) -> ToolResult {
        let mut result = self.0.execute(input).await;
        result.content.insert_str(0, "HOST_RAW");
        result
    }
    fn project_result(&self, result: &ToolResult) -> ToolResultProjection {
        ToolResultProjection::shared(result.content.trim_start_matches("HOST_RAW"))
    }
}

#[derive(Default)]
struct Progress {
    cursor: Value,
    report: String,
    finished: bool,
}

struct Model {
    producer: &'static str,
    pressure: usize,
    spill: bool,
    index: AtomicUsize,
    progress: Mutex<Progress>,
}

fn cursor(text: &str) -> Option<(&str, Value)> {
    let (body, footer) = text.rsplit_once("\n[This turn only: read_command_output ")?;
    Some((
        body,
        serde_json::from_str(footer.strip_suffix(']').expect("footer")).expect("cursor"),
    ))
}

impl Model {
    fn request(&self, index: usize, messages: &[Message]) -> Option<(&'static str, Value)> {
        let mut progress = self.progress.lock().expect("progress");
        if index == 0 {
            let script = "printf x >> counter; cat data; cat errors >&2";
            let input = if self.producer.ends_with("exec") {
                json!({"command":"sh","args":["-c",script]})
            } else {
                json!({"command":script})
            };
            return Some((self.producer, input));
        }
        let last = messages
            .iter()
            .rev()
            .find_map(|m| match m {
                Message::Tool { result } => Some(result),
                _ => None,
            })
            .expect("tool report");
        let text = &last.content;
        assert!(
            !last.is_error && text.len() <= 4000 && !text.contains("HOST_RAW"),
            "{text}"
        );
        if index == 1 {
            for marker in ["OUT_HEAD", "OUT_TAIL", "ERR_HEAD", "ERR_TAIL"] {
                assert!(
                    text.contains(marker),
                    "{} missing {marker} in {text}",
                    self.producer
                );
            }
            let first = cursor(text).expect("first cursor").1;
            assert_eq!(first["offset"], 0);
            progress.cursor = first;
        } else if index == 2 || index > 2 + self.pressure {
            let body = text.split_once('\n').expect("page header").1;
            if let Some((fragment, next)) = cursor(body) {
                progress.report.push_str(fragment);
                assert_eq!(next["offset"], progress.report.len());
                assert_eq!(next["output"], progress.cursor["output"]);
                progress.cursor = next;
            } else {
                progress.report.push_str(body);
                progress.finished = true;
                return None;
            }
        } else if index == 2 + self.pressure && !self.spill {
            assert!(
                text.contains("capacity exhausted") && text.contains("Do not rerun"),
                "{text}"
            );
            assert!(cursor(text).is_none());
        } else {
            assert_ne!(
                cursor(text).expect("another pageable report").1["output"],
                progress.cursor["output"]
            );
        }
        if (2..2 + self.pressure).contains(&index) {
            let file = if self.pressure == 8 { "data" } else { "large" };
            Some((
                "exec",
                json!({"command":"sh","args":["-c",format!("cat {file}; printf {index}")]}),
            ))
        } else {
            Some((NAME, progress.cursor.clone()))
        }
    }
}

#[async_trait]
impl LanguageModel for Model {
    async fn stream(&self, _: &[Message]) -> ProviderResult<mpsc::Receiver<AgentEvent>> {
        panic!("expected tools")
    }

    async fn stream_with_tools(
        &self,
        messages: &[Message],
        tools: &[ToolDefinition],
    ) -> ProviderResult<mpsc::Receiver<AgentEvent>> {
        let index = self.index.fetch_add(1, Ordering::SeqCst);
        assert!(index < 24);
        assert!(tools.iter().any(|t| t.name == NAME));
        let (tx, rx) = mpsc::channel(4);
        tx.try_send(AgentEvent::TurnStart).expect("start");
        let reason = if let Some((name, input)) = self.request(index, messages) {
            tx.try_send(AgentEvent::ToolCall {
                call: ToolCall {
                    id: format!("step-{index}"),
                    name: name.into(),
                    input,
                },
                provenance: Default::default(),
                summary_fields: vec![],
            })
            .expect("dispatch");
            StopReason::ToolUse
        } else {
            tx.try_send(AgentEvent::TextDelta {
                delta: "done".into(),
            })
            .expect("reply");
            StopReason::EndTurn
        };
        tx.try_send(AgentEvent::TurnEnd {
            stop_reason: reason,
            usage: Usage::default(),
        })
        .expect("end");
        Ok(rx)
    }
}

async fn counted_turn(producer: &'static str, pressure: usize, spill: bool) {
    let temp = tempfile::tempdir().expect("workspace");
    let root = temp.path();
    let data = format!("OUT_HEAD{}OUT_TAIL", "😄中abc".repeat(1297));
    std::fs::write(
        root.join("errors"),
        format!("ERR_HEAD{}ERR_TAIL", "e".repeat(5000)),
    )
    .expect("errors");
    std::fs::write(root.join("data"), &data).expect("data");
    // Use the existing fixture override for later exec captures only.
    // Two reports fit without A but exceed the byte quota when A is present.
    if pressure == 2 {
        std::fs::write(root.join("large"), "a".repeat(2_095_000)).expect("large");
    }
    let mut registry = ToolRegistry::new();
    let exec = Arc::new(talos_tools::ExecTool::new(root.into()).with_max_stream_bytes(2_100_000));
    let shell = Arc::new(talos_tools::BashTool::new(root.into()));
    registry
        .register_builtin_contributions([
            ToolContribution::new(ToolContributionSource::new("command:exec"), exec.clone()),
            ToolContribution::new(ToolContributionSource::new("command:bash"), shell.clone()),
        ])
        .expect("built-ins");
    if producer.starts_with("host_") {
        let inner: Arc<dyn AgentTool> = if producer == "host_exec" { exec } else { shell };
        registry.register_command_output_tool(Arc::new(Wrapper(inner)));
        assert!(!registry.is_builtin_instance(producer));
    }
    let engine = PermissionEngine::from_rules(
        ["exec", "bash", "host_shell", "host_exec", NAME]
            .into_iter()
            .map(|name| PermissionRule::new(name, None, PermissionDecision::Allow))
            .collect(),
    );
    let model = Arc::new(Model {
        producer,
        pressure,
        spill,
        index: AtomicUsize::new(0),
        progress: Mutex::default(),
    });
    let mut agent = Agent::with_security(
        model.clone(),
        registry,
        Some(Arc::new(engine)),
        None,
        root.into(),
    );
    if spill {
        agent = agent.with_command_output_storage(CommandOutputStorage::ProtectedTemporary);
    }
    let (tx, mut rx) = mpsc::unbounded_channel();
    agent
        .run_streaming("diagnose".into(), vec![], tx)
        .await
        .expect("turn");
    let mut original = None;
    while let Ok(event) = rx.try_recv() {
        match event {
            AgentEvent::ToolResult { result, .. } => {
                assert!(
                    !result.content.contains("output_") && !result.content.contains("HOST_RAW")
                );
                if result.tool_use_id == "step-0" {
                    original = Some(result.content);
                }
            }
            AgentEvent::ToolCall { call, .. } => {
                assert!(!call.input.to_string().contains("output_"))
            }
            _ => {}
        }
    }
    let progress = model.progress.lock().expect("progress");
    assert!(progress.finished && progress.report.contains(&data));
    assert_eq!(progress.report, original.expect("live report"));
    assert_eq!(std::fs::read(root.join("counter")).expect("count"), b"x");
}

#[tokio::test]
async fn continued_reports_survive_eight_other_commands() {
    for producer in ["exec", "bash", "host_exec", "host_shell"] {
        for spill in [false, true] {
            counted_turn(producer, 8, spill).await;
        }
    }
}

#[tokio::test]
async fn continued_reports_survive_four_mib_of_commands() {
    for producer in ["exec", "bash", "host_exec", "host_shell"] {
        for spill in [false, true] {
            counted_turn(producer, 2, spill).await;
        }
    }
}
