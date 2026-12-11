//! Private hosted MCP HTTP mode. Shares SearchTransport's actual authority,
//! DNS, proxy and connection fence; never creates an independent HTTP client.
//! No vendor endpoints or route registration.

use super::*;
use reqwest::header::{CONTENT_LENGTH, CONTENT_TYPE, HeaderMap};

pub(super) const MAX_RESPONSE_BYTES: usize = 64 * 1024;
const MAX_INVOCATION_BYTES: usize = 256 * 1024;
const MAX_POST_BYTES: usize = 16 * 1024;
const MAX_OUTBOUND_BYTES: usize = 64 * 1024;
const MAX_POSTS: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::search_backend) enum HostedPhase {
    Initialize,
    Established,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::search_backend) enum HostedMedia {
    Json,
    Sse,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub(in crate::search_backend) enum HostedPostError {
    #[error(transparent)]
    Transport(#[from] TransportError),
    #[error("hosted_mcp_invalid_response_metadata")]
    Protocol,
    #[error("hosted_mcp_outbound_limit")]
    OutboundLimit,
}

pub(in crate::search_backend) struct HostedResponse {
    pub(in crate::search_backend) status: u16,
    pub(in crate::search_backend) media: Option<HostedMedia>,
    pub(in crate::search_backend) body: Vec<u8>,
}

impl std::fmt::Debug for HostedResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("HostedResponse(<redacted>)")
    }
}

/// Bound to one admitted manifest, fixed endpoint and shared running budget.
/// Sequential mutable access prevents concurrent or detached POSTs on this carrier.
pub(in crate::search_backend) struct HostedTransport {
    inner: SearchTransport,
    endpoint: Url,
    posts: usize,
    outbound: usize,
}

impl HostedTransport {
    pub(in crate::search_backend) fn new(
        manifest: ToolNetworkManifest,
        endpoint: Url,
        authority: Arc<dyn ToolNetworkAuthority>,
        dns: Arc<dyn SearchDns>,
        proxy: Option<Arc<TransportProxy>>,
    ) -> Result<Self, HostedPostError> {
        Self::validate_scope(&manifest, &endpoint)?;
        let budget = Arc::new(TransportBudget::new(
            Duration::from_secs(30),
            MAX_POSTS * 2,
            MAX_INVOCATION_BYTES,
        )?);
        let inner = SearchTransport::new_with_proxy(manifest, authority, budget, dns, proxy)?;
        Ok(Self {
            inner,
            endpoint,
            posts: 0,
            outbound: 0,
        })
    }

    /// Validate the fixed POST scope before the caller obtains authority.
    pub(in crate::search_backend) fn validate_scope(
        manifest: &ToolNetworkManifest,
        endpoint: &Url,
    ) -> Result<(), HostedPostError> {
        if manifest.scope().redirect_limit() != 0 || endpoint.query().is_some() {
            return Err(TransportError::InvalidRequest.into());
        }
        let destination = request_endpoint(endpoint, &Method::POST)?;
        if manifest.scope().endpoints() != std::slice::from_ref(&destination) {
            return Err(TransportError::Unauthorized.into());
        }
        Ok(())
    }

    pub(in crate::search_backend) fn check_live(&self) -> Result<(), HostedPostError> {
        self.inner.budget.check_live()?;
        Ok(())
    }

    /// The owning invocation prepares bounded serialized bytes before approval.
    /// This consuming send step does not reconstruct input or accept a new URL.
    pub(in crate::search_backend) async fn post(
        &mut self,
        phase: HostedPhase,
        body: Vec<u8>,
    ) -> Result<HostedResponse, HostedPostError> {
        self.check_live()?;
        if self.inner.manifest.scope().redirect_limit() != 0 {
            return Err(TransportError::InvalidRequest.into());
        }
        if self.posts >= MAX_POSTS {
            return Err(TransportError::RequestLimit.into());
        }
        if body.is_empty() || body.len() > MAX_POST_BYTES {
            return Err(HostedPostError::OutboundLimit);
        }
        let outbound = self
            .outbound
            .checked_add(body.len())
            .filter(|bytes| *bytes <= MAX_OUTBOUND_BYTES)
            .ok_or(HostedPostError::OutboundLimit)?;
        self.outbound = outbound;
        self.posts += 1;
        let options = ExecutionOptions {
            authorization: None,
            status_only: false,
            hosted: Some(phase),
        };
        let result = timeout_at(
            self.inner.budget.deadline,
            self.inner.execute_inner(
                self.endpoint.clone(),
                Method::POST,
                Some(body),
                BodyFormat::Json,
                None,
                options,
            ),
        )
        .await
        .map_err(|_| TransportError::Deadline)?;
        self.check_live()?;
        let response = result?;
        Ok(HostedResponse {
            status: response.response.status,
            media: response.hosted_media?,
            body: response.response.body,
        })
    }

    #[cfg(test)]
    pub(super) fn trust_fixture_root(&mut self, root: reqwest::Certificate) {
        self.inner.fixture_roots.push(root);
    }

    #[cfg(test)]
    pub(super) fn received_bytes(&self) -> usize {
        self.inner.budget.bytes.load(Ordering::Relaxed)
    }
}

/// Reject stateful sessions and ambiguous or unsupported media before body use.
/// HTTP error statuses are handled by the caller without collecting their bodies.
pub(super) fn response_media(
    headers: &HeaderMap,
    status: u16,
) -> Result<Option<HostedMedia>, HostedPostError> {
    if headers.contains_key("mcp-session-id") || headers.contains_key("www-authenticate") {
        return Err(HostedPostError::Protocol);
    }
    let content_types = headers.get_all(CONTENT_TYPE);
    let mut values = content_types.iter();
    let Some(value) = values.next() else {
        return if status == 202 {
            Ok(None)
        } else {
            Err(HostedPostError::Protocol)
        };
    };
    if values.next().is_some() {
        return Err(HostedPostError::Protocol);
    }
    let text = value.to_str().map_err(|_| HostedPostError::Protocol)?;
    let mut parts = text.split(';');
    let media = parts.next().unwrap_or_default().trim();
    let media = if media.eq_ignore_ascii_case("application/json") {
        HostedMedia::Json
    } else if media.eq_ignore_ascii_case("text/event-stream") {
        HostedMedia::Sse
    } else {
        return Err(HostedPostError::Protocol);
    };
    if let Some(parameter) = parts.next() {
        let (name, value) = parameter.split_once('=').ok_or(HostedPostError::Protocol)?;
        let value = value.trim();
        if !name.trim().eq_ignore_ascii_case("charset")
            || !(value.eq_ignore_ascii_case("utf-8") || value.eq_ignore_ascii_case("\"utf-8\""))
            || parts.next().is_some()
        {
            return Err(HostedPostError::Protocol);
        }
    }
    Ok(Some(media))
}

/// Header length is advisory, not a substitute for the shared streamed-byte
/// reservation. Fail early when an explicit length cannot fit the remaining budget.
pub(super) fn check_content_length(
    headers: &HeaderMap,
    budget: &TransportBudget,
) -> Result<(), TransportError> {
    let content_lengths = headers.get_all(CONTENT_LENGTH);
    let mut lengths = content_lengths.iter();
    if let Some(value) = lengths.next() {
        if lengths.next().is_some() {
            return Err(TransportError::Request);
        }
        let length = value
            .to_str()
            .ok()
            .and_then(|text| text.parse::<usize>().ok())
            .ok_or(TransportError::Request)?;
        let remaining = budget
            .max_bytes
            .saturating_sub(budget.bytes.load(Ordering::Relaxed));
        if length > MAX_RESPONSE_BYTES || length > remaining {
            return Err(TransportError::ResponseLimit);
        }
    }
    Ok(())
}
