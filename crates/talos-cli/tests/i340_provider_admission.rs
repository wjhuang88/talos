//! I340 C02/C09: exercise the real CLI binary, not only provider constructors.
use std::{fs, process::Stdio, time::Duration};

use futures::FutureExt;
use serde_json::Value;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    process::Command,
};

const KEY: &str = "i340-cli-synthetic-key";
const OTHER_KEY: &str = "i340-cli-unselected-key";
const REDIRECT_MARKER: &str = "i340-cli-redirect-destination";
const TEXT: &str = "i340 fixture success";

#[derive(Clone, Copy, Debug)]
enum Family {
    Anthropic,
    Chat,
    Responses,
}

impl Family {
    fn protocol(self) -> &'static str {
        match self {
            Self::Anthropic => "anthropic-messages",
            Self::Chat => "openai-chat",
            Self::Responses => "openai-responses",
        }
    }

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
enum Mode {
    Success,
    CrossOrigin,
    SameOrigin,
    StreamFailure,
    HttpFailure(u16),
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

#[derive(Clone, Copy)]
enum KeySource {
    Inline,
    Environment,
    InlineOverStoredAndEnvironment,
    StoredOverEnvironment,
    MissingEnvironment,
}

async fn run_case(family: Family, mode: Mode, key_source: KeySource) {
    let expected_sends = match (key_source, mode) {
        (KeySource::MissingEnvironment, _) => 0,
        (_, Mode::HttpFailure(429 | 503)) => 2,
        _ => 1,
    };
    let origin = TcpListener::bind("127.0.0.1:0").await.expect("origin");
    let target = TcpListener::bind("127.0.0.1:0").await.expect("target");
    let origin_url = format!("http://{}", origin.local_addr().expect("address"));
    let target_url = format!("http://{}", target.local_addr().expect("address"));
    let endpoint = if matches!(family, Family::Anthropic) {
        format!("{origin_url}/v1/messages")
    } else {
        format!("{origin_url}/v1")
    };

    let temp = tempfile::tempdir().expect("isolated fixture");
    let home = temp.path().join("home");
    let config = home.join(".talos");
    let cwd = temp.path().join("work");
    fs::create_dir_all(&config).expect("fixture config directory");
    fs::create_dir_all(&cwd).expect("fixture work directory");
    let key_config = match key_source {
        KeySource::Inline => format!("api_key = \"{KEY}\""),
        KeySource::Environment
        | KeySource::StoredOverEnvironment
        | KeySource::MissingEnvironment => String::from("api_key_env = \"TALOS_I340_FIXTURE_KEY\""),
        KeySource::InlineOverStoredAndEnvironment => {
            format!("api_key = \"{KEY}\"\napi_key_env = \"TALOS_I340_FIXTURE_KEY\"")
        }
    };
    fs::write(
        config.join("config.toml"),
        format!(
            r#"provider = "fixture"
model = "i340-fixture"

[providers.fixture]
protocol = "{}"
base_url = "{endpoint}"
{key_config}

[providers.fixture.timeout]
dispatch_timeout_secs = 5
first_packet_timeout_secs = 5
stream_idle_timeout_secs = 5
max_attempts = 1
backoff_base_ms = 1
backoff_max_ms = 1
"#,
            family.protocol()
        ),
    )
    .expect("fixture config");

    let stored = match key_source {
        KeySource::InlineOverStoredAndEnvironment => Some(OTHER_KEY),
        KeySource::StoredOverEnvironment => Some(KEY),
        _ => None,
    };
    if let Some(key) = stored {
        fs::write(
            config.join("credentials.toml"),
            format!("fixture = \"{key}\"\n"),
        )
        .expect("fixture stored credential");
    }

    let stdout = temp.path().join("stdout");
    let stderr = temp.path().join("stderr");
    let mut command = Command::new(env!("CARGO_BIN_EXE_talos"));
    command
        .args([
            "--print",
            "--provider",
            "fixture",
            "--model",
            "i340-fixture",
            "--no-context",
            "I340 controlled HTTP admission fixture",
        ])
        .current_dir(&cwd)
        .env("HOME", &home)
        .env("USERPROFILE", &home)
        .env("XDG_CONFIG_HOME", "")
        .env("NO_PROXY", "127.0.0.1")
        .env("no_proxy", "127.0.0.1")
        .env_remove("RUST_LOG")
        .stdin(Stdio::null())
        .stdout(Stdio::from(fs::File::create(&stdout).expect("stdout")))
        .stderr(Stdio::from(fs::File::create(&stderr).expect("stderr")))
        .kill_on_drop(true);
    match key_source {
        KeySource::Inline | KeySource::MissingEnvironment => {
            command.env_remove("TALOS_I340_FIXTURE_KEY")
        }
        KeySource::Environment => command.env("TALOS_I340_FIXTURE_KEY", KEY),
        KeySource::InlineOverStoredAndEnvironment | KeySource::StoredOverEnvironment => {
            command.env("TALOS_I340_FIXTURE_KEY", OTHER_KEY)
        }
    };
    let mut child = command.spawn().expect("run real talos binary");
    let result = tokio::time::timeout(Duration::from_secs(45), async {
        let mut counts = [0_u32; 2];
        let status = loop {
            tokio::select! {
                biased;
                connection = target.accept() => {
                    let (_socket, _) = connection.expect("target connection");
                    panic!("redirected connection reached the second origin");
                }
                connection = origin.accept() => {
                    let (mut socket, _) = connection.expect("origin connection");
                    counts[0] += 1;
                    assert!(counts[0] <= expected_sends, "unexpected extra origin request");
                    capture(&mut socket, family).await;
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
                        Mode::HttpFailure(status) => {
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
                            let body = "i340 upstream secret echo i340-cli-synthetic-key";
                            format!(
                                "HTTP/1.1 307 Temporary Redirect\r\nLocation: {location}/{REDIRECT_MARKER}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                                body.len()
                            )
                        }
                    };
                    socket.write_all(response.as_bytes()).await.expect("response");
                    socket.shutdown().await.expect("response shutdown");
                }
                status = child.wait() => break status.expect("child exit"),
            }
        };
        assert!(origin.accept().now_or_never().is_none());
        assert!(target.accept().now_or_never().is_none());
        (status, counts)
    })
    .await;
    let (status, counts) = match result {
        Ok(result) => result,
        Err(_) => {
            child.kill().await.expect("terminate timed-out CLI");
            panic!("CLI fixture exceeded watchdog");
        }
    };
    let out = fs::read_to_string(stdout).expect("stdout text");
    let err = fs::read_to_string(stderr).expect("stderr text");
    let missing = matches!(key_source, KeySource::MissingEnvironment);
    assert_eq!(counts, [expected_sends, 0], "{family:?} {mode:?}");
    assert!(!out.contains(OTHER_KEY) && !err.contains(OTHER_KEY));
    assert!(
        !out.contains(KEY) && !err.contains(KEY),
        "credential leaked"
    );
    assert!(!out.contains("upstream secret echo") && !err.contains("upstream secret echo"));
    if missing {
        assert_eq!(status.code(), Some(1), "{family:?} missing key");
        assert!(!out.contains(TEXT));
    } else if matches!(mode, Mode::Success) {
        assert!(status.success(), "{family:?} positive exit");
        assert_eq!(out.trim_end(), TEXT);
    } else {
        assert_eq!(status.code(), Some(1), "{family:?} {mode:?}");
        assert!(!out.contains(TEXT), "failed request emitted success text");
        if matches!(mode, Mode::StreamFailure) {
            assert!(
                err.contains("provider stream error")
                    || err.contains("OpenAI Responses response.failed")
            );
        }
        if let Mode::HttpFailure(status) = mode {
            assert!(err.contains(&format!("inference HTTP {status}")));
        }
        if matches!(mode, Mode::CrossOrigin | Mode::SameOrigin) {
            assert!(!out.contains(REDIRECT_MARKER) && !err.contains(REDIRECT_MARKER));
            assert!(
                err.contains("inference HTTP redirect rejected"),
                "missing redirect diagnosis"
            );
        }
    }
    println!(
        "I340 CLI {:?} {:?}: exit={:?}; A={}; B={}; credential/redaction verified",
        family,
        mode,
        status.code(),
        counts[0],
        counts[1]
    );
}

#[tokio::test]
async fn actual_cli_preserves_static_loopback_and_rejects_redirects() {
    for family in [Family::Anthropic, Family::Chat, Family::Responses] {
        for mode in [Mode::Success, Mode::CrossOrigin, Mode::SameOrigin] {
            run_case(family, mode, KeySource::Inline).await;
        }
    }
}

#[tokio::test]
async fn actual_cli_static_auth_refusals_are_terminal() {
    for family in [Family::Anthropic, Family::Chat, Family::Responses] {
        for status in [401, 403] {
            run_case(family, Mode::HttpFailure(status), KeySource::Inline).await;
        }
    }
}

#[tokio::test]
async fn actual_cli_sends_configured_environment_key() {
    for family in [Family::Anthropic, Family::Chat, Family::Responses] {
        run_case(family, Mode::Success, KeySource::Environment).await;
    }
}

#[tokio::test]
async fn actual_cli_preserves_static_key_precedence_and_missing_key() {
    for family in [Family::Anthropic, Family::Chat, Family::Responses] {
        for source in [
            KeySource::InlineOverStoredAndEnvironment,
            KeySource::StoredOverEnvironment,
            KeySource::MissingEnvironment,
        ] {
            run_case(family, Mode::Success, source).await;
        }
    }
}

#[tokio::test]
async fn actual_cli_http_error_echoes_are_discarded_across_retries() {
    for family in [Family::Anthropic, Family::Chat, Family::Responses] {
        for status in [400, 429, 503] {
            run_case(family, Mode::HttpFailure(status), KeySource::Inline).await;
        }
    }
}

#[tokio::test]
async fn actual_cli_stream_errors_are_terminal_and_redacted() {
    for family in [Family::Anthropic, Family::Chat, Family::Responses] {
        run_case(family, Mode::StreamFailure, KeySource::Inline).await;
    }
}
