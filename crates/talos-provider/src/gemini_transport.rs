//! Credential-isolated official Gemini HTTP dispatch.

use std::time::Instant;

use reqwest::{Client, Response};
use serde_json::Value;
use talos_core::provider::{ProviderError, ProviderResult};

use crate::{gemini_auth::VertexTokenSource, gemini_endpoint};

use crate::inference_http::VertexAdmission;
use std::sync::Arc;

// Only this module can seal the generated URL for dynamic admission.
pub(crate) struct VertexEndpoint(String);
impl VertexEndpoint {
    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Clone)]
enum Authentication {
    AiStudio(reqwest::header::HeaderValue),
    File(Arc<VertexAdmission>),
    Metadata {
        source: VertexTokenSource,
        destination: String,
    },
}

/// An admitted destination and its matching credential profile. No custom origin accepts ADC.
#[derive(Clone)]
pub(crate) struct GeminiTransport {
    endpoint: String,
    model: String,
    streaming: bool,
    client: Client,
    authentication: Authentication,
}

fn invalid(message: &'static str) -> ProviderError {
    ProviderError::InvalidResponse(message.into())
}

impl std::fmt::Debug for GeminiTransport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GeminiTransport").finish_non_exhaustive()
    }
}

impl Authentication {
    fn vertex(source: VertexTokenSource, endpoint: &str) -> ProviderResult<Self> {
        match source.into_grant() {
            Ok(grant) => Ok(Self::File(Arc::new(VertexAdmission::new(
                grant,
                &VertexEndpoint(endpoint.to_owned()),
            )?))),
            Err(source) => Ok(Self::Metadata {
                source,
                destination: endpoint.to_owned(),
            }),
        }
    }
}

impl GeminiTransport {
    pub(crate) async fn shutdown(&self, deadline: Instant) -> ProviderResult<()> {
        match &self.authentication {
            Authentication::File(admission) => admission.shutdown(deadline.into()).await,
            Authentication::Metadata { source, .. } => source.shutdown_metadata(deadline).await,
            Authentication::AiStudio(_) => Ok(()),
        }
    }

    #[cfg(test)]
    pub(crate) fn with_test_vertex_source(mut self, source: VertexTokenSource) -> Self {
        self.authentication =
            Authentication::vertex(source, &self.endpoint).expect("fixture enrollment");
        self
    }

    pub(crate) fn is_streaming(&self) -> bool {
        self.streaming
    }

    pub(crate) fn model(&self) -> &str {
        &self.model
    }

    #[cfg(test)]
    pub(crate) fn with_test_endpoint(mut self, endpoint: String) -> Self {
        self.endpoint = endpoint;
        self
    }

    pub(crate) fn preview_connection(&self) -> Value {
        let headers = match &self.authentication {
            Authentication::AiStudio(_) => serde_json::json!({"x-goog-api-key":"***"}),
            Authentication::File(_) | Authentication::Metadata { .. } => {
                serde_json::json!({"Authorization":"Bearer ***"})
            }
        };
        serde_json::json!({"method":"POST","url":self.endpoint,"headers":headers})
    }

    fn client() -> ProviderResult<Client> {
        crate::inference_http::client_builder()
            .build()
            .map_err(|_| invalid("Gemini HTTP client initialization failed"))
    }

    pub(crate) fn ai_studio(model: &str, key: &str, stream: bool) -> ProviderResult<Self> {
        let endpoint = gemini_endpoint::ai_studio(model, stream).map_err(invalid)?;
        if key.is_empty() {
            return Err(invalid("Gemini API key is empty"));
        }
        let mut key = reqwest::header::HeaderValue::from_str(key)
            .map_err(|_| invalid("invalid Gemini API key"))?;
        key.set_sensitive(true);
        Ok(Self {
            endpoint,
            streaming: stream,
            model: model.strip_prefix("models/").unwrap_or(model).to_owned(),
            client: Self::client()?,
            authentication: Authentication::AiStudio(key),
        })
    }

    /// Validate all URL components before any environment/file credential discovery.
    /// Discovery and subsequent dispatch must receive the same caller-owned deadline.
    pub(crate) async fn vertex_adc(
        project: &str,
        location: &str,
        model: &str,
        stream: bool,
        allow_metadata: bool,
        deadline: Instant,
    ) -> ProviderResult<Self> {
        let endpoint =
            gemini_endpoint::vertex(project, location, model, stream).map_err(invalid)?;
        let source = VertexTokenSource::from_environment(allow_metadata, deadline).await?;
        // Test binary only: exercise real factory/ADC initialization against local HTTP fixtures.
        #[cfg(test)]
        let (source, endpoint) = crate::gemini_factory_tests::redirect_transport(source, endpoint)?;
        let authentication = Authentication::vertex(source, &endpoint)?;
        Ok(Self {
            endpoint,
            streaming: stream,
            model: model.strip_prefix("models/").unwrap_or(model).to_owned(),
            client: crate::inference_http::client_builder()
                .no_proxy()
                .build()
                .map_err(|_| invalid("Vertex HTTP client initialization failed"))?,
            authentication,
        })
    }

    #[cfg(test)]
    async fn dispatch(&self, body: &Value, deadline: Instant) -> ProviderResult<Response> {
        self.attempt(body, deadline, false, &Default::default())
            .await?
            .ok_or_else(|| invalid("unexpected recovery"))
    }

    async fn send_direct(
        &self,
        request: reqwest::RequestBuilder,
        deadline: Instant,
        images: &crate::image_io::ImageDispatch,
    ) -> ProviderResult<Response> {
        images.check()?;
        if Instant::now() >= deadline {
            return Err(invalid("Gemini dispatch timed out"));
        }
        if let Authentication::Metadata { source, .. } = &self.authentication {
            source.check_open()?;
        }
        crate::inference_http::send(&self.client, request)
            .await
            .map_err(|_| ProviderError::NetworkError("Gemini request failed".into()))
    }

    /// Dispatch only this profile; callers own body reading/stream deadlines and protocol retry.
    /// Token acquisition and HTTP headers share one deadline; no cross-protocol fallback occurs.
    pub(crate) async fn attempt(
        &self,
        body: &Value,
        deadline: Instant,
        allow_recovery: bool,
        images: &crate::image_io::ImageDispatch,
    ) -> ProviderResult<Option<Response>> {
        if deadline <= Instant::now() {
            return Err(invalid("Gemini dispatch timed out"));
        }
        tokio::time::timeout_at(deadline.into(), async {
            let request = self.client.post(&self.endpoint).json(body);
            let response = match &self.authentication {
                Authentication::File(admission) => {
                    let request = request
                        .build()
                        .map_err(|_| invalid("invalid Vertex request"))?;
                    let Some(response) = admission
                        .send(request, deadline.into(), allow_recovery, images)
                        .await?
                    else {
                        return Ok(None);
                    };
                    response
                }
                Authentication::AiStudio(key) => {
                    self.send_direct(request.header("x-goog-api-key", key), deadline, images)
                        .await?
                }
                Authentication::Metadata {
                    source,
                    destination,
                } => {
                    if destination != &self.endpoint {
                        return Err(invalid("Vertex destination changed"));
                    }
                    let token = source.token(deadline).await?;
                    let mut value =
                        reqwest::header::HeaderValue::from_str(&format!("Bearer {token}"))
                            .map_err(|_| invalid("invalid Vertex access token"))?;
                    value.set_sensitive(true);
                    self.send_direct(
                        request.header(reqwest::header::AUTHORIZATION, value),
                        deadline,
                        images,
                    )
                    .await?
                }
            };
            if !response.status().is_success() {
                // Upstream error bodies can contain request text/signatures or credentials.
                return Err(match response.status().as_u16() {
                    401 | 403 => {
                        ProviderError::AuthenticationFailed("Gemini credentials rejected".into())
                    }
                    429 => ProviderError::RateLimited("Gemini rate limit exceeded".into()),
                    500..=599 => ProviderError::ServerError("Gemini upstream unavailable".into()),
                    _ => invalid(
                        "Gemini request rejected; verify protocol, endpoint and credentials",
                    ),
                });
            }
            Ok(Some(response))
        })
        .await
        .map_err(|_| invalid("Gemini dispatch timed out"))?
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn deadline() -> Instant {
        Instant::now() + Duration::from_secs(3)
    }

    #[tokio::test]
    async fn metadata_shutdown_between_token_and_inference_blocks_both_handoffs() {
        let mut server = mockito::Server::new_async().await;
        let grant = server
            .mock("GET", "/")
            .with_header("Metadata-Flavor", "Google")
            .with_body(r#"{"access_token":"fixture","token_type":"Bearer","expires_in":3600}"#)
            .expect(1)
            .create_async()
            .await;
        let never = server.mock("POST", "/").expect(0).create_async().await;
        let source = VertexTokenSource::metadata()
            .expect("metadata")
            .with_test_endpoint(server.url());
        let transport = GeminiTransport::ai_studio("model", "key", true)
            .expect("fixture")
            .with_test_endpoint(server.url())
            .with_test_vertex_source(source.clone());
        let token = source.token(deadline()).await.expect("grant");
        let request = transport.client.post(server.url()).bearer_auth(token);
        let images = Default::default();
        let pending = transport.send_direct(request, deadline(), &images);
        transport
            .clone()
            .shutdown(deadline())
            .await
            .expect("shutdown");
        assert!(pending.await.is_err());
        assert!(source.token(deadline()).await.is_err());
        grant.assert_async().await;
        never.assert_async().await;
    }

    #[tokio::test]
    async fn changed_vertex_path_is_rejected_before_exchange() {
        let mut server = mockito::Server::new_async().await;
        let requests = server
            .mock("POST", mockito::Matcher::Any)
            .expect(0)
            .create_async()
            .await;
        let source = VertexTokenSource::from_bytes(br#"{"type":"authorized_user","client_id":"fixture","client_secret":"secret","refresh_token":"refresh"}"#)
            .expect("fixture").with_test_endpoint(format!("{}/token", server.url()));
        let transport = GeminiTransport::ai_studio("model", "key", true)
            .expect("transport")
            .with_test_endpoint(format!("{}/original", server.url()))
            .with_test_vertex_source(source)
            .with_test_endpoint(format!("{}/changed", server.url()));
        assert!(
            matches!(transport.dispatch(&serde_json::json!({}),deadline()).await,
            Err(ProviderError::InvalidResponse(message)) if message == "Vertex destination changed")
        );
        requests.assert_async().await;
    }

    #[tokio::test]
    async fn studio_dispatch_uses_key_header_without_bearer_or_query_secret() {
        let mut server = mockito::Server::new_async().await;
        let mock = server
            .mock("POST", "/generate")
            .match_header("x-goog-api-key", "fixture-secret")
            .match_header("authorization", mockito::Matcher::Missing)
            .match_body(mockito::Matcher::Json(serde_json::json!({"contents":[]})))
            .with_body("{}")
            .create_async()
            .await;
        let mut transport = GeminiTransport::ai_studio("gemini-2.5-flash", "fixture-secret", false)
            .expect("transport");
        transport.endpoint = format!("{}/generate", server.url());
        assert!(!format!("{transport:?}").contains("fixture-secret"));
        assert_eq!(
            transport
                .dispatch(&serde_json::json!({"contents":[]}), deadline())
                .await
                .expect("response")
                .status(),
            200
        );
        mock.assert_async().await;
    }

    #[tokio::test]
    async fn redirect_does_not_forward_key_and_deadline_prevents_send() {
        let mut server = mockito::Server::new_async().await;
        let mut target = mockito::Server::new_async().await;
        let forbidden = target.mock("POST", "/").expect(0).create_async().await;
        let redirect = server
            .mock("POST", "/")
            .with_status(307)
            .with_header("Location", &target.url())
            .with_body("fixture-secret")
            .expect(1)
            .create_async()
            .await;
        let mut transport =
            GeminiTransport::ai_studio("model", "fixture-secret", true).expect("transport");
        transport.endpoint = server.url();
        assert!(
            transport
                .dispatch(&Value::Null, Instant::now() - Duration::from_secs(1))
                .await
                .is_err()
        );
        let error = transport
            .dispatch(&Value::Null, deadline())
            .await
            .expect_err("redirect");
        assert!(!error.to_string().contains("fixture-secret"));
        redirect.assert_async().await;
        forbidden.assert_async().await;
    }

    #[tokio::test]
    async fn status_classification_preserves_retry_policy_without_response_secrets() {
        use crate::retry::{RetryDecision, classify_retry};
        for status in [400, 401, 403, 429, 500, 503] {
            let mut server = mockito::Server::new_async().await;
            let mock = server
                .mock("POST", "/")
                .with_status(status)
                .with_body("fixture-upstream-secret")
                .create_async()
                .await;
            let mut transport =
                GeminiTransport::ai_studio("model", "fixture-key", false).expect("transport");
            transport.endpoint = server.url();
            let error = transport
                .dispatch(&Value::Null, deadline())
                .await
                .expect_err("status");
            assert!(!error.to_string().contains("fixture-upstream-secret"));
            assert_eq!(
                matches!(classify_retry(&error, 0, 2), RetryDecision::Retry { .. }),
                status == 429 || status >= 500
            );
            if status == 401 || status == 403 {
                assert!(matches!(error, ProviderError::AuthenticationFailed(_)));
            }
            mock.assert_async().await;
        }
    }

    #[tokio::test]
    async fn invalid_vertex_destination_is_rejected_before_adc_selection() {
        let error =
            GeminiTransport::vertex_adc("project", "evil.invalid", "model", true, true, deadline())
                .await
                .expect_err("invalid resource");
        assert!(error.to_string().contains("resource component"));
        assert!(GeminiTransport::ai_studio("model", "bad\r\nkey", true).is_err());
    }
}
