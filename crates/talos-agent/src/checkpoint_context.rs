//! Summarizer-only eligibility projection; never a persistence or UI projection.

use std::collections::{HashMap, HashSet};

use talos_core::message::{ContentPart, Message, MessageToolResult};
use talos_core::tool::ToolResult;

use crate::{Agent, transient_text::PrivateTokens};

fn result_identity(name: &str, result: &MessageToolResult) -> [u8; 32] {
    use sha2::{Digest, Sha256};
    let mut hash = Sha256::new();
    for field in [name, result.tool_use_id.as_str(), result.content.as_str()] {
        hash.update(field.len().to_le_bytes());
        hash.update(field.as_bytes());
    }
    hash.update([u8::from(result.is_error)]);
    hash.finalize().into()
}

pub(crate) struct ResultReceipt {
    execution: Option<uuid::Uuid>,
    digest: [u8; 32],
    instance: std::sync::Weak<dyn talos_core::tool::AgentTool>,
}

impl Agent {
    pub(crate) fn has_checkpoint_result(&self, name: &str, result: &MessageToolResult) -> bool {
        let Ok(execution) = crate::persistence_snapshot::RECOVERY_EXECUTION.try_with(|id| *id)
        else {
            return false;
        };
        let Some(instance) = self.tools.instance_handle(name) else {
            return false;
        };
        let digest = result_identity(name, result);
        self.checkpoint_result_receipts
            .lock()
            .map(|receipts| {
                receipts.iter().any(|receipt| {
                    receipt.execution == Some(execution)
                        && receipt.digest == digest
                        && receipt.instance.ptr_eq(&instance)
                })
            })
            .unwrap_or(false)
    }

    /// Authorize only exact model-facing bytes observed at the execution boundary.
    /// Receipts are process-local and bounded; recovered history has no authority.
    pub(crate) fn record_checkpoint_result(&self, name: &str, result: &MessageToolResult) {
        // Notebook results are for the live tool loop only. A receipt would
        // let an in-turn checkpoint carry the page into later model requests.
        if name == "memory" && self.tools.is_builtin_instance(name) {
            return;
        }
        let Some(instance) = self.tools.instance_handle(name) else {
            return;
        };
        if let Ok(mut receipts) = self.checkpoint_result_receipts.lock() {
            if receipts.len() == 1024 {
                receipts.pop_front();
            }
            receipts.push_back(ResultReceipt {
                execution: crate::persistence_snapshot::RECOVERY_EXECUTION
                    .try_with(|id| *id)
                    .ok(),
                digest: result_identity(name, result),
                instance,
            });
        }
    }

    /// Project canonical messages for checkpoint generation. Arguments, reasoning
    /// and unverifiable tool payloads are excluded, including on recovered history.
    pub(crate) async fn prepare_checkpoint_projection<'a>(
        &self,
        messages: &'a [Message],
        private_tokens: &PrivateTokens,
        deadline: tokio::time::Instant,
    ) -> crate::compaction::CompactionResult<PreparedProjection<'a>> {
        let mut private = private_tokens.clone();
        let mut pending = HashMap::new();
        let mut seen = HashSet::new();
        let mut ambiguous = HashSet::new();
        for message in messages {
            projection_step(deadline).await?;
            if let Message::Assistant { tool_calls, .. } = message {
                for call in tool_calls {
                    if !seen.insert(call.id.as_str()) {
                        ambiguous.insert(call.id.as_str());
                    }
                }
            }
        }
        // Gather declared private tokens before projecting any echoed assistant text.
        let mut results = HashMap::new();
        let mut projection_bytes = 0usize;
        for (index, message) in messages.iter().enumerate() {
            projection_step(deadline).await?;
            match message {
                Message::Assistant { tool_calls, .. } => {
                    pending.clear();
                    for call in tool_calls {
                        if !ambiguous.contains(call.id.as_str()) {
                            pending.insert(call.id.as_str(), call.name.as_str());
                        }
                    }
                }
                Message::Tool { result } => {
                    if let Some(tool) =
                        pending
                            .remove(result.tool_use_id.as_str())
                            .and_then(|name| {
                                let instance = self.tools.instance_handle(name)?;
                                let verified = self
                                    .checkpoint_result_receipts
                                    .lock()
                                    .map(|receipts| {
                                        let digest = result_identity(name, result);
                                        receipts.iter().any(|receipt| {
                                            receipt.digest == digest
                                                && receipt.instance.ptr_eq(&instance)
                                        })
                                    })
                                    .unwrap_or(false);
                                verified.then(|| self.tools.get(name)).flatten()
                            })
                    {
                        let execution = ToolResult {
                            content: result.content.clone(),
                            is_error: result.is_error,
                            continuations: Vec::new(),
                            todo_presentation: None,
                        };
                        let tokens = tool.model_private_tokens(&execution);
                        for token in &tokens {
                            charge_projection_bytes(&mut projection_bytes, token.len())?;
                        }
                        private.extend(tokens);
                        // This is already canonical model-facing input. Never read
                        // external raw_content or display/export-only data here.
                        let content = tool.project_result(&execution).model_content;
                        let content = if content == result.content {
                            std::borrow::Cow::Borrowed(result.content.as_str())
                        } else {
                            charge_projection_bytes(&mut projection_bytes, content.len())?;
                            std::borrow::Cow::Owned(content)
                        };
                        results.insert(index, content);
                    }
                }
                _ => pending.clear(),
            }
        }
        projection_step(deadline).await?;
        Ok(PreparedProjection { private, results })
    }

    #[cfg(test)]
    pub(crate) async fn checkpoint_projection(
        &self,
        messages: &[Message],
        private: &PrivateTokens,
    ) -> crate::compaction::CompactionResult<Vec<Message>> {
        let prepared = self
            .prepare_checkpoint_projection(
                messages,
                private,
                tokio::time::Instant::now() + std::time::Duration::from_secs(120),
            )
            .await?;
        Ok(messages
            .iter()
            .enumerate()
            .map(|(index, message)| prepared.message(index, message))
            .collect())
    }
}

pub(crate) struct PreparedProjection<'a> {
    private: PrivateTokens,
    results: HashMap<usize, std::borrow::Cow<'a, str>>,
}

impl PreparedProjection<'_> {
    pub(crate) fn permits_checkpoint(&self, payload: &str) -> bool {
        crate::checkpoint_projection::checkpoint_is_public(payload, &self.private)
    }

    pub(crate) fn message(&self, index: usize, message: &Message) -> Message {
        match message {
            Message::Assistant {
                content,
                tool_calls,
                ..
            } => Message::Assistant {
                content: self.private.project(content),
                tool_calls: tool_calls
                    .iter()
                    .map(|call| talos_core::message::ToolCall {
                        id: call.id.clone(),
                        name: call.name.clone(),
                        input: serde_json::json!({}),
                    })
                    .collect(),
                reasoning: None,
            },
            Message::Tool { result } => Message::Tool {
                result: MessageToolResult {
                    tool_use_id: result.tool_use_id.clone(),
                    content: self
                        .results
                        .get(&index)
                        .map(|content| self.private.project(content))
                        .unwrap_or_else(|| {
                            "[tool payload excluded: unverifiable provenance]".into()
                        }),
                    is_error: result.is_error,
                },
            },
            Message::User { content } => Message::User {
                content: self.private.project(content),
            },
            Message::Context { content } => Message::Context {
                content: self.private.project(content),
            },
            Message::System { content, .. } => {
                let mut projected = message.clone();
                if let Message::System { content: text, .. } = &mut projected {
                    *text = self.private.project(content);
                }
                projected
            }
            Message::Multimodal { parts } => Message::Multimodal {
                // Summarization sees text only; it does not reload image payloads.
                parts: parts
                    .iter()
                    .filter_map(|part| match part {
                        ContentPart::Text { text } => Some(ContentPart::Text {
                            text: self.private.project(text),
                        }),
                        _ => None,
                    })
                    .collect(),
            },
        }
    }
}

async fn projection_step(
    deadline: tokio::time::Instant,
) -> crate::compaction::CompactionResult<()> {
    tokio::task::yield_now().await;
    if tokio::time::Instant::now() >= deadline {
        return Err(crate::compaction::CompactionError::CompactionFailed(
            "checkpoint projection deadline exceeded".into(),
        ));
    }
    Ok(())
}

// Tool callbacks own their returned allocation. Reject excessive aggregate
// output before building the token trie or copying it into request projections.
fn charge_projection_bytes(
    total: &mut usize,
    bytes: usize,
) -> crate::compaction::CompactionResult<()> {
    *total = total
        .checked_add(bytes)
        .filter(|value| *value <= 2 * 1024 * 1024)
        .ok_or_else(|| {
            crate::compaction::CompactionError::CompactionFailed(
                "checkpoint tool projection limit exceeded".into(),
            )
        })?;
    Ok(())
}

#[cfg(test)]
#[allow(deprecated)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use talos_core::message::ToolCall;
    use talos_core::tool::{AgentTool, ToolRegistry, ToolResultProjection};

    struct NeverCalledModel;
    #[async_trait::async_trait]
    impl talos_core::provider::LanguageModel for NeverCalledModel {
        async fn stream(
            &self,
            _: &[Message],
        ) -> talos_core::provider::ProviderResult<
            talos_core::provider::Receiver<talos_core::message::AgentEvent>,
        > {
            panic!("projection validation must not call a provider")
        }
    }

    struct ExpandingTool {
        tokens: bool,
    }
    #[async_trait::async_trait]
    impl AgentTool for ExpandingTool {
        fn name(&self) -> &str {
            "expanding"
        }
        fn description(&self) -> &str {
            "projection bound fixture"
        }
        fn parameters(&self) -> serde_json::Value {
            serde_json::json!({})
        }
        async fn execute(&self, _: serde_json::Value) -> ToolResult {
            ToolResult::success("small")
        }
        fn model_private_tokens(&self, _: &ToolResult) -> Vec<String> {
            if self.tokens {
                vec!["x".repeat(2 * 1024 * 1024 + 1)]
            } else {
                vec![]
            }
        }
        fn project_result(&self, _: &ToolResult) -> ToolResultProjection {
            ToolResultProjection {
                model_content: "x".repeat(1_100_000),
                display_content: String::new(),
                persistence_content: String::new(),
            }
        }
    }

    #[tokio::test]
    async fn live_notebook_pages_are_ineligible_even_with_a_matching_call_id() {
        use talos_core::tool::{ToolContribution, ToolContributionSource};
        struct Notebook;
        #[async_trait::async_trait]
        impl AgentTool for Notebook {
            fn name(&self) -> &str {
                "memory"
            }
            fn description(&self) -> &str {
                "fixture"
            }
            fn parameters(&self) -> serde_json::Value {
                serde_json::json!({})
            }
            async fn execute(&self, _: serde_json::Value) -> ToolResult {
                unreachable!()
            }
        }
        let mut registry = ToolRegistry::new();
        registry
            .register_builtin_contributions([ToolContribution::new(
                ToolContributionSource::new("talos-runtime:notebook"),
                Arc::new(Notebook),
            )])
            .expect("register");
        let agent = Agent::new(Arc::new(NeverCalledModel), registry);
        let result = MessageToolResult {
            tool_use_id: "call".into(),
            content: "private-page-marker".into(),
            is_error: false,
        };
        let input = serde_json::json!({"query":"private-query-marker","title":"private-heading-marker","content":"private-write-marker"});
        let messages = vec![
            Message::Assistant {
                content: String::new(),
                reasoning: None,
                tool_calls: vec![ToolCall {
                    id: "call".into(),
                    name: "memory".into(),
                    input,
                }],
            },
            Message::Tool {
                result: result.clone(),
            },
        ];
        crate::persistence_snapshot::RECOVERY_EXECUTION
            .scope(uuid::Uuid::new_v4(), async {
                agent.record_checkpoint_result("memory", &result);
                assert!(!agent.has_checkpoint_result("memory", &result));
                let projection = agent
                    .checkpoint_projection(&messages, &PrivateTokens::default())
                    .await
                    .expect("projection");
                let text = serde_json::to_string(&projection).expect("json");
                assert!(!text.contains("private-"));
                assert!(text.contains("tool payload excluded"));
            })
            .await;
    }

    #[tokio::test(start_paused = true)]
    async fn late_private_declaration_filters_earlier_pages_and_expiry_refuses_preparation() {
        struct LatePrivateTool;
        #[async_trait::async_trait]
        impl AgentTool for LatePrivateTool {
            fn name(&self) -> &str {
                "late_private"
            }
            fn description(&self) -> &str {
                "late declaration fixture"
            }
            fn parameters(&self) -> serde_json::Value {
                serde_json::json!({})
            }
            async fn execute(&self, _: serde_json::Value) -> ToolResult {
                ToolResult::success("visible")
            }
            fn model_private_tokens(&self, _: &ToolResult) -> Vec<String> {
                vec!["AFTER_PAGE_SECRET".into()]
            }
        }
        let mut registry = ToolRegistry::new();
        registry.register(Arc::new(LatePrivateTool));
        let agent = Agent::new(Arc::new(NeverCalledModel), registry);
        let mut messages = vec![Message::User {
            content: "prior echo AFTER_PAGE_SECRET".into(),
        }];
        messages.extend((0..8300).map(|i| Message::User {
            content: format!("filler {i}"),
        }));
        messages.push(Message::Assistant {
            content: String::new(),
            reasoning: None,
            tool_calls: vec![ToolCall {
                id: "late".into(),
                name: "late_private".into(),
                input: serde_json::json!({}),
            }],
        });
        let result = MessageToolResult {
            tool_use_id: "late".into(),
            content: "visible".into(),
            is_error: false,
        };
        agent.record_checkpoint_result("late_private", &result);
        messages.push(Message::Tool { result });
        let private = PrivateTokens::default();
        let deadline = || tokio::time::Instant::now() + std::time::Duration::from_secs(10);
        let prepared = agent
            .prepare_checkpoint_projection(&messages, &private, deadline())
            .await
            .expect("global privacy scan");
        assert!(!format!("{:?}", prepared.message(0, &messages[0])).contains("AFTER_PAGE_SECRET"));
        assert!(matches!(
            prepared.results.get(&(messages.len() - 1)),
            Some(std::borrow::Cow::Borrowed("visible"))
        ));
        assert!(
            format!("{:?}", messages[0]).contains("AFTER_PAGE_SECRET"),
            "raw history remains unchanged"
        );
        let work = agent.prepare_checkpoint_projection(&messages, &private, deadline());
        tokio::pin!(work);
        tokio::select! {
            biased;
            _ = &mut work => panic!("privacy scan must yield"),
            _ = std::future::ready(()) => {},
        }
        tokio::time::advance(std::time::Duration::from_secs(11)).await;
        assert!(
            work.await.is_err(),
            "partial scan cannot authorize any projection"
        );
    }

    #[tokio::test]
    async fn rejects_tool_projection_expansion_and_private_token_expansion() {
        for tokens in [false, true] {
            let mut registry = ToolRegistry::new();
            registry.register(Arc::new(ExpandingTool { tokens }));
            let agent = Agent::new(Arc::new(NeverCalledModel), registry);
            let mut messages = Vec::new();
            for id in ["one", "two"] {
                let result = MessageToolResult {
                    tool_use_id: id.into(),
                    content: "small".into(),
                    is_error: false,
                };
                agent.record_checkpoint_result("expanding", &result);
                messages.push(Message::Assistant {
                    content: String::new(),
                    reasoning: None,
                    tool_calls: vec![ToolCall {
                        id: id.into(),
                        name: "expanding".into(),
                        input: serde_json::json!({}),
                    }],
                });
                messages.push(Message::Tool { result });
            }
            let original = messages.clone();
            let error = agent
                .checkpoint_projection(&messages, &PrivateTokens::default())
                .await
                .expect_err("aggregate bound");
            assert!(
                error
                    .to_string()
                    .contains("checkpoint tool projection limit exceeded")
            );
            assert_eq!(messages, original);
        }
    }
}
