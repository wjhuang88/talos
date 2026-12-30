use super::*;

#[tokio::test]
async fn both_sse_endpoints_recover_once_for_two_new_calls_after_eof() {
    for explicit in [false, true] {
        let mut peer = Peer::bind().await;
        let url = peer.url.clone();
        peer.check_header = true;
        let mut headers = HeaderMap::new();
        headers.insert("x-fixture", HeaderValue::from_static("keep"));
        let client = async {
            let post = explicit.then(|| url.replace("/mcp", "/explicit"));
            let t = McpTransport::connect_legacy_sse("fixture".into(), url, post, headers)
                .await
                .expect("connect");
            let d = discover(t.clone()).await;
            observed(d.call_tool("echo", input(1)), Replied, None)
                .await
                .expect("first");
            while t.session.sessions.loss().await.is_none() {
                tokio::task::yield_now().await;
            }
            for n in [2, 3] {
                let result = observed(
                    d.call_tool("echo", input(n)),
                    Replied,
                    (n == 2).then_some(Closed),
                )
                .await
                .expect("new call");
                assert_eq!(result["content"][0]["text"], n.to_string());
            }
        };
        run(client, async {
            peer.sse(explicit).await;
            peer.advertise(json!([echo()])).await;
            peer.success().await;
            drop(peer.events.take());
            peer.sse(explicit).await;
            peer.advertise(json!([echo()])).await;
            peer.success().await;
            peer.success().await;
        })
        .await;
        assert_eq!(peer.calls, [1, 2, 3]);
        assert_eq!(peer.lists, 2);
    }
}

#[tokio::test]
async fn expired_call_is_never_replayed_and_a_new_call_needs_a_fresh_list() {
    let mut peer = Peer::bind().await;
    let t = peer.http();
    run(
        async {
            let d = discover(t).await;
            d.call_tool("echo", input(1)).await.expect_err("expired");
            d.call_tool("echo", input(2)).await.expect("new call");
        },
        async {
            peer.advertise(json!([echo()])).await;
            peer.post("tools/call")
                .await
                .respond("404 Not Found", "", "")
                .await;
            peer.advertise(json!([echo()])).await;
            peer.success().await;
        },
    )
    .await;
    assert_eq!(peer.calls, [1, 2]);
    assert_eq!(peer.effects, [2]);
}

#[tokio::test]
async fn listener_expiry_triggers_validation_before_next_dispatch() {
    let mut peer = Peer::bind().await;
    peer.capture_get = true;
    let t = peer.http();
    let d = run(discover(t.clone()), peer.advertise(json!([echo()]))).await;
    run(
        async {
            while t.session.sessions.loss().await != Some(Expired) {
                tokio::task::yield_now().await;
            }
            observed(d.call_tool("echo", input(1)), Replied, Some(Expired))
                .await
                .expect("new session");
        },
        async {
            let mut get = peer.get_request().await;
            assert!(
                get.body
                    .as_str()
                    .expect("GET")
                    .to_lowercase()
                    .contains("mcp-session-id: s1")
            );
            get.respond("404 Not Found", "", "").await;
            peer.advertise(json!([echo()])).await;
            peer.success().await;
        },
    )
    .await;
    assert_eq!(peer.calls, [1]);
    assert_eq!(peer.lists, 2);
}

#[tokio::test]
async fn response_stream_expiry_is_unknown_but_a_real_rpc_error_is_a_reply() {
    let mut peer = Peer::bind().await;
    let t = peer.http();
    peer.capture_get = true;
    let d = run(discover(t), peer.advertise(json!([echo()]))).await;
    run(
        async {
            let error = observed(d.call_tool("echo", input(1)), Unknown, Some(Expired))
                .await
                .expect_err("lost");
            assert!(error.to_string().contains("outcome unknown"));
            let error = observed(d.call_tool("echo", input(2)), Replied, Some(Expired))
                .await
                .expect_err("peer reply");
            assert!(error.to_string().contains("Session expired (HTTP 404)"));
            observed(d.call_tool("echo", input(3)), Replied, None)
                .await
                .expect("still live");
        },
        async {
            peer.get_request()
                .await
                .respond("405 Method Not Allowed", "", "")
                .await;
            let mut post = peer.post("tools/call").await;
            peer.effects.push(1);
            let checkpoint = "id: checkpoint\nretry: 1\ndata: \n\n";
            post.respond("200 OK", "Content-Type: text/event-stream\r\n", checkpoint)
                .await;
            let mut resume = peer.get_request().await;
            assert!(
                resume
                    .body
                    .as_str()
                    .expect("resume")
                    .to_lowercase()
                    .contains("last-event-id: checkpoint")
            );
            resume.respond("404 Not Found", "", "").await;
            peer.advertise(json!([echo()])).await;
            let post = peer.post("tools/call").await;
            peer.error(post, -32603, "Session expired (HTTP 404)").await;
            peer.success().await;
        },
    )
    .await;
    assert_eq!(peer.calls, [1, 2, 3]);
    assert_eq!(peer.effects, [1, 3]);
}

#[tokio::test]
async fn redirects_cannot_resend_a_tool_post() {
    for legacy in [false, true] {
        let mut peer = Peer::bind().await;
        let url = peer.url.clone();
        let destination = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("redirect listener");
        let location = format!(
            "Location: http://{}/other\r\n",
            destination.local_addr().expect("address")
        );
        run(
            async {
                let transport = if legacy {
                    McpTransport::connect_legacy_sse("fixture".into(), url, None, HeaderMap::new())
                        .await
                        .expect("connect")
                } else {
                    McpTransport::streamable_http("fixture".into(), url, HeaderMap::new())
                        .expect("http")
                };
                let d = discover(transport).await;
                let (result, outcome) = observe_mcp_call(d.call_tool("echo", input(1))).await;
                assert!(result.is_err());
                assert_eq!(outcome.expect("evidence").delivery, Unknown);
            },
            async {
                if legacy {
                    peer.sse(false).await;
                }
                peer.advertise(json!([echo()])).await;
                peer.post("tools/call")
                    .await
                    .respond("307 Temporary Redirect", &location, "")
                    .await;
            },
        )
        .await;
        assert_eq!(peer.calls, [1]);
        assert!(futures_util::poll!(Box::pin(destination.accept())).is_pending());
    }
}

#[tokio::test]
async fn replacement_sse_endpoint_must_be_on_the_configured_origin() {
    let mut peer = Peer::bind().await;
    let url = peer.url.clone();
    let other = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("other origin");
    let address = other.local_addr().expect("address");
    run(
        async {
            let t = McpTransport::connect_legacy_sse("fixture".into(), url, None, HeaderMap::new())
                .await
                .expect("connect");
            let d = discover(t.clone()).await;
            while t.session.sessions.loss().await.is_none() {
                tokio::task::yield_now().await;
            }
            let error = observed(d.call_tool("echo", input(1)), Unsent, Some(Closed))
                .await
                .expect_err("different port");
            assert!(!error.to_string().contains("private-endpoint"));
        },
        async {
            peer.sse(false).await;
            peer.advertise(json!([echo()])).await;
            drop(peer.events.take());
            let (mut stream, raw) = peer.accept().await;
            assert!(raw.starts_with("GET /mcp "));
            let header = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\n\r\n";
            let wire = format!("{header}event: endpoint\ndata: //{address}/private-endpoint\n\n");
            stream
                .write_all(wire.as_bytes())
                .await
                .expect("announcement");
        },
    )
    .await;
    assert!(peer.calls.is_empty());
    assert!(futures_util::poll!(Box::pin(other.accept())).is_pending());
}

#[tokio::test]
async fn a_queued_call_can_recover_if_expiry_precedes_the_post() {
    let mut peer = Peer::bind().await;
    peer.check_header = true;
    let mut headers = HeaderMap::new();
    headers.insert("x-fixture", HeaderValue::from_static("keep"));
    let t =
        McpTransport::streamable_http("fixture".into(), peer.url.clone(), headers).expect("client");
    let d = run(discover(t.clone()), peer.advertise(json!([echo()]))).await;
    let live = t.service(true, &mut None).await.expect("live service");
    let mut call = Box::pin(observed(
        d.call_tool("echo", input(1)),
        Replied,
        Some(Expired),
    ));
    // On the single-threaded runtime the worker has not yet polled its queue.
    assert!(futures_util::poll!(&mut call).is_pending());
    live.health.expired();
    run(call, async {
        peer.advertise(json!([echo()])).await;
        peer.success().await;
    })
    .await
    .expect("recovered before dispatch");
    assert_eq!(peer.calls, [1]);
    assert_eq!((peer.session, peer.lists), (2, 2));
}

#[tokio::test]
async fn legacy_peers_without_identity_only_work_in_the_initial_session() {
    let mut peer = Peer::bind().await;
    let url = peer.url.clone();
    run(
        async {
            let t = McpTransport::connect_legacy_sse("fixture".into(), url, None, HeaderMap::new())
                .await
                .expect("connect");
            let d = discover(t.clone()).await;
            d.call_tool("echo", input(1))
                .await
                .expect("legacy discovery");
            while t.session.sessions.loss().await.is_none() {
                tokio::task::yield_now().await;
            }
            observed(d.call_tool("echo", input(2)), Unsent, Some(Closed))
                .await
                .expect_err("missing replacement identity");
        },
        async {
            for i in 1..=2 {
                peer.sse(false).await;
                let init = peer.post("initialize").await;
                peer.error(init, -32601, "unsupported").await;
                let list = peer.post("tools/list").await;
                peer.reply(list, json!({"tools":[echo()]})).await;
                if i == 1 {
                    peer.success().await;
                    drop(peer.events.take());
                }
            }
        },
    )
    .await;
    assert_eq!(peer.calls, [1]);
}
