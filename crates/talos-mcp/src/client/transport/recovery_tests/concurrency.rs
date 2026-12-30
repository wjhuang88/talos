use super::*;

#[tokio::test]
async fn simultaneous_users_share_recovery_and_healthy_calls_do_not_serialize() {
    let mut peer = Peer::bind().await;
    let d = peer.expired_client().await;
    const USERS: usize = 20;
    let responses = run(
        futures_util::future::join_all(
            (1..=USERS).map(|n| observe_mcp_call(d.call_tool("echo", input(n)))),
        ),
        async {
            peer.advertise(json!([echo()])).await;
            // Hold two replies at once. A global or per-server call lock would deadlock.
            let first = peer.post("tools/call").await;
            peer.success().await;
            let n = peer.calls[1];
            peer.effects.push(n);
            peer.reply(
                first,
                json!({"content":[{"type":"text","text":n.to_string()}]}),
            )
            .await;
            for _ in 2..USERS {
                peer.success().await;
            }
        },
    )
    .await;
    for (i, (result, evidence)) in responses.into_iter().enumerate() {
        assert_eq!(
            result.expect("recovered")["content"][0]["text"],
            (i + 1).to_string()
        );
        assert_eq!(
            evidence,
            Some(McpCallOutcome {
                delivery: Replied,
                session_loss: Some(Expired)
            })
        );
    }
    peer.calls.sort_unstable();
    peer.effects.sort_unstable();
    assert_eq!(peer.calls, (0..=USERS).collect::<Vec<_>>());
    assert_eq!(peer.effects, (1..=USERS).collect::<Vec<_>>());
    assert_eq!((peer.session, peer.lists), (2, 2));
}

#[tokio::test]
async fn a_failed_handshake_is_shared_but_a_later_invocation_can_recover() {
    let mut peer = Peer::bind().await;
    let d = peer.expired_client().await;
    let mut held = Box::pin(d.call_tool("echo", input(10)));
    assert!(futures_util::poll!(&mut held).is_pending());
    let outcomes = run(
        futures_util::future::join_all(
            (1..=8).map(|n| observed(d.call_tool("echo", input(n)), Unsent, Some(Expired))),
        ),
        async {
            peer.post("initialize")
                .await
                .respond("503 Service Unavailable", "", "private fixture text")
                .await;
        },
    )
    .await;
    for outcome in outcomes {
        let error = outcome.expect_err("failed recovery").to_string();
        assert!(
            error.contains("not sent") && !error.contains("private fixture text"),
            "{error}"
        );
    }
    run(d.call_tool("echo", input(9)), async {
        peer.advertise(json!([echo()])).await;
        peer.success().await;
    })
    .await
    .expect("later independent attempt");
    held.await
        .expect_err("old waiter observes the original failure");
    assert_eq!(peer.calls, [0, 9]);
    assert_eq!((peer.session, peer.lists), (3, 2));
}

#[tokio::test]
async fn cancelling_the_first_waiter_during_recovery_keeps_the_second_alive() {
    let mut peer = Peer::bind().await;
    let d = peer.expired_client().await;
    let (arrived, wait) = tokio::sync::oneshot::channel();
    let (resume, resumed) = tokio::sync::oneshot::channel();
    run(
        async {
            let mut first = Box::pin(d.call_tool("echo", input(1)));
            let mut second = Box::pin(d.call_tool("echo", input(2)));
            assert!(futures_util::poll!(&mut first).is_pending());
            assert!(futures_util::poll!(&mut second).is_pending());
            tokio::select! {
                signal=wait=>signal.expect("listing started"),
                result=&mut first=>panic!("premature completion {result:?}"),
            }
            drop(first);
            resume.send(()).expect("resume");
            second.await.expect("surviving waiter");
        },
        async {
            peer.handshake("fixture").await;
            let list = peer.post("tools/list").await;
            arrived.send(()).expect("signal");
            resumed.await.expect("cancelled");
            peer.reply(list, json!({"tools":[echo()]})).await;
            peer.success().await;
        },
    )
    .await;
    assert_eq!(peer.calls, [0, 2]);
    assert_eq!(peer.lists, 2);
}

#[tokio::test]
async fn a_late_failure_cannot_expire_the_replacement() {
    let mut peer = Peer::bind().await;
    let t = peer.http();
    let d = run(discover(t), peer.advertise(json!([echo()]))).await;
    let (ready, wait) = tokio::sync::oneshot::channel();
    let slow = observed(d.call_tool("echo", input(1)), Unknown, Some(Expired));
    let fast = async {
        wait.await.expect("in flight");
        observed(d.call_tool("echo", input(2)), Unknown, Some(Expired))
            .await
            .expect_err("expired");
        observed(d.call_tool("echo", input(3)), Replied, Some(Expired))
            .await
            .expect("new");
    };
    run(
        async {
            let (lost, ()) = tokio::join!(slow, fast);
            lost.expect_err("late expiry");
            observed(d.call_tool("echo", input(4)), Replied, None)
                .await
                .expect("still live");
        },
        async {
            let mut slow = peer.post("tools/call").await;
            ready.send(()).expect("started");
            peer.expire().await;
            peer.advertise(json!([echo()])).await;
            peer.success().await;
            slow.respond("404 Not Found", "", "").await;
            peer.success().await;
        },
    )
    .await;
    assert_eq!(peer.calls, [1, 2, 3, 4]);
    assert_eq!(peer.effects, [3, 4]);
    assert_eq!(peer.session, 2);
}

#[tokio::test]
async fn two_clients_on_one_url_can_progress_during_an_unrelated_recovery() {
    let mut peer = Peer::bind().await;
    let first = peer.expired_client().await;
    let second = run(discover(peer.http()), peer.advertise(json!([echo()]))).await;
    let (begin, wait) = tokio::sync::oneshot::channel();
    run(
        async {
            let (one, two) = tokio::join!(
                observed(first.call_tool("echo", input(1)), Replied, Some(Expired)),
                async {
                    wait.await.expect("opening new session");
                    observed(second.call_tool("echo", input(2)), Replied, None).await
                }
            );
            one.expect("recovered");
            two.expect("independent");
        },
        async {
            peer.handshake("fixture").await;
            let blocked = peer.post("tools/list").await;
            begin.send(()).expect("notify");
            let other = peer.post_on("tools/call", 2).await;
            peer.reply(other, json!({"content":[{"type":"text","text":"other"}]}))
                .await;
            peer.reply(blocked, json!({"tools":[echo()]})).await;
            peer.success().await;
        },
    )
    .await;
    assert_eq!(peer.calls, [0, 2, 1]);
    assert_eq!(peer.session, 3);
}

#[tokio::test]
async fn abandoned_http_posts_expire_even_without_polling_their_callers() {
    let mut peer = Peer::bind().await;
    let t = peer.http();
    let d = run(discover(t.clone()), peer.advertise(json!([echo()]))).await;
    let mut held = vec![];
    bounded(Duration::from_secs(3), async {
        let mut calls = Box::pin(futures_util::future::join_all(
            (1..=16).map(|n| d.call_tool("echo", input(n))),
        ));
        tokio::select! {
            result = &mut calls => panic!("unexpected {result:?}"),
            _ = async { for _ in 0..16 { held.push(peer.post("tools/call").await); } } => {}
        }
        drop(calls);
    })
    .await
    .expect("received all calls");
    bounded(REQUEST_TIMEOUT * 3, async {
        while t.session.sessions.loss().await.is_none() {
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("independent deadline");
    run(
        observed(d.call_tool("echo", input(17)), Replied, Some(Closed)),
        async {
            peer.advertise(json!([echo()])).await;
            peer.success().await;
        },
    )
    .await
    .expect("fresh session");
    peer.calls.sort_unstable();
    assert_eq!(peer.calls, (1..=17).collect::<Vec<_>>());
    assert_eq!(peer.effects, [17]);
}

#[tokio::test]
async fn even_a_shared_open_without_a_caller_timeout_has_a_deadline() {
    let mut peer = Peer::bind().await;
    let url = peer.url.clone();
    let t = run(
        async {
            let t = McpTransport::connect_legacy_sse("fixture".into(), url, None, HeaderMap::new())
                .await
                .expect("connect");
            let _ = discover(t.clone()).await;
            while t.session.sessions.loss().await.is_none() {
                tokio::task::yield_now().await;
            }
            t
        },
        async {
            peer.sse(false).await;
            peer.advertise(json!([echo()])).await;
            drop(peer.events.take());
        },
    )
    .await;
    let mut loss = None;
    let mut held = Box::pin(t.service(true, &mut loss));
    assert!(futures_util::poll!(&mut held).is_pending());
    run(
        async {
            assert!(matches!(
                t.service(true, &mut None).await,
                Err(McpError::Timeout { .. })
            ));
            let d = McpDispatcher::new("fixture".into(), t.clone());
            observed(d.call_tool("echo", input(1)), Replied, Some(Closed))
                .await
                .expect("new attempt");
        },
        async {
            let (mut stream, raw) = peer.accept().await;
            assert!(raw.starts_with("GET /mcp "));
            stream
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\n\r\n")
                .await
                .expect("no announcement");
            peer.sse(false).await;
            peer.advertise(json!([echo()])).await;
            peer.success().await;
        },
    )
    .await;
    assert!(matches!(held.await, Err(McpError::Timeout { .. })));
    assert_eq!(peer.calls, [1]);
}
