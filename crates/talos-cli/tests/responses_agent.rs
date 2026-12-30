//! Real CLI turns against controlled endpoints, including image replay and command continuation.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

fn read_request(socket: &mut TcpStream) -> serde_json::Value {
    read_request_at(socket, "/responses")
}

fn read_request_at(socket: &mut TcpStream, path: &str) -> serde_json::Value {
    socket.set_nonblocking(false).expect("blocking socket");
    socket
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("read deadline");
    let mut bytes = Vec::new();
    let mut buffer = [0; 8192];
    loop {
        let count = socket.read(&mut buffer).expect("request bytes");
        assert!(count > 0, "incomplete request");
        bytes.extend_from_slice(&buffer[..count]);
        assert!(bytes.len() < 4 * 1024 * 1024, "bounded request");
        if let Some(end) = bytes.windows(4).position(|part| part == b"\r\n\r\n") {
            let headers = String::from_utf8_lossy(&bytes[..end]);
            assert!(
                headers.starts_with(&format!("POST {path} HTTP/1.1")),
                "{headers}"
            );
            assert!(
                headers.lines().any(|line| line
                    .split_once(':')
                    .is_some_and(|(name, value)| name.eq_ignore_ascii_case("authorization")
                        && value.trim() == "Bearer test-key")),
                "configured API credential must be used"
            );
            let length = headers
                .lines()
                .find_map(|line| {
                    let (name, value) = line.split_once(':')?;
                    name.eq_ignore_ascii_case("content-length")
                        .then(|| value.trim().parse::<usize>().expect("content length"))
                })
                .expect("content length header");
            if bytes.len() >= end + 4 + length {
                return serde_json::from_slice(&bytes[end + 4..end + 4 + length])
                    .expect("request JSON");
            }
        }
    }
}

#[test]
fn responses_image_and_native_read_complete_through_real_agent() {
    image_and_native_read_round(ImageFixture::Configured);
}

#[test]
fn neon_packaged_model_endpoint_drives_a_real_agent_round() {
    image_and_native_read_round(ImageFixture::Packaged);
}

#[test]
fn custom_catalog_image_and_output_complete_through_real_agent() {
    image_and_native_read_round(ImageFixture::CustomInferred);
}

#[test]
fn configured_gateway_endpoint_preserves_catalog_variant_through_real_agent() {
    image_and_native_read_round(ImageFixture::CatalogVariant);
}

#[test]
fn custom_catalog_reasoning_and_image_complete_through_real_agent() {
    image_and_native_read_round(ImageFixture::CustomReasoning);
}

#[derive(Clone, Copy)]
enum ImageFixture {
    Configured,
    Packaged,
    CustomInferred,
    CustomReasoning,
    CatalogVariant,
}

fn image_and_native_read_round(fixture: ImageFixture) {
    let custom_reasoning = matches!(fixture, ImageFixture::CustomReasoning);
    let inferred = matches!(
        fixture,
        ImageFixture::CustomInferred | ImageFixture::CustomReasoning
    );
    let catalog = matches!(fixture, ImageFixture::Packaged);
    let variant = matches!(fixture, ImageFixture::CatalogVariant);
    let temp = tempfile::tempdir().expect("isolated home and workspace");
    let config_dir = temp.path().join(".talos");
    std::fs::create_dir(&config_dir).expect("config directory");
    std::fs::write(temp.path().join("note.txt"), "RESPONSES-READ-RESULT").expect("read fixture");
    let image_path = temp.path().join("sample.png");
    image::RgbaImage::from_pixel(1, 1, image::Rgba([1, 2, 3, 255]))
        .save(&image_path)
        .expect("image fixture");
    let listener = TcpListener::bind("127.0.0.1:0").expect("controlled endpoint");
    listener.set_nonblocking(true).expect("bounded accept");
    let address = listener.local_addr().expect("endpoint address");
    let models = talos_config::model::builtin_models();
    let inferred_model = models
        .iter()
        .find(|model| {
            model.capabilities.image_input
                && model.capabilities.reasoning
                && model.output_limit.is_some()
                && models
                    .iter()
                    .filter(|candidate| candidate.id == model.id)
                    .count()
                    == 1
        })
        .expect("unique vision/reasoning catalog fixture");
    let inferred_id = format!("proxy/{}", inferred_model.id);
    let (expected_path, expected_model) = if variant {
        std::fs::write(
            config_dir.join("config.toml"),
            format!(
                r#"provider = "openai"
model = "o3"
variant = "high-reasoning"
[providers.openai]
protocol = "openai-responses"
base_url = "http://{address}/model-wire"
api_key = "test-key"
[providers.openai.models.o3.reasoning]
effort = "low"
replay = false
"#
            ),
        )
        .expect("gateway endpoint with catalog-scoped variant");
        ("/model-wire/responses", "o3")
    } else if inferred {
        std::fs::write(
            config_dir.join("config.toml"),
            format!(
                r#"provider = "fixture"
model = {inferred_id:?}
[providers.fixture]
protocol = "openai-responses"
base_url = "http://{address}/model-wire"
api_key = "test-key"
[providers.fixture.models.{inferred_id:?}]
"#,
            ),
        )
        .expect("inferred config without capability or limit overrides");
        ("/model-wire/responses", inferred_id.as_str())
    } else if catalog {
        std::fs::write(config_dir.join("config.toml"), "provider = \"neon\"\nmodel = \"gpt-5-2\"\n[providers.neon]\nbase_url = \"${NEON_AI_GATEWAY_BASE_URL}/v1\"\napi_key_env = \"NEON_AI_GATEWAY_TOKEN\"\n").expect("catalog-routed config without model protocol/endpoint overrides");
        ("/openai/v1/responses", "gpt-5-2")
    } else {
        std::fs::write(config_dir.join("config.toml"),
            "provider = \"fixture\"\nmodel = \"test-model\"\n[providers.fixture]\nprotocol = \"openai-chat\"\nbase_url = \"http://127.0.0.1:9/provider\"\napi_key = \"test-key\"\n[providers.fixture.models.test-model]\nbase_url = \"${TALOS_MODEL_ENDPOINT_TEST}/model-wire\"\nprotocol = \"openai-responses\"\nimage_input = true\n"
        ).expect("config");
        ("/model-wire/responses", "test-model")
    };
    if custom_reasoning {
        use std::io::Write;
        let mut config = std::fs::OpenOptions::new()
            .append(true)
            .open(config_dir.join("config.toml"))
            .expect("existing custom config");
        writeln!(config, "[providers.fixture.models.{inferred_id:?}.reasoning]\neffort = \"high\"\nreplay = false")
            .expect("explicit effort without capability override");
    }
    let config_before = std::fs::read(config_dir.join("config.toml")).expect("config bytes");
    let server = std::thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(25);
        let mut requests = Vec::new();
        while requests.len() < 2 {
            let mut socket = loop {
                match listener.accept() {
                    Ok((socket, _)) => break socket,
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                        assert!(
                            Instant::now() < deadline,
                            "Agent did not finish its two requests"
                        );
                        std::thread::sleep(Duration::from_millis(5));
                    }
                    Err(error) => panic!("accept: {error}"),
                }
            };
            requests.push(read_request_at(&mut socket, expected_path));
            let mut events = vec![serde_json::json!({"type": "response.created"})];
            if requests.len() == 1 {
                let item = serde_json::json!({
                    "id": "fc_read", "type": "function_call", "call_id": "call_read",
                    "name": "read", "arguments": "{\"path\":\"note.txt\"}",
                });
                events
                    .push(serde_json::json!({"type": "response.output_item.added", "item": item}));
                events.push(serde_json::json!({"type": "response.output_item.done", "item": item}));
            } else {
                events.push(serde_json::json!({"type": "response.output_text.delta", "delta": "RESPONSES-AGENT-COMPLETE"}));
            }
            events.push(serde_json::json!({"type": "response.completed", "response": {"usage": {"input_tokens": 10, "output_tokens": 2}}}));
            let body: String = events
                .iter()
                .map(|event| format!("data: {event}\n\n"))
                .collect();
            socket.write_all(format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()
            ).as_bytes()).expect("response");
        }
        requests
    });
    let mut child = Command::new(env!("CARGO_BIN_EXE_talos"))
        .args(["--print", "--no-context", "--workspace"])
        .arg(temp.path())
        .arg("--attach")
        .arg(&image_path)
        .arg("Read note.txt and describe the image")
        .current_dir(temp.path())
        .env("TALOS_MODEL_ENDPOINT_TEST", format!("http://{address}"))
        .env("NEON_AI_GATEWAY_BASE_URL", format!("http://{address}"))
        .env("NEON_AI_GATEWAY_TOKEN", "test-key")
        .env("HOME", temp.path())
        .env("USERPROFILE", temp.path())
        .env("NO_PROXY", "127.0.0.1,localhost")
        .env("no_proxy", "127.0.0.1,localhost")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("real talos binary");
    let deadline = Instant::now() + Duration::from_secs(30);
    while child.try_wait().expect("poll binary").is_none() {
        if Instant::now() >= deadline {
            child.kill().expect("terminate timed-out fixture");
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let output = child.wait_with_output().expect("binary output");
    assert!(
        output.status.success(),
        "stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("RESPONSES-AGENT-COMPLETE"),
        "stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let requests = server.join().expect("controlled endpoint finished");
    assert_eq!(
        std::fs::read(config_dir.join("config.toml")).expect("config bytes"),
        config_before
    );
    for request in &requests {
        assert_eq!(request["model"], expected_model);
        if variant {
            assert_eq!(
                request["reasoning"]["effort"], "high",
                "selected variant overrides explicit effort"
            );
        }
        if inferred {
            assert_eq!(
                request["max_output_tokens"],
                inferred_model.output_limit.expect("output")
            );
            if custom_reasoning {
                assert_eq!(request["reasoning"]["effort"], "high");
            } else {
                assert!(
                    request.get("reasoning").is_none(),
                    "capability alone must not invent a preset"
                );
            }
        }
        assert_eq!(request["store"], false);
        assert_eq!(request["stream"], true);
        assert!(request.get("previous_response_id").is_none());
        assert!(
            request["input"].to_string().contains("input_image"),
            "image continuation"
        );
    }
    assert!(
        requests[0]["tools"]
            .as_array()
            .expect("native tools")
            .iter()
            .any(|tool| tool["type"] == "function" && tool["name"] == "read")
    );
    assert!(
        requests[1]["input"]
            .as_array()
            .expect("input items")
            .iter()
            .any(|item| item["type"] == "function_call_output"
                && item["call_id"] == "call_read"
                && item["output"]
                    .as_str()
                    .is_some_and(|text| text.contains("RESPONSES-READ-RESULT")))
    );
}

#[test]
fn responses_tool_image_is_sent_once_through_real_agent() {
    let temp = tempfile::tempdir().expect("isolated home and workspace");
    let config_dir = temp.path().join(".talos");
    std::fs::create_dir(&config_dir).expect("config directory");
    std::fs::write(temp.path().join("note.txt"), "RESPONSES-READ-RESULT").expect("read fixture");
    let image_path = temp.path().join("sample.png");
    image::RgbaImage::from_pixel(1, 1, image::Rgba([1, 2, 3, 255]))
        .save(&image_path)
        .expect("image fixture");
    let listener = TcpListener::bind("127.0.0.1:0").expect("controlled endpoint");
    listener.set_nonblocking(true).expect("bounded accept");
    let address = listener.local_addr().expect("endpoint address");
    std::fs::write(config_dir.join("config.toml"), format!(
        "provider = \"fixture\"\nmodel = \"test-model\"\n[providers.fixture]\nprotocol = \"openai-chat\"\nbase_url = \"http://{address}\"\napi_key = \"test-key\"\n[providers.fixture.models.test-model]\nprotocol = \"openai-responses\"\nimage_input = true\n"
    )).expect("config");
    let server = std::thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(25);
        let mut requests = Vec::new();
        while requests.len() < 3 {
            let mut socket = loop {
                match listener.accept() {
                    Ok((socket, _)) => break socket,
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                        assert!(
                            Instant::now() < deadline,
                            "Agent did not finish its two requests"
                        );
                        std::thread::sleep(Duration::from_millis(5));
                    }
                    Err(error) => panic!("accept: {error}"),
                }
            };
            requests.push(read_request(&mut socket));
            let mut events = vec![serde_json::json!({"type": "response.created"})];
            if requests.len() <= 2 {
                let (name, path, id) = if requests.len() == 1 {
                    ("read_image", "sample.png", "call_image")
                } else {
                    ("read", "note.txt", "call_read")
                };
                let item = serde_json::json!({
                    "id": format!("fc_{id}"), "type": "function_call", "call_id": id,
                    "name": name, "arguments": serde_json::json!({"path":path}).to_string(),
                });
                events
                    .push(serde_json::json!({"type": "response.output_item.added", "item": item}));
                events.push(serde_json::json!({"type": "response.output_item.done", "item": item}));
            } else {
                events.push(serde_json::json!({"type": "response.output_text.delta", "delta": "RESPONSES-AGENT-COMPLETE"}));
            }
            events.push(serde_json::json!({"type": "response.completed", "response": {"usage": {"input_tokens": 10, "output_tokens": 2}}}));
            let body: String = events
                .iter()
                .map(|event| format!("data: {event}\n\n"))
                .collect();
            socket.write_all(format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()
            ).as_bytes()).expect("response");
        }
        requests
    });
    let mut child = Command::new(env!("CARGO_BIN_EXE_talos"))
        .args(["--print", "--no-context", "--workspace"])
        .arg(temp.path())
        .arg("Read note.txt and describe the image")
        .current_dir(temp.path())
        .env("HOME", temp.path())
        .env("USERPROFILE", temp.path())
        .env("NO_PROXY", "127.0.0.1,localhost")
        .env("no_proxy", "127.0.0.1,localhost")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("real talos binary");
    let deadline = Instant::now() + Duration::from_secs(30);
    while child.try_wait().expect("poll binary").is_none() {
        if Instant::now() >= deadline {
            child.kill().expect("terminate timed-out fixture");
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let output = child.wait_with_output().expect("binary output");
    assert!(
        output.status.success(),
        "stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("RESPONSES-AGENT-COMPLETE"),
        "stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let requests = server.join().expect("controlled endpoint finished");
    for request in &requests {
        assert_eq!(request["store"], false);
        assert_eq!(request["stream"], true);
        assert!(request.get("previous_response_id").is_none());
    }
    assert!(
        requests[0]["tools"]
            .as_array()
            .expect("native tools")
            .iter()
            .any(|tool| tool["type"] == "function" && tool["name"] == "read")
    );
    for (index, request) in requests.iter().enumerate() {
        assert_eq!(
            request["input"]
                .to_string()
                .matches("\"type\":\"input_image\"")
                .count(),
            usize::from(index == 1),
            "tool image must appear exactly once in the next request"
        );
        assert!(!request.to_string().contains("data:image") || index == 1);
    }
    assert!(
        requests[1]["input"]
            .as_array()
            .expect("Responses input items")
            .iter()
            .any(|item| item["type"] == "function_call_output" && item["call_id"] == "call_image")
    );
    assert!(
        requests[2]["input"]
            .as_array()
            .expect("Responses input items")
            .iter()
            .any(|item| {
                item["type"] == "function_call_output"
                    && item["call_id"] == "call_read"
                    && item["output"]
                        .as_str()
                        .is_some_and(|text| text.contains("RESPONSES-READ-RESULT"))
            })
    );
}

#[test]
fn responses_compat_tool_round_through_real_agent() {
    textual_tool_round_through_real_agent("compat");
}
#[test]
fn responses_strict_tool_round_through_real_agent() {
    textual_tool_round_through_real_agent("talos-strict");
}

fn textual_tool_round_through_real_agent(mode: &str) {
    let temp = tempfile::tempdir().expect("isolated home and workspace");
    let config_dir = temp.path().join(".talos");
    std::fs::create_dir(&config_dir).expect("config directory");
    std::fs::write(temp.path().join("note.txt"), "RESPONSES-READ-RESULT").expect("read fixture");
    let image_path = temp.path().join("sample.png");
    image::RgbaImage::from_pixel(1, 1, image::Rgba([1, 2, 3, 255]))
        .save(&image_path)
        .expect("image fixture");
    let listener = TcpListener::bind("127.0.0.1:0").expect("controlled endpoint");
    listener.set_nonblocking(true).expect("bounded accept");
    let address = listener.local_addr().expect("endpoint address");
    std::fs::write(config_dir.join("config.toml"), format!(
        "provider = \"fixture\"\nmodel = \"test-model\"\n[providers.fixture]\nprotocol = \"openai-chat\"\ntool_protocol = \"{mode}\"\nbase_url = \"http://{address}\"\napi_key = \"test-key\"\n[providers.fixture.models.test-model]\nprotocol = \"openai-responses\"\nimage_input = true\n"
    )).expect("config");
    let server = std::thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(25);
        let mut requests = Vec::new();
        while requests.len() < 2 {
            let mut socket = loop {
                match listener.accept() {
                    Ok((socket, _)) => break socket,
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                        assert!(
                            Instant::now() < deadline,
                            "Agent did not finish its two requests"
                        );
                        std::thread::sleep(Duration::from_millis(5));
                    }
                    Err(error) => panic!("accept: {error}"),
                }
            };
            requests.push(read_request(&mut socket));
            let mut events = vec![serde_json::json!({"type": "response.created"})];
            if requests.len() == 1 {
                let text = r#"<tool_call>{"id":"call_read","name":"read","args":{"path":"note.txt"}}</tool_call>"#;
                events.push(serde_json::json!({"type":"response.output_text.delta","delta":text}));
            } else {
                events.push(serde_json::json!({"type": "response.output_text.delta", "delta": "RESPONSES-AGENT-COMPLETE"}));
            }
            events.push(serde_json::json!({"type": "response.completed", "response": {"usage": {"input_tokens": 10, "output_tokens": 2}}}));
            let body: String = events
                .iter()
                .map(|event| format!("data: {event}\n\n"))
                .collect();
            socket.write_all(format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()
            ).as_bytes()).expect("response");
        }
        requests
    });
    let mut child = Command::new(env!("CARGO_BIN_EXE_talos"))
        .args(["--print", "--no-context", "--workspace"])
        .arg(temp.path())
        .arg("Read note.txt and describe the image")
        .current_dir(temp.path())
        .env("HOME", temp.path())
        .env("USERPROFILE", temp.path())
        .env("NO_PROXY", "127.0.0.1,localhost")
        .env("no_proxy", "127.0.0.1,localhost")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("real talos binary");
    let deadline = Instant::now() + Duration::from_secs(30);
    while child.try_wait().expect("poll binary").is_none() {
        if Instant::now() >= deadline {
            child.kill().expect("terminate timed-out fixture");
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let output = child.wait_with_output().expect("binary output");
    assert!(
        output.status.success(),
        "stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("RESPONSES-AGENT-COMPLETE"),
        "stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let requests = server.join().expect("controlled endpoint finished");
    for request in &requests {
        assert_eq!(request["store"], false);
        assert_eq!(request["stream"], true);
        assert!(request.get("previous_response_id").is_none());
    }
    assert!(requests[0]["tools"].as_array().is_none_or(Vec::is_empty));
    let replay = requests[1]["input"].to_string();
    assert!(replay.contains("<tool_result id=call_read"));
    assert!(replay.contains("RESPONSES-READ-RESULT"));
    assert!(!replay.contains("function_call_output"));
}

// Exercise the real permission prompt and the model-facing report. A read
// must use the original approval context without running the command again.
#[tokio::test]
async fn shell_utf8_preview_and_continuation_through_real_cli() {
    tokio::time::timeout(Duration::from_secs(60), shell_round())
        .await
        .expect("bounded REPL test");
}

async fn shell_round() {
    use serde_json::{Value, json};
    use tokio::io::{AsyncRead, AsyncReadExt, AsyncWriteExt};

    async fn until(stream: &mut (impl AsyncRead + Unpin), marker: &str) -> String {
        let mut bytes = Vec::new();
        let mut buf = [0; 4096];
        loop {
            let count = stream.read(&mut buf).await.expect("read REPL");
            assert!(count > 0 && bytes.len() < 65536, "missing {marker}");
            bytes.extend_from_slice(&buf[..count]);
            if bytes
                .windows(marker.len())
                .any(|part| part == marker.as_bytes())
            {
                return String::from_utf8(bytes).expect("UTF-8 REPL");
            }
        }
    }

    #[cfg(windows)]
    let (shell, source) = (
        "powershell",
        "[Console]::Write(((./a.cmd 2>&1|select -Last 6)*400000));[Console]::Error.Write('错误')",
    );
    #[cfg(not(windows))]
    let (shell, source) = ("bash", "printf x >> runs; cat source; printf '错误' >&2");
    let home = tempfile::tempdir().expect("isolated home");
    let work = home.path().join("workspace");
    let config = home.path().join(".talos");
    std::fs::create_dir(&work).expect("workspace");
    std::fs::create_dir(&config).expect("config");
    #[cfg(windows)]
    {
        // The marker belongs to the producer. A continuation must not launch it again.
        std::fs::write(work.join("x"), "中\r\n").expect("UTF-8 native input");
        std::fs::write(work.join("a.cmd"), b"@echo x>>runs\r\n@type x\r\n")
            .expect("native producer");
    }
    #[cfg(not(windows))]
    std::fs::write(work.join("source"), "中".repeat(400000)).expect("UTF-8 input");
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("loopback");
    let address = listener.local_addr().expect("endpoint");
    std::fs::write(
        config.join("config.toml"),
        format!(
            r#"provider = "fixture"
model = "test-model"
[providers.fixture]
protocol = "openai-chat"
base_url = "http://{address}/v1"
api_key = "test-key"
[auto]
enabled = false
"#
        ),
    )
    .expect("fixture provider");

    let mut command = tokio::process::Command::new(env!("CARGO_BIN_EXE_talos"));
    #[cfg(windows)]
    command.creation_flags(0x0000_0008); // DETACHED_PROCESS, no parent console.
    let mut cli = command
        .kill_on_drop(true)
        .args(["--repl", "--no-init", "--no-context", "--workspace"])
        .arg(&work)
        .current_dir(&work)
        .env_clear()
        .envs(
            [
                "PATH",
                "SystemRoot",
                "WINDIR",
                "COMSPEC",
                "PATHEXT",
                "TEMP",
                "TMP",
                "TMPDIR",
            ]
            .into_iter()
            .filter_map(|key| std::env::var_os(key).map(|value| (key, value))),
        )
        .env("HOME", home.path())
        .env("USERPROFILE", home.path())
        .env("XDG_CONFIG_HOME", home.path())
        .env("NO_PROXY", "127.0.0.1,localhost")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("real talos binary");
    let mut stdin = cli.stdin.take().expect("REPL input");
    let mut stdout = cli.stdout.take().expect("REPL output");
    let mut stderr = cli.stderr.take().expect("REPL approvals");
    until(&mut stdout, "> ").await;
    stdin.write_all(b"check UTF-8\n").await.expect("start turn");
    let mut expected = String::new();
    let mut offset = 0;
    let mut handle = Value::Null;
    async fn request(listener: &tokio::net::TcpListener) -> (TcpStream, Value) {
        let (socket, _) = listener.accept().await.expect("request");
        let (socket, request) = tokio::task::spawn_blocking(move || {
            let mut socket = socket.into_std().expect("request stream");
            let request = read_request_at(&mut socket, "/v1/chat/completions");
            (socket, request)
        })
        .await
        .expect("read model request");
        let last = request["messages"]
            .as_array()
            .expect("messages")
            .last()
            .expect("message")
            .clone();
        (socket, last)
    }

    fn answer(mut socket: TcpStream, round: usize, name: &str, args: Value) {
        let (delta, finish) = if name.is_empty() {
            (json!({"content":"I419-DONE"}), "stop")
        } else {
            (
                json!({"tool_calls":[{"index":0,"id":format!("call_{round}"),"type":"function",
                    "function":{"name":name,"arguments":args.to_string()}}]}),
                "tool_calls",
            )
        };
        let first = json!({"choices":[{"index":0,"delta":delta,"finish_reason":null}]});
        let last = json!({"choices":[{"index":0,"delta":{},"finish_reason":finish}]});
        let data = format!("data: {first}\n\ndata: {last}\n\ndata: [DONE]\n\n");
        socket
            .set_write_timeout(Some(Duration::from_secs(5)))
            .expect("reply deadline");
        write!(socket, "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{data}", data.len()).expect("model reply");
        drop(socket);
    }

    for round in 0..=5 {
        let (socket, last) = request(&listener).await;
        let (name, args) = if round == 0 {
            assert_eq!(last["role"], "user");
            #[cfg(windows)]
            let args = json!({"command": source, "native_output_encoding":"utf-8"});
            #[cfg(not(windows))]
            let args = json!({"command": source});
            (shell, args)
        } else {
            assert_eq!(last["role"], "tool");
            let text = last["content"].as_str().expect("tool result");
            assert!(
                text.len() <= 4000 && !text.contains(char::REPLACEMENT_CHARACTER),
                "{text}"
            );
            let (body, mut next) = if round == 5 {
                (text, Value::Null)
            } else {
                let (body, footer) = text
                    .rsplit_once("\n[This turn only: read_command_output ")
                    .expect("continuation");
                (
                    body,
                    serde_json::from_str(footer.strip_suffix(']').expect("footer end"))
                        .expect("read arguments"),
                )
            };
            if round == 1 {
                #[cfg(windows)]
                assert!(
                    body.starts_with("PowerShell (native exit: unknown) exit_code: 0\n"),
                    "{body}"
                );
                assert!(body.contains("stdout [151428 bytes lost during capture]:\n中"));
                assert!(body.contains("stderr:\n错误"));
                assert_eq!(next["offset"], 0);
                handle = next["output"].clone();
                assert!(handle.is_string());
            } else {
                let (header, page) = body.split_once('\n').expect("page header");
                if round == 2 {
                    assert!(page.starts_with(&format!("$ {source}\n")));
                    let label = "stdout (1200000 bytes):\n";
                    let start = page.find(label).expect("raw byte count") + label.len();
                    // Each 524288-byte half contains 174762 whole characters.
                    let half = "中".repeat(174762);
                    let attribution = if cfg!(windows) {
                        "PowerShell (native exit: unknown) "
                    } else {
                        ""
                    };
                    expected = format!(
                        "{}{half}\n[stdout truncated at 1048576 bytes] \
                             [151428 bytes lost during capture]\n{half}\n\nstderr (6 bytes):\n错误\n{attribution}[exit 0]",
                        &page[..start]
                    );
                }
                assert!(!page.is_empty());
                let end = offset + page.len();
                assert_eq!(
                    header,
                    format!(
                        "[Retained UTF-8 bytes {offset}..{end} of {}]",
                        expected.len()
                    )
                );
                assert_eq!(page, &expected[offset..end]);
                println!("I419 {shell} {header}");
                if round == 5 {
                    assert_eq!(end, expected.len());
                } else {
                    assert_eq!(next["output"], handle);
                    assert_eq!(next["offset"], end);
                    // Seek just before the gap, follow its next offset,
                    // then seek just before stderr for the last page.
                    offset = match round {
                        2 => expected.find("\n[stdout truncated").expect("gap") - 30,
                        3 => end,
                        _ => expected.find("\n\nstderr (6 bytes)").expect("tail") - 30,
                    };
                    next["offset"] = json!(offset);
                }
            }
            ("read_command_output", next)
        };
        if round == 5 {
            answer(socket, round, "", Value::Null);
        } else {
            answer(socket, round, name, args);
        }
        if round < 5 {
            let prompt = until(&mut stderr, "[3] Deny").await;
            assert!(
                prompt.contains(source) && !prompt.contains("$pipeline.Invoke"),
                "{prompt}"
            );
            #[cfg(windows)]
            assert!(
                prompt.contains("native_output_encoding") && prompt.contains("utf-8"),
                "{prompt}"
            );
            assert_eq!(
                prompt.contains("Read retained command output only"),
                round > 0
            );
            stdin.write_all(b"1\n").await.expect("approve once");
        }
    }
    until(&mut stdout, "I419-DONE\n> ").await;
    assert_eq!(
        std::fs::read(work.join("runs")).expect("execution marker"),
        if cfg!(windows) {
            &b"x\r\n"[..]
        } else {
            &b"x"[..]
        }
    );
    #[cfg(windows)]
    {
        // The first command is the exact #1557 example. The next producer
        // has no encoding settings. The last shares its stderr handle with
        // PowerShell, including C2 A9 (GBK 漏 or UTF-8 ©).
        const ORIGINAL: &str = r#"$env:PYTHONIOENCODING = 'utf-8'
$code = 'import sys; s=chr(20013)+chr(25991); print(s*2,flush=True); print(s*3,file=sys.stderr); sys.exit(0)'
python -B -S -c $code 2>&1 | Select-Object -Last 6"#;
        const SIMPLE: &str = "python -B -S once.py | Select-Object -Last 1";
        const DENIED: &str = "python -B -S denied.py";
        const LARGE: &str = "$env:PYTHONIOENCODING='gbk'; python -B -S big.py";
        std::fs::write(
            work.join("once.py"),
            r#"import sys
with open('markers','ab') as f: f.write(b'o')
print(sys.stdout.encoding, chr(20013)+chr(25991))
"#,
        )
        .expect("plain Python");
        std::fs::write(work.join("denied.py"), "open('forbidden','w').close()")
            .expect("denial fixture");
        std::fs::write(
            work.join("big.py"),
            r#"import sys
with open('markers','ab') as f: f.write(b'b')
sys.stdout.write('A'+chr(20013)*600000+'B')
sys.stderr.write(chr(28431))
"#,
        )
        .expect("long GBK text");
        stdin
            .write_all(b"check default text\n")
            .await
            .expect("second turn");
        let mut page = Value::Null;
        for round in 0..=5 {
            let (socket, last) = request(&listener).await;
            let text = last["content"].as_str().expect("text");
            if round == 0 {
                assert_eq!(last["role"], "user");
            } else {
                assert_eq!(last["role"], "tool");
                assert!(text.len() <= 4000 && !text.contains('�'), "{text}");
            }
            match round {
                0 => {}
                1 => {
                    assert!(
                        text.contains("\n中文中文\n") && text.contains("中文中文中文"),
                        "{text}"
                    );
                    assert!(
                        text.contains("NativeCommandError")
                            && text.contains("PowerShell (native exit: unknown) [exit 1]"),
                        "{text}"
                    );
                }
                2 => {
                    assert!(
                        text.contains("\nutf-8 中文\n")
                            && text.contains("PowerShell (native exit: unknown) [exit 0]"),
                        "{text}"
                    );
                }
                3 => {
                    assert!(text.contains("Permission denied"), "{text}");
                    assert!(!work.join("forbidden").exists());
                }
                4 => {
                    assert!(
                        text.starts_with("PowerShell (native exit: unknown) exit_code: 0\n"),
                        "{text}"
                    );
                    assert!(
                        text.contains("stdout [151428 bytes lost during capture]:\nA中"),
                        "{text}"
                    );
                    assert!(
                        text.contains("Same stderr, declared GBK]\n漏") && text.contains("\n©\n"),
                        "{text}"
                    );
                    let (_, footer) = text
                        .rsplit_once("\n[This turn only: read_command_output ")
                        .expect("GBK continuation");
                    page = serde_json::from_str(footer.strip_suffix(']').expect("end"))
                        .expect("page arguments");
                    assert_eq!(page["offset"], 0);
                }
                _ => {
                    assert!(
                        text.contains(&format!("\n$ {LARGE}\n"))
                            && text.contains("stdout (1200002 bytes):\nA中"),
                        "{text}"
                    );
                    answer(socket, round + 10, "", Value::Null);
                    break;
                }
            }
            let (source, scope) = match round {
                0 => (ORIGINAL, "private-utf-8"),
                1 => (SIMPLE, "private-utf-8:PYTHONIOENCODING=utf-8"),
                2 => (DENIED, "private-utf-8:PYTHONIOENCODING=utf-8"),
                _ => (LARGE, "private-gbk"),
            };
            if round == 4 {
                answer(socket, round + 10, "read_command_output", page.clone());
            } else {
                answer(socket, round + 10, shell, json!({"command":source}));
            }
            let prompt = until(&mut stderr, "[3] Deny").await;
            assert!(
                prompt.contains(source.lines().next().expect("source"))
                    && !prompt.contains("native_output_encoding")
                    && !prompt.contains("$pipeline.Invoke"),
                "{prompt}"
            );
            assert!(
                prompt.contains(&format!("powershell:{scope}:exact:")),
                "{prompt}"
            );
            assert_eq!(
                prompt.contains("Read retained command output only"),
                round == 4
            );
            stdin
                .write_all(if round == 2 { b"3\n" } else { b"1\n" })
                .await
                .expect("answer approval");
        }
        until(&mut stdout, "I419-DONE\n> ").await;
        assert_eq!(
            std::fs::read(work.join("markers")).expect("producer markers"),
            b"ob"
        );
        assert!(!work.join("forbidden").exists());
        println!(
            "I440 real CLI: #1557, unconfigured Python, denial, GBK preview and authorized continuation, two markers"
        );
    }
    // The line REPL waits for two console interrupts even after stdin EOF.
    cli.kill().await.expect("stop idle test REPL and reap it");
}
