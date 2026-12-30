use crate::mode_runners::session_handlers::handle_session_model;
use crate::session_transition::SessionTransition;
use crate::test_support::HOME_ENV_MUTEX;
use std::io;
use std::sync::{Arc, Mutex as StdMutex};
use talos_config::ProviderConfig;
use talos_plugin::HookRegistry;
use tracing_subscriber::fmt::MakeWriter;

#[test]
fn auto_review_report_distinguishes_model_decision_from_classifier_bypass() {
    let allowed = talos_agent::auto_resolver::AutoDecisionReport {
        outcome: "allow_once".into(),
        reason: "shell_command".into(),
        evaluator: "test".into(),
        request_digest: "sha256:test".into(),
    };
    assert_eq!(
        super::format_auto_review_report(&allowed),
        "Auto review: model allowed once — bounded read-only shell command\n"
    );

    let bypassed = talos_agent::auto_resolver::AutoDecisionReport {
        outcome: "human_required".into(),
        reason: "classifier_not_eligible".into(),
        evaluator: "test".into(),
        request_digest: "unavailable".into(),
    };
    assert_eq!(
        super::format_auto_review_report(&bypassed),
        "Auto review: model not consulted — request outside automatic review scope\n"
    );
}

#[derive(Clone, Default)]
struct DashboardLogBuffer(Arc<StdMutex<Vec<u8>>>);

#[test]
fn effectful_auto_allow_reports_the_decision_without_request_details() {
    for (reason, expected) in [
        (
            "prepared_command",
            "Git command with disclosed transitive effects",
        ),
        ("file_mutation", "file mutation"),
        ("builtin_network", "network request"),
        ("ordinary_invocation", "tool invocation"),
        ("future_assessment", "assessed request"),
    ] {
        let report = talos_agent::auto_resolver::AutoDecisionReport {
            outcome: "allow_once".into(),
            reason: reason.into(),
            evaluator: "private-provider-marker".into(),
            request_digest: "private-request-marker".into(),
        };
        let text = super::format_auto_review_report(&report);
        assert!(text.contains("model allowed once"), "{text}");
        assert!(text.contains(expected), "{text}");
        assert!(!text.contains("private-"), "{text}");
    }
}

#[test]
fn auto_review_failure_categories_are_visible_without_raw_errors() {
    for (reason, expected) in [
        ("review_timeout", "timed out"),
        ("review_dispatch_failed", "request failed"),
        ("review_stream_closed", "stream failed"),
        ("review_output_limit", "byte limit"),
        ("review_incomplete", "incomplete"),
    ] {
        let report = talos_agent::auto_resolver::AutoDecisionReport {
            outcome: "human_required".into(),
            reason: reason.into(),
            evaluator: "secret-marker".into(),
            request_digest: "sha256:test".into(),
        };
        let text = super::format_auto_review_report(&report);
        assert!(text.contains(expected));
        assert!(text.contains("human approval required"));
        assert!(!text.contains("secret-marker"));
    }
}

impl<'a> MakeWriter<'a> for DashboardLogBuffer {
    type Writer = DashboardLogWriter;

    fn make_writer(&'a self) -> Self::Writer {
        DashboardLogWriter(self.0.clone())
    }
}

struct DashboardLogWriter(Arc<StdMutex<Vec<u8>>>);

impl io::Write for DashboardLogWriter {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0
            .lock()
            .expect("dashboard log buffer lock")
            .extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Runs `f` with `HOME` redirected to a fresh temp directory, restoring
/// the original `HOME` afterward. Must be called under `HOME_ENV_MUTEX`
/// (shared crate-wide — see `crate::test_support` for why a private
/// per-module mutex is not sufficient).
async fn with_isolated_home<F, Fut, T>(f: F) -> T
where
    F: FnOnce() -> Fut,
    Fut: std::future::Future<Output = T>,
{
    let dir = tempfile::tempdir().expect("tempdir");
    let original = std::env::var("HOME").ok();
    unsafe { std::env::set_var("HOME", dir.path()) };
    let result = f().await;
    match original {
        Some(value) => unsafe { std::env::set_var("HOME", value) },
        None => unsafe { std::env::remove_var("HOME") },
    }
    result
}

#[test]
fn build_connect_picker_data_none_falls_back_without_blocking() {
    let config = Config::default();
    let data = build_connect_picker_data(&config);
    assert!(data.connected.len() + data.available.len() > 0);
}

#[tokio::test]
async fn handle_connect_with_credential_writes_new_provider_api_key_and_base_url() {
    let _lock = HOME_ENV_MUTEX.lock().await;
    let new_config = with_isolated_home(|| async {
        let (tx, mut rx) = mpsc::unbounded_channel::<UiOutput>();
        let config = Config::default();
        let cred = talos_conversation::CredentialResponseData {
            provider: "groq".to_string(),
            api_key: "gsk-secret".to_string(),
            model_id: None,
            connect_mode: true,
            base_url: Some("https://api.groq.com/openai/v1".to_string()),
        };

        let result = handle_connect_with_credential(&tx, &config, cred).await;
        drop(tx);
        while rx.recv().await.is_some() {}
        result
    })
    .await
    .expect("new provider connect must succeed");

    let groq = new_config
        .providers
        .get("groq")
        .expect("groq entry created");
    assert_eq!(groq.api_key.as_deref(), Some("gsk-secret"));
    assert_eq!(groq.api_key_env.as_deref(), Some("GROQ_API_KEY"));
    assert_eq!(
        groq.base_url.as_deref(),
        Some("https://api.groq.com/openai/v1")
    );
}

#[tokio::test]
async fn handle_connect_with_credential_preserves_unrelated_provider_fields() {
    let _lock = HOME_ENV_MUTEX.lock().await;
    let new_config = with_isolated_home(|| async {
        let (tx, mut rx) = mpsc::unbounded_channel::<UiOutput>();
        let mut config = Config::default();
        config.providers.insert(
            "groq".to_string(),
            ProviderConfig {
                base_url: Some("https://old.groq.example/v1".to_string()),
                models: std::collections::HashMap::from([(
                    "llama-3".to_string(),
                    talos_config::ModelConfig {
                        base_url: None,
                        context_limit: Some(999_000),
                        output_limit: None,
                        protocol: None,
                        reasoning: None,
                        reasoning_supported: None,
                        image_input: None,
                        azure_deployment: None,
                        azure_shape: None,
                    },
                )]),
                ..Default::default()
            },
        );
        // An unrelated provider that must remain completely untouched.
        config.providers.insert(
            "anthropic".to_string(),
            ProviderConfig {
                api_key: Some("sk-ant-untouched".to_string()),
                ..Default::default()
            },
        );
        config.save().expect("persist runtime baseline");

        let cred = talos_conversation::CredentialResponseData {
            provider: "groq".to_string(),
            api_key: "gsk-updated".to_string(),
            model_id: None,
            connect_mode: true,
            base_url: None, // user left it blank; resolved default was also None
        };

        let result = handle_connect_with_credential(&tx, &config, cred).await;
        drop(tx);
        while rx.recv().await.is_some() {}
        result
    })
    .await
    .expect("existing provider reconnect must succeed");

    let groq = new_config.providers.get("groq").expect("groq entry exists");
    assert_eq!(groq.api_key.as_deref(), Some("gsk-updated"));
    assert_eq!(
        groq.base_url.as_deref(),
        Some("https://old.groq.example/v1"),
        "existing base_url must be preserved when cred.base_url is None"
    );
    assert_eq!(
        groq.models.get("llama-3").and_then(|m| m.context_limit),
        Some(999_000),
        "existing model overrides must be preserved"
    );

    let anthropic = new_config
        .providers
        .get("anthropic")
        .expect("anthropic entry exists");
    assert_eq!(
        anthropic.api_key.as_deref(),
        Some("sk-ant-untouched"),
        "unrelated provider must not be touched by a groq connect"
    );
}

#[tokio::test]
async fn handle_connect_with_credential_updates_base_url_when_provided() {
    let _lock = HOME_ENV_MUTEX.lock().await;
    let new_config = with_isolated_home(|| async {
        let (tx, mut rx) = mpsc::unbounded_channel::<UiOutput>();
        let mut config = Config::default();
        config.providers.insert(
            "groq".to_string(),
            ProviderConfig {
                base_url: Some("https://old.groq.example/v1".to_string()),
                ..Default::default()
            },
        );
        config.save().expect("persist runtime baseline");

        let cred = talos_conversation::CredentialResponseData {
            provider: "groq".to_string(),
            api_key: "gsk-updated".to_string(),
            model_id: None,
            connect_mode: true,
            base_url: Some("https://new.groq.example/v1".to_string()),
        };

        let result = handle_connect_with_credential(&tx, &config, cred).await;
        drop(tx);
        while rx.recv().await.is_some() {}
        result
    })
    .await
    .expect("update must succeed");

    let groq = new_config
        .providers
        .get("groq")
        .expect("operation should succeed");
    assert_eq!(
        groq.base_url.as_deref(),
        Some("https://new.groq.example/v1"),
        "explicit user input must update the base_url"
    );
}

#[tokio::test]
async fn handle_connect_default_base_url_falls_back_to_builtin_provider_config() {
    let (tx, mut rx) = mpsc::unbounded_channel::<UiOutput>();
    let config = Config::default();

    // groq has an api_base_url in the models.toml [[providers]] section
    // (from BUILD_MODELS=1) AND a hardcoded base_url in builtin_provider_config.
    // Both return "https://api.groq.com/openai/v1".
    handle_connect(&tx, &config, "groq").await;
    drop(tx);

    let mut default_base_url = None;
    while let Some(output) = rx.recv().await {
        if let UiOutput::CredentialRequest(req) = output {
            default_base_url = req.default_base_url;
        }
    }

    assert_eq!(
        default_base_url.as_deref(),
        Some("https://api.groq.com/openai/v1")
    );
}

#[tokio::test]
async fn handle_connect_minimax_coding_plan_uses_anthropic_messages_endpoint() {
    let (tx, mut rx) = mpsc::unbounded_channel::<UiOutput>();
    let config = Config::default();

    handle_connect(&tx, &config, "minimax-coding-plan").await;
    drop(tx);

    let mut default_base_url = None;
    while let Some(output) = rx.recv().await {
        if let UiOutput::CredentialRequest(req) = output {
            default_base_url = req.default_base_url;
        }
    }

    assert_eq!(
        default_base_url.as_deref(),
        Some("https://api.minimax.io/anthropic/v1/messages")
    );
}

#[tokio::test]
async fn handle_connect_with_credential_sets_anthropic_protocol_for_minimax_endpoint() {
    let _lock = HOME_ENV_MUTEX.lock().await;
    let new_config = with_isolated_home(|| async {
        let (tx, mut rx) = mpsc::unbounded_channel::<UiOutput>();
        let config = Config::default();
        let cred = talos_conversation::CredentialResponseData {
            provider: "minimax-coding-plan".to_string(),
            api_key: "minimax-secret".to_string(),
            model_id: None,
            connect_mode: true,
            base_url: Some("https://api.minimax.io/anthropic/v1/messages".to_string()),
        };

        let result = handle_connect_with_credential(&tx, &config, cred).await;
        drop(tx);
        while rx.recv().await.is_some() {}
        result
    })
    .await
    .expect("minimax coding plan connect must succeed");

    let minimax = new_config
        .providers
        .get("minimax-coding-plan")
        .expect("minimax coding plan entry created");
    assert_eq!(
        minimax.protocol,
        talos_config::ProviderProtocol::AnthropicMessages
    );
    assert_eq!(
        minimax.base_url.as_deref(),
        Some("https://api.minimax.io/anthropic/v1/messages")
    );
}

#[tokio::test]
async fn handle_connect_already_authenticated_does_not_request_credential() {
    let (tx, mut rx) = mpsc::unbounded_channel::<UiOutput>();
    let mut config = Config::default();
    config.providers.insert(
        "groq".to_string(),
        ProviderConfig {
            api_key: Some("gsk-existing".to_string()),
            ..Default::default()
        },
    );

    handle_connect(&tx, &config, "groq").await;
    drop(tx);

    let mut saw_credential_request = false;
    while let Some(output) = rx.recv().await {
        if matches!(output, UiOutput::CredentialRequest(_)) {
            saw_credential_request = true;
        }
    }
    assert!(
        !saw_credential_request,
        "already-connected provider must not prompt for credentials again"
    );
}

use super::*;

#[test]
fn parse_dashboard_board_section_extracts_items() {
    let board = "# Board\n\n## Now\n\n| Item | State | Owner Doc | Gate |\n|---|---|---|---|\n| T57 Tool sweep | Active | [x](x.md) | Tests |\n\n## Blocked / Paused\n\n| Item | State | Owner Doc | Gate |\n|---|---|---|---|\n| T58 Dashboard review | Blocked | [x](x.md) | Security |\n\n## Next\n\n| Item | State | Owner Doc | Gate |\n|---|---|---|---|\n| T61 Rehearsal | Planned | [x](x.md) | Evidence |\n";

    assert_eq!(
        crate::dashboard_helpers::parse_dashboard_board_section(board, "Blocked / Paused"),
        vec![("T58 Dashboard review".to_string(), "Blocked".to_string())]
    );
    assert_eq!(
        crate::dashboard_helpers::parse_dashboard_board_section(board, "Next"),
        vec![("T61 Rehearsal".to_string(), "Planned".to_string())]
    );
}

#[test]
fn dashboard_startup_tracing_is_adr031_compliant_and_token_free() {
    let buffer = DashboardLogBuffer::default();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(buffer.clone())
        .without_time()
        .with_ansi(false)
        .finish();

    tracing::subscriber::with_default(subscriber, || {
        log_dashboard_started("http://127.0.0.1:61205/", true);
        log_dashboard_started("http://127.0.0.1:61206/", false);
    });

    let logs = String::from_utf8(buffer.0.lock().expect("dashboard log buffer lock").clone())
        .expect("dashboard logs are utf8");
    assert!(logs.contains("http://127.0.0.1:61205/"));
    assert!(logs.contains("http://127.0.0.1:61206/"));
    assert!(logs.contains("authentication_required=true"));
    assert!(!logs.contains("dashboard_token"));
    assert!(!logs.contains("Bearer"));
    assert!(!logs.contains("secret-token"));
}

#[test]
fn dashboard_failure_remains_an_error_tip() {
    assert!(matches!(
        dashboard_failure_tip("address in use"),
        UiOutput::Tip {
            kind: TipKind::Error,
            ref text
        } if text == "Dashboard failed to start: address in use"
    ));
}

/// Own a loopback endpoint and deterministically fail discovery without contacting
/// example hosts or assuming that a fixed local port is unused.
async fn spawn_failed_registration_discovery(
    base_path: &str,
) -> (String, tokio::task::JoinHandle<String>) {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind registration discovery fixture");
    let base_url = format!(
        "http://{}{base_path}",
        listener.local_addr().expect("fixture address")
    );
    let server = tokio::spawn(async move {
        tokio::time::timeout(std::time::Duration::from_secs(10), async move {
            let (mut socket, _) = listener.accept().await.expect("accept discovery request");
            let mut request = Vec::new();
            let mut chunk = [0u8; 1024];
            while !request.windows(4).any(|bytes| bytes == b"\r\n\r\n") {
                let count = socket.read(&mut chunk).await.expect("read discovery request");
                assert_ne!(count, 0, "discovery request must contain complete headers");
                request.extend_from_slice(&chunk[..count]);
                assert!(request.len() <= 8192, "discovery request header limit");
            }
            socket
                .write_all(b"HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
                .await
                .expect("write failed discovery response");
            String::from_utf8(request).expect("HTTP fixture request is UTF-8")
        })
        .await
        .expect("registration discovery fixture must finish within its bound")
    });
    (base_url, server)
}

async fn assert_failed_registration_discovery(
    server: tokio::task::JoinHandle<String>,
    models_path: &str,
    credential_header: &str,
) {
    let request = server
        .await
        .expect("registration discovery fixture must join");
    let (headers, body) = request.split_once("\r\n\r\n").expect("complete headers");
    assert_eq!(
        headers.lines().next(),
        Some(format!("GET {models_path} HTTP/1.1").as_str())
    );
    let (expected_name, expected_value) = credential_header.split_once(':').expect("header");
    assert!(headers.lines().skip(1).any(|line| {
        line.split_once(':').is_some_and(|(name, value)| {
            name.eq_ignore_ascii_case(expected_name)
                && value.trim_matches([' ', '\t']) == expected_value.trim_matches([' ', '\t'])
        })
    }));
    assert!(body.is_empty(), "model discovery GET must not send a body");
}

#[tokio::test]
async fn handle_register_custom_provider_openai_chat_succeeds() {
    let _lock = HOME_ENV_MUTEX.lock().await;
    let (base_url, server) = spawn_failed_registration_discovery("/v1").await;
    let new_config = with_isolated_home(|| async {
        let (tx, mut rx) = mpsc::unbounded_channel::<UiOutput>();
        let config = Config::default();
        let result = handle_register_custom_provider(
            &tx,
            &config,
            "my-gateway",
            "openai-chat",
            &base_url,
            "gw-secret-key",
        )
        .await;
        drop(tx);
        while rx.recv().await.is_some() {}
        result
    })
    .await
    .expect("registration must succeed");
    assert_failed_registration_discovery(
        server,
        "/v1/models",
        "authorization: Bearer gw-secret-key",
    )
    .await;

    let provider = new_config
        .providers
        .get("my-gateway")
        .expect("my-gateway entry created");
    assert_eq!(provider.api_key.as_deref(), Some("gw-secret-key"));
    assert_eq!(provider.api_key_env.as_deref(), Some("MY-GATEWAY_API_KEY"));
    assert!(
        provider.models.is_empty(),
        "failed discovery must not add models"
    );
    assert_eq!(provider.base_url.as_deref(), Some(base_url.as_str()));
}

#[tokio::test]
async fn handle_register_custom_provider_anthropic_messages_succeeds() {
    let _lock = HOME_ENV_MUTEX.lock().await;
    let (base_url, server) = spawn_failed_registration_discovery("/anthropic/v1").await;
    let new_config = with_isolated_home(|| async {
        let (tx, mut rx) = mpsc::unbounded_channel::<UiOutput>();
        let config = Config::default();
        let result = handle_register_custom_provider(
            &tx,
            &config,
            "anthropic-gw",
            "anthropic-messages",
            &base_url,
            "sk-ant-secret",
        )
        .await;
        drop(tx);
        while rx.recv().await.is_some() {}
        result
    })
    .await
    .expect("registration must succeed");
    assert_failed_registration_discovery(
        server,
        "/anthropic/v1/models",
        "x-api-key: sk-ant-secret",
    )
    .await;

    let provider = new_config
        .providers
        .get("anthropic-gw")
        .expect("anthropic-gw entry created");
    assert_eq!(provider.api_key.as_deref(), Some("sk-ant-secret"));
    assert!(
        provider.models.is_empty(),
        "failed discovery must not add models"
    );
    assert_eq!(
        provider.base_url.as_deref(),
        Some(format!("{base_url}/messages").as_str())
    );
}

#[tokio::test]
async fn handle_register_custom_provider_invalid_name_no_partial_write() {
    let _lock = HOME_ENV_MUTEX.lock().await;
    let result = with_isolated_home(|| async {
        let (tx, _rx) = mpsc::unbounded_channel::<UiOutput>();
        let config = Config::default();
        handle_register_custom_provider(
            &tx,
            &config,
            "Invalid_Name",
            "openai-chat",
            "https://api.example.com/v1",
            "key",
        )
        .await
    })
    .await;
    assert!(result.is_none(), "invalid name must return None");
}

#[tokio::test]
async fn handle_register_custom_provider_invalid_protocol_no_partial_write() {
    let _lock = HOME_ENV_MUTEX.lock().await;
    let result = with_isolated_home(|| async {
        let (tx, _rx) = mpsc::unbounded_channel::<UiOutput>();
        let config = Config::default();
        handle_register_custom_provider(
            &tx,
            &config,
            "valid-name",
            "custom-protocol",
            "https://api.example.com/v1",
            "key",
        )
        .await
    })
    .await;
    assert!(result.is_none(), "invalid protocol must return None");
}

#[tokio::test]
async fn handle_register_custom_provider_non_https_url_no_partial_write() {
    let _lock = HOME_ENV_MUTEX.lock().await;
    let result = with_isolated_home(|| async {
        let (tx, _rx) = mpsc::unbounded_channel::<UiOutput>();
        let config = Config::default();
        handle_register_custom_provider(
            &tx,
            &config,
            "valid-name",
            "openai-chat",
            "ftp://bad.example.com",
            "key",
        )
        .await
    })
    .await;
    assert!(result.is_none(), "non-HTTPS URL must return None");
}

#[tokio::test]
async fn handle_register_custom_provider_empty_key_no_partial_write() {
    let _lock = HOME_ENV_MUTEX.lock().await;
    let result = with_isolated_home(|| async {
        let (tx, _rx) = mpsc::unbounded_channel::<UiOutput>();
        let config = Config::default();
        handle_register_custom_provider(
            &tx,
            &config,
            "valid-name",
            "openai-chat",
            "https://api.example.com/v1",
            "   ",
        )
        .await
    })
    .await;
    assert!(result.is_none(), "empty key must return None");
}

#[tokio::test]
async fn handle_register_custom_provider_update_preserves_unrelated_providers() {
    let _lock = HOME_ENV_MUTEX.lock().await;
    let (base_url, server) = spawn_failed_registration_discovery("/v1").await;
    let new_config = with_isolated_home(|| async {
        let (tx, mut rx) = mpsc::unbounded_channel::<UiOutput>();
        let mut config = Config::default();
        config.providers.insert(
            "existing-gw".to_string(),
            ProviderConfig {
                api_key: Some("old-key".to_string()),
                base_url: Some("https://old.example.com/v1".to_string()),
                ..Default::default()
            },
        );
        config.providers.insert(
            "other-provider".to_string(),
            ProviderConfig {
                api_key: Some("other-key".to_string()),
                ..Default::default()
            },
        );
        config.save().expect("persist runtime baseline");
        let result = handle_register_custom_provider(
            &tx,
            &config,
            "existing-gw",
            "openai-chat",
            &base_url,
            "new-key",
        )
        .await;
        drop(tx);
        while rx.recv().await.is_some() {}
        result
    })
    .await
    .expect("update must succeed");
    assert_failed_registration_discovery(server, "/v1/models", "authorization: Bearer new-key")
        .await;

    let updated = new_config
        .providers
        .get("existing-gw")
        .expect("existing-gw still present");
    assert_eq!(updated.api_key.as_deref(), Some("new-key"));
    assert!(
        updated.models.is_empty(),
        "failed discovery must not add models"
    );
    assert_eq!(updated.base_url.as_deref(), Some(base_url.as_str()));

    let other = new_config
        .providers
        .get("other-provider")
        .expect("other-provider preserved");
    assert_eq!(other.api_key.as_deref(), Some("other-key"));
}

#[tokio::test]
async fn handle_register_custom_provider_loopback_http_allowed() {
    let _lock = HOME_ENV_MUTEX.lock().await;
    let (base_url, server) = spawn_failed_registration_discovery("/v1").await;
    let new_config = with_isolated_home(|| async {
        let (tx, mut rx) = mpsc::unbounded_channel::<UiOutput>();
        let config = Config::default();
        let result = handle_register_custom_provider(
            &tx,
            &config,
            "local-gw",
            "openai-chat",
            &base_url,
            "local-key",
        )
        .await;
        drop(tx);
        while rx.recv().await.is_some() {}
        result
    })
    .await
    .expect("loopback HTTP must succeed");
    assert_failed_registration_discovery(server, "/v1/models", "authorization: Bearer local-key")
        .await;

    let provider = new_config
        .providers
        .get("local-gw")
        .expect("local-gw entry created");
    assert!(
        provider.models.is_empty(),
        "failed discovery must not add models"
    );
    assert_eq!(provider.base_url.as_deref(), Some(base_url.as_str()));
}

/// R9 regression: when discovery succeeds, the discovered model IDs
/// MUST be persisted into the provider's `models` map atomically with
/// the provider entry, so that the /model picker can surface them
/// without a separate save round-trip. Verified end-to-end with a
/// mock HTTP server that returns an OpenAI-shaped /models response.
#[tokio::test]
async fn r9_discovered_models_persisted_atomically_with_provider() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("operation should succeed");
    let addr = listener.local_addr().expect("operation should succeed");
    let base_url = format!("http://{addr}/v1");

    let body = r#"{"data":[{"id":"gw-1"},{"id":"gw-2"},{"id":"gw-3"}]}"#;
    tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.expect("operation should succeed");
        let mut req_buf = [0u8; 4096];
        let _ = socket.read(&mut req_buf).await;
        let response = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        socket
            .write_all(response.as_bytes())
            .await
            .expect("operation should succeed");
        socket.flush().await.expect("operation should succeed");
    });

    let _lock = HOME_ENV_MUTEX.lock().await;
    let new_config = with_isolated_home(|| async {
        let (tx, mut rx) = mpsc::unbounded_channel::<UiOutput>();
        let config = Config::default();
        let result = handle_register_custom_provider(
            &tx,
            &config,
            "r9-gw",
            "openai-chat",
            &base_url,
            "r9-key",
        )
        .await;
        drop(tx);
        while rx.recv().await.is_some() {}
        result
    })
    .await
    .expect("R9 registration with mock discovery must succeed");

    let provider = new_config
        .providers
        .get("r9-gw")
        .expect("r9-gw provider entry must exist");

    // R9 invariant: all three discovered models must be in the models map.
    assert!(
        provider.models.contains_key("gw-1"),
        "gw-1 must be persisted, got: {:?}",
        provider.models.keys().collect::<Vec<_>>()
    );
    assert!(
        provider.models.contains_key("gw-2"),
        "gw-2 must be persisted, got: {:?}",
        provider.models.keys().collect::<Vec<_>>()
    );
    assert!(
        provider.models.contains_key("gw-3"),
        "gw-3 must be persisted, got: {:?}",
        provider.models.keys().collect::<Vec<_>>()
    );
}

/// R9 regression: discovery failure (e.g. network error) must NOT
/// prevent the provider entry from being saved. The two concerns are
/// decoupled — provider registration is authoritative, discovery is
/// best-effort.
#[tokio::test]
async fn r9_provider_saved_when_discovery_fails() {
    let _lock = HOME_ENV_MUTEX.lock().await;
    let new_config = with_isolated_home(|| async {
        let (tx, mut rx) = mpsc::unbounded_channel::<UiOutput>();
        let config = Config::default();
        // Use a routable-but-closed port so discovery fails fast.
        let result = handle_register_custom_provider(
            &tx,
            &config,
            "r9-fail-gw",
            "openai-chat",
            "http://127.0.0.1:1/v1",
            "r9-fail-key",
        )
        .await;
        drop(tx);
        while rx.recv().await.is_some() {}
        result
    })
    .await
    .expect("R9 registration must succeed even when discovery fails");

    let provider = new_config
        .providers
        .get("r9-fail-gw")
        .expect("provider entry must exist even if discovery failed");
    assert_eq!(provider.api_key.as_deref(), Some("r9-fail-key"));
    assert!(
        provider.models.is_empty(),
        "no models should be persisted when discovery failed"
    );
}

// ── P1 closeout tests: discovery → picker visibility → structured identity ──

/// Helper: spawn a mock HTTP server that responds to one request and
/// returns the given body with 200 OK.
async fn spawn_mock_models_server(body: String) -> String {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("operation should succeed");
    let addr = listener.local_addr().expect("operation should succeed");
    let url = format!("http://{addr}");

    tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.expect("operation should succeed");
        let mut req_buf = [0u8; 4096];
        let _ = socket.read(&mut req_buf).await;
        let response = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        let _ = socket.write_all(response.as_bytes()).await;
        let _ = socket.flush().await;
    });

    url
}

/// P1: After successful OpenAI-compatible discovery, discovered models
/// must appear in `config.all_models()` so the `/model` picker surfaces
/// them. This proves the "picker visibility" half of the closed loop.
#[tokio::test]
async fn p1_discovered_models_visible_in_all_models() {
    use talos_config::model::find_model_by_provider;

    let body = r#"{"data":[{"id":"p1-model-a"},{"id":"p1-model-b"}]}"#;
    let base_url = spawn_mock_models_server(body.to_string()).await;

    let _lock = HOME_ENV_MUTEX.lock().await;
    let new_config = with_isolated_home(|| async {
        let (tx, mut rx) = mpsc::unbounded_channel::<UiOutput>();
        let config = Config::default();
        let result = handle_register_custom_provider(
            &tx,
            &config,
            "p1-gw",
            "openai-chat",
            &format!("{base_url}/v1"),
            "p1-key",
        )
        .await;
        drop(tx);
        while rx.recv().await.is_some() {}
        result
    })
    .await
    .expect("P1 registration must succeed");

    let all = new_config.all_models();
    let found_a = find_model_by_provider(&all, "p1-gw", "p1-model-a");
    let found_b = find_model_by_provider(&all, "p1-gw", "p1-model-b");
    assert!(found_a.is_some(), "p1-model-a must appear in all_models()");
    assert!(found_b.is_some(), "p1-model-b must appear in all_models()");
}

/// P1: After successful Anthropic-compatible discovery (using the
/// Anthropic /models endpoint shape), discovered models must also appear
/// in `config.all_models()`.
#[tokio::test]
async fn p1_anthropic_discovery_models_visible_in_all_models() {
    use talos_config::model::find_model_by_provider;

    let body = r#"{"data":[{"id":"claude-p1-a"},{"id":"claude-p1-b"}]}"#;
    let base_url = spawn_mock_models_server(body.to_string()).await;

    let _lock = HOME_ENV_MUTEX.lock().await;
    let new_config = with_isolated_home(|| async {
        let (tx, mut rx) = mpsc::unbounded_channel::<UiOutput>();
        let config = Config::default();
        let result = handle_register_custom_provider(
            &tx,
            &config,
            "p1-anthropic-gw",
            "anthropic-messages",
            &format!("{base_url}/v1/messages"),
            "p1-anthropic-key",
        )
        .await;
        drop(tx);
        while rx.recv().await.is_some() {}
        result
    })
    .await
    .expect("P1 Anthropic registration must succeed");

    let all = new_config.all_models();
    assert!(
        find_model_by_provider(&all, "p1-anthropic-gw", "claude-p1-a").is_some(),
        "claude-p1-a must appear in all_models()"
    );
    assert!(
        find_model_by_provider(&all, "p1-anthropic-gw", "claude-p1-b").is_some(),
        "claude-p1-b must appear in all_models()"
    );
}

/// P1: No UI output message after discovery (success or failure) may
/// contain the API key. Collects all content blocks and scans for the
/// key string.
#[tokio::test]
async fn p1_credential_redaction_in_discovery_messages() {
    let body = r#"{"data":[{"id":"redact-model"}]}"#;
    let base_url = spawn_mock_models_server(body.to_string()).await;
    let secret = "super-secret-key-12345";

    let _lock = HOME_ENV_MUTEX.lock().await;
    let _new_config = with_isolated_home(|| async {
        let (tx, mut rx) = mpsc::unbounded_channel::<UiOutput>();
        let config = Config::default();
        let _ = handle_register_custom_provider(
            &tx,
            &config,
            "redact-gw",
            "openai-chat",
            &format!("{base_url}/v1"),
            secret,
        )
        .await;
        drop(tx);

        let mut messages = Vec::new();
        while let Some(output) = rx.recv().await {
            if let UiOutput::Content(talos_conversation::ContentOutput::Block { text, .. }) = output
            {
                messages.push(text);
            }
        }

        for msg in &messages {
            assert!(
                !msg.contains(secret),
                "API key must not appear in UI output: found in '{msg}'"
            );
        }
    })
    .await;
}

/// P1: Model IDs containing `/` or `@` must be preserved exactly in
/// config. They are panel data, not command syntax.
#[tokio::test]
async fn p1_structured_identity_for_slash_and_at_model_ids() {
    use talos_config::model::find_model_by_provider;

    let body = r#"{"data":[{"id":"org/model-v1"},{"id":"model@variant"}]}"#;
    let base_url = spawn_mock_models_server(body.to_string()).await;

    let _lock = HOME_ENV_MUTEX.lock().await;
    let new_config = with_isolated_home(|| async {
        let (tx, mut rx) = mpsc::unbounded_channel::<UiOutput>();
        let config = Config::default();
        let result = handle_register_custom_provider(
            &tx,
            &config,
            "struct-gw",
            "openai-chat",
            &format!("{base_url}/v1"),
            "struct-key",
        )
        .await;
        drop(tx);
        while rx.recv().await.is_some() {}
        result
    })
    .await
    .expect("registration with structured IDs must succeed");

    let all = new_config.all_models();
    assert!(
        find_model_by_provider(&all, "struct-gw", "org/model-v1").is_some(),
        "model ID with '/' must be preserved exactly"
    );
    assert!(
        find_model_by_provider(&all, "struct-gw", "model@variant").is_some(),
        "model ID with '@' must be preserved exactly"
    );
}

/// P1: Updating an existing provider must preserve manually-added models
/// that were not part of the discovery response. This proves the
/// "duplicate provider update" acceptance.
#[tokio::test]
async fn p1_update_preserves_unrelated_models() {
    let body = r#"{"data":[{"id":"discovered-1"}]}"#;
    let base_url = spawn_mock_models_server(body.to_string()).await;

    let _lock = HOME_ENV_MUTEX.lock().await;
    let new_config = with_isolated_home(|| async {
        // First: register with a manually-added model.
        let (tx, mut rx) = mpsc::unbounded_channel::<UiOutput>();
        let mut config = Config::default();
        config.providers.insert(
            "update-gw".to_string(),
            ProviderConfig {
                protocol: talos_config::ProviderProtocol::OpenAIChat,
                base_url: Some(format!("{base_url}/v1")),
                api_key: Some("old-key".to_string()),
                ..Default::default()
            },
        );
        config
            .providers
            .get_mut("update-gw")
            .expect("operation should succeed")
            .models
            .insert("manual-model".to_string(), Default::default());
        config.save().expect("persist manual model");

        // Second: re-register (update) the same provider with discovery.
        let result = handle_register_custom_provider(
            &tx,
            &config,
            "update-gw",
            "openai-chat",
            &format!("{base_url}/v1"),
            "new-key",
        )
        .await;
        drop(tx);
        while rx.recv().await.is_some() {}
        result
    })
    .await
    .expect("update must succeed");

    let provider = new_config
        .providers
        .get("update-gw")
        .expect("provider must exist");
    assert!(
        provider.models.contains_key("manual-model"),
        "manually-added model must be preserved after update"
    );
    assert!(
        provider.models.contains_key("discovered-1"),
        "discovered model must also be present"
    );
    assert_eq!(
        provider.api_key.as_deref(),
        Some("new-key"),
        "API key must be updated"
    );
}

/// P1: After discovery failure, the user can manually add a model to
/// the provider's config, and it will appear in `all_models()` — proving
/// the manual fallback path is usable.
#[tokio::test]
async fn p1_manual_fallback_after_discovery_failure() {
    use talos_config::model::find_model_by_provider;

    let _lock = HOME_ENV_MUTEX.lock().await;
    let new_config = with_isolated_home(|| async {
        let (tx, mut rx) = mpsc::unbounded_channel::<UiOutput>();
        let config = Config::default();
        let result = handle_register_custom_provider(
            &tx,
            &config,
            "fallback-gw",
            "openai-chat",
            "http://127.0.0.1:1/v1",
            "fallback-key",
        )
        .await;
        drop(tx);
        while rx.recv().await.is_some() {}
        result
    })
    .await
    .expect("registration must succeed even when discovery fails");

    // Simulate the user manually adding a model ID.
    let mut config = new_config;
    config
        .providers
        .get_mut("fallback-gw")
        .expect("operation should succeed")
        .models
        .insert("manually-entered-model".to_string(), Default::default());

    let all = config.all_models();
    assert!(
        find_model_by_provider(&all, "fallback-gw", "manually-entered-model").is_some(),
        "manually entered model must appear in all_models()"
    );
}

/// P1: After discovery, selecting a discovered model via the existing
/// `Config::set_active_model` path (which the model lifecycle uses)
/// produces the correct `(provider, model_id)` active identity. This
/// proves the "selection → activation" half of the closed loop at the
/// data level — the actual session rebuild is handled by the existing
/// model lifecycle code already tested in model_lifecycle.rs.
#[tokio::test]
async fn p1_selecting_discovered_model_sets_active_identity() {
    use talos_config::model::find_model_by_provider;

    let body = r#"{"data":[{"id":"select-me"}]}"#;
    let base_url = spawn_mock_models_server(body.to_string()).await;

    let _lock = HOME_ENV_MUTEX.lock().await;
    let mut new_config = with_isolated_home(|| async {
        let (tx, mut rx) = mpsc::unbounded_channel::<UiOutput>();
        let config = Config::default();
        let result = handle_register_custom_provider(
            &tx,
            &config,
            "select-gw",
            "openai-chat",
            &format!("{base_url}/v1"),
            "select-key",
        )
        .await;
        drop(tx);
        while rx.recv().await.is_some() {}
        result
    })
    .await
    .expect("registration must succeed");

    // Verify the discovered model is in all_models (picker would show it).
    let all = new_config.all_models();
    let found = find_model_by_provider(&all, "select-gw", "select-me")
        .expect("discovered model must be in all_models");
    assert_eq!(found.provider, "select-gw");
    assert_eq!(found.id, "select-me");

    // Verify that set_active_model with the provider-qualified form
    // resolves correctly (this is what handle_session_model does when
    // provider_hint is Some).
    assert!(
        new_config.set_active_model("select-gw/select-me").is_ok(),
        "provider-qualified form must resolve the discovered model"
    );
    assert_eq!(new_config.model, "select-me");
    assert_eq!(new_config.provider, "select-gw");
}

/// P1-fix: provider_hint disambiguates cross-provider duplicate model
/// IDs. Two providers have a model named "shared-model". Without
/// provider_hint, set_active_model errors. With provider_hint, it
/// resolves to the correct provider.
#[test]
fn p1fix_provider_hint_disambiguates_cross_provider_duplicates() {
    let mut config = Config::default();
    config.providers.insert(
        "provider-a".to_string(),
        ProviderConfig {
            api_key: Some("key-a".to_string()),
            ..Default::default()
        },
    );
    config
        .providers
        .get_mut("provider-a")
        .expect("operation should succeed")
        .models
        .insert("shared-model".to_string(), Default::default());

    config.providers.insert(
        "provider-b".to_string(),
        ProviderConfig {
            api_key: Some("key-b".to_string()),
            ..Default::default()
        },
    );
    config
        .providers
        .get_mut("provider-b")
        .expect("operation should succeed")
        .models
        .insert("shared-model".to_string(), Default::default());

    // Without hint: ambiguity error
    let result = config.set_active_model("shared-model");
    assert!(result.is_err(), "bare model_id must fail on duplicates");

    // With hint: resolves to the correct provider
    let result = config.set_active_model("provider-b/shared-model");
    assert!(result.is_ok(), "provider-qualified form must resolve");
    assert_eq!(config.provider, "provider-b");
    assert_eq!(config.model, "shared-model");
}

/// P1-fix: handle_session_model with provider_hint resolves the
/// discovered model through the lifecycle path. This test verifies
/// the data-level resolution: provider_hint causes
/// Config::set_active_model to receive `provider/model_id` form.
/// The actual session rebuild (spawned actor, channels) is tested in
/// model_lifecycle.rs tests with MockProvider.
#[test]
fn p1fix_provider_hint_flows_to_set_active_model() {
    let mut config = Config::default();
    config.providers.insert(
        "p1fix-gw".to_string(),
        ProviderConfig {
            api_key: Some("p1fix-key".to_string()),
            ..Default::default()
        },
    );
    config
        .providers
        .get_mut("p1fix-gw")
        .expect("operation should succeed")
        .models
        .insert("p1fix-model".to_string(), Default::default());

    // Simulate what handle_session_model does with provider_hint:
    let parsed_model_id = "p1fix-model";
    let provider_hint = Some("p1fix-gw".to_string());
    let resolve_id = match &provider_hint {
        Some(p) if !p.is_empty() => format!("{p}/{parsed_model_id}"),
        _ => parsed_model_id.to_string(),
    };

    assert!(config.set_active_model(&resolve_id).is_ok());
    assert_eq!(config.provider, "p1fix-gw");
    assert_eq!(config.model, "p1fix-model");
}

/// P1-fix: when handle_session_model receives an unknown model (with
/// provider_hint), set_active_model errors, the function returns None,
/// and the caller must not update config_for_handler. This test
/// verifies the set_active_model failure path directly.
#[test]
fn p1fix_activation_failure_preserves_old_config() {
    let mut config = Config {
        model: "original-model".to_string(),
        provider: "original-provider".to_string(),
        ..Default::default()
    };
    config.providers.insert(
        "original-provider".to_string(),
        ProviderConfig {
            api_key: Some("orig-key".to_string()),
            ..Default::default()
        },
    );

    let original_model = config.model.clone();
    let original_provider = config.provider.clone();

    // Simulate handle_session_model with a nonexistent model + hint:
    let result = config.set_active_model("nonexistent-provider/nonexistent-model");
    assert!(result.is_err(), "unknown model must fail");
    assert_eq!(config.model, original_model, "old model must be unchanged");
    assert_eq!(
        config.provider, original_provider,
        "old provider must be unchanged"
    );
}

/// P1-fix3: real handle_session_model integration — success path.
/// Verifies that:
/// - rebuild_session_for_model is called (bridge_rx_update_tx receives
///   exactly one update with a new session).
/// - handle_session_model returns Some(config) with the new model.
/// - The config reflects the switched model/provider.
#[tokio::test]
async fn p1fix3_handle_session_model_success_rebuilds_once() {
    use std::sync::Arc;
    use talos_config::ProviderProtocol;

    struct SuccessResult {
        new_config: Config,
        bridge_update_ok: bool,
        bridge_second_err: bool,
        budget: talos_core::message::ContextBudget,
    }

    let _lock = HOME_ENV_MUTEX.lock().await;
    let mut budgets = Vec::new();
    // Leave room for registered tool-schema growth plus the 8k output reserve.
    // The second switch derives its pressure boundary from the measured request.
    for (context_limit, output_limit) in [(64_000, 1024), (40_000, 1024), (40_000, 8192)] {
        let result = with_isolated_home(|| async {
        let workspace = tempfile::tempdir().expect("operation should succeed");
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("loopback");
        let endpoint = format!("http://{}", listener.local_addr().expect("address"));
        let server = tokio::spawn(async move {
            tokio::time::timeout(std::time::Duration::from_secs(20), async {
                let mut requests = Vec::new();
                for _ in 0..2 {
                    let (mut socket, _) = listener.accept().await.expect("accept");
                    let mut bytes = Vec::new();
                    let mut chunk = [0; 4096];
                    loop {
                        let count = socket.read(&mut chunk).await.expect("request read");
                        assert_ne!(count, 0);
                        bytes.extend_from_slice(&chunk[..count]);
                        assert!(bytes.len() < 512 * 1024);
                        if let Some(end) = bytes.windows(4).position(|part| part == b"\r\n\r\n") {
                            let length: usize = std::str::from_utf8(&bytes[..end]).expect("headers").lines().find_map(|line| {
                                let (name, value) = line.split_once(':')?;
                                name.eq_ignore_ascii_case("content-length").then(|| value.trim().parse().expect("length"))
                            }).expect("content length");
                            if bytes.len() >= end + 4 + length {
                                requests.push(serde_json::from_slice::<serde_json::Value>(&bytes[end + 4..end + 4 + length]).expect("body"));
                                break;
                            }
                        }
                    }
                    let events = "data: {\"choices\":[{\"index\":0,\"delta\":{\"content\":\"ok\"},\"finish_reason\":null}]}\n\ndata: {\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"stop\"}]}\n\ndata: [DONE]\n\n";
                    socket.write_all(format!("HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{events}", events.len()).as_bytes()).await.expect("response");
                }
                requests
            }).await.expect("server deadline")
        });

        let mut config = Config {
            model: "original-model".to_string(),
            provider: "original-gw".to_string(),
            ..Default::default()
        };
        config.providers.insert(
            "original-gw".to_string(),
            ProviderConfig {
                protocol: ProviderProtocol::OpenAIChat,
                base_url: Some(endpoint.clone()),
                api_key: Some("orig-key".to_string()),
                ..Default::default()
            },
        );
        config.providers.insert(
            "target-gw".to_string(),
            ProviderConfig {
                protocol: ProviderProtocol::OpenAIChat,
                base_url: Some(endpoint.clone()),
                api_key: Some("target-key".to_string()),
                ..Default::default()
            },
        );
        config
            .providers
            .get_mut("target-gw")
            .expect("operation should succeed")
            .models
            .insert("target-model".to_string(), talos_config::ModelConfig {
                context_limit: Some(context_limit), output_limit: Some(output_limit),
                ..Default::default()
            });
        config.save().expect("persist runtime baseline");

        let (ui_tx, mut ui_rx) = mpsc::unbounded_channel::<UiOutput>();
        let hooks = Arc::new(HookRegistry::new());
        let session_manager =
            talos_session::SessionManager::with_dir(workspace.path().join("sessions"));
        let session = session_manager
            .create_session("p1fix3-success", "test-ws")
            .expect("operation should succeed");
        let (session_watch_tx, session_watch_rx) = tokio::sync::watch::channel(session.clone());
        let (sq_tx, mut sq_rx) = mpsc::channel::<talos_core::session::SessionOp>(4);
        let (sq_tx_watch_tx, sq_rx_watch) = tokio::sync::watch::channel(sq_tx.clone());
        let (bridge_tx, mut bridge_rx) = mpsc::unbounded_channel::<(
            talos_session::Session,
            mpsc::UnboundedReceiver<talos_core::session::SessionEvent>,
        )>();
        let old_actor_join = tokio::spawn(async move {
            while let Some(operation) = sq_rx.recv().await {
                if matches!(operation, talos_core::session::SessionOp::Shutdown) {
                    break;
                }
            }
        });
        let scheduler_cancel = tokio_util::sync::CancellationToken::new();
        let scheduler_token = scheduler_cancel.clone();
        let scheduler_join = tokio::spawn(async move {
            scheduler_token.cancelled().await;
        });
        let mut transition_owner =
            SessionTransition::new(sq_tx, session.clone()).expect("operation should succeed");
        transition_owner
            .attach_active_runtime(old_actor_join, scheduler_cancel, scheduler_join)
            .expect("operation should succeed");
        let transition = Arc::new(tokio::sync::Mutex::new(transition_owner));
        let approval_handler = Arc::new(TuiApprovalHandler::new(
            ui_tx.clone(),
            workspace.path().to_path_buf(),
        ));
        let runtime_builder = TuiRuntimeBuilder::new(
            hooks,
            workspace.path().to_path_buf(),
            session_manager.clone(),
            approval_handler,
            Vec::new(),
            false,
            false,
        );

        let model_result = tokio::time::timeout(
            std::time::Duration::from_secs(5),
            handle_session_model(
                &transition,
                &ui_tx,
                &config,
                &runtime_builder,
                &session_watch_tx,
                &sq_tx_watch_tx,
                &bridge_tx,
                &session_watch_rx,
                "target-model".to_string(),
                Some("target-gw".to_string()),
            ),
        )
        .await
        .expect("production-equivalent model switch must not hang");

        let new_config = model_result.unwrap_or_else(|| {
            let mut errors = Vec::new();
            while let Ok(output) = ui_rx.try_recv() {
                if let UiOutput::Content(ContentOutput::Block { text, .. }) = output {
                    errors.push(text);
                }
            }
            panic!("model switch to mock must succeed: {errors:?}");
        });
        let (_, mut events) = bridge_rx.try_recv().expect("rebuilt Actor event receiver");
        let bridge_update_ok = true;
        let current_sq = sq_rx_watch.borrow().clone();
        current_sq.send(talos_core::session::SessionOp::Submit {
            message: "verify switched model budget".into(),
        }).await.expect("submit to rebuilt Actor");
        let mut budget = None;
        let mut completed = false;
        tokio::time::timeout(std::time::Duration::from_secs(10), async {
            while let Some(event) = events.recv().await {
                if let talos_core::session::SessionEvent::TurnEvent { payload, .. } = event {
                    match payload {
                        talos_core::session::TurnEventPayload::Progress { event: talos_core::message::AgentEvent::ContextBudget { budget: measured } } => {
                            budget = Some(measured);
                        }
                        talos_core::session::TurnEventPayload::Completed { status } => {
                            assert!(matches!(status, talos_core::session::TurnCompletionStatus::Success { .. }), "{status:?}");
                            completed = true;
                            break;
                        }
                        _ => {}
                    }
                }
            }
        }).await.expect("switched Actor completes");
        assert!(completed);
        // Switch again in the same persisted session, through the same production
        // handler, and verify the prior completed turn survives reconstruction.
        let prior_id = session_watch_rx.borrow().id;
        let prior_messages = session_watch_rx.borrow().read_messages().expect("prior history");
        assert!(prior_messages.iter().any(|message| matches!(message, talos_core::message::Message::User { content } if content == "verify switched model budget")));
        let mut next_config = new_config.clone();
        let next_limit = if context_limit == 64_000 {
            budget.expect("first request cost").estimated_tokens * 10 / 9
        } else { 64_000 };
        next_config.providers.get_mut("target-gw").expect("provider").models.insert(
            "next-model".into(), talos_config::ModelConfig {
                context_limit: Some(next_limit), output_limit: Some(output_limit),
                ..Default::default()
            });
        next_config.save().expect("persist next model");
        let switched = tokio::time::timeout(std::time::Duration::from_secs(5), handle_session_model(
            &transition, &ui_tx, &next_config, &runtime_builder, &session_watch_tx,
            &sq_tx_watch_tx, &bridge_tx, &session_watch_rx,
            "next-model".into(), Some("target-gw".into()),
        )).await.expect("second switch deadline").expect("second switch succeeds");
        assert_eq!(switched.model, "next-model");
        assert_eq!(session_watch_rx.borrow().id, prior_id);
        let after_messages = session_watch_rx.borrow().read_messages().expect("restored history");
        assert_eq!(&after_messages[..prior_messages.len()], prior_messages.as_slice(), "switch preserves authoritative prefix");
        let (_, mut next_events) = bridge_rx.try_recv().expect("second rebuilt route");
        let next_sq = sq_rx_watch.borrow().clone();
        next_sq.send(talos_core::session::SessionOp::Submit {
            message: "continue after second switch".into(),
        }).await.expect("second submit");
        let mut next_budget = None;
        let mut next_completed = false;
        tokio::time::timeout(std::time::Duration::from_secs(10), async {
            while let Some(event) = next_events.recv().await {
                if let talos_core::session::SessionEvent::TurnEvent { payload, .. } = event {
                    match payload {
                        talos_core::session::TurnEventPayload::Progress { event: talos_core::message::AgentEvent::ContextBudget { budget } } => next_budget = Some(budget),
                        talos_core::session::TurnEventPayload::Completed { status } => {
                            assert!(matches!(status, talos_core::session::TurnCompletionStatus::Success { .. }), "{status:?}");
                            next_completed = true;
                            break;
                        }
                        _ => {}
                    }
                }
            }
        }).await.expect("second turn deadline");
        assert!(next_completed);
        assert_eq!(next_budget.expect("second actual request budget").limit, Some(next_limit));
        {
            let requests = server.await.expect("server joined");
            let pressure = |request: &serde_json::Value| request["messages"].to_string().contains("context_pressure");
            assert!(!pressure(&requests[0]), "baseline capacity={context_limit}, output={output_limit}, budget={budget:?}");
            assert_eq!(pressure(&requests[1]), context_limit == 64_000, "pressure follows switched capacity: {next_limit}, first={budget:?}, second={next_budget:?}");
            let tools = requests[0]["tools"].as_array().expect("wire tool definitions");
            for name in ["compact_context", "history_search"] {
                assert_eq!(tools.iter().filter(|tool| tool["function"]["name"] == name).count(), 1);
            }
            assert_eq!(requests[0]["tools"], requests[1]["tools"], "pressure does not change registered tool definitions");
        }
        transition.lock().await.shutdown().await.expect("shutdown");
        let budget = budget.expect("real request budget event");
        assert_eq!(budget.limit, Some(context_limit));
        assert!(budget.estimated_tokens < context_limit);

        let bridge_second_err = bridge_rx.try_recv().is_err();

        SuccessResult {
            new_config,
            bridge_update_ok,
            bridge_second_err,
            budget,
        }
    })
    .await;

        assert_eq!(result.new_config.model, "target-model");
        assert_eq!(result.new_config.provider, "target-gw");
        assert!(
            result.bridge_update_ok,
            "bridge_rx_update_tx must receive exactly one update after successful rebuild"
        );
        assert!(
            result.bridge_second_err,
            "bridge_rx_update_tx must receive exactly ONE update, not more"
        );
        budgets.push(result.budget);
    }
    // The production switch resolves the new model's context and output policy,
    // rebuilds the Actor/registered tools, then measures an actual admitted turn.
    assert_eq!(budgets[0].limit, Some(64_000));
    assert_eq!(budgets[1].limit, Some(40_000));
    assert_eq!(budgets[2].limit, Some(40_000));
    assert!(
        budgets[2].estimated_tokens > budgets[1].estimated_tokens + 6000,
        "larger output reservation must reduce available request capacity: {budgets:?}"
    );
}

/// P1-fix3: real handle_session_model integration — failure path.
/// When the model is unknown, handle_session_model must return None
/// and NOT send any bridge_rx_update or change the session/config.
#[tokio::test]
async fn p1fix3_handle_session_model_failure_no_rebuild() {
    use std::sync::Arc;
    use talos_config::ProviderProtocol;

    struct FailResult {
        is_none: bool,
        bridge_no_update: bool,
        old_model: String,
        old_provider: String,
        old_session_id: uuid::Uuid,
        watched_session_id: uuid::Uuid,
        generation_before: u64,
        generation_after: u64,
        persisted_unchanged: bool,
    }

    let _lock = HOME_ENV_MUTEX.lock().await;
    for invalid_endpoint in [false, true] {
        let result = with_isolated_home(|| async {
            let workspace = tempfile::tempdir().expect("operation should succeed");
            let mut config = Config {
                model: "original-model".to_string(),
                provider: "original-gw".to_string(),
                ..Default::default()
            };
            config.providers.insert(
                "original-gw".to_string(),
                ProviderConfig {
                    protocol: ProviderProtocol::OpenAIChat,
                    base_url: Some("https://mock.example.com/v1".to_string()),
                    api_key: Some("orig-key".to_string()),
                    ..Default::default()
                },
            );

            config
                .providers
                .get_mut("original-gw")
                .expect("provider")
                .models
                .insert(
                    "invalid-endpoint-model".into(),
                    talos_config::ModelConfig {
                        base_url: Some("wss://model.test/realtime".into()),
                        protocol: Some(ProviderProtocol::OpenAIResponses),
                        ..Default::default()
                    },
                );
            config.save().expect("persist old config");
            let persisted_before =
                std::fs::read(Config::default_path()).expect("old persisted config");
            let (ui_tx, _ui_rx) = mpsc::unbounded_channel::<UiOutput>();
            let hooks = Arc::new(HookRegistry::new());
            let session_manager =
                talos_session::SessionManager::with_dir(workspace.path().join("sessions"));
            let session = session_manager
                .create_session("p1fix3-fail", "test-ws")
                .expect("operation should succeed");
            let original_session_id = session.id;
            let (session_watch_tx, session_watch_rx) = tokio::sync::watch::channel(session.clone());
            let (sq_tx, _sq_rx) = mpsc::channel::<talos_core::session::SessionOp>(4);
            let (sq_tx_watch_tx, _sq_rx_watch) = tokio::sync::watch::channel(sq_tx.clone());
            let (bridge_tx, mut bridge_rx) = mpsc::unbounded_channel::<(
                talos_session::Session,
                mpsc::UnboundedReceiver<talos_core::session::SessionEvent>,
            )>();
            let transition = Arc::new(tokio::sync::Mutex::new(
                SessionTransition::new(sq_tx, session.clone()).expect("operation should succeed"),
            ));
            let approval_handler = Arc::new(TuiApprovalHandler::new(
                ui_tx.clone(),
                workspace.path().to_path_buf(),
            ));
            let runtime_builder = TuiRuntimeBuilder::new(
                hooks,
                workspace.path().to_path_buf(),
                session_manager.clone(),
                approval_handler,
                Vec::new(),
                false,
                false,
            );

            let generation_before = transition.lock().await.active_generation();
            let model_result = handle_session_model(
                &transition,
                &ui_tx,
                &config,
                &runtime_builder,
                &session_watch_tx,
                &sq_tx_watch_tx,
                &bridge_tx,
                &session_watch_rx,
                if invalid_endpoint {
                    "invalid-endpoint-model"
                } else {
                    "nonexistent-model"
                }
                .to_string(),
                Some(
                    if invalid_endpoint {
                        "original-gw"
                    } else {
                        "nonexistent-provider"
                    }
                    .to_string(),
                ),
            )
            .await;

            let is_none = model_result.is_none();
            let bridge_no_update = bridge_rx.try_recv().is_err();
            let watched_session_id = session_watch_rx.borrow().id;

            FailResult {
                is_none,
                bridge_no_update,
                old_model: config.model.clone(),
                old_provider: config.provider.clone(),
                old_session_id: original_session_id,
                watched_session_id,
                generation_before,
                generation_after: transition.lock().await.active_generation(),
                persisted_unchanged: std::fs::read(Config::default_path())
                    .expect("persisted config")
                    == persisted_before,
            }
        })
        .await;

        assert!(result.is_none, "failed model activation must return None");
        assert!(
            result.bridge_no_update,
            "bridge_rx_update_tx must NOT receive any update on failure"
        );
        assert_eq!(
            result.old_model, "original-model",
            "old config must be unchanged"
        );
        assert_eq!(result.old_provider, "original-gw");
        assert_eq!(
            result.watched_session_id, result.old_session_id,
            "session watch must still point to the old session"
        );
        assert_eq!(
            result.generation_before, result.generation_after,
            "failed prepare must preserve runtime generation"
        );
        assert!(
            result.persisted_unchanged,
            "failed prepare must preserve persisted config"
        );
    }
}

#[tokio::test]
async fn dashboard_projection_switches_only_after_old_session_queue_drains() {
    let workspace = tempfile::tempdir().expect("workspace");
    let session_manager =
        talos_session::SessionManager::with_dir(workspace.path().join("sessions"));
    let old_session = session_manager
        .create_session("old", "test-ws")
        .expect("old session");
    let new_session = session_manager
        .create_session("new", "test-ws")
        .expect("new session");
    let old_id = old_session.id.to_string();
    let new_id = new_session.id.to_string();

    let feed = talos_dashboard::DashboardActivityFeed::new();
    feed.project_session(&old_id);
    let (old_tx, old_rx) = mpsc::unbounded_channel();
    let (new_tx, new_rx) = mpsc::unbounded_channel();
    let (update_tx, update_rx) = mpsc::unbounded_channel();
    let (bridge_tx, mut bridge_rx) = mpsc::unbounded_channel();

    let forwarder = tokio::spawn(forward_session_events(
        session_manager,
        old_session,
        old_rx,
        update_rx,
        bridge_tx,
        feed.clone(),
    ));
    update_tx
        .send((new_session, new_rx))
        .expect("queue replacement");
    drop(update_tx);
    old_tx
        .send(SessionEvent::TurnStarted {
            turn_id: "old-turn-1".to_string(),
        })
        .expect("old event one");
    old_tx
        .send(SessionEvent::TurnStarted {
            turn_id: "old-turn-2".to_string(),
        })
        .expect("old event two");
    drop(old_tx);
    new_tx
        .send(SessionEvent::TurnStarted {
            turn_id: "new-turn-1".to_string(),
        })
        .expect("new event");
    drop(new_tx);
    forwarder.await.expect("forwarder joins");

    assert!(bridge_rx.recv().await.is_some());
    assert!(bridge_rx.recv().await.is_some());
    assert!(bridge_rx.recv().await.is_some());
    assert!(bridge_rx.recv().await.is_none());

    let server = talos_dashboard::DashboardServer::with_activity(
        talos_dashboard::DashboardSnapshot {
            config_masked: String::new(),
            status: serde_json::json!({}),
            history: serde_json::json!([]),
            governance: String::new(),
            extensions: serde_json::json!({}),
        },
        true,
        feed,
    );
    let (addr, server_handle) = server.serve().await.expect("dashboard starts");
    let mut response = reqwest::get(format!("http://{addr}/activity/events"))
        .await
        .expect("SSE request");
    let mut events = String::new();
    while !events.contains("new-turn-1") {
        let chunk = tokio::time::timeout(std::time::Duration::from_secs(1), response.chunk())
            .await
            .expect("SSE timeout")
            .expect("SSE read")
            .expect("SSE chunk");
        events.push_str(&String::from_utf8_lossy(&chunk));
    }
    server_handle.abort();

    let old_session_pos = events.find(&old_id).expect("old Session projection");
    let old_one_pos = events.find("old-turn-1").expect("old turn one");
    let old_two_pos = events.find("old-turn-2").expect("old turn two");
    let new_session_pos = events.rfind(&new_id).expect("new Session projection");
    let new_turn_pos = events.find("new-turn-1").expect("new turn");
    assert!(
        old_session_pos < old_one_pos
            && old_one_pos < old_two_pos
            && old_two_pos < new_session_pos
            && new_session_pos < new_turn_pos,
        "projection order changed: {events}"
    );
}

#[test]
fn empty_tui_shutdown_removes_owned_transcript_and_sidecar() {
    let dir = tempfile::tempdir().expect("tempdir");
    let manager = talos_session::SessionManager::with_dir(dir.path().join("sessions"));
    let session = manager
        .defer_create_session("talos", "/workspace")
        .expect("deferred session");
    talos_session::PendingSubmissionStore::for_session(&session)
        .initialize_runtime_identity(talos_session::SessionRuntimeIdentity::new(
            "openai", "o3", None,
        ))
        .expect("runtime identity");
    let transcript = session.file_path.clone();
    let sidecar = talos_session::PendingSubmissionStore::for_session(&session)
        .path()
        .to_path_buf();
    assert!(transcript.exists());
    assert!(sidecar.exists());

    cleanup_empty_tui_session(&manager, &session).expect("empty cleanup");

    assert!(!transcript.exists());
    assert!(!sidecar.exists());
}

#[test]
fn empty_tui_shutdown_preserves_nonempty_or_pending_sessions() {
    use talos_core::message::Message;
    use talos_core::submission::{
        StructuredSubmission, SubmissionItem, SubmissionKind, SubmissionSource,
    };

    let dir = tempfile::tempdir().expect("tempdir");
    let manager = talos_session::SessionManager::with_dir(dir.path().join("sessions"));

    let nonempty = manager
        .create_session("talos", "/workspace")
        .expect("nonempty session");
    nonempty
        .append(&Message::User {
            content: "keep me".to_string(),
        })
        .expect("append");
    cleanup_empty_tui_session(&manager, &nonempty).expect("nonempty inspection");
    assert!(nonempty.file_path.exists());

    let pending = manager
        .defer_create_session("talos", "/workspace")
        .expect("pending session");
    let pending_store = talos_session::PendingSubmissionStore::for_session(&pending);
    pending_store
        .initialize_runtime_identity(talos_session::SessionRuntimeIdentity::new(
            "openai", "o3", None,
        ))
        .expect("runtime identity");
    pending_store
        .accept(&StructuredSubmission {
            id: "pending-batch".to_string(),
            source: SubmissionSource::User,
            sender_generation: 0,
            items: vec![SubmissionItem {
                id: "pending-item".to_string(),
                enqueue_sequence: 1,
                kind: SubmissionKind::UserTurn,
                text: "queued".to_string(),
                attachments: Vec::new(),
            }],
        })
        .expect("accept pending submission");
    cleanup_empty_tui_session(&manager, &pending).expect("pending inspection");
    assert!(pending.file_path.exists());
    assert!(pending_store.path().exists());
}

#[test]
fn empty_tui_shutdown_preserves_nonempty_unparseable_transcripts() {
    let dir = tempfile::tempdir().expect("tempdir");
    let manager = talos_session::SessionManager::with_dir(dir.path().join("sessions"));
    let cases: [(&str, &[u8]); 2] = [
        (
            "truncated",
            b"{\"type\":\"message\",\"content\":\"interrupted\"",
        ),
        (
            "unknown-schema",
            b"{\"type\":\"future_user_message\",\"content\":\"my important conversation\"}\n",
        ),
    ];

    for (label, payload) in cases {
        let session = manager
            .defer_create_session("talos", "/workspace")
            .expect("deferred session");
        let pending_store = talos_session::PendingSubmissionStore::for_session(&session);
        pending_store
            .initialize_runtime_identity(talos_session::SessionRuntimeIdentity::new(
                "openai", "o3", None,
            ))
            .expect("runtime identity");
        std::fs::write(&session.file_path, payload).expect("write ambiguous transcript");
        assert!(
            session.read_entries().expect("read entries").is_empty(),
            "{label} fixture must have zero recognized entries"
        );

        cleanup_empty_tui_session(&manager, &session).expect("ambiguous transcript inspection");

        assert!(session.file_path.exists(), "{label} transcript was deleted");
        assert!(pending_store.path().exists(), "{label} sidecar was deleted");
        assert_eq!(
            std::fs::read(&session.file_path).expect("read preserved transcript"),
            payload,
            "{label} transcript changed"
        );
    }
}

#[test]
fn session_page_before_first_chat_stays_recoverable_on_tui_shutdown() {
    let dir = tempfile::tempdir().expect("tempdir");
    let profile = talos_runtime::local_storage::LocalStorageProfile::under_home_dir(dir.path());
    let manager = profile.custom_session_manager();
    let session = manager
        .defer_create_session("project", "/workspace")
        .expect("defer");
    let control = |text| {
        crate::memory_cli::local(manager.sessions_dir(), &(&session).into(), dir.path(), text)
    };
    let save = r#"{"action":"write","scope":"session","content":"pending task"}"#;
    assert!(control(save).contains("disabled"));
    assert!(!session.file_path.exists());
    assert!(control("enable").contains("enabled"));
    assert!(control(save).contains("revision"));
    assert!(session.file_path.exists());
    assert_eq!(
        std::fs::metadata(&session.file_path).expect("file").len(),
        0
    );
    assert!(control("disable").contains("false"));
    cleanup_empty_tui_session(&manager, &session).expect("cleanup");
    let reopened = manager.get_session(&session.id).expect("still visible");
    assert!(
        crate::memory_cli::local(
            manager.sessions_dir(),
            &(&reopened).into(),
            dir.path(),
            "list session"
        )
        .contains("pending task")
    );
    manager.delete_session(&session.id).expect("delete");
    assert_eq!(
        profile
            .notebook(Some(session.id))
            .status()
            .expect("status")
            .session,
        0
    );
}

#[test]
fn notebook_controls_only_accept_the_managers_session_and_directory() {
    use talos_runtime::local_storage::LocalStorageProfile;
    let dir = tempfile::tempdir().expect("private profile");
    let other = tempfile::tempdir().expect("different profile");
    let profile = LocalStorageProfile::under_home_dir(dir.path());
    let alien = LocalStorageProfile::under_home_dir(other.path());
    let mut session = alien
        .custom_session_manager()
        .defer_create_session("project", "/workspace")
        .expect("defer");
    let control = |s: &talos_session::Session| {
        crate::memory_cli::local(&profile.sessions_dir(), &s.into(), dir.path(), "enable")
    };
    assert!(control(&session).contains("unavailable"));
    let id = session.id;
    for path in [
        format!("../{id}.tlog"),
        format!("bad/../../{id}.tlog"),
        "folder/other.tlog".into(),
    ] {
        session.file_path = profile.sessions_dir().join(path);
        assert!(control(&session).contains("unavailable"));
    }
    #[cfg(unix)]
    {
        std::fs::create_dir_all(profile.sessions_dir()).expect("root");
        std::os::unix::fs::symlink(other.path(), profile.sessions_dir().join("alias"))
            .expect("alias");
        session.file_path = profile
            .sessions_dir()
            .join("alias")
            .join(format!("{id}.tlog"));
        assert!(control(&session).contains("unavailable"));
    }
    assert!(!profile.notebook_db().exists() && !alien.notebook_db().exists());
}
