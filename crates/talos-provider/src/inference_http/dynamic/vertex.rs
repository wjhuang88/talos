//! Trusted file-backed Vertex enrollment and one final dispatch attempt.
use super::*;
use crate::{
    credential_lifecycle::{
        BindingSpec, CredentialContext, Source, SourceSelection, cancellation_pair,
    },
    gemini_auth::FileGrant,
};
use talos_core::provider::{ProviderError, ProviderResult};
use uuid::Uuid;

pub(crate) struct VertexAdmission {
    context: CredentialContext,
    sender: Sender,
}

fn denied() -> ProviderError {
    ProviderError::AuthenticationFailed("Vertex credential admission failed".into())
}

impl VertexAdmission {
    pub(crate) async fn shutdown(&self, deadline: Instant) -> ProviderResult<()> {
        self.context
            .shutdown(deadline)
            .await
            .map_err(|_| ProviderError::InvalidResponse("Vertex shutdown incomplete".into()))
    }

    pub(crate) fn new(
        grant: FileGrant,
        endpoint: &crate::gemini_transport::VertexEndpoint,
    ) -> ProviderResult<Self> {
        let exchange = Url::parse(grant.endpoint()).map_err(|_| denied())?;
        let url = Url::parse(endpoint.as_str()).map_err(|_| denied())?;
        #[cfg(test)]
        let fixture = exchange.scheme() == "http"
            && exchange.host_str() == Some("127.0.0.1")
            && url.scheme() == "http"
            && url.host_str() == Some("127.0.0.1");
        #[cfg(not(test))]
        let fixture = false;
        if !fixture && grant.endpoint() != "https://oauth2.googleapis.com/token" {
            return Err(denied());
        }
        // The transport creates this once from validated project/location/model components.
        // Clones retain the enrollment, independent transports cannot share a profile.
        let context = CredentialContext::new(Arc::new(grant));
        let resolver = context.resolver();
        let spec = BindingSpec {
            profile: Uuid::new_v4(),
            account: Uuid::new_v4(),
            audience: Uuid::new_v4(),
            source: Uuid::new_v4(),
        };
        resolver
            .replace_profile(spec.profile, &[spec])
            .map_err(|_| denied())?;
        let binding = resolver
            .bind(
                spec,
                SourceSelection::Explicit(&[Source::Dynamic(spec.source)]),
            )
            .map_err(|_| denied())?;
        let authority = Authority {
            binding,
            tenant: spec.account,
            resource: spec.audience,
            issuer: Url::parse("https://accounts.google.com").map_err(|_| denied())?,
            exchange,
        };
        #[cfg(test)]
        if fixture {
            let destination =
                Destination::fixture_with_authority(authority, url).map_err(|_| denied())?;
            return Ok(Self {
                context,
                sender: Sender::new(destination).map_err(|_| denied())?,
            });
        }
        let destination = Destination::new(authority, Method::POST, url).map_err(|_| denied())?;
        Ok(Self {
            context,
            sender: Sender::new(destination).map_err(|_| denied())?,
        })
    }

    pub(crate) async fn send(
        &self,
        request: Request,
        deadline: Instant,
        allow_recovery: bool,
        images: &crate::image_io::ImageDispatch,
    ) -> ProviderResult<Option<Response>> {
        let authority = &self.sender.destination.authority;
        self.sender
            .destination
            .validate(authority, &request)
            .map_err(|_| ProviderError::InvalidResponse("Vertex destination changed".into()))?;
        let buffered = request.body().and_then(|b| b.as_bytes()).is_some();
        let (_guard, cancel) = cancellation_pair();
        let resolver = self.context.resolver();
        let binding = authority.binding;
        let lease = resolver
            .acquire(binding, deadline, cancel.clone())
            .await
            .map_err(|_| denied())?;
        let response = self
            .sender
            .send_with_images(
                &resolver,
                (authority, lease),
                request,
                deadline,
                cancel.clone(),
                images,
            )
            .await
            .map_err(|err| match err {
                AdmissionError::Disclosure => {
                    ProviderError::InvalidResponse("ephemeral image expired before dispatch".into())
                }
                AdmissionError::Transport => {
                    ProviderError::NetworkError("Gemini request failed".into())
                }
                AdmissionError::Redirect => ProviderError::InvalidResponse(
                    "Gemini request rejected; verify protocol, endpoint and credentials".into(),
                ),
                _ => denied(),
            })?;
        check_live(deadline, &cancel).map_err(|_| denied())?;
        if response.status() == reqwest::StatusCode::UNAUTHORIZED
            && allow_recovery
            && buffered
            && invalid_token(response.headers())
        {
            match resolver
                .invalidate_if_current(binding, lease)
                .map_err(|_| denied())?
            {
                Invalidation::Revoked => return Err(denied()),
                Invalidation::Invalidated | Invalidation::Stale => return Ok(None),
            }
        }
        Ok(Some(response))
    }
}

// RFC 6750 section 3.1. Do not replay ambiguous or combined challenges.
fn invalid_token(headers: &header::HeaderMap) -> bool {
    let mut values = headers.get_all(header::WWW_AUTHENTICATE).iter();
    let Some(value) = values.next().and_then(|v| v.to_str().ok()) else {
        return false;
    };
    values.next().is_none()
        && value
            .trim()
            .split_once(' ')
            .is_some_and(|(scheme, params)| {
                scheme.eq_ignore_ascii_case("Bearer") && params.trim() == r#"error="invalid_token""#
            })
}

#[cfg(test)]
mod tests {
    use super::invalid_token;
    use reqwest::header::{HeaderMap, HeaderValue, WWW_AUTHENTICATE};
    #[test]
    fn vertex_only_recovers_one_explicit_invalid_token_challenge() {
        let mut headers = HeaderMap::new();
        assert!(!invalid_token(&headers));
        for value in [
            "Bearer",
            r#"Basic error="invalid_token""#,
            r#"Bearer error="insufficient_scope""#,
            r#"Bearer error="invalid_token", Basic realm="other""#,
        ] {
            headers.insert(WWW_AUTHENTICATE, HeaderValue::from_static(value));
            assert!(!invalid_token(&headers));
        }
        let challenge = HeaderValue::from_static(r#"bearer error="invalid_token""#);
        headers.insert(WWW_AUTHENTICATE, challenge.clone());
        assert!(invalid_token(&headers));
        headers.append(WWW_AUTHENTICATE, challenge);
        assert!(!invalid_token(&headers));
    }
}
