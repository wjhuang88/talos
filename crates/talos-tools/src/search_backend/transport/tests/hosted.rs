//! Actual local connection receipts for the hosted-only transport mode.

use super::*;
use crate::search_backend::hosted_mcp::{HostedError, PreparedHostedSearch, Profile};
use crate::search_backend::transport::hosted::{
    HostedMedia, HostedPhase, HostedPostError, HostedTransport,
};
use serde_json::{Value, json};
use talos_permission::PermissionSessionState;

fn hosted(
    manifest: ToolNetworkManifest,
    url: Url,
    resolver: Arc<dyn SearchDns>,
) -> Result<HostedTransport, HostedPostError> {
    let authority = Arc::new(Authority {
        manifest: manifest.clone(),
        revoked: Arc::new(AtomicBool::new(false)),
    });
    HostedTransport::new(manifest, url, authority, resolver, None)
}

fn json_response(body: &str) -> String {
    format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

#[tokio::test]
async fn hosted_fixed_headers_and_four_post_budget() {
    let server = Server::new(vec![json_response("{}"); 4]);
    let url = server.url("/mcp");
    let mut t = hosted(
        manifest(&[(&url, Method::POST)], loopback(), 0),
        url,
        dns(server.port),
    )
    .expect("hosted transport");
    for phase in [
        HostedPhase::Initialize,
        HostedPhase::Established,
        HostedPhase::Established,
        HostedPhase::Established,
    ] {
        let response = t.post(phase, b"{}".to_vec()).await.expect("local POST");
        assert_eq!(response.status, 200);
        assert_eq!(response.media, Some(HostedMedia::Json));
        assert_eq!(response.body, b"{}");
    }
    assert_eq!(
        t.post(HostedPhase::Established, b"{}".to_vec())
            .await
            .expect_err("fifth POST exceeds request limit"),
        HostedPostError::Transport(TransportError::RequestLimit)
    );
    assert_eq!(server.count(), 4);
    for i in 0..4 {
        let request = server.request(i).to_ascii_lowercase();
        assert!(request.starts_with("post /mcp http/1.1\r\n"));
        assert!(request.contains("accept: application/json, text/event-stream\r\n"));
        assert!(request.contains("content-type: application/json\r\n"));
        assert!(request.contains("accept-encoding: identity\r\n"));
        assert_eq!(
            request.contains("mcp-protocol-version: 2025-06-18\r\n"),
            i != 0
        );
        assert!(!request.contains("authorization:"));
        assert!(!request.contains("cookie:"));
        assert!(request.ends_with("\r\n\r\n{}"));
    }
}

#[tokio::test]
async fn hosted_nonzero_redirect_policy_is_rejected_before_dns() {
    let server = Server::new(vec![]);
    let url = server.url("/mcp");
    let resolver = dns(server.port);
    assert!(matches!(
        hosted(
            manifest(&[(&url, Method::POST)], loopback(), 1),
            url,
            resolver.clone(),
        ),
        Err(HostedPostError::Transport(TransportError::InvalidRequest))
    ));
    assert_eq!(resolver.calls.load(Ordering::Relaxed), 0);
    assert_eq!(server.count(), 0);
}

#[tokio::test]
async fn hosted_3xx_is_terminal_even_with_permissive_injected_manifest() {
    let server = Server::new(vec![
        "HTTP/1.1 307 Redirect\r\nLocation: /sink\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".into(),
        json_response("{}"),
    ]);
    let url = server.url("/mcp");
    let sink = server.url("/sink");
    let t = transport(
        manifest(
            &[(&url, Method::POST), (&sink, Method::POST)],
            loopback(),
            1,
        ),
        dns(server.port),
        Duration::from_secs(3),
        2,
        1024,
    );
    // Deliberately bypass hosted construction to test the inner defense-in-depth.
    let result = t
        .execute_inner(
            url,
            Method::POST,
            Some(b"{}".to_vec()),
            BodyFormat::Json,
            None,
            ExecutionOptions {
                authorization: None,
                status_only: false,
                hosted: Some(HostedPhase::Initialize),
            },
        )
        .await;
    assert_eq!(
        result.expect_err("redirect must be rejected"),
        TransportError::Redirect
    );
    assert_eq!(server.count(), 1);
    assert!(server.request(0).starts_with("POST /mcp "));
}

#[tokio::test]
async fn hosted_oversize_outbound_and_advertised_body_are_bounded() {
    let server = Server::new(vec![
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 65537\r\nConnection: close\r\n\r\nx".into(),
    ]);
    let url = server.url("/mcp");
    let resolver = dns(server.port);
    let mut t = hosted(
        manifest(&[(&url, Method::POST)], loopback(), 0),
        url,
        resolver.clone(),
    )
    .expect("create fixture transport");
    assert_eq!(
        t.post(HostedPhase::Initialize, vec![0; 16385])
            .await
            .expect_err("oversize request must fail"),
        HostedPostError::OutboundLimit
    );
    assert_eq!(resolver.calls.load(Ordering::Relaxed), 0);
    assert_eq!(
        t.post(HostedPhase::Initialize, b"{}".to_vec())
            .await
            .expect_err("oversize response must fail"),
        HostedPostError::Transport(TransportError::ResponseLimit)
    );
    assert_eq!(t.received_bytes(), 0);
    assert_eq!(server.count(), 1);
}

#[tokio::test]
async fn hosted_actual_stream_bound_and_error_body_drop() {
    let body = "x".repeat(65537);
    let chunked = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n{:x}\r\n{body}\r\n0\r\n\r\n",
        body.len()
    );
    let server = Server::new(vec![
        "HTTP/1.1 429 Rate limited\r\nContent-Length: 999999\r\nConnection: close\r\n\r\nprivate"
            .into(),
        chunked,
    ]);
    let url = server.url("/mcp");
    let mut t = hosted(
        manifest(&[(&url, Method::POST)], loopback(), 0),
        url,
        dns(server.port),
    )
    .expect("create fixture transport");
    let response = t
        .post(HostedPhase::Initialize, b"{}".to_vec())
        .await
        .expect("receive rate-limit status");
    assert_eq!(response.status, 429);
    assert!(response.body.is_empty());
    assert_eq!(t.received_bytes(), 0);
    assert_eq!(
        t.post(HostedPhase::Initialize, b"{}".to_vec())
            .await
            .expect_err("reject oversized body"),
        HostedPostError::Transport(TransportError::ResponseLimit)
    );
    assert!(t.received_bytes() <= 65536);
    assert_eq!(server.count(), 2);
}

#[tokio::test]
async fn hosted_metadata_rejects_session_and_compression_without_body_use() {
    for (headers, error) in [
        (
            "Mcp-Session-Id: private\r\nContent-Type: application/json\r\n",
            HostedPostError::Protocol,
        ),
        (
            "Content-Type: text/event-stream; charset=latin1\r\n",
            HostedPostError::Protocol,
        ),
        (
            "Content-Type: application/json\r\nContent-Encoding: gzip\r\n",
            HostedPostError::Transport(TransportError::ResponseEncoding),
        ),
    ] {
        let server = Server::new(vec![format!(
            "HTTP/1.1 200 OK\r\n{headers}Content-Length: 3\r\nConnection: close\r\n\r\nabc"
        )]);
        let url = server.url("/mcp");
        let mut t = hosted(
            manifest(&[(&url, Method::POST)], loopback(), 0),
            url,
            dns(server.port),
        )
        .expect("create fixture transport");
        assert_eq!(
            t.post(HostedPhase::Initialize, b"{}".to_vec())
                .await
                .expect_err("reject invalid response"),
            error
        );
        assert_eq!(t.received_bytes(), 0);
        assert_eq!(server.count(), 1);
    }
}

#[tokio::test]
async fn hosted_exact_receive_budget_and_notification_metadata() {
    let body = "x".repeat(65536);
    let server = Server::new(vec![
        json_response(&body),
        json_response(&body),
        json_response(&body),
        json_response(&body),
    ]);
    let url = server.url("/mcp");
    let mut t = hosted(
        manifest(&[(&url, Method::POST)], loopback(), 0),
        url,
        dns(server.port),
    )
    .expect("create fixture transport");
    for _ in 0..4 {
        let response = t
            .post(HostedPhase::Established, vec![b'x'; 16384])
            .await
            .expect("send bounded payload");
        assert_eq!(response.body.len(), 65536);
    }
    assert_eq!(t.received_bytes(), 262144);
    assert_eq!(server.count(), 4);

    let server = Server::new(vec![
        "HTTP/1.1 202 Accepted\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".into(),
    ]);
    let url = server.url("/mcp");
    let mut t = hosted(
        manifest(&[(&url, Method::POST)], loopback(), 0),
        url,
        dns(server.port),
    )
    .expect("create fixture transport");
    let response = t
        .post(HostedPhase::Established, b"{}".to_vec())
        .await
        .expect("receive fixture response");
    assert_eq!(response.status, 202);
    assert_eq!(response.media, None);
    assert!(response.body.is_empty());
    assert_eq!(server.count(), 1);
}

// The actual private lifecycle uses the same local TCP fixture as the transport.

fn envelope(id: u64, result: Value) -> Value {
    json!({"jsonrpc":"2.0","id":id,"result":result})
}

fn rpc(id: u64, result: Value) -> String {
    json_response(&envelope(id, result).to_string())
}

fn init_result() -> Value {
    json!({
        "protocolVersion": "2025-06-18",
        "capabilities": {"tools": {}},
        "serverInfo": {"name": "fixture", "version": "1"}
    })
}

fn init_response() -> String {
    rpc(1, init_result())
}

fn initialized_response() -> String {
    "HTTP/1.1 202 Accepted\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".into()
}

fn descriptor(name: &str) -> Value {
    json!({
        "name": name,
        "inputSchema": {
            "type": "object",
            "properties": {"query": {"type": "string"}},
            "required": ["query"],
            "additionalProperties": false
        }
    })
}

fn tool_response(name: &str) -> String {
    rpc(2, json!({"tools": [descriptor(name)]}))
}

fn result_value() -> Value {
    json!({"structuredContent":{"results":[{
        "url":"https://result.invalid/page","title":"fixture","snippet":"text"
    }]}})
}

fn prepare_search(
    server: &Server,
    profile: Profile,
    query: String,
) -> Result<PreparedHostedSearch, HostedError> {
    let url = server.url("/mcp");
    PreparedHostedSearch::prepare(
        manifest(&[(&url, Method::POST)], loopback(), 0),
        url,
        None,
        profile,
        query,
        5,
    )
}

async fn execute_search(
    server: &Server,
    profile: Profile,
) -> Result<Vec<crate::search_backend::hosted_mcp::SearchRow>, HostedError> {
    let prepared = prepare_search(server, profile, "fixture query".into())?;
    let (_session, authority) = admit_once(prepared.manifest(), "fixture query");
    prepared.execute(authority, dns(server.port)).await
}

#[tokio::test]
async fn hosted_search_both_profiles_exact_four_posts_and_projection() {
    for (profile, name) in [
        (Profile::Exa, "web_search_exa"),
        (Profile::Parallel, "web_search"),
    ] {
        let result = json!({"jsonrpc":"2.0","id":3,"result":result_value()});
        let event = format!("event: message\r\ndata: {result}\r\n\r\n");
        let server = Server::new(vec![
            init_response(),
            initialized_response(),
            tool_response(name),
            format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{event}",
                event.len()
            ),
        ]);
        let rows = execute_search(&server, profile)
            .await
            .expect("execute fixture search");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].url, "https://result.invalid/page");
        assert_eq!(rows[0].title, "fixture");
        assert_eq!(rows[0].snippet.as_deref(), Some("text"));
        assert_eq!(server.count(), 4);
        for (index, method) in [
            "initialize",
            "notifications/initialized",
            "tools/list",
            "tools/call",
        ]
        .iter()
        .enumerate()
        {
            let raw = server.request(index);
            let (_, body) = raw
                .split_once("\r\n\r\n")
                .expect("split HTTP headers from body");
            let envelope: Value = serde_json::from_str(body).expect("decode request envelope");
            assert_eq!(envelope["method"], *method);
            match index {
                0 => assert_eq!(envelope["id"], 1),
                1 => assert!(envelope.get("id").is_none()),
                2 => assert_eq!(envelope["id"], 2),
                3 => {
                    assert_eq!(envelope["id"], 3);
                    assert_eq!(envelope["params"]["name"], name);
                    assert_eq!(
                        envelope["params"]["arguments"],
                        json!({"query":"fixture query"})
                    );
                }
                _ => unreachable!(),
            }
        }
    }
}

#[tokio::test]
async fn hosted_search_wrong_version_schema_and_error_stop_before_next_send() {
    let server = Server::new(vec![rpc(1, json!({"protocolVersion":"2024-11-05"}))]);
    assert!(matches!(
        execute_search(&server, Profile::Exa).await,
        Err(HostedError::Version)
    ));
    assert_eq!(server.count(), 1);

    let server = Server::new(vec![
        init_response(),
        initialized_response(),
        tool_response("web_research"),
    ]);
    assert!(matches!(
        execute_search(&server, Profile::Exa).await,
        Err(HostedError::Schema)
    ));
    assert_eq!(server.count(), 3);

    let server = Server::new(vec![
        init_response(),
        initialized_response(),
        tool_response("web_search_exa"),
        rpc(
            3,
            json!({"isError":true,"content":[{"text":"private fixture"}]}),
        ),
    ]);
    assert!(matches!(
        execute_search(&server, Profile::Exa).await,
        Err(HostedError::Tool)
    ));
    assert_eq!(server.count(), 4);
}

// The descriptor and terminal envelope are synthetic, not supplier wire evidence.
#[tokio::test]
async fn hosted_search_documentary_calls_use_existing_bounded_loopback() {
    for (profile, name, arguments, properties, required) in [
        (
            Profile::Parallel,
            "web_search",
            json!({"objective": "fixture query", "search_queries": ["fixture query"]}),
            json!({
                "objective": {"type": "string"},
                "search_queries": {"type": "array", "items": {"type": "string"}}
            }),
            json!(["objective", "search_queries"]),
        ),
        (
            Profile::Exa,
            "web_search_exa",
            json!({"query": "fixture query", "numResults": 5}),
            json!({"query": {"type": "string"}, "numResults": {"type": "number"}}),
            json!(["query"]),
        ),
    ] {
        let mut tool = descriptor(name);
        tool["inputSchema"]["properties"] = properties;
        tool["inputSchema"]["required"] = required;
        let schema = tool["inputSchema"].clone();
        let server = Server::new(vec![
            init_response(),
            initialized_response(),
            rpc(2, json!({"tools":[tool]})),
            rpc(3, result_value()),
        ]);
        let prepared = prepare_search(&server, profile, "fixture query".into())
            .expect("prepare fixture")
            .with_documentary_fixture(
                arguments.as_object().expect("fixture arguments").clone(),
                schema,
            )
            .expect("prepare documentary fixture");
        let (_session, authority) = admit_once(prepared.manifest(), "fixture query");
        let rows = prepared
            .execute(authority, dns(server.port))
            .await
            .expect("execute documentary fixture");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].url, "https://result.invalid/page");
        assert_eq!(rows[0].title, "fixture");
        assert_eq!(rows[0].snippet.as_deref(), Some("text"));
        assert_eq!(server.count(), 4);
        let raw = server.request(3);
        let (_, body) = raw.split_once("\r\n\r\n").expect("split fixture HTTP");
        let call: Value = serde_json::from_str(body).expect("decode fixture call");
        assert_eq!(
            call,
            json!({"jsonrpc":"2.0","id":3,"method":"tools/call",
                "params":{"name":name,"arguments":arguments}})
        );
    }
}

#[tokio::test]
async fn hosted_documentary_parallel_rejects_crossed_and_unpinned_descriptors() {
    let schema = json!({
        "type": "object",
        "properties": {
            "objective": {"type": "string"},
            "search_queries": {"type": "array", "items": {"type": "string"}}
        },
        "required": ["objective", "search_queries"],
        "additionalProperties": false
    });
    let tool = json!({"name":"web_search","inputSchema":schema});
    let mut crossed = tool.clone();
    crossed["name"] = json!("web_search_exa");
    let mut drifted = tool.clone();
    drifted["inputSchema"]["additionalProperties"] = json!(true);
    let mut output = tool.clone();
    output["outputSchema"] = json!({"type":"object"});
    for list in [
        json!({"tools":[crossed]}),
        json!({"tools":[descriptor("web_search")]}),
        json!({"tools":[drifted]}),
        json!({"tools":[output]}),
        json!({"tools":[tool, descriptor("fetch")]}),
        json!({"tools":[tool],"nextCursor":"fixture"}),
    ] {
        let server = Server::new(vec![
            init_response(),
            initialized_response(),
            rpc(2, list),
            rpc(3, result_value()),
        ]);
        let arguments = json!({"objective":"fixture query","search_queries":["fixture query"]});
        let prepared = prepare_search(&server, Profile::Parallel, "fixture query".into())
            .expect("prepare fixture")
            .with_documentary_fixture(
                arguments.as_object().expect("fixture arguments").clone(),
                schema.clone(),
            )
            .expect("prepare documentary fixture");
        let (_session, authority) = admit_once(prepared.manifest(), "fixture query");
        assert!(matches!(
            prepared.execute(authority, dns(server.port)).await,
            Err(HostedError::Schema)
        ));
        assert_eq!(server.count(), 3);
        for index in 0..3 {
            assert!(!server.request(index).contains("fixture query"));
        }
    }
}

// Published argument shapes are documentary fixtures, not deployed descriptors.
#[tokio::test]
async fn hosted_search_documentary_supplier_drift_stops_before_query() {
    for (profile, name, properties, required) in [
        (
            Profile::Parallel,
            "web_search",
            json!({
                "objective": {"type": "string"},
                "search_queries": {"type": "array", "items": {"type": "string"}}
            }),
            json!(["objective", "search_queries"]),
        ),
        (
            Profile::Exa,
            "web_search_exa",
            json!({"query": {"type": "string"}, "numResults": {"type": "number"}}),
            json!(["query"]),
        ),
    ] {
        let mut tool = descriptor(name);
        tool["inputSchema"]["properties"] = properties;
        tool["inputSchema"]["required"] = required;
        let server = Server::new(vec![
            init_response(),
            initialized_response(),
            rpc(2, json!({"tools":[tool]})),
            rpc(3, result_value()),
        ]);
        assert!(matches!(
            execute_search(&server, profile).await,
            Err(HostedError::Schema)
        ));
        assert_eq!(server.count(), 3);
        for index in 0..3 {
            assert!(!server.request(index).contains("fixture query"));
        }
    }
}

#[tokio::test]
async fn hosted_search_rejects_unpinned_output_schema_before_call() {
    for (profile, name) in [
        (Profile::Exa, "web_search_exa"),
        (Profile::Parallel, "web_search"),
    ] {
        for schema in [Value::Null, json!("invalid"), json!({"type":"object"})] {
            let mut tool = descriptor(name);
            tool["outputSchema"] = schema;
            let server = Server::new(vec![
                init_response(),
                initialized_response(),
                rpc(2, json!({"tools":[tool]})),
                rpc(3, result_value()),
            ]);
            assert!(matches!(
                execute_search(&server, profile).await,
                Err(HostedError::Schema)
            ));
            assert_eq!(server.count(), 3);
        }
    }
}

#[tokio::test]
async fn hosted_search_invalid_list_or_rpc_stops_before_call_with_redacted_error() {
    let tool = descriptor("web_search_exa");
    let mut drifted = tool.clone();
    drifted["inputSchema"]["additionalProperties"] = json!(true);
    let marker = "fixture-private-token";
    let rpc_error = json!({"jsonrpc":"2.0", "id":2,
        "error":{"code":-32000, "message":marker, "data":"fixture query"}});
    for (response, expected) in [
        (rpc(2, json!({"tools":[]})), HostedError::Schema),
        (rpc(2, json!({"tools":[tool, tool]})), HostedError::Schema),
        (rpc(2, json!({"tools":[drifted]})), HostedError::Schema),
        (
            rpc(2, json!({"tools":[tool, descriptor("fetch")]})),
            HostedError::Schema,
        ),
        (
            rpc(2, json!({"tools":[tool], "nextCursor":marker})),
            HostedError::Schema,
        ),
        (rpc(1, json!({"tools":[tool]})), HostedError::Id),
        (
            json_response(r#"{"jsonrpc":"2.0","id":2,"id":2,"result":{}}"#),
            HostedError::Protocol,
        ),
        (json_response(&rpc_error.to_string()), HostedError::Rpc),
    ] {
        let server = Server::new(vec![init_response(), initialized_response(), response]);
        let error = execute_search(&server, Profile::Exa)
            .await
            .err()
            .expect("terminal list failure");
        assert_eq!(error, expected);
        for diagnostic in [error.to_string(), format!("{error:?}")] {
            assert!(!diagnostic.contains(marker));
            assert!(!diagnostic.contains("fixture query"));
        }
        assert_eq!(server.count(), 3);
    }
}

// Single-byte HTTP chunks split JSON tokens and both bytes of the SSE CRLF delimiters.
fn chunked_ascii(media: &str, body: &str) -> String {
    assert!(body.is_ascii());
    let mut response = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: {media}\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n"
    );
    for byte in body.bytes() {
        response.push_str("1\r\n");
        response.push(char::from(byte));
        response.push_str("\r\n");
    }
    response.push_str("0\r\n\r\n");
    response
}

#[tokio::test]
async fn hosted_search_fragmented_json_and_sse_require_complete_correlated_event() {
    let init = chunked_ascii("application/json", &envelope(1, init_result()).to_string());
    let result = envelope(3, result_value());
    let event = format!("event: message\r\ndata: {result}\r\n\r\n");
    for (body, valid) in [(&event[..], true), (event.trim_end(), false)] {
        let server = Server::new(vec![
            init.clone(),
            initialized_response(),
            tool_response("web_search"),
            chunked_ascii("text/event-stream", body),
        ]);
        let response = execute_search(&server, Profile::Parallel).await;
        if valid {
            let rows = response.expect("complete fragmented response");
            assert_eq!(rows.len(), 1);
            assert_eq!(rows[0].url, "https://result.invalid/page");
        } else {
            assert!(matches!(response, Err(HostedError::Protocol)));
        }
        assert_eq!(server.count(), 4);
    }
}

#[tokio::test]
async fn hosted_search_truncated_or_oversized_close_delimited_init_stops_at_first_post() {
    let init = envelope(1, init_result()).to_string();
    let oversize = "x".repeat(65537);
    for (length, body, expected) in [
        (Some(init.len() - 1), &init, HostedError::Protocol),
        (
            Some(init.len() + 1),
            &init,
            HostedPostError::Transport(TransportError::Request).into(),
        ),
        (
            None,
            &oversize,
            HostedPostError::Transport(TransportError::ResponseLimit).into(),
        ),
    ] {
        let header = length
            .map(|n| format!("Content-Length: {n}\r\n"))
            .unwrap_or_default();
        let server = Server::new(vec![format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n{header}Connection: close\r\n\r\n{body}"
        )]);
        let error = execute_search(&server, Profile::Exa)
            .await
            .err()
            .expect("rejected initialize");
        assert_eq!(error, expected);
        assert_eq!(server.count(), 1);
    }
}

fn json_tokens(value: &Value) -> usize {
    1 + match value {
        Value::Array(items) => items.iter().map(json_tokens).sum(),
        Value::Object(map) => map.len() + map.values().map(json_tokens).sum::<usize>(),
        _ => 0,
    }
}

#[tokio::test]
async fn hosted_search_shares_exact_production_token_allowance_across_replies() {
    let mut init = init_result();
    init["_meta"] = json!({"fixture/padding": []});
    let list = envelope(2, json!({"tools":[descriptor("web_search")]}));
    let call = envelope(3, result_value());
    let fixed = json_tokens(&envelope(1, init.clone())) + json_tokens(&list) + json_tokens(&call);
    for total in [8192, 8193] {
        init["_meta"]["fixture/padding"] = Value::Array(vec![Value::Null; total - fixed]);
        let server = Server::new(vec![
            rpc(1, init.clone()),
            initialized_response(),
            json_response(&list.to_string()),
            json_response(&call.to_string()),
        ]);
        let result = execute_search(&server, Profile::Parallel).await;
        if total == 8192 {
            assert_eq!(result.expect("exact production allowance").len(), 1);
        } else {
            assert!(matches!(result, Err(HostedError::Tokens)));
        }
        assert_eq!(server.count(), 4);
    }
}

#[tokio::test]
async fn hosted_search_http_statuses_are_terminal() {
    for (status, expected) in [
        (401, HostedError::Auth),
        (403, HostedError::Auth),
        (429, HostedError::Rate),
        (503, HostedError::Http(503)),
    ] {
        let server = Server::new(vec![format!(
            "HTTP/1.1 {status} Error\r\nContent-Length: 7\r\nConnection: close\r\n\r\nprivate"
        )]);
        let result = execute_search(&server, Profile::Parallel).await;
        assert!(matches!(result, Err(error) if error == expected));
        assert_eq!(server.count(), 1);
    }
}

#[tokio::test]
async fn hosted_search_query_and_encoded_limit_fail_before_authorization_or_dns() {
    let server = Server::new(vec![]);
    for query in [String::new(), " ".into(), "a".repeat(4097)] {
        assert!(matches!(
            prepare_search(&server, Profile::Exa, query),
            Err(HostedError::Query)
        ));
    }
    assert!(matches!(
        prepare_search(&server, Profile::Exa, "\0".repeat(4096)),
        Err(HostedError::Outbound)
    ));
    assert_eq!(server.count(), 0);
}

#[tokio::test]
async fn hosted_search_rejects_mixed_result_modes_without_follow_up() {
    for (field, value) in [
        ("resultType", json!("input-required")),
        ("requestState", json!("fixture")),
        ("futureMode", json!(true)),
    ] {
        let mut result = result_value();
        result[field] = value;
        let server = Server::new(vec![
            init_response(),
            initialized_response(),
            tool_response("web_search_exa"),
            rpc(3, result),
        ]);
        assert!(matches!(
            execute_search(&server, Profile::Exa).await,
            Err(HostedError::Result)
        ));
        assert_eq!(server.count(), 4);
    }
}

// Documentary text results are not a qualified typed terminal contract.
#[tokio::test]
async fn hosted_search_documentary_text_results_remain_terminal_refusals() {
    let parallel = json!({
        "search_id": "fixture",
        "results": [{
            "url": "https://result.invalid/page",
            "title": "fixture",
            "publish_date": null,
            "excerpts": ["text"]
        }]
    });
    for (profile, name, arguments, properties, required, result) in [
        (
            Profile::Parallel,
            "web_search",
            json!({"objective": "fixture query", "search_queries": ["fixture query"]}),
            json!({
                "objective": {"type": "string"},
                "search_queries": {"type": "array", "items": {"type": "string"}}
            }),
            json!(["objective", "search_queries"]),
            json!({"content":[{"type":"text","text":parallel.to_string()}]}),
        ),
        (
            Profile::Exa,
            "web_search_exa",
            json!({"query": "fixture query", "numResults": 5}),
            json!({"query": {"type": "string"}, "numResults": {"type": "number"}}),
            json!(["query"]),
            json!({"content":[{
                "type":"text",
                "text":"Title: fixture\nURL: https://result.invalid/page\nHighlights:\ntext",
                "_meta":{"searchTime":1}
            }]}),
        ),
    ] {
        let mut tool = descriptor(name);
        tool["inputSchema"]["properties"] = properties;
        tool["inputSchema"]["required"] = required;
        let schema = tool["inputSchema"].clone();
        let server = Server::new(vec![
            init_response(),
            initialized_response(),
            rpc(2, json!({"tools":[tool]})),
            rpc(3, result),
        ]);
        let prepared = prepare_search(&server, profile, "fixture query".into())
            .expect("prepare fixture")
            .with_documentary_fixture(
                arguments.as_object().expect("fixture arguments").clone(),
                schema,
            )
            .expect("prepare documentary fixture");
        let (_session, authority) = admit_once(prepared.manifest(), "fixture query");
        assert!(matches!(
            prepared.execute(authority, dns(server.port)).await,
            Err(HostedError::Result)
        ));
        assert_eq!(server.count(), 4);
        let raw = server.request(3);
        let (_, body) = raw.split_once("\r\n\r\n").expect("split fixture HTTP");
        let call: Value = serde_json::from_str(body).expect("decode fixture call");
        assert_eq!(
            call,
            json!({"jsonrpc":"2.0","id":3,"method":"tools/call",
                "params":{"name":name,"arguments":arguments}})
        );
    }
}

struct SecondLookupDns {
    first: SocketAddr,
    next: Vec<SocketAddr>,
    calls: AtomicUsize,
    revoke: Option<Arc<AtomicBool>>,
}

#[async_trait]
impl SearchDns for SecondLookupDns {
    async fn resolve(&self, _: &str, _: u16) -> Result<Vec<SocketAddr>, TransportError> {
        if self.calls.fetch_add(1, Ordering::Relaxed) == 0 {
            return Ok(vec![self.first]);
        }
        if let Some(revoked) = &self.revoke {
            revoked.store(true, Ordering::Relaxed);
        }
        Ok(self.next.clone())
    }
}

#[tokio::test]
async fn hosted_search_mixed_dns_answers_stop_before_any_connection() {
    let server = Server::new(vec![]);
    let prepared =
        prepare_search(&server, Profile::Exa, "fixture".into()).expect("prepare Exa query");
    let authority = Arc::new(Authority {
        manifest: prepared.manifest().clone(),
        revoked: Arc::new(AtomicBool::new(false)),
    });
    let resolver = Arc::new(Dns {
        addresses: vec![
            SocketAddr::from(([127, 0, 0, 1], server.port)),
            SocketAddr::from(([127, 0, 0, 2], server.port)),
        ],
        calls: AtomicUsize::new(0),
        revoke: None,
        delay: Duration::ZERO,
    });
    let result = prepared.execute(authority, resolver.clone()).await;
    assert!(matches!(
        result,
        Err(HostedError::Post(HostedPostError::Transport(
            TransportError::Address
        )))
    ));
    assert_eq!(resolver.calls.load(Ordering::Relaxed), 1);
    assert_eq!(server.count(), 0);
}

#[tokio::test]
async fn hosted_search_dns_drift_or_revocation_on_second_lookup_stops_next_post() {
    for revoke in [false, true] {
        let server = Server::new(vec![init_response(), initialized_response()]);
        let prepared =
            prepare_search(&server, Profile::Exa, "fixture".into()).expect("prepare Exa query");
        let revoked = Arc::new(AtomicBool::new(false));
        let authority = Arc::new(Authority {
            manifest: prepared.manifest().clone(),
            revoked: revoked.clone(),
        });
        let first = SocketAddr::from(([127, 0, 0, 1], server.port));
        let next = if revoke {
            vec![first]
        } else {
            vec![first, SocketAddr::from(([127, 0, 0, 2], server.port))]
        };
        let resolver = Arc::new(SecondLookupDns {
            first,
            next,
            calls: AtomicUsize::new(0),
            revoke: revoke.then_some(revoked),
        });
        let expected = if revoke {
            TransportError::Unauthorized
        } else {
            TransportError::Address
        };
        let result = prepared.execute(authority, resolver.clone()).await;
        assert!(matches!(
            result,
            Err(HostedError::Post(HostedPostError::Transport(error))) if error == expected
        ));
        assert_eq!(resolver.calls.load(Ordering::Relaxed), 2);
        assert_eq!(server.count(), 1);
        assert!(server.request(0).contains("\"method\":\"initialize\""));
    }
}

#[tokio::test]
async fn hosted_revocation_between_posts_stops_before_dns() {
    let server = Server::new(vec![init_response(), initialized_response()]);
    let url = server.url("/mcp");
    let manifest = manifest(&[(&url, Method::POST)], loopback(), 0);
    let revoked = Arc::new(AtomicBool::new(false));
    let authority = Arc::new(Authority {
        manifest: manifest.clone(),
        revoked: revoked.clone(),
    });
    let resolver = dns(server.port);
    let mut transport = HostedTransport::new(manifest, url, authority, resolver.clone(), None)
        .expect("create fixture transport");
    transport
        .post(HostedPhase::Initialize, b"{}".to_vec())
        .await
        .expect("send initialize request");
    revoked.store(true, Ordering::Relaxed);
    assert_eq!(
        transport
            .post(HostedPhase::Established, b"{}".to_vec())
            .await
            .expect_err("reject follow-up POST"),
        HostedPostError::Transport(TransportError::Unauthorized)
    );
    assert_eq!(resolver.calls.load(Ordering::Relaxed), 1);
    assert_eq!(server.count(), 1);
}

#[tokio::test]
async fn hosted_search_abort_drops_connection_without_follow_up() {
    let server = Server::new(vec![]);
    let prepared = prepare_search(&server, Profile::Parallel, "fixture".into())
        .expect("prepare Parallel query");
    let authority = Arc::new(Authority {
        manifest: prepared.manifest().clone(),
        revoked: Arc::new(AtomicBool::new(false)),
    });
    let resolver = dns(server.port);
    let task = tokio::spawn(prepared.execute(authority, resolver.clone()));
    timeout_at(Instant::now() + Duration::from_secs(2), async {
        while server.requests.lock().expect("requests").is_empty() {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("request receipt");
    task.abort();
    assert!(matches!(task.await, Err(error) if error.is_cancelled()));
    timeout_at(Instant::now() + Duration::from_secs(2), async {
        while server.closed.load(Ordering::Relaxed) == 0 {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("peer EOF receipt");
    assert_eq!(resolver.calls.load(Ordering::Relaxed), 1);
    assert_eq!(server.count(), 1);
}

pub(super) fn admit_once(
    manifest: &ToolNetworkManifest,
    query: &str,
) -> (Arc<PermissionSessionState>, Arc<dyn ToolNetworkAuthority>) {
    use talos_core::tool::{ToolNature, ToolPermissionFacet, ToolResourceKind};
    use talos_permission::{
        GrantScope, InteractionCapability, PermissionContext, PermissionEngine, PermissionMode,
        PermissionRequest,
    };
    let state = Arc::new(PermissionSessionState::new(PermissionEngine::new()));
    let scope = manifest.scope();
    let facets: Vec<_> = scope
        .endpoints()
        .iter()
        .chain(scope.proxy())
        .map(|ep| {
            ToolPermissionFacet::with_resource(
                ToolNature::Network,
                ep.host(),
                ToolResourceKind::Domain,
            )
        })
        .collect();
    let input = json!({"query":query});
    let context = PermissionContext::new(
        PermissionMode::Interactive,
        InteractionCapability::Available,
    );
    let request =
        PermissionRequest::native("web_search", &facets, &input).with_network_manifest(manifest);
    let proposal = state
        .propose(&request, &context, GrantScope::Once)
        .expect("proposal");
    let pending = state
        .approve_once(proposal, &request, &context)
        .expect("approve");
    let authority = state
        .admit_network(pending, &request, &context)
        .expect("admit");
    (state, authority)
}

#[tokio::test]
async fn hosted_actual_permission_clear_revokes_next_post_before_dns() {
    let server = Server::new(vec![init_response(), initialized_response()]);
    let url = server.url("/mcp");
    let manifest = manifest(&[(&url, Method::POST)], loopback(), 0);
    let (state, authority) = admit_once(&manifest, "fixture");
    let resolver = dns(server.port);
    let mut transport = HostedTransport::new(manifest, url, authority, resolver.clone(), None)
        .expect("create fixture transport");
    let response = transport
        .post(HostedPhase::Initialize, b"{}".to_vec())
        .await
        .expect("send initialize request");
    assert_eq!(response.status, 200);
    state.clear().expect("clear");
    assert_eq!(
        transport
            .post(HostedPhase::Established, b"{}".to_vec())
            .await
            .expect_err("reject revoked POST"),
        HostedPostError::Transport(TransportError::Unauthorized)
    );
    assert_eq!(resolver.calls.load(Ordering::Relaxed), 1);
    assert_eq!(server.count(), 1);
}

struct DeadlineDns {
    calls: AtomicUsize,
    returned: AtomicBool,
}

#[async_trait]
impl SearchDns for DeadlineDns {
    async fn resolve(&self, _: &str, port: u16) -> Result<Vec<SocketAddr>, TransportError> {
        self.calls.fetch_add(1, Ordering::Relaxed);
        tokio::time::advance(Duration::from_secs(30)).await;
        self.returned.store(true, Ordering::Relaxed);
        Ok(vec![SocketAddr::from(([127, 0, 0, 1], port))])
    }
}

#[tokio::test(start_paused = true)]
async fn hosted_search_dns_ready_at_deadline_cannot_start_connection() {
    let server = Server::new(vec![]);
    let prepared =
        prepare_search(&server, Profile::Exa, "fixture".into()).expect("prepare Exa query");
    let authority = Arc::new(Authority {
        manifest: prepared.manifest().clone(),
        revoked: Arc::new(AtomicBool::new(false)),
    });
    let resolver = Arc::new(DeadlineDns {
        calls: AtomicUsize::new(0),
        returned: AtomicBool::new(false),
    });
    let result = prepared.execute(authority, resolver.clone()).await;
    assert!(matches!(
        result,
        Err(HostedError::Post(HostedPostError::Transport(
            TransportError::Deadline
        )))
    ));
    assert_eq!(resolver.calls.load(Ordering::Relaxed), 1);
    assert!(
        resolver.returned.load(Ordering::Relaxed),
        "DNS returned Ready before fence"
    );
    assert_eq!(server.count(), 0);
}
