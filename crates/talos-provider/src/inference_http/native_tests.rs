//! Native provider refusal paths with synthetic credentials and loopback HTTP only.
use crate::{
    bedrock_provider::{BedrockProvider, FIXTURE},
    gemini_auth::VertexTokenSource,
    gemini_provider::GeminiProvider,
    gemini_transport::GeminiTransport,
};
use mockito::{Matcher, Server};
use talos_config::ProviderTimeoutConfig;
use talos_core::{
    message::Message,
    provider::{LanguageModel, ProviderError},
};

#[derive(Clone, Copy, Debug)]
enum Profile {
    Studio,
    Vertex,
    Bedrock,
}

fn timeout() -> ProviderTimeoutConfig {
    ProviderTimeoutConfig {
        max_attempts: 2,
        backoff_base_ms: 1,
        backoff_max_ms: 1,
        ..Default::default()
    }
}

#[tokio::test]
async fn gemini_studio_and_vertex_refuse_redirects_and_auth_replay() {
    for profile in [Profile::Studio, Profile::Vertex] {
        let mut origin = Server::new_async().await;
        let mut tokens = Server::new_async().await;
        let vertex = matches!(profile, Profile::Vertex);
        let exchange = tokens
            .mock("POST", "/")
            .with_header("content-type", "application/json")
            .with_body(
                r#"{"access_token":"fixture-token","token_type":"Bearer","expires_in":3600}"#,
            )
            .expect(usize::from(vertex))
            .create_async()
            .await;
        let mut transport = GeminiTransport::ai_studio("model", "fixture-key", true)
            .expect("transport")
            .with_test_endpoint(origin.url());
        if vertex {
            let source = VertexTokenSource::from_bytes(
                br#"{"type":"authorized_user","client_id":"fixture-client","client_secret":"fixture-secret","refresh_token":"fixture-refresh"}"#
            ).expect("credentials").with_test_endpoint(tokens.url());
            transport = transport.with_test_vertex_source(source);
        }
        let name = if vertex { "google-vertex" } else { "google" };
        let provider = GeminiProvider::new(transport, name.into(), "model".into(), None, timeout())
            .expect("provider");
        assert_refusals(&mut origin, &provider, profile).await;
        exchange.assert_async().await;
    }
}

#[tokio::test]
async fn bedrock_signed_requests_refuse_redirects_and_auth_replay() {
    let mut origin = Server::new_async().await;
    let provider = FIXTURE
        .scope(origin.url().parse().expect("fixture URL"), async {
            BedrockProvider::new("p", "example", "us-east-1".into(), None, true, timeout())
                .expect("provider")
        })
        .await;
    assert_refusals(&mut origin, &provider, Profile::Bedrock).await;
}

async fn assert_refusals(origin: &mut Server, provider: &dyn LanguageModel, profile: Profile) {
    let mut other = Server::new_async().await;
    for (status, same_origin) in [301, 302, 307, 308]
        .into_iter()
        .flat_map(|code| [(code, false), (code, true)])
        .chain([(401, false), (403, false)])
    {
        origin.reset();
        other.reset();
        let target = if same_origin {
            &mut *origin
        } else {
            &mut *other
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
        let request = match profile {
            Profile::Studio => origin
                .mock("POST", "/")
                .match_header("x-goog-api-key", "fixture-key")
                .match_header("authorization", Matcher::Missing),
            Profile::Vertex => origin
                .mock("POST", "/")
                .match_header("authorization", "Bearer fixture-token")
                .match_header("x-goog-api-key", Matcher::Missing),
            Profile::Bedrock => origin
                .mock("POST", "/model/example/converse-stream")
                .match_header(
                    "authorization",
                    Matcher::Regex(
                        concat!(
                            "^AWS4-HMAC-SHA256 Credential=FIXTURE/[0-9]{8}/",
                            "us-east-1/bedrock/aws4_request, .*Signature=[a-f0-9]{64}$"
                        )
                        .into(),
                    ),
                )
                .match_header("x-amz-security-token", "fixture-token"),
        };
        let request = request
            .with_status(status)
            .with_header("location", &location)
            .with_body("fixture-key fixture-token fixture-secret fixture-refresh FIXTURE")
            .expect(1)
            .create_async()
            .await;
        let error = provider
            .stream(&[Message::User {
                content: "fixture".into(),
            }])
            .await
            .expect_err("terminal refusal");
        request.assert_async().await;
        get.assert_async().await;
        post.assert_async().await;
        let diagnostic = format!("{error:?} {error}");
        assert!(!diagnostic.to_ascii_lowercase().contains("fixture"));
        match error {
            ProviderError::InvalidResponse(message) if status < 400 => match profile {
                Profile::Bedrock => {
                    let code = reqwest::StatusCode::from_u16(status as u16).expect("HTTP status");
                    assert_eq!(
                        message,
                        format!("unexpected status {code}: Bedrock HTTP {status}")
                    );
                }
                _ => assert_eq!(
                    message,
                    "Gemini request rejected; verify protocol, endpoint and credentials"
                ),
            },
            ProviderError::AuthenticationFailed(message) if status >= 400 => match profile {
                Profile::Bedrock => assert_eq!(message, format!("Bedrock HTTP {status}")),
                _ => assert_eq!(message, "Gemini credentials rejected"),
            },
            _ => panic!("unexpected refusal for {profile:?} {status} same_origin={same_origin}"),
        }
    }
}
