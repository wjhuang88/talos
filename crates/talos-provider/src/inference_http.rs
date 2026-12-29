//! Inference HTTP policy. Provider retry loops, not the HTTP client, own dispatch credit.

use reqwest::{Client, ClientBuilder, Request, RequestBuilder, Response};
use talos_core::provider::{ProviderError, ProviderResult};

pub(crate) fn client_builder() -> ClientBuilder {
    Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .retry(reqwest::retry::never())
}

// Public legacy constructors remain infallible. A failed client initialization
// is a redacted terminal dispatch error, never a fallback to an unguarded client.
pub(crate) fn initialized(client: &Option<Client>) -> ProviderResult<&Client> {
    client.as_ref().ok_or_else(|| {
        ProviderError::InvalidResponse("inference HTTP client initialization failed".into())
    })
}

// Vertex uses final dispatch directly so Gemini owns the common retry budget.
// Keep the generic replay adapter compiled for other providers.
#[cfg_attr(
    not(test),
    allow(
        dead_code,
        reason = "generic replay adapter reserved for additional providers"
    )
)]
mod dynamic;
pub(crate) use dynamic::vertex::VertexAdmission;

// The final inference handoff consumes the request. Dynamic admission may attach
// credentials before this point; legacy adapters retain endpoint/header/signing semantics.
struct SealedRequest(Request);

impl SealedRequest {
    async fn dispatch(self, client: &Client) -> Result<Response, reqwest::Error> {
        client.execute(self.0).await
    }
}

pub(crate) async fn send(
    client: &Client,
    builder: RequestBuilder,
) -> Result<Response, reqwest::Error> {
    execute(client, builder.build()?).await
}

pub(crate) async fn execute(client: &Client, request: Request) -> Result<Response, reqwest::Error> {
    SealedRequest(request).dispatch(client).await
}

// Error bodies can echo credentials in nested or escaped JSON. Consume the
// response before backoff and expose only the numeric status to diagnostics.
pub(crate) async fn static_error_summary(mut response: Response) -> String {
    let status = response.status().as_u16();
    // Preserve the existing deadline around body reads without buffering text.
    if !matches!(status, 401 | 403) {
        while let Ok(Some(_)) = response.chunk().await {}
    }
    format!("inference HTTP {status}")
}

pub(crate) fn redirect_error() -> ProviderError {
    ProviderError::InvalidResponse("inference HTTP redirect rejected".into())
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::{future::Future, time::Duration};

    // Exercise the actual adapter send loop, not an independently configured mock client.
    pub(crate) async fn assert_static_redirect_policy<F, Fut>(
        path: &str,
        header: &str,
        value: &str,
        send: F,
    ) where
        F: Fn(String) -> Fut,
        Fut: Future<Output = ProviderResult<reqwest::Response>>,
    {
        {
            let mut origin = mockito::Server::new_async().await;
            let positive = origin
                .mock("POST", path)
                .match_header(header, value)
                .match_body(mockito::Matcher::PartialJson(
                    serde_json::json!({"model": "fixture-model"}),
                ))
                .with_status(200)
                .expect(1)
                .create_async()
                .await;
            let response = tokio::time::timeout(Duration::from_secs(5), send(origin.url()))
                .await
                .expect("bounded positive dispatch")
                .expect("static HTTP loopback accepted");
            assert_eq!(response.status(), reqwest::StatusCode::OK);
            positive.assert_async().await;
        }

        for status in [401, 403] {
            let mut origin = mockito::Server::new_async().await;
            let refusal = origin
                .mock("POST", path)
                .match_header(header, value)
                .with_status(status)
                .with_header("www-authenticate", "Bearer error_description=fixture-only")
                .with_body(
                    r#"{"error":{"message":"Bearer fixture-only","detail":"upstream-only"}}"#,
                )
                .expect(1)
                .create_async()
                .await;
            let error = tokio::time::timeout(Duration::from_secs(5), send(origin.url()))
                .await
                .expect("bounded authentication refusal")
                .expect_err("authentication refusal must be terminal");
            refusal.assert_async().await;
            let diagnostic = format!("{error:?} {error}");
            assert!(
                !diagnostic.contains("fixture-only"),
                "credential echo at {path}"
            );
            assert!(!diagnostic.contains("upstream-only"));
            assert!(
                matches!(&error, ProviderError::AuthenticationFailed(message)
                if message == &format!("inference HTTP {status}"))
            );
        }

        for (status, sends) in [(400, 1), (429, 6), (503, 6)] {
            let mut origin = mockito::Server::new_async().await;
            let request = origin
                .mock("POST", path)
                .match_header(header, value)
                .with_status(status)
                .with_body(
                    r#"{"error":{"message":"Bearer fixture-only","detail":"upstream-only"}}"#,
                )
                .expect(sends)
                .create_async()
                .await;
            let error = tokio::time::timeout(Duration::from_secs(5), send(origin.url()))
                .await
                .expect("bounded dispatch")
                .expect_err("expected HTTP failure");
            request.assert_async().await;
            let diagnostic = format!("{error:?} {error}");
            assert!(
                !diagnostic.contains("fixture-only"),
                "credential echo at {path} {status}"
            );
            assert!(!diagnostic.contains("upstream-only"));
            assert!(diagnostic.contains(&format!("inference HTTP {status}")));
            assert!(matches!(
                (status, error),
                (400, ProviderError::InvalidResponse(_))
                    | (429, ProviderError::RateLimited(_))
                    | (503, ProviderError::ServerError(_))
            ));
        }

        for cross_origin in [true, false] {
            for status in [301, 302, 307, 308] {
                let mut origin = mockito::Server::new_async().await;
                let mut target = mockito::Server::new_async().await;
                let location = if cross_origin {
                    format!("{}/target", target.url())
                } else {
                    format!("{}/target", origin.url())
                };
                let forbidden_get = target.mock("GET", "/target").expect(0).create_async().await;
                let forbidden_post = target
                    .mock("POST", "/target")
                    .expect(0)
                    .create_async()
                    .await;
                let same_get = origin.mock("GET", "/target").expect(0).create_async().await;
                let same_post = origin
                    .mock("POST", "/target")
                    .expect(0)
                    .create_async()
                    .await;
                let redirect = origin
                    .mock("POST", path)
                    .match_header(header, value)
                    .with_status(status)
                    .with_header("Location", &location)
                    .with_body("fixture-only")
                    .expect(1)
                    .create_async()
                    .await;
                let error = tokio::time::timeout(Duration::from_secs(5), send(origin.url()))
                    .await
                    .expect("bounded rejected dispatch")
                    .expect_err("redirect must be terminal");
                assert!(matches!(error, ProviderError::InvalidResponse(_)));
                assert_eq!(error.to_string(), redirect_error().to_string());
                assert!(!error.to_string().contains("fixture-only"));
                redirect.assert_async().await;
                forbidden_get.assert_async().await;
                forbidden_post.assert_async().await;
                same_get.assert_async().await;
                same_post.assert_async().await;
            }
        }
    }

    #[test]
    fn missing_client_is_terminal_and_redacted() {
        assert!(matches!(
            initialized(&None),
            Err(ProviderError::InvalidResponse(_))
        ));
    }
}

#[cfg(test)]
mod native_tests;
