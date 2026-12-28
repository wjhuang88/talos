use super::*;
use std::sync::{
    Weak,
    atomic::{AtomicBool, AtomicUsize, Ordering},
};
use talos_core::tool::{PreparedInvocationError, PreparedToolInvocation, ToolProtocol};

#[derive(Default)]
struct SessionTool {
    selected: std::sync::Mutex<Weak<SessionTool>>,
    calls: AtomicUsize,
}

#[async_trait]
impl AgentTool for SessionTool {
    fn name(&self) -> &str {
        "computer"
    }
    fn description(&self) -> &str {
        "Live operation with one-time consent"
    }
    fn parameters(&self) -> Value {
        serde_json::json!({"type":"object"})
    }
    fn requires_original_invocation(&self) -> bool {
        true
    }
    fn session_computer(&self) -> Option<std::sync::Weak<dyn AgentTool>> {
        Some(self.selected.lock().expect("proxy").clone())
    }
    async fn prepare_computer_invocation(
        &self,
        _: &[u8],
    ) -> Result<Box<dyn PreparedToolInvocation>, PreparedInvocationError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        Err(PreparedInvocationError::Denied)
    }
    async fn execute(&self, _: Value) -> ToolExecutionResult {
        panic!("presentation must not invoke the tool")
    }
}

#[tokio::test]
async fn session_tools_follow_each_turn_in_text_and_native_protocols() {
    struct Inspect(Arc<AtomicBool>, ToolProtocol);
    #[async_trait]
    impl LanguageModel for Inspect {
        async fn stream(&self, _: &[Message]) -> ProviderResult<Receiver<AgentEvent>> {
            panic!("expected invocation integrity")
        }
        async fn stream_with_invocation_integrity(
            &self,
            messages: &[Message],
            definitions: &[ToolDefinition],
            protocol: ToolProtocol,
            _: mpsc::UnboundedSender<ProviderProgress>,
            protected: &[String],
        ) -> ProviderResult<ProviderInvocationStream> {
            let enabled = self.0.load(Ordering::SeqCst);
            assert_eq!(self.1, protocol);
            assert_eq!(definitions.iter().any(|d| d.name == "computer"), enabled);
            assert_eq!(protected.iter().any(|n| n == "computer"), enabled);
            let system = messages
                .iter()
                .find_map(|m| match m {
                    Message::System { content, .. } => Some(content),
                    _ => None,
                })
                .expect("system prompt");
            assert_eq!(system.contains("## computer\nLive operation"), enabled);
            assert!(!system.contains("## read_image"));
            let (tx, rx) = mpsc::channel(2);
            tx.send(AgentEvent::TextDelta { delta: "ok".into() })
                .await
                .expect("text");
            tx.send(AgentEvent::TurnEnd {
                stop_reason: StopReason::EndTurn,
                usage: Usage::default(),
            })
            .await
            .expect("end");
            Ok(ProviderInvocationStream::legacy(rx))
        }
    }
    for protocol in [
        ToolProtocol::Compat,
        ToolProtocol::TalosStrict,
        ToolProtocol::Native,
    ] {
        let live = Arc::new(AtomicBool::new(false));
        let mut tools = ToolRegistry::new();
        let proxy = Arc::new(SessionTool::default());
        let desktop = Arc::new(SessionTool::default());
        tools.register(proxy.clone());
        let mut agent = Agent::with_security(
            Arc::new(Inspect(live.clone(), protocol)),
            tools,
            None,
            None,
            PathBuf::from("/tmp"),
        );
        agent.set_tool_protocol(protocol);
        for enabled in [false, true, false] {
            live.store(enabled, Ordering::SeqCst);
            *proxy.selected.lock().expect("proxy") = if enabled {
                Arc::downgrade(&desktop)
            } else {
                Weak::new()
            };
            // A host may reset its catalog while the session tool is live.
            // Neither that snapshot nor a cached prefix may outlive the tool.
            if enabled {
                agent.set_tools(Vec::new());
            }
            assert_eq!(
                agent
                    .build_system_prompt()
                    .contains("## computer\nLive operation"),
                enabled
            );
            assert_eq!(agent.run("test".into()).await.expect("turn"), "ok");
        }
    }
}

#[tokio::test]
async fn old_turn_cannot_keep_or_retarget_a_selection() {
    let proxy = Arc::new(SessionTool::default());
    let first = Arc::new(SessionTool::default());
    let replacement = Arc::new(SessionTool::default());
    *proxy.selected.lock().expect("proxy") = Arc::downgrade(&first);
    let mut tools = ToolRegistry::new();
    tools.register(proxy.clone());
    let agent = Agent::with_security(
        Arc::new(MockModel::new(vec![])),
        tools,
        None,
        None,
        PathBuf::from("."),
    );
    let turn = || {
        agent.prepare_turn_start(
            vec![Message::User {
                content: "test".into(),
            }],
            vec![],
            None,
        )
    };
    let before = turn().await.expect("initial turn");
    let initial = before.computer.as_ref().expect("pinned");
    assert!(initial.upgrade().is_some());
    *proxy.selected.lock().expect("proxy") = Arc::downgrade(&replacement);
    drop(first);
    assert!(initial.upgrade().is_none());
    let after = turn().await.expect("fresh turn");
    // A separate tool disclosure must preserve the original turn inventory.
    *proxy.selected.lock().expect("proxy") = Weak::new();
    let off = turn().await.expect("disabled");
    for (snapshot, current, shown) in [
        (&after, Weak::new(), true),
        (&off, Arc::downgrade(&replacement), false),
    ] {
        *proxy.selected.lock().expect("proxy") = current;
        let mut definitions = snapshot.active_tool_definitions.clone();
        let mut names = snapshot.active_presented_tool_names.clone();
        agent.apply_tool_continuations(
            &[ToolExecutionResult::success("ok")
                .with_continuation(ToolContinuation::disclose_tool("other", "test"))],
            &mut snapshot.active_tool_presentation_policy.clone(),
            &mut definitions,
            &mut names,
        );
        assert_eq!(definitions.iter().any(|d| d.name == "computer"), shown);
        assert_eq!(names.contains("computer"), shown);
    }
    for (prepared, expected) in [(&before, 0), (&after, 1)] {
        let call = ToolCall {
            id: "id".into(),
            name: "computer".into(),
            input: serde_json::json!({}),
        };
        let args = crate::prepared_execution::OriginalArguments::Computer(Box::default());
        let result = agent
            .execute_original_tool(&prepared.hook_ctx, &call, args, prepared.computer.as_ref())
            .await;
        assert!(result.output.result.is_error);
        assert_eq!(proxy.calls.load(Ordering::SeqCst), 0);
        assert_eq!(replacement.calls.load(Ordering::SeqCst), expected);
    }
}
