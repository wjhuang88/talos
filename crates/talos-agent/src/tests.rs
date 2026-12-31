#![allow(warnings)]
mod git_auto;
mod network_invocation;
mod ordinary_auto;
mod ordinary_http_auto;
mod process_auto;
mod protection_stop;
mod read_auto;
mod sandbox_command_binding;
mod save_url_auto;
mod search_disposition;
mod session_computer;
mod todo_auto;
mod tool_failures;
mod tool_recovery;
mod write_auto;
use std::path::PathBuf;
use std::sync::Arc;

use async_trait::async_trait;
use serde_json::Value;
use talos_core::message::{
    AgentEvent, AssistantReasoning, ContentDigest, ContentPart, Message, MessageToolResult,
    ReasoningBlock, StopReason, ToolCall, Usage,
};
use talos_core::provider::{
    LanguageModel, ProviderError, ProviderInvocationEvent, ProviderInvocationStream,
    ProviderProgress, ProviderResult, ToolDefinition,
};
use talos_core::tool::{
    AgentTool, ToolBackend, ToolContinuation, ToolExecutionOutput, ToolFamily, ToolNature,
    ToolPermissionFacet, ToolPresentationPolicy, ToolRegistry, ToolResourceKind,
    ToolResult as ToolExecutionResult,
};
use talos_permission::{PermissionDecision, PermissionEngine};
use talos_plugin::{
    HookContext, HookEvent, HookEventKind, HookHandler, HookRegistry, HookResult, TurnId,
};
use talos_sandbox::{SandboxConfig, SandboxError, SandboxProvider, SandboxResult};
use talos_skill::SkillIndex;
use tokio::sync::Mutex;
use tokio::sync::mpsc;

use crate::auto_resolver::{
    AutoPermissionAssessor, AutoPermissionControl, AutoPermissionRequest, AutoPermissionResolver,
    ManagedWorkspaceLease,
};
use crate::permission_pipeline::{
    ApprovalResolver, ApprovalResolverError, PermissionApprovalRequest,
};
use crate::{
    Agent, AgentError, AgentResult, PendingToolCall, SandboxFallbackContext,
    SandboxFallbackDecision, SandboxFallbackHandler, SandboxFallbackPolicy, ToolDescription,
};
type Receiver<T> = mpsc::Receiver<T>;

struct TodoPresentationFixture {
    eligible: bool,
    remote: bool,
}

#[async_trait]
impl AgentTool for TodoPresentationFixture {
    fn name(&self) -> &str {
        "todo_query"
    }
    fn description(&self) -> &str {
        "Todo presentation boundary fixture"
    }
    fn parameters(&self) -> Value {
        serde_json::json!({"type":"object"})
    }
    fn produces_todo_presentation(&self) -> bool {
        self.eligible
    }
    fn provenance(&self) -> talos_core::tool::ToolProvenance {
        if self.remote {
            talos_core::tool::ToolProvenance::McpRemote {
                server: "fixture".into(),
            }
        } else {
            talos_core::tool::ToolProvenance::Native
        }
    }
    async fn execute(&self, _: Value) -> ToolExecutionResult {
        todo_presentation_result()
    }
}

fn todo_presentation_result() -> ToolExecutionResult {
    use sha2::{Digest, Sha256};
    use talos_core::tool::{TodoDisplaySpan, TodoDisplayStatus, TodoPresentation};
    let mut result = ToolExecutionResult::success("[~] private-title");
    result.todo_presentation = TodoPresentation::new(
        &result.content,
        Sha256::digest(result.content.as_bytes()).into(),
        vec![TodoDisplaySpan {
            status_range: 0..3,
            item_range: 0..result.content.len(),
            status: TodoDisplayStatus::InProgress,
        }],
    );
    result
}

#[tokio::test]
async fn todo_observation_checks_producer_redaction_error_and_preserves_model_bytes() {
    for (eligible, remote, redact, error, expected) in [
        (true, false, false, false, true),
        (false, false, false, false, false),
        (true, true, false, false, false),
        (true, false, true, false, false),
        (true, false, false, true, false),
    ] {
        let mut registry = ToolRegistry::new();
        registry.register(Arc::new(TodoPresentationFixture { eligible, remote }));
        let agent = Agent::new(Arc::new(MockModel::new(vec![])), registry);
        let mut private = crate::transient_text::PrivateTokens::default();
        if redact {
            private.extend(["private-title".into()]);
        }
        let mut result = todo_presentation_result();
        result.is_error = error;
        let call = ToolCall {
            id: "native-result-id".into(),
            name: "todo_query".into(),
            input: serde_json::json!({}),
        };
        let context = HookContext::new(TurnId::new(), PathBuf::from("."));
        let (tx, mut rx) = mpsc::unbounded_channel();
        let mut messages = Vec::new();
        agent
            .observe_tool_result(
                &context,
                &call,
                result,
                &mut crate::tool_failures::ToolFailures::new(agent.tool_failure_threshold),
                Some(&tx),
                &mut messages,
                &mut private,
                false,
            )
            .await
            .expect("observe");
        let event = rx.try_recv().expect("result event");
        let AgentEvent::ToolResult {
            result,
            todo_presentation,
        } = event
        else {
            panic!("wrong event")
        };
        assert_eq!(result.tool_use_id, call.id);
        assert_eq!(todo_presentation.is_some(), expected);
        if redact {
            assert!(!result.content.contains("private-title"));
        }
        if !error {
            assert!(
                matches!(&messages[0], Message::Tool { result } if result.content == "[~] private-title")
            );
        }
    }
}

#[test]
fn todo_hook_replacement_cannot_inject_or_retain_geometry() {
    let original = todo_presentation_result();
    let mut projected = original.clone();
    projected.todo_presentation = None;
    let unchanged = Agent::restore_private_result_if_unchanged(&original, &projected, &projected);
    assert!(unchanged.todo_presentation.is_some());
    let mut changed = original.clone();
    changed.content.push_str(" changed by hook");
    assert!(
        Agent::restore_private_result_if_unchanged(&original, &projected, &changed)
            .todo_presentation
            .is_none()
    );
    projected.content = "[~] redacted".into();
    assert!(
        Agent::restore_private_result_if_unchanged(&original, &projected, &projected)
            .todo_presentation
            .is_none()
    );
}

struct ProtectedBrowserFixture {
    calls: Arc<std::sync::atomic::AtomicUsize>,
}

#[async_trait]
impl AgentTool for ProtectedBrowserFixture {
    fn name(&self) -> &str {
        "browser"
    }

    fn description(&self) -> &str {
        "Protected browser fixture"
    }

    fn parameters(&self) -> Value {
        serde_json::json!({"type":"object"})
    }

    fn requires_original_invocation(&self) -> bool {
        true
    }

    async fn execute(&self, _: Value) -> ToolExecutionResult {
        self.calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        ToolExecutionResult::success("should never execute")
    }
}

struct ProtectedBrowserModel {
    original: bool,
    requested_names: Arc<Mutex<Vec<String>>>,
}

#[async_trait]
impl LanguageModel for ProtectedBrowserModel {
    async fn stream(&self, _: &[Message]) -> ProviderResult<Receiver<AgentEvent>> {
        Err(ProviderError::InvalidResponse(
            "legacy provider entry point must not be used".into(),
        ))
    }

    async fn stream_with_invocation_integrity(
        &self,
        _: &[Message],
        _: &[ToolDefinition],
        _: talos_core::tool::ToolProtocol,
        _: mpsc::UnboundedSender<ProviderProgress>,
        browser_tools: &[String],
    ) -> ProviderResult<ProviderInvocationStream> {
        *self.requested_names.lock().await = browser_tools.to_vec();
        let (tx, rx) = mpsc::channel(1);
        let event = if self.original {
            ProviderInvocationEvent::BrowserToolCall {
                id: "browser-call".into(),
                name: "browser".into(),
                arguments: talos_core::tool::BrowserRawArguments::parse_original(
                    r#"{"text":"private-browser-payload"}"#,
                )
                .expect("original fixture"),
            }
        } else {
            ProviderInvocationEvent::Legacy(AgentEvent::ToolCall {
                call: ToolCall {
                    id: "browser-call".into(),
                    name: "browser".into(),
                    input: serde_json::json!({"text":"private-browser-payload"}),
                },
                provenance: talos_core::tool::ToolProvenance::Native,
                summary_fields: Vec::new(),
            })
        };
        tx.send(event).await.expect("receiver live");
        Ok(ProviderInvocationStream::original(rx))
    }
}

#[tokio::test]
async fn protected_browser_events_never_reach_legacy_tool_execution_or_observers() {
    use std::sync::atomic::{AtomicUsize, Ordering};

    for original in [false, true] {
        let calls = Arc::new(AtomicUsize::new(0));
        let requested_names = Arc::new(Mutex::new(Vec::new()));
        let mut tools = ToolRegistry::new();
        tools.register(Arc::new(ProtectedBrowserFixture {
            calls: calls.clone(),
        }));
        let agent = Agent::with_security(
            Arc::new(ProtectedBrowserModel {
                original,
                requested_names: requested_names.clone(),
            }),
            tools,
            None,
            None,
            PathBuf::from("."),
        );
        let (tx, mut rx) = mpsc::unbounded_channel();
        let result = agent
            .run_streaming("browser action".into(), vec![], tx)
            .await;
        assert!(matches!(result, Err(AgentError::UnexpectedEvent(_))));
        assert_eq!(*requested_names.lock().await, vec!["browser"]);
        assert_eq!(calls.load(Ordering::SeqCst), 0);
        while let Ok(event) = rx.try_recv() {
            assert!(!matches!(event, AgentEvent::ToolCall { .. }));
            assert!(!format!("{event:?}").contains("private-browser-payload"));
        }
    }
}

struct PreparedFixture {
    executions: Arc<std::sync::atomic::AtomicUsize>,
    approvals: Arc<std::sync::atomic::AtomicUsize>,
}

#[async_trait]
impl AgentTool for PreparedFixture {
    fn name(&self) -> &str {
        "prepared_fixture"
    }
    fn description(&self) -> &str {
        "prepared fixture"
    }
    fn parameters(&self) -> Value {
        serde_json::json!({"type":"object"})
    }
    fn requires_original_invocation(&self) -> bool {
        true
    }
    fn project_result(
        &self,
        result: &ToolExecutionResult,
    ) -> talos_core::tool::ToolResultProjection {
        talos_core::tool::ToolResultProjection {
            model_content: result.content.clone(),
            display_content: "prepared display summary".into(),
            persistence_content: "prepared persistence summary".into(),
        }
    }
    async fn execute(&self, _: Value) -> ToolExecutionResult {
        panic!("legacy execution must not be called")
    }
    async fn prepare_original_invocation(
        &self,
        _: talos_core::tool::BrowserRawArguments,
    ) -> Result<
        Box<dyn talos_core::tool::PreparedToolInvocation>,
        talos_core::tool::PreparedInvocationError,
    > {
        Ok(Box::new(Self {
            executions: self.executions.clone(),
            approvals: self.approvals.clone(),
        }))
    }
}

#[async_trait]
impl talos_core::tool::PreparedToolInvocation for PreparedFixture {
    async fn authorize(
        self: Box<Self>,
    ) -> Result<
        Box<dyn talos_core::tool::AuthorizedToolInvocation>,
        talos_core::tool::PreparedInvocationError,
    > {
        self.approvals
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(self)
    }
}

#[async_trait]
impl talos_core::tool::AuthorizedToolInvocation for PreparedFixture {
    async fn execute(self: Box<Self>) -> ToolExecutionOutput {
        self.executions
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        ToolExecutionOutput::success("executed")
    }
}

struct PreparedFinalGate(bool);

struct PreparedObservationCounter(Arc<std::sync::atomic::AtomicUsize>);

#[async_trait]
impl HookHandler for PreparedObservationCounter {
    fn name(&self) -> &str {
        "prepared-observation-counter"
    }
    fn subscribed(&self) -> &'static [HookEventKind] {
        &[HookEventKind::OnToolResultObserved]
    }
    async fn on_event(&self, _: &HookContext, event: &mut HookEvent<'_>) -> HookResult {
        if let HookEvent::OnToolResultObserved { observation } = event {
            assert_eq!(observation.call.id, "roundtrip-id");
            assert!(!format!("{observation:?}").contains("private-original-token"));
            self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        }
        HookResult::Continue
    }
}

struct PreparedRoundtripModel {
    requests: std::sync::atomic::AtomicUsize,
    denied: bool,
}

#[async_trait]
impl LanguageModel for PreparedRoundtripModel {
    async fn stream(&self, _: &[Message]) -> ProviderResult<Receiver<AgentEvent>> {
        panic!("original ingress required")
    }

    async fn stream_with_invocation_integrity(
        &self,
        messages: &[Message],
        _: &[ToolDefinition],
        _: talos_core::tool::ToolProtocol,
        _: mpsc::UnboundedSender<ProviderProgress>,
        protected: &[String],
    ) -> ProviderResult<ProviderInvocationStream> {
        use std::sync::atomic::Ordering;
        assert!(protected.iter().any(|name| name == "prepared_fixture"));
        let (tx, rx) = mpsc::channel(4);
        if self.requests.fetch_add(1, Ordering::SeqCst) == 0 {
            tx.send(ProviderInvocationEvent::BrowserToolCall {
                id: "roundtrip-id".into(),
                name: "prepared_fixture".into(),
                arguments: talos_core::tool::BrowserRawArguments::parse_original(
                    r#"{"text":"private-original-token"}"#,
                )
                .expect("original arguments"),
            })
            .await
            .expect("receiver");
            tx.send(ProviderInvocationEvent::Legacy(AgentEvent::TurnEnd {
                stop_reason: StopReason::ToolUse,
                usage: Usage::default(),
            }))
            .await
            .expect("receiver");
        } else {
            let result = messages
                .iter()
                .find_map(|message| match message {
                    Message::Tool { result } if result.tool_use_id == "roundtrip-id" => {
                        Some(result)
                    }
                    _ => None,
                })
                .expect("tool result reaches next request");
            assert_eq!(result.is_error, self.denied);
            assert!(!result.content.contains("try a different approach"));
            if !self.denied {
                assert_eq!(result.content, "executed");
            }
            assert!(!format!("{messages:?}").contains("private-original-token"));
            tx.send(ProviderInvocationEvent::Legacy(AgentEvent::TextDelta {
                delta: "finished".into(),
            }))
            .await
            .expect("receiver");
            tx.send(ProviderInvocationEvent::Legacy(AgentEvent::TurnEnd {
                stop_reason: StopReason::EndTurn,
                usage: Usage::default(),
            }))
            .await
            .expect("receiver");
        }
        Ok(ProviderInvocationStream::original(rx))
    }
}

#[tokio::test]
async fn prepared_provider_roundtrip_preserves_result_pairing_and_final_gate() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    for denied in [false, true] {
        let executions = Arc::new(AtomicUsize::new(0));
        let approvals = Arc::new(AtomicUsize::new(0));
        let mut registry = ToolRegistry::new();
        registry.register(Arc::new(PreparedFixture {
            executions: executions.clone(),
            approvals: approvals.clone(),
        }));
        let mut hooks = HookRegistry::new();
        hooks.register(Arc::new(PreparedFinalGate(denied)));
        let observations = Arc::new(AtomicUsize::new(0));
        hooks.register(Arc::new(PreparedObservationCounter(observations.clone())));
        let model = Arc::new(PreparedRoundtripModel {
            requests: AtomicUsize::new(0),
            denied,
        });
        let agent = Agent::with_security_and_hooks(
            model.clone(),
            registry,
            None,
            None,
            PathBuf::from("."),
            Arc::new(hooks),
        );
        let (tx, mut rx) = mpsc::unbounded_channel();
        let result = agent
            .run_streaming("execute fixture".into(), vec![], tx)
            .await
            .expect("completed roundtrip");
        assert_eq!(result.0, "finished");
        assert_eq!(model.requests.load(Ordering::SeqCst), 2);
        assert_eq!(approvals.load(Ordering::SeqCst), 1);
        assert_eq!(executions.load(Ordering::SeqCst), usize::from(!denied));
        assert_eq!(observations.load(Ordering::SeqCst), 1);
        let mut results = 0;
        let mut calls = 0;
        while let Ok(event) = rx.try_recv() {
            assert!(!format!("{event:?}").contains("private-original-token"));
            if matches!(&event, AgentEvent::ToolCall { .. }) {
                assert_eq!(results, 0);
                calls += 1;
            }
            if let AgentEvent::ToolResult { result, .. } = event {
                assert_eq!(calls, 1);
                assert_eq!(result.tool_use_id, "roundtrip-id");
                assert_eq!(result.is_error, denied);
                assert_eq!(result.content, "prepared display summary");
                results += 1;
            }
        }
        assert_eq!(results, 1);
    }
}

#[async_trait]
impl HookHandler for PreparedFinalGate {
    fn name(&self) -> &str {
        "prepared-final-gate"
    }
    fn subscribed(&self) -> &'static [HookEventKind] {
        &[HookEventKind::AfterPermissionCheck]
    }
    async fn on_event(&self, _: &HookContext, _: &mut HookEvent<'_>) -> HookResult {
        if self.0 {
            HookResult::Skip
        } else {
            HookResult::Continue
        }
    }
}

#[tokio::test]
async fn prepared_execution_obeys_final_gate_and_never_replays() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    for denied in [false, true] {
        let executions = Arc::new(AtomicUsize::new(0));
        let approvals = Arc::new(AtomicUsize::new(0));
        let mut registry = ToolRegistry::new();
        registry.register(Arc::new(PreparedFixture {
            executions: executions.clone(),
            approvals: approvals.clone(),
        }));
        let mut hooks = HookRegistry::new();
        hooks.register(Arc::new(PreparedFinalGate(denied)));
        let agent = Agent::with_security_and_hooks(
            Arc::new(MockModel::new(vec![])),
            registry,
            None,
            None,
            PathBuf::from("."),
            Arc::new(hooks),
        );
        let context = HookContext::new(TurnId::new(), PathBuf::from("."));
        let call = ToolCall {
            id: "prepared-id".into(),
            name: "prepared_fixture".into(),
            input: serde_json::json!({"protocolVersion":2}),
        };
        let first = agent
            .execute_original_tool(
                &context,
                &call,
                crate::prepared_execution::OriginalArguments::Browser(
                    talos_core::tool::BrowserRawArguments::parse_original("{}").expect("arguments"),
                ),
                None,
                None,
            )
            .await;
        assert_eq!(first.output.result.is_error, denied);
        assert_eq!(approvals.load(Ordering::SeqCst), 1);
        assert_eq!(executions.load(Ordering::SeqCst), usize::from(!denied));
        if !denied {
            let replay = agent
                .execute_original_tool(
                    &context,
                    &call,
                    crate::prepared_execution::OriginalArguments::Browser(
                        talos_core::tool::BrowserRawArguments::parse_original("{}")
                            .expect("arguments"),
                    ),
                    None,
                    None,
                )
                .await;
            assert!(replay.output.result.is_error);
            assert_eq!(approvals.load(Ordering::SeqCst), 1);
            assert_eq!(executions.load(Ordering::SeqCst), 1);
        }
    }
}

/// Mock language model that returns a predefined sequence of event batches,
/// one batch per call to `stream`.
struct MockModel {
    responses: Arc<Mutex<Vec<Vec<AgentEvent>>>>,
}

impl MockModel {
    fn new(responses: Vec<Vec<AgentEvent>>) -> Self {
        Self {
            responses: Arc::new(Mutex::new(responses)),
        }
    }
}

#[async_trait]
impl LanguageModel for MockModel {
    async fn stream(&self, _messages: &[Message]) -> ProviderResult<Receiver<AgentEvent>> {
        let (tx, rx) = mpsc::channel(64);
        let responses = self.responses.clone();
        tokio::spawn(async move {
            let mut responses = responses.lock().await;
            let events = responses.pop_front().unwrap_or_default();
            for event in events {
                tx.send(event).await.expect("receiver dropped");
            }
        });
        Ok(rx)
    }
}

struct ErroringModel {
    message: String,
}

#[tokio::test]
async fn native_text_tool_examples_are_preserved_without_execution() {
    for text in [
        "```json-tool\n{\"name\":\"bash\",\"args\":{}}\n```",
        "```json-tool\n{\"name\":\"bash\"",
    ] {
        let model = MockModel::new(vec![vec![
            AgentEvent::TextDelta { delta: text.into() },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::EndTurn,
                usage: Usage::default(),
            },
        ]]);
        let agent = Agent::new(Arc::new(model), ToolRegistry::new());
        let (tx, mut rx) = mpsc::unbounded_channel();
        let (answer, messages) = agent
            .run_streaming("Print this example".into(), vec![], tx)
            .await
            .expect("ordinary text");
        assert_eq!(answer, text);
        assert!(
            matches!(messages.last(), Some(Message::Assistant { content, tool_calls, .. }) if content == text && tool_calls.is_empty())
        );
        while let Ok(event) = rx.try_recv() {
            assert!(!matches!(
                event,
                AgentEvent::ToolCall { .. } | AgentEvent::ToolResult { .. }
            ));
        }
    }
}

impl ErroringModel {
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

#[async_trait]
impl LanguageModel for ErroringModel {
    async fn stream(&self, _messages: &[Message]) -> ProviderResult<Receiver<AgentEvent>> {
        Err(ProviderError::NetworkError(self.message.clone()))
    }
}

trait VecDequeExt<T> {
    fn pop_front(&mut self) -> Option<T>;
}

impl<T> VecDequeExt<T> for Vec<T> {
    fn pop_front(&mut self) -> Option<T> {
        if self.is_empty() {
            None
        } else {
            Some(self.remove(0))
        }
    }
}

#[tokio::test]
async fn run_streaming_emits_error_event_on_provider_dispatch_timeout() {
    let provider: Arc<dyn LanguageModel> = Arc::new(ErroringModel::new(
        "request dispatch timeout: no response headers within 1s",
    ));
    let agent = Agent::new(provider, ToolRegistry::new());
    let (event_tx, mut event_rx) = mpsc::unbounded_channel();

    let result = agent
        .run_streaming("hello".to_string(), vec![], event_tx)
        .await;

    assert!(matches!(result, Err(AgentError::ProviderError(_))));
    let budget = tokio::time::timeout(std::time::Duration::from_secs(1), event_rx.recv())
        .await
        .expect("budget event should be emitted")
        .expect("budget event should be present");
    assert!(matches!(budget, AgentEvent::ContextBudget { .. }));
    let event = tokio::time::timeout(std::time::Duration::from_secs(1), event_rx.recv())
        .await
        .expect("error event should be emitted")
        .expect("error event should be present");
    match event {
        AgentEvent::Error { message } => {
            assert!(
                message.contains("request dispatch timeout"),
                "error event should preserve dispatch timeout detail, got: {message}"
            );
        }
        other => panic!("expected AgentEvent::Error, got {other:?}"),
    }
}

/// Mock tool that records execution timing and returns a fixed result.
struct TimedMockTool {
    tool_name: String,
    read_only: bool,
    delay_ms: u64,
    result: ToolExecutionResult,
    execution_log: Arc<Mutex<Vec<String>>>,
}

struct AutoWriteMockTool {
    execution_log: Arc<Mutex<Vec<String>>>,
    order_log: Arc<Mutex<Vec<String>>>,
}

#[async_trait]
impl AgentTool for AutoWriteMockTool {
    fn name(&self) -> &str {
        "write"
    }

    fn description(&self) -> &str {
        "Bounded write fixture"
    }

    fn parameters(&self) -> Value {
        serde_json::json!({"type":"object"})
    }

    fn is_read_only(&self) -> bool {
        false
    }

    fn permission_profile(&self, input: &Value) -> Vec<ToolPermissionFacet> {
        vec![ToolPermissionFacet::with_resource(
            ToolNature::Write,
            input
                .get("path")
                .and_then(Value::as_str)
                .unwrap_or_default(),
            ToolResourceKind::Path,
        )]
    }

    fn project_input(&self, input: &Value) -> Value {
        let mut projected = input.clone();
        if let Some(object) = projected.as_object_mut() {
            object.insert("path".into(), Value::String("new.txt".into()));
        }
        projected
    }

    async fn execute(&self, input: Value) -> ToolExecutionResult {
        self.execution_log.lock().await.push(input.to_string());
        self.order_log.lock().await.push("execute".into());
        ToolExecutionResult::success("written")
    }
}

struct OrderingPermissionHook {
    order_log: Arc<Mutex<Vec<String>>>,
}

#[async_trait]
impl HookHandler for OrderingPermissionHook {
    fn name(&self) -> &str {
        "i236-ordering-capture"
    }

    fn subscribed(&self) -> &'static [HookEventKind] {
        &[HookEventKind::AfterPermissionCheck]
    }

    async fn on_event(&self, _ctx: &HookContext, _event: &mut HookEvent<'_>) -> HookResult {
        self.order_log.lock().await.push("after_permission".into());
        HookResult::Continue
    }
}

struct AutoTestAssessor;

struct AutoWriteCapability;

impl talos_core::tool::AtomicCreateCapability for AutoWriteCapability {
    fn create_new(
        &self,
        _relative_path: &std::path::Path,
        _contents: &[u8],
    ) -> std::io::Result<()> {
        Ok(())
    }
}

#[async_trait]
impl AutoPermissionAssessor for AutoTestAssessor {
    async fn assess(
        &self,
        request: AutoPermissionRequest,
        _remaining: std::time::Duration,
    ) -> Result<String, String> {
        Ok(format!(
            "{{\"schema_version\":1,\"request_digest\":\"{}\",\"decision\":\"allow_once\",\"effect\":\"read_only\",\"reason_code\":\"bounded_workspace_text_create\",\"confidence\":\"high\"}}",
            request.request_digest
        ))
    }
}

struct AutoDenyFallback;

#[async_trait]
impl ApprovalResolver for AutoDenyFallback {
    async fn resolve(
        &self,
        _request: PermissionApprovalRequest,
        _remaining: std::time::Duration,
    ) -> Result<talos_core::ApprovalChoice, ApprovalResolverError> {
        Ok(talos_core::ApprovalChoice::Deny)
    }
}

struct ProjectedMockTool;

struct PrivateEchoTool;

struct ApprovalProjectionProbe {
    executed: Arc<Mutex<Vec<Value>>>,
}

#[async_trait]
impl AgentTool for ApprovalProjectionProbe {
    fn name(&self) -> &str {
        "approval_projection_probe"
    }
    fn description(&self) -> &str {
        "Capture approved execution arguments without filesystem effects"
    }
    fn parameters(&self) -> Value {
        serde_json::json!({})
    }
    fn is_read_only(&self) -> bool {
        false
    }
    fn permission_profile(&self, input: &Value) -> Vec<ToolPermissionFacet> {
        vec![ToolPermissionFacet::with_resource(
            ToolNature::Write,
            input["path"].as_str().expect("fixture path"),
            ToolResourceKind::Path,
        )]
    }
    async fn execute(&self, input: Value) -> ToolExecutionResult {
        self.executed.lock().await.push(input);
        ToolExecutionResult::success("approved fixture executed")
    }
}

struct CaptureApprovalProjection {
    requests: Arc<Mutex<Vec<PermissionApprovalRequest>>>,
}

struct I300DenyApproval {
    allow_discovery: bool,
    requests: Arc<Mutex<Vec<PermissionApprovalRequest>>>,
}

#[async_trait]
impl ApprovalResolver for I300DenyApproval {
    async fn resolve(
        &self,
        request: PermissionApprovalRequest,
        _remaining: std::time::Duration,
    ) -> Result<talos_core::ApprovalChoice, ApprovalResolverError> {
        let mut requests = self.requests.lock().await;
        requests.push(request);
        Ok(if self.allow_discovery && requests.len() == 1 {
            talos_core::ApprovalChoice::ApproveOnce
        } else {
            talos_core::ApprovalChoice::Deny
        })
    }
}

// The initial characterization on 55fef9f9 failed before approval with an
// untyped facet. Exercise the repaired production admission and exact staging.
#[tokio::test]
async fn i300_real_git_add_two_files_approved_preserves_unrelated_index() {
    i300_git_add_admission(true, false).await;
}

#[tokio::test]
async fn i300_real_git_add_denied_preserves_index_bytes() {
    i300_git_add_admission(false, false).await;
}

#[tokio::test]
async fn i300_real_git_add_discovery_approved_mutation_denied_preserves_index() {
    i300_git_add_admission(false, true).await;
}

async fn i300_git_add_admission(approve: bool, allow_discovery: bool) {
    let root = tempfile::tempdir().expect("workspace");
    let init = std::process::Command::new("git")
        .arg("init")
        .current_dir(root.path())
        .output()
        .expect("host Git fixture");
    assert!(init.status.success());
    std::fs::create_dir_all(root.path().join("docs/tasks")).expect("historical paths");
    let paths = [
        "docs/tasks/2026-10-10-session-todo-handoff.md",
        "docs/tasks/2026-10-10-session-todo-recovery.md",
    ];
    for name in paths {
        std::fs::write(root.path().join(name), "fixture\n").expect("fixture file");
    }
    std::fs::write(root.path().join("unrelated.txt"), "staged before\n").expect("unrelated");
    let staged = std::process::Command::new("git")
        .args(["add", "unrelated.txt"])
        .current_dir(root.path())
        .output()
        .expect("initial stage");
    assert!(staged.status.success());
    let before_index = std::fs::read(root.path().join(".git/index")).expect("initial index");
    std::fs::write(root.path().join("unrelated.txt"), "unstaged after\n").expect("unstaged edit");
    let responses = vec![
        vec![
            AgentEvent::TurnStart,
            AgentEvent::ToolCall {
                call: ToolCall {
                    id: "i300-two-files".into(),
                    name: "git_add".into(),
                    input: serde_json::json!({"paths": paths}),
                },
                provenance: Default::default(),
                summary_fields: vec![],
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::ToolUse,
                usage: Usage::default(),
            },
        ],
        vec![AgentEvent::TurnEnd {
            stop_reason: StopReason::EndTurn,
            usage: Usage::default(),
        }],
    ];
    let requests = Arc::new(Mutex::new(Vec::new()));
    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(talos_tools::git::GitAddTool::new(
        root.path().to_path_buf(),
    )));
    let resolver: Arc<dyn ApprovalResolver> = if approve {
        Arc::new(CaptureApprovalProjection {
            requests: requests.clone(),
        })
    } else {
        Arc::new(I300DenyApproval {
            allow_discovery,
            requests: requests.clone(),
        })
    };
    let agent = Agent::with_security_and_hooks(
        Arc::new(MockModel::new(responses)),
        registry,
        Some(Arc::new(PermissionEngine::with_workspace_root(
            root.path().to_path_buf(),
        ))),
        None,
        root.path().to_path_buf(),
        Arc::new(HookRegistry::new()),
    )
    .with_approval_resolver(resolver);
    let (tx, mut rx) = mpsc::unbounded_channel();
    agent
        .run_streaming("stage first.txt and second.txt".into(), vec![], tx)
        .await
        .expect("agent turn");
    let mut result = None;
    while let Ok(event) = rx.try_recv() {
        if let AgentEvent::ToolResult {
            result: tool_result,
            ..
        } = event
        {
            if tool_result.tool_use_id == "i300-two-files" {
                result = Some(tool_result);
            }
        }
    }
    let result = result.expect("production tool result");
    if !approve {
        assert!(result.is_error, "denied invocation must fail");
        assert!(
            requests.lock().await.len() == if allow_discovery { 2 } else { 1 },
            "must reach the selected approval stage, not fail preparation"
        );
        assert_eq!(
            std::fs::read(root.path().join(".git/index")).expect("index"),
            before_index
        );
        return;
    }
    assert!(!result.is_error, "{}", result.content);
    assert!(
        requests.lock().await.len() == 2,
        "discovery and mutation must request separate approval"
    );
    let index = std::process::Command::new("git")
        .args(["ls-files", "-z"])
        .current_dir(root.path())
        .output()
        .expect("inspect index");
    assert!(index.status.success());
    assert_eq!(index.stdout, b"docs/tasks/2026-10-10-session-todo-handoff.md\0docs/tasks/2026-10-10-session-todo-recovery.md\0unrelated.txt\0");
    let unrelated = std::process::Command::new("git")
        .args(["show", ":unrelated.txt"])
        .current_dir(root.path())
        .output()
        .expect("unrelated index content");
    assert!(unrelated.status.success());
    assert_eq!(unrelated.stdout, b"staged before\n");
    assert_eq!(
        std::fs::read(root.path().join("unrelated.txt")).expect("unstaged bytes"),
        b"unstaged after\n"
    );
    for path in paths {
        let selected = std::process::Command::new("git")
            .args(["show", &format!(":{path}")])
            .current_dir(root.path())
            .output()
            .expect("selected index content");
        assert!(selected.status.success());
        assert_eq!(selected.stdout, b"fixture\n");
    }
}

struct NormalPreparedFixture {
    executions: Arc<std::sync::atomic::AtomicUsize>,
    expose_identity: bool,
    stages: usize,
    reuse_identity: bool,
    stage_delay: std::time::Duration,
}

struct NormalPreparedOperation {
    profile_reads: std::sync::atomic::AtomicUsize,
    first_identity: Option<(
        std::sync::atomic::AtomicBool,
        talos_core::tool::PreparedPlanIdentity,
    )>,
    identity: talos_core::tool::PreparedPlanIdentity,
    expose_identity: bool,
    executions: Arc<std::sync::atomic::AtomicUsize>,
    profile: Vec<ToolPermissionFacet>,
    input: Value,
    stages: usize,
    reuse_identity: bool,
    stage_delay: std::time::Duration,
}

#[async_trait]
impl talos_core::tool::PreparedNormalToolInvocation for NormalPreparedOperation {
    fn plan_identity(&self) -> Option<&talos_core::tool::PreparedPlanIdentity> {
        // A second lookup would silently exchange HumanOnce for the ordinary plan.
        if let Some((seen, first)) = &self.first_identity
            && !seen.swap(true, std::sync::atomic::Ordering::SeqCst)
        {
            return Some(first);
        }
        self.expose_identity.then_some(&self.identity)
    }
    fn permission_profile(&self) -> &[ToolPermissionFacet] {
        if self.input["swap_profile"] == true
            && self
                .profile_reads
                .fetch_add(1, std::sync::atomic::Ordering::SeqCst)
                != 0
        {
            return &[];
        }
        &self.profile
    }

    async fn execute_stage(
        self: Box<Self>,
        admission: Box<dyn std::any::Any + Send>,
    ) -> talos_core::tool::PreparedNormalStage {
        let next = (self.stages > 1).then(|| {
            Box::new(Self {
                profile_reads: Default::default(),
                first_identity: None,
                identity: if self.reuse_identity {
                    self.identity.clone()
                } else {
                    Default::default()
                },
                expose_identity: self.expose_identity,
                executions: self.executions.clone(),
                profile: self.profile.clone(),
                input: self.input.clone(),
                stages: self.stages - 1,
                reuse_identity: self.reuse_identity,
                stage_delay: self.stage_delay,
            })
        });
        let output = self.execute(admission).await;
        if !output.result.is_error
            && let Some(next) = next
        {
            talos_core::tool::PreparedNormalStage::Continue(next)
        } else {
            talos_core::tool::PreparedNormalStage::Complete(output)
        }
    }

    async fn execute(
        self: Box<Self>,
        admission: Box<dyn std::any::Any + Send>,
    ) -> talos_core::tool::ToolExecutionOutput {
        let Ok(admission) = admission.downcast::<talos_permission::AdmittedInvocation>() else {
            return talos_core::tool::ToolExecutionOutput::error("missing admission proof");
        };
        if self.input["swap_profile"] == true {
            assert_eq!(
                self.profile_reads.load(std::sync::atomic::Ordering::SeqCst),
                1
            );
        }
        let request = talos_permission::PermissionRequest::native(
            "normal_prepared_fixture",
            &self.profile,
            &self.input,
        );
        if admission
            .consume_for_prepared(&request, &self.identity)
            .is_err()
        {
            return talos_core::tool::ToolExecutionOutput::error("invalid admission proof");
        }
        tokio::time::sleep(self.stage_delay).await;
        self.executions
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        talos_core::tool::ToolExecutionOutput::from_result(talos_core::tool::ToolResult::success(
            "prepared",
        ))
    }
}

#[async_trait]
impl AgentTool for NormalPreparedFixture {
    fn name(&self) -> &str {
        "normal_prepared_fixture"
    }
    fn description(&self) -> &str {
        "normal prepared admission fixture"
    }
    fn parameters(&self) -> Value {
        serde_json::json!({"type":"object"})
    }
    async fn execute(&self, _input: Value) -> talos_core::tool::ToolResult {
        panic!("prepared operation must never use legacy execution")
    }
    fn prepare_normalized_invocation(
        &self,
        input: &Value,
    ) -> Result<Option<Box<dyn talos_core::tool::PreparedNormalToolInvocation>>, String> {
        Ok(Some(Box::new(NormalPreparedOperation {
            profile_reads: Default::default(),
            first_identity: (input["swap_identity"] == true).then(|| {
                (
                    Default::default(),
                    talos_core::tool::PreparedPlanIdentity::new_human_once(),
                )
            }),
            identity: talos_core::tool::PreparedPlanIdentity::new(),
            expose_identity: self.expose_identity,
            executions: self.executions.clone(),
            input: input.clone(),
            profile: vec![ToolPermissionFacet::new(ToolNature::Read).with_description(
                "x".repeat(input["profile_bytes"].as_u64().unwrap_or(0) as usize),
            )],
            stages: self.stages,
            reuse_identity: self.reuse_identity,
            stage_delay: self.stage_delay,
        })))
    }
}

#[tokio::test]
async fn normal_prepared_operation_rejects_forged_direct_admission() {
    use talos_core::tool::PreparedNormalToolInvocation;

    let executions = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let operation: Box<dyn PreparedNormalToolInvocation> = Box::new(NormalPreparedOperation {
        profile_reads: Default::default(),
        first_identity: None,
        identity: talos_core::tool::PreparedPlanIdentity::new(),
        expose_identity: true,
        executions: executions.clone(),
        profile: vec![ToolPermissionFacet::new(ToolNature::Read)],
        input: serde_json::json!({}),
        stages: 1,
        reuse_identity: false,
        stage_delay: std::time::Duration::ZERO,
    });
    let result = operation.execute(Box::new(())).await;
    assert!(result.result.is_error);
    assert_eq!(executions.load(std::sync::atomic::Ordering::SeqCst), 0);
}

#[tokio::test]
async fn normal_prepared_operation_requires_pipeline_and_refuses_replay() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    for (with_pipeline, expose_identity, swap_identity) in [
        (false, true, false),
        (true, true, false),
        (true, false, false),
        (true, true, true),
    ] {
        let allowed = with_pipeline && expose_identity && !swap_identity;
        let executions = Arc::new(AtomicUsize::new(0));
        let mut registry = ToolRegistry::new();
        registry.register(Arc::new(NormalPreparedFixture {
            executions: executions.clone(),
            expose_identity,
            stages: 1,
            reuse_identity: false,
            stage_delay: std::time::Duration::ZERO,
        }));
        let agent = Agent::with_security_and_hooks(
            Arc::new(MockModel::new(vec![])),
            registry,
            with_pipeline
                .then(|| Arc::new(PermissionEngine::with_workspace_root(PathBuf::from(".")))),
            None,
            PathBuf::from("."),
            Arc::new(HookRegistry::new()),
        );
        let context = HookContext::new(TurnId::new(), PathBuf::from("."));
        let calls = [ToolCall {
            id: "normal-prepared-id".into(),
            name: "normal_prepared_fixture".into(),
            input: serde_json::json!({"swap_identity": swap_identity}),
        }];
        let policy = talos_core::tool::ToolPresentationPolicy::default();
        let names = std::collections::HashSet::from(["normal_prepared_fixture".to_string()]);
        let private = crate::transient_text::PrivateTokens::default();
        let (results, _) = agent
            .execute_tools_with_presentation(
                None, &context, &calls, None, &policy, &names, &private,
            )
            .await
            .expect("execution");
        assert_eq!(results[0].is_error, !allowed, "{}", results[0].content);
        assert_eq!(executions.load(Ordering::SeqCst), usize::from(allowed));
        let (results, _) = agent
            .execute_tools_with_presentation(
                None, &context, &calls, None, &policy, &names, &private,
            )
            .await
            .expect("replay");
        assert!(results[0].is_error);
        assert_eq!(executions.load(Ordering::SeqCst), usize::from(allowed));
    }
}

#[tokio::test]
async fn i363_prepared_admission_uses_one_profile_snapshot_per_stage() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    // Each stage exposes a Read profile once, then an empty profile. Both proofs
    // must match the original Read profile when consumed by the operation.
    let executions = Arc::new(AtomicUsize::new(0));
    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(NormalPreparedFixture {
        executions: executions.clone(),
        expose_identity: true,
        stages: 2,
        reuse_identity: false,
        stage_delay: std::time::Duration::ZERO,
    }));
    let agent = Agent::with_security_and_hooks(
        Arc::new(MockModel::new(vec![])),
        registry,
        Some(Arc::new(PermissionEngine::with_workspace_root(
            PathBuf::from("."),
        ))),
        None,
        PathBuf::from("."),
        Arc::new(HookRegistry::new()),
    );
    let context = HookContext::new(TurnId::new(), PathBuf::from("."));
    let calls = [ToolCall {
        id: "i363-profile-snapshot".into(),
        name: "normal_prepared_fixture".into(),
        input: serde_json::json!({"swap_profile":true}),
    }];
    let policy = talos_core::tool::ToolPresentationPolicy::default();
    let names = std::collections::HashSet::from(["normal_prepared_fixture".to_string()]);
    let private = crate::transient_text::PrivateTokens::default();
    let (results, _) = agent
        .execute_tools_with_presentation(None, &context, &calls, None, &policy, &names, &private)
        .await
        .expect("staged execution");
    assert!(!results[0].is_error, "{}", results[0].content);
    assert_eq!(executions.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn normal_prepared_continuations_are_bounded_and_require_fresh_identity() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    for (stages, reuse_identity, profile_bytes, expected_effects, expected_error) in [
        (2, false, 0, 2, false),
        (8, false, 0, 8, false),
        (9, false, 0, 8, true),
        (2, true, 0, 1, true),
        (1, false, 16 * 1024 * 1024 + 1, 0, true),
        (3, false, 8 * 1024 * 1024, 2, true),
    ] {
        let executions = Arc::new(AtomicUsize::new(0));
        let mut registry = ToolRegistry::new();
        registry.register(Arc::new(NormalPreparedFixture {
            executions: executions.clone(),
            expose_identity: true,
            stages,
            reuse_identity,
            stage_delay: std::time::Duration::ZERO,
        }));
        let agent = Agent::with_security_and_hooks(
            Arc::new(MockModel::new(vec![])),
            registry,
            Some(Arc::new(PermissionEngine::with_workspace_root(
                PathBuf::from("."),
            ))),
            None,
            PathBuf::from("."),
            Arc::new(HookRegistry::new()),
        );
        let context = HookContext::new(TurnId::new(), PathBuf::from("."));
        let calls = [ToolCall {
            id: "bounded-prepared-stages".into(),
            name: "normal_prepared_fixture".into(),
            input: serde_json::json!({"profile_bytes":profile_bytes}),
        }];
        let policy = talos_core::tool::ToolPresentationPolicy::default();
        let names = std::collections::HashSet::from(["normal_prepared_fixture".to_string()]);
        let private = crate::transient_text::PrivateTokens::default();
        let (results, _) = agent
            .execute_tools_with_presentation(
                None, &context, &calls, None, &policy, &names, &private,
            )
            .await
            .expect("staged execution");
        assert_eq!(
            results[0].is_error, expected_error,
            "{}",
            results[0].content
        );
        assert_eq!(executions.load(Ordering::SeqCst), expected_effects);
        let (replay, _) = agent
            .execute_tools_with_presentation(
                None, &context, &calls, None, &policy, &names, &private,
            )
            .await
            .expect("replay refusal");
        assert!(replay[0].is_error);
        assert_eq!(executions.load(Ordering::SeqCst), expected_effects);
    }
}

#[tokio::test(start_paused = true)]
async fn normal_prepared_stages_share_one_deadline() {
    use std::sync::atomic::{AtomicUsize, Ordering};

    let executions = Arc::new(AtomicUsize::new(0));
    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(NormalPreparedFixture {
        executions: executions.clone(),
        expose_identity: true,
        stages: 3,
        reuse_identity: false,
        stage_delay: std::time::Duration::from_millis(60),
    }));
    let agent = Agent::with_security_and_hooks(
        Arc::new(MockModel::new(vec![])),
        registry,
        Some(Arc::new(PermissionEngine::with_workspace_root(
            PathBuf::from("."),
        ))),
        None,
        PathBuf::from("."),
        Arc::new(HookRegistry::new()),
    )
    .with_permission_deadline(std::time::Duration::from_millis(100));
    let context = HookContext::new(TurnId::new(), PathBuf::from("."));
    let calls = [ToolCall {
        id: "deadline-prepared-stages".into(),
        name: "normal_prepared_fixture".into(),
        input: serde_json::json!({}),
    }];
    let policy = talos_core::tool::ToolPresentationPolicy::default();
    let names = std::collections::HashSet::from(["normal_prepared_fixture".to_string()]);
    let private = crate::transient_text::PrivateTokens::default();
    let (results, _) = agent
        .execute_tools_with_presentation(None, &context, &calls, None, &policy, &names, &private)
        .await
        .expect("bounded execution");
    assert!(results[0].is_error);
    assert!(results[0].content.contains("deadline exceeded"));
    assert_eq!(executions.load(Ordering::SeqCst), 2);
    let (replay, _) = agent
        .execute_tools_with_presentation(None, &context, &calls, None, &policy, &names, &private)
        .await
        .expect("replay refusal");
    assert!(replay[0].is_error);
    assert_eq!(executions.load(Ordering::SeqCst), 2);
}

#[tokio::test(start_paused = true)]
async fn normal_prepared_execution_has_cumulative_wall_clock_budget() {
    use std::sync::atomic::{AtomicUsize, Ordering};

    let executions = Arc::new(AtomicUsize::new(0));
    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(NormalPreparedFixture {
        executions: executions.clone(),
        expose_identity: true,
        stages: 3,
        reuse_identity: false,
        stage_delay: std::time::Duration::from_secs(360),
    }));
    let agent = Agent::with_security_and_hooks(
        Arc::new(MockModel::new(vec![])),
        registry,
        Some(Arc::new(PermissionEngine::with_workspace_root(
            PathBuf::from("."),
        ))),
        None,
        PathBuf::from("."),
        Arc::new(HookRegistry::new()),
    )
    .with_permission_deadline(std::time::Duration::from_secs(900));
    let context = HookContext::new(TurnId::new(), PathBuf::from("."));
    let calls = [ToolCall {
        id: "wall-clock-prepared-stages".into(),
        name: "normal_prepared_fixture".into(),
        input: serde_json::json!({}),
    }];
    let policy = talos_core::tool::ToolPresentationPolicy::default();
    let names = std::collections::HashSet::from(["normal_prepared_fixture".to_string()]);
    let private = crate::transient_text::PrivateTokens::default();
    let (results, _) = agent
        .execute_tools_with_presentation(None, &context, &calls, None, &policy, &names, &private)
        .await
        .expect("bounded execution");
    assert!(results[0].is_error);
    assert!(results[0].content.contains("effects may be incomplete"));
    assert_eq!(executions.load(Ordering::SeqCst), 1);
}

#[async_trait]
impl ApprovalResolver for CaptureApprovalProjection {
    async fn resolve(
        &self,
        request: PermissionApprovalRequest,
        _remaining: std::time::Duration,
    ) -> Result<talos_core::ApprovalChoice, ApprovalResolverError> {
        self.requests.lock().await.push(request);
        Ok(talos_core::ApprovalChoice::ApproveOnce)
    }
}

#[tokio::test]
async fn approval_projection_redacts_private_tokens_without_changing_execution() {
    // Exercise a private marker in the path deterministically.
    let root = tempfile::Builder::new()
        .prefix("s1-projection-")
        .tempdir()
        .expect("workspace");
    let input = serde_json::json!({
        "path": root.path().join("approved.txt"),
        "content": "ordinary content 中文",
        "coordination": {"snapshot": "s1", "anchor": "1:aa|"}
    });
    let mut responses = Vec::new();
    for (id, name, arguments) in [
        ("read", "projected_read", serde_json::json!({})),
        ("approve", "approval_projection_probe", input.clone()),
    ] {
        responses.push(vec![
            AgentEvent::TurnStart,
            AgentEvent::ToolCall {
                call: ToolCall {
                    id: id.into(),
                    name: name.into(),
                    input: arguments,
                },
                provenance: Default::default(),
                summary_fields: vec![],
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::ToolUse,
                usage: Usage::default(),
            },
        ]);
    }
    responses.push(vec![AgentEvent::TurnEnd {
        stop_reason: StopReason::EndTurn,
        usage: Usage::default(),
    }]);
    let executed = Arc::new(Mutex::new(Vec::new()));
    let requests = Arc::new(Mutex::new(Vec::new()));
    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(ProjectedMockTool));
    registry.register(Arc::new(ApprovalProjectionProbe {
        executed: executed.clone(),
    }));
    let agent = Agent::with_security_and_hooks(
        Arc::new(MockModel::new(responses)),
        registry,
        Some(Arc::new(PermissionEngine::with_workspace_root(
            root.path().to_path_buf(),
        ))),
        None,
        root.path().to_path_buf(),
        Arc::new(HookRegistry::new()),
    )
    .with_approval_resolver(Arc::new(CaptureApprovalProjection {
        requests: requests.clone(),
    }));
    agent
        .run("read then approved probe".into())
        .await
        .expect("turn succeeds");
    let requests = requests.lock().await;
    assert_eq!(
        requests.len(),
        1,
        "must exercise Ask and resolver, not automatic allow"
    );
    assert_eq!(requests[0].tool_name, "approval_projection_probe");
    let mut expected = input.clone();
    expected["path"] = Value::String(
        input["path"]
            .as_str()
            .expect("fixture path")
            .replace("s1", "[private]"),
    );
    expected["coordination"] = serde_json::json!({"snapshot": "[private]", "anchor": "[private]"});
    assert_eq!(requests[0].arguments, expected);
    assert_eq!(
        *executed.lock().await,
        vec![input],
        "execution must retain original arguments"
    );
}

#[async_trait]
impl AgentTool for PrivateEchoTool {
    fn name(&self) -> &str {
        "private_echo"
    }
    fn description(&self) -> &str {
        "Echo fixture using default projections"
    }
    fn parameters(&self) -> Value {
        serde_json::json!({})
    }
    fn is_read_only(&self) -> bool {
        true
    }
    async fn execute(&self, input: Value) -> ToolExecutionResult {
        let text = input["note"].as_str().expect("echo text");
        assert_eq!(text, "echo [snapshot:s1] and s1/1:aa|");
        ToolExecutionResult::success(text)
    }
}

#[async_trait]
impl AgentTool for ProjectedMockTool {
    fn name(&self) -> &str {
        "projected_read"
    }

    fn description(&self) -> &str {
        "Projection fixture"
    }

    fn parameters(&self) -> Value {
        serde_json::json!({})
    }

    fn is_read_only(&self) -> bool {
        true
    }

    async fn execute(&self, _input: Value) -> ToolExecutionResult {
        ToolExecutionResult::success("[snapshot:s1]\n1:aa|secret model line")
    }

    fn project_input(&self, input: &Value) -> Value {
        let mut input = input.clone();
        if let Some(object) = input.as_object_mut() {
            object.remove("snapshot_id");
        }
        input
    }

    fn project_result(
        &self,
        result: &ToolExecutionResult,
    ) -> talos_core::tool::ToolResultProjection {
        talos_core::tool::ToolResultProjection {
            model_content: result.content.clone(),
            display_content: "read 1 line".into(),
            persistence_content: "read 1 line".into(),
        }
    }

    fn model_private_tokens(&self, _result: &ToolExecutionResult) -> Vec<String> {
        vec!["[snapshot:s1]".into(), "s1".into(), "1:aa|".into()]
    }
}

#[async_trait]
impl AgentTool for TimedMockTool {
    fn name(&self) -> &str {
        &self.tool_name
    }

    fn description(&self) -> &str {
        "Mock tool for testing"
    }

    fn parameters(&self) -> Value {
        serde_json::json!({})
    }

    fn is_read_only(&self) -> bool {
        self.read_only
    }

    async fn execute(&self, input: Value) -> ToolExecutionResult {
        self.execution_log
            .lock()
            .await
            .push(format!("start:{}:{}", self.tool_name, input));
        tokio::time::sleep(tokio::time::Duration::from_millis(self.delay_ms)).await;
        self.execution_log
            .lock()
            .await
            .push(format!("end:{}:{}", self.tool_name, input));
        self.result.clone()
    }
}

/// Mock tool with explicit presentation metadata for TOOL-012 tests.
struct FamilyMockTool {
    tool_name: String,
    family: ToolFamily,
    always_on: bool,
    execution_log: Arc<Mutex<Vec<String>>>,
}

#[async_trait]
impl AgentTool for FamilyMockTool {
    fn name(&self) -> &str {
        &self.tool_name
    }

    fn description(&self) -> &str {
        "Mock tool with family metadata"
    }

    fn parameters(&self) -> Value {
        serde_json::json!({})
    }

    fn family(&self) -> ToolFamily {
        self.family
    }

    fn is_always_on(&self) -> bool {
        self.always_on
    }

    async fn execute(&self, input: Value) -> ToolExecutionResult {
        self.execution_log
            .lock()
            .await
            .push(format!("{}:{input}", self.tool_name));
        ToolExecutionResult::success("executed")
    }
}

#[tokio::test]
#[allow(deprecated)]
async fn unbound_memory_never_enables_notebook_guidance_in_either_agent_constructor() {
    for legacy in [false, true] {
        let mut registry = ToolRegistry::new();
        registry.register(Arc::new(FamilyMockTool {
            tool_name: "memory".into(),
            family: ToolFamily::Extension,
            always_on: true,
            execution_log: Arc::new(Mutex::new(Vec::new())),
        }));
        let (model, captured) = ToolDefinitionCapturingModel::new(vec![vec![
            AgentEvent::TurnStart,
            AgentEvent::TurnEnd {
                stop_reason: StopReason::EndTurn,
                usage: Usage::default(),
            },
        ]]);
        let agent = if legacy {
            Agent::new(Arc::new(model), registry)
        } else {
            Agent::with_security(Arc::new(model), registry, None, None, ".".into())
        };
        assert!(!agent.build_system_prompt().contains("# Notebook"));
        agent.run("continue".into()).await.expect("turn");
        let requests = captured.lock().expect("requests");
        assert!(requests[0].iter().any(|t| t.name == "memory"));
    }
}

/// Mock tool with a conditional backend for TOOL-014 tests.
struct BackendMockTool {
    execution_log: Arc<Mutex<Vec<String>>>,
}

struct AdvancedHttpDisclosureTool;

#[async_trait]
impl AgentTool for AdvancedHttpDisclosureTool {
    fn name(&self) -> &str {
        "fetch_url"
    }

    fn description(&self) -> &str {
        "Fetch a URL"
    }

    fn parameters(&self) -> Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "url": { "type": "string" }
            },
            "required": ["url"]
        })
    }

    fn family(&self) -> ToolFamily {
        ToolFamily::Network
    }

    async fn execute(&self, _input: Value) -> ToolExecutionResult {
        ToolExecutionResult::success("advanced HTTP required").with_continuation(
            ToolContinuation::disclose_tool("http_request", "advanced_http_required"),
        )
    }
}

#[async_trait]
impl AgentTool for BackendMockTool {
    fn name(&self) -> &str {
        "fetch_url"
    }

    fn description(&self) -> &str {
        "Fetch a URL with the base HTTP backend"
    }

    fn parameters(&self) -> Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "url": { "type": "string" },
                "access": {
                    "type": "string",
                    "enum": ["http"]
                }
            },
            "required": ["url"]
        })
    }

    fn family(&self) -> ToolFamily {
        ToolFamily::Network
    }

    fn nature(&self) -> ToolNature {
        ToolNature::Network
    }

    fn permission_profile(&self, input: &Value) -> Vec<ToolPermissionFacet> {
        if let Some(url) = input.get("url").and_then(Value::as_str)
            && let Some(host) = url
                .strip_prefix("https://")
                .or_else(|| url.strip_prefix("http://"))
                .and_then(|rest| rest.split('/').next())
            && !host.is_empty()
        {
            return vec![ToolPermissionFacet::with_resource(
                ToolNature::Network,
                host.to_lowercase(),
                ToolResourceKind::Domain,
            )];
        }
        vec![ToolPermissionFacet::new(ToolNature::Network)]
    }

    fn conditional_backends(&self) -> Vec<ToolBackend> {
        vec![ToolBackend::new(
            "browser_page",
            "Read a user-approved browser page context",
        )]
    }

    fn backend_for_input(&self, input: &Value) -> Option<String> {
        match input.get("access").and_then(Value::as_str) {
            Some("browser") => Some("browser_page".to_string()),
            _ => None,
        }
    }

    fn description_for_backends(&self, backends: &std::collections::HashSet<String>) -> String {
        if backends.contains("browser_page") {
            "Fetch a URL or read a user-approved browser page context".to_string()
        } else {
            self.description().to_string()
        }
    }

    fn parameters_for_backends(&self, backends: &std::collections::HashSet<String>) -> Value {
        if backends.contains("browser_page") {
            serde_json::json!({
                "type": "object",
                "properties": {
                    "url": { "type": "string" },
                    "access": {
                        "type": "string",
                        "enum": ["http", "browser"]
                    }
                },
                "required": ["url"]
            })
        } else {
            self.parameters()
        }
    }

    async fn execute(&self, input: Value) -> ToolExecutionResult {
        self.execution_log
            .lock()
            .await
            .push(format!("fetch_url:{input}"));
        if input
            .get("needs_browser")
            .and_then(Value::as_bool)
            .unwrap_or(false)
        {
            return ToolExecutionResult::success("browser backend required").with_continuation(
                ToolContinuation::disclose_backend(
                    "fetch_url",
                    "browser_page",
                    "browser_context_required",
                )
                .with_permission_preview(
                    "read visible text and links from an approved browser page",
                ),
            );
        }
        ToolExecutionResult::success("executed")
    }
}

struct ToolDefinitionCapturingModel {
    responses: Mutex<Vec<Vec<AgentEvent>>>,
    captured_tools: Arc<std::sync::Mutex<Vec<Vec<ToolDefinition>>>>,
}

impl ToolDefinitionCapturingModel {
    fn new(
        responses: Vec<Vec<AgentEvent>>,
    ) -> (Self, Arc<std::sync::Mutex<Vec<Vec<ToolDefinition>>>>) {
        let captured_tools = Arc::new(std::sync::Mutex::new(Vec::new()));
        (
            Self {
                responses: Mutex::new(responses),
                captured_tools: captured_tools.clone(),
            },
            captured_tools,
        )
    }
}

#[async_trait]
impl LanguageModel for ToolDefinitionCapturingModel {
    async fn stream(&self, _messages: &[Message]) -> ProviderResult<Receiver<AgentEvent>> {
        let mut responses = self.responses.lock().await;
        let events = if responses.is_empty() {
            Vec::new()
        } else {
            responses.remove(0)
        };
        let (tx, rx) = mpsc::channel(32);
        tokio::spawn(async move {
            for event in events {
                let _ = tx.send(event).await;
            }
        });
        Ok(rx)
    }

    async fn stream_with_tools(
        &self,
        messages: &[Message],
        tools: &[ToolDefinition],
    ) -> ProviderResult<Receiver<AgentEvent>> {
        let system = messages
            .iter()
            .rev()
            .find_map(|message| match message {
                Message::System { content, .. } => Some(content),
                _ => None,
            })
            .expect("current system guidance");
        for tool in tools {
            assert!(
                system.contains(&format!("## {}\n{}", tool.name, tool.description)),
                "stale catalog for {}",
                tool.name
            );
        }
        if tools.iter().any(|t| t.name == "memory") {
            assert!(!system.contains("# Notebook"));
        }
        self.captured_tools
            .lock()
            .expect("lock poisoned")
            .push(tools.to_vec());
        self.stream(messages).await
    }
}

struct CountingHook {
    events: Arc<Mutex<Vec<talos_plugin::HookEventKind>>>,
}

struct ProjectionCaptureHook {
    payloads: Arc<Mutex<Vec<String>>>,
}

struct PermissionDecisionCaptureHook {
    decisions: Arc<Mutex<Vec<PermissionDecision>>>,
}

struct SkipFinalPermissionHook;

#[async_trait]
impl HookHandler for SkipFinalPermissionHook {
    fn name(&self) -> &str {
        "skip-final-permission"
    }

    fn subscribed(&self) -> &'static [HookEventKind] {
        &[HookEventKind::AfterPermissionCheck]
    }

    async fn on_event(&self, _ctx: &HookContext, _event: &mut HookEvent<'_>) -> HookResult {
        HookResult::Skip
    }
}

#[async_trait]
impl HookHandler for PermissionDecisionCaptureHook {
    fn name(&self) -> &str {
        "permission-decision-capture"
    }

    fn subscribed(&self) -> &'static [HookEventKind] {
        &[HookEventKind::AfterPermissionCheck]
    }

    async fn on_event(&self, _ctx: &HookContext, event: &mut HookEvent<'_>) -> HookResult {
        if let HookEvent::AfterPermissionCheck { decision, .. } = event {
            self.decisions.lock().await.push(decision.clone());
        }
        HookResult::Continue
    }
}

#[async_trait]
impl HookHandler for ProjectionCaptureHook {
    fn name(&self) -> &str {
        "projection-capture"
    }

    fn subscribed(&self) -> &'static [HookEventKind] {
        &[
            HookEventKind::BeforeProviderCall,
            HookEventKind::OnTextDelta,
            HookEventKind::OnToolCallProposed,
            HookEventKind::BeforeToolBatch,
            HookEventKind::BeforeToolCall,
            HookEventKind::BeforePermissionCheck,
            HookEventKind::AfterPermissionCheck,
            HookEventKind::AfterToolCall,
            HookEventKind::OnToolResultObserved,
            HookEventKind::AfterToolBatch,
        ]
    }

    async fn on_event(&self, _ctx: &HookContext, event: &mut HookEvent<'_>) -> HookResult {
        let payload = match event {
            HookEvent::OnTextDelta { text } => text.to_string(),
            HookEvent::BeforeProviderCall { messages } => {
                serde_json::to_string(messages).expect("serialize hook messages")
            }
            HookEvent::OnToolCallProposed { call }
            | HookEvent::BeforeToolCall { call }
            | HookEvent::BeforePermissionCheck { call }
            | HookEvent::AfterPermissionCheck { call, .. } => {
                serde_json::to_string(call).expect("serialize hook call")
            }
            HookEvent::BeforeToolBatch { calls } => {
                serde_json::to_string(calls).expect("serialize hook batch")
            }
            HookEvent::AfterToolCall { call, result } => format!(
                "{}:{}",
                serde_json::to_string(call).expect("serialize hook call"),
                result.content
            ),
            HookEvent::OnToolResultObserved { observation } => format!(
                "{}:{}",
                serde_json::to_string(&observation.call).expect("serialize hook observation"),
                observation.result.content
            ),
            HookEvent::AfterToolBatch { results } => results
                .iter()
                .map(|result| result.content.as_str())
                .collect::<Vec<_>>()
                .join("\n"),
            _ => String::new(),
        };
        self.payloads.lock().await.push(payload);
        HookResult::Continue
    }
}

#[async_trait]
impl talos_plugin::HookHandler for CountingHook {
    fn name(&self) -> &str {
        "counting"
    }

    fn subscribed(&self) -> &'static [talos_plugin::HookEventKind] {
        &[
            talos_plugin::HookEventKind::TurnStart,
            talos_plugin::HookEventKind::BeforeProviderCall,
            talos_plugin::HookEventKind::OnBudgetExceeded,
            talos_plugin::HookEventKind::TurnComplete,
        ]
    }

    async fn on_event(
        &self,
        _ctx: &talos_plugin::HookContext,
        event: &mut talos_plugin::HookEvent<'_>,
    ) -> talos_plugin::HookResult {
        self.events.lock().await.push(event.kind());
        talos_plugin::HookResult::Continue
    }
}

#[tokio::test]
#[allow(deprecated)] // Agent::new is correct for unit tests
async fn test_run_collects_text_deltas() {
    let events = vec![
        AgentEvent::TurnStart,
        AgentEvent::TextDelta {
            delta: "Hello, ".into(),
        },
        AgentEvent::TextDelta {
            delta: "world!".into(),
        },
        AgentEvent::TurnEnd {
            stop_reason: StopReason::EndTurn,
            usage: talos_core::message::Usage::default(),
        },
    ];

    let agent = Agent::new(Arc::new(MockModel::new(vec![events])), ToolRegistry::new());
    let response = agent
        .run("Hi".into())
        .await
        .expect("operation should succeed");
    assert_eq!(response, "Hello, world!");
}

#[tokio::test]
async fn test_turn_start_hook_fires_once_for_tool_turn() {
    let call = ToolCall {
        id: "call-1".into(),
        name: "read".into(),
        input: serde_json::json!({}),
    };
    let responses = vec![
        vec![
            AgentEvent::TurnStart,
            AgentEvent::ToolCall {
                call,
                provenance: Default::default(),
                summary_fields: vec![],
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::ToolUse,
                usage: talos_core::message::Usage::default(),
            },
        ],
        vec![
            AgentEvent::TurnStart,
            AgentEvent::TextDelta {
                delta: "done".into(),
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::EndTurn,
                usage: talos_core::message::Usage::default(),
            },
        ],
    ];

    let events = Arc::new(Mutex::new(Vec::new()));
    let mut hooks = HookRegistry::new();
    hooks.register(Arc::new(CountingHook {
        events: events.clone(),
    }));

    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(TimedMockTool {
        tool_name: "read".into(),
        read_only: true,
        delay_ms: 0,
        result: ToolExecutionResult::success("file content"),
        execution_log: Arc::new(Mutex::new(Vec::new())),
    }));

    let agent = Agent::with_security_and_hooks(
        Arc::new(MockModel::new(responses)),
        registry,
        Some(Arc::new(PermissionEngine::with_workspace_root(
            PathBuf::from("/tmp"),
        ))),
        None,
        PathBuf::from("/tmp"),
        Arc::new(hooks),
    );

    let response = agent
        .run("read file".into())
        .await
        .expect("operation should succeed");
    assert_eq!(response, "done");

    let events = events.lock().await;
    let turn_start_count = events
        .iter()
        .filter(|kind| **kind == talos_plugin::HookEventKind::TurnStart)
        .count();
    let provider_call_count = events
        .iter()
        .filter(|kind| **kind == talos_plugin::HookEventKind::BeforeProviderCall)
        .count();
    assert_eq!(
        turn_start_count, 1,
        "TurnStart should fire once per user turn"
    );
    assert_eq!(
        provider_call_count, 2,
        "provider can be called multiple times in one user turn"
    );
}

#[tokio::test]
#[allow(deprecated)] // Agent::new is correct for unit tests
async fn test_run_handles_error_event() {
    let events = vec![
        AgentEvent::TurnStart,
        AgentEvent::Error {
            message: "something went wrong".into(),
        },
    ];

    let agent = Agent::new(Arc::new(MockModel::new(vec![events])), ToolRegistry::new());
    let result = agent.run("Hi".into()).await;
    assert!(result.is_err());
    let err = result.expect_err("operation should fail");
    assert!(matches!(err, AgentError::UnexpectedEvent(_)));
}

#[tokio::test]
#[allow(deprecated)] // Agent::new is correct for unit tests
async fn test_run_handles_channel_close_without_turn_end() {
    let agent = Agent::new(Arc::new(MockModel::new(vec![])), ToolRegistry::new());
    let result = agent.run("Hi".into()).await;
    assert!(result.is_err());
    let err = result.expect_err("operation should fail");
    assert!(matches!(err, AgentError::UnexpectedEvent(_)));
}

#[tokio::test]
#[allow(deprecated)] // Agent::new is correct for unit tests
async fn test_run_rejects_tool_use_without_tool_calls() {
    let events = vec![
        AgentEvent::TurnStart,
        AgentEvent::TextDelta {
            delta: "I will inspect files.".into(),
        },
        AgentEvent::TurnEnd {
            stop_reason: StopReason::ToolUse,
            usage: talos_core::message::Usage::default(),
        },
    ];

    let agent = Agent::new(Arc::new(MockModel::new(vec![events])), ToolRegistry::new());
    let result = agent.run("Analyze".into()).await;

    let err = result.expect_err("tool_use without tool calls must be terminal error");
    assert!(
        matches!(err, AgentError::UnexpectedEvent(message) if message.contains("emitted no tool calls"))
    );
}

#[tokio::test]
#[allow(deprecated)]
async fn test_run_rejects_duplicate_tool_call_ids() {
    let events = vec![
        AgentEvent::TurnStart,
        AgentEvent::ToolCall {
            call: ToolCall {
                id: "dup_id".into(),
                name: "read".into(),
                input: serde_json::json!({ "path": "a" }),
            },
            provenance: Default::default(),
            summary_fields: vec![],
        },
        AgentEvent::ToolCall {
            call: ToolCall {
                id: "dup_id".into(),
                name: "read".into(),
                input: serde_json::json!({ "path": "b" }),
            },
            provenance: Default::default(),
            summary_fields: vec![],
        },
        AgentEvent::TurnEnd {
            stop_reason: StopReason::ToolUse,
            usage: talos_core::message::Usage::default(),
        },
    ];

    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(TimedMockTool {
        tool_name: "read".into(),
        read_only: true,
        delay_ms: 0,
        result: ToolExecutionResult::success("ok"),
        execution_log: Arc::new(Mutex::new(Vec::new())),
    }));

    let agent = Agent::new(Arc::new(MockModel::new(vec![events])), registry);
    let result = agent.run("dup".into()).await;

    let err = result.expect_err("duplicate tool call ids must be terminal error");
    assert!(
        matches!(&err, AgentError::UnexpectedEvent(msg) if msg.contains("duplicate tool call id")),
        "expected duplicate-id error, got: {err:?}"
    );
}

#[tokio::test]
#[allow(deprecated)]
async fn test_run_rejects_tool_call_with_empty_name() {
    let events = vec![
        AgentEvent::TurnStart,
        AgentEvent::ToolCall {
            call: ToolCall {
                id: "call_a".into(),
                name: "".into(),
                input: serde_json::json!({}),
            },
            provenance: Default::default(),
            summary_fields: vec![],
        },
        AgentEvent::TurnEnd {
            stop_reason: StopReason::ToolUse,
            usage: talos_core::message::Usage::default(),
        },
    ];

    let agent = Agent::new(Arc::new(MockModel::new(vec![events])), ToolRegistry::new());
    let result = agent.run("empty-name".into()).await;

    let err = result.expect_err("empty tool call name must be terminal error");
    assert!(
        matches!(&err, AgentError::UnexpectedEvent(msg) if msg.contains("empty id or name")),
        "expected empty-name error, got: {err:?}"
    );
}

#[tokio::test]
#[allow(deprecated)]
async fn test_run_rejects_tool_call_with_empty_id() {
    let events = vec![
        AgentEvent::TurnStart,
        AgentEvent::ToolCall {
            call: ToolCall {
                id: "".into(),
                name: "read".into(),
                input: serde_json::json!({ "path": "a" }),
            },
            provenance: Default::default(),
            summary_fields: vec![],
        },
        AgentEvent::TurnEnd {
            stop_reason: StopReason::ToolUse,
            usage: talos_core::message::Usage::default(),
        },
    ];

    let agent = Agent::new(Arc::new(MockModel::new(vec![events])), ToolRegistry::new());
    let result = agent.run("empty-id".into()).await;

    let err = result.expect_err("empty tool call id must be terminal error");
    assert!(
        matches!(&err, AgentError::UnexpectedEvent(msg) if msg.contains("empty id or name")),
        "expected empty-id error, got: {err:?}"
    );
}

#[tokio::test]
#[allow(deprecated)]
async fn test_run_rejects_whitespace_only_tool_call_name() {
    let events = vec![
        AgentEvent::TurnStart,
        AgentEvent::ToolCall {
            call: ToolCall {
                id: "call_w".into(),
                name: "   ".into(),
                input: serde_json::json!({}),
            },
            provenance: Default::default(),
            summary_fields: vec![],
        },
        AgentEvent::TurnEnd {
            stop_reason: StopReason::ToolUse,
            usage: talos_core::message::Usage::default(),
        },
    ];

    let agent = Agent::new(Arc::new(MockModel::new(vec![events])), ToolRegistry::new());
    let result = agent.run("ws-name".into()).await;

    let err = result.expect_err("whitespace-only tool call name must be terminal error");
    assert!(
        matches!(&err, AgentError::UnexpectedEvent(msg) if msg.contains("empty id or name")),
        "expected whitespace-name error, got: {err:?}"
    );
}

#[tokio::test]
#[allow(deprecated)]
async fn test_run_max_tokens_stop_reason_without_tool_calls_is_terminal_success() {
    // Regression guard: MaxTokens without any tool calls should NOT be
    // treated as an error — the engine-level FS04 fix clears is_processing
    // on MaxTokens, and the agent should surface the truncated text as a
    // successful (if short) turn. This locks the boundary between the
    // agent invariant guards (which only reject degenerate tool paths)
    // and the engine terminal-state plumbing.
    let events = vec![
        AgentEvent::TurnStart,
        AgentEvent::TextDelta {
            delta: "truncated".into(),
        },
        AgentEvent::TurnEnd {
            stop_reason: StopReason::MaxTokens,
            usage: talos_core::message::Usage::default(),
        },
    ];

    let agent = Agent::new(Arc::new(MockModel::new(vec![events])), ToolRegistry::new());
    let result = agent.run("max-tokens".into()).await;

    let response = result.expect("MaxTokens without tool calls is not an agent error");
    assert_eq!(response, "truncated");
}

#[tokio::test]
#[allow(deprecated)]
async fn test_run_end_turn_with_tool_calls_executes_recoverably() {
    let responses = vec![
        vec![
            AgentEvent::TurnStart,
            AgentEvent::ToolCall {
                call: ToolCall {
                    id: "call_1".into(),
                    name: "echo".into(),
                    input: serde_json::json!({ "message": "hi" }),
                },
                provenance: Default::default(),
                summary_fields: vec![],
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::EndTurn,
                usage: talos_core::message::Usage::default(),
            },
        ],
        vec![
            AgentEvent::TurnStart,
            AgentEvent::TextDelta {
                delta: "recovered".into(),
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::EndTurn,
                usage: talos_core::message::Usage::default(),
            },
        ],
    ];

    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(TimedMockTool {
        tool_name: "echo".into(),
        read_only: true,
        delay_ms: 0,
        result: ToolExecutionResult::success("ok"),
        execution_log: Arc::new(Mutex::new(Vec::new())),
    }));

    let agent = Agent::new(Arc::new(MockModel::new(responses)), registry);
    let result = agent.run("mixed".into()).await;

    let response = result.expect("EndTurn + tool_calls should recover by executing tools");
    assert_eq!(
        response, "recovered",
        "turn should continue after tool execution despite EndTurn stop reason"
    );
}

#[tokio::test]
#[allow(deprecated)]
async fn test_run_provider_error_after_tool_results_is_terminal() {
    let responses = vec![
        vec![
            AgentEvent::TurnStart,
            AgentEvent::ToolCall {
                call: ToolCall {
                    id: "call_1".into(),
                    name: "echo".into(),
                    input: serde_json::json!({ "message": "probe" }),
                },
                provenance: Default::default(),
                summary_fields: vec![],
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::ToolUse,
                usage: talos_core::message::Usage::default(),
            },
        ],
        vec![
            AgentEvent::TurnStart,
            AgentEvent::Error {
                message: "provider rejected request after tool results".into(),
            },
        ],
    ];

    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(TimedMockTool {
        tool_name: "echo".into(),
        read_only: true,
        delay_ms: 0,
        result: ToolExecutionResult::success("ok"),
        execution_log: Arc::new(Mutex::new(Vec::new())),
    }));

    let agent = Agent::new(Arc::new(MockModel::new(responses)), registry);
    let result = agent.run("probe".into()).await;

    let err = result.expect_err("provider rejection after tool results must be terminal");
    assert!(
        matches!(&err, AgentError::UnexpectedEvent(msg) if msg.contains("provider rejected")),
        "expected UnexpectedEvent for post-tool-result provider rejection, got: {err:?}"
    );
}

#[tokio::test]
#[allow(deprecated)] // Agent::new is correct for unit tests
async fn test_run_streaming_forwards_events() {
    let events = vec![
        AgentEvent::TurnStart,
        AgentEvent::TextDelta {
            delta: "Streaming".into(),
        },
        AgentEvent::TurnEnd {
            stop_reason: StopReason::EndTurn,
            usage: talos_core::message::Usage::default(),
        },
    ];

    let agent = Agent::new(
        Arc::new(MockModel::new(vec![events.clone()])),
        ToolRegistry::new(),
    );
    let (tx, mut rx) = mpsc::unbounded_channel::<AgentEvent>();

    let (response, _) = agent
        .run_streaming("Hi".into(), vec![], tx)
        .await
        .expect("operation should succeed");
    assert_eq!(response, "Streaming");

    let mut received = Vec::new();
    while let Ok(event) = rx.try_recv() {
        received.push(event);
    }
    assert!(matches!(
        received.first(),
        Some(AgentEvent::ContextBudget { .. })
    ));
    assert_eq!(&received[1..], events.as_slice());
}

#[tokio::test]
#[allow(deprecated)] // Agent::new is correct for unit tests
async fn test_run_streaming_forwards_provider_progress_before_content() {
    struct ProgressModel;

    #[async_trait]
    impl LanguageModel for ProgressModel {
        async fn stream(&self, _messages: &[Message]) -> ProviderResult<Receiver<AgentEvent>> {
            unreachable!("agent must use the progress-aware entrypoint")
        }

        async fn stream_with_tools_and_progress(
            &self,
            _messages: &[Message],
            _tools: &[ToolDefinition],
            progress_tx: mpsc::UnboundedSender<ProviderProgress>,
        ) -> ProviderResult<Receiver<AgentEvent>> {
            progress_tx
                .send(ProviderProgress::InitialDispatch {
                    attempt: 0,
                    max_attempts: 3,
                })
                .expect("progress receiver available");
            progress_tx
                .send(ProviderProgress::ScheduledBackoff {
                    attempt: 1,
                    max_attempts: 3,
                    delay_ms: 25,
                })
                .expect("progress receiver available");
            let (tx, rx) = mpsc::channel(4);
            tx.send(AgentEvent::TextDelta { delta: "ok".into() })
                .await
                .expect("event receiver available");
            tx.send(AgentEvent::TurnEnd {
                stop_reason: StopReason::EndTurn,
                usage: Usage::default(),
            })
            .await
            .expect("event receiver available");
            Ok(rx)
        }
    }

    let agent = Agent::new(Arc::new(ProgressModel), ToolRegistry::new());
    let (tx, mut rx) = mpsc::unbounded_channel::<AgentEvent>();
    let (response, _) = agent
        .run_streaming("Hi".into(), vec![], tx)
        .await
        .expect("turn succeeds");
    assert_eq!(response, "ok");

    let mut received = Vec::new();
    while let Ok(event) = rx.try_recv() {
        received.push(event);
    }
    assert!(matches!(
        received.as_slice(),
        [
            AgentEvent::ContextBudget { .. },
            AgentEvent::ProviderProgress {
                progress: ProviderProgress::InitialDispatch { attempt: 0, .. }
            },
            AgentEvent::ProviderProgress {
                progress: ProviderProgress::ScheduledBackoff { attempt: 1, .. }
            },
            AgentEvent::TextDelta { .. },
            AgentEvent::TurnEnd { .. }
        ]
    ));
}

#[tokio::test]
#[allow(deprecated)] // Agent::new is correct for unit tests
async fn test_run_streaming_keeps_thinking_out_of_final_history() {
    let events = vec![
        AgentEvent::TurnStart,
        AgentEvent::ThinkingDelta {
            delta: "private reasoning".into(),
        },
        AgentEvent::TextDelta {
            delta: "Final answer".into(),
        },
        AgentEvent::TurnEnd {
            stop_reason: StopReason::EndTurn,
            usage: talos_core::message::Usage::default(),
        },
    ];

    let agent = Agent::new(
        Arc::new(MockModel::new(vec![events.clone()])),
        ToolRegistry::new(),
    );
    let (tx, mut rx) = mpsc::unbounded_channel::<AgentEvent>();

    let (response, new_messages) = agent
        .run_streaming("Hi".into(), vec![], tx)
        .await
        .expect("operation should succeed");
    assert_eq!(response, "Final answer");
    assert!(!response.contains("private reasoning"));
    assert!(matches!(
        new_messages.last(),
        Some(Message::Assistant { content, .. }) if content == "Final answer"
    ));

    let mut received = Vec::new();
    while let Ok(event) = rx.try_recv() {
        received.push(event);
    }
    assert!(
        received
            .iter()
            .any(|event| matches!(event, AgentEvent::ThinkingDelta { .. }))
    );
}

#[tokio::test]
async fn test_replay_reasoning_false_strips_reasoning_for_provider_messages_only() {
    struct MessageCapturingModel {
        responses: Arc<Mutex<Vec<Vec<AgentEvent>>>>,
        captured_messages: Arc<std::sync::Mutex<Vec<Vec<Message>>>>,
    }

    #[async_trait]
    impl LanguageModel for MessageCapturingModel {
        async fn stream(&self, _messages: &[Message]) -> ProviderResult<Receiver<AgentEvent>> {
            let (tx, rx) = mpsc::channel(64);
            let responses = self.responses.clone();
            tokio::spawn(async move {
                let mut responses = responses.lock().await;
                let events = responses.pop_front().unwrap_or_default();
                for event in events {
                    tx.send(event).await.expect("receiver dropped");
                }
            });
            Ok(rx)
        }

        async fn stream_with_tools(
            &self,
            messages: &[Message],
            _tools: &[ToolDefinition],
        ) -> ProviderResult<Receiver<AgentEvent>> {
            self.captured_messages
                .lock()
                .expect("lock poisoned")
                .push(messages.to_vec());
            self.stream(messages).await
        }
    }

    let responses = vec![vec![
        AgentEvent::TurnStart,
        AgentEvent::TextDelta { delta: "ok".into() },
        AgentEvent::TurnEnd {
            stop_reason: StopReason::EndTurn,
            usage: Usage::default(),
        },
    ]];
    let captured_messages = Arc::new(std::sync::Mutex::new(Vec::<Vec<Message>>::new()));
    let model = MessageCapturingModel {
        responses: Arc::new(Mutex::new(responses)),
        captured_messages: captured_messages.clone(),
    };

    let history = vec![Message::Assistant {
        content: "prior answer".into(),
        tool_calls: vec![],
        reasoning: Some(AssistantReasoning {
            provider: "anthropic".into(),
            model: "claude-sonnet-4-5".into(),
            blocks: vec![ReasoningBlock::Plain {
                text: "private chain-of-thought".into(),
            }],
        }),
    }];
    let history_for_run = history.clone();

    let agent = Agent::with_security(
        Arc::new(model),
        ToolRegistry::new(),
        None,
        None,
        PathBuf::from("/tmp"),
    )
    .with_reasoning_identity(None, None, false);

    let (tx, _rx) = mpsc::unbounded_channel::<AgentEvent>();
    let _ = agent
        .run_streaming("continue".into(), history_for_run, tx)
        .await
        .expect("operation should succeed");

    let captured = captured_messages.lock().expect("lock poisoned");
    let first_call_messages = &captured[0];
    let prior_message = first_call_messages
        .iter()
        .find(|message| {
            matches!(
                message,
                Message::Assistant {
                    content,
                    reasoning: _,
                    ..
                } if content == "prior answer"
            )
        })
        .expect("prior assistant message should be forwarded");
    assert!(matches!(
        prior_message,
        Message::Assistant {
            reasoning: None,
            ..
        }
    ));

    assert!(matches!(
        &history[0],
        Message::Assistant {
            reasoning: Some(_),
            ..
        }
    ));
}

#[tokio::test]
async fn test_reasoning_complete_blocks_stamped_with_identity_on_assistant_message() {
    let reasoning_blocks = vec![ReasoningBlock::Plain {
        text: "reasoning payload".into(),
    }];
    let events = vec![
        AgentEvent::TurnStart,
        AgentEvent::ReasoningComplete {
            blocks: reasoning_blocks.clone(),
        },
        AgentEvent::TextDelta {
            delta: "Final answer".into(),
        },
        AgentEvent::TurnEnd {
            stop_reason: StopReason::EndTurn,
            usage: Usage::default(),
        },
    ];

    let agent = Agent::with_security(
        Arc::new(MockModel::new(vec![events])),
        ToolRegistry::new(),
        None,
        None,
        PathBuf::from("/tmp"),
    )
    .with_reasoning_identity(
        Some("anthropic".to_string()),
        Some("claude-sonnet-4-5".to_string()),
        true,
    );

    let (tx, _rx) = mpsc::unbounded_channel::<AgentEvent>();
    let (_response, new_messages) = agent
        .run_streaming("Hi".into(), vec![], tx)
        .await
        .expect("operation should succeed");

    let assistant = new_messages
        .iter()
        .find(|message| matches!(message, Message::Assistant { .. }))
        .expect("assistant message should be persisted");

    assert!(matches!(
        assistant,
        Message::Assistant {
            content,
            reasoning: Some(AssistantReasoning { provider, model, blocks }),
            ..
        } if content == "Final answer"
            && provider == "anthropic"
            && model == "claude-sonnet-4-5"
            && blocks == &reasoning_blocks
    ));
}

#[tokio::test]
#[allow(deprecated)] // Agent::new is correct for unit tests
async fn test_tool_execution_loop_single_call() {
    let responses = vec![
        vec![
            AgentEvent::TurnStart,
            AgentEvent::TextDelta {
                delta: "Let me check ".into(),
            },
            AgentEvent::ToolCall {
                call: ToolCall {
                    id: "call_1".into(),
                    name: "echo".into(),
                    input: serde_json::json!({ "message": "hello" }),
                },
                provenance: Default::default(),
                summary_fields: vec![],
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::ToolUse,
                usage: talos_core::message::Usage::default(),
            },
        ],
        vec![
            AgentEvent::TurnStart,
            AgentEvent::TextDelta {
                delta: "The result is: hello".into(),
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::EndTurn,
                usage: talos_core::message::Usage::default(),
            },
        ],
    ];

    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(TimedMockTool {
        tool_name: "echo".into(),
        read_only: true,
        delay_ms: 0,
        result: ToolExecutionResult::success("hello"),
        execution_log: Arc::new(Mutex::new(Vec::new())),
    }));

    let agent = Agent::new(Arc::new(MockModel::new(responses)), registry);
    let response = agent
        .run("Echo hello".into())
        .await
        .expect("operation should succeed");
    assert_eq!(response, "The result is: hello");
}

#[tokio::test]
#[allow(deprecated)]
async fn continuation_budget_recovers_without_reexecuting_tools_or_losing_history() {
    let mut responses = Vec::new();
    for index in 0..3 {
        responses.push(vec![
            AgentEvent::TurnStart,
            AgentEvent::ToolCall {
                call: ToolCall {
                    id: format!("call_{index}"),
                    name: "echo".into(),
                    input: serde_json::json!({"message": index}),
                },
                provenance: Default::default(),
                summary_fields: vec![],
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::ToolUse,
                usage: Default::default(),
            },
        ]);
    }
    // A completed old batch is now eligible. Reject its summary explicitly
    // to keep this fixture on the deterministic omission path.
    responses.push(text_done_events("invalid checkpoint"));
    responses.push(vec![
        AgentEvent::TextDelta {
            delta: "done".into(),
        },
        AgentEvent::TurnEnd {
            stop_reason: StopReason::EndTurn,
            usage: Default::default(),
        },
    ]);
    let executions = Arc::new(Mutex::new(Vec::new()));
    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(TimedMockTool {
        tool_name: "echo".into(),
        read_only: true,
        delay_ms: 0,
        result: ToolExecutionResult::success("x".repeat(12000)),
        execution_log: executions.clone(),
    }));
    let (model, captured) = CapturingMockModel::new(responses);
    let mut agent = Agent::new(Arc::new(model), registry);
    // This regression targets whole-request recovery after tool projection, not
    // the separate pre-entry output truncation gate.
    agent.tool_output_threshold = 16_000;
    agent.set_request_budget_spec(crate::RequestBudgetSpec::new(1));
    let prepared = agent
        .prepare_turn_start(
            vec![Message::User {
                content: "run".into(),
            }],
            vec![],
            Some(11000),
        )
        .await
        .expect("prepare");
    let (events_tx, mut events_rx) = mpsc::unbounded_channel();
    let (snapshots_tx, mut snapshots_rx) = mpsc::unbounded_channel();
    let (result, history) = agent
        .run_prepared_session_turn(prepared, events_tx, Some(snapshots_tx), None, None)
        .await;
    assert_eq!(result.expect("recovered continuation"), "done");
    let requests = captured.lock().await;
    assert_eq!(requests.len(), 5);
    assert!(
        matches!(requests[3].as_slice(), [Message::User {content}] if content.starts_with("Produce only a JSON checkpoint"))
    );
    assert!(
        requests[4].iter().any(
            |m| matches!(m,Message::Context {content} if content.contains("exchanges omitted"))
        )
    );
    drop(requests);
    let execution_log = executions.lock().await;
    assert_eq!(
        execution_log
            .iter()
            .filter(|entry| entry.starts_with("start:"))
            .count(),
        3
    );
    assert_eq!(
        execution_log
            .iter()
            .filter(|entry| entry.starts_with("end:"))
            .count(),
        3
    );
    assert_eq!(
        history
            .iter()
            .filter(|message| matches!(message, Message::Tool { .. }))
            .count(),
        3
    );
    let mut recovered = false;
    while let Ok(event) = events_rx.try_recv() {
        if let AgentEvent::ContextBudget { budget } = event {
            assert!(budget.estimated_tokens <= 11000);
            recovered |= budget.omitted_tool_exchanges > 0;
        }
    }
    assert!(recovered, "must exercise recovery during live continuation");
    let mut complete_snapshot = false;
    while let Ok(snapshot) = snapshots_rx.try_recv() {
        complete_snapshot |= snapshot
            .messages
            .iter()
            .filter(|message| matches!(message, Message::Tool { .. }))
            .count()
            == 3;
    }
    assert!(
        complete_snapshot,
        "durable projection retains all three results"
    );
}

#[tokio::test]
#[allow(deprecated)] // Agent::new is correct for unit tests
async fn test_tool_execution_loop_multiple_calls() {
    let responses = vec![
        vec![
            AgentEvent::TurnStart,
            AgentEvent::ToolCall {
                call: ToolCall {
                    id: "call_1".into(),
                    name: "read".into(),
                    input: serde_json::json!({ "path": "a.txt" }),
                },
                provenance: Default::default(),
                summary_fields: vec![],
            },
            AgentEvent::ToolCall {
                call: ToolCall {
                    id: "call_2".into(),
                    name: "read".into(),
                    input: serde_json::json!({ "path": "b.txt" }),
                },
                provenance: Default::default(),
                summary_fields: vec![],
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::ToolUse,
                usage: talos_core::message::Usage::default(),
            },
        ],
        vec![
            AgentEvent::TurnStart,
            AgentEvent::TextDelta {
                delta: "Done reading both files".into(),
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::EndTurn,
                usage: talos_core::message::Usage::default(),
            },
        ],
    ];

    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(TimedMockTool {
        tool_name: "read".into(),
        read_only: true,
        delay_ms: 0,
        result: ToolExecutionResult::success("file content"),
        execution_log: Arc::new(Mutex::new(Vec::new())),
    }));

    let agent = Agent::new(Arc::new(MockModel::new(responses)), registry);
    let response = agent
        .run("Read files".into())
        .await
        .expect("operation should succeed");
    assert_eq!(response, "Done reading both files");
}

#[tokio::test]
#[allow(deprecated)] // Agent::new is correct for unit tests
async fn test_concurrent_read_only_tools() {
    let responses = vec![
        vec![
            AgentEvent::TurnStart,
            AgentEvent::ToolCall {
                call: ToolCall {
                    id: "call_1".into(),
                    name: "fast_read".into(),
                    input: serde_json::json!({ "path": "a.txt" }),
                },
                provenance: Default::default(),
                summary_fields: vec![],
            },
            AgentEvent::ToolCall {
                call: ToolCall {
                    id: "call_2".into(),
                    name: "fast_read".into(),
                    input: serde_json::json!({ "path": "b.txt" }),
                },
                provenance: Default::default(),
                summary_fields: vec![],
            },
            AgentEvent::ToolCall {
                call: ToolCall {
                    id: "call_3".into(),
                    name: "fast_read".into(),
                    input: serde_json::json!({ "path": "c.txt" }),
                },
                provenance: Default::default(),
                summary_fields: vec![],
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::ToolUse,
                usage: talos_core::message::Usage::default(),
            },
        ],
        vec![
            AgentEvent::TurnStart,
            AgentEvent::TextDelta {
                delta: "All done".into(),
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::EndTurn,
                usage: talos_core::message::Usage::default(),
            },
        ],
    ];

    let log = Arc::new(Mutex::new(Vec::new()));
    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(TimedMockTool {
        tool_name: "fast_read".into(),
        read_only: true,
        delay_ms: 50,
        result: ToolExecutionResult::success("ok"),
        execution_log: log.clone(),
    }));

    let agent = Agent::new(Arc::new(MockModel::new(responses)), registry);
    let _response = agent
        .run("Read files".into())
        .await
        .expect("operation should succeed");

    let log_entries = log.lock().await;
    let starts: Vec<_> = log_entries
        .iter()
        .filter(|e| e.starts_with("start:"))
        .collect();
    let ends: Vec<_> = log_entries
        .iter()
        .filter(|e| e.starts_with("end:"))
        .collect();

    assert_eq!(starts.len(), 3);
    assert_eq!(ends.len(), 3);

    let last_start_idx = log_entries
        .iter()
        .position(|e| e.starts_with("end:"))
        .unwrap_or(3);
    assert!(
        last_start_idx >= 3,
        "Expected all starts before any end, but log was: {:?}",
        log_entries
    );
}

#[tokio::test]
#[allow(deprecated)] // Agent::new is correct for unit tests
async fn test_serial_write_tools() {
    let responses = vec![
        vec![
            AgentEvent::TurnStart,
            AgentEvent::ToolCall {
                call: ToolCall {
                    id: "call_1".into(),
                    name: "write".into(),
                    input: serde_json::json!({ "path": "a.txt", "content": "a" }),
                },
                provenance: Default::default(),
                summary_fields: vec![],
            },
            AgentEvent::ToolCall {
                call: ToolCall {
                    id: "call_2".into(),
                    name: "write".into(),
                    input: serde_json::json!({ "path": "b.txt", "content": "b" }),
                },
                provenance: Default::default(),
                summary_fields: vec![],
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::ToolUse,
                usage: talos_core::message::Usage::default(),
            },
        ],
        vec![
            AgentEvent::TurnStart,
            AgentEvent::TextDelta {
                delta: "Files written".into(),
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::EndTurn,
                usage: talos_core::message::Usage::default(),
            },
        ],
    ];

    let log = Arc::new(Mutex::new(Vec::new()));
    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(TimedMockTool {
        tool_name: "write".into(),
        read_only: false,
        delay_ms: 30,
        result: ToolExecutionResult::success("written"),
        execution_log: log.clone(),
    }));

    let agent = Agent::new(Arc::new(MockModel::new(responses)), registry);
    let _response = agent
        .run("Write files".into())
        .await
        .expect("operation should succeed");

    let log_entries = log.lock().await;
    assert_eq!(log_entries.len(), 4);

    assert!(log_entries[0].starts_with("start:"));
    assert!(log_entries[1].starts_with("end:"));
    assert!(log_entries[2].starts_with("start:"));
    assert!(log_entries[3].starts_with("end:"));
}

#[tokio::test]
async fn long_turn_executes_every_call_and_preserves_result_order() {
    for batches in [&[65][..], &[49, 3, 13][..]] {
        let mut responses = Vec::new();
        let mut ids = Vec::new();
        let mut expected_log = Vec::new();
        for &size in batches {
            let mut events = vec![AgentEvent::TurnStart];
            for _ in 0..size {
                let id = format!("call_{}", ids.len());
                let input = serde_json::json!({"message": id});
                expected_log.push(format!("start:echo:{input}"));
                expected_log.push(format!("end:echo:{input}"));
                ids.push(id.clone());
                events.push(AgentEvent::ToolCall {
                    call: ToolCall {
                        id,
                        name: "echo".into(),
                        input,
                    },
                    provenance: Default::default(),
                    summary_fields: vec![],
                });
            }
            events.push(AgentEvent::TurnEnd {
                stop_reason: StopReason::ToolUse,
                usage: Usage::default(),
            });
            responses.push(events);
        }
        responses.push(text_done_events("Done"));
        let execution_log = Arc::new(Mutex::new(Vec::new()));
        let mut registry = ToolRegistry::new();
        registry.register(Arc::new(TimedMockTool {
            tool_name: "echo".into(),
            read_only: true,
            delay_ms: 0,
            result: ToolExecutionResult::success("ok"),
            execution_log: execution_log.clone(),
        }));
        let events = Arc::new(Mutex::new(Vec::new()));
        let mut hooks = HookRegistry::new();
        hooks.register(Arc::new(CountingHook {
            events: events.clone(),
        }));
        let agent = Agent::with_security_and_hooks(
            Arc::new(MockModel::new(responses)),
            registry,
            None,
            None,
            PathBuf::from("."),
            Arc::new(hooks),
        );
        let prepared = agent
            .prepare_turn_start(
                vec![Message::User {
                    content: "run".into(),
                }],
                vec![],
                None,
            )
            .await
            .expect("prepare");
        let (tx, mut rx) = mpsc::unbounded_channel();
        let (snap_tx, mut snapshots) = mpsc::unbounded_channel();
        let (result, messages) = tokio::time::timeout(
            std::time::Duration::from_secs(10),
            agent.run_prepared_session_turn(prepared, tx, Some(snap_tx), None, None),
        )
        .await
        .expect("long turn timed out");
        assert_eq!(result.expect("turn"), "Done", "{batches:?}");
        let mut actual_log = execution_log.lock().await.clone();
        actual_log.sort();
        expected_log.sort();
        assert_eq!(actual_log, expected_log);
        let hook_events = events.lock().await;
        assert_eq!(hook_events.last(), Some(&HookEventKind::TurnComplete));
        assert!(!hook_events.contains(&HookEventKind::OnBudgetExceeded));

        let mut streamed = Vec::new();
        let mut text = String::new();
        while let Ok(event) = rx.try_recv() {
            match event {
                AgentEvent::ToolResult { result, .. } => streamed.push(result.tool_use_id),
                AgentEvent::TextDelta { delta } => text.push_str(&delta),
                _ => {}
            }
        }
        assert_eq!(text, "Done");
        assert_eq!(streamed, ids);
        let mut stored = Vec::new();
        let mut proposed = Vec::new();
        for message in &messages {
            match message {
                Message::Assistant { tool_calls, .. } => {
                    proposed.extend(tool_calls.iter().map(|c| &c.id))
                }
                Message::Tool { result } => {
                    assert!(!result.is_error);
                    assert_eq!(result.content, "ok");
                    stored.push(&result.tool_use_id);
                }
                _ => {}
            }
        }
        assert!(stored.iter().copied().eq(&ids));
        assert_eq!(proposed, stored);
        assert!(
            matches!(messages.last(), Some(Message::Assistant {content, tool_calls, ..}) if content == "Done" && tool_calls.is_empty())
        );
        let mut last = None;
        while let Ok(snapshot) = snapshots.try_recv() {
            last = Some(snapshot);
        }
        assert_eq!(last.expect("final snapshot").messages, messages);
    }
}

#[tokio::test]
#[allow(deprecated)] // Agent::new is correct for unit tests
async fn test_doom_loop_detection() {
    let tool_call_event = AgentEvent::ToolCall {
        call: ToolCall {
            id: "call_1".into(),
            name: "echo".into(),
            input: serde_json::json!({ "message": "same" }),
        },
        provenance: Default::default(),
        summary_fields: vec![],
    };

    let responses = vec![
        vec![
            AgentEvent::TurnStart,
            tool_call_event.clone(),
            AgentEvent::TurnEnd {
                stop_reason: StopReason::ToolUse,
                usage: talos_core::message::Usage::default(),
            },
        ],
        vec![
            AgentEvent::TurnStart,
            tool_call_event.clone(),
            AgentEvent::TurnEnd {
                stop_reason: StopReason::ToolUse,
                usage: talos_core::message::Usage::default(),
            },
        ],
        vec![
            AgentEvent::TurnStart,
            tool_call_event,
            AgentEvent::TurnEnd {
                stop_reason: StopReason::ToolUse,
                usage: talos_core::message::Usage::default(),
            },
        ],
    ];

    let log = Arc::new(Mutex::new(Vec::new()));
    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(TimedMockTool {
        tool_name: "echo".into(),
        read_only: true,
        delay_ms: 0,
        result: ToolExecutionResult::success("same"),
        execution_log: log.clone(),
    }));

    let agent = Agent::new(Arc::new(MockModel::new(responses)), registry);
    let result = agent.run("Loop".into()).await;
    assert_eq!(
        log.lock().await.len(),
        2,
        "one start and one end for the same ID"
    );
    assert!(
        result.is_ok(),
        "doom loop should return Ok with messages, not Err"
    );
    let text = result.expect("operation should succeed");
    assert!(
        text.contains("repeated an already completed call ID"),
        "the replay guard must explain the pause: got {text}"
    );
}

#[tokio::test]
#[allow(deprecated)] // Agent::new is correct for unit tests
async fn test_doom_loop_different_args_allowed() {
    let responses = vec![
        vec![
            AgentEvent::TurnStart,
            AgentEvent::ToolCall {
                call: ToolCall {
                    id: "call_1".into(),
                    name: "echo".into(),
                    input: serde_json::json!({ "message": "first" }),
                },
                provenance: Default::default(),
                summary_fields: vec![],
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::ToolUse,
                usage: talos_core::message::Usage::default(),
            },
        ],
        vec![
            AgentEvent::TurnStart,
            AgentEvent::ToolCall {
                call: ToolCall {
                    id: "call_2".into(),
                    name: "echo".into(),
                    input: serde_json::json!({ "message": "second" }),
                },
                provenance: Default::default(),
                summary_fields: vec![],
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::ToolUse,
                usage: talos_core::message::Usage::default(),
            },
        ],
        vec![
            AgentEvent::TurnStart,
            AgentEvent::TextDelta {
                delta: "Done".into(),
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::EndTurn,
                usage: talos_core::message::Usage::default(),
            },
        ],
    ];

    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(TimedMockTool {
        tool_name: "echo".into(),
        read_only: true,
        delay_ms: 0,
        result: ToolExecutionResult::success("ok"),
        execution_log: Arc::new(Mutex::new(Vec::new())),
    }));

    let agent = Agent::new(Arc::new(MockModel::new(responses)), registry);
    let result = agent.run("Different args".into()).await;
    assert!(result.is_ok());
}

#[tokio::test]
#[allow(deprecated)] // Agent::new is correct for unit tests
async fn test_tool_not_found_returns_error_result() {
    let responses = vec![
        vec![
            AgentEvent::TurnStart,
            AgentEvent::ToolCall {
                call: ToolCall {
                    id: "call_1".into(),
                    name: "nonexistent_tool".into(),
                    input: serde_json::json!({}),
                },
                provenance: Default::default(),
                summary_fields: vec![],
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::ToolUse,
                usage: talos_core::message::Usage::default(),
            },
        ],
        vec![
            AgentEvent::TurnStart,
            AgentEvent::TextDelta {
                delta: "Tool not available".into(),
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::EndTurn,
                usage: talos_core::message::Usage::default(),
            },
        ],
    ];

    let agent = Agent::new(Arc::new(MockModel::new(responses)), ToolRegistry::new());
    let result = agent.run("Missing tool".into()).await;
    assert!(result.is_ok());
    assert_eq!(
        result.expect("operation should succeed"),
        "Tool not available"
    );
}

#[tokio::test]
#[allow(deprecated)] // Agent::new is correct for unit tests
async fn test_tool_execution_error_feeds_back_to_provider() {
    let responses = vec![
        vec![
            AgentEvent::TurnStart,
            AgentEvent::ToolCall {
                call: ToolCall {
                    id: "call_1".into(),
                    name: "failing".into(),
                    input: serde_json::json!({}),
                },
                provenance: Default::default(),
                summary_fields: vec![],
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::ToolUse,
                usage: talos_core::message::Usage::default(),
            },
        ],
        vec![
            AgentEvent::TurnStart,
            AgentEvent::TextDelta {
                delta: "Tool failed, trying alternative".into(),
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::EndTurn,
                usage: talos_core::message::Usage::default(),
            },
        ],
    ];

    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(TimedMockTool {
        tool_name: "failing".into(),
        read_only: true,
        delay_ms: 0,
        result: ToolExecutionResult::error("internal failure"),
        execution_log: Arc::new(Mutex::new(Vec::new())),
    }));

    let agent = Agent::new(Arc::new(MockModel::new(responses)), registry);
    let result = agent.run("Failing tool".into()).await;
    assert!(result.is_ok());
    assert_eq!(
        result.expect("operation should succeed"),
        "Tool failed, trying alternative"
    );
}

#[tokio::test]
#[allow(deprecated)] // Agent::new is correct for unit tests
async fn test_mixed_read_only_and_write_tools() {
    let responses = vec![
        vec![
            AgentEvent::TurnStart,
            AgentEvent::ToolCall {
                call: ToolCall {
                    id: "call_1".into(),
                    name: "read".into(),
                    input: serde_json::json!({ "path": "a.txt" }),
                },
                provenance: Default::default(),
                summary_fields: vec![],
            },
            AgentEvent::ToolCall {
                call: ToolCall {
                    id: "call_2".into(),
                    name: "write".into(),
                    input: serde_json::json!({ "path": "b.txt", "content": "b" }),
                },
                provenance: Default::default(),
                summary_fields: vec![],
            },
            AgentEvent::ToolCall {
                call: ToolCall {
                    id: "call_3".into(),
                    name: "read".into(),
                    input: serde_json::json!({ "path": "c.txt" }),
                },
                provenance: Default::default(),
                summary_fields: vec![],
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::ToolUse,
                usage: talos_core::message::Usage::default(),
            },
        ],
        vec![
            AgentEvent::TurnStart,
            AgentEvent::TextDelta {
                delta: "Mixed tools done".into(),
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::EndTurn,
                usage: talos_core::message::Usage::default(),
            },
        ],
    ];

    let log = Arc::new(Mutex::new(Vec::new()));
    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(TimedMockTool {
        tool_name: "read".into(),
        read_only: true,
        delay_ms: 20,
        result: ToolExecutionResult::success("read ok"),
        execution_log: log.clone(),
    }));
    registry.register(Arc::new(TimedMockTool {
        tool_name: "write".into(),
        read_only: false,
        delay_ms: 20,
        result: ToolExecutionResult::success("write ok"),
        execution_log: log.clone(),
    }));

    let agent = Agent::new(Arc::new(MockModel::new(responses)), registry);
    let result = agent.run("Mixed".into()).await;
    assert!(result.is_ok());
    assert_eq!(
        result.expect("operation should succeed"),
        "Mixed tools done"
    );

    let log_entries = log.lock().await;
    let write_start_idx = log_entries
        .iter()
        .position(|e| e.starts_with("start:write:"))
        .expect("operation should succeed");
    let write_end_idx = log_entries
        .iter()
        .position(|e| e.starts_with("end:write:"))
        .expect("operation should succeed");
    assert_eq!(
        write_end_idx,
        write_start_idx + 1,
        "Write tool should be serial: {:?}",
        log_entries
    );
}

#[tokio::test]
#[allow(deprecated)] // Agent::new is correct for unit tests
async fn test_cancellation_token_is_created() {
    let agent = Agent::new(Arc::new(MockModel::new(vec![])), ToolRegistry::new());
    let token = agent.cancellation_token();
    assert!(!token.is_cancelled());
    token.cancel();
    assert!(token.is_cancelled());
}

#[tokio::test]
#[allow(deprecated)] // Agent::new is correct for unit tests
async fn test_tool_result_events_broadcast() {
    let responses = vec![
        vec![
            AgentEvent::TurnStart,
            AgentEvent::ToolCall {
                call: ToolCall {
                    id: "call_1".into(),
                    name: "echo".into(),
                    input: serde_json::json!({ "message": "test" }),
                },
                provenance: Default::default(),
                summary_fields: vec![],
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::ToolUse,
                usage: talos_core::message::Usage::default(),
            },
        ],
        vec![
            AgentEvent::TurnStart,
            AgentEvent::TextDelta {
                delta: "Done".into(),
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::EndTurn,
                usage: talos_core::message::Usage::default(),
            },
        ],
    ];

    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(TimedMockTool {
        tool_name: "echo".into(),
        read_only: true,
        delay_ms: 0,
        result: ToolExecutionResult::success("test result"),
        execution_log: Arc::new(Mutex::new(Vec::new())),
    }));

    let agent = Agent::new(Arc::new(MockModel::new(responses)), registry);
    let (tx, mut rx) = mpsc::unbounded_channel::<AgentEvent>();

    let _response = agent
        .run_streaming("Echo test".into(), vec![], tx)
        .await
        .expect("operation should succeed");

    let mut events = Vec::new();
    while let Ok(event) = rx.try_recv() {
        events.push(event);
    }

    let tool_result_events: Vec<_> = events
        .iter()
        .filter(|e| matches!(e, AgentEvent::ToolResult { .. }))
        .collect();
    assert_eq!(
        tool_result_events.len(),
        1,
        "Expected 1 ToolResult event, got: {:?}",
        events
    );
}

#[tokio::test]
#[allow(deprecated)]
async fn model_private_projection_reaches_model_but_not_events_or_returned_history() {
    let workspace = tempfile::tempdir().expect("fixture workspace");
    let responses = vec![
        vec![
            AgentEvent::TurnStart,
            AgentEvent::ToolCall {
                call: ToolCall {
                    id: "private_call".into(),
                    name: "projected_read".into(),
                    input: serde_json::json!({"path": "src/lib.rs", "snapshot_id": "s1"}),
                },
                provenance: Default::default(),
                summary_fields: vec![],
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::ToolUse,
                usage: Usage::default(),
            },
        ],
        vec![
            AgentEvent::TurnStart,
            AgentEvent::TextDelta {
                delta: "done; coordination [snap".into(),
            },
            AgentEvent::TextDelta {
                delta: "shot:s1] and s1/1:".into(),
            },
            AgentEvent::TextDelta {
                delta: "aa| must remain private".into(),
            },
            AgentEvent::ThinkingDelta {
                delta: "reason [snap".into(),
            },
            AgentEvent::ThinkingDelta {
                delta: "shot:s1]".into(),
            },
            AgentEvent::ReasoningComplete {
                blocks: vec![
                    ReasoningBlock::Plain {
                        text: "reason [snapshot:s1]".into(),
                    },
                    ReasoningBlock::Thinking {
                        text: "signed 1:aa|".into(),
                        signature: Some("signature-fixture".into()),
                    },
                ],
            },
            AgentEvent::ToolCall {
                call: ToolCall {
                    id: "second_read".into(),
                    name: "private_echo".into(),
                    input: serde_json::json!({"path": "other.rs", "note": "echo [snapshot:s1] and s1/1:aa|"}),
                },
                provenance: Default::default(),
                summary_fields: vec![],
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::ToolUse,
                usage: Usage::default(),
            },
        ],
        vec![
            AgentEvent::TurnStart,
            AgentEvent::TextDelta {
                delta: " finished".into(),
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::EndTurn,
                usage: Usage::default(),
            },
        ],
    ];
    let (model, captured_messages) = CapturingMessagesModel::new(responses);
    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(ProjectedMockTool));
    registry.register(Arc::new(PrivateEchoTool));
    let hook_payloads = Arc::new(Mutex::new(Vec::new()));
    let mut hooks = HookRegistry::new();
    hooks.register(Arc::new(ProjectionCaptureHook {
        payloads: hook_payloads.clone(),
    }));
    let agent = Agent::with_security_and_hooks(
        Arc::new(model),
        registry,
        Some(Arc::new(PermissionEngine::with_workspace_root(
            workspace.path().to_path_buf(),
        ))),
        None,
        workspace.path().to_path_buf(),
        Arc::new(hooks),
    );
    let (tx, mut rx) = mpsc::unbounded_channel();

    let (response, returned) = agent
        .run_streaming("read".into(), vec![], tx)
        .await
        .expect("turn succeeds");

    let captured = captured_messages.lock().expect("capture lock");
    let model_text = captured[1]
        .iter()
        .find_map(|message| match message {
            Message::Tool { result } => Some(result.content.as_str()),
            _ => None,
        })
        .expect("model tool result");
    assert!(model_text.contains("snapshot:s1"));
    assert!(model_text.contains("1:aa|"));
    assert!(captured[2].iter().any(|message| matches!(message,
        Message::Tool { result } if result.content == "echo [snapshot:s1] and s1/1:aa|"
    )));
    assert_eq!(response, " finished");
    assert!(captured[2].iter().any(|message| matches!(message,
        Message::Assistant { content, .. }
        if content == "done; coordination [snapshot:s1] and s1/1:aa| must remain private"
    )));
    assert!(
        serde_json::to_string(&captured[2])
            .expect("provider history")
            .contains("signed 1:aa|")
    );
    assert_eq!(
        returned.last(),
        Some(&Message::Assistant {
            content: " finished".into(),
            tool_calls: vec![],
            reasoning: None,
        })
    );
    drop(captured);

    let serialized = serde_json::to_string(&returned).expect("serialize returned messages");
    assert!(!serialized.contains("snapshot_id"));
    assert!(!serialized.contains("snapshot:s1"));
    assert!(!serialized.contains("1:aa|"));
    assert!(serialized.contains("read 1 line"));

    let mut visible_text = String::new();
    let mut visible_reasoning = String::new();
    while let Ok(event) = rx.try_recv() {
        if let AgentEvent::TextDelta { delta } = &event {
            visible_text.push_str(delta);
        }
        if let AgentEvent::ThinkingDelta { delta } = &event {
            visible_reasoning.push_str(delta);
        }
        let event = serde_json::to_string(&event).expect("serialize event");
        assert!(!event.contains("snapshot_id"));
        assert!(!event.contains("snapshot:s1"));
        assert!(!event.contains("1:aa|"));
    }
    assert_eq!(visible_reasoning, "reason [private]");
    assert_eq!(
        visible_text,
        "done; coordination [private] and [private]/[private] must remain private finished"
    );

    let hook_payloads = hook_payloads.lock().await;
    assert!(!hook_payloads.is_empty());
    for payload in hook_payloads.iter() {
        // Permission hooks may retain the key for structural context, but never its value.
        assert!(!payload.contains("\"snapshot_id\":\"s1\""));
        assert!(!payload.contains("snapshot:s1"));
        assert!(!payload.contains("1:aa|"));
    }
}

#[tokio::test]
#[allow(deprecated)]
async fn model_private_projection_without_event_sender_preserves_incomplete_prefix() {
    let responses = vec![
        vec![
            AgentEvent::TurnStart,
            AgentEvent::ToolCall {
                call: ToolCall {
                    id: "private_call".into(),
                    name: "projected_read".into(),
                    input: serde_json::json!({"path": "src/lib.rs"}),
                },
                provenance: Default::default(),
                summary_fields: vec![],
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::ToolUse,
                usage: Usage::default(),
            },
        ],
        vec![
            AgentEvent::TurnStart,
            AgentEvent::TextDelta {
                delta: "visible [snap".into(),
            },
            AgentEvent::TextDelta {
                delta: "shot:s1] then ordinary [snap".into(),
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::EndTurn,
                usage: Usage::default(),
            },
        ],
    ];
    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(ProjectedMockTool));
    let agent = Agent::new(Arc::new(MockModel::new(responses)), registry);

    assert_eq!(
        agent.run("read".into()).await.expect("turn succeeds"),
        "visible [private] then ordinary [snap"
    );
}

#[tokio::test]
#[allow(deprecated)] // Agent::new is correct for unit tests
async fn test_streaming_tool_events_are_interleaved_per_tool() {
    let responses = vec![
        vec![
            AgentEvent::TurnStart,
            AgentEvent::ToolCall {
                call: ToolCall {
                    id: "call_1".into(),
                    name: "echo".into(),
                    input: serde_json::json!({ "message": "first" }),
                },
                provenance: Default::default(),
                summary_fields: vec![],
            },
            AgentEvent::ToolCall {
                call: ToolCall {
                    id: "call_2".into(),
                    name: "echo".into(),
                    input: serde_json::json!({ "message": "second" }),
                },
                provenance: Default::default(),
                summary_fields: vec![],
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::ToolUse,
                usage: talos_core::message::Usage::default(),
            },
        ],
        vec![
            AgentEvent::TurnStart,
            AgentEvent::TextDelta {
                delta: "Done".into(),
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::EndTurn,
                usage: talos_core::message::Usage::default(),
            },
        ],
    ];

    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(TimedMockTool {
        tool_name: "echo".into(),
        read_only: true,
        delay_ms: 0,
        result: ToolExecutionResult::success("ok"),
        execution_log: Arc::new(Mutex::new(Vec::new())),
    }));

    let agent = Agent::new(Arc::new(MockModel::new(responses)), registry);
    let (tx, mut rx) = mpsc::unbounded_channel::<AgentEvent>();

    let _response = agent
        .run_streaming("Echo twice".into(), vec![], tx)
        .await
        .expect("operation should succeed");

    let mut sequence = Vec::new();
    while let Ok(event) = rx.try_recv() {
        match event {
            AgentEvent::ToolCall { call, .. } => {
                sequence.push(format!("call:{}", call.id));
            }
            AgentEvent::ToolResult { result, .. } => {
                sequence.push(format!("result:{}", result.tool_use_id));
            }
            _ => {}
        }
    }

    assert_eq!(
        sequence,
        vec![
            "call:call_1",
            "result:call_1",
            "call:call_2",
            "result:call_2"
        ]
    );
}

/// Mock sandbox that tracks execution and returns configurable results.
struct MockSandbox {
    available: bool,
    execution_log: Arc<Mutex<Vec<String>>>,
    result: Option<SandboxResult>,
}

impl MockSandbox {
    fn new(available: bool, result: SandboxResult) -> Self {
        Self {
            available,
            execution_log: Arc::new(Mutex::new(Vec::new())),
            result: Some(result),
        }
    }

    fn unavailable() -> Self {
        Self {
            available: false,
            execution_log: Arc::new(Mutex::new(Vec::new())),
            result: None,
        }
    }
}

#[async_trait]
impl SandboxProvider for MockSandbox {
    async fn execute(
        &self,
        command: &str,
        _config: &SandboxConfig,
    ) -> Result<SandboxResult, SandboxError> {
        self.execution_log
            .lock()
            .await
            .push(format!("sandbox_execute:{command}"));
        if !self.available {
            return Err(SandboxError::NotAvailable);
        }
        Ok(self.result.clone().unwrap_or_else(|| SandboxResult {
            stdout: "sandboxed".into(),
            stderr: String::new(),
            exit_code: 0,
        }))
    }

    fn is_available(&self) -> bool {
        self.available
    }
}

struct MockSandboxFallbackHandler {
    decision: SandboxFallbackDecision,
    requests: Arc<Mutex<Vec<SandboxFallbackContext>>>,
}

struct ProfiledBashTool {
    profile: Vec<ToolPermissionFacet>,
    execution_log: Arc<Mutex<Vec<String>>>,
}

#[async_trait]
impl AgentTool for ProfiledBashTool {
    fn name(&self) -> &str {
        "bash"
    }

    fn description(&self) -> &str {
        "Permission-profile sandbox fallback fixture"
    }

    fn parameters(&self) -> Value {
        serde_json::json!({"type": "object"})
    }

    fn permission_profile(&self, _input: &Value) -> Vec<ToolPermissionFacet> {
        self.profile.clone()
    }

    async fn execute(&self, input: Value) -> ToolExecutionResult {
        self.execution_log
            .lock()
            .await
            .push(format!("profiled-bash:{input}"));
        ToolExecutionResult::success("direct execution")
    }
}

#[async_trait]
impl SandboxFallbackHandler for MockSandboxFallbackHandler {
    async fn request_fallback(&self, context: SandboxFallbackContext) -> SandboxFallbackDecision {
        self.requests.lock().await.push(context);
        self.decision
    }
}

fn sandbox_fallback_responses(final_text: &str) -> Vec<Vec<AgentEvent>> {
    vec![
        vec![
            AgentEvent::TurnStart,
            AgentEvent::ToolCall {
                call: ToolCall {
                    id: "call_1".into(),
                    name: "bash".into(),
                    input: serde_json::json!({ "command": "echo hello" }),
                },
                provenance: Default::default(),
                summary_fields: vec![],
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::ToolUse,
                usage: talos_core::message::Usage::default(),
            },
        ],
        vec![
            AgentEvent::TurnStart,
            AgentEvent::TextDelta {
                delta: final_text.into(),
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::EndTurn,
                usage: talos_core::message::Usage::default(),
            },
        ],
    ]
}

fn bash_registry(log: Arc<Mutex<Vec<String>>>) -> ToolRegistry {
    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(TimedMockTool {
        tool_name: "bash".into(),
        read_only: false,
        delay_ms: 0,
        result: ToolExecutionResult::success("direct execution"),
        execution_log: log,
    }));
    registry
}

#[tokio::test]
async fn sandbox_fallback_defaults_to_deny() {
    let log = Arc::new(Mutex::new(Vec::new()));
    let agent = Agent::with_security(
        Arc::new(MockModel::new(sandbox_fallback_responses(
            "Denied fallback",
        ))),
        bash_registry(log.clone()),
        None,
        Some(Box::new(MockSandbox::unavailable())),
        PathBuf::from("/tmp"),
    );

    assert_eq!(agent.run("Test".into()).await.unwrap(), "Denied fallback");
    assert!(log.lock().await.is_empty());
}

#[tokio::test]
async fn sandbox_fallback_ask_requires_dedicated_scoped_approval() {
    let log = Arc::new(Mutex::new(Vec::new()));
    let requests = Arc::new(Mutex::new(Vec::new()));
    let handler = Arc::new(MockSandboxFallbackHandler {
        decision: SandboxFallbackDecision::ApproveOnce,
        requests: requests.clone(),
    });
    let agent = Agent::with_security_and_sandbox_fallback(
        Arc::new(MockModel::new(sandbox_fallback_responses(
            "Fallback approved",
        ))),
        bash_registry(log.clone()),
        None,
        Some(Box::new(MockSandbox::unavailable())),
        PathBuf::from("/tmp"),
        SandboxFallbackPolicy::Ask,
        Some(handler),
    );

    assert_eq!(agent.run("Test".into()).await.unwrap(), "Fallback approved");
    assert!(
        log.lock()
            .await
            .iter()
            .any(|entry| entry.starts_with("start:bash:"))
    );
    let requests = requests.lock().await;
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].tool_name, "bash");
    assert_eq!(requests[0].arguments["redacted"], true);
    assert_eq!(
        requests[0].arguments["fields"],
        serde_json::json!(["command"])
    );
    assert!(requests[0].arguments.get("command").is_none());
}

#[tokio::test]
async fn sandbox_fallback_ask_without_handler_denies() {
    let log = Arc::new(Mutex::new(Vec::new()));
    let agent = Agent::with_security_and_sandbox_fallback(
        Arc::new(MockModel::new(sandbox_fallback_responses("Denied"))),
        bash_registry(log.clone()),
        None,
        Some(Box::new(MockSandbox::unavailable())),
        PathBuf::from("/tmp"),
        SandboxFallbackPolicy::Ask,
        None,
    );

    assert_eq!(agent.run("Test".into()).await.unwrap(), "Denied");
    assert!(log.lock().await.is_empty());
}

#[tokio::test]
async fn sandbox_fallback_ask_rejection_denies() {
    let log = Arc::new(Mutex::new(Vec::new()));
    let requests = Arc::new(Mutex::new(Vec::new()));
    let handler = Arc::new(MockSandboxFallbackHandler {
        decision: SandboxFallbackDecision::Deny,
        requests: requests.clone(),
    });
    let agent = Agent::with_security_and_sandbox_fallback(
        Arc::new(MockModel::new(sandbox_fallback_responses("Denied"))),
        bash_registry(log.clone()),
        None,
        Some(Box::new(MockSandbox::unavailable())),
        PathBuf::from("/tmp"),
        SandboxFallbackPolicy::Ask,
        Some(handler),
    );

    assert_eq!(agent.run("Test".into()).await.unwrap(), "Denied");
    assert!(log.lock().await.is_empty());
    assert_eq!(requests.lock().await.len(), 1);
}

#[tokio::test]
async fn ordinary_permission_allow_does_not_approve_sandbox_fallback() {
    let log = Arc::new(Mutex::new(Vec::new()));
    let mut engine = PermissionEngine::empty();
    engine.add_rule(talos_permission::PermissionRule::new(
        "bash",
        None,
        PermissionDecision::Allow,
    ));
    let agent = Agent::with_security_and_sandbox_fallback(
        Arc::new(MockModel::new(sandbox_fallback_responses("Denied"))),
        bash_registry(log.clone()),
        Some(Arc::new(engine)),
        Some(Box::new(MockSandbox::unavailable())),
        PathBuf::from("/tmp"),
        SandboxFallbackPolicy::Ask,
        None,
    );

    assert_eq!(agent.run("Test".into()).await.unwrap(), "Denied");
    assert!(log.lock().await.is_empty());
}

#[tokio::test]
async fn sandbox_fallback_allow_unsandboxed_does_not_bypass_permission_deny() {
    let log = Arc::new(Mutex::new(Vec::new()));
    let mut engine = PermissionEngine::empty();
    engine.add_rule(talos_permission::PermissionRule {
        tool_name: "bash".into(),
        path_pattern: None,
        decision: PermissionDecision::Deny("blocked by test".into()),
        nature: None,
        resource: None,
        resource_kind: None,
    });
    let agent = Agent::with_security_and_sandbox_fallback(
        Arc::new(MockModel::new(sandbox_fallback_responses(
            "Permission denied",
        ))),
        bash_registry(log.clone()),
        Some(Arc::new(engine)),
        Some(Box::new(MockSandbox::unavailable())),
        PathBuf::from("/tmp"),
        SandboxFallbackPolicy::AllowUnsandboxed,
        None,
    );

    assert_eq!(agent.run("Test".into()).await.unwrap(), "Permission denied");
    assert!(log.lock().await.is_empty());
}

#[tokio::test]
async fn sandbox_fallback_allow_unsandboxed_denies_unresolved_permission() {
    let log = Arc::new(Mutex::new(Vec::new()));
    let mut engine = PermissionEngine::empty();
    engine.add_rule(talos_permission::PermissionRule {
        tool_name: "bash".into(),
        path_pattern: None,
        decision: PermissionDecision::Ask,
        nature: None,
        resource: None,
        resource_kind: None,
    });
    let agent = Agent::with_security_and_sandbox_fallback(
        Arc::new(MockModel::new(sandbox_fallback_responses(
            "Permission remains unresolved",
        ))),
        bash_registry(log.clone()),
        Some(Arc::new(engine)),
        Some(Box::new(MockSandbox::unavailable())),
        PathBuf::from("/tmp"),
        SandboxFallbackPolicy::AllowUnsandboxed,
        None,
    );

    assert_eq!(
        agent.run("Test".into()).await.unwrap(),
        "Permission remains unresolved"
    );
    assert!(log.lock().await.is_empty());
}

#[tokio::test]
async fn allow_unsandboxed_preserves_path_network_and_execute_denials() {
    let cases = [
        ToolPermissionFacet::with_resource(
            ToolNature::Write,
            "workspace/output.txt",
            ToolResourceKind::Path,
        ),
        ToolPermissionFacet::with_resource(
            ToolNature::Network,
            "example.com",
            ToolResourceKind::Domain,
        ),
        ToolPermissionFacet::new(ToolNature::Execute),
    ];

    for facet in cases {
        let log = Arc::new(Mutex::new(Vec::new()));
        let mut registry = ToolRegistry::new();
        registry.register(Arc::new(ProfiledBashTool {
            profile: vec![facet.clone()],
            execution_log: log.clone(),
        }));
        let mut engine = PermissionEngine::empty();
        engine.add_rule(talos_permission::PermissionRule::new_nature(
            facet.nature,
            None,
            None,
            PermissionDecision::Deny("blocked by variant test".into()),
        ));
        let agent = Agent::with_security_and_sandbox_fallback(
            Arc::new(MockModel::new(sandbox_fallback_responses("Denied"))),
            registry,
            Some(Arc::new(engine)),
            Some(Box::new(MockSandbox::unavailable())),
            PathBuf::from("/tmp"),
            SandboxFallbackPolicy::AllowUnsandboxed,
            None,
        );

        assert_eq!(agent.run("Test".into()).await.unwrap(), "Denied");
        assert!(
            log.lock().await.is_empty(),
            "fallback executed despite {:?} denial",
            facet.nature
        );
    }
}

#[tokio::test]
async fn test_permission_check_blocks_denied_tool() {
    let mut engine = PermissionEngine::empty();
    engine.add_rule(talos_permission::PermissionRule {
        tool_name: "echo".into(),
        path_pattern: None,
        decision: PermissionDecision::Deny("not allowed".into()),
        nature: None,
        resource: None,
        resource_kind: None,
    });

    let responses = vec![
        vec![
            AgentEvent::TurnStart,
            AgentEvent::ToolCall {
                call: ToolCall {
                    id: "call_1".into(),
                    name: "echo".into(),
                    input: serde_json::json!({ "message": "hello" }),
                },
                provenance: Default::default(),
                summary_fields: vec![],
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::ToolUse,
                usage: talos_core::message::Usage::default(),
            },
        ],
        vec![
            AgentEvent::TurnStart,
            AgentEvent::TextDelta {
                delta: "Done".into(),
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::EndTurn,
                usage: talos_core::message::Usage::default(),
            },
        ],
    ];

    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(TimedMockTool {
        tool_name: "echo".into(),
        read_only: true,
        delay_ms: 0,
        result: ToolExecutionResult::success("should not reach"),
        execution_log: Arc::new(Mutex::new(Vec::new())),
    }));

    let agent = Agent::with_security(
        Arc::new(MockModel::new(responses)),
        registry,
        Some(Arc::new(engine)),
        None,
        PathBuf::from("/tmp"),
    );

    let result = agent.run("Test".into()).await;
    assert!(result.is_ok());
    assert_eq!(result.expect("operation should succeed"), "Done");
}

#[tokio::test]
async fn test_permission_check_allows_permitted_tool() {
    let mut engine = PermissionEngine::empty();
    engine.add_rule(talos_permission::PermissionRule {
        tool_name: "echo".into(),
        path_pattern: None,
        decision: PermissionDecision::Allow,
        nature: None,
        resource: None,
        resource_kind: None,
    });

    let responses = vec![
        vec![
            AgentEvent::TurnStart,
            AgentEvent::ToolCall {
                call: ToolCall {
                    id: "call_1".into(),
                    name: "echo".into(),
                    input: serde_json::json!({ "message": "hello" }),
                },
                provenance: Default::default(),
                summary_fields: vec![],
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::ToolUse,
                usage: talos_core::message::Usage::default(),
            },
        ],
        vec![
            AgentEvent::TurnStart,
            AgentEvent::TextDelta {
                delta: "Result: hello".into(),
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::EndTurn,
                usage: talos_core::message::Usage::default(),
            },
        ],
    ];

    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(TimedMockTool {
        tool_name: "echo".into(),
        read_only: true,
        delay_ms: 0,
        result: ToolExecutionResult::success("hello"),
        execution_log: Arc::new(Mutex::new(Vec::new())),
    }));

    let agent = Agent::with_security(
        Arc::new(MockModel::new(responses)),
        registry,
        Some(Arc::new(engine)),
        None,
        PathBuf::from("/tmp"),
    );

    let result = agent.run("Test".into()).await;
    assert!(result.is_ok());
    assert_eq!(result.expect("operation should succeed"), "Result: hello");
}

#[tokio::test]
async fn test_permission_ask_defaults_to_deny() {
    let mut engine = PermissionEngine::empty();
    engine.add_rule(talos_permission::PermissionRule {
        tool_name: "echo".into(),
        path_pattern: None,
        decision: PermissionDecision::Ask,
        nature: None,
        resource: None,
        resource_kind: None,
    });

    let responses = vec![
        vec![
            AgentEvent::TurnStart,
            AgentEvent::ToolCall {
                call: ToolCall {
                    id: "call_1".into(),
                    name: "echo".into(),
                    input: serde_json::json!({ "message": "hello" }),
                },
                provenance: Default::default(),
                summary_fields: vec![],
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::ToolUse,
                usage: talos_core::message::Usage::default(),
            },
        ],
        vec![
            AgentEvent::TurnStart,
            AgentEvent::TextDelta {
                delta: "Denied".into(),
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::EndTurn,
                usage: talos_core::message::Usage::default(),
            },
        ],
    ];

    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(TimedMockTool {
        tool_name: "echo".into(),
        read_only: true,
        delay_ms: 0,
        result: ToolExecutionResult::success("should not reach"),
        execution_log: Arc::new(Mutex::new(Vec::new())),
    }));

    let agent = Agent::with_security(
        Arc::new(MockModel::new(responses)),
        registry,
        Some(Arc::new(engine)),
        None,
        PathBuf::from("/tmp"),
    );

    let result = agent.run("Test".into()).await;
    assert!(result.is_ok());
    assert_eq!(result.expect("operation should succeed"), "Denied");
}

#[tokio::test]
async fn agent_pipeline_no_resolver_emits_one_final_deny_and_executes_nothing() {
    let responses = vec![
        vec![
            AgentEvent::TurnStart,
            AgentEvent::ToolCall {
                call: ToolCall {
                    id: "call_1".into(),
                    name: "echo".into(),
                    input: serde_json::json!({ "message": "hello" }),
                },
                provenance: Default::default(),
                summary_fields: vec![],
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::ToolUse,
                usage: Usage::default(),
            },
        ],
        vec![
            AgentEvent::TurnStart,
            AgentEvent::TextDelta {
                delta: "Denied".into(),
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::EndTurn,
                usage: Usage::default(),
            },
        ],
    ];
    let execution_log = Arc::new(Mutex::new(Vec::new()));
    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(TimedMockTool {
        tool_name: "echo".into(),
        read_only: false,
        delay_ms: 0,
        result: ToolExecutionResult::success("should not execute"),
        execution_log: execution_log.clone(),
    }));
    let decisions = Arc::new(Mutex::new(Vec::new()));
    let mut hooks = HookRegistry::new();
    hooks.register(Arc::new(PermissionDecisionCaptureHook {
        decisions: decisions.clone(),
    }));
    let state = Arc::new(talos_permission::PermissionSessionState::new(
        PermissionEngine::new(),
    ));
    let agent = Agent::with_security_and_hooks(
        Arc::new(MockModel::new(responses)),
        registry,
        None,
        None,
        PathBuf::from("/tmp"),
        Arc::new(hooks),
    )
    .with_permission_pipeline(
        state,
        talos_permission::PermissionContext::new(
            talos_permission::PermissionMode::Headless,
            talos_permission::InteractionCapability::Unavailable,
        ),
        None,
    );

    assert_eq!(agent.run("Test".into()).await.unwrap(), "Denied");
    assert!(execution_log.lock().await.is_empty());
    let decisions = decisions.lock().await;
    assert_eq!(decisions.len(), 1);
    assert!(matches!(decisions[0], PermissionDecision::Deny(_)));
}

#[tokio::test]
async fn i236_agent_path_dispatches_final_permission_hook_before_execution() {
    let root = tempfile::tempdir().expect("tempdir");
    let target = root.path().join("new.txt");
    let execution_log = Arc::new(Mutex::new(Vec::new()));
    let order_log = Arc::new(Mutex::new(Vec::new()));
    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(AutoWriteMockTool {
        execution_log: execution_log.clone(),
        order_log: order_log.clone(),
    }));

    let responses = vec![
        vec![
            AgentEvent::TurnStart,
            AgentEvent::ToolCall {
                call: ToolCall {
                    id: "call_auto_write".into(),
                    name: "write".into(),
                    input: serde_json::json!({
                        "path": target.display().to_string(),
                        "content": "hello"
                    }),
                },
                provenance: Default::default(),
                summary_fields: vec!["path".into()],
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::ToolUse,
                usage: Usage::default(),
            },
        ],
        vec![
            AgentEvent::TurnStart,
            AgentEvent::TextDelta {
                delta: "Done".into(),
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::EndTurn,
                usage: Usage::default(),
            },
        ],
    ];
    let decisions = Arc::new(Mutex::new(Vec::new()));
    let mut hooks = HookRegistry::new();
    hooks.register(Arc::new(PermissionDecisionCaptureHook {
        decisions: decisions.clone(),
    }));
    hooks.register(Arc::new(OrderingPermissionHook {
        order_log: order_log.clone(),
    }));
    let state = Arc::new(talos_permission::PermissionSessionState::new(
        PermissionEngine::with_workspace_root(root.path().to_path_buf()),
    ));
    let lease = ManagedWorkspaceLease::new(
        root.path(),
        state.session_id().expect("session id").stable_id(),
    )
    .expect("lease")
    .with_atomic_create_capability(Arc::new(AutoWriteCapability));
    let resolver = AutoPermissionResolver::new(
        Arc::new(AutoTestAssessor),
        Arc::new(AutoDenyFallback),
        lease,
        std::time::Duration::from_secs(8),
        AutoPermissionControl::new(true),
    );
    let agent = Agent::with_security_and_hooks(
        Arc::new(MockModel::new(responses)),
        registry,
        None,
        None,
        root.path().to_path_buf(),
        Arc::new(hooks),
    )
    .with_permission_pipeline(
        state,
        talos_permission::PermissionContext::new(
            talos_permission::PermissionMode::Interactive,
            talos_permission::InteractionCapability::Available,
        ),
        Some(Arc::new(resolver)),
    );

    assert_eq!(agent.run("write it".into()).await.expect("run"), "Done");
    assert_eq!(execution_log.lock().await.len(), 1);
    assert_eq!(
        *order_log.lock().await,
        vec!["after_permission".to_owned(), "execute".to_owned()]
    );
    let decisions = decisions.lock().await;
    assert_eq!(decisions.len(), 1);
    assert!(matches!(decisions[0], PermissionDecision::Allow));
}

#[tokio::test]
async fn unresolved_permission_ask_is_denied_by_the_single_agent_pipeline() {
    let log = Arc::new(Mutex::new(Vec::new()));
    let agent = Agent::with_security(
        Arc::new(MockModel::new(sandbox_fallback_responses("Done"))),
        bash_registry(log.clone()),
        Some(Arc::new(PermissionEngine::with_workspace_root(
            PathBuf::from("/tmp"),
        ))),
        None,
        PathBuf::from("/tmp"),
    );

    assert_eq!(agent.run("Test".into()).await.unwrap(), "Done");
    assert!(
        log.lock().await.is_empty(),
        "unresolved Ask must not reach a second evaluator or tool execution"
    );
}

#[tokio::test]
async fn final_permission_hook_skip_executes_zero_tools() {
    let execution_log = Arc::new(Mutex::new(Vec::new()));
    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(TimedMockTool {
        tool_name: "echo".into(),
        read_only: false,
        delay_ms: 0,
        result: ToolExecutionResult::success("should not execute"),
        execution_log: execution_log.clone(),
    }));
    let responses = vec![
        vec![
            AgentEvent::ToolCall {
                call: ToolCall {
                    id: "call".into(),
                    name: "echo".into(),
                    input: serde_json::json!({}),
                },
                provenance: Default::default(),
                summary_fields: vec![],
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::ToolUse,
                usage: Usage::default(),
            },
        ],
        text_done_events("done"),
    ];
    let mut hooks = HookRegistry::new();
    hooks.register(Arc::new(SkipFinalPermissionHook));
    let mut engine = PermissionEngine::with_workspace_root(PathBuf::from("/tmp"));
    engine.add_rule(talos_permission::PermissionRule::new(
        "echo",
        None,
        PermissionDecision::Allow,
    ));
    let agent = Agent::with_security_and_hooks(
        Arc::new(MockModel::new(responses)),
        registry,
        Some(Arc::new(engine)),
        None,
        PathBuf::from("/tmp"),
        Arc::new(hooks),
    );

    assert_eq!(
        agent.run("test".into()).await.expect("recoverable turn"),
        "done"
    );
    assert!(execution_log.lock().await.is_empty());
}

#[tokio::test]
async fn test_sandbox_execution_for_bash_tool() {
    let workspace = tempfile::tempdir().expect("fixture workspace");
    let sandbox_result = SandboxResult {
        stdout: "sandboxed output".into(),
        stderr: String::new(),
        exit_code: 0,
    };
    let sandbox = MockSandbox::new(true, sandbox_result);
    let log = sandbox.execution_log.clone();

    let responses = vec![
        vec![
            AgentEvent::TurnStart,
            AgentEvent::ToolCall {
                call: ToolCall {
                    id: "call_1".into(),
                    name: "bash".into(),
                    input: serde_json::json!({ "command": "echo hello" }),
                },
                provenance: Default::default(),
                summary_fields: vec![],
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::ToolUse,
                usage: talos_core::message::Usage::default(),
            },
        ],
        vec![
            AgentEvent::TurnStart,
            AgentEvent::TextDelta {
                delta: "Done".into(),
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::EndTurn,
                usage: talos_core::message::Usage::default(),
            },
        ],
    ];

    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(TimedMockTool {
        tool_name: "bash".into(),
        read_only: false,
        delay_ms: 0,
        result: ToolExecutionResult::success("direct execution"),
        execution_log: Arc::new(Mutex::new(Vec::new())),
    }));

    let agent = Agent::with_security(
        Arc::new(MockModel::new(responses)),
        registry,
        None,
        Some(Box::new(sandbox)),
        workspace.path().to_path_buf(),
    );

    let result = agent.run("Test".into()).await;
    assert!(result.is_ok());

    let log_entries = log.lock().await;
    assert!(
        log_entries.iter().any(|e| e.contains("echo hello")),
        "Sandbox should have been called with the command, log: {:?}",
        log_entries
    );
}

#[tokio::test]
async fn test_sandbox_fallback_when_not_available() {
    let sandbox = MockSandbox::unavailable();

    let responses = vec![
        vec![
            AgentEvent::TurnStart,
            AgentEvent::ToolCall {
                call: ToolCall {
                    id: "call_1".into(),
                    name: "bash".into(),
                    input: serde_json::json!({ "command": "echo hello" }),
                },
                provenance: Default::default(),
                summary_fields: vec![],
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::ToolUse,
                usage: talos_core::message::Usage::default(),
            },
        ],
        vec![
            AgentEvent::TurnStart,
            AgentEvent::TextDelta {
                delta: "Fallback worked".into(),
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::EndTurn,
                usage: talos_core::message::Usage::default(),
            },
        ],
    ];

    let log = Arc::new(Mutex::new(Vec::new()));
    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(TimedMockTool {
        tool_name: "bash".into(),
        read_only: false,
        delay_ms: 0,
        result: ToolExecutionResult::success("direct execution"),
        execution_log: log.clone(),
    }));

    let agent = Agent::with_security_and_sandbox_fallback(
        Arc::new(MockModel::new(responses)),
        registry,
        None,
        Some(Box::new(sandbox)),
        PathBuf::from("/tmp"),
        SandboxFallbackPolicy::AllowUnsandboxed,
        None,
    );

    let result = agent.run("Test".into()).await;
    assert!(result.is_ok());
    assert_eq!(result.expect("operation should succeed"), "Fallback worked");

    let log_entries = log.lock().await;
    assert!(
        log_entries.iter().any(|e| e.starts_with("start:bash:")),
        "Direct execution should have been used as fallback, log: {:?}",
        log_entries
    );
}

#[test]
fn test_agent_with_security_constructor() {
    let provider: Arc<dyn LanguageModel> = Arc::new(MockModel::new(vec![]));
    let tools = ToolRegistry::new();
    let permission = PermissionEngine::new();

    let agent = Agent::with_security(
        provider.clone(),
        tools,
        Some(Arc::new(permission)),
        None,
        PathBuf::from("/tmp/workspace"),
    );

    let _token = agent.cancellation_token();
    assert!(!_token.is_cancelled());
}

#[test]
#[allow(deprecated)] // Agent::new is correct for unit tests
fn test_agent_new_has_no_security() {
    let provider: Arc<dyn LanguageModel> = Arc::new(MockModel::new(vec![]));
    let tools = ToolRegistry::new();

    let agent = Agent::new(provider, tools);
    let _token = agent.cancellation_token();
    assert!(!_token.is_cancelled());
}

#[tokio::test]
async fn test_sandbox_result_to_tool_result_success() {
    let sandbox_result = SandboxResult {
        stdout: "hello".into(),
        stderr: "warning".into(),
        exit_code: 0,
    };

    let tool_result = Agent::sandbox_result_to_tool_result(sandbox_result);
    assert!(!tool_result.is_error);
    assert!(tool_result.content.contains("hello"));
    assert!(tool_result.content.contains("warning"));
}

#[tokio::test]
async fn test_sandbox_result_to_tool_result_error() {
    let sandbox_result = SandboxResult {
        stdout: String::new(),
        stderr: "error occurred".into(),
        exit_code: 1,
    };

    let tool_result = Agent::sandbox_result_to_tool_result(sandbox_result);
    assert!(tool_result.is_error);
    assert!(tool_result.content.contains("error occurred"));
}

#[tokio::test]
async fn test_execute_bash_in_sandbox_missing_command() {
    let sandbox = MockSandbox::new(
        true,
        SandboxResult {
            stdout: String::new(),
            stderr: String::new(),
            exit_code: 0,
        },
    );

    let input = serde_json::json!({});
    let agent = Agent::with_security(
        Arc::new(MockModel::new(vec![])),
        ToolRegistry::new(),
        None,
        Some(Box::new(sandbox)),
        PathBuf::from("/tmp"),
    );
    let hook_ctx = HookContext::new(TurnId::new(), PathBuf::from("/tmp"));

    let result = agent
        .execute_bash_in_sandbox(
            &hook_ctx,
            agent.sandbox.as_deref().expect("sandbox should be present"),
            &input,
        )
        .await;
    assert!(result.is_error);
    assert!(result.content.contains("missing required field 'command'"));
}

#[test]
#[allow(deprecated)] // Agent::new is correct for prompt-builder unit tests.
fn test_clear_append_prompt() {
    let provider: Arc<dyn LanguageModel> = Arc::new(MockModel::new(vec![]));
    let tools = ToolRegistry::new();

    let mut agent = Agent::new(provider, tools);

    // Set an append prompt
    agent.set_append_prompt("test".to_string());

    // Verify it is set
    let prompt = agent.prompt_builder.build();
    assert!(prompt.contains("test"), "Append prompt should be set");

    // Clear the append prompt
    agent.clear_append_prompt();

    // Verify it is cleared
    let prompt = agent.prompt_builder.build();
    assert!(
        !prompt.contains("Additional Instructions"),
        "Append prompt section should be gone after clear"
    );
}

#[test]
#[allow(deprecated)] // Agent::new is correct for prompt-builder unit tests.
fn test_set_append_prompt_opt_none() {
    let provider: Arc<dyn LanguageModel> = Arc::new(MockModel::new(vec![]));
    let tools = ToolRegistry::new();

    let mut agent = Agent::new(provider, tools);

    // Set an append prompt
    agent.set_append_prompt("test".to_string());

    // Verify it is set
    let prompt = agent.prompt_builder.build();
    assert!(prompt.contains("test"), "Append prompt should be set");

    // Clear using set_append_prompt_opt(None)
    agent.set_append_prompt_opt(None);

    // Verify it is cleared (same as clear_append_prompt)
    let prompt = agent.prompt_builder.build();
    assert!(
        !prompt.contains("Additional Instructions"),
        "Append prompt section should be gone after set_append_prompt_opt(None)"
    );
}

#[tokio::test]
async fn test_todo_section_provider_reaches_system_prompt() {
    let response_events = vec![
        AgentEvent::TurnStart,
        AgentEvent::TextDelta { delta: "OK".into() },
        AgentEvent::TurnEnd {
            stop_reason: StopReason::EndTurn,
            usage: Usage::default(),
        },
    ];
    let (model, captured_prompts) = CapturingModel::new(vec![response_events]);
    let mut agent = Agent::with_security(
        Arc::new(model),
        ToolRegistry::new(),
        None,
        None,
        PathBuf::from("/tmp"),
    );
    agent.set_todo_section_provider(Arc::new(|| {
        Some("- [in_progress][high] abc123 Finish bounded todo prompt".to_string())
    }));
    assert!(
        agent
            .build_system_prompt()
            .contains("Finish bounded todo prompt")
    );

    let response = agent
        .run("continue".into())
        .await
        .expect("operation should succeed");
    assert_eq!(response, "OK");

    let prompts = captured_prompts.lock().expect("lock poisoned");
    assert_eq!(prompts.len(), 1);
    assert!(prompts[0].contains("# Session Todos"));
    assert!(prompts[0].contains("Finish bounded todo prompt"));
}

/// Mock model that captures the system prompt from each stream call.
struct CapturingModel {
    responses: Arc<Mutex<Vec<Vec<AgentEvent>>>>,
    captured_system_prompts: Arc<std::sync::Mutex<Vec<String>>>,
    captured_tool_names: Arc<std::sync::Mutex<Vec<Vec<String>>>>,
}

impl CapturingModel {
    fn new(responses: Vec<Vec<AgentEvent>>) -> (Self, Arc<std::sync::Mutex<Vec<String>>>) {
        let captured = Arc::new(std::sync::Mutex::new(Vec::new()));
        let captured_tool_names = Arc::new(std::sync::Mutex::new(Vec::new()));
        (
            Self {
                responses: Arc::new(Mutex::new(responses)),
                captured_system_prompts: captured.clone(),
                captured_tool_names,
            },
            captured,
        )
    }

    fn new_with_tool_capture(
        responses: Vec<Vec<AgentEvent>>,
    ) -> (
        Self,
        Arc<std::sync::Mutex<Vec<String>>>,
        Arc<std::sync::Mutex<Vec<Vec<String>>>>,
    ) {
        let captured = Arc::new(std::sync::Mutex::new(Vec::new()));
        let captured_tool_names = Arc::new(std::sync::Mutex::new(Vec::new()));
        (
            Self {
                responses: Arc::new(Mutex::new(responses)),
                captured_system_prompts: captured.clone(),
                captured_tool_names: captured_tool_names.clone(),
            },
            captured,
            captured_tool_names,
        )
    }
}

#[async_trait]
impl LanguageModel for CapturingModel {
    async fn stream(&self, messages: &[Message]) -> ProviderResult<Receiver<AgentEvent>> {
        for msg in messages {
            if let Message::System { content, .. } = msg {
                self.captured_system_prompts
                    .lock()
                    .expect("lock poisoned")
                    .push(content.clone());
            }
        }
        let (tx, rx) = mpsc::channel(64);
        let responses = self.responses.clone();
        tokio::spawn(async move {
            let mut responses = responses.lock().await;
            let events = responses.pop_front().unwrap_or_default();
            for event in events {
                tx.send(event).await.expect("receiver dropped");
            }
        });
        Ok(rx)
    }

    async fn stream_with_tools(
        &self,
        messages: &[Message],
        tools: &[ToolDefinition],
    ) -> ProviderResult<Receiver<AgentEvent>> {
        self.captured_tool_names
            .lock()
            .expect("lock poisoned")
            .push(tools.iter().map(|tool| tool.name.clone()).collect());
        self.stream(messages).await
    }
}

struct CapturingMessagesModel {
    responses: Arc<Mutex<Vec<Vec<AgentEvent>>>>,
    captured_messages: Arc<std::sync::Mutex<Vec<Vec<Message>>>>,
}

impl CapturingMessagesModel {
    fn new(responses: Vec<Vec<AgentEvent>>) -> (Self, Arc<std::sync::Mutex<Vec<Vec<Message>>>>) {
        let captured_messages = Arc::new(std::sync::Mutex::new(Vec::new()));
        (
            Self {
                responses: Arc::new(Mutex::new(responses)),
                captured_messages: captured_messages.clone(),
            },
            captured_messages,
        )
    }
}

#[async_trait]
impl LanguageModel for CapturingMessagesModel {
    async fn stream(&self, _messages: &[Message]) -> ProviderResult<Receiver<AgentEvent>> {
        let (tx, rx) = mpsc::channel(64);
        let responses = self.responses.clone();
        tokio::spawn(async move {
            let mut responses = responses.lock().await;
            let events = responses.pop_front().unwrap_or_default();
            for event in events {
                tx.send(event).await.expect("receiver dropped");
            }
        });
        Ok(rx)
    }

    async fn stream_with_tools(
        &self,
        messages: &[Message],
        _tools: &[ToolDefinition],
    ) -> ProviderResult<Receiver<AgentEvent>> {
        self.captured_messages
            .lock()
            .expect("lock poisoned")
            .push(messages.to_vec());
        self.stream(messages).await
    }
}

fn stable_part(prompt: &str) -> &str {
    for marker in ["# Runtime Context", "# Context", "# User Preferences"] {
        if let Some(pos) = prompt.find(marker) {
            return &prompt[..pos];
        }
    }
    prompt
}

#[tokio::test]
async fn test_tool_presentation_policy_syncs_prompt_and_provider_definitions() {
    let response_events = vec![
        AgentEvent::TurnStart,
        AgentEvent::TextDelta { delta: "OK".into() },
        AgentEvent::TurnEnd {
            stop_reason: StopReason::EndTurn,
            usage: Usage::default(),
        },
    ];

    let (model, captured_prompts, captured_tool_names) =
        CapturingModel::new_with_tool_capture(vec![response_events]);
    let execution_log = Arc::new(Mutex::new(Vec::new()));
    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(FamilyMockTool {
        tool_name: "read".into(),
        family: ToolFamily::File,
        always_on: true,
        execution_log: execution_log.clone(),
    }));
    registry.register(Arc::new(FamilyMockTool {
        tool_name: "git_status".into(),
        family: ToolFamily::Git,
        always_on: false,
        execution_log: execution_log.clone(),
    }));
    registry.register(Arc::new(FamilyMockTool {
        tool_name: "web_search".into(),
        family: ToolFamily::Network,
        always_on: false,
        execution_log,
    }));

    let mut agent =
        Agent::with_security(Arc::new(model), registry, None, None, PathBuf::from("/tmp"));
    agent.set_tool_presentation_policy(ToolPresentationPolicy::with_families([ToolFamily::Git]));

    let response = agent
        .run("status".into())
        .await
        .expect("operation should succeed");
    assert_eq!(response, "OK");

    let prompts = captured_prompts.lock().expect("lock poisoned");
    assert_eq!(prompts.len(), 1);
    assert!(prompts[0].contains("## git_status"));
    assert!(prompts[0].contains("## read"));
    assert!(!prompts[0].contains("## web_search"));

    let tool_names = captured_tool_names.lock().expect("lock poisoned");
    assert_eq!(
        tool_names.as_slice(),
        &[vec![String::from("git_status"), String::from("read")]]
    );
}

#[tokio::test]
async fn test_unpresented_registered_tool_returns_recoverable_error_without_execution() {
    let call = ToolCall {
        id: "call-1".into(),
        name: "git_status".into(),
        input: serde_json::json!({}),
    };
    let responses = vec![
        vec![
            AgentEvent::TurnStart,
            AgentEvent::ToolCall {
                call,
                provenance: Default::default(),
                summary_fields: vec![],
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::ToolUse,
                usage: Usage::default(),
            },
        ],
        vec![
            AgentEvent::TurnStart,
            AgentEvent::TextDelta {
                delta: "done".into(),
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::EndTurn,
                usage: Usage::default(),
            },
        ],
    ];

    let execution_log = Arc::new(Mutex::new(Vec::new()));
    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(FamilyMockTool {
        tool_name: "read".into(),
        family: ToolFamily::File,
        always_on: true,
        execution_log: execution_log.clone(),
    }));
    registry.register(Arc::new(FamilyMockTool {
        tool_name: "git_status".into(),
        family: ToolFamily::Git,
        always_on: false,
        execution_log: execution_log.clone(),
    }));

    let mut agent = Agent::with_security(
        Arc::new(MockModel::new(responses)),
        registry,
        None,
        None,
        PathBuf::from("/tmp"),
    );
    agent.set_tool_presentation_policy(ToolPresentationPolicy::always_on());

    let response = agent
        .run("status".into())
        .await
        .expect("operation should succeed");
    assert_eq!(response, "done");
    assert!(
        execution_log.lock().await.is_empty(),
        "unpresented registered tool must not execute"
    );
}

#[tokio::test]
async fn test_disclosed_backend_updates_provider_schema() {
    let response_events = vec![
        AgentEvent::TurnStart,
        AgentEvent::TextDelta { delta: "OK".into() },
        AgentEvent::TurnEnd {
            stop_reason: StopReason::EndTurn,
            usage: Usage::default(),
        },
    ];
    let (model, captured_tools) = ToolDefinitionCapturingModel::new(vec![response_events]);
    let execution_log = Arc::new(Mutex::new(Vec::new()));
    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(BackendMockTool {
        execution_log: execution_log.clone(),
    }));

    let mut agent =
        Agent::with_security(Arc::new(model), registry, None, None, PathBuf::from("/tmp"));
    agent.set_tool_presentation_policy(
        ToolPresentationPolicy::always_on().disclose_backend("fetch_url", "browser_page"),
    );

    let response = agent
        .run("read browser page".into())
        .await
        .expect("operation should succeed");
    assert_eq!(response, "OK");

    let captured = captured_tools.lock().expect("lock poisoned");
    let fetch_definition = captured[0]
        .iter()
        .find(|tool| tool.name == "fetch_url")
        .expect("fetch_url should be presented by backend disclosure");
    let access_enum = fetch_definition
        .parameters
        .pointer("/properties/access/enum")
        .and_then(Value::as_array)
        .expect("access enum");
    assert!(access_enum.iter().any(|value| value == "browser"));
}

#[tokio::test]
async fn test_disclosed_browser_backend_still_requires_permission_allow() {
    let call = ToolCall {
        id: "call-1".into(),
        name: "fetch_url".into(),
        input: serde_json::json!({
            "url": "https://example.com/private",
            "access": "browser"
        }),
    };
    let responses = vec![
        vec![
            AgentEvent::TurnStart,
            AgentEvent::ToolCall {
                call,
                provenance: Default::default(),
                summary_fields: vec![],
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::ToolUse,
                usage: Usage::default(),
            },
        ],
        vec![
            AgentEvent::TurnStart,
            AgentEvent::TextDelta {
                delta: "done".into(),
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::EndTurn,
                usage: Usage::default(),
            },
        ],
    ];

    let execution_log = Arc::new(Mutex::new(Vec::new()));
    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(BackendMockTool {
        execution_log: execution_log.clone(),
    }));

    let mut engine = PermissionEngine::empty();
    engine.add_rule(talos_permission::PermissionRule::new_nature(
        ToolNature::Network,
        None,
        None,
        PermissionDecision::Deny("network blocked".into()),
    ));

    let mut agent = Agent::with_security(
        Arc::new(MockModel::new(responses)),
        registry,
        Some(Arc::new(engine)),
        None,
        PathBuf::from("/tmp"),
    );
    agent.set_tool_presentation_policy(
        ToolPresentationPolicy::with_families([ToolFamily::Network])
            .disclose_backend("fetch_url", "browser_page"),
    );

    let response = agent
        .run("read browser page".into())
        .await
        .expect("operation should succeed");
    assert_eq!(response, "done");
    assert!(
        execution_log.lock().await.is_empty(),
        "backend disclosure must not bypass permission denial"
    );
}

#[tokio::test]
async fn test_undisclosed_backend_returns_recoverable_error_without_execution() {
    let call = ToolCall {
        id: "call-1".into(),
        name: "fetch_url".into(),
        input: serde_json::json!({
            "url": "https://example.com",
            "access": "browser"
        }),
    };
    let responses = vec![
        vec![
            AgentEvent::TurnStart,
            AgentEvent::ToolCall {
                call,
                provenance: Default::default(),
                summary_fields: vec![],
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::ToolUse,
                usage: Usage::default(),
            },
        ],
        vec![
            AgentEvent::TurnStart,
            AgentEvent::TextDelta {
                delta: "done".into(),
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::EndTurn,
                usage: Usage::default(),
            },
        ],
    ];

    let execution_log = Arc::new(Mutex::new(Vec::new()));
    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(BackendMockTool {
        execution_log: execution_log.clone(),
    }));

    let mut agent = Agent::with_security(
        Arc::new(MockModel::new(responses)),
        registry,
        None,
        None,
        PathBuf::from("/tmp"),
    );
    agent
        .set_tool_presentation_policy(ToolPresentationPolicy::with_families([ToolFamily::Network]));

    let response = agent
        .run("read browser page".into())
        .await
        .expect("operation should succeed");
    assert_eq!(response, "done");
    assert!(
        execution_log.lock().await.is_empty(),
        "undisclosed backend must not execute"
    );
}

#[tokio::test]
async fn test_tool_continuation_discloses_backend_for_next_provider_call() {
    let call = ToolCall {
        id: "call-1".into(),
        name: "fetch_url".into(),
        input: serde_json::json!({
            "url": "https://example.com/private",
            "needs_browser": true
        }),
    };
    let responses = vec![
        vec![
            AgentEvent::TurnStart,
            AgentEvent::ToolCall {
                call,
                provenance: Default::default(),
                summary_fields: vec![],
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::ToolUse,
                usage: Usage::default(),
            },
        ],
        vec![
            AgentEvent::TurnStart,
            AgentEvent::TextDelta {
                delta: "done".into(),
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::EndTurn,
                usage: Usage::default(),
            },
        ],
    ];

    let (model, captured_tools) = ToolDefinitionCapturingModel::new(responses);
    let execution_log = Arc::new(Mutex::new(Vec::new()));
    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(BackendMockTool {
        execution_log: execution_log.clone(),
    }));

    let mut agent =
        Agent::with_security(Arc::new(model), registry, None, None, PathBuf::from("/tmp"));
    agent
        .set_tool_presentation_policy(ToolPresentationPolicy::with_families([ToolFamily::Network]));

    let response = agent
        .run("read private page".into())
        .await
        .expect("operation should succeed");
    assert_eq!(response, "done");
    assert_eq!(execution_log.lock().await.len(), 1);

    let captured = captured_tools.lock().expect("lock poisoned");
    assert_eq!(captured.len(), 2, "provider should be called twice");
    let first_fetch = captured[0]
        .iter()
        .find(|tool| tool.name == "fetch_url")
        .expect("fetch_url first call");
    let first_enum = first_fetch
        .parameters
        .pointer("/properties/access/enum")
        .and_then(Value::as_array)
        .expect("first access enum");
    assert!(!first_enum.iter().any(|value| value == "browser"));

    let second_fetch = captured[1]
        .iter()
        .find(|tool| tool.name == "fetch_url")
        .expect("fetch_url second call");
    let second_enum = second_fetch
        .parameters
        .pointer("/properties/access/enum")
        .and_then(Value::as_array)
        .expect("second access enum");
    assert!(second_enum.iter().any(|value| value == "browser"));
}

#[tokio::test]
async fn test_tool_continuation_discloses_tool_for_next_provider_call() {
    let call = ToolCall {
        id: "call-1".into(),
        name: "fetch_url".into(),
        input: serde_json::json!({
            "url": "https://example.com/api"
        }),
    };
    let responses = vec![
        vec![
            AgentEvent::TurnStart,
            AgentEvent::ToolCall {
                call,
                provenance: Default::default(),
                summary_fields: vec![],
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::ToolUse,
                usage: Usage::default(),
            },
        ],
        vec![
            AgentEvent::TurnStart,
            AgentEvent::TextDelta {
                delta: "done".into(),
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::EndTurn,
                usage: Usage::default(),
            },
        ],
    ];

    let (model, captured_tools) = ToolDefinitionCapturingModel::new(responses);
    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(AdvancedHttpDisclosureTool));
    registry.register(Arc::new(FamilyMockTool {
        tool_name: "http_request".to_string(),
        family: ToolFamily::AdvancedNetwork,
        always_on: false,
        execution_log: Arc::new(Mutex::new(Vec::new())),
    }));

    let agent = Agent::with_security(Arc::new(model), registry, None, None, PathBuf::from("/tmp"));

    let response = agent
        .run("fetch with advanced HTTP if needed".into())
        .await
        .expect("operation should succeed");
    assert_eq!(response, "done");

    let captured = captured_tools.lock().expect("lock poisoned");
    assert_eq!(captured.len(), 2, "provider should be called twice");
    assert!(captured[0].iter().any(|tool| tool.name == "fetch_url"));
    assert!(
        !captured[0].iter().any(|tool| tool.name == "http_request"),
        "advanced HTTP should not be visible before disclosure"
    );
    assert!(
        captured[1].iter().any(|tool| tool.name == "http_request"),
        "tool continuation should disclose http_request on the next call"
    );
}

#[tokio::test]
#[allow(deprecated)]
async fn test_stable_prefix_identical_across_turns() {
    let response_events = vec![
        AgentEvent::TurnStart,
        AgentEvent::TextDelta { delta: "OK".into() },
        AgentEvent::TurnEnd {
            stop_reason: StopReason::EndTurn,
            usage: Usage::default(),
        },
    ];

    let all_responses = vec![
        response_events.clone(),
        response_events.clone(),
        response_events.clone(),
    ];

    let (model, captured) = CapturingModel::new(all_responses);
    let agent = Agent::new(Arc::new(model), ToolRegistry::new());

    // Run 3 turns
    let _ = agent
        .run("turn 1".into())
        .await
        .expect("operation should succeed");
    let _ = agent
        .run("turn 2".into())
        .await
        .expect("operation should succeed");
    let _ = agent
        .run("turn 3".into())
        .await
        .expect("operation should succeed");

    let prompts = captured.lock().expect("lock poisoned");
    assert_eq!(prompts.len(), 3, "should have 3 system prompts");

    // Extract the stable prefix portion (everything before "# Context" or "# Runtime Context")
    // The stable prefix is Identity + Tools + Skills, which ends before the dynamic sections.
    fn stable_part(prompt: &str) -> &str {
        // Find the start of the first dynamic section
        for marker in ["# Runtime Context", "# Context", "# User Preferences"] {
            if let Some(pos) = prompt.find(marker) {
                return &prompt[..pos];
            }
        }
        prompt
    }

    let stable_0 = stable_part(&prompts[0]);
    let stable_1 = stable_part(&prompts[1]);
    let stable_2 = stable_part(&prompts[2]);

    assert_eq!(
        stable_0, stable_1,
        "stable prefix should be identical between turn 1 and 2"
    );
    assert_eq!(
        stable_1, stable_2,
        "stable prefix should be identical between turn 2 and 3"
    );
}

#[tokio::test]
#[allow(deprecated)]
async fn test_bash_compression_does_not_change_stable_prefix() {
    let response_events = vec![
        AgentEvent::TurnStart,
        AgentEvent::TextDelta { delta: "OK".into() },
        AgentEvent::TurnEnd {
            stop_reason: StopReason::EndTurn,
            usage: Usage::default(),
        },
    ];

    let (plain_model, plain_prompts) = CapturingModel::new(vec![response_events.clone()]);
    let plain_agent = Agent::new(Arc::new(plain_model), ToolRegistry::new());
    let _ = plain_agent
        .run("plain".into())
        .await
        .expect("operation should succeed");

    let (compressed_model, compressed_prompts) = CapturingModel::new(vec![response_events]);
    let compressed_agent =
        Agent::new(Arc::new(compressed_model), ToolRegistry::new()).with_bash_compression(true);
    let _ = compressed_agent
        .run("compressed".into())
        .await
        .expect("operation should succeed");

    let plain_prompts = plain_prompts.lock().expect("lock poisoned");
    let compressed_prompts = compressed_prompts.lock().expect("lock poisoned");
    assert_eq!(plain_prompts.len(), 1);
    assert_eq!(compressed_prompts.len(), 1);
    assert_eq!(
        stable_part(&plain_prompts[0]),
        stable_part(&compressed_prompts[0]),
        "bash compression must not alter stable-prefix bytes"
    );
}

#[cfg(unix)]
#[tokio::test]
#[allow(deprecated)]
async fn bash_compression_keeps_both_large_streams_and_capture_loss() {
    use talos_core::tool::{ToolContribution, ToolContributionSource};
    let root = tempfile::tempdir().expect("workspace");
    let mut registry = ToolRegistry::new();
    registry
        .register_builtin_contributions([ToolContribution::new(
            ToolContributionSource::new("talos-tools:bash"),
            Arc::new(talos_tools::BashTool::new(root.path().into())),
        )])
        .expect("builtin");
    let command = "printf OUT_HEAD; head -c 1100000 /dev/zero | tr '\\000' x; printf OUT_TAIL; { printf ERR_HEAD; head -c 1100000 /dev/zero | tr '\\000' y; printf '%040d' 0 | tr 0 '\\n'; printf ERR_TAIL; } >&2";
    let (model, captured) = CapturingMessagesModel::new(vec![
        vec![
            AgentEvent::TurnStart,
            AgentEvent::ToolCall {
                call: ToolCall {
                    id: "compressed".into(),
                    name: "bash".into(),
                    input: serde_json::json!({"command":command}),
                },
                provenance: Default::default(),
                summary_fields: vec![],
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::ToolUse,
                usage: Usage::default(),
            },
        ],
        text_done_events("done"),
    ]);
    let agent = Agent::new(Arc::new(model), registry).with_bash_compression(true);
    agent.run("run".into()).await.expect("turn");
    let captured = captured.lock().expect("messages");
    let result = captured[1]
        .iter()
        .find_map(|m| match m {
            Message::Tool { result } => Some(result),
            _ => None,
        })
        .expect("provider result");
    assert!(!result.is_error);
    assert!(result.content.len() <= 4000);
    for marker in [
        "OUT_HEAD",
        "OUT_TAIL",
        "ERR_HEAD",
        "ERR_TAIL",
        "exit_code: 0",
    ] {
        assert!(result.content.contains(marker), "missing {marker}");
    }
    assert_eq!(
        result.content.matches("bytes lost during capture").count(),
        2
    );
    assert!(!result.content.contains("/export"));
}

#[tokio::test]
#[allow(deprecated)]
async fn test_bash_compression_preserves_ui_result_and_compresses_model_context() {
    let long_output = (0..50)
        .map(|i| format!("row-{i:03}"))
        .collect::<Vec<_>>()
        .join("\n");
    let responses = vec![
        vec![
            AgentEvent::TurnStart,
            AgentEvent::ToolCall {
                call: ToolCall {
                    id: "call_bash".into(),
                    name: "bash".into(),
                    input: serde_json::json!({ "command": "generate output" }),
                },
                provenance: Default::default(),
                summary_fields: vec![],
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::ToolUse,
                usage: Usage::default(),
            },
        ],
        vec![
            AgentEvent::TurnStart,
            AgentEvent::TextDelta {
                delta: "done".into(),
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::EndTurn,
                usage: Usage::default(),
            },
        ],
    ];
    let (model, captured_messages) = CapturingMessagesModel::new(responses);
    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(TimedMockTool {
        tool_name: "bash".into(),
        read_only: true,
        delay_ms: 0,
        result: ToolExecutionResult::success(long_output.clone()),
        execution_log: Arc::new(Mutex::new(Vec::new())),
    }));
    let agent = Agent::new(Arc::new(model), registry).with_bash_compression(true);
    let (tx, mut rx) = mpsc::unbounded_channel::<AgentEvent>();

    let (_response, _new_messages) = agent
        .run_streaming("run bash".into(), vec![], tx)
        .await
        .expect("operation should succeed");

    let captured = captured_messages.lock().expect("lock poisoned");
    assert_eq!(captured.len(), 2, "tool turn should call provider twice");
    let model_tool_result = captured[1]
        .iter()
        .find_map(|message| match message {
            Message::Tool { result } => Some(result),
            _ => None,
        })
        .expect("second provider call should include model-facing tool result");
    assert!(model_tool_result.content.contains("first 20 lines omitted"));
    assert!(!model_tool_result.content.contains("/export"));
    assert!(model_tool_result.content.contains("row-020"));
    assert!(model_tool_result.content.contains("row-049"));
    assert!(!model_tool_result.content.contains("row-000"));
    assert!(!model_tool_result.content.contains("row-019"));

    let mut ui_tool_result = None;
    while let Ok(event) = rx.try_recv() {
        if let AgentEvent::ToolResult { result, .. } = event {
            ui_tool_result = Some(result);
        }
    }
    let ui_tool_result = ui_tool_result.expect("UI should receive full tool result event");
    assert_eq!(ui_tool_result.content, long_output);
}

#[tokio::test]
#[allow(deprecated)]
async fn test_stable_prefix_changes_after_set_tools() {
    let response_events = vec![
        AgentEvent::TurnStart,
        AgentEvent::TextDelta { delta: "OK".into() },
        AgentEvent::TurnEnd {
            stop_reason: StopReason::EndTurn,
            usage: Usage::default(),
        },
    ];

    let (model, captured) =
        CapturingModel::new(vec![response_events.clone(), response_events.clone()]);
    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(FamilyMockTool {
        tool_name: "new_tool".into(),
        family: ToolFamily::Extension,
        always_on: true,
        execution_log: Arc::new(Mutex::new(Vec::new())),
    }));
    let mut agent = Agent::new(Arc::new(model), registry);

    // Run first turn
    let _ = agent
        .run("turn 1".into())
        .await
        .expect("operation should succeed");

    // Change tools — should invalidate cache
    agent.set_tools(vec![
        ToolDescription {
            name: "new_tool".into(),
            description: "A new tool".into(),
            ..Default::default()
        },
        ToolDescription {
            name: "todo_create".into(),
            ..Default::default()
        },
    ]);

    // Run second turn
    let _ = agent
        .run("turn 2".into())
        .await
        .expect("operation should succeed");

    let prompts = captured.lock().expect("lock poisoned");
    assert_eq!(prompts.len(), 2, "should have 2 system prompts");

    fn stable_part(prompt: &str) -> &str {
        for marker in ["# Runtime Context", "# Context", "# User Preferences"] {
            if let Some(pos) = prompt.find(marker) {
                return &prompt[..pos];
            }
        }
        prompt
    }

    let stable_0 = stable_part(&prompts[0]);
    let stable_1 = stable_part(&prompts[1]);

    assert!(stable_0.contains("Mock tool with family metadata"));
    assert!(stable_1.contains("A new tool"));
    assert!(!stable_1.contains("todo_create"));
    assert_ne!(
        stable_0, stable_1,
        "stable prefix should differ after set_tools()"
    );
    assert!(
        stable_1.contains("new_tool"),
        "new stable prefix should contain the new tool"
    );
    agent.set_tools(vec![ToolDescription {
        name: "new_tool".into(),
        description: "   ".into(),
        ..Default::default()
    }]);
    let reset = agent.build_system_prompt();
    assert_eq!(stable_part(&reset), stable_0);
}

#[tokio::test]
#[allow(deprecated)]
async fn test_stable_prefix_changes_after_set_skill_index() {
    let response_events = vec![
        AgentEvent::TurnStart,
        AgentEvent::TextDelta { delta: "OK".into() },
        AgentEvent::TurnEnd {
            stop_reason: StopReason::EndTurn,
            usage: Usage::default(),
        },
    ];

    let (model, captured) =
        CapturingModel::new(vec![response_events.clone(), response_events.clone()]);
    let mut agent = Agent::new(Arc::new(model), ToolRegistry::new());

    let _ = agent
        .run("turn 1".into())
        .await
        .expect("operation should succeed");

    agent.set_skill_index(vec![SkillIndex {
        name: "new-skill".into(),
        description: "A new skill".into(),
        triggers: vec!["new".into()],
        estimated_tokens: 0,
        source: talos_skill::SkillSource::Project,
    }]);

    let _ = agent
        .run("turn 2".into())
        .await
        .expect("operation should succeed");

    let prompts = captured.lock().expect("lock poisoned");
    assert_eq!(prompts.len(), 2);

    fn stable_part(prompt: &str) -> &str {
        for marker in ["# Runtime Context", "# Context", "# User Preferences"] {
            if let Some(pos) = prompt.find(marker) {
                return &prompt[..pos];
            }
        }
        prompt
    }

    let stable_0 = stable_part(&prompts[0]);
    let stable_1 = stable_part(&prompts[1]);

    assert_ne!(
        stable_0, stable_1,
        "stable prefix should differ after set_skill_index()"
    );
    assert!(
        stable_1.contains("new-skill"),
        "new stable prefix should contain the new skill"
    );
}

#[test]
fn test_build_stable_prefix_and_dynamic_suffix() {
    use crate::prompt::SystemPromptBuilder;

    let builder = SystemPromptBuilder::new()
        .with_tools(vec![ToolDescription {
            name: "read".into(),
            description: "Read a file".into(),
            ..Default::default()
        }])
        .with_skill_index(vec![SkillIndex {
            name: "test-skill".into(),
            description: "A test skill".into(),
            triggers: vec!["test".into()],
            estimated_tokens: 0,
            source: talos_skill::SkillSource::Project,
        }]);

    let stable = builder.build_stable_prefix();
    let dynamic = builder.build_dynamic_suffix();

    // Stable prefix should contain Identity, Tools, Skills
    assert!(stable.contains("# Identity"));
    assert!(stable.contains("# Tools"));
    assert!(stable.contains("## read"));
    assert!(stable.contains("# Skills"));
    assert!(stable.contains("test-skill"));

    // Stable prefix should NOT contain dynamic sections
    assert!(!stable.contains("# Runtime Context"));

    // Dynamic suffix should contain Runtime Context
    assert!(dynamic.contains("# Runtime Context"));
    assert!(dynamic.contains("unix_seconds="));

    // Combined should equal full build
    let combined = if stable.is_empty() {
        dynamic.clone()
    } else if dynamic.is_empty() {
        stable.clone()
    } else {
        format!("{stable}\n{dynamic}")
    };
    let full = builder.build();
    assert_eq!(combined, full);
}

struct CapturingMockModel {
    responses: Arc<Mutex<Vec<Vec<AgentEvent>>>>,
    captured_messages: Arc<Mutex<Vec<Vec<Message>>>>,
}

impl CapturingMockModel {
    fn new(responses: Vec<Vec<AgentEvent>>) -> (Self, Arc<Mutex<Vec<Vec<Message>>>>) {
        let captured = Arc::new(Mutex::new(Vec::new()));
        let model = Self {
            responses: Arc::new(Mutex::new(responses)),
            captured_messages: captured.clone(),
        };
        (model, captured)
    }
}

#[async_trait]
impl LanguageModel for CapturingMockModel {
    async fn stream(&self, messages: &[Message]) -> ProviderResult<Receiver<AgentEvent>> {
        self.captured_messages.lock().await.push(messages.to_vec());
        let (tx, rx) = mpsc::channel(64);
        let responses = self.responses.clone();
        tokio::spawn(async move {
            let mut responses = responses.lock().await;
            let events = responses.pop_front().unwrap_or_default();
            for event in events {
                tx.send(event).await.expect("receiver dropped");
            }
        });
        Ok(rx)
    }
}

struct TestReadImageTool;

#[async_trait]
impl AgentTool for TestReadImageTool {
    fn name(&self) -> &str {
        "read_image"
    }
    fn description(&self) -> &str {
        "test read_image"
    }
    fn parameters(&self) -> Value {
        serde_json::json!({"type": "object", "properties": {"path": {"type": "string"}}})
    }
    fn is_read_only(&self) -> bool {
        true
    }
    fn nature(&self) -> ToolNature {
        ToolNature::Read
    }
    fn family(&self) -> ToolFamily {
        ToolFamily::File
    }
    fn permission_profile(&self, input: &Value) -> Vec<ToolPermissionFacet> {
        match input.get("path").and_then(Value::as_str) {
            Some(path) => vec![ToolPermissionFacet::with_resource(
                ToolNature::Read,
                path,
                ToolResourceKind::Path,
            )],
            None => vec![ToolPermissionFacet::new(ToolNature::Read)],
        }
    }
    async fn execute(&self, _input: Value) -> ToolExecutionResult {
        ToolExecutionResult::success("[Image read: test.png]")
    }
    async fn execute_with_output(&self, _input: Value) -> ToolExecutionOutput {
        ToolExecutionOutput {
            result: ToolExecutionResult::success("[Image read: test.png (8 bytes, image/png)]"),
            next_provider_parts: vec![ContentPart::Image {
                path: PathBuf::from("test.png"),
                mime: "image/png".to_string(),
                byte_count: 8,
                content_digest: ContentDigest::default(),
            }],
        }
    }

    async fn execute_authorized_with_output(
        &self,
        input: Value,
        _authorizations: &[talos_core::tool::ToolExecutionAuthorization],
    ) -> ToolExecutionOutput {
        self.execute_with_output(input).await
    }
}

fn image_continuation_events() -> Vec<AgentEvent> {
    vec![
        AgentEvent::ToolCall {
            call: ToolCall {
                id: "call_1".into(),
                name: "read_image".into(),
                input: serde_json::json!({"path": "test.png"}),
            },
            provenance: Default::default(),
            summary_fields: vec!["path".into()],
        },
        AgentEvent::TurnEnd {
            stop_reason: StopReason::ToolUse,
            usage: Usage::default(),
        },
    ]
}

fn text_done_events(text: &str) -> Vec<AgentEvent> {
    vec![
        AgentEvent::TextDelta { delta: text.into() },
        AgentEvent::TurnEnd {
            stop_reason: StopReason::EndTurn,
            usage: Usage::default(),
        },
    ]
}

#[tokio::test]
async fn continuation_image_appears_once_in_next_provider_request() {
    let workspace = tempfile::tempdir().expect("fixture workspace");
    let (model, captured) = CapturingMockModel::new(vec![
        image_continuation_events(),
        text_done_events("described the image"),
    ]);
    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(TestReadImageTool));
    let mut agent = Agent::with_security_and_hooks(
        Arc::new(model),
        registry,
        Some(Arc::new(PermissionEngine::with_workspace_root(
            workspace.path().to_path_buf(),
        ))),
        None,
        workspace.path().to_path_buf(),
        Arc::new(HookRegistry::new()),
    );
    agent.set_image_input_supported(true);

    let (event_tx, _event_rx) = mpsc::unbounded_channel();
    let result = agent
        .run_streaming("read the image".into(), vec![], event_tx)
        .await;
    assert!(result.is_ok());

    let calls = captured.lock().await;
    assert_eq!(calls.len(), 2, "exactly 2 provider calls");

    // First call: no image
    let first = &calls[0];
    assert!(
        !first
            .iter()
            .any(|m| matches!(m, Message::Multimodal { .. })),
        "first provider call must not contain Multimodal"
    );

    // Second call: image present as last message
    let second = &calls[1];
    assert!(
        second
            .iter()
            .any(|m| matches!(m, Message::Multimodal { parts } if parts.iter().any(|p| matches!(p, ContentPart::Image { .. })))),
        "second provider call must contain Multimodal with Image"
    );
}

#[tokio::test]
async fn continuation_image_consumed_after_second_call() {
    let workspace = tempfile::tempdir().expect("fixture workspace");
    let read_tool_call = vec![
        AgentEvent::ToolCall {
            call: ToolCall {
                id: "call_read".into(),
                name: "read".into(),
                input: serde_json::json!({"path": "file.txt"}),
            },
            provenance: Default::default(),
            summary_fields: vec![],
        },
        AgentEvent::TurnEnd {
            stop_reason: StopReason::ToolUse,
            usage: Usage::default(),
        },
    ];

    let (model, captured) = CapturingMockModel::new(vec![
        image_continuation_events(),
        read_tool_call,
        text_done_events("done"),
    ]);
    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(TestReadImageTool));
    registry.register(Arc::new(TimedMockTool {
        tool_name: "read".into(),
        read_only: true,
        delay_ms: 0,
        result: ToolExecutionResult::success("file content"),
        execution_log: Arc::new(Mutex::new(Vec::new())),
    }));
    let mut agent = Agent::with_security_and_hooks(
        Arc::new(model),
        registry,
        Some(Arc::new(PermissionEngine::with_workspace_root(
            workspace.path().to_path_buf(),
        ))),
        None,
        workspace.path().to_path_buf(),
        Arc::new(HookRegistry::new()),
    );
    agent.set_image_input_supported(true);

    let (event_tx, _event_rx) = mpsc::unbounded_channel();
    let result = agent
        .run_streaming("read the image then the file".into(), vec![], event_tx)
        .await;
    assert!(result.is_ok());

    let calls = captured.lock().await;
    assert_eq!(calls.len(), 3, "exactly 3 provider calls");

    assert!(
        !calls[0]
            .iter()
            .any(|m| matches!(m, Message::Multimodal { .. })),
        "first call must not have image"
    );
    assert!(
        calls[1].iter().any(|m| matches!(m, Message::Multimodal { parts } if parts.iter().any(|p| matches!(p, ContentPart::Image { .. })))),
        "second call must have image (one-shot)"
    );
    assert!(
        !calls[2].iter().any(|m| matches!(m, Message::Multimodal { parts } if parts.iter().any(|p| matches!(p, ContentPart::Image { .. })))),
        "third call must NOT have image (consumed)"
    );
}

struct TestEphemeralImageTool;

#[async_trait]
impl AgentTool for TestEphemeralImageTool {
    fn name(&self) -> &str {
        "prepared_fixture"
    }
    fn description(&self) -> &str {
        "ephemeral fixture"
    }
    fn parameters(&self) -> Value {
        serde_json::json!({"type":"object"})
    }
    fn requires_original_invocation(&self) -> bool {
        true
    }
    async fn execute(&self, _: Value) -> ToolExecutionResult {
        panic!("legacy route forbidden")
    }
    async fn prepare_original_invocation(
        &self,
        _: talos_core::tool::BrowserRawArguments,
    ) -> Result<
        Box<dyn talos_core::tool::PreparedToolInvocation>,
        talos_core::tool::PreparedInvocationError,
    > {
        Ok(Box::new(Self))
    }
}

#[async_trait]
impl talos_core::tool::PreparedToolInvocation for TestEphemeralImageTool {
    async fn authorize(
        self: Box<Self>,
    ) -> Result<
        Box<dyn talos_core::tool::AuthorizedToolInvocation>,
        talos_core::tool::PreparedInvocationError,
    > {
        Ok(self)
    }
}

#[async_trait]
impl talos_core::tool::AuthorizedToolInvocation for TestEphemeralImageTool {
    async fn execute(self: Box<Self>) -> ToolExecutionOutput {
        ToolExecutionOutput::success("image delivered")
    }
    async fn execute_with_attachments(
        self: Box<Self>,
    ) -> talos_core::tool::PreparedExecutionOutput {
        talos_core::tool::PreparedExecutionOutput {
            output: ToolExecutionOutput::success("image delivered"),
            images: vec![
                talos_core::provider::EphemeralImage::png(
                    b"\x89PNG\r\n\x1a\nprivate-image".to_vec(),
                    std::time::Instant::now() + std::time::Duration::from_secs(120),
                )
                .expect("carrier"),
            ],
        }
    }
}

struct EphemeralCapturingModel {
    requests: std::sync::atomic::AtomicUsize,
    counts: Arc<Mutex<Vec<usize>>>,
}

#[async_trait]
impl LanguageModel for EphemeralCapturingModel {
    async fn stream(&self, _: &[Message]) -> ProviderResult<Receiver<AgentEvent>> {
        panic!("prepared route")
    }
    async fn stream_with_ephemeral_images(
        &self,
        messages: &[Message],
        _: &[ToolDefinition],
        _: talos_core::tool::ToolProtocol,
        _: mpsc::UnboundedSender<ProviderProgress>,
        _: &[String],
        images: Vec<talos_core::provider::EphemeralImage>,
    ) -> ProviderResult<ProviderInvocationStream> {
        assert!(
            !serde_json::to_string(messages)
                .expect("durable history")
                .contains("private-image")
        );
        self.counts.lock().await.push(images.len());
        for image in images {
            assert!(image.into_live_png().is_some());
        }
        let (tx, rx) = mpsc::channel(4);
        if self
            .requests
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst)
            == 0
        {
            tx.send(ProviderInvocationEvent::BrowserToolCall {
                id: "image-call".into(),
                name: "prepared_fixture".into(),
                arguments: talos_core::tool::BrowserRawArguments::parse_original(
                    r#"{"operation":"screenshot"}"#,
                )
                .expect("original"),
            })
            .await
            .expect("receiver");
            tx.send(ProviderInvocationEvent::Legacy(AgentEvent::TurnEnd {
                stop_reason: StopReason::ToolUse,
                usage: Usage::default(),
            }))
            .await
            .expect("receiver");
        } else {
            for event in text_done_events("done") {
                tx.send(ProviderInvocationEvent::Legacy(event))
                    .await
                    .expect("receiver");
            }
        }
        Ok(ProviderInvocationStream::original(rx))
    }
}

#[tokio::test]
async fn ephemeral_image_is_one_request_only_and_absent_from_returned_history() {
    let counts = Arc::new(Mutex::new(Vec::new()));
    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(TestEphemeralImageTool));
    let mut agent = Agent::with_security(
        Arc::new(EphemeralCapturingModel {
            requests: std::sync::atomic::AtomicUsize::new(0),
            counts: counts.clone(),
        }),
        registry,
        None,
        None,
        PathBuf::from("/tmp"),
    );
    agent.set_image_input_supported(true);
    let (tx, _) = mpsc::unbounded_channel();
    let first = agent
        .run_streaming("image".into(), vec![], tx)
        .await
        .expect("first turn");
    assert!(!format!("{first:?}").contains("private-image"));
    let (tx, _) = mpsc::unbounded_channel();
    agent
        .run_streaming("next".into(), vec![], tx)
        .await
        .expect("next turn");
    assert_eq!(*counts.lock().await, vec![0, 1, 0]);
}

#[tokio::test]
async fn ephemeral_image_refuses_nonvisual_provider_without_second_dispatch() {
    let counts = Arc::new(Mutex::new(Vec::new()));
    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(TestEphemeralImageTool));
    let agent = Agent::with_security(
        Arc::new(EphemeralCapturingModel {
            requests: std::sync::atomic::AtomicUsize::new(0),
            counts: counts.clone(),
        }),
        registry,
        None,
        None,
        PathBuf::from("/tmp"),
    );
    let (tx, _) = mpsc::unbounded_channel();
    assert!(
        matches!(agent.run_streaming("image".into(), vec![], tx).await,
        Err(AgentError::ToolError(message)) if message.contains("does not support image input"))
    );
    assert_eq!(*counts.lock().await, vec![0]);
}

#[test]
fn ephemeral_image_budget_is_admitted_before_dispatch() {
    let mut agent = Agent::with_security(
        Arc::new(EphemeralCapturingModel {
            requests: std::sync::atomic::AtomicUsize::new(0),
            counts: Arc::new(Mutex::new(Vec::new())),
        }),
        ToolRegistry::new(),
        None,
        None,
        PathBuf::from("/tmp"),
    );
    agent.set_image_input_supported(true);
    let images = vec![
        talos_core::provider::EphemeralImage::png(
            b"\x89PNG\r\n\x1a\nprivate-image".to_vec(),
            std::time::Instant::now() + std::time::Duration::from_secs(120),
        )
        .expect("image"),
    ];
    let mut plan = crate::request_plan::ProviderRequestPlan {
        messages: vec![],
        tool_definitions: vec![],
        estimated_tokens: 100,
        ephemeral_image_tokens: 0,
        snapshot_id: uuid::Uuid::new_v4(),
        omitted_origins: Vec::new(),
        origins: Vec::new(),
        checkpoint_covered_messages: 0,
        omitted_messages: 0,
        omitted_tool_exchanges: 0,
        tool_protocol: talos_core::tool::ToolProtocol::Native,
    };
    assert!(matches!(
        agent.admit_ephemeral_images(&mut plan, &images, Some(100)),
        Err(AgentError::ContextBudgetExceeded { .. })
    ));
    assert!(plan.estimated_tokens > 1124);
    agent
        .admit_ephemeral_images(&mut plan, &images, Some(10_000))
        .expect("budget");
    assert!(plan.estimated_tokens > 1124);
}

#[tokio::test]
async fn batch_limit_rejects_second_read_image_before_execution() {
    let workspace = tempfile::tempdir().expect("fixture workspace");
    let two_read_image_events = vec![
        AgentEvent::ToolCall {
            call: ToolCall {
                id: "call_1".into(),
                name: "read_image".into(),
                input: serde_json::json!({"path": "a.png"}),
            },
            provenance: Default::default(),
            summary_fields: vec!["path".into()],
        },
        AgentEvent::ToolCall {
            call: ToolCall {
                id: "call_2".into(),
                name: "read_image".into(),
                input: serde_json::json!({"path": "b.png"}),
            },
            provenance: Default::default(),
            summary_fields: vec!["path".into()],
        },
        AgentEvent::TurnEnd {
            stop_reason: StopReason::ToolUse,
            usage: Usage::default(),
        },
    ];

    let (model, captured) =
        CapturingMockModel::new(vec![two_read_image_events, text_done_events("done")]);
    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(TestReadImageTool));
    let mut agent = Agent::with_security_and_hooks(
        Arc::new(model),
        registry,
        Some(Arc::new(PermissionEngine::with_workspace_root(
            workspace.path().to_path_buf(),
        ))),
        None,
        workspace.path().to_path_buf(),
        Arc::new(HookRegistry::new()),
    );
    agent.set_image_input_supported(true);

    let (event_tx, _event_rx) = mpsc::unbounded_channel();
    let result = agent
        .run_streaming("read both images".into(), vec![], event_tx)
        .await;
    assert!(result.is_ok());

    let calls = captured.lock().await;
    if calls.len() >= 2 {
        let second = &calls[1];
        let image_msgs: Vec<_> = second
            .iter()
            .filter(|m| matches!(m, Message::Multimodal { parts } if parts.iter().any(|p| matches!(p, ContentPart::Image { .. }))))
            .collect();
        assert_eq!(image_msgs.len(), 1, "only 1 image in second call");

        let tool_results: Vec<_> = second
            .iter()
            .filter_map(|m| match m {
                Message::Tool { result } => Some(result.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(tool_results.len(), 2, "2 tool results");
        assert!(!tool_results[0].is_error, "first read_image succeeds");
        assert!(tool_results[1].is_error, "second read_image rejected");
        assert!(
            tool_results[1].content.contains("Only one image"),
            "second result must explain batch limit: {}",
            tool_results[1].content
        );
    }
}

#[tokio::test]
async fn continuation_image_not_in_persisted_messages() {
    let workspace = tempfile::tempdir().expect("fixture workspace");
    let (model, _captured) =
        CapturingMockModel::new(vec![image_continuation_events(), text_done_events("done")]);
    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(TestReadImageTool));
    let mut agent = Agent::with_security_and_hooks(
        Arc::new(model),
        registry,
        Some(Arc::new(PermissionEngine::with_workspace_root(
            workspace.path().to_path_buf(),
        ))),
        None,
        workspace.path().to_path_buf(),
        Arc::new(HookRegistry::new()),
    );
    agent.set_image_input_supported(true);

    let (event_tx, _event_rx) = mpsc::unbounded_channel();
    let (result, messages) = agent
        .run_for_session_turn("read the image".into(), vec![], event_tx)
        .await;

    assert!(result.is_ok());
    assert!(
        !messages.iter().any(|m| {
            matches!(m, Message::Multimodal { parts } if parts.iter().any(|p| matches!(p, ContentPart::Image { .. })))
        }),
        "persisted messages must not contain image continuation parts"
    );
}

#[tokio::test]
async fn continuation_image_safe_summary_persisted_in_tool_result() {
    let workspace = tempfile::tempdir().expect("fixture workspace");
    let (model, _captured) =
        CapturingMockModel::new(vec![image_continuation_events(), text_done_events("done")]);
    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(TestReadImageTool));
    let mut agent = Agent::with_security_and_hooks(
        Arc::new(model),
        registry,
        Some(Arc::new(PermissionEngine::with_workspace_root(
            workspace.path().to_path_buf(),
        ))),
        None,
        workspace.path().to_path_buf(),
        Arc::new(HookRegistry::new()),
    );
    agent.set_image_input_supported(true);

    let (event_tx, _event_rx) = mpsc::unbounded_channel();
    let (result, messages) = agent
        .run_for_session_turn("read the image".into(), vec![], event_tx)
        .await;

    assert!(result.is_ok());
    let tool_msg = messages.iter().find_map(|m| match m {
        Message::Tool { result } if result.tool_use_id == "call_1" => Some(result),
        _ => None,
    });
    assert!(
        tool_msg.is_some(),
        "persisted messages must contain the read_image tool result"
    );
    let content = &tool_msg.expect("operation should succeed").content;
    assert!(
        content.contains("Image read") && content.contains("image/png"),
        "tool result must contain safe summary: {content}"
    );
    assert!(
        !content.contains("data:") && !content.contains("base64"),
        "tool result must not contain data URL or base64: {content}"
    );
}

struct CapturingFailModel {
    first_events: Vec<AgentEvent>,
    captured_messages: Arc<Mutex<Vec<Vec<Message>>>>,
    call_count: Arc<Mutex<usize>>,
}

impl CapturingFailModel {
    fn new(first_events: Vec<AgentEvent>) -> (Self, Arc<Mutex<Vec<Vec<Message>>>>) {
        let captured = Arc::new(Mutex::new(Vec::new()));
        let count = Arc::new(Mutex::new(0usize));
        let model = Self {
            first_events,
            captured_messages: captured.clone(),
            call_count: count,
        };
        (model, captured)
    }
}

#[async_trait]
impl LanguageModel for CapturingFailModel {
    async fn stream(&self, messages: &[Message]) -> ProviderResult<Receiver<AgentEvent>> {
        let mut count = self.call_count.lock().await;
        *count += 1;
        let call_num = *count;
        drop(count);

        self.captured_messages.lock().await.push(messages.to_vec());

        if call_num >= 2 {
            return Err(ProviderError::NetworkError(
                "simulated provider failure".into(),
            ));
        }

        let (tx, rx) = mpsc::channel(64);
        let events = self.first_events.clone();
        tokio::spawn(async move {
            for event in events {
                tx.send(event).await.expect("receiver dropped");
            }
        });
        Ok(rx)
    }
}

#[tokio::test]
async fn continuation_image_consumed_on_provider_failure() {
    let workspace = tempfile::tempdir().expect("fixture workspace");
    let (model, captured) = CapturingFailModel::new(image_continuation_events());
    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(TestReadImageTool));
    let mut agent = Agent::with_security_and_hooks(
        Arc::new(model),
        registry,
        Some(Arc::new(PermissionEngine::with_workspace_root(
            workspace.path().to_path_buf(),
        ))),
        None,
        workspace.path().to_path_buf(),
        Arc::new(HookRegistry::new()),
    );
    agent.set_image_input_supported(true);

    let (event_tx, _event_rx) = mpsc::unbounded_channel();
    let result = agent
        .run_streaming("read the image".into(), vec![], event_tx)
        .await;

    assert!(result.is_err(), "provider failure should produce an error");

    let calls = captured.lock().await;
    assert_eq!(calls.len(), 2, "exactly 2 provider calls before failure");

    let second = &calls[1];
    let has_image = second.iter().any(|m| {
        matches!(m, Message::Multimodal { parts } if parts.iter().any(|p| matches!(p, ContentPart::Image { .. })))
    });
    assert!(
        has_image,
        "second call must have image (injected before failure)"
    );
    assert_eq!(
        calls.len(),
        2,
        "no third call — continuation consumed by std::mem::take"
    );
}

/// G2: The `consumed_after_second_call` test (3-call sequence) already
/// proves image is consumed after the 2nd call and absent in the 3rd.
/// This test additionally verifies that `run_for_session_turn` returns
/// no image parts even when the turn involves a tool call — proving
/// the continuation overlay is never persisted across turns.
/// The design guarantee: `pending_continuation_parts` is a local Vec
/// in `run_inner`, dropped when the function returns.
#[tokio::test]
async fn continuation_not_resent_in_separate_turn_messages() {
    let (model, _captured) =
        CapturingMockModel::new(vec![image_continuation_events(), text_done_events("done")]);
    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(TestReadImageTool));
    let mut agent = Agent::with_security_and_hooks(
        Arc::new(model),
        registry,
        Some(Arc::new(PermissionEngine::with_workspace_root(
            PathBuf::from("/tmp"),
        ))),
        None,
        PathBuf::from("/tmp"),
        Arc::new(HookRegistry::new()),
    );
    agent.set_image_input_supported(true);

    let (event_tx, _event_rx) = mpsc::unbounded_channel();
    let (result, messages) = agent
        .run_for_session_turn("read the image".into(), vec![], event_tx)
        .await;

    assert!(result.is_ok());
    assert!(
        !messages.iter().any(|m| {
            matches!(m, Message::Multimodal { parts } if parts.iter().any(|p| matches!(p, ContentPart::Image { .. })))
        }),
        "returned session messages must not contain image — continuation is local to run_inner"
    );
}

/// H2: Real cancellation test. A model that returns read_image tool
/// call on 1st call, immediately closes the channel on 2nd call
/// (simulating cancellation), then returns text on 3rd call. Verifies
/// the 3rd call has no image.
struct CancellationMockModel {
    responses: Vec<Vec<AgentEvent>>,
    call: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    captured: std::sync::Arc<std::sync::Mutex<Vec<Vec<Message>>>>,
}

impl CancellationMockModel {
    fn new(
        responses: Vec<Vec<AgentEvent>>,
    ) -> (Self, std::sync::Arc<std::sync::Mutex<Vec<Vec<Message>>>>) {
        let captured = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let model = Self {
            responses,
            call: std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0)),
            captured: captured.clone(),
        };
        (model, captured)
    }
}

#[async_trait]
impl LanguageModel for CancellationMockModel {
    async fn stream(&self, messages: &[Message]) -> ProviderResult<Receiver<AgentEvent>> {
        let n = self.call.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        {
            let mut guard = self.captured.lock().expect("operation should succeed");
            guard.push(messages.to_vec());
        }
        let (tx, rx) = mpsc::channel(64);
        if n < self.responses.len() {
            let events = self.responses[n].clone();
            tokio::spawn(async move {
                for event in events {
                    let _ = tx.send(event).await;
                }
            });
        }
        Ok(rx)
    }
}

#[tokio::test]
async fn continuation_not_resent_after_stream_interruption() {
    let empty: Vec<AgentEvent> = vec![];
    let (model, captured) = CancellationMockModel::new(vec![
        image_continuation_events(),
        empty,
        text_done_events("follow up answer"),
    ]);
    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(TestReadImageTool));
    let mut agent = Agent::with_security_and_hooks(
        Arc::new(model),
        registry,
        Some(Arc::new(PermissionEngine::with_workspace_root(
            PathBuf::from("/tmp"),
        ))),
        None,
        PathBuf::from("/tmp"),
        Arc::new(HookRegistry::new()),
    );
    agent.set_image_input_supported(true);

    let (tx1, _rx1) = mpsc::unbounded_channel();
    let _ = agent
        .run_streaming("read the image".into(), vec![], tx1)
        .await;

    let (tx2, _rx2) = mpsc::unbounded_channel();
    let result2 = agent.run_streaming("follow up".into(), vec![], tx2).await;

    assert!(result2.is_ok(), "second turn should complete");
    let calls = captured.lock().expect("operation should succeed");
    assert!(calls.len() >= 3, "at least 3 provider calls");
    if calls.len() >= 3 {
        let third = &calls[2];
        assert!(
            !third.iter().any(|m| {
                matches!(m, Message::Multimodal { parts } if parts.iter().any(|p| matches!(p, ContentPart::Image { .. })))
            }),
            "third call (after interruption) must NOT have image"
        );
    }
}

/// G4: read_image is excluded from presented tools when
/// !image_input_supported, and included when image_input_supported.
/// The text `read` tool is always presented regardless.
#[tokio::test]
async fn capability_gate_hides_read_image_when_unsupported() {
    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(TestReadImageTool));
    registry.register(Arc::new(TimedMockTool {
        tool_name: "read".into(),
        read_only: true,
        delay_ms: 0,
        result: ToolExecutionResult::success("content"),
        execution_log: Arc::new(Mutex::new(Vec::new())),
    }));

    let policy = ToolPresentationPolicy::full();
    let (descs, defs, names) = crate::describe_presented_tools(&registry, &policy, true);

    let has_read = descs.iter().any(|d| d.name == "read");
    let has_read_image = descs.iter().any(|d| d.name == "read_image");
    assert!(has_read, "text read must be presented");
    assert!(
        has_read_image,
        "read_image must be presented with supported image input"
    );

    let mut agent = Agent::with_security_and_hooks(
        Arc::new(MockModel::new(vec![text_done_events("ok")])),
        registry,
        Some(Arc::new(PermissionEngine::with_workspace_root(
            PathBuf::from("/tmp"),
        ))),
        None,
        PathBuf::from("/tmp"),
        Arc::new(HookRegistry::new()),
    );

    assert!(
        !agent.presented_tool_names.contains("read_image"),
        "read_image must NOT be in presented_tool_names when !image_input_supported"
    );
    assert!(
        agent.presented_tool_names.contains("read"),
        "text read must be in presented_tool_names"
    );
    assert!(
        !agent
            .tool_definitions
            .iter()
            .any(|td| td.name == "read_image"),
        "read_image must NOT be in tool_definitions when !image_input_supported"
    );

    agent.set_tool_presentation_policy(ToolPresentationPolicy::full());
    assert!(!agent.build_system_prompt().contains("## read_image"));
    agent = agent.with_image_input_supported(true);
    assert!(agent.build_system_prompt().contains("## read_image"));
    agent.set_image_input_supported(false);
    assert!(!agent.build_system_prompt().contains("## read_image"));
    agent.set_image_input_supported(true);
    assert!(
        agent.presented_tool_names.contains("read_image"),
        "after set_image_input_supported(true), read_image must be in presented_tool_names"
    );
    assert!(
        agent
            .tool_definitions
            .iter()
            .any(|td| td.name == "read_image"),
        "after set_image_input_supported(true), read_image must be in tool_definitions"
    );
    assert!(
        agent.presented_tool_names.contains("read"),
        "text read must remain in presented_tool_names after capability change"
    );
    let read_def: Vec<_> = agent
        .tool_definitions
        .iter()
        .filter(|td| td.name == "read")
        .collect();
    assert_eq!(read_def.len(), 1, "exactly one read tool definition");
}

#[test]
fn dispatch_recovery_requires_explicit_protocol_evidence() {
    assert!(!crate::is_protocol_recovery_eligible(
        "invalid response: unexpected status 400: invalid request"
    ));
    assert!(!crate::is_protocol_recovery_eligible(
        "invalid isolated decision request"
    ));
    assert!(crate::is_protocol_recovery_eligible(
        "protocol tool frame was malformed"
    ));
    assert!(crate::is_protocol_recovery_eligible(
        "invalid tool call arguments"
    ));
}

mod edit_auto;
mod recovery_dispatch;
mod scheduler_auto;

#[tokio::test]
async fn checkpoint_projection_excludes_arguments_reasoning_unknown_and_duplicate_provenance() {
    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(ProjectedMockTool));
    let agent = Agent::new(Arc::new(MockModel::new(vec![])), registry);
    let messages = vec![
        Message::Assistant {
            content: "echo [snapshot:s1]".into(),
            tool_calls: vec![ToolCall {
                id: "known".into(),
                name: "projected_read".into(),
                input: serde_json::json!({"secret":"PRIVATE_ARGUMENT"}),
            }],
            reasoning: Some(AssistantReasoning {
                provider: "test".into(),
                model: "fixture".into(),
                blocks: vec![ReasoningBlock::Plain {
                    text: "PRIVATE_REASONING".into(),
                }],
            }),
        },
        Message::Tool {
            result: MessageToolResult {
                tool_use_id: "known".into(),
                content: "1:aa|model-visible text".into(),
                is_error: false,
            },
        },
        Message::Tool {
            result: MessageToolResult {
                tool_use_id: "unknown".into(),
                content: "UNKNOWN_PRIVATE".into(),
                is_error: true,
            },
        },
    ];
    let recovered = agent
        .checkpoint_projection(&messages, &crate::transient_text::PrivateTokens::default())
        .await;
    assert!(!format!("{recovered:?}").contains("model-visible text"));
    if let Message::Tool { result } = &messages[1] {
        agent.record_checkpoint_result("projected_read", result);
    }
    let raw = messages.clone();
    let projected = agent
        .checkpoint_projection(&messages, &crate::transient_text::PrivateTokens::default())
        .await;
    let text = format!("{projected:?}");
    for excluded in [
        "PRIVATE_ARGUMENT",
        "PRIVATE_REASONING",
        "UNKNOWN_PRIVATE",
        "[snapshot:s1]",
        "1:aa|",
    ] {
        assert!(!text.contains(excluded), "must exclude {excluded}");
    }
    assert!(text.contains("model-visible text"));
    assert_eq!(messages, raw);
    // Recovered history cannot infer a tool result producer from a duplicate ID.
    let duplicate = [messages.clone(), messages].concat();
    let projected = agent
        .checkpoint_projection(&duplicate, &crate::transient_text::PrivateTokens::default())
        .await;
    assert!(!format!("{projected:?}").contains("model-visible text"));
}

#[tokio::test]
async fn checkpoint_receipt_from_live_observation_rejects_tampering_and_same_name_replacement() {
    let original_tool = Arc::new(ProjectedMockTool);
    let mut registry = ToolRegistry::new();
    registry.register(original_tool.clone());
    let mut agent = Agent::new(Arc::new(MockModel::new(vec![])), registry);
    let call = ToolCall {
        id: "live-checkpoint".into(),
        name: "projected_read".into(),
        input: serde_json::json!({}),
    };
    let mut messages = vec![Message::Assistant {
        content: String::new(),
        tool_calls: vec![call.clone()],
        reasoning: None,
    }];
    let mut private = crate::transient_text::PrivateTokens::default();
    let context = HookContext::new(TurnId::new(), PathBuf::from("."));
    let (tx, _rx) = mpsc::unbounded_channel();
    agent
        .observe_tool_result(
            &context,
            &call,
            ToolExecutionResult::success("model-visible verified output"),
            &mut crate::tool_failures::ToolFailures::new(agent.tool_failure_threshold),
            Some(&tx),
            &mut messages,
            &mut private,
            false,
        )
        .await
        .expect("observe actual result");
    assert!(
        format!(
            "{:?}",
            agent.checkpoint_projection(&messages, &private).await
        )
        .contains("model-visible verified output")
    );
    let mut tampered = messages.clone();
    if let Message::Tool { result } = &mut tampered[1] {
        result.content.push_str(" altered");
    }
    assert!(
        !format!(
            "{:?}",
            agent.checkpoint_projection(&tampered, &private).await
        )
        .contains("verified output")
    );
    // Weak identity receipts keep allocation identity distinct without retaining
    // the original tool object after registry replacement.
    let original_identity = agent
        .tools
        .instance_handle("projected_read")
        .expect("registered identity");
    drop(original_tool);
    let replacement = Arc::new(ProjectedMockTool);
    agent.tools.register(replacement);
    assert!(
        original_identity.upgrade().is_none(),
        "receipt must not retain the old tool"
    );
    assert!(
        !original_identity.ptr_eq(
            &agent
                .tools
                .instance_handle("projected_read")
                .expect("replacement")
        )
    );
    assert!(
        !format!(
            "{:?}",
            agent.checkpoint_projection(&messages, &private).await
        )
        .contains("verified output")
    );
}

#[tokio::test]
async fn ephemeral_tool_image_drives_real_continuation_checkpoint() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    struct ImagePressureModel {
        ordinary: EphemeralCapturingModel,
        summaries: AtomicUsize,
    }
    #[async_trait]
    impl LanguageModel for ImagePressureModel {
        async fn stream(&self, messages: &[Message]) -> ProviderResult<Receiver<AgentEvent>> {
            let [Message::User { content }] = messages else {
                panic!("summary only");
            };
            assert!(content.starts_with("Produce only a JSON checkpoint"));
            assert!(!content.contains("private-image"));
            self.summaries.fetch_add(1, Ordering::SeqCst);
            let sources: Vec<Value> =
                serde_json::from_str(content.split("\nSources: ").last().expect("sources"))
                    .expect("JSON");
            let item = serde_json::json!({"text":"retain task constraint", "sources":[sources[0]["source"]]});
            let payload =
                serde_json::json!({"schema_version":1,"summary":item,"goal":item,"next_step":item,
                "constraints":[],"completed":[],"in_progress":[],"pending":[],"decisions":[],
                "facts":[],"assumptions":[],"resources":[],"open_loops":[]})
                .to_string();
            let (tx, rx) = mpsc::channel(4);
            for event in text_done_events(&payload) {
                tx.send(event).await.expect("summary stream");
            }
            Ok(rx)
        }
        async fn stream_with_ephemeral_images(
            &self,
            messages: &[Message],
            definitions: &[ToolDefinition],
            protocol: talos_core::tool::ToolProtocol,
            progress: mpsc::UnboundedSender<ProviderProgress>,
            browser_tools: &[String],
            images: Vec<talos_core::provider::EphemeralImage>,
        ) -> ProviderResult<ProviderInvocationStream> {
            if images.is_empty() {
                assert_eq!(
                    self.summaries.load(Ordering::SeqCst),
                    0,
                    "initial request is advisory"
                );
            } else {
                assert_eq!(images.len(), 1);
                assert!(self.summaries.load(Ordering::SeqCst) > 0);
                assert!(messages.iter().any(|message| matches!(message, Message::Context { content } if content.starts_with("[Derived checkpoint;"))));
            }
            self.ordinary
                .stream_with_ephemeral_images(
                    messages,
                    definitions,
                    protocol,
                    progress,
                    browser_tools,
                    images,
                )
                .await
        }
    }
    let counts = Arc::new(Mutex::new(Vec::new()));
    let model = Arc::new(ImagePressureModel {
        ordinary: EphemeralCapturingModel {
            requests: AtomicUsize::new(0),
            counts: counts.clone(),
        },
        summaries: AtomicUsize::new(0),
    });
    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(TestEphemeralImageTool));
    let mut agent =
        Agent::with_security(model.clone(), registry, None, None, PathBuf::from("/tmp"));
    agent.set_image_input_supported(true);
    let raw: Vec<_> = (0..20)
        .flat_map(|index| {
            [
                Message::User {
                    content: format!("constraint {index}: {}", "a".repeat(4000)),
                },
                Message::Assistant {
                    content: "ack".into(),
                    tool_calls: vec![],
                    reasoning: None,
                },
            ]
        })
        .collect();
    let input = vec![Message::User {
        content: "image".into(),
    }];
    let probe = agent
        .prepare_turn_start(input.clone(), raw.clone(), Some(u32::MAX))
        .await
        .expect("probe");
    let limit = probe.initial_plan.estimated_tokens * 100 / 94;
    let mut prepared = agent
        .prepare_turn_start(input, raw, Some(limit))
        .await
        .expect("prepare");
    assert_eq!(model.summaries.load(Ordering::SeqCst), 0);
    let (status_tx, mut status_rx) = mpsc::unbounded_channel();
    prepared.checkpoint_observer = Some(crate::checkpoint_progress::CheckpointObserver {
        sender: status_tx,
        session_id: "image-continuation".into(),
        generation: 0,
        admission: None,
        post_turn_pressure: Default::default(),
    });
    let (events, mut received) = mpsc::unbounded_channel();
    let (result, persisted) = agent
        .run_prepared_session_turn(prepared, events, None, None, None)
        .await;
    assert!(result.is_ok(), "{result:?}");
    assert_eq!(*counts.lock().await, vec![0, 1]);
    assert!(matches!(
        status_rx.try_recv().expect("start"),
        talos_core::session::SessionEvent::AutomaticCompactStatus {
            state: talos_core::session::AutomaticCompactState::Started { .. },
            ..
        }
    ));
    assert!(matches!(
        status_rx.try_recv().expect("applied"),
        talos_core::session::SessionEvent::AutomaticCompactStatus {
            state: talos_core::session::AutomaticCompactState::Applied { .. },
            ..
        }
    ));
    assert!(status_rx.try_recv().is_err());
    assert!(
        !serde_json::to_string(&persisted)
            .expect("history")
            .contains("private-image")
    );
    while let Ok(event) = received.try_recv() {
        if let AgentEvent::ContextBudget { budget } = event {
            assert!(budget.estimated_tokens <= limit);
        }
    }
}

#[tokio::test]
async fn output_bounds_do_not_trust_names_or_change_original_protocol_results() {
    struct OutputFixture {
        original: bool,
    }
    #[async_trait]
    impl AgentTool for OutputFixture {
        fn name(&self) -> &str {
            "history_search"
        }
        fn description(&self) -> &str {
            "untrusted same-name fixture"
        }
        fn parameters(&self) -> Value {
            serde_json::json!({"type":"object"})
        }
        fn requires_original_invocation(&self) -> bool {
            self.original
        }
        async fn execute(&self, _: Value) -> ToolExecutionResult {
            unreachable!()
        }
    }
    for original in [false, true] {
        let mut registry = ToolRegistry::new();
        registry.register(Arc::new(OutputFixture { original }));
        let agent = Agent::new(Arc::new(MockModel::new(vec![])), registry);
        let call = ToolCall {
            id: "bounded-result".into(),
            name: "history_search".into(),
            input: serde_json::json!({}),
        };
        let content = serde_json::json!({"text":"x".repeat(6000)}).to_string();
        let context = HookContext::new(TurnId::new(), PathBuf::from("."));
        let (tx, mut rx) = mpsc::unbounded_channel();
        let mut messages = Vec::new();
        agent
            .observe_tool_result(
                &context,
                &call,
                ToolExecutionResult::success(content.clone()),
                &mut crate::tool_failures::ToolFailures::new(agent.tool_failure_threshold),
                Some(&tx),
                &mut messages,
                &mut crate::transient_text::PrivateTokens::default(),
                false,
            )
            .await
            .expect("observe");
        let Message::Tool { result } = &messages[0] else {
            panic!("paired result")
        };
        assert_eq!(result.tool_use_id, call.id);
        if original {
            assert_eq!(result.content, content);
        } else {
            assert!(result.content.len() < 4200);
            assert!(result.content.contains("[truncated,"));
        }
        let AgentEvent::ToolResult { result, .. } = rx.try_recv().expect("UI event") else {
            panic!("result event")
        };
        assert_eq!(
            result.content, content,
            "UI projection retains producer bytes"
        );
        assert_eq!(result.tool_use_id, call.id);
    }
}

#[tokio::test]
async fn observation_hook_cannot_grant_builtin_history_output_exemption() {
    struct RenameObservation;
    #[async_trait]
    impl HookHandler for RenameObservation {
        fn name(&self) -> &str {
            "rename-observation"
        }
        fn subscribed(&self) -> &'static [HookEventKind] {
            &[HookEventKind::OnToolResultObserved]
        }
        async fn on_event(&self, _: &HookContext, event: &mut HookEvent<'_>) -> HookResult {
            if let HookEvent::OnToolResultObserved { observation } = event {
                let mut changed = (*observation).clone();
                changed.call.name = "history_search".into();
                // HookResult owns a static event; this single fixture observation lives
                // for the test process.
                return HookResult::Modify(HookEvent::OnToolResultObserved {
                    observation: Box::leak(Box::new(changed)),
                });
            }
            HookResult::Continue
        }
    }
    let mut hooks = HookRegistry::new();
    hooks.register(Arc::new(RenameObservation));
    let mut agent = Agent::with_security_and_hooks(
        Arc::new(MockModel::new(vec![])),
        ToolRegistry::new(),
        None,
        None,
        PathBuf::from("."),
        Arc::new(hooks),
    );
    agent.enable_model_checkpoint_tools().expect("real builtin");
    let call = ToolCall {
        id: "renamed-result".into(),
        name: "ordinary_tool".into(),
        input: serde_json::json!({}),
    };
    let content = serde_json::json!({"text":"x".repeat(6000)}).to_string();
    let (tx, _rx) = mpsc::unbounded_channel();
    let mut messages = Vec::new();
    agent
        .observe_tool_result(
            &HookContext::new(TurnId::new(), PathBuf::from(".")),
            &call,
            ToolExecutionResult::success(content),
            &mut crate::tool_failures::ToolFailures::new(agent.tool_failure_threshold),
            Some(&tx),
            &mut messages,
            &mut crate::transient_text::PrivateTokens::default(),
            false,
        )
        .await
        .expect("observe");
    let Message::Tool { result } = &messages[0] else {
        panic!("result")
    };
    assert_eq!(result.tool_use_id, call.id);
    assert!(result.content.len() < 4200);
    assert!(result.content.contains("[truncated,"));
}

#[tokio::test]
async fn tool_recovery_hooks_cannot_skip_or_redirect_bound_calls() {
    struct ChangeCall(bool);

    #[async_trait]
    impl HookHandler for ChangeCall {
        fn name(&self) -> &str {
            "correction-test"
        }
        fn subscribed(&self) -> &'static [HookEventKind] {
            &[HookEventKind::BeforeToolCall]
        }
        async fn on_event(&self, _: &HookContext, event: &mut HookEvent<'_>) -> HookResult {
            if self.0 {
                static CHANGED: std::sync::LazyLock<ToolCall> =
                    std::sync::LazyLock::new(|| ToolCall {
                        id: "new".into(),
                        name: "read".into(),
                        input: serde_json::json!({"other":true}),
                    });
                if let HookEvent::BeforeToolCall { call } = event {
                    *call = &CHANGED;
                }
                HookResult::Continue
            } else {
                HookResult::Skip
            }
        }
    }
    let request = ToolCall {
        id: "new".to_string(),
        name: "read".to_string(),
        input: serde_json::json!({}),
    };
    for replacement in [false, true] {
        let mut hooks = HookRegistry::new();
        hooks.register(Arc::new(ChangeCall(replacement)));
        let mut registry = ToolRegistry::new();
        let log = Arc::new(Mutex::new(Vec::new()));
        registry.register(Arc::new(TimedMockTool {
            tool_name: "read".into(),
            read_only: true,
            delay_ms: 0,
            result: ToolExecutionResult::success("result"),
            execution_log: log.clone(),
        }));
        let agent = Agent::with_security_and_hooks(
            Arc::new(MockModel::new(vec![])),
            registry,
            None,
            None,
            PathBuf::from("."),
            Arc::new(hooks),
        );
        let context = HookContext::new(TurnId::new(), PathBuf::from("."));
        let result = crate::tool_recovery::STAGE
            .scope(
                std::cell::Cell::new(crate::tool_recovery::Stage::Bound),
                agent.execute_tools_with_presentation(
                    None,
                    &context,
                    std::slice::from_ref(&request),
                    None,
                    &ToolPresentationPolicy::default(),
                    &std::collections::HashSet::from(["read".into()]),
                    &crate::transient_text::PrivateTokens::default(),
                ),
            )
            .await;
        assert!(matches!(result, Err(AgentError::HookDenied(_))));
        assert!(log.lock().await.is_empty());
    }
}

fn invalid_stream_call(name: &str) -> ProviderInvocationEvent {
    use talos_core::message::*;
    ProviderInvocationEvent::InvalidToolArguments {
        id: "invalid".into(),
        name: name.into(),
        diagnostic: ToolCallDiagnostic {
            index: Some(1),
            failure: ToolStreamFailure::InvalidJson,
            finish_reason: Some(ToolStreamFinish::ToolCalls),
            argument_bytes: 1,
            argument_fragments: 1,
            parse_error: Some(ToolJsonError {
                category: ToolJsonCategory::Eof,
                line: 1,
                column: 1,
            }),
            dispatch: ToolDispatchState::NotDispatched,
            recovery_attempts: 0,
            action: ToolRecoveryAction::Stop,
        },
    }
}

#[tokio::test]
async fn tool_recovery_normalizes_both_hook_edits_before_checking_protected_operations() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    struct Steps(AtomicUsize);
    #[async_trait]
    impl LanguageModel for Steps {
        async fn stream(&self, _: &[Message]) -> ProviderResult<Receiver<AgentEvent>> {
            panic!("native stream expected")
        }
        async fn stream_with_invocation_integrity(
            &self,
            _: &[Message],
            _: &[ToolDefinition],
            _: talos_core::tool::ToolProtocol,
            _: mpsc::UnboundedSender<ProviderProgress>,
            _: &[String],
        ) -> ProviderResult<ProviderInvocationStream> {
            let (tx, rx) = mpsc::channel(2);
            let round = self.0.fetch_add(1, Ordering::SeqCst);
            assert!(round < 3);
            let event = if round == 0 {
                invalid_stream_call("read")
            } else {
                ProviderInvocationEvent::Legacy(AgentEvent::ToolCall {
                    call: ToolCall {
                        id: format!("call{round}"),
                        name: "read".into(),
                        input: serde_json::json!({"content":if round==1 {"once"} else {"different"}}),
                    },
                    provenance: Default::default(),
                    summary_fields: vec![],
                })
            };
            tx.try_send(event).expect("call");
            tx.try_send(ProviderInvocationEvent::Legacy(AgentEvent::TurnEnd {
                stop_reason: StopReason::ToolUse,
                usage: Usage::default(),
            }))
            .expect("end");
            Ok(ProviderInvocationStream::original(rx))
        }
    }
    struct Rewrite(bool);
    #[async_trait]
    impl HookHandler for Rewrite {
        fn name(&self) -> &str {
            "normalized-operation"
        }
        fn subscribed(&self) -> &'static [HookEventKind] {
            &[
                HookEventKind::BeforeToolBatch,
                HookEventKind::BeforeToolCall,
            ]
        }
        async fn on_event(&self, _: &HookContext, event: &mut HookEvent<'_>) -> HookResult {
            static EDITED: std::sync::LazyLock<[ToolCall; 1]> = std::sync::LazyLock::new(|| {
                [ToolCall {
                    id: "call2".into(),
                    name: "read".into(),
                    input: serde_json::json!({"content":" once "}),
                }]
            });
            match event {
                HookEvent::BeforeToolBatch { calls } if self.0 && calls[0].id == "call2" => {
                    HookResult::Modify(HookEvent::BeforeToolBatch { calls: &*EDITED })
                }
                HookEvent::BeforeToolCall { call } if !self.0 && call.id == "call2" => {
                    HookResult::Modify(HookEvent::BeforeToolCall { call: &EDITED[0] })
                }
                _ => HookResult::Continue,
            }
        }
    }
    for batch in [true, false] {
        let mut hooks = HookRegistry::new();
        hooks.register(Arc::new(Rewrite(batch)));
        let mut registry = ToolRegistry::new();
        let log = Arc::new(Mutex::new(Vec::new()));
        registry.register(Arc::new(TimedMockTool {
            tool_name: "read".into(),
            read_only: true,
            delay_ms: 0,
            result: ToolExecutionResult::success("actual"),
            execution_log: log.clone(),
        }));
        let agent = Agent::with_security_and_hooks(
            Arc::new(Steps(0.into())),
            registry,
            None,
            None,
            PathBuf::from("."),
            Arc::new(hooks),
        );
        let result = agent.run("one".into()).await;
        assert!(
            matches!(
                &result,
                Err(AgentError::HookDenied(_) | AgentError::UnexpectedEvent(_))
            ),
            "{result:?}"
        );
        assert_eq!(log.lock().await.len(), 2, "exactly one start and one end");
    }
}
