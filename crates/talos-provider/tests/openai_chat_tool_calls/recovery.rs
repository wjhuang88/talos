//! One real session per script. Assertions span requests, approvals, effects,
//! observer traffic and the history reopened after actor shutdown.

use super::*;
use std::sync::Mutex;

fn native(index: usize, id: &str, name: &str, args: &str) -> Value {
    json!({"index":index,"id":id,"function":{"name":name,"arguments":args}})
}

fn response(calls: &[Value]) -> String {
    body(&[json!(calls)], true)
}

fn done() -> String {
    "data: {\"choices\":[{\"delta\":{\"content\":\"finished\"},\"finish_reason\":\"stop\"}]}\n\n"
        .into()
}

struct Run {
    status: TurnCompletionStatus,
    requests: Vec<Value>,
    effects: [usize; 2],
    approvals: usize,
    messages: Vec<Message>,
    events: Vec<Value>,
}

#[derive(Clone, Copy, PartialEq)]
enum Decision {
    Approve,
    Deny,
    Cancel,
}

struct Resolver {
    decision: Decision,
    count: AtomicUsize,
    waiting: tokio::sync::Notify,
}

#[async_trait::async_trait]
impl ApprovalResolver for Resolver {
    async fn resolve(
        &self,
        request: PermissionApprovalRequest,
        _: Duration,
    ) -> Result<talos_core::ApprovalChoice, ApprovalResolverError> {
        self.count.fetch_add(1, Ordering::SeqCst);
        if request.tool_name == "beta" {
            match self.decision {
                Decision::Cancel => {
                    self.waiting.notify_one();
                    return std::future::pending().await;
                }
                Decision::Deny => return Ok(talos_core::ApprovalChoice::Deny),
                Decision::Approve => {}
            }
        }
        Ok(talos_core::ApprovalChoice::ApproveOnce)
    }
}

async fn run(script: Vec<String>) -> Run {
    run_with(script, Decision::Approve).await
}

async fn run_with(script: Vec<String>, decision: Decision) -> Run {
    tokio::time::timeout(Duration::from_secs(15), async {
        let mut server = mockito::Server::new_async().await;
        let requests = Arc::new(Mutex::new(Vec::new()));
        let observed = requests.clone();
        let _endpoint = server
            .mock("POST", "/chat/completions")
            .with_header("content-type", "text/event-stream")
            .with_body_from_request(move |req| {
                let mut seen = observed.lock().expect("requests");
                let n = seen.len();
                seen.push(
                    serde_json::from_slice::<Value>(req.body().expect("request")).expect("json"),
                );
                script.get(n).cloned().unwrap_or_default().into_bytes()
            })
            .create_async()
            .await;
        let root = tempfile::tempdir().expect("workspace");
        let workspace = root.path().to_owned();
        let dir = workspace.join("sessions");
        let session = talos_session::SessionManager::with_dir(dir.clone())
            .create_session("correction", "")
            .expect("session");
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
        let approvals = Arc::new(Resolver {
            decision,
            count: AtomicUsize::new(0),
            waiting: tokio::sync::Notify::new(),
        });
        let provider =
            OpenAIProvider::new("credential-sentinel", "fixture").with_base_url(server.url());
        let mut agent = talos_agent::Agent::with_security(
            Arc::new(provider),
            tools,
            Some(Arc::new(
                talos_permission::PermissionEngine::with_workspace_root(workspace.clone()),
            )),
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
        let id = session.id;
        actor.set_persistence(session, talos_session::SessionMetadata::default());
        let task = tokio::spawn(async move { actor.run().await });
        handle
            .sq_tx
            .send(SessionOp::Submit {
                message: "one turn".into(),
            })
            .await
            .expect("submit");
        let mut events = vec![];
        let status = loop {
            let event = tokio::select! {
                event=handle.eq_rx.recv()=>event.expect("event"),
                _=approvals.waiting.notified()=>{
                    handle.sq_tx.send(SessionOp::Interrupt).await.expect("cancel correction");
                    continue;
                }
            };
            let observed = serde_json::to_string(&event).expect("wire event");
            assert!(!observed.contains("sentinel"), "{observed}");
            if let SessionEvent::TurnEvent { payload, .. } = event {
                match payload {
                    TurnEventPayload::Completed { status } => break status,
                    TurnEventPayload::Progress { event } => {
                        events.push(serde_json::to_value(event).expect("progress"))
                    }
                    _ => {}
                }
            }
        };
        handle
            .sq_tx
            .send(SessionOp::Shutdown)
            .await
            .expect("shutdown");
        task.await.expect("actor");
        let reopened = talos_session::SessionManager::with_dir(dir)
            .get_session(&id)
            .expect("reopen");
        let messages = reopened.read_messages().expect("history");
        assert!(
            !std::fs::read(&reopened.file_path)
                .expect("log")
                .windows(8)
                .any(|s| s == b"sentinel")
        );
        let requests = requests.lock().expect("requests").clone();
        assert!(!format!("{requests:?} {messages:?}").contains("sentinel"));
        Run {
            status,
            requests,
            messages,
            events,
            effects: counters.map(|counter| counter.calls.load(Ordering::SeqCst)),
            approvals: approvals.count.load(Ordering::SeqCst),
        }
    })
    .await
    .expect("bounded turn")
}

#[tokio::test]
async fn correct_only_the_unsent_call_after_a_write() {
    let run = run(vec![
        response(&[native(0, "write", "alpha", "{}")]),
        response(&[native(0, "invalid", "beta", "{\"query\":")]),
        response(&[native(0, "fixed", "beta", "{\"query\":\"好\"}")]),
        done(),
    ])
    .await;
    assert!(
        matches!(&run.status,TurnCompletionStatus::Success{final_text,..} if final_text=="finished"),
        "{:?}",
        run.status
    );
    assert_eq!(run.requests.len(), 4);
    assert_eq!(run.approvals, 2);
    assert_eq!(run.effects, [1, 1]);
    let correction = &run.requests[2];
    assert_eq!(correction["tools"].as_array().expect("tools").len(), 1);
    assert_eq!(correction["tools"][0]["function"]["name"], "beta");
    assert!(correction.to_string().contains("invalid_json"));
    assert!(
        correction["messages"]
            .as_array()
            .expect("messages")
            .iter()
            .any(|m| m["tool_call_id"] == "write" && m["content"] == "completed alpha")
    );
    let results = run
        .messages
        .iter()
        .filter_map(|msg| match msg {
            Message::Tool { result } => Some(result.tool_use_id.as_str()),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(results, ["write", "fixed"]);
    assert!(!format!("{:?}", run.messages).contains("invalid_json"));
    assert!(
        run.events
            .iter()
            .any(|event| event["type"] == "tool_call_diagnostic")
    );
}

fn diagnostics(run: &Run) -> Vec<&Value> {
    run.events
        .iter()
        .filter(|e| e["type"] == "tool_call_diagnostic")
        .map(|event| &event["diagnostic"])
        .collect()
}

fn bad() -> String {
    response(&[native(7, "sentinel-id", "beta", "{\"body\":\"sentinel\",")])
}

#[tokio::test]
async fn interleaved_valid_siblings_survive_both_terminal_styles() {
    for finish in [true, false] {
        let mixed = body(
            &[
                json!([
                    native(2, "last", "alpha", "{\"p\":2"),
                    native(1, "sentinel-id", "beta", "{\"sentinel\":"),
                    native(0, "first", "alpha", "{\"p\":\"中")
                ]),
                json!([{"index":0,"function":{"arguments":"文\"}"}},{"index":1,"function":{"arguments":"?"}},{"index":2,"function":{"arguments":"}"}}]),
            ],
            finish,
        );
        let result = run(vec![
            mixed,
            response(&[native(0, "fixed", "beta", "{}")]),
            done(),
        ])
        .await;
        assert!(
            matches!(result.status, TurnCompletionStatus::Success { .. }),
            "{:?}",
            result.status
        );
        assert_eq!(result.effects, [2, 1]);
        assert_eq!(result.approvals, 3);
        assert_eq!(result.requests.len(), 3);
        let ds = diagnostics(&result);
        assert_eq!(ds.len(), 1);
        let d = ds[0];
        assert_eq!(d["failure"], "invalid_json");
        assert_eq!(
            d["finish_reason"],
            if finish {
                json!("tool_calls")
            } else {
                Value::Null
            }
        );
        assert_eq!(d["argument_fragments"], 2);
        assert_eq!(d["argument_bytes"], r#"{"sentinel":?"#.len());
        assert_eq!(d["parse_error"]["category"], "syntax");
        assert_eq!(d["parse_error"]["line"], 1);
        assert_eq!(d["parse_error"]["column"], 13);
        assert_eq!(d["index"], 1);
        assert_eq!(d["recovery_attempts"], 1);
        assert_eq!(d["dispatch"], "not_dispatched");
        assert_eq!(d["action"], "request_correction");
        let mut ids = Vec::new();
        for msg in &result.messages {
            match msg {
                Message::Assistant { tool_calls, .. } => {
                    for call in tool_calls {
                        if call.id == "first" {
                            assert_eq!(call.input["p"], "中文");
                        }
                        ids.push(call.id.as_str());
                    }
                }
                Message::Tool { result } => assert!(!result.is_error),
                _ => {}
            }
        }
        assert_eq!(ids, ["first", "last", "fixed"]);
        assert_eq!(
            ids,
            result
                .messages
                .iter()
                .filter_map(|m| match m {
                    Message::Tool { result } => Some(result.tool_use_id.as_str()),
                    _ => None,
                })
                .collect::<Vec<_>>()
        );
    }
}

#[tokio::test]
async fn explicit_length_missing_terminal_and_unknown_are_not_parse_retries() {
    for (end, reason, observed) in [
        ("length", "length", json!("length")),
        ("", "missing_terminal", Value::Null),
        ("sentinel-finish", "unknown", json!("other")),
    ] {
        let mut text = frame(&json!([native(3, "sentinel-id", "beta", "{\"p\":\"敏感")]));
        if !end.is_empty() {
            text.push_str(&format!(
                "data: {}\n\n",
                json!({"choices":[{"delta":{},"finish_reason":end}]})
            ));
        }
        let r = run(vec![text]).await;
        assert!(
            matches!(r.status, TurnCompletionStatus::Error { .. }),
            "{:?}",
            r.status
        );
        assert_eq!(r.requests.len(), 1);
        assert_eq!(r.effects, [0, 0]);
        assert_eq!(r.approvals, 0);
        let ds = diagnostics(&r);
        assert_eq!(ds.len(), 1);
        assert_eq!(ds[0]["failure"], reason);
        assert_eq!(ds[0]["finish_reason"], observed);
        assert_eq!(ds[0]["argument_bytes"], "{\"p\":\"敏感".len());
        assert_eq!(ds[0]["argument_fragments"], 1);
        assert_eq!(ds[0]["recovery_attempts"], 0);
        assert_eq!(ds[0]["action"], "stop");
    }
}

#[tokio::test]
async fn second_bad_response_stops_without_extra_admission() {
    let r = run(vec![bad(), bad()]).await;
    assert!(
        matches!(&r.status,TurnCompletionStatus::Error{message} if message.contains("after one correction")),
        "{:?}",
        r.status
    );
    assert_eq!(r.requests.len(), 2);
    assert_eq!(r.effects, [0, 0]);
    assert_eq!(r.approvals, 0);
    let ds = diagnostics(&r);
    assert_eq!(ds.len(), 2);
    assert_eq!(ds[1]["action"], "exhausted");
    assert_eq!(ds[1]["recovery_attempts"], 1);
    assert_eq!(ds[1]["parse_error"]["category"], "eof");
}

#[tokio::test]
async fn refuse_unrelated_replacements_and_replays_even_with_a_new_id() {
    let write = response(&[native(0, "prior", "beta", "{}")]);
    for correction in [
        response(&[native(0, "new", "beta", "{}")]),
        response(&[native(0, "prior", "beta", r#"{"different":true}"#)]),
        response(&[native(0, "new", "alpha", "{}")]),
        response(&[
            native(0, "a", "beta", r#"{"valid":true}"#),
            native(1, "b", "alpha", "{}"),
        ]),
        done(),
    ] {
        let r = run(vec![write.clone(), bad(), correction]).await;
        assert!(
            matches!(r.status, TurnCompletionStatus::Error { .. }),
            "{:?}",
            r.status
        );
        assert_eq!(r.requests.len(), 3);
        assert_eq!(r.effects, [0, 1]);
        assert_eq!(r.approvals, 1);
        assert_eq!(
            diagnostics(&r).last().expect("diagnostic")["action"],
            "rejected_correction"
        );
    }
}

#[tokio::test]
async fn corrected_calls_still_need_valid_input_and_fresh_permission() {
    for (args, decision, approvals) in [
        ("[]", Decision::Approve, 0),
        ("{}", Decision::Deny, 1),
        ("{}", Decision::Cancel, 1),
    ] {
        let r = run_with(
            vec![bad(), response(&[native(0, "new", "beta", args)]), done()],
            decision,
        )
        .await;
        assert_eq!(r.effects, [0, 0]);
        assert_eq!(r.approvals, approvals);
        if decision == Decision::Cancel {
            assert!(
                matches!(r.status, TurnCompletionStatus::Cancelled),
                "{:?}",
                r.status
            );
            assert_eq!(r.requests.len(), 2);
        } else {
            assert_eq!(r.requests.len(), 3);
            assert!(r.messages.iter().any(|m|matches!(m, Message::Tool { result } if result.is_error && result.tool_use_id=="new")));
        }
    }
}

#[tokio::test]
async fn lost_write_reply_blocks_correction_in_the_same_or_a_later_batch() {
    let lost = native(0, "sent", "alpha", r#"{"lose_reply":true}"#);
    for script in [
        vec![response(&[lost.clone(), native(1, "bad", "beta", "{")])],
        vec![response(&[lost]), bad()],
        vec![
            bad(),
            response(&[native(0, "corrected", "beta", r#"{"lose_reply":true}"#)]),
        ],
    ] {
        let count = script.len();
        let r = run(script).await;
        assert!(
            matches!(&r.status, TurnCompletionStatus::Error{message} if message.contains("Verify")),
            "{:?}",
            r.status
        );
        assert_eq!(r.requests.len(), count);
        assert_eq!(r.effects.iter().sum::<usize>(), 1);
        assert_eq!(r.approvals, 1);
        let ds = diagnostics(&r);
        assert_eq!(ds.len(), 2);
        assert_eq!(ds[0]["dispatch"], "not_dispatched");
        assert_eq!(ds[0]["failure"], "invalid_json");
        let uncertain = ds[1];
        assert_eq!(uncertain["action"], "verify_outcome");
        assert_eq!(uncertain["dispatch"], "unknown");
        assert!(uncertain["index"].is_null());
        assert!(uncertain["parse_error"].is_null());
        assert!(
            r.messages
                .iter()
                .any(|m| matches!(m, Message::Tool { result } if result.is_error))
        );
    }
}

#[tokio::test]
async fn recover_a_set_once_in_order_and_keep_the_correction_prefix_unique() {
    let pair = response(&[
        native(5, "sentinel-b", "beta", "{"),
        native(2, "sentinel-a", "alpha", "["),
    ]);
    let replacement = response(&[native(0, "a", "alpha", "{}"), native(1, "b", "beta", "{}")]);
    let r = run(vec![pair.clone(), replacement.clone(), done()]).await;
    assert!(
        matches!(r.status, TurnCompletionStatus::Success { .. }),
        "{:?}",
        r.status
    );
    assert_eq!(r.requests.len(), 3);
    assert_eq!(r.effects, [1, 1]);
    assert_eq!(r.approvals, 2);
    let ds = diagnostics(&r);
    assert_eq!(ds.len(), 2);
    assert_eq!(ds[0]["index"], 2);
    assert_eq!(ds[1]["index"], 5);
    for replay in [
        native(0, "a", "alpha", r#"{"p":3}"#),
        native(0, "another", "beta", "{}"),
    ] {
        let r = run(vec![pair.clone(), replacement.clone(), response(&[replay])]).await;
        assert!(matches!(r.status, TurnCompletionStatus::Error { .. }));
        assert_eq!(r.effects, [1, 1]);
        assert_eq!(r.approvals, 2);
        assert_eq!(r.requests.len(), 3);
        assert_eq!(
            diagnostics(&r).last().expect("rejection")["action"],
            "rejected_correction"
        );
    }
    for wrong in [
        response(&[native(0, "a", "beta", "{}"), native(1, "b", "alpha", "{}")]),
        response(&[
            native(0, "sentinel-dupe", "alpha", "{}"),
            native(1, "sentinel-dupe", "beta", "{}"),
        ]),
        response(&[native(0, "a", "alpha", "{}")]),
    ] {
        let r = run(vec![pair.clone(), wrong]).await;
        assert!(matches!(r.status, TurnCompletionStatus::Error { .. }));
        assert_eq!(r.effects, [0, 0]);
        assert_eq!(r.approvals, 0);
        assert_eq!(r.requests.len(), 2);
    }
}

#[tokio::test]
async fn exclude_ambiguous_unregistered_or_excessive_rejections() {
    for calls in [
        vec![native(0, "sentinel-id", "sentinel-tool", "{")],
        vec![
            native(0, "sentinel-id", "alpha", "{}"),
            native(1, "sentinel-id", "beta", "["),
        ],
        (0..17)
            .map(|i| native(i, &format!("sentinel-{i}"), "beta", "["))
            .collect(),
    ] {
        let r = run(vec![response(&calls)]).await;
        assert!(matches!(r.status, TurnCompletionStatus::Error { .. }));
        assert_eq!(r.effects, [0, 0]);
        assert_eq!(r.approvals, 0);
        assert_eq!(r.requests.len(), 1);
        assert_eq!(diagnostics(&r).last().expect("rejection")["action"], "stop");
    }
}

#[tokio::test]
async fn another_malformed_call_after_success_cannot_reset_the_budget() {
    let r = run(vec![
        bad(),
        response(&[native(0, "b", "beta", "{}")]),
        bad(),
    ])
    .await;
    assert!(matches!(r.status, TurnCompletionStatus::Error { .. }));
    assert_eq!(r.effects, [0, 1]);
    assert_eq!(r.requests.len(), 3);
    assert_eq!(r.approvals, 1);
    assert_eq!(
        diagnostics(&r).last().expect("rejection")["action"],
        "exhausted"
    );
    assert!(r.messages.iter().any(
        |m| matches!(m, Message::Tool{result} if result.tool_use_id=="b" && !result.is_error)
    ));
}

#[tokio::test]
async fn stop_at_uncertainty_before_the_next_sibling_and_reopen_only_closed_pairs() {
    let lost = native(0, "sent", "alpha", r#"{"lose_reply":true}"#);
    let later = native(1, "later", "beta", "{}");
    for script in [
        vec![response(&[
            lost.clone(),
            later.clone(),
            native(2, "bad", "alpha", "{"),
        ])],
        vec![
            response(&[
                native(0, "bad-a", "alpha", "{"),
                native(1, "bad-b", "beta", "{"),
            ]),
            response(&[lost, later]),
        ],
    ] {
        let count = script.len();
        let r = run(script).await;
        assert!(matches!(r.status, TurnCompletionStatus::Error { .. }));
        assert_eq!(r.requests.len(), count);
        assert_eq!(r.effects, [1, 0]);
        assert_eq!(r.approvals, 1);
        assert_eq!(
            diagnostics(&r).last().expect("verify")["action"],
            "verify_outcome"
        );
        assert!(r.messages.iter().any(
            |m| matches!(m, Message::Tool {result} if result.is_error && result.tool_use_id=="sent")
        ));
        assert!(!format!("{:?}", r.messages).contains("later"));
    }
}

#[tokio::test]
async fn interrupt_while_approving_second_sibling_preserves_the_first_receipt() {
    let first = native(0, "written", "alpha", "{}");
    let second = native(1, "waiting", "beta", "{}");
    for script in [
        vec![response(&[
            first.clone(),
            second.clone(),
            native(2, "bad", "alpha", "{"),
        ])],
        vec![
            response(&[
                native(0, "bad-a", "alpha", "{"),
                native(1, "bad-b", "beta", "{"),
            ]),
            response(&[first, second]),
        ],
    ] {
        let count = script.len();
        let r = run_with(script, Decision::Cancel).await;
        assert!(
            matches!(r.status, TurnCompletionStatus::Cancelled),
            "{:?}",
            r.status
        );
        assert_eq!(r.requests.len(), count);
        assert_eq!(r.effects, [1, 0]);
        assert_eq!(r.approvals, 2);
        assert!(r.messages.iter().any(|m|matches!(m,Message::Assistant{tool_calls,..} if tool_calls.len()==1 && tool_calls[0].id=="written")));
        assert!(r.messages.iter().any(|m|matches!(m, Message::Tool {result} if result.tool_use_id=="written" && !result.is_error)));
        assert!(!format!("{:?}", r.messages).contains("waiting"));
    }
}

#[tokio::test]
async fn validation_and_approval_refusals_also_occupy_call_ids() {
    for (args, decision) in [("[]", Decision::Approve), ("{}", Decision::Deny)] {
        let r = run_with(
            vec![
                response(&[native(0, "refused", "beta", args)]),
                bad(),
                response(&[native(0, "refused", "beta", r#"{"x":1}"#)]),
            ],
            decision,
        )
        .await;
        assert!(matches!(r.status, TurnCompletionStatus::Error { .. }));
        assert_eq!(r.effects, [0, 0]);
        assert_eq!(r.requests.len(), 3);
        assert_eq!(r.approvals, usize::from(decision == Decision::Deny));
        assert_eq!(
            diagnostics(&r).last().expect("stop")["action"],
            "rejected_correction"
        );
        assert_eq!(
            r.messages
                .iter()
                .filter(|m| matches!(m,Message::Tool{result} if result.tool_use_id=="refused"))
                .count(),
            1
        );
    }
}
