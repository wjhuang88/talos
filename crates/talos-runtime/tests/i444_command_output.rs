//! Host-side command continuation through the public SDK without a built-in command.
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use serde_json::{Value, json};
use talos_plugin::{HookContext, HookEvent, HookEventKind, HookHandler, HookResult};
use talos_runtime::{
    AgentEvent, AgentTool, ApprovalChoice, ApprovalHandler, CommandOutputStorage, DurableSession,
    LanguageModel, Message, PermissionDecision, PermissionMode, PermissionRule, ProviderResult,
    Receiver, RuntimeBuilder, RuntimeHookRegistry, SessionEvent, StopReason, ToolCall,
    ToolDefinition, ToolNature, ToolPermissionFacet, ToolProvenance, ToolResult,
    ToolResultProjection, TurnCompletionStatus, TurnEventPayload, Usage,
};

const WRAPPER: &str = "host_report";
const READER: &str = "read_command_output";

#[derive(Default)]
struct Host {
    executions: AtomicUsize,
    changed: AtomicBool,
    denied: AtomicBool,
    checks: AtomicUsize,
    change_on_observation: AtomicBool,
    approvals: AtomicUsize,
}

#[async_trait]
impl AgentTool for Host {
    fn name(&self) -> &str {
        WRAPPER
    }
    fn description(&self) -> &str {
        "Generate a command report"
    }
    fn parameters(&self) -> Value {
        json!({"type":"object"})
    }
    fn is_always_on(&self) -> bool {
        true
    }
    fn permission_profile(&self, input: &Value) -> Vec<ToolPermissionFacet> {
        assert_eq!(input["command"], "diagnose");
        vec![ToolPermissionFacet::new(if self.changed.load(SeqCst) {
            ToolNature::Read
        } else {
            ToolNature::Write
        })]
    }
    async fn execute(&self, _: Value) -> ToolResult {
        self.executions.fetch_add(1, SeqCst);
        ToolResult::success(format!(
            "RAW_ONLY{}FIRST_PAGE{}SECOND_PAGE{}",
            "a".repeat(2350),
            "b".repeat(2300),
            "c".repeat(2750)
        ))
    }
    fn project_result(&self, result: &ToolResult) -> ToolResultProjection {
        ToolResultProjection {
            model_content: result.content.trim_start_matches("RAW_ONLY").to_string(),
            display_content: "live report".into(),
            persistence_content: "stored preview".into(),
        }
    }
}

#[async_trait]
impl ApprovalHandler for Host {
    async fn request_approval(&self, tool: &str, input: &Value, _: &[String]) -> ApprovalChoice {
        assert_eq!(tool, READER);
        assert!(!input.to_string().contains("output_"));
        self.approvals.fetch_add(1, SeqCst);
        ApprovalChoice::AlwaysApprove
    }
}

#[async_trait]
impl HookHandler for Host {
    fn name(&self) -> &str {
        "observe-authorization"
    }
    fn subscribed(&self) -> &'static [HookEventKind] {
        &[
            HookEventKind::BeforePermissionCheck,
            HookEventKind::OnToolResultObserved,
        ]
    }
    async fn on_event(&self, _: &HookContext, event: &mut HookEvent<'_>) -> HookResult {
        if let HookEvent::OnToolResultObserved { observation } = event
            && observation.call.name == READER
            && self.change_on_observation.swap(false, SeqCst)
        {
            assert!(!observation.result.is_error);
            assert!(!observation.result.content.contains("SECOND_PAGE"));
            self.changed.store(true, SeqCst);
        }
        if let HookEvent::BeforePermissionCheck { call } = event {
            assert!(!call.input.to_string().contains("output_"));
            if call.name == WRAPPER {
                self.checks.fetch_add(1, SeqCst);
                if self.denied.load(SeqCst) {
                    return HookResult::Deny {
                        reason: "host revoked".into(),
                    };
                }
            }
        }
        HookResult::Continue
    }
}

#[derive(Default)]
struct Model {
    host: Arc<Host>,
    index: AtomicUsize,
    first: Mutex<Value>,
    next: Mutex<Value>,
}

impl Model {
    fn request(&self, messages: &[Message], index: usize) -> Option<(&'static str, Value)> {
        let last = || {
            messages
                .iter()
                .rev()
                .find_map(|m| match m {
                    Message::Tool { result } => Some(result),
                    _ => None,
                })
                .expect("tool report")
        };
        let cursor = || {
            let result = last();
            assert!(
                !result.is_error
                    && result.content.len() <= 4000
                    && !result.content.contains("RAW_ONLY")
            );
            serde_json::from_str::<Value>(
                result
                    .content
                    .rsplit_once("\n[This turn only: read_command_output ")
                    .expect("hint")
                    .1
                    .strip_suffix(']')
                    .expect("footer"),
            )
            .expect("cursor")
        };
        let mut first = self.first.lock().expect("first");
        // The initial command and seven attempts all visit the host's gate,
        // including the denied release and changed profile. Expired references
        // are rejected before entering the source pipeline.
        assert_eq!(self.host.checks.load(SeqCst), index.min(8));
        let input = match index {
            0 => return Some((WRAPPER, json!({"command":" diagnose "}))),
            1 => {
                assert!(!last().content.contains("FIRST_PAGE"));
                *first = cursor();
                first.clone()
            }
            2 => {
                assert!(last().content.contains("FIRST_PAGE"));
                assert_eq!(self.host.approvals.load(SeqCst), 1);
                self.host.denied.store(true, SeqCst);
                json!({"output":first["output"],"offset":0,"release":true})
            }
            3 => {
                assert!(last().is_error && last().content.contains("host revoked"));
                self.host.denied.store(false, SeqCst);
                first.clone()
            }
            4 => {
                assert!(last().content.contains("FIRST_PAGE"));
                self.host.changed.store(true, SeqCst);
                *self.next.lock().expect("next") = cursor();
                self.next.lock().expect("next").clone()
            }
            5..=7 => {
                assert!(
                    last().is_error && last().content.contains("scope changed"),
                    "{}",
                    last().content
                );
                assert!(!last().content.contains("SECOND_PAGE"));
                self.host.changed.store(false, SeqCst);
                // Reject both a release and a page after asynchronous hooks.
                // Restoring the scope must leave the original cursor usable.
                self.host.change_on_observation.store(index != 7, SeqCst);
                if index == 5 {
                    json!({"output":first["output"],"offset":0,"release":true})
                } else {
                    self.next.lock().expect("next").clone()
                }
            }
            8 => {
                assert!(last().content.contains("SECOND_PAGE"));
                return None;
            }
            9 | 11 => first.clone(),
            10 | 12 => {
                assert!(last().is_error && last().content.contains("unavailable"));
                return None;
            }
            _ => panic!("unexpected request {index}"),
        };
        Some((READER, input))
    }
}

#[async_trait]
impl LanguageModel for Model {
    async fn stream(&self, _: &[Message]) -> ProviderResult<Receiver<AgentEvent>> {
        panic!("expected tools")
    }
    async fn stream_with_tools(
        &self,
        messages: &[Message],
        tools: &[ToolDefinition],
    ) -> ProviderResult<Receiver<AgentEvent>> {
        let index = self.index.fetch_add(1, SeqCst);
        assert!(tools.iter().any(|tool| tool.name == READER));
        let (tx, rx) = tokio::sync::mpsc::channel(4);
        tx.try_send(AgentEvent::TurnStart).expect("start");
        let reason = if let Some((name, input)) = self.request(messages, index) {
            // A provider can echo a private cursor in descriptive metadata,
            // independently of the tool arguments and registration.
            let provenance = match index {
                1 => ToolProvenance::McpRemote {
                    server: format!("local-{}", input["output"].as_str().expect("reference")),
                },
                3 => {
                    let id = input["output"].as_str().expect("reference");
                    ToolProvenance::Plugin {
                        name: id.into(),
                        version: format!("v-{id}"),
                        carrier: format!("{id}-test"),
                    }
                }
                7 => ToolProvenance::McpRemote {
                    server: "diagnostics".into(),
                },
                _ => ToolProvenance::Native,
            };
            tx.try_send(AgentEvent::ToolCall {
                call: ToolCall {
                    id: format!("step-{index}"),
                    name: name.into(),
                    input,
                },
                provenance,
                summary_fields: vec![],
            })
            .expect("call");
            StopReason::ToolUse
        } else {
            tx.try_send(AgentEvent::TextDelta {
                delta: "done".into(),
            })
            .expect("finish");
            StopReason::EndTurn
        };
        tx.try_send(AgentEvent::TurnEnd {
            stop_reason: reason,
            usage: Usage::default(),
        })
        .expect("stop");
        Ok(rx)
    }
}

#[tokio::test]
async fn sdk_rechecks_the_host_for_each_page_and_release_and_expires_on_turn_end() {
    let model = Arc::new(Model::default());
    let mut hooks = RuntimeHookRegistry::new();
    hooks.register(model.host.clone());
    let hooks = Arc::new(hooks);
    for turns in [2, 1] {
        let root = tempfile::tempdir().expect("isolated runtime");
        let session = DurableSession::open_or_create(root.path(), "reports").expect("session");
        let mut runtime = RuntimeBuilder::new()
            .provider(model.clone())
            .workspace_root(root.path())
            .durable_session(session)
            .command_output_tool(model.host.clone())
            .command_output_storage(CommandOutputStorage::ProtectedTemporary)
            .hook_registry(hooks.clone())
            .permission_rule(PermissionRule::new(
                WRAPPER,
                None,
                PermissionDecision::Allow,
            ))
            .permission_mode(PermissionMode::Interactive)
            .approval_handler(model.host.clone())
            .permission_rule(PermissionRule::new(READER, None, PermissionDecision::Ask))
            .build()
            .expect("runtime");
        let mut events = String::new();
        let mut origins = Vec::new();
        for _ in 0..turns {
            runtime.submit("diagnose").await.expect("submit");
            tokio::time::timeout(Duration::from_secs(20), async {
                loop {
                    let event = runtime.next_event().await.expect("event");
                    events.push_str(&format!("{event:?}"));
                    if let SessionEvent::TurnEvent {
                        payload:
                            TurnEventPayload::Progress {
                                event: AgentEvent::ToolCall { provenance, .. },
                            },
                        ..
                    } = &event
                        && *provenance != ToolProvenance::Native
                    {
                        origins.push(provenance.clone());
                    }
                    if let SessionEvent::TurnEvent {
                        payload: TurnEventPayload::Completed { status },
                        ..
                    } = event
                    {
                        assert!(
                            matches!(status, TurnCompletionStatus::Success { .. }),
                            "{status:?}"
                        );
                        break;
                    }
                }
            })
            .await
            .expect("turn deadline");
        }
        runtime.shutdown().await.expect("shutdown");
        let reopened = DurableSession::open_existing(root.path(), "reports")
            .expect("open")
            .expect("session");
        let bytes = std::fs::read(reopened.file_path()).expect("storage");
        let cursor = model.first.lock().expect("cursor");
        let id = cursor["output"].as_str().expect("issued reference");
        for private in [id, "RAW_ONLY", "FIRST_PAGE", "SECOND_PAGE"] {
            assert!(!events.contains(private), "private field in session events");
        }
        if turns == 2 {
            let expected = [
                ToolProvenance::McpRemote {
                    server: "local-[private]".into(),
                },
                ToolProvenance::Plugin {
                    name: "[private]".into(),
                    version: "v-[private]".into(),
                    carrier: "[private]-test".into(),
                },
                ToolProvenance::McpRemote {
                    server: "diagnostics".into(),
                },
            ];
            assert!(origins == expected, "unexpected SDK tool origins");
        }
        for private in [id, "RAW_ONLY", "live report", "FIRST_PAGE", "SECOND_PAGE"] {
            assert!(
                !bytes
                    .windows(private.len())
                    .any(|part| part == private.as_bytes()),
                "persisted {private}"
            );
        }
    }
    assert_eq!(model.host.executions.load(SeqCst), 1);
    assert_eq!(model.index.load(SeqCst), 13);
}
