use talos_config::{
    AzureApiMode, AzureAuthentication, AzureBodyShape, AzureTransportConfig, Config, ModelConfig,
    ProviderConfig, ProviderProtocol,
};
use talos_core::message::Message;
use talos_core::provider::ProviderError;

#[tokio::test]
async fn azure_native_redirects_and_auth_failures_are_terminal() {
    run_matrix(AzureAuthentication::ApiKey).await;
}

#[tokio::test]
async fn azure_entra_redirects_and_auth_failures_are_terminal() {
    const TOKEN: &str = "TALOS_I340_AZURE_TEST_TOKEN";
    if std::env::var(TOKEN).as_deref() == Ok("fixture-bearer") {
        run_matrix(AzureAuthentication::EntraToken {
            token_env: TOKEN.into(),
        })
        .await;
        return;
    }
    // Isolate the supplied token from concurrently running tests.
    let mut child = tokio::process::Command::new(std::env::current_exe().expect("test executable"));
    child
        .args([
            "--exact",
            "azure_entra_redirects_and_auth_failures_are_terminal",
            "--nocapture",
        ])
        .env(TOKEN, "fixture-bearer")
        .kill_on_drop(true);
    let output = tokio::time::timeout(std::time::Duration::from_secs(30), child.output())
        .await
        .expect("bounded token fixture")
        .expect("token child");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success() && stdout.contains("1 passed"),
        "{stdout} {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

async fn run_matrix(auth: AzureAuthentication) {
    for (api, shape, path) in [
        (
            AzureApiMode::V1,
            AzureBodyShape::Responses,
            "/openai/v1/responses",
        ),
        (
            AzureApiMode::V1,
            AzureBodyShape::Chat,
            "/openai/v1/chat/completions",
        ),
        (
            AzureApiMode::Deployment {
                api_version: "2024-10-21".into(),
            },
            AzureBodyShape::Chat,
            "/openai/deployments/deployment/chat/completions",
        ),
    ] {
        let origin = mockito::Server::new_async().await;
        let other = mockito::Server::new_async().await;
        let key = if matches!(auth, AzureAuthentication::ApiKey) {
            "sk-test"
        } else {
            ""
        };
        let mut config = Config {
            provider: "azure-fixture".into(),
            model: "gpt-test".into(),
            ..Default::default()
        };
        config.providers.insert(
            config.provider.clone(),
            ProviderConfig {
                protocol: ProviderProtocol::AzureOpenAI,
                azure: Some(AzureTransportConfig {
                    endpoint: origin.url(),
                    api: api.clone(),
                    shape: Some(shape),
                    authentication: auth.clone(),
                }),
                models: [(
                    config.model.clone(),
                    ModelConfig {
                        azure_deployment: Some("deployment".into()),
                        ..Default::default()
                    },
                )]
                .into(),
                timeout: talos_config::ProviderTimeoutConfig {
                    dispatch_timeout_secs: 5,
                    first_packet_timeout_secs: 5,
                    stream_idle_timeout_secs: 5,
                    max_attempts: 3,
                    backoff_base_ms: 1,
                    backoff_max_ms: 1,
                },
                ..Default::default()
            },
        );
        let provider =
            talos_provider::openai_responses::factory::build_configured_provider(&config, key)
                .expect("Azure provider");
        let mut fixture = Fixture {
            origin,
            other,
            auth: &auth,
            path,
            legacy: matches!(api, AzureApiMode::Deployment { .. }),
            provider,
        };
        for status in [301, 302, 307, 308] {
            for same_origin in [false, true] {
                fixture.assert_refusal(status, same_origin).await;
            }
        }
        for status in [401, 403] {
            fixture.assert_refusal(status, false).await;
        }
    }
}

struct Fixture<'a> {
    origin: mockito::ServerGuard,
    other: mockito::ServerGuard,
    auth: &'a AzureAuthentication,
    path: &'a str,
    legacy: bool,
    provider: std::sync::Arc<dyn talos_core::provider::LanguageModel>,
}

impl Fixture<'_> {
    async fn assert_refusal(&mut self, status: usize, same_origin: bool) {
        self.origin.reset();
        self.other.reset();
        let path = self.path;
        let target = if same_origin {
            &mut self.origin
        } else {
            &mut self.other
        };
        let location = format!("{}/capture", target.url());
        let get = target
            .mock("GET", "/capture")
            .expect(0)
            .create_async()
            .await;
        let post = target
            .mock("POST", "/capture")
            .expect(0)
            .create_async()
            .await;
        let query = if self.legacy {
            mockito::Matcher::UrlEncoded("api-version".into(), "2024-10-21".into())
        } else {
            mockito::Matcher::Missing
        };
        let request = self.origin.mock("POST", path).match_query(query);
        let request = match self.auth {
            AzureAuthentication::ApiKey => request
                .match_header("api-key", "sk-test")
                .match_header("authorization", mockito::Matcher::Missing),
            AzureAuthentication::EntraToken { .. } => request
                .match_header("authorization", "Bearer fixture-bearer")
                .match_header("api-key", mockito::Matcher::Missing),
            _ => panic!("unexpected authentication mode"),
        };
        let request = request
            .with_status(status)
            .with_header("location", &location)
            .with_body("sk-test fixture-bearer echoed credential")
            .expect(1)
            .create_async()
            .await;
        let error = self
            .provider
            .stream(&[Message::User {
                content: "fixture".into(),
            }])
            .await
            .expect_err("terminal refusal");
        assert!(!format!("{error:?}").contains("sk-test"));
        assert!(!format!("{error:?}").contains("fixture-bearer"));
        match error {
            ProviderError::InvalidResponse(message) if status < 400 => {
                assert_eq!(message, "inference HTTP redirect rejected")
            }
            ProviderError::AuthenticationFailed(message) if status >= 400 => {
                assert_eq!(message, "Azure request failed")
            }
            _ => panic!("unexpected refusal for {path} {status} same_origin={same_origin}"),
        }
        request.assert_async().await;
        get.assert_async().await;
        post.assert_async().await;
    }
}
