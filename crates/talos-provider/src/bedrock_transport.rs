//! Sign the serialized payload and send it to the regional Bedrock Runtime service.
use std::time::SystemTime;

use aws_credential_types::Credentials;
use aws_sigv4::http_request::{SignableBody, SignableRequest, SigningSettings, sign};
use aws_sigv4::sign::v4;
#[cfg(test)]
use reqwest::Client;
use reqwest::{Request, header};
use talos_core::provider::{ProviderError, ProviderResult};

fn invalid(message: &'static str) -> ProviderError {
    ProviderError::InvalidResponse(message.into())
}

fn env_credentials() -> ProviderResult<Credentials> {
    let required = |key| {
        std::env::var(key)
            .ok()
            .filter(|v| !v.trim().is_empty())
            .ok_or_else(|| invalid("Bedrock requires AWS environment credentials"))
    };
    let token = match std::env::var("AWS_SESSION_TOKEN") {
        Ok(v) if !v.trim().is_empty() => Some(v),
        Err(std::env::VarError::NotPresent) => None,
        _ => return Err(invalid("invalid AWS session token")),
    };
    Ok(Credentials::new(
        required("AWS_ACCESS_KEY_ID")?,
        required("AWS_SECRET_ACCESS_KEY")?,
        token,
        None,
        "TalosEnvironment",
    ))
}

pub(crate) async fn dispatch(
    region: &str,
    model: &str,
    payload: bytes::Bytes,
    expires: Option<std::time::Instant>,
    #[cfg(test)] fixture: Option<&reqwest::Url>,
) -> ProviderResult<reqwest::Response> {
    let url = crate::bedrock_endpoint::converse_stream(region, model).map_err(invalid)?;
    #[cfg(test)]
    let url = fixture.map_or_else(
        || url.clone(),
        |endpoint| {
            let mut endpoint = endpoint.clone();
            endpoint.set_path(url.path());
            endpoint
        },
    );
    let client = crate::inference_http::client_builder()
        .build()
        .map_err(|_| invalid("could not initialize Bedrock transport"))?;
    let mut request = client
        .post(url)
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::ACCEPT, "application/vnd.amazon.eventstream")
        .body(payload)
        .build()
        .map_err(|_| invalid("invalid Bedrock request"))?;
    #[cfg(test)]
    let credentials = match fixture {
        Some(_) => Credentials::new(
            "FIXTURE",
            "fixture-secret",
            Some("fixture-token".into()),
            None,
            "fixture",
        ),
        None => env_credentials()?,
    };
    #[cfg(not(test))]
    let credentials = env_credentials()?;
    sign_request(
        &mut request,
        "bedrock",
        region,
        credentials,
        SystemTime::now(),
    )?;
    if expires.is_some_and(|deadline| std::time::Instant::now() >= deadline) {
        return Err(invalid("Bedrock ephemeral image expired before dispatch"));
    }
    crate::inference_http::execute(&client, request)
        .await
        .map_err(|_| ProviderError::NetworkError("Bedrock dispatch failed".into()))
}

fn sign_request(
    request: &mut Request,
    service: &str,
    region: &str,
    credentials: Credentials,
    now: SystemTime,
) -> ProviderResult<()> {
    let identity = credentials.into();
    let params = v4::SigningParams::builder()
        .identity(&identity)
        .region(region)
        .name(service)
        .settings(SigningSettings::default())
        .time(now)
        .build()
        .map_err(|_| invalid("invalid Bedrock signing parameters"))?
        .into();
    let body = request
        .body()
        .and_then(reqwest::Body::as_bytes)
        .ok_or_else(|| invalid("Bedrock requires a serialized payload"))?;
    let headers = request
        .headers()
        .iter()
        .map(|(k, v)| v.to_str().map(|value| (k.as_str(), value)))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| invalid("invalid Bedrock request header"))?;
    let signable = SignableRequest::new(
        request.method().as_str(),
        request.url().as_str(),
        headers.into_iter(),
        SignableBody::Bytes(body),
    )
    .map_err(|_| invalid("invalid Bedrock signing input"))?;
    let (instructions, _) = sign(signable, &params)
        .map_err(|_| invalid("Bedrock request signing failed"))?
        .into_parts();
    for (name, value) in instructions.headers() {
        let name = header::HeaderName::from_bytes(name.as_bytes())
            .map_err(|_| invalid("invalid signing header name"))?;
        let mut value = header::HeaderValue::from_str(value)
            .map_err(|_| invalid("invalid signing header value"))?;
        value.set_sensitive(true);
        request.headers_mut().insert(name, value);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    // AWS aws-signing-test-suite/v4/post-vanilla, distributed with aws-sigv4 1.6.6.
    #[test]
    fn matches_aws_post_vanilla_signature() {
        let mut request = Client::new()
            .post("https://example.amazonaws.com/")
            .body(Vec::new())
            .build()
            .expect("build should succeed");
        let credentials = Credentials::new(
            "AKIDEXAMPLE",
            "wJalrXUtnFEMI/K7MDENG+bPxRfiCYEXAMPLEKEY",
            None,
            None,
            "aws-test-suite",
        );
        let now = SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1440938160);
        sign_request(&mut request, "service", "us-east-1", credentials, now)
            .expect("sign request should succeed");
        assert_eq!(
            request.headers()[header::AUTHORIZATION],
            concat!(
                "AWS4-HMAC-SHA256 Credential=AKIDEXAMPLE/20150830/us-east-1/service/aws4_request, ",
                "SignedHeaders=host;x-amz-date, Signature=5da7c1a2acd57cee7505fc6676e4e544621c30862966e37dddb68e92efbe5d6b"
            )
        );
    }

    #[tokio::test]
    async fn temporary_credentials_sign_the_final_request_sent_to_fixture() {
        let mut server = mockito::Server::new_async().await;
        let path = "/model/example%2Fprofile/converse-stream";
        let payload = r#"{"messages":[{"role":"user","content":[{"text":"hello"}]}]}"#;
        let client = crate::inference_http::client_builder()
            .build()
            .expect("build should succeed");
        let mut request = client
            .post(format!("{}{path}", server.url()))
            .header(header::ACCEPT, "application/vnd.amazon.eventstream")
            .header(header::CONTENT_TYPE, "application/json")
            .body(payload)
            .build()
            .expect("build should succeed");
        let credentials = Credentials::new(
            "TEST",
            "fixture-secret",
            Some("fixture-session".into()),
            None,
            "fixture",
        );
        sign_request(
            &mut request,
            "bedrock",
            "us-east-1",
            credentials,
            SystemTime::UNIX_EPOCH,
        )
        .expect("sign request should succeed");
        assert!(request.headers()[header::AUTHORIZATION].is_sensitive());
        assert!(request.headers()["x-amz-security-token"].is_sensitive());
        let signature = request.headers()[header::AUTHORIZATION]
            .to_str()
            .expect("signature header should be text");
        assert!(signature.starts_with("AWS4-HMAC-SHA256 Credential=TEST/19700101/us-east-1/"));
        let signed_headers = "accept;content-type;host;x-amz-date;x-amz-security-token";
        assert!(signature.contains(&format!("SignedHeaders={signed_headers}, Signature=")));
        let fixture = server
            .mock("POST", path)
            .match_header("authorization", signature)
            .match_header("host", server.url().trim_start_matches("http://"))
            .match_header("accept", "application/vnd.amazon.eventstream")
            .match_header("content-type", "application/json")
            .match_header("x-amz-security-token", "fixture-session")
            .match_header("x-amz-date", "19700101T000000Z")
            .match_body(payload)
            .with_status(200)
            .create_async()
            .await;
        let response = crate::inference_http::execute(&client, request)
            .await
            .expect("execute should succeed");
        assert!(response.status().is_success());
        fixture.assert_async().await;
    }
}
