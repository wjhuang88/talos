use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, AtomicUsize, Ordering},
    },
    time::Duration,
};

use super::*;
use crate::credential_lifecycle::{
    AcquiredCredential, BindingSpec, ClockSample, CredentialClock, CredentialContext,
    CredentialMaterial, CredentialResult, CredentialSource, Source, SourceSelection,
    cancellation_pair,
};
use uuid::Uuid;

const CANARY: &[u8] = b"i340-synthetic-bearer";
const PAYLOAD: &str = r#"{"model":"fixture"}"#;

#[derive(Default)]
struct Clock {
    elapsed: AtomicU64,
    cancel_on_sample: Mutex<Option<(usize, tokio::sync::watch::Sender<bool>)>>,
}

impl CredentialClock for Clock {
    fn sample(&self) -> CredentialResult<ClockSample> {
        let mut gate = self.cancel_on_sample.lock().expect("clock gate");
        if let Some((skip, sender)) = gate.as_mut() {
            if *skip == 0 {
                sender.send_replace(true);
                *gate = None;
            } else {
                *skip -= 1;
            }
        }
        let elapsed = self.elapsed.load(Ordering::SeqCst);
        Ok(ClockSample {
            monotonic: Duration::from_secs(elapsed),
            wall: Duration::from_secs(1000 + elapsed),
        })
    }
}

#[derive(Default)]
struct SyntheticSource(AtomicUsize);

#[async_trait::async_trait]
impl CredentialSource for SyntheticSource {
    async fn acquire(
        &self,
        _binding: Binding,
        _cancellation: Cancellation,
        _deadline: Instant,
    ) -> CredentialResult<AcquiredCredential> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Ok(AcquiredCredential {
            material: CredentialMaterial::new(CANARY)?,
            ttl: Some(Duration::from_secs(100)),
            absolute_expiry: None,
        })
    }
}

struct Fixture {
    _context: CredentialContext,
    resolver: Arc<CredentialResolver>,
    source: Arc<SyntheticSource>,
    clock: Arc<Clock>,
    binding: Binding,
    spec: BindingSpec,
}

impl Fixture {
    fn new() -> Self {
        let source = Arc::new(SyntheticSource::default());
        let clock = Arc::new(Clock::default());
        let context = CredentialContext::with_clock(source.clone(), clock.clone());
        let resolver = context.resolver();
        let spec = BindingSpec {
            profile: Uuid::new_v4(),
            account: Uuid::new_v4(),
            audience: Uuid::new_v4(),
            source: Uuid::new_v4(),
        };
        resolver
            .replace_profile(spec.profile, &[spec])
            .expect("trusted enrollment");
        let binding = resolver
            .bind(spec, SourceSelection::Explicit(&[Source::Dynamic(spec.source)]))
            .expect("binding");
        Self {
            _context: context,
            resolver,
            source,
            clock,
            binding,
            spec,
        }
    }

    async fn lease(&self) -> LeaseRef {
        let (_sender, cancellation) = cancellation_pair();
        self.resolver
            .acquire(self.binding, deadline(), cancellation)
            .await
            .expect("synthetic lease")
    }
}

fn deadline() -> Instant {
    Instant::now() + Duration::from_secs(5)
}

fn endpoint(server: &mockito::Server) -> Url {
    Url::parse(&format!("{}/inference?wire=one", server.url())).expect("fixture URL")
}

fn request(url: Url) -> Request {
    Client::new()
        .post(url)
        .header(header::CONTENT_TYPE, "application/json")
        .body(PAYLOAD)
        .build()
        .expect("serialized fixture")
}

#[test]
fn production_destination_requires_https_and_exact_request_identity() {
    let fixture = Fixture::new();
    let approved = Url::parse("https://example.invalid:8443/inference?wire=one").unwrap();
    let destination = Destination::new(fixture.binding, Method::POST, approved.clone()).unwrap();
    assert!(destination.seal(fixture.binding, request(approved)).is_ok());

    for url in [
        "http://127.0.0.1/inference",
        "http://example.invalid/inference",
        "https://user@example.invalid/inference",
        "https://example.invalid/inference#fragment",
    ] {
        assert!(matches!(
            Destination::new(fixture.binding, Method::POST, Url::parse(url).unwrap()),
            Err(AdmissionError::Destination)
        ));
    }

    for url in [
        "http://example.invalid:8443/inference?wire=one",
        "https://elsewhere.invalid:8443/inference?wire=one",
        "https://example.invalid:8444/inference?wire=one",
        "https://example.invalid:8443/elsewhere?wire=one",
        "https://example.invalid:8443/inference?wire=two",
    ] {
        assert!(matches!(
            destination.seal(fixture.binding, request(Url::parse(url).unwrap())),
            Err(AdmissionError::Destination)
        ));
    }

    let other = Fixture::new();
    let mut request = request(destination.url.clone());
    assert!(matches!(
        destination.seal(other.binding, request.try_clone().unwrap()),
        Err(AdmissionError::Destination)
    ));
    *request.method_mut() = Method::GET;
    assert!(matches!(
        destination.seal(fixture.binding, request),
        Err(AdmissionError::Destination)
    ));
}

#[tokio::test]
async fn dynamic_wire_positive_and_destination_substitution() {
    let fixture = Fixture::new();
    let lease = fixture.lease().await;
    let mut a = mockito::Server::new_async().await;
    let mut b = mockito::Server::new_async().await;
    let expected = a
        .mock("POST", "/inference")
        .match_query(mockito::Matcher::Exact("wire=one".into()))
        .match_header("authorization", "Bearer i340-synthetic-bearer")
        .match_body(PAYLOAD)
        .with_status(200)
        .expect(1)
        .create_async()
        .await;
    let forbidden = b
        .mock("POST", mockito::Matcher::Any)
        .expect(0)
        .create_async()
        .await;
    let sender = Sender::new(Destination::fixture(fixture.binding, endpoint(&a)).unwrap()).unwrap();
    let (_cancel, signal) = cancellation_pair();
    let result = sender
        .send(
            &fixture.resolver,
            fixture.binding,
            lease,
            request(endpoint(&b)),
            deadline(),
            signal.clone(),
        )
        .await;
    assert!(matches!(result, Err(AdmissionError::Destination)));
    let response = sender
        .send(
            &fixture.resolver,
            fixture.binding,
            lease,
            request(endpoint(&a)),
            deadline(),
            signal,
        )
        .await
        .expect("admitted wire dispatch");
    assert_eq!(response.status(), reqwest::StatusCode::OK);
    expected.assert_async().await;
    forbidden.assert_async().await;
    assert_eq!(fixture.source.0.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn dynamic_rejections_never_send() {
    for case in 0..9 {
        let fixture = Fixture::new();
        let lease = fixture.lease().await;
        let mut a = mockito::Server::new_async().await;
        let forbidden = a
            .mock("POST", mockito::Matcher::Any)
            .expect(0)
            .create_async()
            .await;
        let sender =
            Sender::new(Destination::fixture(fixture.binding, endpoint(&a)).unwrap()).unwrap();
        let (cancel, signal) = cancellation_pair();
        let mut expires = deadline();
        let mut req = request(endpoint(&a));
        let other = Fixture::new();
        let mut resolver = &*fixture.resolver;
        let expected = match case {
            0 => {
                cancel.send_replace(true);
                CredentialError::Cancelled
            }
            1 => {
                expires = Instant::now();
                CredentialError::Deadline
            }
            2 => {
                fixture.resolver.revoke_profile(fixture.spec.profile).unwrap();
                CredentialError::Revoked
            }
            3 => {
                fixture.clock.elapsed.store(100, Ordering::SeqCst);
                CredentialError::Stale
            }
            4 => {
                fixture
                    .resolver
                    .invalidate_if_current(fixture.binding, lease)
                    .unwrap();
                CredentialError::Stale
            }
            5 | 6 => {
                *fixture.clock.cancel_on_sample.lock().expect("clock gate") =
                    Some((case - 5, cancel.clone()));
                CredentialError::Cancelled
            }
            7 => {
                fixture
                    .resolver
                    .replace_profile(fixture.spec.profile, &[fixture.spec])
                    .expect("replace generation");
                CredentialError::Revoked
            }
            _ => {
                resolver = &other.resolver;
                CredentialError::Revoked
            }
        };
        // Preexisting authority/credential headers also fail before B or HTTP.
        if case == 0 {
            req.headers_mut()
                .insert(header::HOST, header::HeaderValue::from_static("other.invalid"));
            let result = sender
                .send(resolver, fixture.binding, lease, req, expires, signal.clone())
                .await;
            assert!(matches!(result, Err(AdmissionError::Request)));
            req = request(endpoint(&a));
        }
        let result = sender
            .send(resolver, fixture.binding, lease, req, expires, signal)
            .await;
        assert!(
            matches!(result, Err(AdmissionError::Credential(error)) if error == expected),
            "case {case}: unexpected admission outcome"
        );
        forbidden.assert_async().await;
        assert_eq!(fixture.source.0.load(Ordering::SeqCst), 1);
    }
}

#[tokio::test]
async fn dynamic_redirect_does_not_forward_bearer_or_read_body() {
    let fixture = Fixture::new();
    let lease = fixture.lease().await;
    let mut a = mockito::Server::new_async().await;
    let mut b = mockito::Server::new_async().await;
    let forbidden = b
        .mock("POST", mockito::Matcher::Any)
        .expect(0)
        .create_async()
        .await;
    let redirect = a
        .mock("POST", "/inference")
        .match_query(mockito::Matcher::Exact("wire=one".into()))
        .match_header("authorization", "Bearer i340-synthetic-bearer")
        .with_status(307)
        .with_header("Location", endpoint(&b).as_str())
        .with_body(CANARY)
        .expect(1)
        .create_async()
        .await;
    let sender = Sender::new(Destination::fixture(fixture.binding, endpoint(&a)).unwrap()).unwrap();
    let (_cancel, signal) = cancellation_pair();
    let error = sender
        .send(
            &fixture.resolver,
            fixture.binding,
            lease,
            request(endpoint(&a)),
            deadline(),
            signal,
        )
        .await
        .expect_err("redirect rejected");
    assert!(matches!(error, AdmissionError::Redirect));
    assert_eq!(error.to_string(), "inference HTTP redirect rejected");
    redirect.assert_async().await;
    forbidden.assert_async().await;
}
