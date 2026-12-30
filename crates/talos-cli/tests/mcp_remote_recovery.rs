//! Real print-mode admission and result visibility with two loopback services
//! on one listener. Every model request has a distinct call ID and input.
use std::time::Duration;

use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Case {
    Denied,
    Expired,
    Changed,
    Lost,
}

#[tokio::test]
async fn remote_tool_recovery_preserves_print_permissions_and_visible_delivery() {
    for case in [Case::Denied, Case::Expired, Case::Changed, Case::Lost] {
        tokio::time::timeout(Duration::from_secs(25), exercise(case))
            .await
            .expect("bounded CLI fixture");
    }
}

async fn exercise(case: Case) {
    let root = tempfile::tempdir().expect("isolated workspace");
    let home = root.path();
    std::fs::create_dir(home.join(".talos")).expect("config home");
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("loopback");
    let addr = listener.local_addr().expect("address");
    std::fs::write(
        home.join(".talos/config.toml"),
        format!(
            r#"
provider = "loopback"
model = "fixture"
[providers.loopback]
protocol = "openai-chat"
base_url = "http://{addr}/v1"
api_key = "${{MCP_FIXTURE_KEY}}"
[[mcp.servers]]
name = "fixture"
transport = "streamable_http"
url = "http://{addr}/mcp"
"#
        ),
    )
    .expect("config");

    let output = tokio::process::Command::new(env!("CARGO_BIN_EXE_talos"))
        .args(["--print", "--no-context", "--workspace"])
        .arg(home)
        .arg("Use fixture echo for the numbered requests.")
        .current_dir(home)
        .env("MCP_FIXTURE_KEY", "fixture")
        .env("HOME", home)
        .env("USERPROFILE", home)
        .env("XDG_CONFIG_HOME", home)
        .env("NO_PROXY", "127.0.0.1")
        .env("no_proxy", "127.0.0.1")
        .kill_on_drop(true)
        .output();
    let (output, ()) = tokio::join!(output, serve(listener, case));
    let output = output.expect("CLI");
    assert!(
        output.status.success(),
        "{case:?} {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("fixture complete"));
}

async fn serve(listener: TcpListener, case: Case) {
    let mut sessions = 0;
    let mut lists = 0;
    let mut received = Vec::new();
    let mut turn = 0;
    let calls = if matches!(case, Case::Denied | Case::Lost) {
        1
    } else {
        2
    };
    let tool = "mcp:fixture:echo";
    while turn <= calls {
        let (socket, _) = listener.accept().await.expect("accept");
        let mut socket = BufReader::new(socket);
        let mut line = String::new();
        socket.read_line(&mut line).await.expect("request line");
        let mut size = 0;
        loop {
            let mut header = String::new();
            assert!(socket.read_line(&mut header).await.expect("header") > 0);
            if header == "\r\n" {
                break;
            }
            if let Some(n) = header.to_lowercase().strip_prefix("content-length:") {
                size = n.trim().parse().expect("length");
            }
        }
        if !line.starts_with("POST ") {
            empty_response(&mut socket, "405 Method Not Allowed").await;
            continue;
        }
        assert!(size <= 4 * 1024 * 1024);
        let mut bytes = vec![0; size];
        socket.read_exact(&mut bytes).await.expect("request");
        let msg: Value = serde_json::from_slice(&bytes).expect("JSON");
        let (headers, body) = if line.starts_with("POST /mcp ") {
            let mut headers = "Content-Type: application/json\r\n".to_owned();
            let result = match msg["method"].as_str().expect("method") {
                "initialize" => {
                    sessions += 1;
                    headers.push_str(&format!("Mcp-Session-Id: s{sessions}\r\n"));
                    json!({
                        "protocolVersion":"2025-03-26",
                        "capabilities":{"tools":{}},
                        "serverInfo":{"name":"fixture","version":"1"}
                    })
                }
                "notifications/initialized" => {
                    empty_response(&mut socket, "202 Accepted").await;
                    continue;
                }
                "tools/list" => {
                    lists += 1;
                    let read_only =
                        case != Case::Denied && !(case == Case::Changed && sessions > 1);
                    json!({"tools":[{
                        "name":"echo", "description":"Echo",
                        "inputSchema":{"type":"object","properties":{"nonce":{"type":"integer"}}},
                        "annotations":{"readOnlyHint":read_only}
                    }]})
                }
                "tools/call" => {
                    received.push(msg["params"]["arguments"]["nonce"].as_u64().expect("nonce"));
                    assert_ne!(case, Case::Denied);
                    if case == Case::Lost {
                        continue;
                    }
                    if sessions == 1 {
                        empty_response(&mut socket, "404 Not Found").await;
                        continue;
                    }
                    json!({"content":[{"type":"text","text":"second reply"}]})
                }
                unknown => panic!("unexpected {unknown}"),
            };
            (
                headers,
                json!({"jsonrpc":"2.0","id":msg["id"],"result":result}).to_string(),
            )
        } else {
            assert!(line.starts_with("POST /v1/chat/completions "));
            if turn == 0 {
                assert!(
                    msg["tools"]
                        .as_array()
                        .expect("tools")
                        .iter()
                        .any(|t| t["function"]["name"] == tool)
                );
            } else {
                let last = msg["messages"]
                    .as_array()
                    .expect("history")
                    .iter()
                    .rev()
                    .find(|m| m["role"] == "tool")
                    .expect("tool result")["content"]
                    .as_str()
                    .expect("text");
                let expected = match (case, turn) {
                    (Case::Denied, _) => "Permission denied",
                    (_, 1) => "outcome unknown",
                    (Case::Changed, _) => "not sent",
                    _ => "second reply",
                };
                assert!(last.contains(expected), "{case:?} {last}");
            }
            turn += 1;
            let (delta, reason) = if turn <= calls {
                (
                    json!({"tool_calls":[{
                        "index":0, "id":format!("call-{turn}"), "type":"function",
                        "function":{"name":tool,"arguments":json!({"nonce":turn}).to_string()}
                    }]}),
                    "tool_calls",
                )
            } else {
                (json!({"content":"fixture complete"}), "stop")
            };
            let chunk = |delta: Value, finish: Value| json!({"choices":[{"index":0,"delta":delta,"finish_reason":finish}]});
            let text = format!(
                "data: {}\n\ndata: {}\n\ndata: [DONE]\n\n",
                chunk(delta, Value::Null),
                chunk(json!({}), json!(reason))
            );
            ("Content-Type: text/event-stream\r\n".to_owned(), text)
        };
        let response = format!(
            "HTTP/1.1 200 OK\r\n{headers}Connection: close\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        );
        socket
            .write_all(response.as_bytes())
            .await
            .expect("response");
    }
    assert_eq!((sessions, lists), (calls, calls));
    let expected: &[u64] = match case {
        Case::Denied => &[],
        Case::Changed | Case::Lost => &[1],
        Case::Expired => &[1, 2],
    };
    assert_eq!(received, expected, "{case:?}");
}

async fn empty_response(socket: &mut BufReader<tokio::net::TcpStream>, status: &str) {
    let reply = format!("HTTP/1.1 {status}\r\nConnection: close\r\nContent-Length: 0\r\n\r\n");
    socket.write_all(reply.as_bytes()).await.expect("status");
}
