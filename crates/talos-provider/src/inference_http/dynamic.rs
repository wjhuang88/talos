//! Private, explicit dynamic bearer admission. No vendor source or host enrollment.
use reqwest::{Client, Method, Request, Response, Url, header};
use tokio::time::Instant;

use super::{SealedRequest, client_builder};
use crate::credential_lifecycle::{
    Binding, Cancellation, CredentialError, CredentialResolver, LeaseRef,
};

#[derive(Debug, thiserror::Error)]
enum AdmissionError {
    #[error("inference destination not authorized")]
    Destination,
    #[error("invalid sealed inference request")]
    Request,
    #[error("invalid inference credential material")]
    Material,
    #[error(transparent)]
    Credential(#[from] CredentialError),
    #[error("inference HTTP client initialization failed")]
    Client,
    #[error("inference dispatch failed")]
    Transport,
    #[error("inference HTTP redirect rejected")]
    Redirect,
}

type Result<T> = std::result::Result<T, AdmissionError>;

// Created only by trusted enrollment composition, never project configuration.
// The exact generation-bound Binding is retained, not just its audience UUID.
struct Destination {
    binding: Binding,
    method: Method,
    url: Url,
}

impl Destination {
    fn new(binding: Binding, method: Method, url: Url) -> Result<Self> {
        if url.scheme() != "https" || !Self::valid_url(&url) {
            return Err(AdmissionError::Destination);
        }
        Ok(Self {
            binding,
            method,
            url,
        })
    }

    fn valid_url(url: &Url) -> bool {
        url.host().is_some()
            && url.username().is_empty()
            && url.password().is_none()
            && url.fragment().is_none()
    }

    // Test-only trusted enrollment: no production plaintext dynamic credential path.
    #[cfg(test)]
    fn fixture(binding: Binding, url: Url) -> Result<Self> {
        if url.scheme() != "http"
            || url.host_str() != Some("127.0.0.1")
            || !Self::valid_url(&url)
        {
            return Err(AdmissionError::Destination);
        }
        Ok(Self {
            binding,
            method: Method::POST,
            url,
        })
    }

    fn seal(&self, binding: Binding, request: Request) -> Result<SealedRequest> {
        if self.binding != binding
            || request.method() != &self.method
            || request.url() != &self.url
        {
            return Err(AdmissionError::Destination);
        }
        // This slice supports a serialized bearer request only. No caller-supplied
        // authority/credential headers, streaming body, or arbitrary signer.
        if request.body().and_then(reqwest::Body::as_bytes).is_none()
            || request
                .headers()
                .keys()
                .any(|name| *name != header::CONTENT_TYPE && *name != header::ACCEPT)
        {
            return Err(AdmissionError::Request);
        }
        Ok(SealedRequest(request))
    }
}

struct Sender {
    destination: Destination,
    client: Client,
}

impl Sender {
    fn new(destination: Destination) -> Result<Self> {
        // Never accept a caller-provided client or inherit redirect/retry policy.
        let client = client_builder()
            .no_proxy()
            .build()
            .map_err(|_| AdmissionError::Client)?;
        Ok(Self {
            destination,
            client,
        })
    }

    async fn send(
        &self,
        resolver: &CredentialResolver,
        binding: Binding,
        lease: LeaseRef,
        request: Request,
        deadline: Instant,
        mut cancellation: Cancellation,
    ) -> Result<Response> {
        let mut sealed = self.destination.seal(binding, request)?;
        check_live(deadline, &cancellation)?;
        // Attach only after destination authorization and B's exact revision check.
        resolver.with_current_credential(binding, lease, deadline, |material| {
            check_live(deadline, &cancellation)?;
            sealed
                .0
                .headers_mut()
                .insert(header::AUTHORIZATION, bearer(material)?);
            Ok::<(), AdmissionError>(())
        })??;
        // Final admission: B resamples expiry and checks generation/revision while
        // holding its gate; the callback checks cancellation/deadline after sampling.
        // No lock survives this synchronous operation or spans HTTP I/O.
        resolver.with_current_credential(binding, lease, deadline, |_| {
            check_live(deadline, &cancellation)
        })??;
        // Cancellation after admission can stop local work, not recall bytes already
        // handed to the network. This is not a physical wire atomicity guarantee.
        let response = tokio::select! {
            biased;
            () = cancellation.cancelled() => Err(CredentialError::Cancelled.into()),
            () = tokio::time::sleep_until(deadline) => Err(CredentialError::Deadline.into()),
            response = sealed.dispatch(&self.client) => response.map_err(|_| AdmissionError::Transport),
        }?;
        if response.status().is_redirection() {
            return Err(AdmissionError::Redirect);
        }
        Ok(response)
    }
}

fn check_live(deadline: Instant, cancellation: &Cancellation) -> Result<()> {
    if cancellation.is_cancelled() {
        return Err(CredentialError::Cancelled.into());
    }
    if Instant::now() >= deadline {
        return Err(CredentialError::Deadline.into());
    }
    Ok(())
}

fn bearer(material: &[u8]) -> Result<header::HeaderValue> {
    if material.is_empty()
        || material
            .iter()
            .any(|byte| !matches!(byte, b'!'..=b'~'))
    {
        return Err(AdmissionError::Material);
    }
    let mut bytes = Vec::with_capacity(7 + material.len());
    bytes.extend_from_slice(b"Bearer ");
    bytes.extend_from_slice(material);
    let value = header::HeaderValue::from_bytes(&bytes);
    bytes.fill(0);
    let mut value = value.map_err(|_| AdmissionError::Material)?;
    value.set_sensitive(true);
    Ok(value)
}

#[cfg(test)]
mod tests;
