//! Talos provider — LLM client abstractions and provider-specific implementations.
//!
//! This crate contains provider adapters and request-shaping helpers used by Talos.
//! The public boundary is intentionally narrow in the pre-1.0 line:
//!
//! - provider types implement the [`talos_core::provider::LanguageModel`] trait;
//! - request previews are diagnostic snapshots and must redact credentials;
//! - network calls return typed provider errors instead of panicking;
//! - retry behavior is bounded and provider-specific;
//! - model catalogs, credential storage, and runtime selection live outside this crate.
//!
//! Publishing this crate does not make Talos provider configuration stable. Consumers should treat
//! concrete provider structs as pre-1.0 adapters and prefer the `talos-core` provider traits for
//! long-lived integration code.

mod azure_transport;
#[cfg(test)]
mod bedrock_agent_tests;
mod bedrock_endpoint;
mod bedrock_frames;
mod bedrock_provider;
mod bedrock_request;
mod bedrock_response;
mod bedrock_stream;
mod bedrock_transport;
mod copilot;
/// Shared provider-neutral credential lifecycle for explicit host contexts.
pub mod credential_lifecycle;
mod gemini_auth;
mod gemini_compat;
mod gemini_endpoint;
mod gemini_private_replay;
mod gemini_provider;
mod gemini_reasoning;
mod gemini_replay;
mod gemini_request;
mod gemini_sse;
mod gemini_stream;
mod gemini_transport;
mod image_io;
mod inference_http;
pub mod mock;
pub mod openai;
mod openai_request;
pub mod openai_responses;
mod openai_responses_bridge;
mod openai_responses_client;
mod openai_responses_reasoning;
mod openai_responses_request;
mod openai_responses_sse;
mod openai_responses_transport;
mod openai_sse;
pub mod retry;
mod stream_utf8;

mod anthropic_request;
mod anthropic_stream;
mod browser_text_arguments;

pub use openai_responses::OpenAIResponsesProvider;

use std::time::Duration;

use reqwest::Client;
use serde_json::{Value, json};
use talos_config::{ProviderTimeoutConfig, ReasoningOptions};
use talos_core::message::{AgentEvent, Message};
use talos_core::provider::{
    LanguageModel, ProviderError, ProviderProgress, ProviderResult, ToolDefinition,
};

fn validate_decision_messages(
    messages: &[Message],
    limits: talos_core::provider::DecisionRequestLimits,
) -> ProviderResult<()> {
    if limits.max_output_tokens == 0
        || messages
            .iter()
            .any(|message| !matches!(message, Message::System { .. } | Message::User { .. }))
    {
        return Err(ProviderError::InvalidResponse(
            "invalid isolated decision request".into(),
        ));
    }
    Ok(())
}

/// Opaque cache identity; URLs carrying credentials or query data disable caching.
fn protocol_scope(
    adapter: &str,
    endpoint: &str,
    model: &str,
    reasoning: Option<&ReasoningOptions>,
    output_limit: Option<u32>,
) -> Option<String> {
    use base64::Engine;
    use sha2::{Digest, Sha256};
    let url = reqwest::Url::parse(endpoint).ok()?;
    if !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return None;
    }
    // JSON tuple encoding preserves field boundaries, including embedded delimiters.
    let encoded = serde_json::to_vec(&(adapter, endpoint, model, reasoning, output_limit)).ok()?;
    let digest = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(Sha256::digest(encoded));
    Some(format!("protocol-v1:{digest}"))
}

// Request-only projection; authoritative history and tool pairing are untouched.
fn reasoning_request_messages(
    messages: &[Message],
    disabled: bool,
) -> std::borrow::Cow<'_, [Message]> {
    if !disabled {
        return std::borrow::Cow::Borrowed(messages);
    }
    let mut projected = messages.to_vec();
    for message in &mut projected {
        if let Message::Assistant { reasoning, .. } = message {
            *reasoning = None;
        }
    }
    std::borrow::Cow::Owned(projected)
}

/// Projects durable native tool blocks into bounded compatibility text while preserving IDs.
/// This is used only for non-native protocol requests; native requests retain structured blocks.
pub(crate) fn compatibility_messages(messages: &[Message]) -> Vec<Message> {
    messages
        .iter()
        .map(|message| match message {
            Message::Assistant {
                content,
                tool_calls,
                reasoning,
            } if !tool_calls.is_empty() => {
                let calls = tool_calls
                    .iter()
                    .map(|call| format!("{} {}", call.name, call.input))
                    .collect::<Vec<_>>()
                    .join("\n");
                Message::Assistant {
                    content: format!("{content}\n<tool_calls>\n{calls}\n</tool_calls>"),
                    tool_calls: Vec::new(),
                    reasoning: reasoning.clone(),
                }
            }
            Message::Tool { result } => Message::User {
                content: format!(
                    "<tool_result id={} error={}>\n{}\n</tool_result>",
                    result.tool_use_id, result.is_error, result.content
                ),
            },
            other => other.clone(),
        })
        .collect()
}
use tokio::sync::mpsc;

use crate::retry::{RetryDecision, classify_retry_with_backoff};

const ANTHROPIC_API_URL: &str = "https://api.anthropic.com/v1/messages";
const ANTHROPIC_VERSION: &str = "2023-06-01";

/// Anthropic Claude provider implementing [`LanguageModel`].
///
/// Streams text deltas via SSE from the Anthropic Messages API,
/// handles errors gracefully, and supports exponential backoff retry.
#[derive(Clone)]
pub struct AnthropicProvider {
    api_key: String,
    model: String,
    base_url: String,
    client: Option<Client>,
    copilot_headers: serde_json::Map<String, Value>,
    copilot_auth: bool,
    reasoning: Option<ReasoningOptions>,
    reasoning_disabled: bool,
    output_limit: Option<u32>,
    timeout_config: ProviderTimeoutConfig,
}

impl AnthropicProvider {
    /// Create a new Anthropic provider.
    ///
    /// # Arguments
    ///
    /// * `api_key` — Anthropic API key (must not be empty).
    /// * `model` — Model identifier (e.g., `"claude-sonnet-4-20250514"`).
    pub fn new(api_key: impl Into<String>, model: impl Into<String>) -> Self {
        Self {
            api_key: api_key.into(),
            model: model.into(),
            base_url: ANTHROPIC_API_URL.into(),
            client: crate::inference_http::client_builder().build().ok(),
            copilot_headers: serde_json::Map::new(),
            copilot_auth: false,
            reasoning: None,
            reasoning_disabled: false,
            output_limit: None,
            timeout_config: ProviderTimeoutConfig::default(),
        }
    }

    /// Set a custom base URL (useful for testing or enterprise proxies).
    pub fn with_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = base_url.into();
        self
    }

    pub(crate) fn with_copilot_client(
        mut self,
        client: Client,
        headers: serde_json::Map<String, Value>,
    ) -> Self {
        self.client = Some(client);
        self.copilot_headers = headers;
        self.copilot_auth = true;
        self
    }

    pub(crate) fn with_reasoning_disabled(mut self, disabled: bool) -> Self {
        self.reasoning_disabled = disabled;
        self
    }

    fn request_body(
        &self,
        model: &str,
        messages: &[Message],
        tools: &[ToolDefinition],
        reasoning: Option<&ReasoningOptions>,
        output_limit: Option<u32>,
    ) -> serde_json::Value {
        let messages = crate::reasoning_request_messages(messages, self.reasoning_disabled);
        anthropic_request::build_request_body(model, &messages, tools, reasoning, output_limit)
    }

    /// Set per-model reasoning and output token configuration.
    pub fn with_reasoning(
        mut self,
        reasoning: Option<ReasoningOptions>,
        output_limit: Option<u32>,
    ) -> Self {
        self.reasoning = reasoning;
        self.output_limit = output_limit;
        self
    }

    /// Set provider stream timeout configuration.
    pub fn with_timeout_config(mut self, config: ProviderTimeoutConfig) -> Self {
        self.timeout_config = config;
        self
    }

    async fn make_request(&self, messages: &[Message]) -> ProviderResult<reqwest::Response> {
        let body = self.request_body(
            &self.model,
            messages,
            &[],
            self.reasoning.as_ref(),
            self.output_limit,
        );
        self.send_request(&body, None).await
    }

    async fn make_request_with_tools(
        &self,
        messages: &[Message],
        tools: &[ToolDefinition],
    ) -> ProviderResult<reqwest::Response> {
        let body = self.request_body(
            &self.model,
            messages,
            tools,
            self.reasoning.as_ref(),
            self.output_limit,
        );
        self.send_request(&body, None).await
    }

    async fn send_request(
        &self,
        body: &Value,
        progress_tx: Option<&mpsc::UnboundedSender<ProviderProgress>>,
    ) -> ProviderResult<reqwest::Response> {
        self.send_request_with_deadline(body, progress_tx, Default::default())
            .await
    }

    async fn send_request_with_deadline(
        &self,
        body: &Value,
        progress_tx: Option<&mpsc::UnboundedSender<ProviderProgress>>,
        dispatch: crate::image_io::ImageDispatch,
    ) -> ProviderResult<reqwest::Response> {
        let deadline = dispatch.deadline;
        let request = self.send_request_before_deadline(body, progress_tx, dispatch);
        match deadline {
            Some(expires) => tokio::time::timeout_at(expires.into(), request)
                .await
                .map_err(|_| {
                    ProviderError::InvalidResponse("ephemeral image expired during request".into())
                })?,
            None => request.await,
        }
    }

    fn authorize_request(
        &self,
        request: reqwest::RequestBuilder,
    ) -> ProviderResult<reqwest::RequestBuilder> {
        if self.copilot_auth {
            return Ok(request.bearer_auth(&self.api_key));
        }
        let mut value =
            reqwest::header::HeaderValue::from_bytes(self.api_key.as_bytes()).map_err(|_| {
                ProviderError::InvalidResponse("invalid Anthropic API key header".into())
            })?;
        value.set_sensitive(true);
        Ok(request.header("x-api-key", value))
    }

    async fn send_request_before_deadline(
        &self,
        body: &Value,
        progress_tx: Option<&mpsc::UnboundedSender<ProviderProgress>>,
        dispatch: crate::image_io::ImageDispatch,
    ) -> ProviderResult<reqwest::Response> {
        let deadline = dispatch.deadline;
        let max_attempts = dispatch.retries(self.timeout_config.max_attempts);
        let dispatch_timeout = Duration::from_secs(self.timeout_config.dispatch_timeout_secs);
        let mut attempt = 0u32;
        loop {
            if deadline.is_some_and(|expires| std::time::Instant::now() >= expires) {
                return Err(ProviderError::InvalidResponse(
                    "ephemeral image expired before dispatch".into(),
                ));
            }
            emit_progress(
                progress_tx,
                if attempt == 0 {
                    ProviderProgress::InitialDispatch {
                        attempt,
                        max_attempts,
                    }
                } else {
                    ProviderProgress::RetryDispatch {
                        attempt,
                        max_attempts,
                    }
                },
            );
            let client = crate::inference_http::initialized(&self.client)?;
            let request = client.post(&self.base_url);
            let request = self.authorize_request(request)?;
            let request = request
                .header("anthropic-version", ANTHROPIC_VERSION)
                .header("content-type", "application/json")
                .json(&body);
            dispatch.check()?;
            let request_fut = crate::inference_http::send(client, request);

            let remaining = deadline
                .map(|expires| expires.saturating_duration_since(std::time::Instant::now()));
            let response = match tokio::time::timeout(
                remaining.map_or(dispatch_timeout, |remaining| {
                    remaining.min(dispatch_timeout)
                }),
                request_fut,
            )
            .await
            {
                Ok(result) => result,
                Err(_) => {
                    let error = ProviderError::NetworkError(format!(
                        "request dispatch timeout: no response headers within {}s",
                        self.timeout_config.dispatch_timeout_secs
                    ));
                    match classify_retry_with_backoff(
                        &error,
                        attempt,
                        max_attempts,
                        self.timeout_config.backoff_base_ms,
                        self.timeout_config.backoff_max_ms,
                    ) {
                        RetryDecision::Retry {
                            attempt: new_attempt,
                            delay_ms,
                        } => {
                            emit_progress(
                                progress_tx,
                                ProviderProgress::ScheduledBackoff {
                                    attempt: new_attempt,
                                    max_attempts,
                                    delay_ms,
                                },
                            );
                            tracing::warn!(
                                attempt = new_attempt,
                                delay_ms,
                                "retrying anthropic dispatch timeout"
                            );
                            tokio::time::sleep(Duration::from_millis(delay_ms)).await;
                            attempt = new_attempt;
                            continue;
                        }
                        RetryDecision::DoNotRetry => return Err(error),
                    }
                }
            };

            match response {
                Ok(resp) if resp.status().is_success() => {
                    emit_progress(
                        progress_tx,
                        ProviderProgress::FirstPacketWait {
                            attempt,
                            max_attempts,
                        },
                    );
                    return Ok(resp);
                }
                Ok(resp) => {
                    let status = resp.status();
                    if status.is_redirection() {
                        return Err(crate::inference_http::redirect_error());
                    }
                    let body_text = crate::inference_http::static_error_summary(resp).await;
                    let error = status_to_error(status, body_text);
                    match classify_retry_with_backoff(
                        &error,
                        attempt,
                        max_attempts,
                        self.timeout_config.backoff_base_ms,
                        self.timeout_config.backoff_max_ms,
                    ) {
                        RetryDecision::Retry {
                            attempt: new_attempt,
                            delay_ms,
                        } => {
                            emit_progress(
                                progress_tx,
                                ProviderProgress::ScheduledBackoff {
                                    attempt: new_attempt,
                                    max_attempts,
                                    delay_ms,
                                },
                            );
                            tracing::warn!(
                                attempt = new_attempt,
                                delay_ms,
                                "retrying anthropic provider request"
                            );
                            tokio::time::sleep(Duration::from_millis(delay_ms)).await;
                            attempt = new_attempt;
                            continue;
                        }
                        RetryDecision::DoNotRetry => return Err(error),
                    }
                }
                Err(e) => {
                    let error = ProviderError::NetworkError(e.to_string());
                    match classify_retry_with_backoff(
                        &error,
                        attempt,
                        max_attempts,
                        self.timeout_config.backoff_base_ms,
                        self.timeout_config.backoff_max_ms,
                    ) {
                        RetryDecision::Retry {
                            attempt: new_attempt,
                            delay_ms,
                        } => {
                            emit_progress(
                                progress_tx,
                                ProviderProgress::ScheduledBackoff {
                                    attempt: new_attempt,
                                    max_attempts,
                                    delay_ms,
                                },
                            );
                            tracing::warn!(
                                attempt = new_attempt,
                                delay_ms,
                                "retrying anthropic network error"
                            );
                            tokio::time::sleep(Duration::from_millis(delay_ms)).await;
                            attempt = new_attempt;
                            continue;
                        }
                        RetryDecision::DoNotRetry => return Err(error),
                    }
                }
            }
        }
    }
}

fn emit_progress(
    progress_tx: Option<&mpsc::UnboundedSender<ProviderProgress>>,
    progress: ProviderProgress,
) {
    if let Some(progress_tx) = progress_tx {
        let _ = progress_tx.send(progress);
    }
}

fn status_to_error(status: reqwest::StatusCode, body: String) -> ProviderError {
    match status.as_u16() {
        401 | 403 => ProviderError::AuthenticationFailed(body),
        408 | 409 | 425 | 429 => ProviderError::RateLimited(body),
        s if s >= 500 => ProviderError::ServerError(body),
        _ => ProviderError::InvalidResponse(format!("unexpected status {status}: {body}")),
    }
}

#[async_trait::async_trait]
impl LanguageModel for AnthropicProvider {
    async fn probe_protocol_capabilities(
        &self,
        tools: &[ToolDefinition],
    ) -> talos_core::tool::CapabilityProbe {
        if tools.is_empty() {
            return talos_core::tool::CapabilityProbe::Unknown;
        }
        let probe = ToolDefinition::new(
            "__talos_protocol_probe",
            "Internal capability probe; do not execute",
            json!({"type":"object","properties":{}}),
        );
        let mut body = self.request_body(
            &self.model,
            &[Message::User {
                content: "Respond with the probe tool call.".into(),
            }],
            &[probe],
            None,
            Some(8),
        );
        body["stream"] = json!(false);
        let Ok(response) = self.send_request(&body, None).await else {
            return talos_core::tool::CapabilityProbe::Unknown;
        };
        if !response.status().is_success() {
            return talos_core::tool::CapabilityProbe::Unknown;
        }
        let Ok(value) = response.json::<Value>().await else {
            return talos_core::tool::CapabilityProbe::Unknown;
        };
        let native = value
            .get("content")
            .and_then(Value::as_array)
            .is_some_and(|items| {
                items
                    .iter()
                    .any(|item| item.get("type").and_then(Value::as_str) == Some("tool_use"))
            });
        if native {
            talos_core::tool::CapabilityProbe::Known(talos_core::tool::ProtocolCapabilities {
                native_tools: true,
                compatibility: true,
            })
        } else {
            talos_core::tool::CapabilityProbe::Unknown
        }
    }
    async fn stream_decision(
        &self,
        messages: &[Message],
        limits: talos_core::provider::DecisionRequestLimits,
    ) -> ProviderResult<mpsc::Receiver<AgentEvent>> {
        validate_decision_messages(messages, limits)?;
        let mut isolated = self.clone();
        isolated.reasoning = None;
        isolated.output_limit = Some(limits.max_output_tokens);
        isolated.timeout_config.max_attempts =
            limits.max_retries.min(self.timeout_config.max_attempts);
        let (tx, _) = mpsc::unbounded_channel();
        isolated
            .stream_with_protocol(messages, &[], talos_core::tool::ToolProtocol::Native, tx)
            .await
    }

    fn protocol_capability_scope(&self) -> Option<String> {
        protocol_scope(
            "anthropic",
            &self.base_url,
            &self.model,
            self.reasoning.as_ref(),
            self.output_limit,
        )
    }

    fn protocol_capabilities(&self) -> talos_core::tool::CapabilityProbe {
        // The endpoint alone is not model-specific capability evidence.
        talos_core::tool::CapabilityProbe::Unknown
    }

    async fn stream_with_invocation_integrity(
        &self,
        messages: &[Message],
        tools: &[ToolDefinition],
        protocol: talos_core::tool::ToolProtocol,
        progress_tx: mpsc::UnboundedSender<ProviderProgress>,
        browser_tools: &[String],
    ) -> ProviderResult<talos_core::provider::ProviderInvocationStream> {
        self.stream_with_ephemeral_images(
            messages,
            tools,
            protocol,
            progress_tx,
            browser_tools,
            vec![],
        )
        .await
    }

    async fn stream_with_ephemeral_images(
        &self,
        messages: &[Message],
        tools: &[ToolDefinition],
        protocol: talos_core::tool::ToolProtocol,
        progress_tx: mpsc::UnboundedSender<ProviderProgress>,
        browser_tools: &[String],
        images: Vec<talos_core::provider::EphemeralImage>,
    ) -> ProviderResult<talos_core::provider::ProviderInvocationStream> {
        use talos_core::provider::ProviderInvocationStream;
        if browser_tools.is_empty() && images.is_empty() {
            return self
                .stream_with_protocol(messages, tools, protocol, progress_tx)
                .await
                .map(ProviderInvocationStream::legacy);
        }
        if protocol == talos_core::tool::ToolProtocol::Auto
            || browser_tools
                .iter()
                .any(|name| !tools.iter().any(|tool| tool.name == *name))
        {
            return Err(ProviderError::InvalidResponse(
                "original browser arguments unavailable for this protocol or tool inventory".into(),
            ));
        }
        let native = protocol == talos_core::tool::ToolProtocol::Native;
        let projected = if native {
            messages.to_vec()
        } else {
            compatibility_messages(messages)
        };
        let mut body = self.request_body(
            &self.model,
            &projected,
            if native { tools } else { &[] },
            self.reasoning.as_ref(),
            self.output_limit,
        );
        let deadline = crate::image_io::append_ephemeral_images(&mut body, images, true)?;
        let response = self
            .send_request_with_deadline(&body, Some(&progress_tx), deadline)
            .await?;
        let (tx, rx) = mpsc::channel(32);
        tokio::spawn(anthropic_stream::parse_sse_stream_with_integrity(
            response,
            openai_sse::InvocationSender::Original {
                tx,
                browser_tools: browser_tools.to_vec(),
            },
            Duration::from_secs(self.timeout_config.first_packet_timeout_secs),
            Duration::from_secs(self.timeout_config.stream_idle_timeout_secs),
            protocol,
        ));
        Ok(ProviderInvocationStream::original(rx))
    }

    async fn stream_with_protocol(
        &self,
        messages: &[Message],
        tools: &[ToolDefinition],
        protocol: talos_core::tool::ToolProtocol,
        progress_tx: mpsc::UnboundedSender<ProviderProgress>,
    ) -> ProviderResult<mpsc::Receiver<AgentEvent>> {
        if protocol == talos_core::tool::ToolProtocol::Auto {
            return Err(ProviderError::InvalidResponse(
                "automatic protocol must be resolved before dispatch".into(),
            ));
        }
        if matches!(protocol, talos_core::tool::ToolProtocol::Native) {
            let body = self.request_body(
                &self.model,
                messages,
                tools,
                self.reasoning.as_ref(),
                self.output_limit,
            );
            let response = self.send_request(&body, Some(&progress_tx)).await?;
            let (tx, rx) = mpsc::channel(32);
            let timeout_config = self.timeout_config.clone();
            tokio::spawn(anthropic_stream::parse_sse_stream_with_mode(
                response,
                tx,
                Duration::from_secs(timeout_config.first_packet_timeout_secs),
                Duration::from_secs(timeout_config.stream_idle_timeout_secs),
                protocol,
            ));
            Ok(rx)
        } else {
            let projected = compatibility_messages(messages);
            let body = self.request_body(
                &self.model,
                &projected,
                &[],
                self.reasoning.as_ref(),
                self.output_limit,
            );
            let response = self.send_request(&body, Some(&progress_tx)).await?;
            let (tx, rx) = mpsc::channel(32);
            let timeout_config = self.timeout_config.clone();
            tokio::spawn(anthropic_stream::parse_sse_stream_with_mode(
                response,
                tx,
                Duration::from_secs(timeout_config.first_packet_timeout_secs),
                Duration::from_secs(timeout_config.stream_idle_timeout_secs),
                protocol,
            ));
            Ok(rx)
        }
    }

    async fn stream(&self, messages: &[Message]) -> ProviderResult<mpsc::Receiver<AgentEvent>> {
        let response = self.make_request(messages).await?;
        let (tx, rx) = mpsc::channel(32);
        let timeout_config = self.timeout_config.clone();
        tokio::spawn(anthropic_stream::parse_sse_stream(
            response,
            tx,
            Duration::from_secs(timeout_config.first_packet_timeout_secs),
            Duration::from_secs(timeout_config.stream_idle_timeout_secs),
        ));
        Ok(rx)
    }

    async fn stream_with_tools(
        &self,
        messages: &[Message],
        tools: &[ToolDefinition],
    ) -> ProviderResult<mpsc::Receiver<AgentEvent>> {
        let response = self.make_request_with_tools(messages, tools).await?;
        let (tx, rx) = mpsc::channel(32);
        let timeout_config = self.timeout_config.clone();
        tokio::spawn(anthropic_stream::parse_sse_stream(
            response,
            tx,
            Duration::from_secs(timeout_config.first_packet_timeout_secs),
            Duration::from_secs(timeout_config.stream_idle_timeout_secs),
        ));
        Ok(rx)
    }

    async fn stream_with_tools_and_progress(
        &self,
        messages: &[Message],
        tools: &[ToolDefinition],
        progress_tx: mpsc::UnboundedSender<ProviderProgress>,
    ) -> ProviderResult<mpsc::Receiver<AgentEvent>> {
        let body = self.request_body(
            &self.model,
            messages,
            tools,
            self.reasoning.as_ref(),
            self.output_limit,
        );
        let response = self.send_request(&body, Some(&progress_tx)).await?;
        let (tx, rx) = mpsc::channel(32);
        let timeout_config = self.timeout_config.clone();
        tokio::spawn(anthropic_stream::parse_sse_stream(
            response,
            tx,
            Duration::from_secs(timeout_config.first_packet_timeout_secs),
            Duration::from_secs(timeout_config.stream_idle_timeout_secs),
        ));
        Ok(rx)
    }

    fn request_preview(&self, messages: &[Message]) -> Option<Value> {
        let messages = crate::image_io::preview_messages(messages);
        let body = self.request_body(
            &self.model,
            &messages,
            &[],
            self.reasoning.as_ref(),
            self.output_limit,
        );
        let mut preview = json!({
            "method": "POST",
            "url": &self.base_url,
            "headers": {
                "x-api-key": redact_secret(&self.api_key),
                "anthropic-version": ANTHROPIC_VERSION,
                "content-type": "application/json",
            },
            "body": body,
        });
        if let Some(headers) = preview["headers"].as_object_mut() {
            if self.copilot_auth {
                headers.remove("x-api-key");
                headers.insert("Authorization".into(), json!("Bearer ***"));
            }
            headers.extend(self.copilot_headers.clone());
        }
        Some(preview)
    }
}

pub use anthropic_request::anthropic_request_debug_snapshot;
use anthropic_request::redact_secret;

#[cfg(test)]
mod ephemeral_deadline_tests;

#[cfg(test)]
mod gemini_agent_tests;

#[cfg(test)]
mod gemini_factory_tests;

#[cfg(test)]
mod gemini_browser_tests;

#[cfg(test)]
mod inference_redirect_tests {
    use super::*;

    #[test]
    fn static_api_key_is_sensitive_without_changing_header_bytes() {
        let secret = "fixture-only-secret";
        let provider = AnthropicProvider::new(secret, "fixture-model");
        let request = provider
            .authorize_request(reqwest::Client::new().post("http://127.0.0.1/v1/messages"))
            .expect("valid fixture header")
            .build()
            .expect("valid fixture request");
        let value = &request.headers()["x-api-key"];
        assert!(value.is_sensitive());
        assert_eq!(value.as_bytes(), secret.as_bytes());
        assert!(!format!("{request:?}").contains(secret));
    }

    #[tokio::test]
    async fn static_loopback_sends_once_and_redirects_are_terminal() {
        crate::inference_http::tests::assert_static_redirect_policy(
            "/v1/messages",
            "x-api-key",
            "fixture-only",
            |origin| async move {
                AnthropicProvider::new("fixture-only", "fixture-model")
                    .with_base_url(format!("{origin}/v1/messages"))
                    .with_timeout_config(talos_config::ProviderTimeoutConfig {
                        max_attempts: 5,
                        backoff_base_ms: 1,
                        backoff_max_ms: 1,
                        ..Default::default()
                    })
                    .send_request(&json!({"model": "fixture-model"}), None)
                    .await
            },
        )
        .await;
    }
}
