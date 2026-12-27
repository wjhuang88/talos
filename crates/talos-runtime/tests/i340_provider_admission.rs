//! I340 C09/C10: downstream SDK direct and injected provider wire acceptance.
#[path = "../../../tests/fixtures/i340_provider_wire.rs"]
mod wire;

use std::sync::Arc;

use talos_provider::{AnthropicProvider, OpenAIResponsesProvider, openai::OpenAIProvider};
use talos_runtime::{
    AgentEvent, LanguageModel, Message, RuntimeBuilder, TurnCompletionStatus,
    collect_until_turn_completed,
};
use wire::{FAMILIES, Family, KEY, MODES};

fn provider(family: Family, endpoint: String) -> Arc<dyn LanguageModel> {
    match family {
        Family::Anthropic => {
            Arc::new(AnthropicProvider::new(KEY, "i340-fixture").with_base_url(endpoint))
        }
        Family::Chat => Arc::new(OpenAIProvider::new(KEY, "i340-fixture").with_base_url(endpoint)),
        Family::Responses => {
            Arc::new(OpenAIResponsesProvider::new(KEY, "i340-fixture").with_base_url(endpoint))
        }
    }
}

#[tokio::test]
async fn sdk_direct_provider_stream_preserves_wire_admission() {
    for family in FAMILIES {
        for mode in MODES {
            let result = wire::exercise(family, mode, |endpoint| async move {
                let provider = provider(family, endpoint);
                let preview = provider
                    .request_preview(&[])
                    .expect("legacy provider preview");
                assert!(!preview.to_string().contains(KEY));
                let mut events = provider
                    .stream(&[Message::User {
                        content: "I340 SDK direct fixture".into(),
                    }])
                    .await
                    .map_err(|error| error.to_string())?;
                let mut text = String::new();
                let mut ended = false;
                while let Some(event) = events.recv().await {
                    match event {
                        AgentEvent::TextDelta { delta } => text.push_str(&delta),
                        AgentEvent::TurnEnd { .. } => ended = true,
                        AgentEvent::Error { message } => return Err(message),
                        _ => {}
                    }
                }
                assert!(ended, "expected terminal stream event");
                Ok(text)
            })
            .await;
            wire::assert_outcome(mode, result);
        }
    }
}

#[tokio::test]
async fn sdk_injected_runtime_turn_preserves_wire_admission() {
    for family in FAMILIES {
        for mode in MODES {
            let result = wire::exercise(family, mode, |endpoint| async move {
                let workspace = tempfile::tempdir().expect("isolated SDK workspace");
                let mut runtime = RuntimeBuilder::new()
                    .provider(provider(family, endpoint))
                    .workspace_root(workspace.path())
                    .build()
                    .expect("injected runtime");
                runtime
                    .submit("I340 SDK injected runtime fixture")
                    .await
                    .expect("submit");
                let status = collect_until_turn_completed(&mut runtime)
                    .await
                    .expect("terminal turn");
                runtime.shutdown().await.expect("shutdown");
                match status {
                    TurnCompletionStatus::Success { final_text, .. } => Ok(final_text),
                    TurnCompletionStatus::Error { message } => Err(message),
                    _ => panic!("unexpected SDK terminal state"),
                }
            })
            .await;
            wire::assert_outcome(mode, result);
        }
    }
}

// A raw inline client deliberately requires the caller future to be polled
// after TCP accept. This catches the old accept-only select deadlock without
// relying on reqwest scheduling, a spawned client, or longer watchdogs.
#[tokio::test]
async fn wire_fixture_polls_inline_client_during_request_capture() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    let response = wire::exercise(Family::Chat, wire::Mode::Success, |endpoint| async move {
        let address = endpoint
            .strip_prefix("http://")
            .and_then(|url| url.strip_suffix("/v1"))
            .expect("loopback address");
        let mut stream = tokio::net::TcpStream::connect(address)
            .await
            .expect("connect");
        // Yield after connect so the listener can accept before bytes are written.
        tokio::task::yield_now().await;
        let body = r#"{"model":"i340-fixture","stream":true}"#;
        let request = format!(
            "POST /v1/chat/completions HTTP/1.1\r\nHost: {address}\r\nAuthorization: Bearer {KEY}\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        );
        stream.write_all(request.as_bytes()).await.expect("write");
        let mut response = String::new();
        stream.read_to_string(&mut response).await.expect("read");
        response
    })
    .await;
    assert!(response.starts_with("HTTP/1.1 200 OK\r\n"));
    assert!(response.contains(wire::TEXT));
}

#[tokio::test]
async fn failed_stream_diagnostics_do_not_reach_history_or_exports() {
    use talos_session::{
        CompactTextSessionStore, DurableSession, PersistencePolicy, SessionStore, export_json,
        export_markdown,
    };

    for family in FAMILIES {
        let workspace = tempfile::tempdir().expect("isolated workspace");
        let root = workspace.path().join("sessions");
        let session = DurableSession::open_or_create(&root, "i340-stream").expect("session");
        // A positive control ensures that empty exports cannot pass this check.
        let control = "i340 public history control";
        session
            .commit_turn(
                "control",
                &[Message::User {
                    content: control.into(),
                }],
                &PersistencePolicy::default(),
            )
            .expect("seed history");
        let workspace_path = workspace.path();
        let result = wire::exercise(family, wire::Mode::StreamFailure, |endpoint| async move {
            let mut runtime = RuntimeBuilder::new()
                .provider(provider(family, endpoint))
                .workspace_root(workspace_path)
                .durable_session(session)
                .build()
                .expect("durable runtime");
            runtime.submit("I340 failing stream").await.expect("submit");
            let status = collect_until_turn_completed(&mut runtime)
                .await
                .expect("terminal turn");
            runtime.shutdown().await.expect("shutdown");
            match status {
                TurnCompletionStatus::Error { message } => Err(message),
                _ => panic!("expected failed stream"),
            }
        })
        .await;
        wire::assert_outcome(wire::Mode::StreamFailure, result);
        let reopened = DurableSession::open_existing(&root, "i340-stream")
            .expect("reopen")
            .expect("session");
        let entries = CompactTextSessionStore
            .read_entries(reopened.file_path())
            .expect("stored entries");
        for surface in [
            format!("{:?}", reopened.read_messages().expect("history")),
            format!("{:?}", reopened.transcript(None, 20).expect("transcript")),
            format!("{entries:?}"),
            export_json(&entries).expect("JSON"),
            export_markdown(&entries),
        ] {
            assert!(surface.contains(control));
            assert!(!surface.contains(KEY) && !surface.contains("upstream secret echo"));
        }
    }
}

#[tokio::test]
async fn stream_failure_progress_and_events_are_redacted_without_retry() {
    use talos_core::provider::ProviderProgress;
    for family in FAMILIES {
        let result = wire::exercise(family, wire::Mode::StreamFailure, |endpoint| async move {
            let (tx, mut progress) = tokio::sync::mpsc::unbounded_channel();
            let mut events = provider(family, endpoint)
                .stream_with_tools_and_progress(
                    &[Message::User {
                        content: "I340 progress".into(),
                    }],
                    &[],
                    tx,
                )
                .await
                .expect("accepted HTTP stream");
            let mut failure = None;
            while let Some(event) = events.recv().await {
                let debug = format!("{event:?}");
                assert!(!debug.contains(KEY) && !debug.contains("upstream secret echo"));
                match event {
                    AgentEvent::Error { message } => assert!(failure.replace(message).is_none()),
                    AgentEvent::TurnEnd { .. } => panic!("failed stream emitted success"),
                    _ => {}
                }
            }
            let mut reports = Vec::new();
            while let Some(report) = progress.recv().await {
                reports.push(report);
            }
            assert!(matches!(
                reports.as_slice(),
                [
                    ProviderProgress::InitialDispatch { attempt: 0, .. },
                    ProviderProgress::FirstPacketWait { attempt: 0, .. }
                ]
            ));
            let serialized = serde_json::to_string(&reports).expect("progress JSON");
            assert!(!serialized.contains(KEY) && !serialized.contains("upstream secret echo"));
            Err(failure.expect("terminal failure"))
        })
        .await;
        wire::assert_outcome(wire::Mode::StreamFailure, result);
    }
}
