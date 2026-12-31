//! Native Chat Completions tool deltas through the public provider API (#1427).
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
use std::time::Duration;

use serde_json::{Value, json};
use talos_agent::permission_pipeline::{
    ApprovalResolver, ApprovalResolverError, PermissionApprovalRequest,
};
use talos_core::message::{AgentEvent, Message, StopReason, ToolCall};
use talos_core::provider::LanguageModel;
use talos_core::session::{
    RuntimePolicy, SessionConfig, SessionEvent, SessionOp, TurnCompletionStatus, TurnEventPayload,
};
use talos_core::tool::{
    AgentTool, ToolNature, ToolPermissionFacet, ToolProtocol, ToolRegistry, ToolResourceKind,
    ToolResult,
};
use talos_provider::openai::OpenAIProvider;

fn frame(calls: &Value) -> String {
    let data = json!({"choices":[{"index":0,"delta":{"tool_calls":calls}}]});
    format!("data: {data}\n\n")
}

fn body(frames: &[Value], finish: bool) -> String {
    let mut body: String = frames.iter().map(frame).collect();
    if finish {
        body.push_str(
            "data: {\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"tool_calls\"}]}\n\n",
        );
    }
    body.push_str("data: [DONE]\n\n");
    body
}

async fn stream(frames: &[Value], finish: bool) -> Vec<AgentEvent> {
    let mut server = mockito::Server::new_async().await;
    let mock = server
        .mock("POST", "/chat/completions")
        .with_header("content-type", "text/event-stream")
        .with_body(body(frames, finish))
        .expect(1)
        .create_async()
        .await;
    let provider = OpenAIProvider::new("synthetic", "fixture").with_base_url(server.url());
    let events = tokio::time::timeout(Duration::from_secs(5), async {
        let mut rx = provider
            .stream(&[Message::User {
                content: "probe".into(),
            }])
            .await
            .expect("dispatch");
        let mut events = Vec::new();
        while let Some(event) = rx.recv().await {
            events.push(event);
        }
        events
    })
    .await
    .expect("bounded stream");
    mock.assert_async().await;
    events
}

fn started(name: &str) -> AgentEvent {
    AgentEvent::ToolCallStarted { name: name.into() }
}

fn call(id: &str, name: &str, input: Value) -> AgentEvent {
    AgentEvent::ToolCall {
        call: ToolCall {
            id: id.into(),
            name: name.into(),
            input,
        },
        provenance: Default::default(),
        summary_fields: vec![],
    }
}

fn tool_end() -> AgentEvent {
    AgentEvent::TurnEnd {
        stop_reason: StopReason::ToolUse,
        usage: Default::default(),
    }
}

async fn assert_single_read(frames: &[Value], id: &str) {
    for finish in [true, false] {
        assert_eq!(
            stream(frames, finish).await,
            [
                AgentEvent::TurnStart,
                started("read"),
                call(id, "read", json!({"p":1})),
                tool_end()
            ]
        );
    }
}

#[tokio::test]
async fn continuations_keep_the_first_nonempty_identity() {
    let first = json!([{"index":0,"id":"call_a","type":"function","function":{"name":"read","arguments":"{\"p\":"}}]);
    for next in [
        json!([{"index":0,"function":{"arguments":"1}"}}]),
        json!([{"index":0,"id":null,"function":{"name":null,"arguments":"1}"}}]),
        json!([{"index":0,"id":"call_a","function":{"name":"read","arguments":"1}"}}]),
        json!([{"index":0,"function":{"name":"","arguments":"1}"}}]),
        json!([{"index":0,"id":"","function":{"arguments":"1}"}}]),
        json!([{"index":0,"id":"","function":{"name":"","arguments":"1}"}}]),
    ] {
        assert_single_read(&[first.clone(), next], "call_a").await;
    }
}

#[tokio::test]
async fn interleaved_calls_start_once_and_finish_in_index_order() {
    let frames = [
        json!([{"index":1,"id":"call_b","function":{"name":"","arguments":"{\"b\":"}},
               {"index":0,"id":"","function":{"name":"read","arguments":"{\"a\":"}}]),
        json!([{"index":1,"id":"","function":{"name":"write","arguments":"2"}},
               {"index":0,"id":"call_a","function":{"name":null,"arguments":"1"}}]),
        json!([{"index":0,"id":"call_a","function":{"name":"","arguments":"}"}},
               {"index":1,"function":{"name":"write","arguments":"}"}}]),
    ];
    for finish in [true, false] {
        assert_eq!(
            stream(&frames, finish).await,
            [
                AgentEvent::TurnStart,
                started("read"),
                started("write"),
                call("call_a", "read", json!({"a":1})),
                call("call_b", "write", json!({"b":2})),
                tool_end(),
            ]
        );
    }
}

#[tokio::test]
async fn missing_index_is_compatible_with_one_call() {
    for (first, id) in [
        (
            json!([{"function":{"name":"read","arguments":"{\"p\":"}}]),
            "call_0",
        ),
        (
            json!([{"index":7,"function":{"name":"read","arguments":"{\"p\":"}}]),
            "call_7",
        ),
    ] {
        for next in [
            json!([{"function":{"arguments":"1}"}}]),
            json!([{"index":null,"function":{"arguments":"1}"}}]),
        ] {
            assert_single_read(&[first.clone(), next], id).await;
        }
    }
    let frames = [
        json!([{"id":"","function":{"name":"","arguments":"{"}}]),
        json!([{"index":0,"id":"call_a","function":{"name":"read","arguments":"\"p\":1}"}}]),
    ];
    assert_single_read(&frames, "call_a").await;
}

#[tokio::test]
async fn conflicting_identity_stops_before_dispatch_with_a_fixed_reason() {
    for (next, expected) in [
        (
            json!([{"index":0,"id":"private-id-2"}]),
            "conflicting tool call identity: id",
        ),
        (
            json!([{"index":0,"function":{"name":"private-name-2"}}]),
            "conflicting tool call identity: name",
        ),
    ] {
        let first = json!({"index":0,"id":"private-id","function":{
            "name":"private-name","arguments":"{\"value\":\"private-data\"}"
        }});
        let empty = json!({"index":0,"id":"","function":{"name":""}});
        let frames = [json!([first]), json!([empty]), next.clone()];
        for finish in [true, false] {
            let error = AgentEvent::Error {
                message: expected.into(),
            };
            assert_eq!(
                stream(&frames, finish).await,
                [
                    AgentEvent::TurnStart,
                    started("private-name"),
                    error.clone()
                ]
            );
            // A conflicting pair in one frame must not even announce a start.
            assert_eq!(
                stream(&[json!([first, next[0]])], finish).await,
                [AgentEvent::TurnStart, error]
            );
        }
    }
}

#[tokio::test]
async fn ambiguous_index_never_dispatches_a_partial_batch() {
    let both = json!([{"index":0,"id":"a","function":{"name":"read","arguments":"{\"p\":"}},
                      {"index":1,"id":"b","function":{"name":"read","arguments":"{}"}}]);
    for (frames, prior_starts) in [
        (
            vec![
                json!([{"function":{"name":"read","arguments":"{}"}}]),
                json!([{"index":1,"function":{"name":"write","arguments":"{}"}}]),
            ],
            1,
        ),
        (
            vec![
                json!([{"index":0,"function":{"name":"read","arguments":"{}"}},
                    {"function":{"name":"write","arguments":"{}"}}]),
            ],
            0,
        ),
        (
            vec![both.clone(), json!([{"function":{"arguments":"1}"}}])],
            2,
        ),
        (
            vec![both, json!([{"index":null,"function":{"arguments":"1}"}}])],
            2,
        ),
        (
            vec![json!([{"function":{"name":"read","arguments":"{}"}},
                    {"index":1,"function":{"name":"write","arguments":"{}"}}])],
            0,
        ),
        (
            vec![json!([{"function":{"name":"read","arguments":"{"}},
                    {"function":{"name":"read","arguments":"}"}}])],
            0,
        ),
    ] {
        for finish in [true, false] {
            let events = stream(&frames, finish).await;
            let mut expected = vec![AgentEvent::TurnStart];
            expected.extend(std::iter::repeat_n(started("read"), prior_starts));
            expected.push(AgentEvent::Error {
                message: "missing tool call index for parallel calls".into(),
            });
            assert_eq!(events, expected);
        }
    }
}

// Use the real permission pipeline and session persistence. Only the tool
// effects and the remote Chat Completions endpoint are simulated.
struct Counter {
    name: &'static str,
    calls: AtomicUsize,
}

#[async_trait::async_trait]
impl AgentTool for Counter {
    fn name(&self) -> &str {
        self.name
    }

    fn description(&self) -> &str {
        "count one approved operation"
    }

    fn parameters(&self) -> Value {
        json!({"type":"object"})
    }

    fn permission_profile(&self, _: &Value) -> Vec<ToolPermissionFacet> {
        vec![ToolPermissionFacet::with_resource(
            ToolNature::Write,
            self.name,
            ToolResourceKind::Path,
        )]
    }

    async fn execute(&self, input: Value) -> ToolResult {
        self.calls.fetch_add(1, Ordering::SeqCst);
        if input["lose_reply"] == true {
            return ToolResult::error("timeout waiting for response");
        }
        ToolResult::success(format!("completed {}", self.name))
    }
}

#[derive(Default)]
struct Approvals(AtomicUsize);

#[async_trait::async_trait]
impl ApprovalResolver for Approvals {
    async fn resolve(
        &self,
        request: PermissionApprovalRequest,
        _: Duration,
    ) -> Result<talos_core::ApprovalChoice, ApprovalResolverError> {
        assert!(matches!(request.tool_name.as_str(), "alpha" | "beta"));
        self.0.fetch_add(1, Ordering::SeqCst);
        Ok(talos_core::ApprovalChoice::ApproveOnce)
    }
}

fn has_both_results(request: &mockito::Request) -> bool {
    let body: Value = serde_json::from_slice(request.body().expect("body")).expect("request");
    body["messages"]
        .as_array()
        .expect("messages")
        .iter()
        .filter(|m| m["role"] == "tool")
        .map(|m| (m["tool_call_id"].as_str(), m["content"].as_str()))
        .eq([
            (Some("a"), Some("completed alpha")),
            (Some("b"), Some("completed beta")),
        ])
}

#[tokio::test]
async fn failed_continuation_preserves_both_approved_results_without_replay() {
    let initial = body(
        &[
            json!([{"index":0,"id":"a","function":{"name":"alpha","arguments":"{"}},
               {"index":1,"id":"b","function":{"name":"beta","arguments":"{"}}]),
            json!([{"index":1,"id":"","function":{"name":"beta","arguments":"}"}},
               {"index":0,"id":"a","function":{"name":"","arguments":"}"}}]),
        ],
        true,
    );
    let partial = json!([{"index":0,"id":"pending","function":{"name":"alpha","arguments":"{}"}}]);
    let conflict = body(
        &[partial.clone(), json!([{"index":0,"id":"changed"}])],
        true,
    );
    let eof = frame(&partial);
    for (response, reason) in [
        (conflict, "conflicting tool call identity: id"),
        (eof, "closed without explicit terminal signal"),
    ] {
        let mut server = mockito::Server::new_async().await;
        let first = server
            .mock("POST", "/chat/completions")
            .with_header("content-type", "text/event-stream")
            .with_body(initial.clone())
            .expect(1)
            .create_async()
            .await;
        let second = server
            .mock("POST", "/chat/completions")
            .match_request(has_both_results)
            .with_header("content-type", "text/event-stream")
            .with_body(response)
            .expect(1)
            .create_async()
            .await;

        let root = tempfile::tempdir().expect("workspace");
        let workspace = root.path().to_owned();
        let session = talos_session::SessionManager::with_dir(workspace.join("sessions"))
            .create_session("two-tools", "")
            .expect("session");
        let provider = OpenAIProvider::new("synthetic", "fixture").with_base_url(server.url());
        let mut tools = ToolRegistry::new();
        let counters = ["alpha", "beta"].map(|name| {
            Arc::new(Counter {
                name,
                calls: AtomicUsize::new(0),
            })
        });
        for counter in &counters {
            tools.register(counter.clone());
        }
        let approvals = Arc::new(Approvals::default());
        let engine = talos_permission::PermissionEngine::with_workspace_root(workspace.clone());
        let mut agent = talos_agent::Agent::with_security(
            Arc::new(provider),
            tools,
            Some(Arc::new(engine)),
            None,
            workspace.clone(),
        )
        .with_approval_resolver(approvals.clone());
        agent.set_tool_protocol(ToolProtocol::Native);
        let (mut handle, mut actor) = talos_agent::session::AppServerSession::new(
            agent,
            SessionConfig {
                runtime_policy: RuntimePolicy::interactive(),
                workspace_root: workspace,
                initial_history: vec![],
                model_context_limit: 128_000,
            },
        );
        actor.set_persistence(session.clone(), talos_session::SessionMetadata::default());
        let task = tokio::spawn(async move { actor.run().await });
        tokio::time::timeout(Duration::from_secs(10), async {
            handle
                .sq_tx
                .send(SessionOp::Submit {
                    message: "run both".into(),
                })
                .await
                .expect("submit");
            loop {
                let event = handle.eq_rx.recv().await.expect("session event");
                if let SessionEvent::TurnEvent {
                    payload: TurnEventPayload::Completed { status },
                    ..
                } = event
                {
                    let TurnCompletionStatus::Error { message } = status else {
                        panic!("expected a failed continuation, got {status:?}");
                    };
                    assert!(message.contains(reason), "{message}");
                    break;
                }
            }
            handle
                .sq_tx
                .send(SessionOp::Shutdown)
                .await
                .expect("shutdown");
            task.await.expect("session actor");
        })
        .await
        .expect("bounded turn");

        first.assert_async().await;
        second.assert_async().await;
        assert_eq!(approvals.0.load(Ordering::SeqCst), 2);
        for counter in counters {
            assert_eq!(counter.calls.load(Ordering::SeqCst), 1, "{}", counter.name);
        }
        let messages = session.read_messages().expect("persisted turn");
        let [
            Message::User { .. },
            Message::Assistant { tool_calls, .. },
            Message::Tool { result: a },
            Message::Tool { result: b },
        ] = messages.as_slice()
        else {
            panic!("unexpected persisted turn: {messages:?}");
        };
        assert_eq!(tool_calls.len(), 2);
        for (call, result, id, name) in [
            (&tool_calls[0], a, "a", "alpha"),
            (&tool_calls[1], b, "b", "beta"),
        ] {
            assert_eq!(call.id, id);
            assert_eq!(call.name, name);
            assert_eq!(result.tool_use_id, id);
            assert_eq!(result.content, format!("completed {name}"));
            assert!(!result.is_error);
        }
    }
}

#[path = "openai_chat_tool_calls/recovery.rs"]
mod recovery;
