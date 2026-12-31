//! OpenAI Chat Completions SSE stream parsing.

mod tool_arguments;
use std::{collections::BTreeMap, time::Duration};
use talos_core::message::{ToolStreamFailure, ToolStreamFinish};

use futures_util::StreamExt;
use serde::Deserialize;
use serde_json::Value;
use talos_core::message::{AgentEvent, ReasoningBlock, StopReason, ToolCall, Usage};
use tokio::sync::mpsc;

use crate::{anthropic_stream::parse_invocation_text_calls, stream_utf8::Utf8StreamDecoder};

pub(crate) enum InvocationSender {
    Legacy(mpsc::Sender<AgentEvent>),
    Original {
        tx: mpsc::Sender<talos_core::provider::ProviderInvocationEvent>,
        browser_tools: Vec<String>,
    },
}

pub(crate) fn protected_call(
    id: String,
    name: String,
    raw: &str,
) -> Result<talos_core::provider::ProviderInvocationEvent, &'static str> {
    use talos_core::provider::ProviderInvocationEvent;
    if name == "computer" {
        talos_core::computer::ComputerToolRequest::validate_original(raw.as_bytes())
            .map_err(|_| "invalid original computer arguments")?;
        Ok(ProviderInvocationEvent::ComputerToolCall {
            id,
            name,
            arguments: raw.as_bytes().into(),
        })
    } else {
        let arguments = talos_core::tool::BrowserRawArguments::parse_original(raw)
            .map_err(|_| "invalid original browser arguments")?;
        Ok(ProviderInvocationEvent::BrowserToolCall {
            id,
            name,
            arguments,
        })
    }
}

impl InvocationSender {
    pub(crate) fn try_send(&self, event: AgentEvent) -> Result<(), ()> {
        match self {
            Self::Legacy(tx) => tx.try_send(event).map_err(|_| ()),
            Self::Original { tx, .. } => tx
                .try_send(talos_core::provider::ProviderInvocationEvent::Legacy(event))
                .map_err(|_| ()),
        }
    }

    pub(crate) fn buffers_compat_text(&self, protocol: talos_core::tool::ToolProtocol) -> bool {
        protocol != talos_core::tool::ToolProtocol::Native
            && matches!(self, Self::Original { browser_tools, .. } if !browser_tools.is_empty())
    }

    pub(crate) async fn release_compat_text(
        &self,
        text: &str,
        protocol: talos_core::tool::ToolProtocol,
    ) -> Result<(), ()> {
        if self.buffers_compat_text(protocol) {
            let delta = crate::browser_text_arguments::outside_tool_blocks(text).map_err(|_| ())?;
            if !delta.is_empty() {
                self.send(AgentEvent::TextDelta { delta }).await?;
            }
        }
        Ok(())
    }
    pub(crate) async fn send_invocation(
        &self,
        event: talos_core::provider::ProviderInvocationEvent,
    ) -> Result<(), ()> {
        match (self, event) {
            (Self::Original { tx, .. }, event) => tx.send(event).await.map_err(|_| ()),
            (Self::Legacy(tx), talos_core::provider::ProviderInvocationEvent::Legacy(event)) => {
                tx.send(event).await.map_err(|_| ())
            }
            _ => Err(()),
        }
    }
    pub(crate) async fn closed(&self) {
        match self {
            Self::Legacy(tx) => tx.closed().await,
            Self::Original { tx, .. } => tx.closed().await,
        }
    }

    pub(crate) async fn send(&self, event: AgentEvent) -> Result<(), ()> {
        match self {
            Self::Legacy(tx) => tx.send(event).await.map_err(|_| ()),
            Self::Original { tx, .. } => tx
                .send(talos_core::provider::ProviderInvocationEvent::Legacy(event))
                .await
                .map_err(|_| ()),
        }
    }

    pub(crate) fn is_browser(&self, name: &str) -> bool {
        matches!(self, Self::Original { browser_tools, .. } if browser_tools.iter().any(|tool| tool == name))
    }

    pub(crate) async fn native_call(&self, id: String, name: String, raw: &str) -> Result<(), ()> {
        if let Self::Original { tx, browser_tools } = self
            && browser_tools.contains(&name)
        {
            let event = match protected_call(id, name, raw) {
                Ok(event) => event,
                Err(message) => {
                    self.send(AgentEvent::Error {
                        message: message.into(),
                    })
                    .await?;
                    return Err(());
                }
            };
            return tx.send(event).await.map_err(|_| ());
        }
        let input = match serde_json::from_str(raw) {
            Ok(input) => input,
            Err(_) => {
                let _ = self
                    .send(AgentEvent::Error {
                        message: "invalid tool arguments JSON".into(),
                    })
                    .await;
                return Err(());
            }
        };
        self.send(AgentEvent::ToolCall {
            call: ToolCall { id, name, input },
            provenance: Default::default(),
            summary_fields: vec![],
        })
        .await
    }
}

/// OpenAI stream chunk for SSE response parsing.
#[derive(Debug, Clone, Deserialize)]
struct OpenAIStreamChunk {
    #[serde(default)]
    choices: Vec<OpenAIChoice>,
}

/// Choice within an OpenAI stream chunk.
#[derive(Debug, Clone, Deserialize)]
struct OpenAIChoice {
    #[serde(default)]
    delta: OpenAIDelta,
    #[serde(default, rename = "finish_reason")]
    finish_reason: Option<String>,
}

/// Delta content within an OpenAI stream choice.
#[derive(Debug, Clone, Default, Deserialize)]
struct OpenAIDelta {
    #[serde(default)]
    content: Option<String>,
    #[serde(default)]
    reasoning_content: Option<String>,
    #[serde(default)]
    reasoning: Option<String>,
    #[serde(default)]
    thinking: Option<String>,
    #[serde(default)]
    tool_calls: Option<Vec<OpenAIDeltaToolCall>>,
}

/// Tool call within an OpenAI stream delta.
#[derive(Debug, Clone, Deserialize)]
struct OpenAIDeltaToolCall {
    #[serde(default)]
    index: Option<usize>,
    #[serde(default)]
    id: Option<String>,
    #[serde(default, rename = "type")]
    #[allow(dead_code)]
    call_type: Option<String>,
    #[serde(default)]
    function: Option<OpenAIDeltaFunction>,
}

/// Function within an OpenAI stream delta tool call.
#[derive(Debug, Clone, Deserialize)]
struct OpenAIDeltaFunction {
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    arguments: Option<String>,
}

#[derive(Default)]
struct PendingToolCall {
    fragments: usize,
    id: String,
    name: String,
    arguments: String,
}

#[derive(Default)]
struct PendingToolCalls {
    // Preserve index order without treating gaps as additional calls.
    calls: BTreeMap<usize, PendingToolCall>,
    // Once a fragment omits its index, this response must stay on one index.
    implicit_index: Option<usize>,
}

impl PendingToolCalls {
    /// Announce new names only after the whole frame passes identity checks.
    fn push_frame(
        &mut self,
        deltas: Vec<OpenAIDeltaToolCall>,
    ) -> Result<Vec<String>, &'static str> {
        const AMBIGUOUS: &str = "missing tool call index for parallel calls";

        let mut starts = Vec::new();
        let parallel = deltas.len() > 1 || self.calls.len() > 1;
        for delta in deltas {
            let index = match delta.index {
                Some(index) if self.implicit_index.is_some_and(|only| index != only) => {
                    return Err(AMBIGUOUS);
                }
                Some(index) => index,
                None if parallel => return Err(AMBIGUOUS),
                None => {
                    let index = self.calls.keys().next().copied().unwrap_or(0);
                    self.implicit_index = Some(index);
                    index
                }
            };
            let call = self.calls.entry(index).or_default();
            if let Some(name) = call.push(delta)? {
                starts.push(name);
            }
        }
        Ok(starts)
    }
}

impl PendingToolCall {
    fn push(&mut self, delta: OpenAIDeltaToolCall) -> Result<Option<String>, &'static str> {
        if let Some(id) = delta.id.filter(|id| !id.is_empty()) {
            if self.id.is_empty() {
                self.id = id;
            } else if self.id != id {
                return Err("conflicting tool call identity: id");
            }
        }
        let Some(function) = delta.function else {
            return Ok(None);
        };
        let mut started = None;
        if let Some(name) = function.name.filter(|name| !name.is_empty()) {
            if self.name.is_empty() {
                self.name = name;
                started = Some(self.name.clone());
            } else if self.name != name {
                return Err("conflicting tool call identity: name");
            }
        }
        if let Some(args) = function.arguments {
            self.fragments += 1;
            self.arguments.push_str(&args);
        }
        Ok(started)
    }
}

pub(crate) async fn parse_sse_stream(
    response: reqwest::Response,
    tx: mpsc::Sender<AgentEvent>,
    first_packet_timeout: Duration,
    idle_timeout: Duration,
) {
    parse_sse_stream_with_mode(
        response,
        tx,
        first_packet_timeout,
        idle_timeout,
        talos_core::tool::ToolProtocol::Compat,
    )
    .await;
}

pub(crate) async fn parse_sse_stream_with_mode(
    response: reqwest::Response,
    tx: mpsc::Sender<AgentEvent>,
    first_packet_timeout: Duration,
    idle_timeout: Duration,
    protocol: talos_core::tool::ToolProtocol,
) {
    parse_sse_stream_with_integrity(
        response,
        InvocationSender::Legacy(tx),
        first_packet_timeout,
        idle_timeout,
        protocol,
    )
    .await;
}

pub(crate) async fn parse_sse_stream_with_integrity(
    response: reqwest::Response,
    tx: InvocationSender,
    first_packet_timeout: Duration,
    idle_timeout: Duration,
    protocol: talos_core::tool::ToolProtocol,
) {
    let _ = tx.send(AgentEvent::TurnStart).await;

    let mut stream = response.bytes_stream();
    let mut utf8_decoder = Utf8StreamDecoder::default();
    let mut buffer = String::new();
    let mut input_tokens: u32 = 0;
    let mut output_tokens: u32 = 0;
    let mut reasoning_tokens: u32 = 0;

    let mut pending = PendingToolCalls::default();
    let mut text_accumulator = String::new();
    let mut reasoning_text = String::new();
    let mut saw_first_packet = false;
    while let Some(chunk_result) = {
        let next_chunk = stream.next();
        let timeout = if saw_first_packet {
            idle_timeout
        } else {
            first_packet_timeout
        };
        let wait_result = tokio::select! {
            biased;
            _ = tx.closed() => return,
            result = tokio::time::timeout(timeout, next_chunk) => result,
        };

        match wait_result {
            Ok(next) => next,
            Err(_) => {
                pending
                    .report(&tx, ToolStreamFailure::Transport, None)
                    .await;
                let message = if saw_first_packet {
                    format!(
                        "stream-idle timeout: provider stopped sending data for {}s",
                        idle_timeout.as_secs()
                    )
                } else {
                    format!(
                        "first-packet timeout: no response from provider within {}s",
                        first_packet_timeout.as_secs()
                    )
                };
                let _ = tx.send(AgentEvent::Error { message }).await;
                return;
            }
        }
    } {
        saw_first_packet = true;
        let chunk = match chunk_result {
            Ok(bytes) => match utf8_decoder.push(&bytes) {
                Ok(s) => s,
                Err(_) => {
                    pending.report(&tx, ToolStreamFailure::Unknown, None).await;
                    let _ = tx
                        .send(AgentEvent::Error {
                            message: "provider stream decode error: invalid UTF-8 byte stream"
                                .into(),
                        })
                        .await;
                    return;
                }
            },
            Err(_) => {
                pending
                    .report(&tx, ToolStreamFailure::Transport, None)
                    .await;
                let _ = tx
                    .send(AgentEvent::Error {
                        message: "provider stream transport read error".into(),
                    })
                    .await;
                return;
            }
        };

        buffer.push_str(&chunk);
        // Normalize the accumulated buffer so CRLF split across transport chunks
        // is recognized as the same SSE line ending as LF.
        if buffer.contains("\r\n") {
            buffer = buffer.replace("\r\n", "\n");
        }

        while let Some(pos) = buffer.find("\n\n") {
            let event_text = buffer[..pos].to_string();
            buffer = buffer[pos + 2..].to_string();

            if event_text.trim().is_empty() {
                continue;
            }

            let data = extract_event_data(&event_text);

            // OpenAI sends `data: [DONE]` at the end
            if data.as_str().map(|s| s.trim()) == Some("[DONE]") {
                let text_calls = if protocol != talos_core::tool::ToolProtocol::Native {
                    match parse_invocation_text_calls(&text_accumulator, protocol, &tx) {
                        Ok(calls) => calls,
                        Err(message) => {
                            let _ = tx
                                .send(AgentEvent::Error {
                                    message: message.into(),
                                })
                                .await;
                            return;
                        }
                    }
                } else {
                    Vec::new()
                };
                let has_text_tool_calls = !text_calls.is_empty();
                if tx
                    .release_compat_text(&text_accumulator, protocol)
                    .await
                    .is_err()
                {
                    return;
                }
                for call in text_calls {
                    if tx.send_invocation(call).await.is_err() {
                        return;
                    }
                }
                // Some gateways send only `[DONE]`, without a finish_reason.
                let Ok(has_native_tool_calls) = pending.emit(&tx, protocol, None).await else {
                    return;
                };
                if !reasoning_text.is_empty() {
                    let _ = tx
                        .send(AgentEvent::ReasoningComplete {
                            blocks: vec![ReasoningBlock::Plain {
                                text: std::mem::take(&mut reasoning_text),
                            }],
                        })
                        .await;
                }
                let _ = tx
                    .send(AgentEvent::TurnEnd {
                        stop_reason: if has_native_tool_calls || has_text_tool_calls {
                            StopReason::ToolUse
                        } else {
                            StopReason::EndTurn
                        },
                        usage: Usage {
                            input_tokens,
                            output_tokens,
                            cache_read_tokens: 0,
                            cache_write_tokens: 0,
                            reasoning_tokens,
                        },
                    })
                    .await;
                return;
            }

            if let Some(message) = extract_openai_stream_error(&data) {
                pending.report(&tx, ToolStreamFailure::Unknown, None).await;
                let _ = tx.send(AgentEvent::Error { message }).await;
                return;
            }

            let mut lines = event_text
                .lines()
                .filter_map(|line| line.trim().strip_prefix("data:"));
            let Some(raw) = lines.next() else { continue };
            if raw.trim().is_empty() {
                continue;
            }
            let chunk: OpenAIStreamChunk = match serde_json::from_str(raw) {
                Ok(c) if lines.next().is_none() => c,
                _ => {
                    pending.report(&tx, ToolStreamFailure::Unknown, None).await;
                    let _ = tx
                        .send(AgentEvent::Error {
                            message: "invalid provider stream frame".into(),
                        })
                        .await;
                    return;
                }
            };

            if let Some((input, output, reasoning)) = extract_openai_usage(&data) {
                input_tokens = input;
                output_tokens = output;
                reasoning_tokens = reasoning;
            }

            let Some(choice) = chunk.choices.into_iter().next() else {
                continue;
            };

            if let Some(ref text) = choice.delta.content
                && !text.is_empty()
            {
                text_accumulator.push_str(text);
                if !tx.buffers_compat_text(protocol) {
                    let _ = tx
                        .send(AgentEvent::TextDelta {
                            delta: text.clone(),
                        })
                        .await;
                }
            }

            if let Some(reasoning_content) = choice
                .delta
                .reasoning_content
                .as_ref()
                .or(choice.delta.reasoning.as_ref())
                .or(choice.delta.thinking.as_ref())
                && !reasoning_content.is_empty()
            {
                reasoning_text.push_str(reasoning_content);
                let _ = tx
                    .send(AgentEvent::ThinkingDelta {
                        delta: reasoning_content.clone(),
                    })
                    .await;
            }

            if let Some(tool_calls) = choice.delta.tool_calls {
                let starts = match pending.push_frame(tool_calls) {
                    Ok(starts) => starts,
                    Err(message) => {
                        // Keep the legacy identity-error sequence unchanged.
                        if matches!(tx, InvocationSender::Original { .. }) {
                            pending
                                .report(
                                    &tx,
                                    ToolStreamFailure::Unknown,
                                    choice.finish_reason.as_deref().map(classify_finish),
                                )
                                .await;
                        }
                        let _ = tx
                            .send(AgentEvent::Error {
                                message: message.into(),
                            })
                            .await;
                        return;
                    }
                };
                for name in starts {
                    if tx.send(AgentEvent::ToolCallStarted { name }).await.is_err() {
                        return;
                    }
                }
            }

            if let Some(ref finish_reason) = choice.finish_reason {
                let finish = classify_finish(finish_reason);
                let requested_stop_reason = match finish {
                    ToolStreamFinish::Stop => StopReason::EndTurn,
                    ToolStreamFinish::ToolCalls => StopReason::ToolUse,
                    ToolStreamFinish::Length => StopReason::MaxTokens,
                    _ => {
                        pending
                            .report(&tx, ToolStreamFailure::Unknown, Some(finish))
                            .await;
                        let message = match finish {
                            ToolStreamFinish::ContentFilter => {
                                "provider response filtered by content policy (finish_reason=content_filter)"
                            }
                            ToolStreamFinish::FunctionCall => {
                                "provider requested deprecated legacy function_call (finish_reason=function_call); use tool_calls"
                            }
                            _ => "unsupported provider finish_reason: unknown",
                        };
                        let _ = tx
                            .send(AgentEvent::Error {
                                message: message.into(),
                            })
                            .await;
                        return;
                    }
                };

                if pending.emit(&tx, protocol, Some(finish)).await.is_err() {
                    return;
                }

                let text_calls = if protocol != talos_core::tool::ToolProtocol::Native {
                    match parse_invocation_text_calls(&text_accumulator, protocol, &tx) {
                        Ok(calls) => calls,
                        Err(message) => {
                            let _ = tx
                                .send(AgentEvent::Error {
                                    message: message.into(),
                                })
                                .await;
                            return;
                        }
                    }
                } else {
                    Vec::new()
                };
                if tx
                    .release_compat_text(&text_accumulator, protocol)
                    .await
                    .is_err()
                {
                    return;
                }
                for call in text_calls {
                    if tx.send_invocation(call).await.is_err() {
                        return;
                    }
                }

                if !reasoning_text.is_empty() {
                    let _ = tx
                        .send(AgentEvent::ReasoningComplete {
                            blocks: vec![ReasoningBlock::Plain {
                                text: std::mem::take(&mut reasoning_text),
                            }],
                        })
                        .await;
                }

                let _ = tx
                    .send(AgentEvent::TurnEnd {
                        stop_reason: requested_stop_reason,
                        usage: Usage {
                            input_tokens,
                            output_tokens,
                            cache_read_tokens: 0,
                            cache_write_tokens: 0,
                            reasoning_tokens,
                        },
                    })
                    .await;
                return;
            }
        }
    }

    if utf8_decoder.finish().is_err() {
        pending.report(&tx, ToolStreamFailure::Unknown, None).await;
        let _ = tx
            .send(AgentEvent::Error {
                message: "provider stream decode error: invalid UTF-8 byte stream".into(),
            })
            .await;
        return;
    }

    pending
        .report(&tx, ToolStreamFailure::MissingTerminal, None)
        .await;
    let _ = tx
        .send(AgentEvent::Error {
            message:
                "provider stream closed without explicit terminal signal ([DONE] or finish_reason)"
                    .into(),
        })
        .await;
}

fn classify_finish(reason: &str) -> ToolStreamFinish {
    match reason {
        "stop" => ToolStreamFinish::Stop,
        "tool_calls" => ToolStreamFinish::ToolCalls,
        "length" => ToolStreamFinish::Length,
        "content_filter" => ToolStreamFinish::ContentFilter,
        "function_call" => ToolStreamFinish::FunctionCall,
        _ => ToolStreamFinish::Other,
    }
}

fn finalized_tool_call_id(raw_id: &str, index: usize) -> String {
    if raw_id.is_empty() {
        format!("call_{index}")
    } else {
        raw_id.to_string()
    }
}

fn extract_event_data(event_text: &str) -> Value {
    for line in event_text.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("data:") {
            let trimmed = rest.trim();
            // Return as string for [DONE] check
            if trimmed == "[DONE]" {
                return Value::String(trimmed.to_string());
            }
            if let Ok(value) = serde_json::from_str::<Value>(trimmed) {
                return value;
            }
        }
    }
    Value::Null
}

fn extract_openai_usage(data: &Value) -> Option<(u32, u32, u32)> {
    let usage_data = data.get("usage").filter(|usage| !usage.is_null())?;
    let input_tokens = usage_data
        .get("prompt_tokens")
        .and_then(|v| v.as_u64())
        .unwrap_or(0) as u32;
    let output_tokens = usage_data
        .get("completion_tokens")
        .and_then(|v| v.as_u64())
        .unwrap_or(0) as u32;
    let reasoning_tokens = usage_data
        .get("completion_tokens_details")
        .and_then(|details| details.get("reasoning_tokens"))
        .and_then(|v| v.as_u64())
        .unwrap_or(0) as u32;
    Some((input_tokens, output_tokens, reasoning_tokens))
}

fn extract_openai_stream_error(data: &Value) -> Option<String> {
    let error = data.get("error")?;
    // Only locally defined labels can reach events, history and exports.
    Some(
        match error.get("type").and_then(Value::as_str) {
            Some("server_error") => "provider stream error (server_error)",
            _ => "provider stream error",
        }
        .into(),
    )
}

#[cfg(test)]
#[allow(warnings)]
mod tests {
    use super::*;
    use crate::openai::OpenAIProvider;
    use crate::openai::{CHAT_COMPLETIONS_PATH, OPENAI_API_URL};
    use crate::openai_request::{
        EMPTY_ASSISTANT_MESSAGE, EMPTY_ASSISTANT_TOOL_CALL_MESSAGE, EMPTY_TOOL_RESULT_MESSAGE,
        EMPTY_USER_MESSAGE, OpenAIFunction, OpenAIMessage, OpenAIToolCall, build_request_body,
    };
    use serde_json::json;
    use talos_config::ProviderTimeoutConfig;
    use talos_config::{ReasoningEffort, ReasoningOptions};
    use talos_core::message::Message;
    use talos_core::message::{AssistantReasoning, ReasoningBlock};
    use talos_core::provider::{LanguageModel, ProviderError};

    async fn spawn_chunked_sse_server(
        chunks: Vec<(Duration, String)>,
        close_after: Option<Duration>,
    ) -> String {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        use tokio::net::TcpListener;

        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("test operation should succeed");
        let addr = listener
            .local_addr()
            .expect("test operation should succeed");

        tokio::spawn(async move {
            let (mut socket, _) = listener
                .accept()
                .await
                .expect("test operation should succeed");
            let mut req_buf = [0_u8; 1024];
            let _ = socket.read(&mut req_buf).await;

            let headers = concat!(
                "HTTP/1.1 200 OK\r\n",
                "Content-Type: text/event-stream\r\n",
                "Transfer-Encoding: chunked\r\n",
                "Connection: close\r\n\r\n"
            );
            socket
                .write_all(headers.as_bytes())
                .await
                .expect("test operation should succeed");
            socket.flush().await.expect("test operation should succeed");

            for (delay, payload) in chunks {
                tokio::time::sleep(delay).await;
                let frame = format!("{:X}\r\n{}\r\n", payload.len(), payload);
                socket
                    .write_all(frame.as_bytes())
                    .await
                    .expect("test operation should succeed");
                socket.flush().await.expect("test operation should succeed");
            }

            if let Some(delay) = close_after {
                tokio::time::sleep(delay).await;
            }

            let _ = socket.write_all(b"0\r\n\r\n").await;
            let _ = socket.flush().await;
        });

        format!("http://{addr}")
    }

    #[test]
    fn build_request_body_user_only() {
        let messages = vec![Message::User {
            content: "Hello".into(),
        }];
        let body = build_request_body("gpt-4o", &messages, &[], None, None);

        assert_eq!(body["model"], "gpt-4o");
        assert_eq!(body["stream"], true);
        assert_eq!(body["stream_options"]["include_usage"], true);
        assert_eq!(body["messages"][0]["role"], "user");
        assert_eq!(body["messages"][0]["content"], "Hello");
    }

    #[test]
    fn build_request_body_requests_streaming_usage() {
        let body = build_request_body("gpt-4o", &[], &[], None, None);

        assert_eq!(body["stream"], true);
        assert_eq!(body["stream_options"]["include_usage"], true);
    }

    #[test]
    fn test_openai_reasoning_effort_request() {
        let body = build_request_body(
            "o3",
            &[],
            &[],
            Some(&ReasoningOptions {
                effort: Some(ReasoningEffort::High),
                budget_tokens: None,
                replay: true,
            }),
            Some(2048),
        );

        assert_eq!(body["reasoning_effort"], "high");
        assert_eq!(body["max_completion_tokens"], 2048);
    }

    #[test]
    fn test_openai_non_reasoning_preserves_output_ceiling() {
        let body = build_request_body("gpt-4o", &[], &[], None, Some(2048));

        assert!(body.get("reasoning_effort").is_none());
        assert_eq!(body["max_completion_tokens"], 2048);
    }

    #[test]
    fn build_request_body_keeps_system_message_first() {
        let messages = vec![
            Message::System {
                content: "Stable system prompt".into(),
                cache_markers: Vec::new(),
            },
            Message::User {
                content: "Hello".into(),
            },
        ];
        let body = build_request_body("gpt-4o", &messages, &[], None, None);

        assert_eq!(body["messages"][0]["role"], "system");
        assert_eq!(body["messages"][0]["content"], "Stable system prompt");
        assert_eq!(body["messages"][1]["role"], "user");
    }

    #[test]
    fn build_request_body_with_tool_calls() {
        let messages = vec![
            Message::User {
                content: "List files".into(),
            },
            Message::Assistant {
                content: String::new(),
                tool_calls: vec![ToolCall {
                    id: "call_1".into(),
                    name: "bash".into(),
                    input: json!({"command": "ls"}),
                }],
                reasoning: None,
            },
            Message::Tool {
                result: talos_core::message::MessageToolResult {
                    tool_use_id: "call_1".into(),
                    content: "file1.rs\nfile2.rs".into(),
                    is_error: false,
                },
            },
        ];
        let body = build_request_body("gpt-4o", &messages, &[], None, None);

        assert_eq!(body["messages"][1]["role"], "assistant");
        let tool_calls = body["messages"][1]["tool_calls"]
            .as_array()
            .expect("test operation should succeed");
        assert_eq!(tool_calls.len(), 1);
        assert_eq!(tool_calls[0]["id"], "call_1");
        assert_eq!(tool_calls[0]["type"], "function");
        assert_eq!(tool_calls[0]["function"]["name"], "bash");
    }

    #[test]
    fn build_request_body_strips_unmatched_assistant_tool_calls() {
        let messages = vec![
            Message::Assistant {
                content: String::new(),
                tool_calls: vec![ToolCall {
                    id: "call_1".into(),
                    name: "bash".into(),
                    input: json!({"command": "ls"}),
                }],
                reasoning: None,
            },
            Message::User {
                content: "continue".into(),
            },
        ];
        let body = build_request_body("gpt-4o", &messages, &[], None, None);

        assert_eq!(body["messages"][0]["role"], "assistant");
        assert!(body["messages"][0].get("tool_calls").is_none());
        assert_eq!(body["messages"][0]["content"], EMPTY_ASSISTANT_MESSAGE);
        assert_eq!(body["messages"][1]["role"], "user");
    }

    #[test]
    fn build_request_body_drops_orphan_tool_result() {
        let messages = vec![Message::Tool {
            result: talos_core::message::MessageToolResult {
                tool_use_id: "call_1".into(),
                content: "file1.rs\nfile2.rs".into(),
                is_error: false,
            },
        }];
        let body = build_request_body("gpt-4o", &messages, &[], None, None);

        assert!(
            body["messages"]
                .as_array()
                .expect("test operation should succeed")
                .is_empty()
        );
    }

    #[test]
    fn build_request_body_keeps_matched_tool_result() {
        let messages = vec![
            Message::Assistant {
                content: String::new(),
                tool_calls: vec![ToolCall {
                    id: "call_1".into(),
                    name: "bash".into(),
                    input: json!({"command": "ls"}),
                }],
                reasoning: None,
            },
            Message::Tool {
                result: talos_core::message::MessageToolResult {
                    tool_use_id: "call_1".into(),
                    content: "file1.rs\nfile2.rs".into(),
                    is_error: false,
                },
            },
        ];
        let body = build_request_body("gpt-4o", &messages, &[], None, None);

        assert_eq!(body["messages"][1]["role"], "tool");
        assert_eq!(body["messages"][1]["tool_call_id"], "call_1");
        assert_eq!(body["messages"][1]["content"], "file1.rs\nfile2.rs");
    }

    #[test]
    fn build_request_body_assistant_with_text() {
        let messages = vec![Message::Assistant {
            content: "I'll help with that.".into(),
            tool_calls: vec![],
            reasoning: None,
        }];
        let body = build_request_body("gpt-4o", &messages, &[], None, None);

        assert_eq!(body["messages"][0]["role"], "assistant");
        assert_eq!(body["messages"][0]["content"], "I'll help with that.");
        assert!(body["messages"][0]["tool_calls"].is_null());
    }

    #[test]
    fn build_request_body_replaces_empty_text_content() {
        let messages = vec![
            Message::User {
                content: " ".into(),
            },
            Message::Assistant {
                content: String::new(),
                tool_calls: vec![ToolCall {
                    id: "call_1".into(),
                    name: "bash".into(),
                    input: json!({"command": "true"}),
                }],
                reasoning: None,
            },
            Message::Tool {
                result: talos_core::message::MessageToolResult {
                    tool_use_id: "call_1".into(),
                    content: String::new(),
                    is_error: false,
                },
            },
        ];
        let body = build_request_body("gpt-4o", &messages, &[], None, None);

        assert_eq!(body["messages"][0]["content"], EMPTY_USER_MESSAGE);
        assert_eq!(
            body["messages"][1]["content"],
            EMPTY_ASSISTANT_TOOL_CALL_MESSAGE
        );
        assert_eq!(body["messages"][2]["content"], EMPTY_TOOL_RESULT_MESSAGE);
    }

    #[test]
    fn build_request_body_assistant_tool_call_has_non_empty_content() {
        let messages = vec![
            Message::Assistant {
                content: String::new(),
                tool_calls: vec![ToolCall {
                    id: "call_1".into(),
                    name: "bash".into(),
                    input: json!({"command": "true"}),
                }],
                reasoning: None,
            },
            Message::Tool {
                result: talos_core::message::MessageToolResult {
                    tool_use_id: "call_1".into(),
                    content: "ok".into(),
                    is_error: false,
                },
            },
        ];
        let body = build_request_body("gpt-4o", &messages, &[], None, None);

        assert_eq!(
            body["messages"][0]["content"],
            EMPTY_ASSISTANT_TOOL_CALL_MESSAGE
        );
        assert!(body["messages"][0]["tool_calls"].is_array());
    }

    #[test]
    fn test_openai_reasoning_content_replay() {
        let messages = vec![Message::Assistant {
            content: "Result".into(),
            tool_calls: vec![],
            reasoning: Some(AssistantReasoning {
                provider: "my-gateway".into(),
                model: "glm-5".into(),
                blocks: vec![
                    ReasoningBlock::Plain {
                        text: "first ".into(),
                    },
                    ReasoningBlock::Thinking {
                        text: "ignored".into(),
                        signature: Some("sig".into()),
                    },
                    ReasoningBlock::Plain {
                        text: "second".into(),
                    },
                ],
            }),
        }];

        let body = build_request_body("glm-5", &messages, &[], None, None);

        assert_eq!(body["messages"][0]["reasoning_content"], "first second");
    }

    #[test]
    fn openai_provider_default_base_url() {
        let provider = OpenAIProvider::new("sk-test", "gpt-4o");
        assert_eq!(provider.base_url, OPENAI_API_URL);
    }

    #[test]
    fn openai_provider_custom_base_url() {
        let provider =
            OpenAIProvider::new("sk-test", "gpt-4o").with_base_url("http://localhost:8080/v1");
        assert_eq!(provider.base_url, "http://localhost:8080/v1");
    }

    #[test]
    fn endpoint_url_appends_chat_completions_to_default_base() {
        let provider = OpenAIProvider::new("sk-test", "gpt-4o");
        assert_eq!(
            provider.endpoint_url(),
            "https://api.openai.com/v1/chat/completions"
        );
    }

    #[test]
    fn endpoint_url_appends_chat_completions_to_custom_base() {
        let provider = OpenAIProvider::new("sk-test", "glm-5")
            .with_base_url("https://token-plan.cn-beijing.maas.aliyuncs.com/compatible-mode/v1");
        assert_eq!(
            provider.endpoint_url(),
            "https://token-plan.cn-beijing.maas.aliyuncs.com/compatible-mode/v1/chat/completions"
        );
    }

    #[test]
    fn endpoint_url_strips_trailing_slash_before_appending() {
        let provider = OpenAIProvider::new("sk-test", "gpt-4o")
            .with_base_url("https://gateway.example.com/v1/");
        assert_eq!(
            provider.endpoint_url(),
            "https://gateway.example.com/v1/chat/completions"
        );
    }

    #[test]
    fn extract_event_data_valid_json() {
        let event_text = "data: {\"choices\":[{\"delta\":{\"content\":\"hello\"}}]}\n\n";
        let data = extract_event_data(event_text);
        assert!(data.is_object());
        assert_eq!(data["choices"][0]["delta"]["content"], "hello");
    }

    #[test]
    fn extract_event_data_done() {
        let event_text = "data: [DONE]\n\n";
        let data = extract_event_data(event_text);
        assert_eq!(data.as_str(), Some("[DONE]"));
    }

    #[test]
    fn extract_event_data_empty() {
        let event_text = "\n\n";
        let data = extract_event_data(event_text);
        assert!(data.is_null());
    }

    #[test]
    fn openai_stream_chunk_deserialize_text_only() {
        let json_str = r#"{
            "id": "chatcmpl-123",
            "object": "chat.completion.chunk",
            "created": 1234567890,
            "model": "gpt-4o",
            "choices": [{
                "index": 0,
                "delta": {"content": "Hello"},
                "finish_reason": null
            }]
        }"#;
        let chunk: OpenAIStreamChunk =
            serde_json::from_str(json_str).expect("test operation should succeed");
        assert_eq!(chunk.choices[0].delta.content, Some("Hello".into()));
        assert!(chunk.choices[0].delta.tool_calls.is_none());
        assert!(chunk.choices[0].delta.reasoning_content.is_none());
        assert!(chunk.choices[0].finish_reason.is_none());
    }

    #[test]
    fn openai_stream_chunk_deserialize_reasoning_content() {
        let json_str = r#"{
            "choices": [{
                "delta": {"reasoning_content": "thinking chunk"},
                "finish_reason": null
            }]
        }"#;
        let chunk: OpenAIStreamChunk =
            serde_json::from_str(json_str).expect("test operation should succeed");
        assert_eq!(
            chunk.choices[0].delta.reasoning_content,
            Some("thinking chunk".into())
        );
    }

    #[test]
    fn openai_stream_chunk_deserializes_reasoning_aliases() {
        let reasoning: OpenAIStreamChunk =
            serde_json::from_str(r#"{"choices":[{"delta":{"reasoning":"MiniMax reasoning"}}]}"#)
                .expect("reasoning alias must deserialize");
        assert_eq!(
            reasoning.choices[0].delta.reasoning.as_deref(),
            Some("MiniMax reasoning")
        );

        let thinking: OpenAIStreamChunk =
            serde_json::from_str(r#"{"choices":[{"delta":{"thinking":"MiniMax thinking"}}]}"#)
                .expect("thinking alias must deserialize");
        assert_eq!(
            thinking.choices[0].delta.thinking.as_deref(),
            Some("MiniMax thinking")
        );
    }

    #[test]
    fn openai_stream_chunk_deserialize_tool_call() {
        let json_str = r#"{
            "id": "chatcmpl-123",
            "object": "chat.completion.chunk",
            "created": 1234567890,
            "model": "gpt-4o",
            "choices": [{
                "index": 0,
                "delta": {
                    "tool_calls": [{
                        "index": 0,
                        "id": "call_abc123",
                        "type": "function",
                        "function": {
                            "name": "bash",
                            "arguments": "{\"command\": \"ls\"}"
                        }
                    }]
                },
                "finish_reason": null
            }]
        }"#;
        let chunk: OpenAIStreamChunk =
            serde_json::from_str(json_str).expect("test operation should succeed");
        let tool_calls = chunk.choices[0]
            .delta
            .tool_calls
            .clone()
            .expect("test operation should succeed");
        assert_eq!(tool_calls.len(), 1);
        assert_eq!(tool_calls[0].id, Some("call_abc123".into()));
        assert_eq!(
            tool_calls[0]
                .function
                .as_ref()
                .expect("test operation should succeed")
                .name,
            Some("bash".into())
        );
        assert_eq!(
            tool_calls[0]
                .function
                .as_ref()
                .expect("test operation should succeed")
                .arguments,
            Some("{\"command\": \"ls\"}".into())
        );
    }

    #[test]
    fn openai_stream_chunk_deserialize_finish_reason() {
        let json_str = r#"{
            "id": "chatcmpl-123",
            "object": "chat.completion.chunk",
            "created": 1234567890,
            "model": "gpt-4o",
            "choices": [{
                "index": 0,
                "delta": {},
                "finish_reason": "stop"
            }]
        }"#;
        let chunk: OpenAIStreamChunk =
            serde_json::from_str(json_str).expect("test operation should succeed");
        assert_eq!(chunk.choices[0].finish_reason, Some("stop".into()));
    }

    #[test]
    fn openai_stream_chunk_deserialize_finish_tool_calls() {
        let json_str = r#"{
            "id": "chatcmpl-123",
            "object": "chat.completion.chunk",
            "created": 1234567890,
            "model": "gpt-4o",
            "choices": [{
                "index": 0,
                "delta": {},
                "finish_reason": "tool_calls"
            }]
        }"#;
        let chunk: OpenAIStreamChunk =
            serde_json::from_str(json_str).expect("test operation should succeed");
        assert_eq!(chunk.choices[0].finish_reason, Some("tool_calls".into()));
    }

    #[test]
    fn openai_stream_chunk_deserialize_empty_choices() {
        let json_str = r#"{
            "id": "chatcmpl-123",
            "object": "chat.completion.chunk",
            "created": 1234567890,
            "model": "gpt-4o",
            "choices": []
        }"#;
        let chunk: OpenAIStreamChunk =
            serde_json::from_str(json_str).expect("test operation should succeed");
        assert!(chunk.choices.is_empty());
    }

    #[test]
    fn extract_openai_usage_reads_usage_only_chunk() {
        let data = json!({
            "id": "chatcmpl-123",
            "object": "chat.completion.chunk",
            "choices": [],
            "usage": {
                "prompt_tokens": 123,
                "completion_tokens": 45,
                "completion_tokens_details": {
                    "reasoning_tokens": 12
                },
                "total_tokens": 168
            }
        });

        assert_eq!(extract_openai_usage(&data), Some((123, 45, 12)));
    }

    #[test]
    fn test_openai_reasoning_tokens_extraction() {
        let data = json!({
            "usage": {
                "prompt_tokens": 10,
                "completion_tokens": 20,
                "completion_tokens_details": {
                    "reasoning_tokens": 7
                }
            }
        });

        assert_eq!(extract_openai_usage(&data), Some((10, 20, 7)));
    }

    #[test]
    fn extract_openai_usage_ignores_null_usage() {
        let data = json!({
            "choices": [],
            "usage": null
        });

        assert_eq!(extract_openai_usage(&data), None);
    }

    #[test]
    fn chat_stream_error_discards_unknown_types_and_strings() {
        for error in [
            json!("fixture-only"),
            json!({"type":"fixture-only","message":"fixture-only"}),
        ] {
            assert_eq!(
                extract_openai_stream_error(&json!({"error":error})).as_deref(),
                Some("provider stream error")
            );
        }
    }

    #[test]
    fn extract_openai_stream_error_reads_object_error() {
        let data = json!({
            "error": {
                "message": "upstream failed",
                "type": "server_error"
            },
            "choices": []
        });

        assert_eq!(
            extract_openai_stream_error(&data),
            Some("provider stream error (server_error)".to_string())
        );
    }

    #[tokio::test]
    async fn parse_sse_stream_retains_usage_only_chunk() {
        let mut server = mockito::Server::new_async().await;
        let stream_body = concat!(
            "data: {\"choices\":[{\"index\":0,\"delta\":{\"content\":\"hello\"},\"finish_reason\":null}]}\n\n",
            "data: {\"choices\":[],\"usage\":{\"prompt_tokens\":123,\"completion_tokens\":45,\"completion_tokens_details\":{\"reasoning_tokens\":9},\"total_tokens\":168}}\n\n",
            "data: [DONE]\n\n"
        );
        let _mock = server
            .mock("GET", "/stream")
            .with_status(200)
            .with_header("content-type", "text/event-stream")
            .with_body(stream_body)
            .create_async()
            .await;
        let response = reqwest::get(format!("{}/stream", server.url()))
            .await
            .expect("test operation should succeed");
        let (tx, mut rx) = mpsc::channel(8);

        parse_sse_stream(
            response,
            tx,
            Duration::from_secs(30),
            Duration::from_secs(90),
        )
        .await;

        let mut final_usage = None;
        while let Some(event) = rx.recv().await {
            if let AgentEvent::TurnEnd { usage, .. } = event {
                final_usage = Some(usage);
            }
        }

        let usage = final_usage.expect("test operation should succeed");
        assert_eq!(usage.input_tokens, 123);
        assert_eq!(usage.output_tokens, 45);
        assert_eq!(usage.reasoning_tokens, 9);
    }

    #[tokio::test]
    async fn parse_sse_stream_error_chunk_emits_terminal_error() {
        let mut server = mockito::Server::new_async().await;
        let stream_body = concat!(
            "data: {\"choices\":[{\"index\":0,\"delta\":{\"content\":\"partial\"},\"finish_reason\":null}]}\n\n",
            "data: {\"error\":{\"message\":\"gateway aborted\",\"type\":\"server_error\"},\"choices\":[]}\n\n"
        );
        let _mock = server
            .mock("GET", "/stream")
            .with_status(200)
            .with_header("content-type", "text/event-stream")
            .with_body(stream_body)
            .create_async()
            .await;
        let response = reqwest::get(format!("{}/stream", server.url()))
            .await
            .expect("test operation should succeed");
        let (tx, mut rx) = mpsc::channel(16);

        parse_sse_stream(
            response,
            tx,
            Duration::from_secs(30),
            Duration::from_secs(90),
        )
        .await;

        let mut text = String::new();
        let mut error = None;
        let mut saw_turn_end = false;
        while let Some(event) = rx.recv().await {
            match event {
                AgentEvent::TextDelta { delta } => text.push_str(&delta),
                AgentEvent::Error { message } => error = Some(message),
                AgentEvent::TurnEnd { .. } => saw_turn_end = true,
                _ => {}
            }
        }

        assert_eq!(text, "partial");
        assert_eq!(
            error.as_deref(),
            Some("provider stream error (server_error)")
        );
        assert!(
            !saw_turn_end,
            "provider error chunks must not be converted to successful TurnEnd"
        );
    }

    #[tokio::test]
    async fn parse_sse_stream_synthesizes_missing_tool_call_id() {
        let mut server = mockito::Server::new_async().await;
        let stream_body = concat!(
            "data: {\"choices\":[{\"index\":0,\"delta\":{\"tool_calls\":[{\"index\":0,\"type\":\"function\",\"function\":{\"name\":\"tree\",\"arguments\":\"{\\\"path\\\":\\\".\\\"}\"}}]},\"finish_reason\":null}]}\n\n",
            "data: {\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"tool_calls\"}]}\n\n"
        );
        let _mock = server
            .mock("GET", "/stream")
            .with_status(200)
            .with_header("content-type", "text/event-stream")
            .with_body(stream_body)
            .create_async()
            .await;
        let response = reqwest::get(format!("{}/stream", server.url()))
            .await
            .expect("test operation should succeed");
        let (tx, mut rx) = mpsc::channel(16);

        parse_sse_stream(
            response,
            tx,
            Duration::from_secs(30),
            Duration::from_secs(90),
        )
        .await;

        let mut tool_call = None;
        let mut stop_reason = None;
        while let Some(event) = rx.recv().await {
            match event {
                AgentEvent::ToolCall { call, .. } => tool_call = Some(call),
                AgentEvent::TurnEnd {
                    stop_reason: reason,
                    ..
                } => stop_reason = Some(reason),
                _ => {}
            }
        }

        let call = tool_call.expect("missing-id tool call should still be emitted");
        assert_eq!(call.id, "call_0");
        assert_eq!(call.name, "tree");
        assert_eq!(call.input, json!({ "path": "." }));
        assert_eq!(stop_reason, Some(StopReason::ToolUse));
    }

    #[tokio::test]
    async fn parse_sse_stream_accumulates_split_id_name_args_chunks() {
        let mut server = mockito::Server::new_async().await;
        let stream_body = concat!(
            "data: {\"choices\":[{\"index\":0,\"delta\":{\"tool_calls\":[{\"index\":0,\"id\":\"call_abc\",\"type\":\"function\"}]},\"finish_reason\":null}]}\n\n",
            "data: {\"choices\":[{\"index\":0,\"delta\":{\"tool_calls\":[{\"index\":0,\"function\":{\"name\":\"get_weather\"}}]},\"finish_reason\":null}]}\n\n",
            "data: {\"choices\":[{\"index\":0,\"delta\":{\"tool_calls\":[{\"index\":0,\"function\":{\"arguments\":\"{\\\"loc\"}}]},\"finish_reason\":null}]}\n\n",
            "data: {\"choices\":[{\"index\":0,\"delta\":{\"tool_calls\":[{\"index\":0,\"function\":{\"arguments\":\"ation\\\":\\\"Paris\\\"}\"}}]},\"finish_reason\":null}]}\n\n",
            "data: {\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"tool_calls\"}]}\n\n"
        );
        let _mock = server
            .mock("GET", "/stream")
            .with_status(200)
            .with_header("content-type", "text/event-stream")
            .with_body(stream_body)
            .create_async()
            .await;
        let response = reqwest::get(format!("{}/stream", server.url()))
            .await
            .expect("test operation should succeed");
        let (tx, mut rx) = mpsc::channel(16);

        parse_sse_stream(
            response,
            tx,
            Duration::from_secs(30),
            Duration::from_secs(90),
        )
        .await;

        let mut tool_call = None;
        let mut stop_reason = None;
        while let Some(event) = rx.recv().await {
            match event {
                AgentEvent::ToolCall { call, .. } => tool_call = Some(call),
                AgentEvent::TurnEnd {
                    stop_reason: reason,
                    ..
                } => stop_reason = Some(reason),
                _ => {}
            }
        }

        let call = tool_call.expect("split-chunk tool call should be accumulated and emitted");
        assert_eq!(call.id, "call_abc");
        assert_eq!(call.name, "get_weather");
        assert_eq!(call.input, json!({ "location": "Paris" }));
        assert_eq!(stop_reason, Some(StopReason::ToolUse));
    }

    #[tokio::test]
    async fn parse_sse_stream_empty_final_delta_clean_end_turn() {
        let mut server = mockito::Server::new_async().await;
        let stream_body = concat!(
            "data: {\"choices\":[{\"index\":0,\"delta\":{\"content\":\"hello\"},\"finish_reason\":null}]}\n\n",
            "data: {\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"stop\"}]}\n\n"
        );
        let _mock = server
            .mock("GET", "/stream")
            .with_status(200)
            .with_header("content-type", "text/event-stream")
            .with_body(stream_body)
            .create_async()
            .await;
        let response = reqwest::get(format!("{}/stream", server.url()))
            .await
            .expect("test operation should succeed");
        let (tx, mut rx) = mpsc::channel(16);

        parse_sse_stream(
            response,
            tx,
            Duration::from_secs(30),
            Duration::from_secs(90),
        )
        .await;

        let mut text = String::new();
        let mut stop_reason = None;
        let mut tool_call_started = false;
        while let Some(event) = rx.recv().await {
            match event {
                AgentEvent::TextDelta { delta } => text.push_str(&delta),
                AgentEvent::TurnEnd {
                    stop_reason: reason,
                    ..
                } => stop_reason = Some(reason),
                AgentEvent::ToolCallStarted { .. } => tool_call_started = true,
                _ => {}
            }
        }

        assert_eq!(text, "hello");
        assert_eq!(stop_reason, Some(StopReason::EndTurn));
        assert!(
            !tool_call_started,
            "empty final delta must not produce a dangling ToolCallStarted"
        );
    }

    #[tokio::test]
    async fn parse_sse_stream_done_after_tool_calls_emits_tool_use() {
        let mut server = mockito::Server::new_async().await;
        let stream_body = concat!(
            "data: {\"choices\":[{\"index\":0,\"delta\":{\"tool_calls\":[{\"index\":0,\"id\":\"call_xyz\",\"type\":\"function\",\"function\":{\"name\":\"tree\",\"arguments\":\"{\\\"path\\\":\\\".\\\"}\"}}]},\"finish_reason\":null}]}\n\n",
            "data: [DONE]\n\n"
        );
        let _mock = server
            .mock("GET", "/stream")
            .with_status(200)
            .with_header("content-type", "text/event-stream")
            .with_body(stream_body)
            .create_async()
            .await;
        let response = reqwest::get(format!("{}/stream", server.url()))
            .await
            .expect("test operation should succeed");
        let (tx, mut rx) = mpsc::channel(16);

        parse_sse_stream(
            response,
            tx,
            Duration::from_secs(30),
            Duration::from_secs(90),
        )
        .await;

        let mut events = Vec::new();
        while let Some(event) = rx.recv().await {
            events.push(event);
        }

        let tool_call_started_count = events
            .iter()
            .filter(|e| matches!(e, AgentEvent::ToolCallStarted { .. }))
            .count();
        let tool_call = events
            .iter()
            .find_map(|e| match e {
                AgentEvent::ToolCall { call, .. } => Some(call.clone()),
                _ => None,
            })
            .expect("[DONE] after tool_calls must still emit a complete ToolCall");
        let stop_reason = events.iter().find_map(|e| match e {
            AgentEvent::TurnEnd { stop_reason, .. } => Some(stop_reason.clone()),
            _ => None,
        });

        assert_eq!(tool_call_started_count, 1);
        assert_eq!(tool_call.id, "call_xyz");
        assert_eq!(tool_call.name, "tree");
        assert_eq!(tool_call.input, json!({ "path": "." }));
        assert_eq!(
            stop_reason,
            Some(StopReason::ToolUse),
            "[DONE] after native tool calls must set ToolUse, not EndTurn"
        );
    }

    #[tokio::test]
    async fn parse_sse_stream_malformed_tool_arguments_stops_before_execution() {
        let mut server = mockito::Server::new_async().await;
        let stream_body = concat!(
            "data: {\"choices\":[{\"index\":0,\"delta\":{\"tool_calls\":[{\"index\":0,\"id\":\"call_bad\",\"type\":\"function\",\"function\":{\"name\":\"bash\",\"arguments\":\"not valid json{\"}}]},\"finish_reason\":null}]}\n\n",
            "data: {\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"tool_calls\"}]}\n\n"
        );
        let _mock = server
            .mock("GET", "/stream")
            .with_status(200)
            .with_header("content-type", "text/event-stream")
            .with_body(stream_body)
            .create_async()
            .await;
        let response = reqwest::get(format!("{}/stream", server.url()))
            .await
            .expect("test operation should succeed");
        let (tx, mut rx) = mpsc::channel(16);

        parse_sse_stream(
            response,
            tx,
            Duration::from_secs(30),
            Duration::from_secs(90),
        )
        .await;

        let mut tool_call = None;
        let mut stop_reason = None;
        while let Some(event) = rx.recv().await {
            match event {
                AgentEvent::ToolCall { call, .. } => tool_call = Some(call),
                AgentEvent::TurnEnd {
                    stop_reason: reason,
                    ..
                } => stop_reason = Some(reason),
                _ => {}
            }
        }

        assert!(
            tool_call.is_none(),
            "malformed arguments must never reach execution"
        );
        assert!(
            stop_reason.is_none(),
            "malformed arguments must not emit completion"
        );
    }

    #[tokio::test]
    async fn parse_sse_stream_usage_chunk_interleaved_with_tool_calls() {
        let mut server = mockito::Server::new_async().await;
        let stream_body = concat!(
            "data: {\"choices\":[{\"index\":0,\"delta\":{\"tool_calls\":[{\"index\":0,\"id\":\"call_u\",\"type\":\"function\",\"function\":{\"name\":\"read\",\"arguments\":\"{\\\"path\\\":\\\"a\\\"}\"}}]},\"finish_reason\":null}]}\n\n",
            "data: {\"choices\":[],\"usage\":{\"prompt_tokens\":50,\"completion_tokens\":5,\"completion_tokens_details\":{\"reasoning_tokens\":0},\"total_tokens\":55}}\n\n",
            "data: {\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"tool_calls\"}]}\n\n"
        );
        let _mock = server
            .mock("GET", "/stream")
            .with_status(200)
            .with_header("content-type", "text/event-stream")
            .with_body(stream_body)
            .create_async()
            .await;
        let response = reqwest::get(format!("{}/stream", server.url()))
            .await
            .expect("test operation should succeed");
        let (tx, mut rx) = mpsc::channel(16);

        parse_sse_stream(
            response,
            tx,
            Duration::from_secs(30),
            Duration::from_secs(90),
        )
        .await;

        let mut tool_call = None;
        let mut final_usage = None;
        let mut stop_reason = None;
        while let Some(event) = rx.recv().await {
            match event {
                AgentEvent::ToolCall { call, .. } => tool_call = Some(call),
                AgentEvent::TurnEnd {
                    stop_reason: reason,
                    usage,
                } => {
                    stop_reason = Some(reason);
                    final_usage = Some(usage);
                }
                _ => {}
            }
        }

        let call = tool_call.expect("tool call should be emitted despite interleaved usage chunk");
        assert_eq!(call.id, "call_u");
        assert_eq!(call.name, "read");
        assert_eq!(call.input, json!({ "path": "a" }));
        let usage = final_usage.expect("usage should be retained");
        assert_eq!(usage.input_tokens, 50);
        assert_eq!(usage.output_tokens, 5);
        assert_eq!(stop_reason, Some(StopReason::ToolUse));
    }

    #[tokio::test]
    async fn parse_sse_stream_multi_tool_missing_ids_synthesizes_unique_indices() {
        let mut server = mockito::Server::new_async().await;
        let stream_body = concat!(
            "data: {\"choices\":[{\"index\":0,\"delta\":{\"tool_calls\":[{\"index\":0,\"type\":\"function\",\"function\":{\"name\":\"read\",\"arguments\":\"{\\\"p\\\":1}\"}},{\"index\":1,\"type\":\"function\",\"function\":{\"name\":\"write\",\"arguments\":\"{\\\"p\\\":2}\"}}]},\"finish_reason\":null}]}\n\n",
            "data: {\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"tool_calls\"}]}\n\n"
        );
        let _mock = server
            .mock("GET", "/stream")
            .with_status(200)
            .with_header("content-type", "text/event-stream")
            .with_body(stream_body)
            .create_async()
            .await;
        let response = reqwest::get(format!("{}/stream", server.url()))
            .await
            .expect("test operation should succeed");
        let (tx, mut rx) = mpsc::channel(16);

        parse_sse_stream(
            response,
            tx,
            Duration::from_secs(30),
            Duration::from_secs(90),
        )
        .await;

        let mut tool_calls = Vec::new();
        let mut stop_reason = None;
        while let Some(event) = rx.recv().await {
            match event {
                AgentEvent::ToolCall { call, .. } => tool_calls.push(call),
                AgentEvent::TurnEnd {
                    stop_reason: reason,
                    ..
                } => stop_reason = Some(reason),
                _ => {}
            }
        }

        assert_eq!(
            tool_calls.len(),
            2,
            "both missing-id tool calls should be emitted"
        );
        assert_eq!(tool_calls[0].id, "call_0");
        assert_eq!(tool_calls[0].name, "read");
        assert_eq!(tool_calls[1].id, "call_1");
        assert_eq!(tool_calls[1].name, "write");
        assert_eq!(stop_reason, Some(StopReason::ToolUse));
    }

    #[tokio::test]
    async fn test_openai_reasoning_content_stream() {
        let mut server = mockito::Server::new_async().await;
        let stream_body = concat!(
            "data: {\"choices\":[{\"index\":0,\"delta\":{\"reasoning_content\":\"step 1 \"},\"finish_reason\":null}]}\n\n",
            "data: {\"choices\":[{\"index\":0,\"delta\":{\"reasoning_content\":\"step 2\"},\"finish_reason\":null}]}\n\n",
            "data: {\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"stop\"}]}\n\n"
        );
        let _mock = server
            .mock("GET", "/stream")
            .with_status(200)
            .with_header("content-type", "text/event-stream")
            .with_body(stream_body)
            .create_async()
            .await;
        let response = reqwest::get(format!("{}/stream", server.url()))
            .await
            .expect("test operation should succeed");
        let (tx, mut rx) = mpsc::channel(16);

        parse_sse_stream(
            response,
            tx,
            Duration::from_secs(30),
            Duration::from_secs(90),
        )
        .await;

        let mut thinking_deltas = Vec::new();
        let mut reasoning_blocks = None;

        while let Some(event) = rx.recv().await {
            match event {
                AgentEvent::ThinkingDelta { delta } => thinking_deltas.push(delta),
                AgentEvent::ReasoningComplete { blocks } => reasoning_blocks = Some(blocks),
                _ => {}
            }
        }

        assert_eq!(
            thinking_deltas,
            vec!["step 1 ".to_string(), "step 2".to_string()]
        );
        assert_eq!(
            reasoning_blocks,
            Some(vec![ReasoningBlock::Plain {
                text: "step 1 step 2".to_string(),
            }])
        );
    }

    #[tokio::test]
    async fn test_first_packet_timeout() {
        let url = spawn_chunked_sse_server(vec![], Some(Duration::from_secs(3))).await;
        let response = reqwest::get(url)
            .await
            .expect("test operation should succeed");
        let (tx, mut rx) = mpsc::channel(16);

        parse_sse_stream(response, tx, Duration::from_secs(1), Duration::from_secs(2)).await;

        let mut timeout_error = None;
        while let Some(event) = rx.recv().await {
            if let AgentEvent::Error { message } = event {
                timeout_error = Some(message);
                break;
            }
        }

        assert_eq!(
            timeout_error.as_deref(),
            Some("first-packet timeout: no response from provider within 1s")
        );
    }

    #[tokio::test]
    async fn test_stream_idle_timeout() {
        let url = spawn_chunked_sse_server(
            vec![(
                Duration::from_millis(0),
                "data: {\"choices\":[{\"index\":0,\"delta\":{\"content\":\"hello\"},\"finish_reason\":null}]}\n\n"
                    .to_string(),
            )],
            Some(Duration::from_secs(3)),
        )
        .await;
        let response = reqwest::get(url)
            .await
            .expect("test operation should succeed");
        let (tx, mut rx) = mpsc::channel(16);

        parse_sse_stream(response, tx, Duration::from_secs(1), Duration::from_secs(1)).await;

        let mut timeout_error = None;
        while let Some(event) = rx.recv().await {
            if let AgentEvent::Error { message } = event {
                timeout_error = Some(message);
                break;
            }
        }

        assert_eq!(
            timeout_error.as_deref(),
            Some("stream-idle timeout: provider stopped sending data for 1s")
        );
    }

    #[tokio::test]
    async fn test_normal_stream_not_timed_out() {
        let url = spawn_chunked_sse_server(
            vec![
                (
                    Duration::from_millis(0),
                    "data: {\"choices\":[{\"index\":0,\"delta\":{\"content\":\"hello\"},\"finish_reason\":null}]}\n\n"
                        .to_string(),
                ),
                (
                    Duration::from_millis(150),
                    "data: {\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"stop\"}],\"usage\":{\"prompt_tokens\":2,\"completion_tokens\":1}}\n\n"
                        .to_string(),
                ),
            ],
            None,
        )
        .await;
        let response = reqwest::get(url)
            .await
            .expect("test operation should succeed");
        let (tx, mut rx) = mpsc::channel(16);

        parse_sse_stream(response, tx, Duration::from_secs(1), Duration::from_secs(1)).await;

        let mut saw_turn_end = false;
        let mut saw_timeout_error = false;
        while let Some(event) = rx.recv().await {
            match event {
                AgentEvent::TurnEnd { .. } => saw_turn_end = true,
                AgentEvent::Error { message } if message.contains("timeout") => {
                    saw_timeout_error = true
                }
                _ => {}
            }
        }

        assert!(saw_turn_end);
        assert!(!saw_timeout_error);
    }

    // --- D101 coverage-extension fixtures (I102 / PROVIDER-002 / RUNTIME-002) ---
    // These lock already-implemented parser paths that FP1-FP2 did not have an
    // explicit fixture for. No production-code change should be required to make
    // any of these pass — they are deterministic regression guards.

    #[tokio::test]
    async fn parse_sse_stream_finish_reason_length_emits_max_tokens() {
        // `finish_reason: "length"` must surface as StopReason::MaxTokens so the
        // engine MaxTokens fix (FS04) actually fires when a provider hits the
        // token cap instead of `stop`.
        let mut server = mockito::Server::new_async().await;
        let stream_body = concat!(
            "data: {\"choices\":[{\"index\":0,\"delta\":{\"content\":\"truncated\"},\"finish_reason\":null}]}\n\n",
            "data: {\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"length\"}]}\n\n"
        );
        let _mock = server
            .mock("GET", "/stream")
            .with_status(200)
            .with_header("content-type", "text/event-stream")
            .with_body(stream_body)
            .create_async()
            .await;
        let response = reqwest::get(format!("{}/stream", server.url()))
            .await
            .expect("test operation should succeed");
        let (tx, mut rx) = mpsc::channel(16);

        parse_sse_stream(
            response,
            tx,
            Duration::from_secs(30),
            Duration::from_secs(90),
        )
        .await;

        let mut stop_reason = None;
        let mut text = String::new();
        while let Some(event) = rx.recv().await {
            match event {
                AgentEvent::TextDelta { delta } => text.push_str(&delta),
                AgentEvent::TurnEnd {
                    stop_reason: reason,
                    ..
                } => stop_reason = Some(reason),
                _ => {}
            }
        }

        assert_eq!(text, "truncated");
        assert_eq!(
            stop_reason,
            Some(StopReason::MaxTokens),
            "finish_reason=length must surface as StopReason::MaxTokens"
        );
    }

    #[tokio::test]
    async fn parse_sse_stream_role_only_first_chunk_does_not_emit_or_hang() {
        // Many OpenAI-compatible providers send a leading delta carrying only
        // `role: "assistant"`. The parser must consume it without emitting a
        // spurious event and without blocking the rest of the stream.
        let mut server = mockito::Server::new_async().await;
        let stream_body = concat!(
            "data: {\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\"},\"finish_reason\":null}]}\n\n",
            "data: {\"choices\":[{\"index\":0,\"delta\":{\"content\":\"ok\"},\"finish_reason\":null}]}\n\n",
            "data: {\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"stop\"}]}\n\n"
        );
        let _mock = server
            .mock("GET", "/stream")
            .with_status(200)
            .with_header("content-type", "text/event-stream")
            .with_body(stream_body)
            .create_async()
            .await;
        let response = reqwest::get(format!("{}/stream", server.url()))
            .await
            .expect("test operation should succeed");
        let (tx, mut rx) = mpsc::channel(16);

        parse_sse_stream(
            response,
            tx,
            Duration::from_secs(30),
            Duration::from_secs(90),
        )
        .await;

        let mut events = Vec::new();
        while let Some(event) = rx.recv().await {
            events.push(event);
        }

        let text: String = events
            .iter()
            .filter_map(|e| match e {
                AgentEvent::TextDelta { delta } => Some(delta.clone()),
                _ => None,
            })
            .collect();
        let stop_reason = events.iter().find_map(|e| match e {
            AgentEvent::TurnEnd { stop_reason, .. } => Some(stop_reason.clone()),
            _ => None,
        });

        assert_eq!(text, "ok");
        assert_eq!(stop_reason, Some(StopReason::EndTurn));
    }

    #[tokio::test]
    async fn parse_sse_stream_keepalive_comment_lines_pass_through() {
        // SSE spec allows `: comment` lines and proxies often inject
        // `: keepalive` / `retry: 1500` directives. They must not break parsing
        // or be mistaken for an event payload.
        let mut server = mockito::Server::new_async().await;
        let stream_body = concat!(
            ": keepalive\n\n",
            "retry: 1500\n\n",
            "data: {\"choices\":[{\"index\":0,\"delta\":{\"content\":\"hi\"},\"finish_reason\":null}]}\n\n",
            ": still alive\n\n",
            "data: {\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"stop\"}]}\n\n"
        );
        let _mock = server
            .mock("GET", "/stream")
            .with_status(200)
            .with_header("content-type", "text/event-stream")
            .with_body(stream_body)
            .create_async()
            .await;
        let response = reqwest::get(format!("{}/stream", server.url()))
            .await
            .expect("test operation should succeed");
        let (tx, mut rx) = mpsc::channel(16);

        parse_sse_stream(
            response,
            tx,
            Duration::from_secs(30),
            Duration::from_secs(90),
        )
        .await;

        let mut text = String::new();
        let mut stop_reason = None;
        while let Some(event) = rx.recv().await {
            match event {
                AgentEvent::TextDelta { delta } => text.push_str(&delta),
                AgentEvent::TurnEnd {
                    stop_reason: reason,
                    ..
                } => stop_reason = Some(reason),
                _ => {}
            }
        }

        assert_eq!(text, "hi");
        assert_eq!(stop_reason, Some(StopReason::EndTurn));
    }

    #[tokio::test]
    async fn parse_sse_stream_empty_data_event_is_skipped() {
        // `data: ` (with no payload) or empty event blocks must not crash the
        // parser nor produce a spurious TurnEnd.
        let mut server = mockito::Server::new_async().await;
        let stream_body = concat!(
            "data: \n\n",
            "\n\n",
            "data: {\"choices\":[{\"index\":0,\"delta\":{\"content\":\"ok\"},\"finish_reason\":null}]}\n\n",
            "data: {\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"stop\"}]}\n\n"
        );
        let _mock = server
            .mock("GET", "/stream")
            .with_status(200)
            .with_header("content-type", "text/event-stream")
            .with_body(stream_body)
            .create_async()
            .await;
        let response = reqwest::get(format!("{}/stream", server.url()))
            .await
            .expect("test operation should succeed");
        let (tx, mut rx) = mpsc::channel(16);

        parse_sse_stream(
            response,
            tx,
            Duration::from_secs(30),
            Duration::from_secs(90),
        )
        .await;

        let mut text = String::new();
        let mut stop_reason = None;
        let mut error_events = 0;
        while let Some(event) = rx.recv().await {
            match event {
                AgentEvent::TextDelta { delta } => text.push_str(&delta),
                AgentEvent::TurnEnd {
                    stop_reason: reason,
                    ..
                } => stop_reason = Some(reason),
                AgentEvent::Error { .. } => error_events += 1,
                _ => {}
            }
        }

        assert_eq!(text, "ok");
        assert_eq!(stop_reason, Some(StopReason::EndTurn));
        assert_eq!(error_events, 0, "empty data events must not raise errors");
    }

    #[tokio::test]
    async fn parse_sse_stream_mixed_text_and_tool_call_in_same_delta_emits_both() {
        // Some providers stream content and tool_calls in the same delta chunk.
        // The parser must emit both the text delta and the tool call.
        let mut server = mockito::Server::new_async().await;
        let stream_body = concat!(
            "data: {\"choices\":[{\"index\":0,\"delta\":{\"content\":\"thinking...\",\"tool_calls\":[{\"index\":0,\"id\":\"call_mix\",\"type\":\"function\",\"function\":{\"name\":\"read\",\"arguments\":\"{\\\"p\\\":1}\"}}]},\"finish_reason\":null}]}\n\n",
            "data: {\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"tool_calls\"}]}\n\n"
        );
        let _mock = server
            .mock("GET", "/stream")
            .with_status(200)
            .with_header("content-type", "text/event-stream")
            .with_body(stream_body)
            .create_async()
            .await;
        let response = reqwest::get(format!("{}/stream", server.url()))
            .await
            .expect("test operation should succeed");
        let (tx, mut rx) = mpsc::channel(16);

        parse_sse_stream(
            response,
            tx,
            Duration::from_secs(30),
            Duration::from_secs(90),
        )
        .await;

        let mut text = String::new();
        let mut tool_call = None;
        let mut stop_reason = None;
        while let Some(event) = rx.recv().await {
            match event {
                AgentEvent::TextDelta { delta } => text.push_str(&delta),
                AgentEvent::ToolCall { call, .. } => tool_call = Some(call),
                AgentEvent::TurnEnd {
                    stop_reason: reason,
                    ..
                } => stop_reason = Some(reason),
                _ => {}
            }
        }

        assert_eq!(text, "thinking...");
        let call = tool_call.expect("mixed-delta tool call must be emitted");
        assert_eq!(call.id, "call_mix");
        assert_eq!(call.name, "read");
        assert_eq!(call.input, json!({ "p": 1 }));
        assert_eq!(stop_reason, Some(StopReason::ToolUse));
    }

    #[tokio::test]
    async fn parse_sse_stream_utf8_multibyte_content_round_trips() {
        // The shared incremental decoder separately covers transport boundaries
        // inside a code point; this fixture guards the complete SSE path.
        let mut server = mockito::Server::new_async().await;
        let stream_body = concat!(
            "data: {\"choices\":[{\"index\":0,\"delta\":{\"content\":\"你好\"},\"finish_reason\":null}]}\n\n",
            "data: {\"choices\":[{\"index\":0,\"delta\":{\"content\":\"世界\"},\"finish_reason\":null}]}\n\n",
            "data: {\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"stop\"}]}\n\n"
        );
        let _mock = server
            .mock("GET", "/stream")
            .with_status(200)
            .with_header("content-type", "text/event-stream")
            .with_body(stream_body)
            .create_async()
            .await;
        let response = reqwest::get(format!("{}/stream", server.url()))
            .await
            .expect("test operation should succeed");
        let (tx, mut rx) = mpsc::channel(16);

        parse_sse_stream(
            response,
            tx,
            Duration::from_secs(30),
            Duration::from_secs(90),
        )
        .await;

        let mut text = String::new();
        let mut stop_reason = None;
        while let Some(event) = rx.recv().await {
            match event {
                AgentEvent::TextDelta { delta } => text.push_str(&delta),
                AgentEvent::TurnEnd {
                    stop_reason: reason,
                    ..
                } => stop_reason = Some(reason),
                _ => {}
            }
        }

        assert_eq!(text, "你好世界");
        assert_eq!(stop_reason, Some(StopReason::EndTurn));
    }

    #[test]
    fn openai_message_struct_serialization() {
        let msg = OpenAIMessage {
            role: "user".into(),
            content: Some("Hello".into()),
            tool_calls: None,
            tool_call_id: None,
            reasoning_content: None,
        };
        let json = serde_json::to_value(&msg).expect("test operation should succeed");
        assert_eq!(json["role"], "user");
        assert_eq!(json["content"], "Hello");
        assert!(json["tool_calls"].is_null());
        assert!(json["tool_call_id"].is_null());
        assert!(json["reasoning_content"].is_null());
    }

    #[test]
    fn openai_tool_call_struct_serialization() {
        let tc = OpenAIToolCall {
            id: "call_1".into(),
            call_type: "function".into(),
            function: OpenAIFunction {
                name: "bash".into(),
                arguments: "{\"command\": \"ls\"}".into(),
            },
        };
        let json = serde_json::to_value(&tc).expect("test operation should succeed");
        assert_eq!(json["id"], "call_1");
        assert_eq!(json["type"], "function");
        assert_eq!(json["function"]["name"], "bash");
        assert_eq!(json["function"]["arguments"], "{\"command\": \"ls\"}");
    }

    async fn spawn_never_responding_server() -> String {
        use tokio::io::AsyncReadExt;
        use tokio::net::TcpListener;

        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("test operation should succeed");
        let addr = listener
            .local_addr()
            .expect("test operation should succeed");

        tokio::spawn(async move {
            loop {
                if let Ok((mut socket, _)) = listener.accept().await {
                    let mut buf = [0u8; 1024];
                    let _ = socket.read(&mut buf).await;
                    tokio::time::sleep(Duration::from_secs(300)).await;
                }
            }
        });

        format!("http://{addr}")
    }

    #[tokio::test]
    async fn test_dispatch_timeout_openai() {
        let url = spawn_never_responding_server().await;
        let timeout_config = ProviderTimeoutConfig {
            dispatch_timeout_secs: 1,
            first_packet_timeout_secs: 30,
            stream_idle_timeout_secs: 90,
            max_attempts: 1,
            backoff_base_ms: 500,
            backoff_max_ms: 8_000,
        };
        let provider = OpenAIProvider::new("sk-test", "gpt-4o")
            .with_base_url(&url)
            .with_timeout_config(timeout_config);

        let messages = vec![Message::User {
            content: "hello".into(),
        }];
        let result = provider.stream(&messages).await;

        assert!(result.is_err(), "dispatch timeout must produce an error");
        let err = result.expect_err("expected test operation to fail");
        match err {
            ProviderError::NetworkError(msg) => {
                assert!(
                    msg.contains("dispatch timeout"),
                    "error must mention dispatch timeout, got: {msg}"
                );
                assert!(
                    msg.contains("1s"),
                    "error must mention the configured timeout duration, got: {msg}"
                );
            }
            other => panic!("expected NetworkError for dispatch timeout, got: {other:?}"),
        }
    }

    #[tokio::test]
    async fn test_normal_request_not_dispatch_timed_out_openai() {
        let mut server = mockito::Server::new_async().await;
        let stream_body = concat!(
            "data: {\"choices\":[{\"index\":0,\"delta\":{\"content\":\"ok\"},\"finish_reason\":null}]}\n\n",
            "data: {\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"stop\"}]}\n\n",
            "data: [DONE]\n\n"
        );
        let _mock = server
            .mock("POST", "/chat/completions")
            .with_status(200)
            .with_header("content-type", "text/event-stream")
            .with_body(stream_body)
            .create_async()
            .await;

        let timeout_config = ProviderTimeoutConfig {
            dispatch_timeout_secs: 5,
            first_packet_timeout_secs: 30,
            stream_idle_timeout_secs: 90,
            max_attempts: 1,
            backoff_base_ms: 500,
            backoff_max_ms: 8_000,
        };
        let provider = OpenAIProvider::new("sk-test", "gpt-4o")
            .with_base_url(server.url())
            .with_timeout_config(timeout_config);

        let messages = vec![Message::User {
            content: "hello".into(),
        }];
        let result = provider.stream(&messages).await;
        assert!(
            result.is_ok(),
            "normal request must not be dispatch-timed-out"
        );
    }

    // ── TOOL-021 error propagation fixtures ──────────────────────────────

    #[test]
    fn fixture_openai_error_result_gets_error_prefix() {
        let messages = vec![
            Message::Assistant {
                content: String::new(),
                tool_calls: vec![ToolCall {
                    id: "call_1".into(),
                    name: "bash".into(),
                    input: serde_json::json!({"command": "false"}),
                }],
                reasoning: None,
            },
            Message::Tool {
                result: talos_core::message::MessageToolResult {
                    tool_use_id: "call_1".into(),
                    content: "command failed".into(),
                    is_error: true,
                },
            },
        ];
        let body = build_request_body("gpt-4o", &messages, &[], None, None);

        // F2: error result must be prefixed with "Error: "
        assert_eq!(
            body["messages"][1]["role"], "tool",
            "error tool result must be serialized as tool role"
        );
        let content = body["messages"][1]["content"]
            .as_str()
            .expect("test operation should succeed");
        assert!(
            content.starts_with("Error: "),
            "error result must have 'Error: ' prefix, got: {content}"
        );
        assert!(
            content.contains("command failed"),
            "error content must be preserved"
        );
    }

    #[test]
    fn fixture_openai_success_result_no_error_prefix() {
        let messages = vec![
            Message::Assistant {
                content: String::new(),
                tool_calls: vec![ToolCall {
                    id: "call_1".into(),
                    name: "read_file".into(),
                    input: serde_json::json!({"path": "test.rs"}),
                }],
                reasoning: None,
            },
            Message::Tool {
                result: talos_core::message::MessageToolResult {
                    tool_use_id: "call_1".into(),
                    content: "fn main() {}".into(),
                    is_error: false,
                },
            },
        ];
        let body = build_request_body("gpt-4o", &messages, &[], None, None);

        // F1/F3: success result must NOT have "Error: " prefix
        let content = body["messages"][1]["content"]
            .as_str()
            .expect("test operation should succeed");
        assert!(
            !content.starts_with("Error: "),
            "success result must not have Error prefix"
        );
    }

    #[test]
    fn fixture_openai_orphan_error_result_dropped() {
        // F4: orphan tool result (no preceding assistant tool_call) must be dropped
        let messages = vec![Message::Tool {
            result: talos_core::message::MessageToolResult {
                tool_use_id: "orphan_1".into(),
                content: "orphan error".into(),
                is_error: true,
            },
        }];
        let body = build_request_body("gpt-4o", &messages, &[], None, None);

        // Orphan must not appear in serialized messages
        let tool_msgs: Vec<_> = body["messages"]
            .as_array()
            .expect("test operation should succeed")
            .iter()
            .filter(|m| m["role"] == "tool")
            .collect();
        assert!(
            tool_msgs.is_empty(),
            "orphan tool result must be dropped by OpenAI serializer"
        );
    }
}

#[cfg(test)]
mod i168_terminal_outcome_tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    #[tokio::test]
    async fn browser_original_sse_covers_finish_and_done_with_fragmented_arguments() {
        use talos_core::provider::ProviderInvocationEvent;
        for finish in [true, false] {
            for duplicate in [true, false] {
                let mut server = mockito::Server::new_async().await;
                let fragments = if duplicate {
                    [r#"{"text":"first","te\u00"#, r#"78t":"second"}"#]
                } else {
                    [r#"{"text":"ori"#, r#"ginal"}"#]
                };
                let mut body = String::new();
                for (index, fragment) in fragments.iter().enumerate() {
                    let function = if index == 0 {
                        serde_json::json!({"name":"browser","arguments":fragment})
                    } else {
                        serde_json::json!({"arguments":fragment})
                    };
                    let chunk = serde_json::json!({"choices":[{"index":0,"delta":{"tool_calls":[{
                        "index":0,"function":function
                    }]},"finish_reason":null}]});
                    body.push_str(&format!("data: {chunk}\n\n"));
                }
                if finish {
                    body.push_str("data: {\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"tool_calls\"}]}\n\n");
                }
                body.push_str("data: [DONE]\n\n");
                let mock = server
                    .mock("GET", "/stream")
                    .with_status(200)
                    .with_header("content-type", "text/event-stream")
                    .with_body(body)
                    .create_async()
                    .await;
                let response = reqwest::get(format!("{}/stream", server.url()))
                    .await
                    .expect("fixture");
                let (tx, mut rx) = mpsc::channel(16);
                parse_sse_stream_with_integrity(
                    response,
                    InvocationSender::Original {
                        tx,
                        browser_tools: vec!["browser".into()],
                    },
                    Duration::from_secs(5),
                    Duration::from_secs(5),
                    talos_core::tool::ToolProtocol::Native,
                )
                .await;
                let (mut calls, mut errors, mut endings) = (0, 0, 0);
                while let Some(event) = rx.recv().await {
                    match event {
                        ProviderInvocationEvent::BrowserToolCall {
                            arguments,
                            id,
                            name,
                        } => {
                            calls += 1;
                            assert!(!id.is_empty());
                            assert_eq!(name, "browser");
                            assert_eq!(arguments.fields()["text"], "original");
                        }
                        ProviderInvocationEvent::Legacy(AgentEvent::ToolCall { .. }) => {
                            panic!("browser call must retain original evidence");
                        }
                        ProviderInvocationEvent::Legacy(AgentEvent::Error { message }) => {
                            errors += 1;
                            assert_eq!(message, "invalid original browser arguments");
                        }
                        ProviderInvocationEvent::Legacy(AgentEvent::TurnEnd { .. }) => endings += 1,
                        _ => {}
                    }
                }
                assert_eq!(calls, usize::from(!duplicate));
                assert_eq!(errors, usize::from(duplicate));
                assert_eq!(endings, usize::from(!duplicate));
                mock.assert_async().await;
            }
        }
    }

    #[tokio::test]
    async fn browser_original_ingress_rejects_duplicate_keys_before_value_conversion() {
        use talos_core::provider::ProviderInvocationEvent;
        for raw in [
            r#"{"text":"first","text":"second"}"#,
            r#"{"text":"first","te\u0078t":"second"}"#,
        ] {
            let (tx, mut rx) = mpsc::channel(4);
            let sender = InvocationSender::Original {
                tx,
                browser_tools: vec!["browser".into()],
            };
            assert!(
                sender
                    .native_call("id".into(), "browser".into(), raw)
                    .await
                    .is_err()
            );
            assert!(matches!(
                rx.recv().await,
                Some(ProviderInvocationEvent::Legacy(AgentEvent::Error { .. }))
            ));
            assert!(rx.try_recv().is_err());
        }
        let (tx, mut rx) = mpsc::channel(4);
        let sender = InvocationSender::Original {
            tx,
            browser_tools: vec!["browser".into()],
        };
        sender
            .native_call("id".into(), "browser".into(), r#"{"text":"original"}"#)
            .await
            .expect("original accepted");
        assert!(
            matches!(rx.recv().await, Some(ProviderInvocationEvent::BrowserToolCall { arguments, .. })
            if arguments.fields()["text"] == "original")
        );
        sender
            .native_call("legacy".into(), "other".into(), r#"{"nested":{"x":1}}"#)
            .await
            .expect("legacy parsing unchanged");
        assert!(matches!(
            rx.recv().await,
            Some(ProviderInvocationEvent::Legacy(AgentEvent::ToolCall { .. }))
        ));
    }

    async fn parse_raw_body(body: Vec<u8>) -> Vec<AgentEvent> {
        parse_body_with_missing_bytes(body, 0).await
    }

    async fn parse_body_with_missing_bytes(body: Vec<u8>, missing: usize) -> Vec<AgentEvent> {
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("test operation should succeed");
        let addr = listener
            .local_addr()
            .expect("test operation should succeed");
        tokio::spawn(async move {
            let (mut socket, _) = listener
                .accept()
                .await
                .expect("test operation should succeed");
            let mut request = [0_u8; 2048];
            let _ = socket.read(&mut request).await;
            let headers = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len() + missing
            );
            socket
                .write_all(headers.as_bytes())
                .await
                .expect("test operation should succeed");
            socket
                .write_all(&body)
                .await
                .expect("test operation should succeed");
            socket.flush().await.expect("test operation should succeed");
        });

        let response = reqwest::get(format!("http://{addr}/stream"))
            .await
            .expect("test operation should succeed");
        let (tx, mut rx) = mpsc::channel(32);
        parse_sse_stream(response, tx, Duration::from_secs(5), Duration::from_secs(5)).await;
        let mut events = Vec::new();
        while let Some(event) = rx.recv().await {
            events.push(event);
        }
        events
    }

    #[tokio::test]
    async fn lost_transport_after_an_argument_is_not_a_parse_failure() {
        let frame = serde_json::json!({"choices":[{"delta":{"tool_calls":[{
            "index": 3, "id": "sentinel", "function":{"name":"test","arguments":"{sentinel"}
        }]}}]});
        let events =
            parse_body_with_missing_bytes(format!("data: {frame}\n\n").into_bytes(), 100).await;
        assert!(terminal_error(&events).contains("transport"));
        assert!(!format!("{events:?}").contains("sentinel"));
        let Some(AgentEvent::ToolCallDiagnostic { diagnostic }) = events
            .iter()
            .find(|e| matches!(e, AgentEvent::ToolCallDiagnostic { .. }))
        else {
            panic!("missing transport diagnostic")
        };
        assert_eq!(diagnostic.failure, ToolStreamFailure::Transport);
        assert_eq!(diagnostic.index, Some(3));
        assert_eq!(diagnostic.argument_bytes, 9);
        assert_eq!(diagnostic.argument_fragments, 1);
        assert_eq!(diagnostic.parse_error, None);
        assert_eq!(diagnostic.finish_reason, None);
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, AgentEvent::ToolCall { .. } | AgentEvent::TurnEnd { .. }))
        );
    }

    #[tokio::test]
    async fn protected_inputs_require_original_validation_even_during_correction() {
        use talos_core::provider::ProviderInvocationEvent;
        for name in ["browser", "computer"] {
            for raw in [
                r#"{"application":"App","intent":"act","intent":"act"}"#.to_string(),
                " ".repeat(16385),
                "{".to_string(),
            ] {
                let mut pending = PendingToolCalls::default();
                pending.calls.insert(
                    0,
                    PendingToolCall {
                        name: name.into(),
                        arguments: raw.clone(),
                        fragments: 1,
                        ..Default::default()
                    },
                );
                let (tx, mut rx) = mpsc::channel(4);
                let sender = InvocationSender::Original {
                    tx,
                    browser_tools: vec![name.to_string()],
                };
                let result = pending
                    .emit(
                        &sender,
                        talos_core::tool::ToolProtocol::Native,
                        Some(ToolStreamFinish::ToolCalls),
                    )
                    .await;
                if raw == "{" {
                    assert!(matches!(result, Ok(true)));
                    assert!(matches!(
                        rx.try_recv(),
                        Ok(ProviderInvocationEvent::InvalidToolArguments { .. })
                    ));
                } else {
                    assert!(result.is_err());
                    assert!(matches!(
                        rx.try_recv(),
                        Ok(ProviderInvocationEvent::Legacy(AgentEvent::Error { .. }))
                    ));
                }
                assert!(rx.try_recv().is_err());
            }
        }
    }

    fn terminal_error(events: &[AgentEvent]) -> &str {
        events
            .iter()
            .find_map(|event| match event {
                AgentEvent::Error { message } => Some(message.as_str()),
                _ => None,
            })
            .expect("terminal error")
    }

    #[tokio::test]
    async fn openai_eof_after_partial_text_is_terminal_error() {
        let events = parse_raw_body(
            b"data: {\"choices\":[{\"index\":0,\"delta\":{\"content\":\"partial\"},\"finish_reason\":null}]}\n\n".to_vec(),
        )
        .await;
        assert!(
            events.iter().any(
                |event| matches!(event, AgentEvent::TextDelta { delta } if delta == "partial")
            )
        );
        assert!(events.iter().any(|event| matches!(event, AgentEvent::Error { message } if message.contains("explicit terminal"))));
        assert!(
            !events
                .iter()
                .any(|event| matches!(event, AgentEvent::TurnEnd { .. }))
        );
    }

    #[tokio::test]
    async fn openai_content_filter_uses_known_filtered_policy() {
        let events = parse_raw_body(
            b"data: {\"choices\":[{\"index\":0,\"delta\":{\"content\":\"partial\"},\"finish_reason\":\"content_filter\"}]}\n\n".to_vec(),
        )
        .await;
        let message = terminal_error(&events);
        assert!(message.contains("filtered"));
        assert!(message.contains("content_filter"));
        assert!(!message.contains("unsupported provider finish_reason"));
        assert!(
            !events
                .iter()
                .any(|event| matches!(event, AgentEvent::TurnEnd { .. }))
        );
    }

    #[tokio::test]
    async fn openai_legacy_function_call_uses_known_policy() {
        let events = parse_raw_body(
            b"data: {\"choices\":[{\"index\":0,\"delta\":{\"content\":\"partial\"},\"finish_reason\":\"function_call\"}]}\n\n".to_vec(),
        )
        .await;
        let message = terminal_error(&events);
        assert!(message.contains("legacy function_call"));
        assert!(message.contains("tool_calls"));
        assert!(!message.contains("unsupported provider finish_reason"));
        assert!(
            !events
                .iter()
                .any(|event| matches!(event, AgentEvent::TurnEnd { .. }))
        );
    }

    #[tokio::test]
    async fn openai_unknown_finish_reason_is_not_end_turn() {
        let events = parse_raw_body(
            b"data: {\"choices\":[{\"index\":0,\"delta\":{\"content\":\"partial\"},\"finish_reason\":\"fixture_unknown_reason\"}]}\n\n".to_vec(),
        )
        .await;
        let message = terminal_error(&events);
        assert!(message.contains("unsupported provider finish_reason"));
        assert_eq!(message, "unsupported provider finish_reason: unknown");
        assert!(!message.contains("content_filter"));
        assert!(
            !events
                .iter()
                .any(|event| matches!(event, AgentEvent::TurnEnd { .. }))
        );
    }

    #[tokio::test]
    async fn provider_byte_stream_error_is_terminal_error() {
        let mut body = b"data: {\"choices\":[{\"index\":0,\"delta\":{\"content\":\"partial\"},\"finish_reason\":null}]}\n\n".to_vec();
        body.push(0xff);
        let events = parse_raw_body(body).await;
        assert!(events.iter().any(
            |event| matches!(event, AgentEvent::Error { message } if message.contains("decode"))
        ));
        assert!(
            !events
                .iter()
                .any(|event| matches!(event, AgentEvent::TurnEnd { .. }))
        );
    }

    #[tokio::test]
    async fn explicit_provider_completion_regression_is_unchanged() {
        let events = parse_raw_body(
            b"data: {\"choices\":[{\"index\":0,\"delta\":{\"content\":\"complete\"},\"finish_reason\":\"stop\"}]}\n\n".to_vec(),
        )
        .await;
        assert!(events.iter().any(|event| matches!(
            event,
            AgentEvent::TurnEnd {
                stop_reason: StopReason::EndTurn,
                ..
            }
        )));
        assert!(
            !events
                .iter()
                .any(|event| matches!(event, AgentEvent::Error { .. }))
        );
    }
}

#[cfg(test)]
mod tool_delta_properties {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn indexed_fragments_keep_independent_identities(
            fragments in prop::collection::vec((0usize..3, any::<bool>(), any::<bool>(), "[a-z]{0,6}"), 1..40)
        ) {
            let mut pending = PendingToolCalls::default();
            let mut expected = [None::<String>, None, None];
            let mut counts = [0; 3];
            let indices = [0, 7, usize::MAX];
            for (slot, repeat_id, repeat_name, fragment) in fragments {
                let index = indices[slot];
                let first = expected[slot].is_none();
                let id = format!("id_{slot}");
                let name = format!("tool_{slot}");
                let delta = serde_json::from_value(serde_json::json!({
                    "index": index,
                    "id": if first || repeat_id { &id } else { "" },
                    "function": {
                        "name": if first || repeat_name { &name } else { "" },
                        "arguments": fragment,
                    },
                })).expect("valid delta");
                let starts = pending.push_frame(vec![delta]).expect("compatible identity");
                let expected_start = first.then_some(name.clone());
                prop_assert_eq!(starts.as_slice(), expected_start.as_slice());
                let arguments = expected[slot].get_or_insert_default();
                arguments.push_str(&fragment);
                let call = &pending.calls[&index];
                prop_assert_eq!(&call.id, &id);
                prop_assert_eq!(&call.name, &name);
                counts[slot] += 1;
                prop_assert_eq!(call.fragments, counts[slot]);
                prop_assert_eq!(&call.arguments, &*arguments);
                prop_assert!(pending.calls.len() <= indices.len());
            }
        }
    }
}

#[cfg(test)]
mod azure_chunk_boundary_properties {
    use super::*;
    use proptest::prelude::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(32))]
        #[test]
        fn chat_sse_random_byte_chunks_preserve_utf8_terminal_and_usage(
            widths in prop::collection::vec(1usize..31, 1..40),
            crlf in any::<bool>(),
        ) {
            let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().expect("runtime");
            runtime.block_on(async {
                let body = concat!(
                    "data: {\"choices\":[{\"index\":0,\"delta\":{\"content\":\"你好🌍é\"},\"finish_reason\":null}]}\n\n",
                    "data: {\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"stop\"}],\"usage\":{\"prompt_tokens\":7,\"completion_tokens\":3}}\n\n",
                    "data: [DONE]\n\n"
                );
                let bytes = if crlf { body.replace('\n', "\r\n") } else { body.to_owned() }.into_bytes();
                let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("bind");
                let address = listener.local_addr().expect("address");
                let server = tokio::spawn(async move {
                    let (mut socket, _) = listener.accept().await.expect("accept");
                    let mut request = Vec::new();
                    while !request.ends_with(b"\r\n\r\n") {
                        request.push(socket.read_u8().await.expect("request"));
                        assert!(request.len() < 8192);
                    }
                    socket.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n").await.expect("headers");
                    let mut offset = 0;
                    for width in widths.iter().cycle() {
                        if offset == bytes.len() { break; }
                        let end = (offset + width).min(bytes.len());
                        socket.write_all(format!("{:x}\r\n", end - offset).as_bytes()).await.expect("chunk size");
                        socket.write_all(&bytes[offset..end]).await.expect("chunk payload");
                        socket.write_all(b"\r\n").await.expect("chunk end");
                        offset = end;
                    }
                    socket.write_all(b"0\r\n\r\n").await.expect("HTTP EOF");
                });
                tokio::time::timeout(Duration::from_secs(5), async {
                    let response = reqwest::get(format!("http://{address}/stream")).await.expect("response");
                    let (tx, mut rx) = mpsc::channel(16);
                    parse_sse_stream(response, tx, Duration::from_secs(2), Duration::from_secs(2)).await;
                    let (mut text, mut endings) = (String::new(), 0);
                    while let Some(event) = rx.recv().await {
                        match event {
                            AgentEvent::TextDelta { delta } => text.push_str(&delta),
                            AgentEvent::TurnEnd { stop_reason, usage, .. } => {
                                assert_eq!(stop_reason, StopReason::EndTurn);
                                assert_eq!(usage.input_tokens, 7);
                                assert_eq!(usage.output_tokens, 3);
                                endings += 1;
                            }
                            AgentEvent::Error { .. } => panic!("unexpected error: {event:?}"),
                            _ => {}
                        }
                    }
                    assert_eq!(text, "你好🌍é");
                    assert_eq!(endings, 1);
                    server.await.expect("server task");
                }).await.expect("bounded stream property");
            });
        }
    }
}

#[cfg(test)]
mod computer_task_tests {
    use super::protected_call;
    use talos_core::provider::ProviderInvocationEvent;

    #[test]
    fn computer_access_is_host_only_and_preserves_original_bytes() {
        let raw = r#"{ "application":"记事本", "intent":"replace" }"#;
        let event = protected_call("a".into(), "computer".into(), raw)
            .expect("a model can request access before a process is selected");
        assert!(
            matches!(event, ProviderInvocationEvent::ComputerToolCall { arguments, .. }
            if arguments.as_ref() == raw.as_bytes())
        );
        assert!(talos_core::computer::ComputerRequest::parse(raw.as_bytes()).is_err());
        for invalid in [
            r#"{"application":"Editor","intent":"inspect","pid":3}"#,
            r#"{"application":"Editor","applic\u0061tion":"Other","intent":"replace"}"#,
            r#"{"application":"Editor","intent":"inspect","intent":"replace"}"#,
            r#"{"application":"Editor","intent":{"inspect":null}}"#,
            r#"["Editor","inspect"]"#,
            r#"{"application":"Editor","intent":"send"}"#,
            r#"{"application":"/opt/Editor","intent":"inspect"}"#,
            r#"{"application":"C:\\Editor","intent":"inspect"}"#,
            r#"{"application":"345","intent":"inspect"}"#,
            r#"{"application":"Editor\u202e","intent":"inspect"}"#,
        ] {
            assert!(
                protected_call("a".into(), "computer".into(), invalid).is_err(),
                "{invalid}"
            );
        }
    }

    proptest::proptest! {
        #[test]
        fn computer_access_never_coerces_a_second_name(name in "[A-Za-z]{1,52}") {
            let raw = format!(r#"{{"application":"{name}","intent":"inspect"}}"#);
            proptest::prop_assert!(protected_call("a".into(),"computer".into(),&raw).is_ok());
            let extra = format!(r#"{{"application":"Editor",{}"#,&raw[1..]);
            proptest::prop_assert!(protected_call("a".into(),"computer".into(),&extra).is_err());
        }
    }
}
