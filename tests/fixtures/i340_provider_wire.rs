//! Shared test-only I340 HTTP wire fixture for SDK and Desktop host acceptance.
use std::{future::Future, time::Duration};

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
            Self::Chat => concat!(
                "data: {\"choices\":[{\"index\":0,\"delta\":{\"content\":\"i340 fixture success\"},\"finish_reason\":\"stop\"}]}\n\n",
            ),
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
pub const MODES: [Mode; 3] = [Mode::Success, Mode::CrossOrigin, Mode::SameOrigin];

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
    tokio::pin!(operation);
    tokio::time::timeout(Duration::from_secs(20), async {
        let mut sends = 0;
        let result = loop {
            tokio::select! {
                biased;
                connection = target.accept() => {
                    let (_socket, _) = connection.expect("target connection");
                    panic!("redirected request reached another origin");
                }
                connection = origin.accept() => {
                    let (mut socket, _) = connection.expect("origin connection");
                    sends += 1;
                    assert_eq!(sends, 1, "unexpected second origin request");
                    capture(&mut socket, family).await;
                    let response = match mode {
                        Mode::Success => {
                            let body = family.body();
                            format!(
                                "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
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
                }
                result = &mut operation => break result,
            }
        };
        assert_eq!(sends, 1, "{family:?} {mode:?}");
        // Poll both listeners before returning, without a timing sleep.
        tokio::select! {
            biased;
            _ = origin.accept() => panic!("unexpected queued origin connection"),
            _ = target.accept() => panic!("unexpected queued target connection"),
            () = std::future::ready(()) => {}
        }
        result
    })
    .await
    .expect("bounded host wire fixture")
}

pub fn assert_outcome(mode: Mode, result: Result<String, String>) {
    match mode {
        Mode::Success => assert_eq!(result.expect("successful host response"), TEXT),
        Mode::CrossOrigin | Mode::SameOrigin => {
            let error = result.expect_err("redirect must be terminal");
            assert!(error.contains("inference HTTP redirect rejected"));
            assert!(!error.contains(KEY));
            assert!(!error.contains("upstream secret echo"));
        }
    }
}
