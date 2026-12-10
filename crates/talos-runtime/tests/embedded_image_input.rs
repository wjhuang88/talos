use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use serde_json::{Value, json};
use talos_provider::mock::MockProvider;
use talos_runtime::{
    AgentEvent, ApprovalChoice, ApprovalHandler, ContentPart, ImageInputCapability, LanguageModel,
    Message, PermissionDecision, PermissionMode, PermissionRule, ProviderResult, Receiver,
    RuntimeBuilder, ToolDefinition, ToolNature, collect_until_turn_completed,
};

struct Request {
    offers_image_tool: bool,
    images: Vec<ContentPart>,
}

struct Recorder {
    model: MockProvider,
    requests: Mutex<Vec<Request>>,
}

#[async_trait]
impl LanguageModel for Recorder {
    async fn stream(&self, messages: &[Message]) -> ProviderResult<Receiver<AgentEvent>> {
        self.model.stream(messages).await
    }

    async fn stream_with_tools(
        &self,
        messages: &[Message],
        tools: &[ToolDefinition],
    ) -> ProviderResult<Receiver<AgentEvent>> {
        let images = messages
            .iter()
            .filter_map(|m| match m {
                Message::Multimodal { parts } => Some(parts),
                _ => None,
            })
            .flatten()
            .filter(|p| matches!(p, ContentPart::Image { .. }))
            .cloned()
            .collect();
        self.requests.lock().expect("requests").push(Request {
            offers_image_tool: tools.iter().any(|t| t.name == "read_image"),
            images,
        });
        self.stream(messages).await
    }
}

struct Host {
    choice: ApprovalChoice,
    calls: Mutex<Vec<String>>,
}

#[async_trait]
impl ApprovalHandler for Host {
    async fn request_approval(&self, tool: &str, _: &Value, _: &[String]) -> ApprovalChoice {
        self.calls.lock().expect("calls").push(tool.to_owned());
        self.choice.clone()
    }
}

#[tokio::test]
async fn selected_model_controls_tool_presentation_and_approval_controls_attachment() {
    use ImageInputCapability::{Supported, Unknown, Unsupported};
    let workspace = tempfile::tempdir().expect("workspace");
    let path = workspace.path().join("fixture.gif");
    // A complete one-pixel GIF89a.
    let gif = b"GIF89a\x01\x00\x01\x00\x80\x00\x00\x00\x00\x00\xff\xff\xff\x2c\x00\x00\x00\x00\x01\x00\x01\x00\x00\x02\x02\x44\x01\x00\x3b";
    std::fs::write(&path, gif).expect("image fixture");
    for (capability, choice) in [
        (Some(Supported), ApprovalChoice::ApproveOnce),
        (Some(Supported), ApprovalChoice::Deny),
        (Some(Unsupported), ApprovalChoice::Deny),
        (Some(Unknown), ApprovalChoice::Deny),
        (None, ApprovalChoice::Deny),
    ] {
        let visible = capability == Some(Supported);
        let mut model = MockProvider::new();
        if visible {
            model = model.with_tool_call("read_image", json!({"path":"fixture.gif"}));
        }
        let recorder = Arc::new(Recorder {
            model: model.with_response("done"),
            requests: Mutex::default(),
        });
        let host = Arc::new(Host {
            choice: choice.clone(),
            calls: Mutex::default(),
        });
        let contribution = talos_tools::read_image_tool_contribution(workspace.path().to_owned());
        let mut builder = RuntimeBuilder::new()
            .provider(recorder.clone())
            .workspace_root(workspace.path())
            .tool(contribution.tool().clone())
            .permission_mode(PermissionMode::Interactive)
            .permission_rule(PermissionRule::new_nature(
                ToolNature::Read,
                None,
                None,
                PermissionDecision::Ask,
            ))
            .approval_handler(host.clone());
        if let Some(capability) = capability {
            builder = builder.image_input_capability(capability);
        }
        let mut runtime = builder.build().expect("runtime");
        runtime.submit("inspect the image").await.expect("submit");
        collect_until_turn_completed(&mut runtime)
            .await
            .expect("turn");
        runtime.shutdown().await.expect("shutdown");
        let requests = recorder.requests.lock().expect("requests");
        assert_eq!(requests.len(), if visible { 2 } else { 1 });
        assert!(requests.iter().all(|r| r.offers_image_tool == visible));
        assert!(requests[0].images.is_empty());
        if visible {
            assert_eq!(*host.calls.lock().expect("calls"), ["read_image"]);
            if choice == ApprovalChoice::ApproveOnce {
                assert!(
                    matches!(&requests[1].images[..], [ContentPart::Image { path: actual, mime, byte_count, .. }]
                    if actual == &path.canonicalize().expect("path") && mime == "image/gif" && *byte_count == gif.len() as u64)
                );
            } else {
                assert!(requests[1].images.is_empty());
            }
        }
    }
}
