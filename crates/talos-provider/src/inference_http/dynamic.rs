//! Private, explicit dynamic bearer admission. No vendor source or host enrollment.
pub(super) mod vertex;
use std::{sync::Arc, time::Duration};

use reqwest::{Client, Method, Request, Response, Url, header};
use tokio::time::Instant;

use super::{SealedRequest, client_builder};
use crate::credential_lifecycle::{
    Binding, Cancellation, CredentialError, CredentialResolver, Invalidation, LeaseRef,
};

#[derive(Debug, thiserror::Error)]
enum AdmissionError {
    #[error("image disclosure expired")]
    Disclosure,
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
    #[error("inference authentication rejected")]
    Unauthorized,
    #[error("inference authorization forbidden")]
    Forbidden,
    #[error("inference upstream status {0}")]
    Status(u16),
}

type Result<T> = std::result::Result<T, AdmissionError>;

// The trusted composition binds these identities to one B enrollment generation.
// A selected request carries its own identities; selection cannot create a grant.
// Vendor acquisition and trusted enrollment persistence remain outside C.
#[derive(Clone, Eq, PartialEq)]
struct Authority {
    binding: Binding,
    tenant: uuid::Uuid,
    resource: uuid::Uuid,
    issuer: Url,
    exchange: Url,
}

// Only trusted adapter composition may construct a selection. The buffered
// approval is the adapter's independently authorized final bytes and headers,
// not a snapshot supplied by a project override or catalog entry.
mod selection {
    use super::{AdmissionError, Authority, Request, Result, header};

    pub(super) struct SelectedRequest {
        authority: Authority,
        request: Request,
        reproducible: bool,
    }

    impl SelectedRequest {
        pub(super) fn buffered(
            authority: Authority,
            request: Request,
            approved_body: &[u8],
            approved_headers: &header::HeaderMap,
        ) -> Result<Self> {
            if request.body().and_then(reqwest::Body::as_bytes) != Some(approved_body)
                || request.headers() != approved_headers
            {
                return Err(AdmissionError::Request);
            }
            Ok(Self {
                authority,
                request,
                reproducible: true,
            })
        }

        // The trusted builder transfers the actual one-use body by ownership.
        // No mutable access or replacement is exposed after selection.
        pub(super) fn single_use(authority: Authority, request: Request) -> Result<Self> {
            if !request.body().is_some_and(|body| body.as_bytes().is_none()) {
                return Err(AdmissionError::Request);
            }
            Ok(Self {
                authority,
                request,
                reproducible: false,
            })
        }

        pub(super) fn into_parts(self) -> (Authority, Request, bool) {
            (self.authority, self.request, self.reproducible)
        }
    }
}

use selection::SelectedRequest;

// Created only by trusted enrollment composition, never project configuration.
// The exact generation-bound Binding is retained, not just its audience UUID.
struct Destination {
    authority: Authority,
    method: Method,
    url: Url,
}

impl Destination {
    fn new(authority: Authority, method: Method, url: Url) -> Result<Self> {
        if [&authority.issuer, &authority.exchange, &url]
            .iter()
            .any(|endpoint| endpoint.scheme() != "https" || !Self::valid_url(endpoint))
        {
            return Err(AdmissionError::Destination);
        }
        Self::enrolled(authority, method, url)
    }

    fn enrolled(authority: Authority, method: Method, url: Url) -> Result<Self> {
        // An inference lease must not be used at an acquisition endpoint.
        if url == authority.issuer || url == authority.exchange {
            return Err(AdmissionError::Destination);
        }
        Ok(Self {
            authority,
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
        Self::fixture_with_authority(tests::authority(binding), url)
    }

    #[cfg(test)]
    fn fixture_with_authority(authority: Authority, url: Url) -> Result<Self> {
        if [&authority.issuer, &authority.exchange, &url]
            .iter()
            .any(|endpoint| {
                !Self::valid_url(endpoint)
                    || !(endpoint.scheme() == "https"
                        || (endpoint.scheme() == "http"
                            && endpoint.host_str() == Some("127.0.0.1")))
            })
        {
            return Err(AdmissionError::Destination);
        }
        Self::enrolled(authority, Method::POST, url)
    }

    fn validate(&self, authority: &Authority, request: &Request) -> Result<()> {
        if &self.authority != authority
            || request.method() != self.method
            || request.url() != &self.url
        {
            return Err(AdmissionError::Destination);
        }
        // Consume a serialized or single-use body exactly as supplied. Only a
        // reproducible body can form a replay template. No caller-supplied
        // authority/credential headers or arbitrary signer.
        if request.body().is_none()
            || request
                .headers()
                .keys()
                .any(|name| *name != header::CONTENT_TYPE && *name != header::ACCEPT)
        {
            return Err(AdmissionError::Request);
        }
        Ok(())
    }

    fn seal(&self, authority: &Authority, request: Request) -> Result<SealedRequest> {
        self.validate(authority, &request)?;
        Ok(SealedRequest(request))
    }
}

// Replay authorization is supplied by a trusted adapter, not inferred from JSON,
// HTTP method, cloneability or a project setting. No vendor adapter grants it yet.
#[derive(Clone, Copy, Eq, PartialEq)]
enum ReplayPermission {
    Never,
    AdapterVerified,
}

#[derive(Clone, Copy)]
struct RetryPolicy {
    permission: ReplayPermission,
    max_retries: u32,
    backoff_base_ms: u64,
    backoff_max_ms: u64,
}

// A successful response permanently leaves the replay loop. The consumer may
// read only through this cancellation/deadline gate, never recover or resend.
struct AdmittedResponse {
    response: Option<Response>,
    deadline: Instant,
    cancellation: Cancellation,
}

impl AdmittedResponse {
    #[cfg(test)]
    fn status(&self) -> reqwest::StatusCode {
        self.response.as_ref().expect("live response").status()
    }

    async fn chunk(&mut self) -> Result<Option<bytes::Bytes>> {
        let Some(mut response) = self.response.take() else {
            return Ok(None);
        };
        check_live(self.deadline, &self.cancellation)?;
        let chunk = tokio::select! {
            biased;
            () = self.cancellation.cancelled() => return Err(CredentialError::Cancelled.into()),
            () = tokio::time::sleep_until(self.deadline) => return Err(CredentialError::Deadline.into()),
            result = response.chunk() => result.map_err(|_| AdmissionError::Transport)?,
        };
        check_live(self.deadline, &self.cancellation)?;
        if chunk.is_some() {
            self.response = Some(response);
        }
        Ok(chunk)
    }
}

struct Sender {
    destination: Destination,
    client: Client,
    #[cfg(test)]
    backoff_started: tokio::sync::Notify,
    #[cfg(test)]
    before_admission: Option<tokio::sync::Barrier>,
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
            #[cfg(test)]
            backoff_started: tokio::sync::Notify::new(),
            #[cfg(test)]
            before_admission: None,
        })
    }

    // One logical inference owns one budget. The initial attempt is separate
    // from the remaining retry count, so even u32::MAX needs no addition.
    // Nothing is replayed after a response is returned to the stream consumer.
    async fn send_with_replay(
        &self,
        resolver: &Arc<CredentialResolver>,
        mut lease: LeaseRef,
        selected: SelectedRequest,
        policy: RetryPolicy,
        deadline: Instant,
        mut cancellation: Cancellation,
    ) -> Result<AdmittedResponse> {
        let (authority, request, reproducible) = selected.into_parts();
        self.destination.validate(&authority, &request)?;
        let binding = authority.binding;
        check_live(deadline, &cancellation)?;
        let mut remaining = policy.max_retries;
        let may_replay = reproducible && policy.permission == ReplayPermission::AdapterVerified;
        let mut template = if may_replay && remaining > 0 {
            request.try_clone()
        } else {
            None
        };
        let mut next = request;
        let mut recovered = false;
        loop {
            let outcome = self
                .send(
                    resolver,
                    &authority,
                    lease,
                    next,
                    deadline,
                    cancellation.clone(),
                )
                .await;
            check_live(deadline, &cancellation)?;
            let failure = match outcome {
                Ok(response) => match response.status().as_u16() {
                    200..=299 => {
                        return Ok(AdmittedResponse {
                            response: Some(response),
                            deadline,
                            cancellation,
                        });
                    }
                    401 => AdmissionError::Unauthorized,
                    403 => AdmissionError::Forbidden,
                    status => AdmissionError::Status(status),
                },
                Err(error) => error,
            };
            if remaining == 0 || template.is_none() {
                return Err(failure);
            }
            match failure {
                AdmissionError::Unauthorized if !recovered => {
                    // Spend the single authentication opportunity before acquisition.
                    // A late L1 response cannot remove a current L2.
                    recovered = true;
                    lease =
                        recover(resolver, binding, lease, deadline, cancellation.clone()).await?;
                }
                AdmissionError::Status(429 | 500..=599) | AdmissionError::Transport => {
                    let delay = crate::retry::backoff_delay_ms_with_bounds(
                        policy.max_retries - remaining,
                        policy.backoff_base_ms,
                        policy.backoff_max_ms,
                    );
                    #[cfg(test)]
                    self.backoff_started.notify_one();
                    tokio::select! {
                        biased;
                        () = cancellation.cancelled() => return Err(CredentialError::Cancelled.into()),
                        () = tokio::time::sleep_until(deadline) => return Err(CredentialError::Deadline.into()),
                        () = tokio::time::sleep(Duration::from_millis(delay)) => {}
                    }
                }
                _ => return Err(failure),
            }
            check_live(deadline, &cancellation)?;
            // The unauthenticated template is never exposed or mutated. Every
            // attempt is freshly sealed and reauthorized; never clone a bearer.
            next = template.take().ok_or(AdmissionError::Request)?;
            remaining -= 1;
            if remaining > 0 {
                template = next.try_clone();
            }
        }
    }

    async fn send(
        &self,
        resolver: &CredentialResolver,
        authority: &Authority,
        lease: LeaseRef,
        request: Request,
        deadline: Instant,
        cancellation: Cancellation,
    ) -> Result<Response> {
        self.send_with_images(
            resolver,
            (authority, lease),
            request,
            deadline,
            cancellation,
            &Default::default(),
        )
        .await
    }

    async fn send_with_images(
        &self,
        resolver: &CredentialResolver,
        (authority, lease): (&Authority, LeaseRef),
        request: Request,
        deadline: Instant,
        mut cancellation: Cancellation,
        images: &crate::image_io::ImageDispatch,
    ) -> Result<Response> {
        let mut sealed = self.destination.seal(authority, request)?;
        let binding = authority.binding;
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
        // A test can stop here after credential attachment and outside B's lock.
        #[cfg(test)]
        if let Some(gate) = &self.before_admission {
            gate.wait().await;
            gate.wait().await;
        }
        // The disclosure callback can block. Run outside B's lock, then resample
        // the lease and deadline before handing any bytes to the client.
        images.check().map_err(|_| AdmissionError::Disclosure)?;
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
            () = cancellation.cancelled() => Err(AdmissionError::Credential(CredentialError::Cancelled)),
            () = tokio::time::sleep_until(deadline) => Err(AdmissionError::Credential(CredentialError::Deadline)),
            response = sealed.dispatch(&self.client) => response.map_err(|_| AdmissionError::Transport),
        }?;
        if response.status().is_redirection() {
            return Err(AdmissionError::Redirect);
        }
        Ok(response)
    }
}

// CAS against the lease actually used on the wire. Stale is a valid reason to
// consult B again, not to invalidate the replacement or force a source refresh.
async fn recover(
    resolver: &Arc<CredentialResolver>,
    binding: Binding,
    used: LeaseRef,
    deadline: Instant,
    cancellation: Cancellation,
) -> Result<LeaseRef> {
    check_live(deadline, &cancellation)?;
    match resolver.invalidate_if_current(binding, used)? {
        Invalidation::Revoked => return Err(CredentialError::Revoked.into()),
        Invalidation::Invalidated | Invalidation::Stale => {}
    }
    check_live(deadline, &cancellation)?;
    Ok(resolver.acquire(binding, deadline, cancellation).await?)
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
    if material.is_empty() || material.iter().any(|byte| !matches!(*byte, b'!'..=b'~')) {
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
