//! L2/L3 wire ordering fixtures. No timing sleeps establish ordering.
use super::*;
use futures_util::FutureExt;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
};

async fn listener() -> (TcpListener, Url) {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let url = Url::parse(&format!(
        "http://{}/inference?wire=one",
        listener.local_addr().expect("address")
    ))
    .expect("fixture URL");
    (listener, url)
}

// Read the complete bounded request before changing lease state or releasing
// a response. Assert only synthetic credentials, exact method, path and body.
async fn accept(listener: &TcpListener, credential: &str) -> TcpStream {
    let (mut socket, _) = listener.accept().await.expect("accept");
    let mut header = Vec::new();
    while !header.ends_with(b"\r\n\r\n") {
        let mut byte = [0];
        socket.read_exact(&mut byte).await.expect("request header");
        header.push(byte[0]);
        assert!(header.len() < 16_384);
    }
    let header = std::str::from_utf8(&header).expect("HTTP header");
    assert_eq!(
        header.lines().next(),
        Some("POST /inference?wire=one HTTP/1.1")
    );
    let field = |name: &str| {
        header.lines().find_map(|line| {
            let (key, value) = line.split_once(':')?;
            key.eq_ignore_ascii_case(name).then_some(value.trim())
        })
    };
    assert_eq!(field("authorization"), Some(credential));
    let length = field("content-length").expect("content length");
    assert_eq!(length.parse::<usize>().expect("length"), PAYLOAD.len());
    let mut body = [0; PAYLOAD.len()];
    socket.read_exact(&mut body).await.expect("request body");
    assert_eq!(body.as_slice(), PAYLOAD.as_bytes());
    socket
}

async fn reply(socket: &mut TcpStream, response: &[u8]) {
    socket.write_all(response).await.expect("response");
    socket.shutdown().await.expect("response shutdown");
}

#[tokio::test]
async fn delayed_401_replay_observes_replacement_or_revocation() {
    for (revoke, replace_profile) in [(false, false), (true, false), (false, true)] {
        let fixture = Fixture::new();
        let l1 = fixture.lease().await;
        let (listener, url) = listener().await;
        let sender =
            Sender::new(Destination::fixture(fixture.binding, url.clone()).expect("destination"))
                .expect("client");
        let (_cancel, signal) = cancellation_pair();
        let operation = sender.send_with_replay(
            &fixture.resolver,
            l1,
            selected(fixture.binding, request(url)),
            policy(ReplayPermission::AdapterVerified, 2),
            deadline(),
            signal,
        );
        let wire = async {
            let mut first = accept(&listener, "Bearer i340-synthetic-bearer").await;
            // L1 is on the wire; no response has been emitted yet.
            let replacement = if replace_profile {
                fixture
                    .resolver
                    .replace_profile(fixture.spec.profile, &[fixture.spec])
                    .expect("replace profile");
                None
            } else if revoke {
                fixture
                    .resolver
                    .revoke_profile(fixture.spec.profile)
                    .expect("revoke");
                None
            } else {
                assert_eq!(
                    fixture.resolver.invalidate_if_current(fixture.binding, l1),
                    Ok(Invalidation::Invalidated)
                );
                let l2 = fixture.lease().await;
                assert_ne!(l1, l2);
                Some(l2)
            };
            reply(
                &mut first,
                b"HTTP/1.1 401 Unauthorized\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
            )
            .await;
            if replacement.is_some() {
                let mut second = accept(&listener, "Bearer i340-synthetic-replacement").await;
                reply(
                    &mut second,
                    b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                )
                .await;
            }
            replacement
        };
        let (result, replacement) = tokio::time::timeout(Duration::from_secs(10), async {
            tokio::join!(operation, wire)
        })
        .await
        .expect("bounded delayed response and replay");
        if let Some(l2) = replacement {
            assert!(matches!(result, Ok(response) if response.status() == 200));
            assert_eq!(fixture.lease().await, l2);
            assert_eq!(fixture.source.0.load(Ordering::SeqCst), 2);
        } else {
            assert!(matches!(
                result,
                Err(AdmissionError::Credential(CredentialError::Revoked))
            ));
            assert_eq!(fixture.source.0.load(Ordering::SeqCst), 1);
        }
        assert!(listener.accept().now_or_never().is_none());
    }
}

#[tokio::test]
async fn cancellation_after_wire_admission_or_first_chunk_closes_response() {
    for after_chunk in [false, true] {
        let fixture = Fixture::new();
        let lease = fixture.lease().await;
        let (listener, url) = listener().await;
        let sender =
            Sender::new(Destination::fixture(fixture.binding, url.clone()).expect("destination"))
                .expect("client");
        let (cancel, signal) = cancellation_pair();
        let (delivered, observed) = tokio::sync::oneshot::channel();
        let operation = async {
            let result = sender
                .send_with_replay(
                    &fixture.resolver,
                    lease,
                    selected(fixture.binding, request(url)),
                    policy(ReplayPermission::AdapterVerified, 2),
                    deadline(),
                    signal,
                )
                .await;
            if after_chunk {
                let mut response = result.expect("admitted response");
                let mut first = Vec::new();
                while first.len() < b"partial".len() {
                    let chunk = response.chunk().await.expect("chunk").expect("bytes");
                    first.extend_from_slice(&chunk);
                }
                assert_eq!(first.as_slice(), b"partial");
                delivered.send(()).expect("first chunk observed");
                assert!(matches!(
                    response.chunk().await,
                    Err(AdmissionError::Credential(CredentialError::Cancelled))
                ));
                assert!(response.chunk().await.expect("closed response").is_none());
            } else {
                assert!(matches!(
                    result,
                    Err(AdmissionError::Credential(CredentialError::Cancelled))
                ));
            }
        };
        let wire = async {
            let mut socket = accept(&listener, "Bearer i340-synthetic-bearer").await;
            if after_chunk {
                socket
                    .write_all(
                        b"HTTP/1.1 200 OK\r\nContent-Length: 100\r\nConnection: close\r\n\r\npartial",
                    )
                    .await
                    .expect("first chunk");
                observed.await.expect("consumer observed bytes");
            }
            cancel.send_replace(true);
            let mut byte = [0];
            match socket.read(&mut byte).await {
                Ok(0) => {}
                Err(error) if error.kind() == std::io::ErrorKind::ConnectionReset => {}
                _ => panic!("expected peer closure, not additional request bytes"),
            }
        };
        tokio::time::timeout(Duration::from_secs(10), async {
            tokio::join!(operation, wire);
        })
        .await
        .expect("bounded cancellation and peer closure");
        assert_eq!(fixture.source.0.load(Ordering::SeqCst), 1);
        assert!(listener.accept().now_or_never().is_none());
    }
}

#[derive(Default)]
struct RecoverySource {
    calls: AtomicUsize,
    started: tokio::sync::Notify,
    release: tokio::sync::Notify,
}

#[async_trait::async_trait]
impl CredentialSource for RecoverySource {
    async fn acquire(
        &self,
        _binding: Binding,
        mut cancellation: Cancellation,
        _deadline: Instant,
    ) -> CredentialResult<AcquiredCredential> {
        let revision = self.calls.fetch_add(1, Ordering::SeqCst);
        let material = if revision == 0 {
            CANARY
        } else {
            self.started.notify_one();
            tokio::select! {
                biased;
                () = cancellation.cancelled() => return Err(CredentialError::Cancelled),
                () = self.release.notified() => {}
            }
            CANARY_L2
        };
        Ok(AcquiredCredential {
            material: CredentialMaterial::new(material)?,
            ttl: Some(Duration::from_secs(100)),
            absolute_expiry: None,
        })
    }
}

#[tokio::test]
async fn cancel_during_auth_recovery_preserves_other_waiter_without_resend() {
    tokio::time::timeout(Duration::from_secs(10), async {
        let source = Arc::new(RecoverySource::default());
        let context = CredentialContext::with_clock(source.clone(), Arc::new(Clock::default()));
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
        let (_initial_cancel, initial_signal) = cancellation_pair();
        let l1 = resolver
            .acquire(binding, deadline(), initial_signal)
            .await
            .expect("initial lease");
        let (origin, url) = listener().await;
        let (target, _) = listener().await;
        let sender = Sender::new(Destination::fixture(binding, url.clone()).expect("destination"))
            .expect("client");
        let (cancel, signal) = cancellation_pair();
        let mut operation = std::pin::pin!(sender.send_with_replay(
            &resolver,
            l1,
            selected(binding, request(url)),
            policy(ReplayPermission::AdapterVerified, 2),
            deadline(),
            signal,
        ));
        let recovery_started = async {
            let mut first = accept(&origin, "Bearer i340-synthetic-bearer").await;
            reply(
                &mut first,
                b"HTTP/1.1 401 Unauthorized\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
            )
            .await;
            source.started.notified().await;
        };
        tokio::select! {
            () = recovery_started => {}
            _ = &mut operation => panic!("operation ended before recovery barrier"),
        }

        // Poll the independent waiter into the same B flight before cancelling
        // the inference. The producer cannot complete until explicitly released.
        let (_other_cancel, other_signal) = cancellation_pair();
        let mut other = std::pin::pin!(resolver.acquire(binding, deadline(), other_signal));
        assert!(futures_util::poll!(&mut other).is_pending());
        cancel.send_replace(true);
        assert!(matches!(
            operation.await,
            Err(AdmissionError::Credential(CredentialError::Cancelled))
        ));
        assert_eq!(source.calls.load(Ordering::SeqCst), 2);
        source.release.notify_one();
        let l2 = other
            .await
            .expect("independent waiter receives replacement");
        assert_ne!(l1, l2);
        resolver
            .validate_current(binding, l2, deadline())
            .expect("replacement remains current");
        context.shutdown(deadline()).await.expect("producer joined");
        assert_eq!(source.calls.load(Ordering::SeqCst), 2);
        assert!(origin.accept().now_or_never().is_none());
        assert!(target.accept().now_or_never().is_none());
    })
    .await
    .expect("bounded cancellation during acquisition");
}

#[tokio::test]
async fn cancel_during_transport_backoff_prevents_second_dispatch() {
    tokio::time::timeout(Duration::from_secs(10), async {
        let fixture = Fixture::new();
        let lease = fixture.lease().await;
        let (origin, url) = listener().await;
        let (target, _) = listener().await;
        let sender =
            Sender::new(Destination::fixture(fixture.binding, url.clone()).expect("destination"))
                .expect("client");
        let (cancel, signal) = cancellation_pair();
        let mut retry = policy(ReplayPermission::AdapterVerified, 2);
        retry.backoff_base_ms = 60_000;
        retry.backoff_max_ms = 60_000;
        let mut operation = std::pin::pin!(sender.send_with_replay(
            &fixture.resolver,
            lease,
            selected(fixture.binding, request(url)),
            retry,
            deadline(),
            signal,
        ));
        let backoff_started = async {
            let mut first = accept(&origin, "Bearer i340-synthetic-bearer").await;
            reply(
                &mut first,
                b"HTTP/1.1 429 Too Many Requests\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
            )
            .await;
            sender.backoff_started.notified().await;
        };
        tokio::select! {
            () = backoff_started => {}
            _ = &mut operation => panic!("operation ended before backoff barrier"),
        }
        cancel.send_replace(true);
        assert!(matches!(
            operation.await,
            Err(AdmissionError::Credential(CredentialError::Cancelled))
        ));
        assert_eq!(fixture.source.0.load(Ordering::SeqCst), 1);
        fixture
            .resolver
            .validate_current(fixture.binding, lease, deadline())
            .expect("no auth recovery");
        assert!(origin.accept().now_or_never().is_none());
        assert!(target.accept().now_or_never().is_none());
    })
    .await
    .expect("bounded cancellation during backoff");
}

#[tokio::test]
async fn truncated_response_after_delivery_is_terminal_without_replay() {
    let fixture = Fixture::new();
    let lease = fixture.lease().await;
    let (origin, url) = listener().await;
    let destination = Destination::fixture(fixture.binding, url.clone()).expect("destination");
    let sender = Sender::new(destination).expect("client");
    let (_cancel, signal) = cancellation_pair();
    let (delivered, observed) = tokio::sync::oneshot::channel();
    let operation = async {
        let mut response = sender
            .send_with_replay(
                &fixture.resolver,
                lease,
                selected(fixture.binding, request(url)),
                policy(ReplayPermission::AdapterVerified, 2),
                deadline(),
                signal,
            )
            .await
            .expect("admitted response");
        let mut output = Vec::new();
        while output.len() < b"partial".len() {
            let chunk = response.chunk().await.expect("chunk").expect("bytes");
            output.extend_from_slice(&chunk);
        }
        assert_eq!(output.as_slice(), b"partial");
        delivered.send(()).expect("consumer observed bytes");
        let error = response.chunk().await.expect_err("truncated response");
        assert!(matches!(error, AdmissionError::Transport));
        assert_eq!(error.to_string(), "inference dispatch failed");
        assert!(response.chunk().await.expect("closed response").is_none());
    };
    let wire = async {
        let mut socket = accept(&origin, "Bearer i340-synthetic-bearer").await;
        let prefix = b"HTTP/1.1 200 OK\r\nContent-Length: 100\r\n\r\npartial";
        socket.write_all(prefix).await.expect("partial response");
        observed.await.expect("delivery before truncation");
        socket.shutdown().await.expect("early EOF");
    };
    tokio::time::timeout(Duration::from_secs(10), async {
        tokio::join!(operation, wire);
    })
    .await
    .expect("bounded stream termination");
    assert!(origin.accept().now_or_never().is_none());
    assert_eq!(fixture.source.0.load(Ordering::SeqCst), 1);
    fixture
        .resolver
        .validate_current(fixture.binding, lease, deadline())
        .expect("transport failure preserves the lease");
}

#[tokio::test]
async fn lease_changes_after_attachment_are_rejected_at_final_admission() {
    #[derive(Clone, Copy, Debug)]
    enum Change {
        Revoke,
        ReplaceProfile,
        ReplaceLease,
        Expire,
        Shutdown,
        Cancel,
        Deadline,
    }

    let mut a = mockito::Server::new_async().await;
    let mut b = mockito::Server::new_async().await;
    let origin = a
        .mock("POST", mockito::Matcher::Any)
        .with_status(307)
        .with_header("location", &b.url())
        .expect(0)
        .create_async()
        .await;
    let target = b
        .mock("POST", mockito::Matcher::Any)
        .expect(0)
        .create_async()
        .await;
    for change in [
        Change::Revoke,
        Change::ReplaceProfile,
        Change::ReplaceLease,
        Change::Expire,
        Change::Shutdown,
        Change::Cancel,
        Change::Deadline,
    ] {
        let fixture = Fixture::new();
        let lease = fixture.lease().await;
        let mut sender =
            Sender::new(Destination::fixture(fixture.binding, endpoint(&a)).expect("destination"))
                .expect("sender");
        sender.before_admission = Some(tokio::sync::Barrier::new(2));
        let gate = sender.before_admission.as_ref().expect("gate");
        let (cancel, signal) = cancellation_pair();
        let binding = authority(fixture.binding);
        let expires = deadline();
        let operation = sender.send(
            &fixture.resolver,
            &binding,
            lease,
            request(endpoint(&a)),
            expires,
            signal,
        );
        let mut replacement = None;
        let mutate = async {
            gate.wait().await;
            let expected = match change {
                Change::Revoke => {
                    fixture
                        .resolver
                        .revoke_profile(fixture.spec.profile)
                        .expect("revoke");
                    CredentialError::Revoked
                }
                Change::ReplaceProfile => {
                    fixture
                        .resolver
                        .replace_profile(fixture.spec.profile, &[fixture.spec])
                        .expect("replace");
                    CredentialError::Revoked
                }
                Change::ReplaceLease => {
                    assert_eq!(
                        fixture
                            .resolver
                            .invalidate_if_current(fixture.binding, lease)
                            .expect("invalidate"),
                        Invalidation::Invalidated
                    );
                    let l2 = fixture.lease().await;
                    assert_ne!(lease, l2);
                    replacement = Some(l2);
                    fixture
                        .resolver
                        .validate_current(fixture.binding, l2, expires)
                        .expect("current L2");
                    CredentialError::Stale
                }
                Change::Expire => {
                    fixture.clock.elapsed.store(100, Ordering::SeqCst);
                    CredentialError::Stale
                }
                Change::Shutdown => {
                    fixture.resolver.shutdown(expires).await.expect("shutdown");
                    CredentialError::Revoked
                }
                Change::Cancel => {
                    cancel.send_replace(true);
                    CredentialError::Cancelled
                }
                Change::Deadline => {
                    tokio::time::pause();
                    tokio::time::advance(Duration::from_secs(6)).await;
                    CredentialError::Deadline
                }
            };
            gate.wait().await;
            expected
        };
        let (outcome, expected) = tokio::time::timeout(Duration::from_secs(15), async {
            tokio::join!(operation, mutate)
        })
        .await
        .expect("bounded admission");
        if matches!(change, Change::Deadline) {
            tokio::time::resume();
        }
        let error = outcome.as_ref().expect_err("no stale dispatch");
        assert!(!format!("{error:?} {error}").contains("i340-synthetic"));
        assert!(
            matches!(outcome, Err(AdmissionError::Credential(error)) if error == expected),
            "{change:?}"
        );
        assert_eq!(
            fixture.source.0.load(Ordering::SeqCst),
            1 + usize::from(matches!(change, Change::ReplaceLease))
        );
        origin.assert_async().await;
        target.assert_async().await;
        if let Some(l2) = replacement {
            sender.before_admission = None;
            let positive = a
                .mock("POST", "/inference")
                .match_query(mockito::Matcher::Exact("wire=one".into()))
                .match_header("authorization", "Bearer i340-synthetic-replacement")
                .match_body(PAYLOAD)
                .expect(1)
                .with_status(200)
                .create_async()
                .await;
            let (_keep_alive, fresh) = cancellation_pair();
            let response = sender
                .send(
                    &fixture.resolver,
                    &binding,
                    l2,
                    request(endpoint(&a)),
                    deadline(),
                    fresh,
                )
                .await
                .expect("fresh dispatch");
            assert_eq!(response.status(), 200);
            positive.assert_async().await;
            positive.remove_async().await;
            origin.assert_async().await;
            target.assert_async().await;
            assert_eq!(fixture.source.0.load(Ordering::SeqCst), 2);
        }
    }
}

#[tokio::test]
async fn vertex_late_401_preserves_already_rotated_file_lease() {
    use crate::{gemini_auth::VertexTokenSource, gemini_transport::GeminiTransport};
    let (listener, url) = listener().await;
    let mut tokens = mockito::Server::new_async().await;
    let first = tokens
        .mock("POST", "/")
        .with_body(r#"{"access_token":"one","token_type":"Bearer","expires_in":3600}"#)
        .expect(1)
        .create_async()
        .await;
    let second = tokens
        .mock("POST", "/")
        .with_body(r#"{"access_token":"two","token_type":"Bearer","expires_in":3600}"#)
        .expect(1)
        .create_async()
        .await;
    let source=VertexTokenSource::from_bytes(br#"{"type":"authorized_user","client_id":"client","client_secret":"secret","refresh_token":"refresh"}"#).expect("fixture").with_test_endpoint(tokens.url());
    let transport = GeminiTransport::ai_studio("fixture", "key", true)
        .expect("fixture")
        .with_test_endpoint(url.to_string())
        .with_test_vertex_source(source);
    let body = serde_json::from_str(PAYLOAD).expect("JSON");
    let end = deadline().into_std();
    let images = Default::default();
    let attempt = || transport.attempt(&body, end, true, &images);
    let operation = async {
        let recover = async {
            assert!(attempt().await.expect("401").is_none());
            assert_eq!(
                attempt().await.expect("retry").expect("response").status(),
                200
            );
        };
        let other = async {
            assert!(attempt().await.expect("401").is_none());
            assert_eq!(
                attempt().await.expect("retry").expect("response").status(),
                200
            );
        };
        tokio::join!(recover, other);
    };
    let wire = async {
        let mut delayed = accept(&listener, "Bearer one").await;
        let mut fast = accept(&listener, "Bearer one").await;
        let challenge=b"HTTP/1.1 401 Unauthorized\r\nWWW-Authenticate: Bearer error=\"invalid_token\"\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
        let ok = b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
        reply(&mut fast, challenge).await;
        reply(&mut accept(&listener, "Bearer two").await, ok).await;
        reply(&mut delayed, challenge).await;
        reply(&mut accept(&listener, "Bearer two").await, ok).await;
    };
    tokio::time::timeout_at(end.into(), async {
        tokio::join!(operation, wire);
    })
    .await
    .expect("bounded rotation");
    first.assert_async().await;
    second.assert_async().await;
}

#[tokio::test]
async fn vertex_image_revoked_after_bearer_attachment_never_reaches_wire() {
    struct Grant(std::sync::atomic::AtomicBool);
    #[async_trait::async_trait]
    impl talos_core::provider::ImageDisclosure for Grant {
        fn live(&self) -> bool {
            self.0.load(Ordering::Acquire)
        }
        async fn withdrawn(&self) {
            std::future::pending::<()>().await
        }
    }
    let grant = Arc::new(Grant(true.into()));
    let image = talos_core::provider::EphemeralImage::png(
        b"\x89PNG\r\n\x1a\nfixture".to_vec(),
        std::time::Instant::now() + Duration::from_secs(30),
    )
    .expect("image")
    .restrict(grant.clone());
    let mut body = serde_json::json!({"contents":[]});
    let images = crate::image_io::append_gemini_ephemeral_images(&mut body, vec![image])
        .expect("image dispatch");
    let mut server = mockito::Server::new_async().await;
    let never = server
        .mock("POST", mockito::Matcher::Any)
        .expect(0)
        .create_async()
        .await;
    let fixture = Fixture::new();
    let lease = fixture.lease().await;
    let mut sender =
        Sender::new(Destination::fixture(fixture.binding, endpoint(&server)).expect("destination"))
            .expect("client");
    sender.before_admission = Some(tokio::sync::Barrier::new(2));
    let gate = sender.before_admission.as_ref().expect("gate");
    let (_guard, signal) = cancellation_pair();
    let bound = authority(fixture.binding);
    let send = sender.send_with_images(
        &fixture.resolver,
        (&bound, lease),
        request(endpoint(&server)),
        deadline(),
        signal,
        &images,
    );
    let revoke = async {
        gate.wait().await;
        grant.0.store(false, Ordering::Release);
        gate.wait().await;
    };
    let (result, ()) = tokio::time::timeout_at(deadline(), async { tokio::join!(send, revoke) })
        .await
        .expect("bounded handoff");
    assert!(matches!(result, Err(AdmissionError::Disclosure)));
    never.assert_async().await;
}
