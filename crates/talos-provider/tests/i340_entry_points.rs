//! I340 C10: public LanguageModel calls must reach the same guarded transport.
use std::time::{Duration, Instant};

use mockito::{Matcher, Server};
use serde_json::{Value, json};
use talos_core::{
    message::Message,
    provider::{
        DecisionRequestLimits, EphemeralImage, LanguageModel, ProviderError, ToolDefinition,
    },
    tool::ToolProtocol,
};
use talos_provider::{AnthropicProvider, OpenAIResponsesProvider, openai::OpenAIProvider};
use tokio::sync::mpsc;

#[derive(Clone, Copy, Debug)]
enum Entry {
    Tools,
    Progress,
    Native,
    Compat,
    Strict,
    Integrity,
    Image,
    Decision,
    Review,
}

async fn invoke(model: &dyn LanguageModel, entry: Entry) -> Result<(), ProviderError> {
    let messages = &[Message::User {
        content: "entry-point".into(),
    }];
    let tools = &[ToolDefinition::new(
        "lookup",
        "fixture",
        json!({"type":"object","properties":{}}),
    )];
    let (tx, _rx) = mpsc::unbounded_channel();
    let limits = DecisionRequestLimits {
        max_output_tokens: 32,
        max_retries: 1,
    };
    match entry {
        Entry::Tools => model.stream_with_tools(messages, tools).await.map(drop),
        Entry::Progress => model
            .stream_with_tools_and_progress(messages, tools, tx)
            .await
            .map(drop),
        Entry::Native | Entry::Compat | Entry::Strict => {
            let protocol = match entry {
                Entry::Compat => ToolProtocol::Compat,
                Entry::Strict => ToolProtocol::TalosStrict,
                _ => ToolProtocol::Native,
            };
            model
                .stream_with_protocol(messages, tools, protocol, tx)
                .await
                .map(drop)
        }
        Entry::Integrity => model
            .stream_with_invocation_integrity(
                messages,
                tools,
                ToolProtocol::Native,
                tx,
                &["lookup".into()],
            )
            .await
            .map(drop),
        Entry::Image => {
            let image = EphemeralImage::png(
                b"\x89PNG\r\n\x1a\nfixture".to_vec(),
                Instant::now() + Duration::from_secs(30),
            )
            .expect("fixture");
            model
                .stream_with_ephemeral_images(
                    messages,
                    &[],
                    ToolProtocol::Native,
                    tx,
                    &[],
                    vec![image],
                )
                .await
                .map(drop)
        }
        Entry::Decision => model.stream_decision(messages, limits).await.map(drop),
        Entry::Review => model.stream_auto_review(messages, limits).await.map(drop),
    }
}

fn matches_entry(body: &Value, entry: Entry, limit: &str) -> bool {
    let tools = body.get("tools").and_then(Value::as_array);
    let no_tools = tools.is_none_or(Vec::is_empty);
    match entry {
        Entry::Decision | Entry::Review => no_tools && body[limit] == 32,
        Entry::Image => no_tools && body.to_string().contains("iVBORw0KGgpmaXh0dXJl"),
        Entry::Compat | Entry::Strict => no_tools,
        _ => tools.is_some_and(|items| items.len() == 1 && items[0].to_string().contains("lookup")),
    }
}

#[tokio::test]
async fn public_entry_points_reject_redirects_without_replay_or_protocol_fallback() {
    let mut origin = Server::new_async().await;
    let mut target = Server::new_async().await;
    let location = format!("{}/capture", target.url());
    let get = target
        .mock("GET", Matcher::Any)
        .expect(0)
        .create_async()
        .await;
    let post = target
        .mock("POST", Matcher::Any)
        .expect(0)
        .create_async()
        .await;
    let base = format!("{}/v1", origin.url());
    let cases: [(&str, &str, Box<dyn LanguageModel>); 3] = [
        (
            "/v1/messages",
            "max_tokens",
            Box::new(
                AnthropicProvider::new("fixture-key", "fixture")
                    .with_base_url(format!("{base}/messages")),
            ),
        ),
        (
            "/v1/chat/completions",
            "max_completion_tokens",
            Box::new(OpenAIProvider::new("fixture-key", "fixture").with_base_url(&base)),
        ),
        (
            "/v1/responses",
            "max_output_tokens",
            Box::new(OpenAIResponsesProvider::new("fixture-key", "fixture").with_base_url(&base)),
        ),
    ];
    for (path, limit, model) in cases {
        for entry in [
            Entry::Tools,
            Entry::Progress,
            Entry::Native,
            Entry::Compat,
            Entry::Strict,
            Entry::Integrity,
            Entry::Image,
            Entry::Decision,
            Entry::Review,
        ] {
            origin.reset();
            let request = origin.mock("POST", path);
            let request = if path == "/v1/messages" {
                request
                    .match_header("x-api-key", "fixture-key")
                    .match_header("authorization", Matcher::Missing)
            } else {
                request
                    .match_header("authorization", "Bearer fixture-key")
                    .match_header("x-api-key", Matcher::Missing)
            };
            let expected = request
                .match_request(move |request| {
                    let body: Value =
                        serde_json::from_slice(request.body().expect("body")).expect("JSON");
                    body["model"] == "fixture" && matches_entry(&body, entry, limit)
                })
                .with_status(307)
                .with_header("location", &location)
                .expect(1)
                .create_async()
                .await;
            let unexpected = origin
                .mock("POST", Matcher::Any)
                .expect(0)
                .create_async()
                .await;
            let result =
                tokio::time::timeout(Duration::from_secs(5), invoke(model.as_ref(), entry))
                    .await
                    .expect("bounded call");
            assert!(
                matches!(result, Err(ProviderError::InvalidResponse(ref message)) if message == "inference HTTP redirect rejected"),
                "{path} {entry:?}: {result:?}"
            );
            expected.assert_async().await;
            unexpected.assert_async().await;
            get.assert_async().await;
            post.assert_async().await;
        }
    }
}
