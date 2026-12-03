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
        Family::Chat => {
            Arc::new(OpenAIProvider::new(KEY, "i340-fixture").with_base_url(endpoint))
        }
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
