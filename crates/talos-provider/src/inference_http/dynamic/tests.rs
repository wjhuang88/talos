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

mod concurrency;

const CANARY: &[u8] = b"i340-synthetic-bearer";
const CANARY_L2: &[u8] = b"i340-synthetic-replacement";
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
        let revision = self.0.fetch_add(1, Ordering::SeqCst);
        let material = if revision == 0 { CANARY } else { CANARY_L2 };
        Ok(AcquiredCredential {
            material: CredentialMaterial::new(material)?,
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
            .bind(
                spec,
                SourceSelection::Explicit(&[Source::Dynamic(spec.source)]),
            )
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

pub(super) fn authority(binding: Binding) -> Authority {
    Authority {
        binding,
        tenant: Uuid::from_u128(1),
        resource: Uuid::from_u128(2),
        issuer: Url::parse("https://issuer.invalid").expect("issuer"),
        exchange: Url::parse("https://exchange.invalid/token").expect("exchange"),
    }
}

fn selected(binding: Binding, request: Request) -> SelectedRequest {
    selected_with_authority(authority(binding), request)
}

fn selected_with_authority(authority: Authority, request: Request) -> SelectedRequest {
    if request.body().and_then(reqwest::Body::as_bytes).is_none() {
        return SelectedRequest::single_use(authority, request).expect("one-use fixture");
    }
    let headers = request.headers().clone();
    SelectedRequest::buffered(authority, request, PAYLOAD.as_bytes(), &headers)
        .expect("approved fixture bytes")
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
    let approved =
        Url::parse("https://example.invalid:8443/inference?wire=one").expect("approved URL");
    let destination = Destination::new(authority(fixture.binding), Method::POST, approved.clone())
        .expect("approved destination");
    assert!(
        destination
            .seal(&authority(fixture.binding), request(approved))
            .is_ok()
    );

    for url in [
        "http://127.0.0.1/inference",
        "http://example.invalid/inference",
        "https://user@example.invalid/inference",
        "https://example.invalid/inference#fragment",
    ] {
        assert!(matches!(
            Destination::new(
                authority(fixture.binding),
                Method::POST,
                Url::parse(url).expect("parse rejected destination")
            ),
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
            destination.seal(
                &authority(fixture.binding),
                request(Url::parse(url).expect("parse mismatched request URL"))
            ),
            Err(AdmissionError::Destination)
        ));
    }

    let other = Fixture::new();
    let mut request = request(destination.url.clone());
    assert!(matches!(
        destination.seal(
            &authority(other.binding),
            request.try_clone().expect("clone replayable request")
        ),
        Err(AdmissionError::Destination)
    ));
    *request.method_mut() = Method::GET;
    assert!(matches!(
        destination.seal(&authority(fixture.binding), request),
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
    let sender = Sender::new(
        Destination::fixture(fixture.binding, endpoint(&a)).expect("loopback destination"),
    )
    .expect("build sender");
    let (_cancel, signal) = cancellation_pair();
    let result = sender
        .send(
            &fixture.resolver,
            &authority(fixture.binding),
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
            &authority(fixture.binding),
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
        let sender = Sender::new(
            Destination::fixture(fixture.binding, endpoint(&a)).expect("loopback destination"),
        )
        .expect("build sender");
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
                fixture
                    .resolver
                    .revoke_profile(fixture.spec.profile)
                    .expect("revoke profile");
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
                    .expect("invalidate current lease");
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
            req.headers_mut().insert(
                header::HOST,
                header::HeaderValue::from_static("other.invalid"),
            );
            let result = sender
                .send(
                    resolver,
                    &authority(fixture.binding),
                    lease,
                    req,
                    expires,
                    signal.clone(),
                )
                .await;
            assert!(matches!(result, Err(AdmissionError::Request)));
            req = request(endpoint(&a));
        }
        let result = sender
            .send(
                resolver,
                &authority(fixture.binding),
                lease,
                req,
                expires,
                signal,
            )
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
    let sender = Sender::new(
        Destination::fixture(fixture.binding, endpoint(&a)).expect("loopback destination"),
    )
    .expect("build sender");
    let (_cancel, signal) = cancellation_pair();
    let error = sender
        .send(
            &fixture.resolver,
            &authority(fixture.binding),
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

fn policy(permission: ReplayPermission, max_retries: u32) -> RetryPolicy {
    RetryPolicy {
        permission,
        max_retries,
        backoff_base_ms: 0,
        backoff_max_ms: 0,
    }
}

// All statuses are tied to the exact observed revision header and body.
// Each separate scenario owns its server, lease context, and request budget.
#[tokio::test]
async fn auth_and_transport_share_one_wire_budget() {
    for (statuses, max_retries, permission, expected_status, acquisitions) in [
        (vec![401, 200], 1, ReplayPermission::AdapterVerified, 200, 2),
        (vec![401, 401], 2, ReplayPermission::AdapterVerified, 401, 2),
        (vec![403], 2, ReplayPermission::AdapterVerified, 403, 1),
        (vec![401], 0, ReplayPermission::AdapterVerified, 401, 1),
        (vec![401], 2, ReplayPermission::Never, 401, 1),
        (vec![500], 2, ReplayPermission::Never, 500, 1),
        (
            vec![500, 401, 200],
            2,
            ReplayPermission::AdapterVerified,
            200,
            2,
        ),
        (
            vec![401, 500, 200],
            2,
            ReplayPermission::AdapterVerified,
            200,
            2,
        ),
        (vec![500, 401], 1, ReplayPermission::AdapterVerified, 401, 1),
        (vec![401, 500], 1, ReplayPermission::AdapterVerified, 500, 2),
        (vec![429, 200], 1, ReplayPermission::AdapterVerified, 200, 1),
    ] {
        let fixture = Fixture::new();
        let lease = fixture.lease().await;
        let mut server = mockito::Server::new_async().await;
        let mut mocks = Vec::new();
        let mut replaced = false;
        for &status in &statuses {
            let credential = if replaced {
                "Bearer i340-synthetic-replacement"
            } else {
                "Bearer i340-synthetic-bearer"
            };
            let mock = server
                .mock("POST", "/inference")
                .match_query(mockito::Matcher::Exact("wire=one".into()))
                .match_header("authorization", credential)
                .match_body(PAYLOAD)
                .with_status(status)
                .with_body("untrusted upstream i340-synthetic-bearer")
                .expect(1)
                .create_async()
                .await;
            mocks.push(mock);
            if status == 401 {
                replaced = true;
            }
        }
        let destination = Destination::fixture(fixture.binding, endpoint(&server))
            .expect("approved test destination");
        let sender = Sender::new(destination).expect("client");
        let (_cancel, signal) = cancellation_pair();
        let result = sender
            .send_with_replay(
                &fixture.resolver,
                lease,
                selected(fixture.binding, request(endpoint(&server))),
                policy(permission, max_retries),
                deadline(),
                signal,
            )
            .await;
        let actual = match result {
            Ok(response) => response.status().as_u16(),
            Err(AdmissionError::Unauthorized) => 401,
            Err(AdmissionError::Forbidden) => 403,
            Err(AdmissionError::Status(status)) => status,
            Err(_) => panic!("unexpected replay outcome"),
        };
        assert_eq!(actual, expected_status, "scenario {statuses:?}");
        for mock in mocks {
            mock.assert_async().await;
        }
        assert_eq!(fixture.source.0.load(Ordering::SeqCst), acquisitions);
        assert!(statuses.len() <= max_retries as usize + 1);
    }
}

#[tokio::test]
async fn late_401_revision_recovery_preserves_replacement() {
    let fixture = Fixture::new();
    let l1 = fixture.lease().await;
    let mut server = mockito::Server::new_async().await;
    let first = server
        .mock("POST", "/inference")
        .match_query(mockito::Matcher::Exact("wire=one".into()))
        .match_header("authorization", "Bearer i340-synthetic-bearer")
        .match_body(PAYLOAD)
        .with_status(401)
        .expect(1)
        .create_async()
        .await;
    let second = server
        .mock("POST", "/inference")
        .match_query(mockito::Matcher::Exact("wire=one".into()))
        .match_header("authorization", "Bearer i340-synthetic-replacement")
        .match_body(PAYLOAD)
        .with_status(200)
        .expect(1)
        .create_async()
        .await;
    let destination = Destination::fixture(fixture.binding, endpoint(&server))
        .expect("approved test destination");
    let sender = Sender::new(destination).expect("client");
    let (_cancel, signal) = cancellation_pair();
    let response = sender
        .send(
            &fixture.resolver,
            &authority(fixture.binding),
            l1,
            request(endpoint(&server)),
            deadline(),
            signal.clone(),
        )
        .await
        .expect("first response");
    assert_eq!(response.status(), 401);
    first.assert_async().await;
    // Explicit ordering: install L2 before processing L1's authentication failure.
    // No sleep-based race and no mock of the B resolver.
    assert_eq!(
        fixture.resolver.invalidate_if_current(fixture.binding, l1),
        Ok(Invalidation::Invalidated)
    );
    let l2 = fixture.lease().await;
    assert_ne!(l1, l2);
    let recovered = recover(
        &fixture.resolver,
        fixture.binding,
        l1,
        deadline(),
        signal.clone(),
    )
    .await
    .expect("stale recovery reuses current lease");
    assert_eq!(recovered, l2);
    assert_eq!(fixture.source.0.load(Ordering::SeqCst), 2);
    let response = sender
        .send(
            &fixture.resolver,
            &authority(fixture.binding),
            recovered,
            request(endpoint(&server)),
            deadline(),
            signal.clone(),
        )
        .await
        .expect("replacement request");
    assert_eq!(response.status(), 200);
    second.assert_async().await;
    fixture
        .resolver
        .revoke_profile(fixture.spec.profile)
        .expect("revoke enrollment");
    let result = recover(&fixture.resolver, fixture.binding, l1, deadline(), signal).await;
    assert!(matches!(
        result,
        Err(AdmissionError::Credential(CredentialError::Revoked))
    ));
    assert_eq!(fixture.source.0.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn deadline_during_backoff_prevents_second_dispatch() {
    let fixture = Fixture::new();
    let lease = fixture.lease().await;
    let mut server = mockito::Server::new_async().await;
    let first = server
        .mock("POST", "/inference")
        .match_query(mockito::Matcher::Exact("wire=one".into()))
        .match_header("authorization", "Bearer i340-synthetic-bearer")
        .match_body(PAYLOAD)
        .with_status(429)
        .expect(1)
        .create_async()
        .await;
    let destination = Destination::fixture(fixture.binding, endpoint(&server))
        .expect("approved test destination");
    let sender = Sender::new(destination).expect("client");
    let (_cancel, signal) = cancellation_pair();
    let mut retry = policy(ReplayPermission::AdapterVerified, 2);
    retry.backoff_base_ms = 60_000;
    retry.backoff_max_ms = 60_000;
    let result = tokio::time::timeout(
        Duration::from_secs(10),
        sender.send_with_replay(
            &fixture.resolver,
            lease,
            selected(fixture.binding, request(endpoint(&server))),
            retry,
            deadline(),
            signal,
        ),
    )
    .await
    .expect("bounded logical operation");
    assert!(matches!(
        result,
        Err(AdmissionError::Credential(CredentialError::Deadline))
    ));
    first.assert_async().await;
    assert_eq!(fixture.source.0.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn single_use_body_is_sent_once_without_auth_recovery() {
    assert_single_use_failure(401).await;
}

#[tokio::test]
async fn single_use_body_is_not_replayed_on_retryable_status() {
    assert_single_use_failure(429).await;
    assert_single_use_failure(500).await;
}

async fn assert_single_use_failure(status: u16) {
    let fixture = Fixture::new();
    let lease = fixture.lease().await;
    let mut server = mockito::Server::new_async().await;
    let first = server
        .mock("POST", "/inference")
        .match_query(mockito::Matcher::Exact("wire=one".into()))
        .match_header("authorization", "Bearer i340-synthetic-bearer")
        .match_body(PAYLOAD)
        .with_status(status.into())
        .expect(1)
        .create_async()
        .await;
    let forbidden = server
        .mock("POST", "/inference")
        .match_query(mockito::Matcher::Exact("wire=one".into()))
        .match_header("authorization", "Bearer i340-synthetic-replacement")
        .expect(0)
        .create_async()
        .await;
    let reads = Arc::new(AtomicUsize::new(0));
    let body_reads = reads.clone();
    let body = reqwest::Body::wrap_stream(futures_util::stream::once(async move {
        body_reads.fetch_add(1, Ordering::SeqCst);
        Ok::<_, std::io::Error>(bytes::Bytes::from_static(PAYLOAD.as_bytes()))
    }));
    let mut req = request(endpoint(&server));
    *req.body_mut() = Some(body);
    assert!(req.try_clone().is_none());
    let destination = Destination::fixture(fixture.binding, endpoint(&server))
        .expect("approved test destination");
    let sender = Sender::new(destination).expect("client");
    let (_cancel, signal) = cancellation_pair();
    let result = sender
        .send_with_replay(
            &fixture.resolver,
            lease,
            selected(fixture.binding, req),
            policy(ReplayPermission::AdapterVerified, 2),
            deadline(),
            signal,
        )
        .await;
    match status {
        401 => assert!(matches!(result, Err(AdmissionError::Unauthorized))),
        _ => assert!(matches!(result, Err(AdmissionError::Status(code)) if code == status)),
    }
    first.assert_async().await;
    forbidden.assert_async().await;
    assert_eq!(reads.load(Ordering::SeqCst), 1);
    assert_eq!(fixture.source.0.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn enrolled_binding_substitutions_do_not_reach_transport() {
    let fixture = Fixture::new();
    let base = fixture.spec;
    let account = BindingSpec {
        account: Uuid::new_v4(),
        ..base
    };
    let audience = BindingSpec {
        audience: Uuid::new_v4(),
        ..base
    };
    let source = BindingSpec {
        source: Uuid::new_v4(),
        ..base
    };
    let profile = BindingSpec {
        profile: Uuid::new_v4(),
        ..base
    };
    // Enroll all variants legitimately in the same resolver, so rejection
    // specifically exercises C's exact destination binding, not B's intake.
    fixture
        .resolver
        .replace_profile(base.profile, &[base, account, audience, source])
        .expect("trusted same-profile bindings");
    fixture
        .resolver
        .replace_profile(profile.profile, &[profile])
        .expect("trusted alternate profile");
    let bind = |spec: BindingSpec| {
        fixture
            .resolver
            .bind(
                spec,
                SourceSelection::Explicit(&[Source::Dynamic(spec.source)]),
            )
            .expect("legitimate enrolled binding")
    };
    let binding = bind(base);
    let (_cancel, signal) = cancellation_pair();
    let lease = fixture
        .resolver
        .acquire(binding, deadline(), signal.clone())
        .await
        .expect("base lease");
    let mut server = mockito::Server::new_async().await;
    let forbidden = server
        .mock("POST", mockito::Matcher::Any)
        .expect(0)
        .create_async()
        .await;
    let destination =
        Destination::fixture(binding, endpoint(&server)).expect("approved destination");
    let sender = Sender::new(destination).expect("client");
    for alternate in [account, audience, source, profile] {
        let result = sender
            .send(
                &fixture.resolver,
                &authority(bind(alternate)),
                lease,
                request(endpoint(&server)),
                deadline(),
                signal.clone(),
            )
            .await;
        assert!(matches!(result, Err(AdmissionError::Destination)));
    }
    forbidden.assert_async().await;
    assert_eq!(fixture.source.0.load(Ordering::SeqCst), 1);
    fixture
        .resolver
        .validate_current(binding, lease, deadline())
        .expect("base lease preserved");
}

#[tokio::test]
async fn terminal_dynamic_diagnostics_discard_upstream_echoes() {
    for status in [401, 403, 429, 500] {
        let fixture = Fixture::new();
        let lease = fixture.lease().await;
        let mut server = mockito::Server::new_async().await;
        let mock = server
            .mock("POST", "/inference")
            .match_query(mockito::Matcher::Exact("wire=one".into()))
            .match_header("authorization", "Bearer i340-synthetic-bearer")
            .with_status(status)
            .with_header("X-Fixture-Echo", "i340-synthetic-bearer")
            .with_header("Content-Type", "application/json")
            .with_body(
                r#"{"error":{"message":"upstream-echo","details":{"authorization":"Bearer i340-synthetic-bearer"}}}"#,
            )
            .expect(1)
            .create_async()
            .await;
        let destination =
            Destination::fixture(fixture.binding, endpoint(&server)).expect("approved destination");
        let sender = Sender::new(destination).expect("client");
        let (_cancel, signal) = cancellation_pair();
        let result = sender
            .send_with_replay(
                &fixture.resolver,
                lease,
                selected(fixture.binding, request(endpoint(&server))),
                policy(ReplayPermission::Never, 2),
                deadline(),
                signal,
            )
            .await;
        let error = match result {
            Err(error) => error,
            Ok(_) => panic!("expected terminal status"),
        };
        let expected: String = match status {
            401 => "inference authentication rejected".into(),
            403 => "inference authorization forbidden".into(),
            _ => format!("inference upstream status {status}"),
        };
        assert_eq!(error.to_string(), expected);
        for diagnostic in [error.to_string(), format!("{error:?}")] {
            assert!(!diagnostic.contains("i340-synthetic-bearer"));
            assert!(!diagnostic.contains("upstream-echo"));
        }
        assert!(std::error::Error::source(&error).is_none());
        mock.assert_async().await;
        assert_eq!(fixture.source.0.load(Ordering::SeqCst), 1);
    }
}

#[tokio::test]
async fn independent_tenant_resource_issuer_and_exchange_substitutions_never_send() {
    let fixture = Fixture::new();
    let lease = fixture.lease().await;
    let mut a = mockito::Server::new_async().await;
    let mut b = mockito::Server::new_async().await;
    let mut approved = authority(fixture.binding);
    approved.exchange = endpoint(&b);
    let origin = endpoint(&a);
    let sender = Sender::new(
        Destination::fixture_with_authority(approved.clone(), origin.clone())
            .expect("enroll approved authority"),
    )
    .expect("build sender");
    let forbidden_a = a
        .mock("POST", mockito::Matcher::Any)
        .expect(0)
        .create_async()
        .await;
    let forbidden_b = b
        .mock("POST", mockito::Matcher::Any)
        .expect(0)
        .create_async()
        .await;
    let (_cancel, signal) = cancellation_pair();
    for alternate in [
        Authority {
            tenant: Uuid::new_v4(),
            ..approved.clone()
        },
        Authority {
            resource: Uuid::new_v4(),
            ..approved.clone()
        },
        Authority {
            issuer: Url::parse("https://other-issuer.invalid").expect("alternate issuer URL"),
            ..approved.clone()
        },
        Authority {
            exchange: Url::parse("https://other-exchange.invalid/token")
                .expect("alternate exchange URL"),
            ..approved.clone()
        },
    ] {
        let result = sender
            .send_with_replay(
                &fixture.resolver,
                lease,
                selected_with_authority(alternate, request(origin.clone())),
                policy(ReplayPermission::AdapterVerified, 2),
                deadline(),
                signal.clone(),
            )
            .await;
        assert!(matches!(result, Err(AdmissionError::Destination)));
    }
    let result = sender
        .send(
            &fixture.resolver,
            &approved,
            lease,
            request(approved.exchange.clone()),
            deadline(),
            signal.clone(),
        )
        .await;
    assert!(matches!(result, Err(AdmissionError::Destination)));
    assert!(matches!(
        Destination::fixture_with_authority(approved.clone(), approved.exchange.clone()),
        Err(AdmissionError::Destination)
    ));
    forbidden_a.assert_async().await;
    forbidden_b.assert_async().await;
    assert_eq!(fixture.source.0.load(Ordering::SeqCst), 1);
    forbidden_a.remove_async().await;
    let positive = a
        .mock("POST", "/inference")
        .match_query(mockito::Matcher::Exact("wire=one".into()))
        .match_header("authorization", "Bearer i340-synthetic-bearer")
        .match_body(PAYLOAD)
        .with_status(200)
        .expect(1)
        .create_async()
        .await;
    let response = sender
        .send(
            &fixture.resolver,
            &approved,
            lease,
            request(origin),
            deadline(),
            signal,
        )
        .await
        .expect("enrolled inference destination");
    assert_eq!(response.status(), 200);
    positive.assert_async().await;
    forbidden_b.assert_async().await;
    assert_eq!(fixture.source.0.load(Ordering::SeqCst), 1);
}

#[test]
fn production_enrollment_rejects_untrusted_acquisition_urls() {
    let fixture = Fixture::new();
    let approved = authority(fixture.binding);
    let inference = Url::parse("https://inference.invalid/v1").expect("inference URL");
    for url in [
        "http://issuer.invalid",
        "http://127.0.0.1/token",
        "https://user@issuer.invalid",
        "https://exchange.invalid/token#fragment",
    ] {
        let url = Url::parse(url).expect("parse authority test URL");
        for alternate in [
            Authority {
                issuer: url.clone(),
                ..approved.clone()
            },
            Authority {
                exchange: url.clone(),
                ..approved.clone()
            },
        ] {
            assert!(matches!(
                Destination::new(alternate, Method::POST, inference.clone()),
                Err(AdmissionError::Destination)
            ));
        }
    }
    for url in [approved.issuer.clone(), approved.exchange.clone()] {
        assert!(matches!(
            Destination::new(approved.clone(), Method::POST, url),
            Err(AdmissionError::Destination)
        ));
    }
    assert!(Destination::new(approved, Method::POST, inference).is_ok());
}

#[tokio::test]
async fn request_route_and_forbidden_header_substitutions_never_send() {
    let fixture = Fixture::new();
    let lease = fixture.lease().await;
    let mut a = mockito::Server::new_async().await;
    let mut b = mockito::Server::new_async().await;
    let origin = endpoint(&a);
    let sender = Sender::new(
        Destination::fixture(fixture.binding, origin.clone()).expect("loopback destination"),
    )
    .expect("build sender");
    let forbidden_a = a
        .mock("POST", mockito::Matcher::Any)
        .expect(0)
        .create_async()
        .await;
    let forbidden_b = b
        .mock("POST", mockito::Matcher::Any)
        .expect(0)
        .create_async()
        .await;
    let forbidden_get = a
        .mock("GET", mockito::Matcher::Any)
        .expect(0)
        .create_async()
        .await;
    let (_cancel, signal) = cancellation_pair();
    let mut wrong_method = request(origin.clone());
    *wrong_method.method_mut() = Method::GET;
    let mut wrong_path = origin.clone();
    wrong_path.set_path("/other");
    let mut wrong_query = origin.clone();
    wrong_query.set_query(Some("wire=two"));
    for req in [
        wrong_method,
        request(wrong_path),
        request(wrong_query),
        request(endpoint(&b)),
    ] {
        let result = sender
            .send_with_replay(
                &fixture.resolver,
                lease,
                selected(fixture.binding, req),
                policy(ReplayPermission::AdapterVerified, 2),
                deadline(),
                signal.clone(),
            )
            .await;
        assert!(matches!(result, Err(AdmissionError::Destination)));
    }
    for name in [
        header::HOST,
        header::AUTHORIZATION,
        header::PROXY_AUTHORIZATION,
        header::COOKIE,
    ] {
        let mut req = request(origin.clone());
        req.headers_mut()
            .insert(name, header::HeaderValue::from_static("untrusted"));
        let result = sender
            .send_with_replay(
                &fixture.resolver,
                lease,
                selected(fixture.binding, req),
                policy(ReplayPermission::AdapterVerified, 2),
                deadline(),
                signal.clone(),
            )
            .await;
        assert!(matches!(result, Err(AdmissionError::Request)));
    }
    forbidden_get.assert_async().await;
    forbidden_a.assert_async().await;
    forbidden_b.assert_async().await;
    assert_eq!(fixture.source.0.load(Ordering::SeqCst), 1);
    fixture
        .resolver
        .validate_current(fixture.binding, lease, deadline())
        .expect("rejected requests preserve the current lease");
}

#[tokio::test]
async fn buffered_selection_rejects_payload_and_header_substitution() {
    let fixture = Fixture::new();
    let lease = fixture.lease().await;
    let mut server = mockito::Server::new_async().await;
    let mut other = mockito::Server::new_async().await;
    let origin = endpoint(&server);
    let approved = request(origin.clone());
    let headers = approved.headers().clone();
    let sender = Sender::new(
        Destination::fixture(fixture.binding, origin.clone()).expect("loopback destination"),
    )
    .expect("build sender");
    let forbidden = server
        .mock("POST", mockito::Matcher::Any)
        .expect(0)
        .create_async()
        .await;
    let forbidden_other = other
        .mock("POST", mockito::Matcher::Any)
        .expect(0)
        .create_async()
        .await;
    let mut payload = request(origin.clone());
    *payload.body_mut() = Some(reqwest::Body::from(r#"{"model":"other"}"#));
    let mut content_type = request(origin.clone());
    content_type.headers_mut().insert(
        header::CONTENT_TYPE,
        header::HeaderValue::from_static("text/plain"),
    );
    let mut accept = request(origin.clone());
    accept.headers_mut().insert(
        header::ACCEPT,
        header::HeaderValue::from_static("application/json"),
    );
    for candidate in [payload, content_type, accept] {
        assert!(matches!(
            SelectedRequest::buffered(
                authority(fixture.binding),
                candidate,
                PAYLOAD.as_bytes(),
                &headers,
            ),
            Err(AdmissionError::Request)
        ));
    }
    forbidden.assert_async().await;
    forbidden_other.assert_async().await;
    assert_eq!(fixture.source.0.load(Ordering::SeqCst), 1);
    fixture
        .resolver
        .validate_current(fixture.binding, lease, deadline())
        .expect("rejected selections preserve the lease");
    forbidden.remove_async().await;
    let positive = server
        .mock("POST", "/inference")
        .match_query(mockito::Matcher::Exact("wire=one".into()))
        .match_header("authorization", "Bearer i340-synthetic-bearer")
        .match_header("content-type", "application/json")
        .match_body(PAYLOAD)
        .with_status(200)
        .expect(1)
        .create_async()
        .await;
    let selected = SelectedRequest::buffered(
        authority(fixture.binding),
        approved,
        PAYLOAD.as_bytes(),
        &headers,
    )
    .expect("independently approved bytes and headers");
    let (_cancel, signal) = cancellation_pair();
    let response = sender
        .send_with_replay(
            &fixture.resolver,
            lease,
            selected,
            policy(ReplayPermission::AdapterVerified, 2),
            deadline(),
            signal,
        )
        .await
        .expect("approved request dispatch");
    assert_eq!(response.status(), 200);
    positive.assert_async().await;
    forbidden_other.assert_async().await;
    assert_eq!(fixture.source.0.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn configured_endpoint_selection_cannot_expand_dynamic_enrollment() {
    use talos_config::{Config, EndpointResolutionSource, ModelConfig, ProviderConfig};

    let fixture = Fixture::new();
    let lease = fixture.lease().await;
    let mut a = mockito::Server::new_async().await;
    let mut b = mockito::Server::new_async().await;
    let sender = Sender::new(
        Destination::fixture(fixture.binding, endpoint(&a)).expect("loopback destination"),
    )
    .expect("build sender");
    let mut config = Config {
        provider: "fixture".into(),
        model: "fixture".into(),
        providers: std::collections::HashMap::from([(
            "fixture".into(),
            ProviderConfig {
                base_url: Some(a.url()),
                ..Default::default()
            },
        )]),
        ..Default::default()
    };
    let forbidden_a = a
        .mock("POST", mockito::Matcher::Any)
        .expect(0)
        .create_async()
        .await;
    let forbidden_b = b
        .mock("POST", mockito::Matcher::Any)
        .expect(0)
        .create_async()
        .await;
    let (_cancel, signal) = cancellation_pair();
    for source in [
        EndpointResolutionSource::ProviderConfigured,
        EndpointResolutionSource::ModelConfigured,
    ] {
        let provider = config.providers.get_mut("fixture").expect("provider");
        provider.base_url = Some(if source == EndpointResolutionSource::ProviderConfigured {
            b.url()
        } else {
            a.url()
        });
        if source == EndpointResolutionSource::ModelConfigured {
            provider.models.insert(
                "fixture".into(),
                ModelConfig {
                    base_url: Some(b.url()),
                    ..Default::default()
                },
            );
        }
        let resolved = config
            .resolve_provider_endpoint()
            .expect("configured route");
        assert_eq!(resolved.source, source);
        let root = resolved.base_url.expect("configured root");
        let url = Url::parse(&format!("{root}/inference?wire=one")).expect("selected route");
        assert_eq!(url, endpoint(&b));
        let result = sender
            .send_with_replay(
                &fixture.resolver,
                lease,
                selected(fixture.binding, request(url)),
                policy(ReplayPermission::AdapterVerified, 2),
                deadline(),
                signal.clone(),
            )
            .await;
        assert!(matches!(result, Err(AdmissionError::Destination)));
    }
    forbidden_a.assert_async().await;
    forbidden_b.assert_async().await;
    assert_eq!(fixture.source.0.load(Ordering::SeqCst), 1);
    fixture
        .resolver
        .validate_current(fixture.binding, lease, deadline())
        .expect("configuration cannot invalidate the approved lease");

    config
        .providers
        .get_mut("fixture")
        .expect("provider")
        .models
        .clear();
    let resolved = config.resolve_provider_endpoint().expect("approved route");
    assert_eq!(
        resolved.source,
        EndpointResolutionSource::ProviderConfigured
    );
    let root = resolved.base_url.expect("configured root");
    let url = Url::parse(&format!("{root}/inference?wire=one")).expect("selected route");
    assert_eq!(url, endpoint(&a));
    forbidden_a.remove_async().await;
    let positive = a
        .mock("POST", "/inference")
        .match_query(mockito::Matcher::Exact("wire=one".into()))
        .match_header("authorization", "Bearer i340-synthetic-bearer")
        .match_body(PAYLOAD)
        .with_status(200)
        .expect(1)
        .create_async()
        .await;
    let response = sender
        .send_with_replay(
            &fixture.resolver,
            lease,
            selected(fixture.binding, request(url)),
            policy(ReplayPermission::AdapterVerified, 2),
            deadline(),
            signal,
        )
        .await
        .expect("approved configured route");
    assert_eq!(response.status(), 200);
    positive.assert_async().await;
    forbidden_b.assert_async().await;
    assert_eq!(fixture.source.0.load(Ordering::SeqCst), 1);
}

#[test]
fn catalog_route_requires_independent_path_enrollment() {
    use talos_config::{Config, EndpointResolutionSource, ProviderConfig};

    use crate::openai_responses::factory::build_configured_provider;

    let config = Config {
        provider: "zenmux".into(),
        model: "anthropic/claude-sonnet-4.5".into(),
        providers: std::collections::HashMap::from([(
            "zenmux".into(),
            ProviderConfig {
                base_url: Some("https://zenmux.ai/api/v1".into()),
                ..Default::default()
            },
        )]),
        ..Default::default()
    };
    let route = config.resolve_provider_endpoint().expect("catalog route");
    assert_eq!(route.source, EndpointResolutionSource::CatalogInferred);
    let preview = build_configured_provider(&config, "endpoint-test-secret")
        .expect("adapter")
        .request_preview(&[])
        .expect("preview");
    let url = Url::parse(preview["url"].as_str().expect("preview URL")).expect("parse preview URL");
    assert_eq!(url.as_str(), "https://zenmux.ai/api/anthropic/v1/messages");

    let fixture = Fixture::new();
    let binding = fixture.binding;
    let original = Url::parse("https://zenmux.ai/api/v1/messages").expect("original ZenMux URL");
    let grant = Destination::new(authority(binding), Method::POST, original.clone())
        .expect("original grant");
    assert!(grant.seal(&authority(binding), request(original)).is_ok());
    assert!(matches!(
        grant.seal(&authority(binding), request(url.clone())),
        Err(AdmissionError::Destination)
    ));
    let enrolled = Destination::new(authority(binding), Method::POST, url.clone())
        .expect("enroll preview destination");
    assert!(enrolled.seal(&authority(binding), request(url)).is_ok());
}
