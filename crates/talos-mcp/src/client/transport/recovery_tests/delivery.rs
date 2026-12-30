use super::*;

#[tokio::test]
async fn dropping_locally_queued_work_prevents_a_late_post() {
    let mut peer = Peer::bind().await;
    let t = peer.http();
    run(
        async {
            let d = discover(t).await;
            let mut call = Box::pin(d.call_tool("echo", input(1)));
            assert!(futures_util::poll!(&mut call).is_pending());
            drop(call);
            d.call_tool("echo", input(2)).await.expect("control");
        },
        async {
            peer.advertise(json!([echo()])).await;
            peer.success().await;
            assert_eq!(peer.calls, [2]);
        },
    )
    .await;
    assert_eq!(peer.effects, [2]);
}

#[tokio::test]
async fn retained_sse_adapter_reports_lost_effect_and_fresh_call_with_one_hook_pair_each() {
    let mut peer = Peer::bind().await;
    let hooks = Arc::new(Hooks::default());
    let url = peer.url.clone();
    run(
        async {
            let tools = tools(url, "sse", hooks.clone()).await;
            let tool = &tools[0];
            let result = observed(tool.execute(input(1)), Unknown, Some(Closed)).await;
            assert!(result.is_error && result.content.contains("outcome unknown"));
            let result = observed(tool.execute(input(2)), Replied, Some(Closed)).await;
            assert!(!result.is_error);
            assert_eq!(result.content, "2");
        },
        async {
            peer.sse(false).await;
            peer.advertise(json!([echo()])).await;
            let mut call = peer.post("tools/call").await;
            peer.effects.push(peer.calls[0]);
            call.respond("202 Accepted", "", "").await;
            drop(peer.events.take());
            peer.sse(false).await;
            peer.advertise(json!([echo()])).await;
            peer.success().await;
        },
    )
    .await;
    assert_eq!(peer.calls, [1, 2]);
    assert_eq!(peer.effects, [1, 2]);
    assert_eq!(
        *hooks.proposed.lock().expect("proposals"),
        [input(1), input(2)]
    );
    assert_eq!(
        *hooks.results.lock().expect("results"),
        [(input(1), true), (input(2), false)]
    );
}

#[tokio::test]
async fn timeout_before_and_after_handoff_have_distinct_delivery_evidence() {
    let mut peer = Peer::bind().await;
    let d = peer.expired_client().await;
    let before = run(
        observed(d.call_tool("echo", input(1)), Unsent, Some(Expired)),
        async {
            let _blocked = peer.post("initialize").await;
            tokio::time::sleep(REQUEST_TIMEOUT * 2).await;
        },
    )
    .await;
    assert!(
        matches!(before, Err(McpError::Timeout { .. })),
        "{before:?}"
    );
    let after = run(
        observed(d.call_tool("echo", input(2)), Unknown, Some(Expired)),
        async {
            peer.advertise(json!([echo()])).await;
            let _blocked = peer.post("tools/call").await;
            peer.effects.push(2);
            tokio::time::sleep(REQUEST_TIMEOUT * 2).await;
        },
    )
    .await;
    assert!(matches!(after, Err(McpError::Timeout { .. })), "{after:?}");
    assert_eq!(peer.calls, [0, 2]);
    assert_eq!(peer.effects, [2]);
}

#[tokio::test]
async fn dropping_a_sent_call_does_not_replay_it_after_expiry() {
    let mut peer = Peer::bind().await;
    let t = peer.http();
    let d = run(discover(t.clone()), peer.advertise(json!([echo()]))).await;
    let mut pending = Box::pin(d.call_tool("echo", input(1)));
    let mut accepted = bounded(Duration::from_secs(3), async {
        tokio::select! {
            result=&mut pending=>panic!("unexpected {result:?}"),
            call=peer.post("tools/call")=>call,
        }
    })
    .await
    .expect("received call");
    peer.effects.push(1);
    drop(pending);
    accepted.respond("404 Not Found", "", "").await;
    run(
        async {
            while t.session.sessions.loss().await.is_none() {
                tokio::task::yield_now().await;
            }
            d.call_tool("echo", input(2)).await.expect("new call");
        },
        async {
            peer.advertise(json!([echo()])).await;
            peer.success().await;
        },
    )
    .await;
    assert_eq!(peer.calls, [1, 2]);
    assert_eq!(peer.effects, [1, 2]);
}

#[tokio::test]
async fn observers_are_isolated_and_refuse_ambiguous_evidence() {
    let mut peer = Peer::bind().await;
    let url = peer.url.clone();
    let hooks = Arc::new(Hooks::default());
    let tools = run(tools(url, "http", hooks), peer.advertise(json!([echo()]))).await;
    let invoke = |n| tools[0].execute(input(n));
    let (_, empty) = observe_mcp_call(async {}).await;
    assert!(empty.is_none());
    run(
        async {
            let ((_, inner), outer) = observe_mcp_call(observe_mcp_call(invoke(1))).await;
            assert_eq!(inner.expect("inner").delivery, Replied);
            assert!(outer.is_none());
            let (_, multiple) = observe_mcp_call(async {
                invoke(2).await;
                invoke(3).await;
            })
            .await;
            assert!(multiple.is_none());
            let (a, b) = tokio::join!(observe_mcp_call(invoke(4)), observe_mcp_call(invoke(5)));
            assert!(a.0.is_error != b.0.is_error);
            for (result, evidence) in [a, b] {
                assert_eq!(
                    evidence.expect("each call").delivery,
                    if result.is_error { Unknown } else { Replied }
                );
            }
        },
        async {
            for _ in 0..3 {
                peer.success().await;
            }
            let mut failed = peer.post("tools/call").await;
            peer.success().await;
            failed.respond("404 Not Found", "", "").await;
        },
    )
    .await;
    peer.calls.sort_unstable();
    assert_eq!(peer.calls, [1, 2, 3, 4, 5]);
}

#[tokio::test]
async fn a_cancelled_adapter_and_a_completed_call_are_not_one_unsent_call() {
    let mut peer = Peer::bind().await;
    let mut ambiguous = echo();
    ambiguous["name"] = json!("ambiguous");
    let registry = run(
        tools(peer.url.clone(), "http", Arc::default()),
        peer.advertise(json!([echo(), ambiguous, ambiguous])),
    )
    .await;
    let (arrived, wait) = tokio::sync::oneshot::channel();
    let (_, outcome) = run(
        observe_mcp_call(async {
            let mut first = registry
                .iter()
                .find(|t| t.name().ends_with(":echo"))
                .expect("echo")
                .execute(input(1));
            tokio::select! {
                result = &mut first => panic!("premature result {result:?}"),
                signal = wait => signal.expect("first received"),
            }
            drop(first);
            let second = registry
                .iter()
                .find(|t| t.name().ends_with(":ambiguous"))
                .expect("tool")
                .execute(input(2))
                .await;
            assert!(second.is_error && second.content.contains("not sent"));
        }),
        async {
            let _held = peer.post("tools/call").await;
            peer.effects.push(1);
            // The second call uses an ambiguous name, known since startup.
            arrived.send(()).expect("received");
        },
    )
    .await;
    assert!(outcome.is_none(), "{outcome:?}");
    assert_eq!(peer.calls, [1]);
    assert_eq!(peer.effects, [1]);
}
