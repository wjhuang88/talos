//! Shared test-only I340 HTTP wire fixture for SDK and Desktop host acceptance.
use std::{cell::Cell, future::Future, time::Duration};

use serde_json::Value;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
};

pub const KEY: &str = "i340-host-synthetic-key";
pub const TEXT: &str = "i340 fixture success";

#[derive(Clone, Copy, Debug)]
pub enum Family {
    Anthropic,
    Chat,
    Responses,
}

impl Family {
    fn path(self) -> &'static str {
        match self {
            Self::Anthropic => "/v1/messages",
            Self::Chat => "/v1/chat/completions",
            Self::Responses => "/v1/responses",
        }
    }

    fn body(self) -> &'static str {
        match self {
            Self::Anthropic => concat!(
                "event: content_block_delta\ndata: {\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"i340 fixture success\"}}\n\n",
                "event: message_delta\ndata: {\"delta\":{\"stop_reason\":\"end_turn\"},\"usage\":{\"output_tokens\":1}}\n\n",
            ),
            Self::Chat => {
                "data: {\"choices\":[{\"index\":0,\"delta\":{\"content\":\"i340 fixture success\"},\"finish_reason\":\"stop\"}]}\n\n"
            }
            Self::Responses => concat!(
                "data: {\"type\":\"response.created\"}\n\n",
                "data: {\"type\":\"response.output_text.delta\",\"delta\":\"i340 fixture success\"}\n\n",
                "data: {\"type\":\"response.completed\",\"response\":{\"usage\":{\"input_tokens\":1,\"output_tokens\":1}}}\n\n",
            ),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Mode {
    Success,
    CrossOrigin,
    SameOrigin,
    StreamFailure,
    AuthRefusal(u16),
}

async fn capture(socket: &mut TcpStream, family: Family) {
    let mut header = Vec::new();
    while !header.ends_with(b"\r\n\r\n") {
        let mut byte = [0];
        socket.read_exact(&mut byte).await.expect("request header");
        header.push(byte[0]);
        assert!(header.len() < 32_768, "bounded request header");
    }
    let header = std::str::from_utf8(&header).expect("HTTP header");
    let expected = format!("POST {} HTTP/1.1", family.path());
    assert_eq!(header.lines().next(), Some(expected.as_str()));
    let field = |name: &str| {
        header.lines().find_map(|line| {
            let (key, value) = line.split_once(':')?;
            key.eq_ignore_ascii_case(name).then_some(value.trim())
        })
    };
    match family {
        Family::Anthropic => {
            assert!(field("x-api-key") == Some(KEY), "wrong fixture key");
            assert!(field("authorization").is_none());
        }
        _ => {
            let expected = format!("Bearer {KEY}");
            assert!(
                field("authorization") == Some(expected.as_str()),
                "wrong fixture bearer"
            );
            assert!(field("x-api-key").is_none());
        }
    }
    let length = field("content-length")
        .expect("content length")
        .parse::<usize>()
        .expect("length");
    assert!(length < 2_097_152, "bounded request body");
    let mut bytes = vec![0; length];
    socket.read_exact(&mut bytes).await.expect("request body");
    let body: Value = serde_json::from_slice(&bytes).expect("JSON request");
    assert_eq!(body["model"], "i340-fixture");
    assert_eq!(body["stream"], true);
}

impl Family {
    pub fn base_url(self, origin: &str) -> String {
        match self {
            Self::Anthropic => format!("{origin}/v1/messages"),
            Self::Chat | Self::Responses => format!("{origin}/v1"),
        }
    }
}

pub const FAMILIES: [Family; 3] = [Family::Anthropic, Family::Chat, Family::Responses];
pub const MODES: [Mode; 6] = [
    Mode::Success,
    Mode::CrossOrigin,
    Mode::SameOrigin,
    Mode::AuthRefusal(401),
    Mode::AuthRefusal(403),
    Mode::StreamFailure,
];

// The caller owns the actual host operation; this harness observes only wire traffic.
// A second connection to either listener fails even if it carries no credentials.
pub async fn exercise<T, F, Fut>(family: Family, mode: Mode, invoke: F) -> T
where
    F: FnOnce(String) -> Fut,
    Fut: Future<Output = T>,
{
    let origin = TcpListener::bind("127.0.0.1:0").await.expect("origin");
    let target = TcpListener::bind("127.0.0.1:0").await.expect("target");
    let origin_url = format!("http://{}", origin.local_addr().expect("address"));
    let target_url = format!("http://{}", target.local_addr().expect("address"));
    let operation = invoke(family.base_url(&origin_url));
    let sends = Cell::new(0_u32);
    let phase = Cell::new("awaiting original connection");
    // Keep the complete socket transaction and the caller future concurrently
    // polled, including while reading headers/body and writing the response.
    // An accept-only select suspends an inline caller during request capture.
    let wire = async {
        loop {
            tokio::select! {
                biased;
                connection = target.accept() => {
                    let (_socket, _) = connection.expect("target connection");
                    panic!("redirected request reached another origin");
                }
                connection = origin.accept() => {
                    let (mut socket, _) = connection.expect("origin connection");
                    sends.set(sends.get() + 1);
                    assert_eq!(sends.get(), 1, "unexpected second origin request");
                    phase.set("reading original request");
                    capture(&mut socket, family).await;
                    phase.set("writing response");
                    let response = match mode {
                        Mode::StreamFailure => {
                            let echo = format!("upstream secret echo {KEY}");
                            let event = match family {
                                Family::Anthropic => serde_json::json!({"type":"error","error":{"message":echo}}),
                                Family::Chat => serde_json::json!({"error":{"type":KEY,"message":echo}}),
                                Family::Responses => serde_json::json!({"type":"response.failed","response":{"error":{"message":echo}}}),
                            };
                            let name = if matches!(family, Family::Responses) { "response.failed" } else { "error" };
                            let body = format!("event: {name}\ndata: {event}\n\n");
                            format!(
                                "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                                body.len()
                            )
                        }
                        Mode::Success => {
                            let body = family.body();
                            format!(
                                "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                                body.len()
                            )
                        }
                        Mode::AuthRefusal(status) => {
                            let body = serde_json::json!({
                                "error": {"message": format!("upstream secret echo {KEY}")}
                            }).to_string();
                            format!(
                                "HTTP/1.1 {status} Refused\r\nWWW-Authenticate: Bearer error_description={KEY}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                                body.len()
                            )
                        }
                        Mode::CrossOrigin | Mode::SameOrigin => {
                            let location = if matches!(mode, Mode::CrossOrigin) {
                                &target_url
                            } else {
                                &origin_url
                            };
                            let body = format!("upstream secret echo {KEY}");
                            format!(
                                "HTTP/1.1 307 Temporary Redirect\r\nLocation: {location}/forbidden\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                                body.len()
                            )
                        }
                    };
                    socket.write_all(response.as_bytes()).await.expect("response");
                    socket.shutdown().await.expect("shutdown");
                    phase.set("awaiting caller terminal result");
                }
            }
        }
    };
    let result = tokio::time::timeout(Duration::from_secs(20), async {
        tokio::select! {
            biased;
            () = wire => panic!("wire loop terminated unexpectedly"),
            result = operation => result,
        }
    })
    .await
    .unwrap_or_else(|_| panic!("{family:?} {mode:?}: timed out while {}", phase.get()));
    assert_eq!(sends.get(), 1, "{family:?} {mode:?}");
    // Poll both listeners before returning, without a timing sleep.
    tokio::select! {
        biased;
        _ = origin.accept() => panic!("unexpected queued origin connection"),
        _ = target.accept() => panic!("unexpected queued target connection"),
        () = std::future::ready(()) => {}
    }
    println!("I340 host {family:?} {mode:?}: A=1; B=0");
    result
}

pub fn assert_outcome(mode: Mode, result: Result<String, String>) {
    match mode {
        Mode::Success => assert_eq!(result.expect("successful host response"), TEXT),
        Mode::StreamFailure => {
            let error = result.expect_err("stream failure must be terminal");
            assert!(!error.contains(KEY) && !error.contains("upstream secret echo"));
            assert!(
                error.contains("provider stream error")
                    || error.contains("OpenAI Responses response.failed")
            );
        }
        Mode::AuthRefusal(status) => {
            let error = result.expect_err("authentication refusal must be terminal");
            assert!(!error.contains(KEY));
            assert!(!error.contains("upstream secret echo"));
            assert!(error.contains(&format!("inference HTTP {status}")));
        }
        Mode::CrossOrigin | Mode::SameOrigin => {
            let error = result.expect_err("redirect must be terminal");
            assert!(error.contains("inference HTTP redirect rejected"));
            assert!(!error.contains(KEY));
            assert!(!error.contains("upstream secret echo"));
        }
    }
}
