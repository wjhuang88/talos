use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use talos_core::message::{AgentEvent, Message, StopReason, Usage};
use talos_core::provider::{LanguageModel, ProviderResult, ToolDefinition};
use talos_core::session::{SubmissionItem, SubmissionKind};
use talos_core::tool::ToolRegistry;
use talos_plugin::{HookContext, HookEvent, HookEventKind, HookHandler, HookRegistry, HookResult};
use tokio::sync::mpsc;

use super::*;
use crate::RequestBudgetSpec;

fn tool_exchange(id: &str, content: &str) -> Vec<Message> {
    vec![
        Message::Assistant {
            content: String::new(),
            tool_calls: vec![talos_core::message::ToolCall {
                id: id.into(),
                name: "read".into(),
                input: serde_json::json!({"path":"test"}),
            }],
            reasoning: None,
        },
        Message::Tool {
            result: talos_core::message::MessageToolResult {
                tool_use_id: id.into(),
                content: content.into(),
                is_error: false,
            },
        },
    ]
}

fn budget_test_agent() -> Agent {
    let (model, _) = CapturingModel::new();
    let mut agent = Agent::with_security_and_hooks(
        Arc::new(model),
        ToolRegistry::new(),
        None,
        None,
        PathBuf::from("/tmp"),
        Arc::new(HookRegistry::new()),
    );
    agent.set_request_budget_spec(RequestBudgetSpec::new(1));
    agent
}

fn budget_plan(agent: &Agent, messages: Vec<Message>) -> ProviderRequestPlan {
    ProviderRequestPlan {
        estimated_tokens: agent.estimate_provider_request_tokens(&messages, &[]),
        messages,
        tool_definitions: Vec::new(),
        ephemeral_image_tokens: 0,
        snapshot_id: uuid::Uuid::new_v4(),
        omitted_origins: Vec::new(),
        origins: Vec::new(),
        checkpoint_covered_messages: 0,
        omitted_messages: 0,
        omitted_tool_exchanges: 0,
        tool_protocol: talos_core::tool::ToolProtocol::Native,
    }
}

#[test]
fn independently_selected_equal_content_has_distinct_snapshot_identity() {
    let agent = budget_test_agent();
    let first = budget_plan(&agent, tool_exchange("id", "result"));
    let second = budget_plan(&agent, first.messages.clone());
    assert_ne!(first.snapshot_id, second.snapshot_id);
    assert_eq!(first.snapshot_id, first.clone().snapshot_id);
}

#[test]
fn plan_diagnostics_exclude_tool_result_payloads() {
    let plan = budget_plan(
        &budget_test_agent(),
        tool_exchange("private-id", "private-result"),
    );
    let diagnostic = format!("{plan:?}");
    assert!(diagnostic.contains("message_count: 2"));
    assert!(!diagnostic.contains("private-id"));
    assert!(!diagnostic.contains("private-result"));
}

#[test]
fn recovery_preserves_instructions_latest_exchange_and_original_history() {
    let agent = budget_test_agent();
    let mut history = vec![
        Message::System {
            content: "immutable system".into(),
            cache_markers: Vec::new(),
        },
        Message::Context {
            content: "workspace instructions".into(),
        },
        Message::User {
            content: "用户意图🙂".into(),
        },
    ];
    history.extend(tool_exchange("old", &"旧证据".repeat(10_000)));
    history.push(Message::Multimodal {
        parts: vec![ContentPart::Text {
            text: "new user intent".into(),
        }],
    });
    history.extend(tool_exchange("latest", "latest useful result"));
    let original = history.clone();
    let mut plan = budget_plan(&agent, history.clone());
    plan.origins = (0..history.len())
        .map(|i| ContextOrigin::History(format!("entry-{i}")))
        .collect();
    agent
        .recover_request_budget(&mut plan, Some(2_000))
        .expect("bounded recovery");
    assert!(plan.estimated_tokens <= 2_000);
    assert_eq!(plan.omitted_tool_exchanges, 1);
    assert_eq!(plan.omitted_messages, 2);
    assert!(matches!(plan.omitted_origins.as_slice(),
        [ContextOrigin::History(first), ContextOrigin::History(second)]
        if first == "entry-3" && second == "entry-4"));
    assert!(matches!(
        plan.origins.last(),
        Some(ContextOrigin::BudgetNotice)
    ));
    assert_eq!(history, original);
    for message in [
        &original[0],
        &original[1],
        &original[2],
        &original[5],
        &original[6],
        &original[7],
    ] {
        assert!(plan.messages.contains(message));
    }
    assert!(!plan.messages.contains(&original[3]));
    assert!(!plan.messages.contains(&original[4]));
}

#[test]
fn recovery_refuses_incomplete_or_duplicate_tool_results() {
    let agent = budget_test_agent();
    let mut malformed = tool_exchange("old", &"x".repeat(20_000));
    malformed.push(malformed[1].clone());
    malformed.extend(tool_exchange("latest", "latest"));
    assert_eq!(
        complete_tool_exchanges(&malformed).collect::<Vec<_>>(),
        vec![3..5]
    );
    let mut plan = budget_plan(&agent, malformed.clone());
    assert!(
        agent
            .recover_request_budget(&mut plan, Some(1_000))
            .is_err()
    );
    assert_eq!(plan.messages, malformed);
    assert_eq!(plan.omitted_tool_exchanges, 0);
    assert_eq!(plan.omitted_messages, 0);
}

#[test]
fn recovery_removes_parallel_calls_and_results_atomically() {
    let agent = budget_test_agent();
    let mut history = tool_exchange("a", &"x".repeat(20_000));
    let other = tool_exchange("b", "second result");
    if let Message::Assistant { tool_calls, .. } = &other[0]
        && let Message::Assistant {
            tool_calls: calls, ..
        } = &mut history[0]
    {
        calls.extend(tool_calls.clone());
    }
    history.push(other[1].clone());
    history.extend(tool_exchange("latest", "latest"));
    assert_eq!(
        complete_tool_exchanges(&history).collect::<Vec<_>>(),
        vec![0..3, 3..5]
    );
    let mut plan = budget_plan(&agent, history);
    agent
        .recover_request_budget(&mut plan, Some(1_000))
        .expect("recovery");
    assert_eq!(
        complete_tool_exchanges(&plan.messages).collect::<Vec<_>>(),
        vec![0..2]
    );
    assert!(!plan.messages.iter().any(|message| matches!(message, Message::Tool { result } if result.tool_use_id == "a" || result.tool_use_id == "b")));
}

#[test]
fn replay_reasoning_is_counted_and_never_removed() {
    use talos_core::message::{AssistantReasoning, ReasoningBlock};
    let agent = budget_test_agent();
    let mut history = tool_exchange("signed", "old");
    let before = agent.estimate_provider_request_tokens(&history, &[]);
    if let Message::Assistant { reasoning, .. } = &mut history[0] {
        *reasoning = Some(AssistantReasoning {
            provider: "fixture".into(),
            model: "fixture".into(),
            blocks: vec![
                ReasoningBlock::Thinking {
                    text: "reasoning".repeat(10_000),
                    signature: Some("opaque-signature".into()),
                },
                ReasoningBlock::Redacted {
                    data: "opaque".into(),
                },
            ],
        });
    }
    assert!(agent.estimate_provider_request_tokens(&history, &[]) > before);
    history.extend(tool_exchange("latest", "latest"));
    let mut plan = budget_plan(&agent, history.clone());
    assert!(
        agent
            .recover_request_budget(&mut plan, Some(1_000))
            .is_err()
    );
    assert_eq!(plan.messages, history);
}

#[tokio::test]
async fn prepared_recovery_dispatches_once_and_preserves_durable_projection() {
    let (model, requests) = CapturingModel::new();
    let mut agent = Agent::with_security_and_hooks(
        Arc::new(model),
        ToolRegistry::new(),
        None,
        None,
        PathBuf::from("/tmp"),
        Arc::new(HookRegistry::new()),
    );
    agent.set_request_budget_spec(RequestBudgetSpec::new(1));
    let mut history = tool_exchange("old", &"x".repeat(40_000));
    history.extend(tool_exchange("latest", "usable"));
    let items = vec![SubmissionItem {
        id: "recovery".into(),
        enqueue_sequence: 0,
        kind: SubmissionKind::UserTurn,
        text: "continue without replay".into(),
        attachments: Vec::new(),
    }];
    let prepared = agent
        .prepare_session_turn(&items, history.clone(), 8_000)
        .await
        .expect("prepared recovery");
    assert_eq!(prepared.initial_plan.omitted_tool_exchanges, 1);
    for message in &history {
        assert!(prepared.messages.contains(message));
    }
    let (tx, mut rx) = mpsc::unbounded_channel();
    let (result, _) = agent
        .run_prepared_session_turn(prepared, tx, None, None, None)
        .await;
    assert_eq!(result.expect("response"), "done");
    let requests = requests.lock().expect("requests");
    assert_eq!(requests.len(), 1);
    assert!(!requests[0].messages.contains(&history[1]));
    let mut budget = None;
    while let Ok(event) = rx.try_recv() {
        if let AgentEvent::ContextBudget { budget: facts } = event {
            budget = Some(facts);
        }
    }
    let budget = budget.expect("missing billing usage must not suppress admission facts");
    assert!(budget.estimated_tokens <= 8_000);
    assert_eq!(budget.omitted_tool_exchanges, 1);
}

#[derive(Clone)]
struct CapturedRequest {
    messages: Vec<Message>,
    tools: Vec<ToolDefinition>,
}

struct CapturingModel {
    requests: Arc<Mutex<Vec<CapturedRequest>>>,
}

impl CapturingModel {
    fn new() -> (Self, Arc<Mutex<Vec<CapturedRequest>>>) {
        let requests = Arc::new(Mutex::new(Vec::new()));
        (
            Self {
                requests: requests.clone(),
            },
            requests,
        )
    }

    fn response() -> mpsc::Receiver<AgentEvent> {
        let (tx, rx) = mpsc::channel(8);
        tokio::spawn(async move {
            let _ = tx.send(AgentEvent::TurnStart).await;
            let _ = tx
                .send(AgentEvent::TextDelta {
                    delta: "done".into(),
                })
                .await;
            let _ = tx
                .send(AgentEvent::TurnEnd {
                    stop_reason: StopReason::EndTurn,
                    usage: Usage::default(),
                })
                .await;
        });
        rx
    }
}

#[async_trait]
impl LanguageModel for CapturingModel {
    async fn stream(&self, messages: &[Message]) -> ProviderResult<mpsc::Receiver<AgentEvent>> {
        self.requests
            .lock()
            .expect("captured request lock poisoned")
            .push(CapturedRequest {
                messages: messages.to_vec(),
                tools: Vec::new(),
            });
        Ok(Self::response())
    }

    async fn stream_with_tools(
        &self,
        messages: &[Message],
        tools: &[ToolDefinition],
    ) -> ProviderResult<mpsc::Receiver<AgentEvent>> {
        self.requests
            .lock()
            .expect("captured request lock poisoned")
            .push(CapturedRequest {
                messages: messages.to_vec(),
                tools: tools.to_vec(),
            });
        Ok(Self::response())
    }
}

struct BeforeProviderCounter {
    calls: Arc<AtomicUsize>,
}

#[tokio::test]
async fn prompt_hooks_cannot_erase_the_runtime_on_the_dispatch_path() {
    #[derive(Clone, Copy)]
    enum Change {
        Append,
        Duplicate,
        Replace,
        Refuse,
        StripOnDispatch,
    }
    #[async_trait]
    impl HookHandler for Change {
        fn name(&self) -> &str {
            "test-host"
        }

        fn subscribed(&self) -> &'static [HookEventKind] {
            match self {
                Self::StripOnDispatch => &[HookEventKind::BeforeProviderCall],
                _ => &[HookEventKind::OnSystemPromptBuilt],
            }
        }

        async fn on_event(&self, _: &HookContext, event: &mut HookEvent<'_>) -> HookResult {
            match self {
                Self::Append => {
                    static APPENDED: std::sync::OnceLock<String> = std::sync::OnceLock::new();
                    let HookEvent::OnSystemPromptBuilt { prompt } = event else {
                        panic!("prompt");
                    };
                    HookResult::Modify(HookEvent::OnSystemPromptBuilt {
                        prompt: APPENDED.get_or_init(|| format!("{prompt}\nUse the glossary.")),
                    })
                }
                Self::Duplicate => {
                    static DUPLICATE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
                    let HookEvent::OnSystemPromptBuilt { prompt } = event else {
                        panic!("prompt");
                    };
                    HookResult::Modify(HookEvent::OnSystemPromptBuilt {
                        prompt: DUPLICATE.get_or_init(|| format!("{prompt}\n{prompt}")),
                    })
                }
                Self::Replace => HookResult::Modify(HookEvent::OnSystemPromptBuilt {
                    prompt: "# Tools\n# Runtime Context\nUse the glossary.",
                }),
                Self::Refuse => HookResult::Deny {
                    reason: "blocked".into(),
                },
                Self::StripOnDispatch => {
                    HookResult::Modify(HookEvent::BeforeProviderCall { messages: &[] })
                }
            }
        }
    }

    for change in [
        Change::Append,
        Change::Duplicate,
        Change::Replace,
        Change::Refuse,
        Change::StripOnDispatch,
    ] {
        let mut hooks = HookRegistry::new();
        hooks.register(Arc::new(change));
        let (model, requests) = CapturingModel::new();
        let mut agent = Agent::with_security_and_hooks(
            Arc::new(model),
            ToolRegistry::new(),
            None,
            None,
            ".".into(),
            Arc::new(hooks),
        );
        agent.set_custom_prompt("测试身份".into());
        agent.set_append_prompt("Host suffix.".into());
        let result = agent.run("resume".into()).await;
        let requests = requests.lock().expect("requests");
        if matches!(change, Change::Refuse | Change::StripOnDispatch) {
            assert!(
                requests.is_empty(),
                "denied or stripped request reached provider"
            );
            assert!(matches!(result, Err(AgentError::HookDenied(_))));
            continue;
        }
        assert_eq!(result.expect("dispatch"), "done");
        assert_eq!(requests.len(), 1);
        let Message::System {
            content,
            cache_markers,
        } = &requests[0].messages[0]
        else {
            panic!("missing system message");
        };
        for rule in [
            "测试身份",
            "Native tool calling",
            "Respect denials",
            "# Runtime Context",
            "Host suffix.",
        ] {
            assert_eq!(content.matches(rule).count(), 1, "{rule}");
        }
        assert_eq!(
            content.ends_with("Use the glossary."),
            matches!(change, Change::Append)
        );
        assert_eq!(cache_markers.is_empty(), matches!(change, Change::Append));
    }
}

struct ProtocolEvidenceModel {
    probe: talos_core::tool::CapabilityProbe,
    probes: Arc<AtomicUsize>,
    expected: talos_core::tool::ToolProtocol,
    dispatches: Arc<AtomicUsize>,
}

#[tokio::test]
async fn compatibility_retry_refreshes_the_current_prefix_only() {
    use talos_core::provider::{DecisionRequestLimits, ProviderError, ProviderProgress};
    use talos_core::tool::ToolProtocol;

    struct Retry(AtomicUsize);
    #[async_trait]
    impl LanguageModel for Retry {
        async fn stream(&self, _: &[Message]) -> ProviderResult<mpsc::Receiver<AgentEvent>> {
            panic!("expected protocol dispatch")
        }

        async fn stream_decision(
            &self,
            _: &[Message],
            _: DecisionRequestLimits,
        ) -> ProviderResult<mpsc::Receiver<AgentEvent>> {
            let (tx, rx) = mpsc::channel(2);
            tx.try_send(AgentEvent::TextDelta {
                delta: "fallback".into(),
            })
            .expect("decision");
            tx.try_send(AgentEvent::TurnEnd {
                stop_reason: StopReason::EndTurn,
                usage: Usage::default(),
            })
            .expect("decision end");
            Ok(rx)
        }

        async fn stream_with_protocol(
            &self,
            messages: &[Message],
            _: &[ToolDefinition],
            protocol: ToolProtocol,
            _: mpsc::UnboundedSender<ProviderProgress>,
        ) -> ProviderResult<mpsc::Receiver<AgentEvent>> {
            let index = self.0.fetch_add(1, Ordering::SeqCst);
            let retry = index == 1;
            assert_eq!(
                protocol,
                if retry {
                    ToolProtocol::Compat
                } else {
                    ToolProtocol::Native
                }
            );
            let [
                Message::System { content: old, .. },
                Message::System {
                    content,
                    cache_markers,
                },
                Message::User { .. },
            ] = messages
            else {
                panic!("history or user message changed");
            };
            assert_eq!(old, "旧的系统消息");
            assert_eq!(cache_markers.len(), 1);
            let (stable, suffix) = content.split_at(cache_markers[0].length);
            assert_eq!(
                stable.matches("# Tool Calling Format").count(),
                usize::from(retry)
            );
            assert_eq!(stable.contains("Native tool calling"), !retry);
            assert!(stable.contains("宿主身份"));
            assert!(!stable.contains("dynamic canary"));
            assert_eq!(suffix.matches("dynamic canary").count(), 1);
            assert_eq!(suffix.matches("append canary").count(), 1);
            if index == 0 {
                return Err(ProviderError::InvalidResponse(
                    "malformed tool frame".into(),
                ));
            }
            Ok(CapturingModel::response())
        }
    }

    let model = Arc::new(Retry(AtomicUsize::new(0)));
    let mut agent =
        Agent::with_security(model.clone(), ToolRegistry::new(), None, None, ".".into());
    agent.set_custom_prompt("宿主身份".into());
    agent.set_append_prompt("append canary".into());
    let snapshots = Arc::new(AtomicUsize::new(0));
    let observed = snapshots.clone();
    agent.set_todo_section_provider(Arc::new(move || {
        observed.fetch_add(1, Ordering::SeqCst);
        Some("dynamic canary".into())
    }));
    for _ in 0..2 {
        let history = vec![Message::System {
            content: "旧的系统消息".into(),
            cache_markers: vec![],
        }];
        let (answer, _) = agent
            .run_inner("continue".into(), history, None, None)
            .await;
        assert_eq!(answer.expect("answer"), "done");
    }
    assert_eq!(model.0.load(Ordering::SeqCst), 3);
    assert_eq!(snapshots.load(Ordering::SeqCst), 2);
}

#[async_trait]
impl LanguageModel for ProtocolEvidenceModel {
    fn protocol_capability_scope(&self) -> Option<String> {
        Some("fixture-endpoint-and-model".into())
    }

    fn protocol_capabilities(&self) -> talos_core::tool::CapabilityProbe {
        self.probes.fetch_add(1, Ordering::SeqCst);
        self.probe
    }

    async fn stream(&self, _: &[Message]) -> ProviderResult<mpsc::Receiver<AgentEvent>> {
        panic!("agent must dispatch its sealed protocol selection")
    }

    async fn stream_with_protocol(
        &self,
        messages: &[Message],
        _: &[ToolDefinition],
        protocol: talos_core::tool::ToolProtocol,
        _: mpsc::UnboundedSender<talos_core::provider::ProviderProgress>,
    ) -> ProviderResult<mpsc::Receiver<AgentEvent>> {
        assert_eq!(protocol, self.expected);
        let has_compat_prompt = messages.iter().any(|message| {
            matches!(
                message, Message::System { content, .. }
                if content.contains(crate::prompt::TOOL_CALLING_FORMAT.trim())
            )
        });
        assert_eq!(
            has_compat_prompt,
            protocol == talos_core::tool::ToolProtocol::Compat
        );
        self.dispatches.fetch_add(1, Ordering::SeqCst);
        Ok(CapturingModel::response())
    }
}

#[tokio::test]
async fn automatic_protocol_prompt_and_dispatch_share_one_cached_selection() {
    use talos_core::tool::{CapabilityProbe, ProtocolCapabilities, ToolProtocol};
    for (probe, expected) in [
        (CapabilityProbe::Unknown, ToolProtocol::Compat),
        (
            CapabilityProbe::Known(ProtocolCapabilities {
                native_tools: true,
                compatibility: true,
            }),
            ToolProtocol::Native,
        ),
    ] {
        let probes = Arc::new(AtomicUsize::new(0));
        let dispatches = Arc::new(AtomicUsize::new(0));
        let model = ProtocolEvidenceModel {
            probe,
            probes: probes.clone(),
            expected,
            dispatches: dispatches.clone(),
        };
        let mut agent = Agent::with_security_and_hooks(
            Arc::new(model),
            ToolRegistry::new(),
            None,
            None,
            PathBuf::from("/tmp"),
            Arc::new(HookRegistry::new()),
        );
        agent.set_tool_protocol(ToolProtocol::TalosStrict);
        agent.set_tool_protocol(ToolProtocol::Auto);
        agent.set_tool_protocol(ToolProtocol::Auto);
        assert_eq!(
            agent
                .run("first request".into())
                .await
                .expect("first response"),
            "done"
        );
        assert_eq!(
            agent
                .run("second request".into())
                .await
                .expect("second response"),
            "done"
        );
        assert_eq!(probes.load(Ordering::SeqCst), 1);
        assert_eq!(dispatches.load(Ordering::SeqCst), 2);
    }
}

#[async_trait]
impl HookHandler for BeforeProviderCounter {
    fn name(&self) -> &str {
        "i169-before-provider-counter"
    }

    fn subscribed(&self) -> &'static [HookEventKind] {
        &[HookEventKind::BeforeProviderCall]
    }

    async fn on_event(&self, _ctx: &HookContext, _event: &mut HookEvent<'_>) -> HookResult {
        self.calls.fetch_add(1, Ordering::SeqCst);
        HookResult::Continue
    }
}

#[tokio::test]
async fn initial_provider_dispatch_consumes_the_exact_sealed_plan_once() {
    let (model, captured_requests) = CapturingModel::new();
    let hook_calls = Arc::new(AtomicUsize::new(0));
    let mut hooks = HookRegistry::new();
    hooks.register(Arc::new(BeforeProviderCounter {
        calls: hook_calls.clone(),
    }));
    let agent = Agent::with_security_and_hooks(
        Arc::new(model),
        ToolRegistry::new(),
        None,
        None,
        PathBuf::from("/tmp"),
        Arc::new(hooks),
    );
    let items = vec![SubmissionItem {
        id: "sealed_item".into(),
        enqueue_sequence: 0,
        kind: SubmissionKind::UserTurn,
        text: "seal this request".into(),
        attachments: Vec::new(),
    }];

    let prepared = agent
        .prepare_session_turn(&items, Vec::new(), 128_000)
        .await
        .expect("prepare sealed request plan");
    let expected_messages = prepared.initial_plan.messages.clone();
    let expected_tools = prepared.initial_plan.tool_definitions.clone();
    let expected_estimate = prepared.initial_plan.estimated_tokens;
    assert_eq!(
        expected_estimate,
        agent.estimate_provider_request_tokens(&expected_messages, &expected_tools)
    );
    assert_eq!(hook_calls.load(Ordering::SeqCst), 1);

    let (event_tx, _event_rx) = mpsc::unbounded_channel();
    let (result, _messages) = agent
        .run_prepared_session_turn(prepared, event_tx, None, None, None)
        .await;
    assert_eq!(result.expect("run prepared request"), "done");
    assert_eq!(hook_calls.load(Ordering::SeqCst), 1);

    let captured = captured_requests
        .lock()
        .expect("captured request lock poisoned");
    assert_eq!(captured.len(), 1);
    assert_eq!(
        serde_json::to_value(&captured[0].messages).expect("operation should succeed"),
        serde_json::to_value(&expected_messages).expect("operation should succeed")
    );
    assert_eq!(captured[0].tools, expected_tools);
}

#[tokio::test]
async fn over_budget_sealed_plan_never_reaches_the_provider() {
    let (model, captured_requests) = CapturingModel::new();
    let agent = Agent::with_security_and_hooks(
        Arc::new(model),
        ToolRegistry::new(),
        None,
        None,
        PathBuf::from("/tmp"),
        Arc::new(HookRegistry::new()),
    );
    let items = vec![SubmissionItem {
        id: "over_budget_item".into(),
        enqueue_sequence: 0,
        kind: SubmissionKind::UserTurn,
        text: "this cannot fit into a one-token request".into(),
        attachments: Vec::new(),
    }];

    let result = agent.prepare_session_turn(&items, Vec::new(), 1).await;
    assert!(matches!(
        result,
        Err(AgentError::ContextBudgetExceeded { limit: 1, .. })
    ));
    assert!(
        captured_requests
            .lock()
            .expect("captured request lock poisoned")
            .is_empty(),
        "a rejected sealed plan must never dispatch"
    );
}

#[tokio::test]
async fn configured_output_limit_above_4096_is_reserved_before_dispatch() {
    let (model, captured_requests) = CapturingModel::new();
    let mut agent = Agent::with_security_and_hooks(
        Arc::new(model),
        ToolRegistry::new(),
        None,
        None,
        PathBuf::from("/tmp"),
        Arc::new(HookRegistry::new()),
    );
    agent.set_request_budget_spec(RequestBudgetSpec::new(8_192));
    let items = vec![SubmissionItem {
        id: "large_output_reserve".into(),
        enqueue_sequence: 0,
        kind: SubmissionKind::UserTurn,
        text: "small input".into(),
        attachments: Vec::new(),
    }];

    let result = agent.prepare_session_turn(&items, Vec::new(), 8_191).await;
    assert!(matches!(
        result,
        Err(AgentError::ContextBudgetExceeded { limit: 8_191, .. })
    ));
    assert!(
        captured_requests
            .lock()
            .expect("operation should succeed")
            .is_empty()
    );
}

#[tokio::test]
async fn declared_image_size_is_conservatively_budgeted_before_dispatch() {
    use talos_core::message::ContentPart;

    let (model, captured_requests) = CapturingModel::new();
    let mut agent = Agent::with_security_and_hooks(
        Arc::new(model),
        ToolRegistry::new(),
        None,
        None,
        PathBuf::from("/tmp"),
        Arc::new(HookRegistry::new()),
    );
    agent.set_image_input_supported(true);
    agent.set_request_budget_spec(RequestBudgetSpec::new(1));
    let items = vec![SubmissionItem {
        id: "large_image".into(),
        enqueue_sequence: 0,
        kind: SubmissionKind::UserTurn,
        text: "inspect".into(),
        attachments: vec![ContentPart::Image {
            path: PathBuf::from("/tmp/large.png"),
            mime: "image/png".into(),
            byte_count: 3_000_000,
            content_digest: Default::default(),
        }],
    }];

    let result = agent
        .prepare_session_turn(&items, Vec::new(), 100_000)
        .await;
    assert!(matches!(
        result,
        Err(AgentError::ContextBudgetExceeded { limit: 100_000, .. })
    ));
    assert!(
        captured_requests
            .lock()
            .expect("operation should succeed")
            .is_empty()
    );
}

#[tokio::test]
async fn multiple_declared_images_saturate_budget_instead_of_overflowing() {
    use talos_core::message::ContentPart;

    let (model, captured_requests) = CapturingModel::new();
    let mut agent = Agent::with_security_and_hooks(
        Arc::new(model),
        ToolRegistry::new(),
        None,
        None,
        PathBuf::from("/tmp"),
        Arc::new(HookRegistry::new()),
    );
    agent.set_image_input_supported(true);
    agent.set_request_budget_spec(RequestBudgetSpec::new(1));
    let image = |name: &str| ContentPart::Image {
        path: PathBuf::from(name),
        mime: "image/png".into(),
        byte_count: u64::MAX,
        content_digest: Default::default(),
    };
    let items = vec![SubmissionItem {
        id: "multiple_huge_images".into(),
        enqueue_sequence: 0,
        kind: SubmissionKind::UserTurn,
        text: "inspect".into(),
        attachments: vec![image("/tmp/a.png"), image("/tmp/b.png")],
    }];

    const LIMIT: u32 = u32::MAX - 1;
    let result = agent.prepare_session_turn(&items, Vec::new(), LIMIT).await;
    assert!(matches!(
        result,
        Err(AgentError::ContextBudgetExceeded {
            estimated: u32::MAX,
            limit: LIMIT,
        })
    ));
    assert!(
        captured_requests
            .lock()
            .expect("operation should succeed")
            .is_empty()
    );
}

#[tokio::test]
async fn actor_runtime_context_preserves_provenance_during_preparation() {
    let agent = budget_test_agent();
    let content = "Runtime background completion: job fixture succeeded";
    let prepared = agent
        .prepare_session_messages_at_revision(
            vec![Message::Context {
                content: content.into(),
            }],
            vec![],
            128_000,
            42,
            0,
            None,
            None,
            Default::default(),
        )
        .await
        .expect("prepared runtime context");
    assert!(matches!(
        prepared.messages.last(),
        Some(Message::Context { content: actual }) if actual == content
    ));
    assert!(!prepared.messages.iter().any(|message| matches!(
        message,
        Message::User { content: actual } if actual == content
    )));
    let source = prepared.history_source.expect("history binding");
    assert_eq!(source.generation(), 42);
    assert_eq!(source.revision(), 0);
}

#[tokio::test]
async fn actor_generation_and_raw_revision_survive_request_preparation() {
    let agent = budget_test_agent();
    let raw = vec![Message::User {
        content: "original task".into(),
    }];
    let items = vec![SubmissionItem {
        id: "next".into(),
        enqueue_sequence: 0,
        kind: SubmissionKind::UserTurn,
        text: "continue".into(),
        attachments: vec![],
    }];
    let prepared = agent
        .prepare_session_turn_at_revision(
            &items,
            raw.clone(),
            128_000,
            42,
            1,
            None,
            None,
            Default::default(),
        )
        .await
        .expect("prepared source snapshot");
    let source = prepared.history_source.expect("raw binding");
    assert_eq!(source.generation(), 42);
    assert_eq!(source.revision(), 1);
    assert!(
        source
            .resolve(42, 1, 0, &raw[0])
            .is_some_and(|id| id.starts_with("generation:42:entry:0:"))
    );
    assert_eq!(source.resolve(41, 1, 0, &raw[0]), None);
    assert_eq!(source.resolve(42, 2, 0, &raw[0]), None);
    assert_eq!(
        source.resolve(
            42,
            1,
            prepared.messages.len() - 1,
            prepared.messages.last().expect("current input")
        ),
        None
    );
}

#[tokio::test]
async fn model_checkpoint_pressure_is_dynamic_budgeted_and_leaves_raw_and_tools_unchanged() {
    let mut agent = budget_test_agent();
    agent.enable_model_checkpoint_tools().expect("enable");
    let raw = vec![
        Message::System {
            content: "stable instruction".into(),
            cache_markers: vec![],
        },
        Message::User {
            content: "private historical content ".repeat(2000),
        },
    ];
    let original = raw.clone();
    let mut base = budget_plan(&agent, raw.clone());
    base.tool_definitions = agent.tool_definitions.clone();
    base.estimated_tokens =
        agent.estimate_provider_request_tokens(&base.messages, &base.tool_definitions);
    let tools = format!("{:?}", base.tool_definitions);
    let before = base.estimated_tokens;
    for (limit, expected) in [(before * 2, false), (before * 10 / 9, true)] {
        let plan = agent
            .seal_observed_request_plan(base.clone(), Some(limit), &Default::default(), None, None)
            .await
            .expect("admitted");
        assert_eq!(plan.messages.len(), raw.len() + usize::from(expected));
        assert_eq!(plan.origins.len(), plan.messages.len());
        assert_eq!(
            matches!(plan.origins.last(), Some(ContextOrigin::PressureNotice)),
            expected
        );
        assert_eq!(&plan.messages[..raw.len()], raw.as_slice());
        assert_eq!(format!("{:?}", plan.tool_definitions), tools);
        assert_eq!(
            plan.estimated_tokens,
            agent.estimate_provider_request_tokens(&plan.messages, &plan.tool_definitions)
        );
        if expected {
            let Message::Multimodal { parts } = plan.messages.last().expect("notice") else {
                panic!("dynamic context")
            };
            let ContentPart::Text { text } = &parts[0] else {
                panic!("text")
            };
            let value: serde_json::Value = serde_json::from_str(text).expect("numeric notice");
            assert_eq!(value["context_pressure"]["level"], "Advisory");
            assert_eq!(
                value["context_pressure"]["estimated_tokens_before_notice"],
                before
            );
            assert!(!text.contains("private historical"));
        }
    }
    assert_eq!(raw, original);
    // The notice cannot escape admission when no space is left.
    assert!(
        agent
            .seal_observed_request_plan(base, Some(before), &Default::default(), None, None)
            .await
            .is_err()
    );
}

#[tokio::test]
async fn actual_provider_receives_pressure_without_persisting_it() {
    let (model, captured) = CapturingModel::new();
    let mut agent = Agent::with_security_and_hooks(
        Arc::new(model),
        ToolRegistry::new(),
        None,
        None,
        PathBuf::from("/tmp"),
        Arc::new(HookRegistry::new()),
    );
    agent.set_request_budget_spec(RequestBudgetSpec::new(1));
    agent.enable_model_checkpoint_tools().expect("tools");
    let items = vec![SubmissionItem {
        id: "input".into(),
        enqueue_sequence: 0,
        kind: SubmissionKind::UserTurn,
        text: "ordinary input ".repeat(3000),
        attachments: vec![],
    }];
    let baseline = agent
        .prepare_session_turn(&items, vec![], 1_000_000)
        .await
        .expect("baseline");
    let limit = baseline.initial_plan.estimated_tokens * 10 / 9;
    let notices = |messages: &[Message]| {
        messages.iter().filter(|message| matches!(message,Message::Multimodal {parts} if parts.iter().any(|part| matches!(part,ContentPart::Text{text} if text.contains("context_pressure"))))).count()
    };
    // Recalculate each actual request when the selected model's effective
    // context capacity shrinks and grows; advisory pressure is not sticky.
    let reserve_capacity = baseline.initial_plan.estimated_tokens * 2;
    let pressure_reserve = reserve_capacity * 9 / 10 - baseline.initial_plan.estimated_tokens + 1;
    let instructions = |messages: &[Message]| {
        messages
            .iter()
            .filter_map(|message| match message {
                Message::System { content, .. } => Some(content.clone()),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    for (capacity, output_reserve, expected_notices) in [
        (1_000_000, 1, 0),
        (limit, 1, 1),
        (1_000_000, 1, 0),
        (reserve_capacity, 1, 0),
        (reserve_capacity, pressure_reserve, 1),
        (reserve_capacity, 1, 0),
    ] {
        agent.set_request_budget_spec(RequestBudgetSpec::new(output_reserve));
        let prepared = agent
            .prepare_session_turn(&items, vec![], capacity)
            .await
            .expect("request fits current capacity");
        // Runtime datetime is intentionally refreshed by each preparation.
        // Compare the provider wire request with this exact prepared request,
        // not an earlier baseline that may have crossed a wall-clock second.
        let prepared_instructions = instructions(&prepared.initial_plan.messages);
        let (result, persisted) = agent
            .run_prepared_session_turn(prepared, mpsc::unbounded_channel().0, None, None, None)
            .await;
        result.expect("ordinary continuation without voluntary checkpoint");
        assert_eq!(notices(&persisted), 0);
        let requests = captured.lock().expect("captured");
        let request = requests.last().expect("actual request");
        assert_eq!(notices(&request.messages), expected_notices);
        assert_eq!(
            format!("{:?}", request.tools),
            format!("{:?}", baseline.initial_plan.tool_definitions)
        );
        assert_eq!(instructions(&request.messages), prepared_instructions);
        assert!(
            agent.estimate_provider_request_tokens(&request.messages, &request.tools) <= capacity
        );
    }
    assert_eq!(
        captured.lock().expect("captured").len(),
        6,
        "capacity and output-reserve changes must not add summarizer calls"
    );
    // Registered checkpoint tools cannot bypass admission when the reserve alone
    // consumes the model capacity. No over-limit normal request may escape.
    agent.set_request_budget_spec(RequestBudgetSpec::new(reserve_capacity + 1));
    assert!(matches!(
        agent
            .prepare_session_turn(&items, vec![], reserve_capacity)
            .await,
        Err(AgentError::ContextBudgetExceeded { .. })
    ));
    assert_eq!(captured.lock().expect("captured").len(), 6);
}

#[tokio::test]
async fn transformed_tool_and_host_continuation_survive_budget_recovery_with_origins() {
    struct Rewrite;
    #[async_trait]
    impl HookHandler for Rewrite {
        fn name(&self) -> &str {
            "rewrite-tool-result"
        }
        fn subscribed(&self) -> &'static [HookEventKind] {
            &[HookEventKind::BeforeProviderCall]
        }
        async fn on_event(&self, _: &HookContext, event: &mut HookEvent<'_>) -> HookResult {
            // Only the projection ending in a tool result is being filtered.
            // Never replay it over the following user submission.
            static REWRITTEN: std::sync::OnceLock<Vec<Message>> = std::sync::OnceLock::new();
            if let HookEvent::BeforeProviderCall { messages } = event
                && matches!(messages.last(), Some(Message::Tool { .. }))
            {
                *messages = REWRITTEN.get_or_init(|| {
                    let mut rewritten = messages.to_vec();
                    let Some(Message::Tool { result }) = rewritten.last_mut() else {
                        panic!("tool result")
                    };
                    result.content = "filtered".into();
                    rewritten
                });
            }
            HookResult::Continue
        }
    }
    let mut hooks = HookRegistry::new();
    hooks.register(Arc::new(Rewrite));
    let (model, captured) = CapturingModel::new();
    let mut agent = Agent::with_security_and_hooks(
        Arc::new(model),
        ToolRegistry::new(),
        None,
        None,
        PathBuf::from("/tmp"),
        Arc::new(hooks),
    );
    agent.set_request_budget_spec(RequestBudgetSpec::new(1));
    let mut history = tool_exchange("old", &"x".repeat(40_000));
    history.extend(tool_exchange("recent", "original"));
    let source = crate::compaction::HistorySource::bind(
        0,
        0,
        &history,
        (0..4).map(|i| format!("entry-{i}")).collect(),
    )
    .expect("source");
    let plan = agent
        .seal_provider_request_plan(
            &HookContext::new(TurnId::new(), PathBuf::from("/tmp")),
            &history,
            &[],
            &mut vec![ContentPart::Text {
                text: "continue".into(),
            }],
            Some(8000),
            &PrivateTokens::default(),
            None,
            Some(&source),
            None,
        )
        .await
        .expect("sealed");
    assert!(
        matches!(plan.omitted_origins.as_slice(), [ContextOrigin::History(a), ContextOrigin::History(b)] if a=="entry-0" && b=="entry-1")
    );
    assert!(
        matches!(plan.origins.as_slice(), [ContextOrigin::History(_), ContextOrigin::TransformedTool(id), ContextOrigin::HostContinuation, ContextOrigin::BudgetNotice] if id=="entry-3")
    );
    assert!(matches!(&plan.messages[1], Message::Tool {result} if result.content=="filtered"));
    let items = [SubmissionItem {
        id: "dispatch".into(),
        enqueue_sequence: 0,
        kind: SubmissionKind::UserTurn,
        text: "continue".into(),
        attachments: Vec::new(),
    }];
    let mut prepared = agent
        .prepare_session_turn(&items, history, 8000)
        .await
        .expect("turn");
    assert!(
        prepared
            .initial_plan
            .messages
            .iter()
            .any(|m| matches!(m, Message::System { .. }))
    );
    assert!(
        prepared
            .initial_plan
            .messages
            .iter()
            .any(|m| matches!(m, Message::User { content } if content == "continue"))
    );
    let expected = plan.messages.clone();
    prepared.initial_plan = plan;
    let (events, _rx) = mpsc::unbounded_channel();
    let (result, _) = agent
        .run_prepared_session_turn(prepared, events, None, None, None)
        .await;
    assert_eq!(result.expect("dispatch"), "done");
    let captured = captured.lock().expect("provider capture");
    assert_eq!(captured.len(), 1);
    assert_eq!(captured[0].messages, expected);
}

#[tokio::test]
async fn disabling_reasoning_replay_preserves_verified_assistant_origin() {
    use talos_core::message::{AssistantReasoning, ReasoningBlock};
    let mut agent = budget_test_agent();
    agent.replay_reasoning = false;
    let history = vec![Message::Assistant {
        content: "answer".into(),
        tool_calls: Vec::new(),
        reasoning: Some(AssistantReasoning {
            provider: "fixture".into(),
            model: "fixture".into(),
            blocks: vec![ReasoningBlock::Thinking {
                text: "internal".into(),
                signature: None,
            }],
        }),
    }];
    let source = crate::compaction::HistorySource::bind(1, 2, &history, vec!["original".into()])
        .expect("source");
    let plan = agent
        .seal_provider_request_plan(
            &HookContext::new(TurnId::new(), PathBuf::from("/tmp")),
            &history,
            &[],
            &mut vec![],
            None,
            &PrivateTokens::default(),
            None,
            Some(&source),
            None,
        )
        .await
        .expect("plan");
    assert!(
        matches!(plan.origins.as_slice(), [ContextOrigin::ReasoningRemoved(id)] if id == "original")
    );
    assert!(
        matches!(plan.messages.as_slice(), [Message::Assistant { reasoning: None, content, .. }] if content == "answer")
    );
}

#[test]
fn inline_images_keep_order_and_entire_user_text() {
    let image = ContentPart::Image {
        path: "local.png".into(),
        mime: "image/png".into(),
        byte_count: 7,
        content_digest: talos_core::message::ContentDigest::default(),
    };
    let text = |s: &str| ContentPart::Text { text: s.into() };
    let submitted = talos_core::submission::StructuredSubmission::user_turn(
        1,
        "看".into(),
        vec![image.clone(), text("这"), image.clone(), text("两张")],
    );
    let messages = Agent::structured_session_inputs(&submitted.items);
    assert_eq!(notebook_text(&messages), ["看", "这", "两张"]);
    assert_eq!(
        messages,
        [Message::Multimodal {
            parts: vec![text("看"), image.clone(), text("这"), image, text("两张")]
        }]
    );
}

#[test]
fn notebook_evidence_preserves_user_runs_excludes_role_context_and_is_bounded() {
    let input = vec![
        Message::System {
            content: "hidden".into(),
            cache_markers: vec![],
        },
        Message::Context {
            content: "host".into(),
        },
        Message::Assistant {
            content: "guess".into(),
            tool_calls: vec![],
            reasoning: None,
        },
        Message::User {
            content: "user".into(),
        },
        Message::Multimodal {
            parts: vec![
                ContentPart::Text {
                    text: "before".into(),
                },
                ContentPart::Text {
                    text: "after".into(),
                },
            ],
        },
    ];
    assert_eq!(notebook_text(&input), ["user", "before", "after"]);
    assert!(
        notebook_text(&[Message::User {
            content: "x".repeat(65537)
        }])
        .is_empty()
    );
}

#[test]
fn recovery_ranks_savings_before_age_and_counts_only_actual_omissions() {
    use talos_core::message::{AssistantReasoning, ReasoningBlock};
    let agent = budget_test_agent();
    for protected in [true, false] {
        for tiny_first in [true, false] {
            let mut raw = vec![Message::User {
                content: "one task".into(),
            }];
            for i in 0..84 {
                let tiny = if tiny_first { i < 64 } else { i >= 20 };
                let mut pair =
                    tool_exchange(&format!("r{i}"), &"x".repeat(if tiny { 2 } else { 4000 }));
                if tiny
                    && protected
                    && let Message::Assistant { reasoning, .. } = &mut pair[0]
                {
                    *reasoning = Some(AssistantReasoning {
                        provider: "fixture".into(),
                        model: "fixture".into(),
                        blocks: vec![ReasoningBlock::Plain {
                            text: "internal".into(),
                        }],
                    });
                }
                raw.extend(pair);
            }
            let limit = agent.estimate_provider_request_tokens(&raw, &[]) + 500;
            raw.extend(tool_exchange("latest", &"y".repeat(16_000)));
            let mut plan = budget_plan(&agent, raw.clone());
            agent
                .recover_request_budget(&mut plan, Some(limit))
                .expect("enough safe savings");
            assert_eq!(plan.omitted_tool_exchanges, 4);
            assert_eq!(plan.omitted_messages, 8);
            assert_eq!(
                plan.estimated_tokens,
                agent.estimate_provider_request_tokens(&plan.messages, &[])
            );
            assert!(plan.estimated_tokens <= limit);
            let start = if tiny_first { 129 } else { 1 };
            raw.drain(start..start + 8);
            assert_eq!(plan.messages[..plan.messages.len() - 1], raw);
        }
    }
}

#[tokio::test]
async fn single_turn_binding_refreshes_the_byte_budget_atomically() {
    use crate::compaction::HistorySource;
    let mut raw = vec![Message::User {
        content: "one task".into(),
    }];
    let mut live = HistorySource::bind(1, 1, &raw, vec!["input".into()]).expect("initial binding");
    for i in 0..36 {
        raw.extend(tool_exchange(&format!("r{i}"), &"x".repeat(60_000)));
    }
    assert!(serde_json::to_vec(&raw).expect("serialized").len() > 2 * 1024 * 1024);
    assert!(live.bind_continuation(&raw, 1).await);
    let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(30);
    let recovered = HistorySource::bind_recovered_until(1, raw.len() as u64, &raw, None, deadline)
        .await
        .expect("recovered");
    let last = raw.len() - 1;
    assert!(live.same_entry(&recovered, last));
    let previous = live.deadline();
    let mut changed = raw.clone();
    changed[1] = Message::User {
        content: "changed".into(),
    };
    {
        let pending = live.bind_continuation_until(&changed, 1, deadline);
        tokio::pin!(pending);
        tokio::select! {biased;
            _ = &mut pending => panic!("yield before the second batch"),
            _ = std::future::ready(()) => {}
        }
    }
    assert!(live.same_entry(&recovered, 1));
    changed.push(Message::User {
        content: "x".repeat(2 * 1024 * 1024),
    });
    assert!(!live.bind_continuation_until(&changed, 1, deadline).await);
    assert_eq!(live.deadline(), previous);
    assert!(live.same_entry(&recovered, 1));
    assert!(live.same_entry(&recovered, last));
}

#[test]
fn recovery_refuses_more_than_sixty_four_omissions_without_partial_mutation() {
    let agent = budget_test_agent();
    let raw: Vec<_> = (0..66)
        .flat_map(|i| tool_exchange(&format!("old-{i}"), &"x".repeat(4000)))
        .collect();
    let mut plan = budget_plan(&agent, raw.clone());
    assert!(agent.recover_request_budget(&mut plan, Some(2000)).is_err());
    assert_eq!(plan.messages, raw);
    assert_eq!(plan.omitted_tool_exchanges, 0);
}
