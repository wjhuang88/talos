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
            request(url),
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
                    request(url),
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
