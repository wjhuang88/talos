//! Count actual POSTs and effects separately. Drive the local peer in the test
//! task so ordering checks and fixture errors cannot disappear in detached tasks.
use super::tests::read_http_request;
use super::*;
use crate::client::{McpCallOutcome, McpDelivery, McpDispatcher, McpSessionLoss, observe_mcp_call};
use McpDelivery::{Replied, Unknown, Unsent};
use McpSessionLoss::{Closed, Expired};
use serde_json::json;
use tokio::io::AsyncWriteExt;
use tokio::net::{TcpListener, TcpStream};
use tokio::time::{Duration, timeout as bounded};

struct Peer {
    listener: TcpListener,
    url: String,
    events: Option<TcpStream>,
    session: usize,
    calls: Vec<usize>,
    effects: Vec<usize>,
    lists: usize,
    check_header: bool,
    capture_get: bool,
    get: Option<Post>,
}

struct Post {
    socket: TcpStream,
    body: Value,
}

impl Post {
    async fn respond(&mut self, status: &str, headers: &str, body: &str) {
        let wire = format!(
            "HTTP/1.1 {status}\r\n{headers}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        self.socket.write_all(wire.as_bytes()).await.expect("reply");
    }
}

fn echo() -> Value {
    json!({"name":"echo","description":"Echo back","inputSchema":{"type":"object"},
        "annotations":{"readOnlyHint":true}})
}

fn input(n: usize) -> Value {
    json!({"nonce":n})
}

impl Peer {
    async fn bind() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let url = format!("http://{}/mcp", listener.local_addr().expect("address"));
        Self {
            listener,
            url,
            events: None,
            session: 0,
            calls: vec![],
            effects: vec![],
            lists: 0,
            check_header: false,
            capture_get: false,
            get: None,
        }
    }

    async fn accept(&self) -> (TcpStream, String) {
        let (mut socket, _) = self.listener.accept().await.expect("connect");
        let raw = read_http_request(&mut socket).await;
        if self.check_header && (raw.starts_with("POST ") || raw.starts_with("GET /mcp ")) {
            assert!(raw.to_ascii_lowercase().contains("x-fixture: keep\r\n"));
        }
        (socket, raw)
    }

    async fn sse(&mut self, explicit: bool) {
        let (mut stream, raw) = self.accept().await;
        assert!(raw.starts_with("GET /mcp "));
        let endpoint = if explicit {
            "/ignored".into()
        } else {
            format!("/msg/{}", self.session + 1)
        };
        let wire = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\n\r\nevent: endpoint\ndata: {endpoint}\n\n"
        );
        stream.write_all(wire.as_bytes()).await.expect("SSE");
        self.events = Some(stream);
    }

    async fn post(&mut self, method: &str) -> Post {
        self.post_on(method, self.session).await
    }

    async fn post_on(&mut self, method: &str, expected_session: usize) -> Post {
        loop {
            let (socket, raw) = self.accept().await;
            let (headers, data) = raw.split_once("\r\n\r\n").expect("headers");
            if !raw.starts_with("POST ") {
                assert!(raw.starts_with("GET ") || raw.starts_with("DELETE "));
                if self.capture_get && raw.starts_with("GET ") {
                    self.capture_get = false;
                    self.get = Some(Post {
                        socket,
                        body: Value::String(raw),
                    });
                    continue;
                }
                Post {
                    socket,
                    body: Value::Null,
                }
                .respond("405 Method Not Allowed", "", "")
                .await;
                continue;
            }
            let body: Value = serde_json::from_str(data).expect("request");
            if body["method"] == "tools/call" {
                self.calls.push(
                    body["params"]["arguments"]["nonce"]
                        .as_u64()
                        .expect("nonce") as usize,
                );
            }
            assert_eq!(body["method"], method, "calls {:?}", self.calls);
            if method == "initialize" {
                self.session += 1;
            }
            if method == "tools/list" {
                self.lists += 1;
            }
            if self.events.is_some() {
                assert!(
                    raw.starts_with("POST /explicit ")
                        || raw.starts_with(&format!("POST /msg/{} ", self.session)),
                    "{headers}"
                );
            } else {
                let lowercase = headers.to_ascii_lowercase();
                let session = lowercase
                    .lines()
                    .find_map(|s| s.strip_prefix("mcp-session-id: "));
                let expected = format!("s{expected_session}");
                assert_eq!(
                    session,
                    (method != "initialize").then_some(expected.as_str())
                );
            }
            return Post { socket, body };
        }
    }

    async fn reply(&mut self, post: Post, result: Value) {
        let body = json!({"jsonrpc":"2.0","id":post.body["id"],"result":result});
        self.send(post, body).await;
    }

    async fn error(&mut self, post: Post, code: i32, message: &str) {
        let body = json!({
            "jsonrpc":"2.0", "id":post.body["id"],
            "error":{"code":code, "message":message},
        });
        self.send(post, body).await;
    }

    async fn send(&mut self, mut post: Post, body: Value) {
        let body = body.to_string();
        if let Some(stream) = &mut self.events {
            post.respond("202 Accepted", "", "").await;
            stream
                .write_all(format!("event: message\ndata: {body}\n\n").as_bytes())
                .await
                .expect("event");
        } else {
            let mut headers = "Content-Type: application/json\r\n".to_string();
            if post.body["method"] == "initialize" {
                headers.push_str(&format!("Mcp-Session-Id: s{}\r\n", self.session));
            }
            post.respond("200 OK", &headers, &body).await;
        }
    }

    async fn handshake(&mut self, name: &str) {
        let init = self.post("initialize").await;
        self.reply(
            init,
            json!({
                "protocolVersion": "2025-03-26",
                "capabilities": {"tools": {}},
                "serverInfo": {"name": name, "version": "1"}
            }),
        )
        .await;
        self.post("notifications/initialized")
            .await
            .respond("202 Accepted", "", "")
            .await;
    }

    async fn advertise(&mut self, tools: Value) {
        self.handshake("fixture").await;
        let list = self.post("tools/list").await;
        self.reply(list, json!({"tools":tools})).await;
    }

    async fn success(&mut self) {
        let call = self.post("tools/call").await;
        let nonce = *self.calls.last().expect("nonce");
        self.effects.push(nonce);
        self.reply(
            call,
            json!({"content":[{"type":"text","text":nonce.to_string()}]}),
        )
        .await;
    }

    fn http(&self) -> McpTransport {
        McpTransport::streamable_http("fixture".into(), self.url.clone(), HeaderMap::new())
            .expect("transport")
    }
}

async fn discover(transport: McpTransport) -> McpDispatcher {
    let d = McpDispatcher::new("fixture".into(), transport);
    d.initialize().await.expect("handshake");
    assert_eq!(d.list_tools().await.expect("listing")[0].name, "echo");
    d
}

async fn run<C: Future, S: Future<Output = ()>>(client: C, server: S) -> C::Output {
    let client = Box::pin(client);
    bounded(Duration::from_secs(5), async {
        tokio::join!(client, server)
    })
    .await
    .expect("bounded fixture")
    .0
}

async fn observed<F: Future>(
    call: F,
    delivery: McpDelivery,
    loss: Option<McpSessionLoss>,
) -> F::Output {
    let (result, evidence) = observe_mcp_call(call).await;
    assert_eq!(
        evidence,
        Some(McpCallOutcome {
            delivery,
            session_loss: loss
        })
    );
    result
}

impl Peer {
    async fn expire(&mut self) {
        self.post("tools/call")
            .await
            .respond("404 Not Found", "", "")
            .await;
    }

    async fn expired_client(&mut self) -> McpDispatcher {
        let t = self.http();
        run(
            async {
                let d = discover(t).await;
                observed(d.call_tool("echo", input(0)), Unknown, Some(Expired))
                    .await
                    .expect_err("expired");
                d
            },
            async {
                self.advertise(json!([echo()])).await;
                self.expire().await;
            },
        )
        .await
    }
}

#[derive(Default)]
struct Hooks {
    proposed: std::sync::Mutex<Vec<Value>>,
    results: std::sync::Mutex<Vec<(Value, bool)>>,
}

#[async_trait::async_trait]
impl talos_plugin::HookHandler for Hooks {
    fn name(&self) -> &str {
        "counter"
    }
    fn subscribed(&self) -> &'static [talos_plugin::HookEventKind] {
        use talos_plugin::HookEventKind::*;
        &[OnToolCallProposed, OnToolResultObserved]
    }
    async fn on_event(
        &self,
        _: &talos_plugin::HookContext,
        event: &mut talos_plugin::HookEvent<'_>,
    ) -> talos_plugin::HookResult {
        use talos_plugin::HookEvent::*;
        match event {
            OnToolCallProposed { call } => self
                .proposed
                .lock()
                .expect("proposals")
                .push(call.input.clone()),
            OnToolResultObserved { observation } => self
                .results
                .lock()
                .expect("results")
                .push((observation.call.input.clone(), observation.result.is_error)),
            _ => unreachable!(),
        };
        talos_plugin::HookResult::Continue
    }
}

async fn tools(
    url: String,
    kind: &str,
    hooks: Arc<Hooks>,
) -> Vec<Arc<dyn talos_core::tool::AgentTool>> {
    let mut registry = talos_plugin::HookRegistry::new();
    registry.register(hooks);
    let config = crate::McpClientConfig {
        servers: vec![crate::McpServerLaunchConfig {
            name: "fixture".into(),
            transport: kind.into(),
            url: Some(url),
            ..Default::default()
        }],
    };
    let manager = crate::client::McpClientManager::start(&config, Arc::new(registry))
        .await
        .expect("manager");
    assert!(
        manager.startup_failures().is_empty(),
        "{:?}",
        manager.startup_failures()
    );
    manager.discover_tools().await
}

impl Peer {
    async fn get_request(&mut self) -> Post {
        if let Some(post) = self.get.take() {
            return post;
        }
        self.capture_get = false;
        let (socket, raw) = self.accept().await;
        assert!(raw.starts_with("GET "), "expected GET, received {raw}");
        Post {
            socket,
            body: Value::String(raw),
        }
    }
}

mod binding;
mod concurrency;
mod delivery;
mod sessions;
