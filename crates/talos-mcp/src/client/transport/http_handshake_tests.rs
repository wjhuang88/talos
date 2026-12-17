use super::*;
use serde_json::json;
use std::sync::Mutex as StdMutex;
use std::time::Duration;
use tokio::io::AsyncWriteExt;

#[derive(Default, Clone)]
struct Diagnostics(Arc<StdMutex<Vec<String>>>);

impl tracing::Subscriber for Diagnostics {
    fn enabled(&self, metadata: &tracing::Metadata<'_>) -> bool {
        metadata.target().starts_with("rmcp") && *metadata.level() <= tracing::Level::INFO
    }
    fn new_span(&self, _: &tracing::span::Attributes<'_>) -> tracing::span::Id {
        tracing::span::Id::from_u64(1)
    }
    fn record(&self, _: &tracing::span::Id, _: &tracing::span::Record<'_>) {}
    fn record_follows_from(&self, _: &tracing::span::Id, _: &tracing::span::Id) {}
    fn enter(&self, _: &tracing::span::Id) {}
    fn exit(&self, _: &tracing::span::Id) {}
    fn event(&self, event: &tracing::Event<'_>) {
        event.record(
            &mut |_: &tracing::field::Field, value: &dyn std::fmt::Debug| {
                self.0
                    .lock()
                    .expect("diagnostics")
                    .push(format!("{value:?}"));
            },
        );
    }
}

#[tokio::test]
async fn http_worker_logs_do_not_include_invalid_initialization_bodies() {
    let diagnostics = Diagnostics::default();
    let _guard = tracing::subscriber::set_default(diagnostics.clone());
    for status in ["200 OK", "403 Forbidden"] {
        let (listener, client) = fixture().await;
        let server = async {
            let (mut socket, _) = listener.accept().await.expect("connection");
            let _ = super::tests::read_http_request(&mut socket).await;
            respond(
                &mut socket,
                status,
                "",
                "application/json",
                r#"{"synthetic private body":"#,
            )
            .await;
        };
        let (result, ()) = tokio::time::timeout(Duration::from_secs(3), async {
            tokio::join!(client.initialize(), server)
        })
        .await
        .expect("bounded handshake");
        assert!(result.is_err());
        tokio::task::yield_now().await;
    }
    let logged = diagnostics.0.lock().expect("diagnostics").join("\n");
    assert!(logged.contains("worker quit"), "missing worker logs");
    assert!(
        !logged.contains("synthetic private body"),
        "leaked an HTTP body"
    );
}

async fn fixture() -> (tokio::net::TcpListener, McpTransport) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind");
    let uri = format!("http://{}/mcp", listener.local_addr().expect("address"));
    let client = reqwest::Client::builder()
        .no_proxy()
        .build()
        .expect("client");
    (
        listener,
        McpTransport::http_with_client("fixture".into(), uri, HeaderMap::new(), client),
    )
}

async fn respond(
    socket: &mut tokio::net::TcpStream,
    status: &str,
    session: &str,
    kind: &str,
    body: &str,
) {
    let wire = format!(
        "HTTP/1.1 {status}\r\n{session}Content-Type: {kind}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    socket.write_all(wire.as_bytes()).await.expect("reply");
}

#[tokio::test]
async fn http_recovery_checks_handshake_before_acknowledgement_or_replay() {
    for (version, sse, valid) in [
        ("2026-07-28", false, false),
        ("2099-01-01", true, false),
        ("2025-03-26", true, true),
    ] {
        let (listener, client) = fixture().await;
        let server = tokio::spawn(async move {
            let mut methods = Vec::new();
            while methods.len() < 6 {
                let wait = if methods.len() == 4 && !valid {
                    Duration::from_millis(250)
                } else {
                    Duration::from_secs(2)
                };
                let Ok(Ok((mut socket, _))) = tokio::time::timeout(wait, listener.accept()).await
                else {
                    break;
                };
                let raw = super::tests::read_http_request(&mut socket).await;
                if !raw.starts_with("POST ") {
                    respond(&mut socket, "405 Method Not Allowed", "", "text/plain", "").await;
                    continue;
                }
                let (_, body) = raw.split_once("\r\n\r\n").expect("body");
                let message: Value = serde_json::from_str(body).expect("message");
                let method = message["method"].as_str().expect("method");
                methods.push(method.to_owned());
                let (result, session) = match method {
                    "initialize" => {
                        let initial = methods.len() == 1;
                        let selected = if initial { "2025-03-26" } else { version };
                        let session = if initial {
                            "Mcp-Session-Id: first\r\n"
                        } else {
                            "Mcp-Session-Id: second\r\n"
                        };
                        (
                            json!({"protocolVersion":selected,"capabilities":{"tools":{}},"serverInfo":{"name":"test","version":"1"}}),
                            session,
                        )
                    }
                    "notifications/initialized" => {
                        respond(&mut socket, "202 Accepted", "", "application/json", "").await;
                        continue;
                    }
                    "tools/list" if methods.len() == 3 => {
                        respond(&mut socket, "404 Not Found", "", "application/json", "").await;
                        continue;
                    }
                    "tools/list" => (json!({"tools":[]}), ""),
                    _ => panic!("unexpected method {method}"),
                };
                let body = json!({"jsonrpc":"2.0","id":message["id"],"result":result}).to_string();
                if sse && method == "initialize" && methods.len() > 1 {
                    respond(
                        &mut socket,
                        "200 OK",
                        session,
                        "text/event-stream",
                        &format!("event: message\ndata: {body}\n\n"),
                    )
                    .await;
                } else {
                    respond(&mut socket, "200 OK", session, "application/json", &body).await;
                }
            }
            methods
        });
        client.initialize().await.expect("initial handshake");
        let outcome = client.request("tools/list", Some(json!({}))).await;
        let methods = tokio::time::timeout(Duration::from_secs(5), server)
            .await
            .expect("bounded recovery")
            .expect("server");
        let sequence = [
            "initialize",
            "notifications/initialized",
            "tools/list",
            "initialize",
            "notifications/initialized",
            "tools/list",
        ];
        assert_eq!(methods, &sequence[..if valid { 6 } else { 4 }], "{version}");
        assert_eq!(outcome.is_ok(), valid, "{version}");
        assert!(
            !matches!(outcome, Err(McpError::Timeout { .. })),
            "{version}"
        );
    }
}
