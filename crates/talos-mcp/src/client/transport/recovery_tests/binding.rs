use super::*;

#[tokio::test]
async fn stale_or_ambiguous_bindings_do_not_receive_arguments_or_block_other_tools() {
    let mut description = echo();
    description["description"] = json!("changed");
    let mut schema = echo();
    schema["inputSchema"]["required"] = json!(["different"]);
    let mut write = echo();
    write["annotations"]["readOnlyHint"] = json!(false);
    let mut other = echo();
    other["name"] = json!("other");
    for changed in [
        vec![],
        vec![description],
        vec![schema],
        vec![write],
        vec![echo(), echo()],
    ] {
        let mut peer = Peer::bind().await;
        let hooks = Arc::new(Hooks::default());
        let url = peer.url.clone();
        run(
            async {
                let tools = tools(url, "streamable_http", hooks.clone()).await;
                let tool = &tools[0];
                assert!(
                    observed(tool.execute(input(0)), Unknown, Some(Expired))
                        .await
                        .is_error
                );
                let blocked = observed(tool.execute(input(1)), Unsent, Some(Expired)).await;
                assert!(blocked.is_error && blocked.content.contains("binding"));
                assert!(
                    observed(tool.execute(input(2)), Unsent, None)
                        .await
                        .is_error
                );
                assert_eq!(tool.name(), "mcp:fixture:echo");
                assert!(tool.is_read_only());
                assert_eq!(tool.parameters(), echo()["inputSchema"]);
                assert_eq!(
                    tool.provenance(),
                    talos_core::tool::ToolProvenance::McpRemote {
                        server: "fixture".into()
                    }
                );
                assert!(
                    !observed(tools[1].execute(input(3)), Replied, None)
                        .await
                        .is_error
                );
            },
            async {
                peer.advertise(json!([echo(), other])).await;
                peer.expire().await;
                let mut changed = changed;
                changed.push(other.clone());
                peer.advertise(json!(changed)).await;
                peer.success().await;
            },
        )
        .await;
        assert_eq!(peer.calls, [0, 3]);
        assert_eq!(peer.effects, [3]);
        assert_eq!(
            *hooks.proposed.lock().expect("proposals"),
            [input(0), input(1), input(2), input(3)]
        );
        assert_eq!(
            *hooks.results.lock().expect("results"),
            [
                (input(0), true),
                (input(1), true),
                (input(2), true),
                (input(3), false)
            ]
        );
    }
}

#[tokio::test]
async fn new_peer_identity_or_duplicate_on_a_second_page_fails_closed() {
    for duplicate in [false, true] {
        let mut peer = Peer::bind().await;
        let d = peer.expired_client().await;
        let result = run(
            observed(d.call_tool("echo", input(1)), Unsent, Some(Expired)),
            async {
                peer.handshake(if duplicate { "fixture" } else { "unrelated" })
                    .await;
                let list = peer.post("tools/list").await;
                if duplicate {
                    peer.reply(list, json!({"tools":[echo()],"nextCursor":"more"}))
                        .await;
                    let next = peer.post("tools/list").await;
                    assert_eq!(next.body["params"]["cursor"], "more");
                    peer.reply(next, json!({"tools":[echo()]})).await;
                } else {
                    peer.reply(list, json!({"tools":[echo()]})).await;
                }
            },
        )
        .await;
        assert!(
            result
                .expect_err("invalid binding")
                .to_string()
                .contains("binding")
        );
        assert_eq!(peer.calls, [0]);
    }
}

#[tokio::test]
async fn explicit_lists_preserve_the_first_page_and_do_not_replace_the_original_binding() {
    let mut peer = Peer::bind().await;
    let transport = peer.http();
    let mut changed = echo();
    changed["description"] = json!("changed");
    run(
        async {
            transport.initialize().await.expect("handshake");
            let first = transport
                .request("tools/list", Some(json!({})))
                .await
                .expect("initial");
            assert_eq!(first["nextCursor"], "more");
            assert_eq!(first["tools"], json!([echo()]));
            let second = transport
                .request("tools/list", None)
                .await
                .expect("refresh");
            assert_eq!(second["tools"][0]["description"], "changed");
            observed(
                transport.request(
                    "tools/call",
                    Some(json!({"name":"echo","arguments":input(1)})),
                ),
                Unsent,
                None,
            )
            .await
            .expect_err("binding");
        },
        async {
            peer.handshake("fixture").await;
            let first = peer.post("tools/list").await;
            peer.reply(first, json!({"tools":[echo()],"nextCursor":"more"}))
                .await;
            let next = peer.post("tools/list").await;
            assert_eq!(next.body["params"]["cursor"], "more");
            peer.reply(next, json!({"tools":[]})).await;
            let refresh = peer.post("tools/list").await;
            peer.reply(refresh, json!({"tools":[changed]})).await;
        },
    )
    .await;
    assert!(peer.calls.is_empty());
}

#[tokio::test]
async fn a_partial_refresh_cannot_leave_a_stale_tool_dispatchable() {
    let mut peer = Peer::bind().await;
    let t = peer.http();
    let d = run(discover(t.clone()), peer.advertise(json!([echo()]))).await;
    let mut changed = echo();
    changed["annotations"]["readOnlyHint"] = json!(false);
    run(
        async {
            d.list_tools().await.expect_err("incomplete refresh");
            observed(d.call_tool("echo", input(1)), Unsent, None)
                .await
                .expect_err("must recheck after page failure");
            // Custom listing parameters cannot leave an older snapshot live either.
            let page = t
                .request("tools/list", Some(json!({"cursor":"more"})))
                .await
                .expect("raw page");
            assert_eq!(page["tools"], json!([echo()]));
            observed(d.call_tool("echo", input(2)), Replied, None)
                .await
                .expect("verified again");
        },
        async {
            let first = peer.post("tools/list").await;
            peer.reply(first, json!({"tools":[changed],"nextCursor":"more"}))
                .await;
            let next = peer.post("tools/list").await;
            peer.error(next, -32603, "listing failed").await;
            let check = peer.post("tools/list").await;
            peer.reply(check, json!({"tools":[changed]})).await;
            let page = peer.post("tools/list").await;
            assert_eq!(page.body["params"]["cursor"], "more");
            peer.reply(page, json!({"tools":[echo()]})).await;
            let complete = peer.post("tools/list").await;
            assert!(complete.body["params"]["cursor"].is_null());
            peer.reply(complete, json!({"tools":[echo()]})).await;
            peer.success().await;
        },
    )
    .await;
    assert_eq!(peer.calls, [2]);
}

#[tokio::test]
async fn the_first_implicit_list_can_recover_once_before_dispatch() {
    for expires_again in [false, true] {
        let mut peer = Peer::bind().await;
        let d = McpDispatcher::new("fixture".into(), peer.http());
        let result = run(
            observed(
                d.call_tool("echo", input(1)),
                if expires_again { Unsent } else { Replied },
                Some(Expired),
            ),
            async {
                peer.handshake("fixture").await;
                peer.post("tools/list")
                    .await
                    .respond("404 Not Found", "", "")
                    .await;
                if expires_again {
                    peer.handshake("fixture").await;
                    peer.post("tools/list")
                        .await
                        .respond("404 Not Found", "", "")
                        .await;
                } else {
                    peer.advertise(json!([echo()])).await;
                    peer.success().await;
                }
            },
        )
        .await;
        assert_eq!(result.is_err(), expires_again);
        assert_eq!(peer.calls.len(), usize::from(!expires_again));
        assert_eq!(peer.session, 2);
    }
}

#[tokio::test]
async fn a_manual_adapter_cannot_send_with_different_metadata_or_provenance() {
    use crate::client::{McpRemoteTool, McpToolAdapter};
    use talos_core::tool::AgentTool;
    let mut peer = Peer::bind().await;
    let d = Arc::new(run(discover(peer.http()), peer.advertise(json!([echo()]))).await);
    let mut original = crate::client::facade::decode_tools_list(json!([echo()]), "fixture")
        .expect("descriptor")
        .remove(0);
    for server in ["different", "fixture"] {
        if server == "fixture" {
            original.read_only_hint = false;
        }
        let remote = McpRemoteTool {
            server: server.into(),
            original: original.clone(),
        };
        let adapter = McpToolAdapter::new(
            remote,
            d.clone(),
            Arc::new(talos_plugin::HookRegistry::new()),
        );
        let result = observed(adapter.execute(input(1)), Unsent, None).await;
        assert!(result.is_error && result.content.contains("binding"));
    }
    run(d.call_tool("echo", input(2)), peer.success())
        .await
        .expect("control");
    assert_eq!(peer.calls, [2]);
}

#[tokio::test]
async fn cancelled_refresh_invalidates_queued_calls_and_needs_a_complete_list() {
    let mut peer = Peer::bind().await;
    let d = run(discover(peer.http()), peer.advertise(json!([echo()]))).await;
    let mut queued = Box::pin(observed(d.call_tool("echo", input(1)), Unsent, None));
    assert!(futures_util::poll!(&mut queued).is_pending());
    let mut refresh = Box::pin(d.list_tools());
    assert!(futures_util::poll!(&mut refresh).is_pending());
    let held = tokio::select! {
        result = &mut refresh => panic!("premature result {result:?}"),
        post = peer.post("tools/list") => post,
    };
    drop(refresh);
    run(
        async {
            queued.await.expect_err("stale queue");
            observed(d.call_tool("echo", input(2)), Unsent, None)
                .await
                .expect_err("new list has no echo");
        },
        async {
            peer.reply(held, json!({"tools":[echo()]})).await;
            let list = peer.post("tools/list").await;
            peer.reply(list, json!({"tools":[]})).await;
        },
    )
    .await;
    assert!(peer.calls.is_empty());
}

#[tokio::test]
async fn a_replacement_must_match_the_peer_even_if_first_discovery_failed() {
    let mut peer = Peer::bind().await;
    let d = McpDispatcher::new("fixture".into(), peer.http());
    run(
        async {
            d.initialize().await.expect("initial peer");
            observed(d.call_tool("echo", input(1)), Unsent, Some(Expired))
                .await
                .expect_err("identity changed");
        },
        async {
            peer.handshake("first").await;
            peer.post("tools/list")
                .await
                .respond("404 Not Found", "", "")
                .await;
            peer.advertise(json!([echo()])).await;
        },
    )
    .await;
    assert!(peer.calls.is_empty());
}

#[tokio::test]
async fn a_truncated_list_preserves_the_transport_error_without_an_extra_handshake() {
    for implicit in [true, false] {
        let mut peer = Peer::bind().await;
        let t = peer.http();
        let d = McpDispatcher::new("fixture".into(), t);
        run(
            async {
                d.initialize().await.expect("initial handshake");
                let err = if implicit {
                    observed(d.call_tool("echo", input(0)), Unsent, Some(Closed))
                        .await
                        .expect_err("incomplete implicit listing")
                } else {
                    d.list_tools()
                        .await
                        .expect_err("incomplete explicit listing")
                };
                assert!(
                    err.to_string().contains("MCP HTTP transport failed"),
                    "{err}"
                );
                observed(d.call_tool("echo", input(1)), Replied, Some(Closed))
                    .await
                    .expect("a separate invocation can recover");
            },
            async {
                peer.handshake("fixture").await;
                let mut list = peer.post("tools/list").await;
                list.socket
                    .write_all(
                        concat!(
                            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n",
                            "Content-Length: 21\r\nConnection: close\r\n\r\n{}"
                        )
                        .as_bytes(),
                    )
                    .await
                    .expect("truncated");
                drop(list);
                // Keep accepting connections so an unwanted automatic retry
                // cannot be hidden by a fast connection refusal.
                peer.advertise(json!([echo()])).await;
                peer.success().await;
            },
        )
        .await;
        assert_eq!(peer.calls, [1]);
        assert_eq!((peer.session, peer.lists), (2, 2));
    }
}
