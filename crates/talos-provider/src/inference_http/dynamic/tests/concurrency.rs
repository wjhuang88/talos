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
    for revoke in [false, true] {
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
            let replacement = if revoke {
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
