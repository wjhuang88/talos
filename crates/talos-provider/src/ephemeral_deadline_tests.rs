use super::*;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

#[tokio::test]
async fn ephemeral_deadline_cancels_stalled_error_body_and_retry_backoff() {
    for family in 0..3 {
        let anthropic = family == 1;
        for stalled_body in [false, true] {
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
                .await
                .expect("listener");
            let endpoint = format!("http://{}", listener.local_addr().expect("address"));
            let (sent_tx, sent_rx) = tokio::sync::oneshot::channel();
            let server = tokio::spawn(async move {
                let (mut socket, _) = listener.accept().await.expect("accept");
                let mut buffer = [0; 8192];
                assert!(socket.read(&mut buffer).await.expect("request") > 0);
                let response = if stalled_body {
                    b"HTTP/1.1 503 Service Unavailable\r\nContent-Length: 1024\r\n\r\nx".as_slice()
                } else {
                    b"HTTP/1.1 503 Service Unavailable\r\nContent-Length: 1\r\n\r\nx".as_slice()
                };
                socket.write_all(response).await.expect("response");
                let _ = sent_tx.send(());
                std::future::pending::<()>().await;
            });
            let timeout = ProviderTimeoutConfig {
                backoff_base_ms: 5000,
                backoff_max_ms: 5000,
                max_attempts: 2,
                ..ProviderTimeoutConfig::default()
            };
            let provider: Box<dyn LanguageModel> = if anthropic {
                Box::new(
                    AnthropicProvider::new("fixture", "fixture")
                        .with_base_url(endpoint)
                        .with_timeout_config(timeout),
                )
            } else if family == 2 {
                Box::new(
                    OpenAIResponsesProvider::new("fixture", "fixture")
                        .with_base_url(endpoint)
                        .with_timeout_config(timeout),
                )
            } else {
                Box::new(
                    openai::OpenAIProvider::new("fixture", "fixture")
                        .with_base_url(endpoint)
                        .with_timeout_config(timeout),
                )
            };
            let image = talos_core::provider::EphemeralImage::png(
                b"\x89PNG\r\n\x1a\nfixture".to_vec(),
                std::time::Instant::now() + Duration::from_millis(500),
            )
            .expect("image");
            let (progress, _) = mpsc::unbounded_channel();
            let result = tokio::time::timeout(
                Duration::from_secs(2),
                provider.stream_with_ephemeral_images(
                    &[Message::User {
                        content: "fixture".into(),
                    }],
                    &[],
                    talos_core::tool::ToolProtocol::Native,
                    progress,
                    &[],
                    vec![image],
                ),
            )
            .await;
            server.abort();
            let _ = server.await;
            if sent_rx.await.is_err() {
                match &result {
                    Ok(Err(error)) => panic!("fixture was not reached: {error}"),
                    _ => panic!("fixture was not reached"),
                }
            }
            if family == 2 && !stalled_body {
                assert!(
                    matches!(result, Ok(Err(ProviderError::ServerError(_)))),
                    "Responses image request must not retry its first 503"
                );
                continue;
            }
            assert!(
                matches!(result, Ok(Err(ProviderError::InvalidResponse(message)))
                if message.contains("ephemeral image expired"))
            );
        }
    }
}

struct SingleRequest(std::sync::atomic::AtomicBool);
#[async_trait::async_trait]
impl talos_core::provider::ImageDisclosure for SingleRequest {
    fn live(&self) -> bool {
        self.0.load(std::sync::atomic::Ordering::Acquire)
    }
    async fn withdrawn(&self) {
        std::future::pending::<()>().await
    }
}

#[tokio::test]
async fn computer_disclosure_rechecked_after_encoding_and_never_retried() {
    let grant = std::sync::Arc::new(SingleRequest(true.into()));
    let image = || {
        talos_core::provider::EphemeralImage::png(
            b"\x89PNG\r\n\x1a\nprivate".to_vec(),
            std::time::Instant::now() + Duration::from_secs(30),
        )
        .expect("image")
        .restrict(grant.clone())
    };
    let mut body = serde_json::json!({"messages":[]});
    let dispatch =
        crate::image_io::append_ephemeral_images(&mut body, vec![image()], false).expect("encoded");
    assert_eq!(dispatch.retries(3), 0);
    dispatch.check().expect("live");
    grant.0.store(false, std::sync::atomic::Ordering::Release);
    assert!(dispatch.check().is_err());
    assert!(image().into_live_png().is_none());
    grant.0.store(true, std::sync::atomic::Ordering::Release);
    for family in 0..3 {
        let mut server = mockito::Server::new_async().await;
        let expected = server
            .mock("POST", mockito::Matcher::Any)
            .with_status(503)
            .with_body("private")
            .expect(1)
            .create_async()
            .await;
        let timeout = ProviderTimeoutConfig {
            max_attempts: 2,
            backoff_base_ms: 1,
            backoff_max_ms: 2,
            ..Default::default()
        };
        let provider: Box<dyn LanguageModel> = match family {
            0 => Box::new(
                openai::OpenAIProvider::new("fixture", "fixture")
                    .with_base_url(server.url())
                    .with_timeout_config(timeout),
            ),
            1 => Box::new(
                AnthropicProvider::new("fixture", "fixture")
                    .with_base_url(server.url())
                    .with_timeout_config(timeout),
            ),
            _ => Box::new(
                OpenAIResponsesProvider::new("fixture", "fixture")
                    .with_base_url(server.url())
                    .with_timeout_config(timeout),
            ),
        };
        let (progress, _) = mpsc::unbounded_channel();
        let result = provider
            .stream_with_ephemeral_images(
                &[Message::User {
                    content: "fixture".into(),
                }],
                &[],
                talos_core::tool::ToolProtocol::Native,
                progress,
                &[],
                vec![image()],
            )
            .await;
        let Err(error) = result else {
            panic!("503 must fail")
        };
        assert!(!error.to_string().contains("private"));
        expected.assert_async().await;
    }
}
