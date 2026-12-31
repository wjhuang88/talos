//! OpenAI provider implementing [`LanguageModel`] via the Chat Completions API.
//!
//! Streams text deltas and tool calls via SSE from the OpenAI Chat Completions API,
//! handles errors gracefully, and supports exponential backoff retry.
//!
//! # Example
//!
//! ```no_run
//! use talos_provider::openai::OpenAIProvider;
//! use talos_core::provider::LanguageModel;
//!
//! let provider = OpenAIProvider::new("sk-...", "gpt-4o");
//! ```

use std::time::Duration;

use reqwest::Client;
use serde_json::{Value, json};
use talos_config::{ProviderTimeoutConfig, ReasoningOptions};
use talos_core::message::{AgentEvent, Message};
use talos_core::provider::{
    LanguageModel, ProviderError, ProviderProgress, ProviderResult, ToolDefinition,
};
use talos_core::tool::CapabilityProbe;
use talos_core::tool::ProtocolCapabilities;
use tokio::sync::mpsc;

use crate::openai_request::{build_request_body, redact_secret};
use crate::retry::{RetryDecision, classify_retry_with_backoff};

pub(crate) const OPENAI_API_URL: &str = "https://api.openai.com/v1";
pub(crate) const CHAT_COMPLETIONS_PATH: &str = "/chat/completions";
/// OpenAI Chat Completions provider implementing [`LanguageModel`].
///
/// Streams text deltas and tool calls via SSE from the OpenAI Chat Completions API.
/// Supports custom base URLs for compatible APIs (e.g., Azure OpenAI, local LLMs).
#[derive(Clone)]
pub struct OpenAIProvider {
    api_key: String,
    model: String,
    pub(crate) base_url: String,
    client: Option<Client>,
    azure: Option<crate::azure_transport::AzureConnection>,
    copilot_headers: serde_json::Map<String, Value>,
    reasoning: Option<ReasoningOptions>,
    reasoning_disabled: bool,
    output_limit: Option<u32>,
    temperature: Option<f64>,
    timeout_config: ProviderTimeoutConfig,
}

impl OpenAIProvider {
    fn azure_stream(&self, rx: mpsc::Receiver<AgentEvent>) -> mpsc::Receiver<AgentEvent> {
        if self.azure.is_some() {
            crate::azure_transport::project_stream(rx, crate::azure_transport::redact_stream_error)
        } else {
            rx
        }
    }

    async fn isolated_decision(
        &self,
        messages: &[Message],
        limits: talos_core::provider::DecisionRequestLimits,
        auto_review: bool,
    ) -> ProviderResult<mpsc::Receiver<AgentEvent>> {
        crate::validate_decision_messages(messages, limits)?;
        let mut isolated = self.clone();
        isolated.timeout_config.max_attempts =
            limits.max_retries.min(self.timeout_config.max_attempts);
        isolated.temperature = None;
        let mut body = isolated.request_body(
            &self.model,
            messages,
            &[],
            None,
            Some(limits.max_output_tokens),
        );
        body["max_completion_tokens"] = json!(limits.max_output_tokens);
        // GLM-5.3 requires thinking; disabling it is an API error. Keep this
        // documented model capability local to Auto, never infer it for other models.
        if auto_review && self.model.eq_ignore_ascii_case("glm-5.3") {
            if self.reasoning_disabled {
                return Err(ProviderError::InvalidResponse(
                    "GLM-5.3 Auto review requires thinking, but resolved reasoning capability is disabled".into(),
                ));
            }
            body["thinking"] = json!({"type": "enabled"});
            body["reasoning_effort"] = json!("low");
        }
        let response = isolated.send_request(&body, None).await?;
        let (tx, rx) = mpsc::channel(32);
        tokio::spawn(crate::openai_sse::parse_sse_stream_with_mode(
            response,
            tx,
            Duration::from_secs(self.timeout_config.first_packet_timeout_secs),
            Duration::from_secs(self.timeout_config.stream_idle_timeout_secs),
            talos_core::tool::ToolProtocol::Native,
        ));
        Ok(self.azure_stream(rx))
    }

    /// Create a new OpenAI provider.
    ///
    /// # Arguments
    ///
    /// * `api_key` — OpenAI API key (must not be empty).
    /// * `model` — Model identifier (e.g., `"gpt-4o"`, `"gpt-4-turbo"`).
    pub fn new(api_key: impl Into<String>, model: impl Into<String>) -> Self {
        Self {
            api_key: api_key.into(),
            model: model.into(),
            base_url: OPENAI_API_URL.into(),
            client: crate::inference_http::client_builder().build().ok(),
            azure: None,
            copilot_headers: serde_json::Map::new(),
            reasoning: None,
            reasoning_disabled: false,
            output_limit: None,
            temperature: None,
            timeout_config: ProviderTimeoutConfig::default(),
        }
    }

    pub(crate) fn with_copilot_client(
        mut self,
        client: Client,
        headers: serde_json::Map<String, Value>,
    ) -> Self {
        self.client = Some(client);
        self.copilot_headers = headers;
        self
    }

    /// Set a custom base URL (the OpenAI-compatible gateway root).
    ///
    /// `base_url` is the gateway root (e.g. `https://gateway.example.com/v1` or
    /// `https://token-plan.cn-beijing.maas.aliyuncs.com/compatible-mode/v1`).
    /// The provider automatically appends `/chat/completions` to the URL when
    /// making the request, matching the OpenAI SDK convention.
    ///
    /// # Arguments
    ///
    /// * `base_url` — Gateway root, no trailing `/chat/completions`.
    pub fn with_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = base_url.into();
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
        let mut body = build_request_body(model, &messages, tools, reasoning, output_limit);
        if let Some(temperature) = self.temperature {
            body["temperature"] = json!(temperature);
        }
        body
    }

    /// Set OpenAI-compatible sampling temperature for ordinary requests.
    /// By default the request omits this field. Decision and permission-review
    /// requests always omit the conversation temperature.
    ///
    /// # Errors
    ///
    /// Returns an error for values outside the inclusive range 0–2 or for NaN.
    pub fn with_temperature(mut self, temperature: f64) -> ProviderResult<Self> {
        if !(0.0..=2.0).contains(&temperature) {
            return Err(ProviderError::InvalidResponse(
                "OpenAI temperature must be finite and between 0 and 2".into(),
            ));
        }
        self.temperature = Some(temperature);
        Ok(self)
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

    /// Compose the chat completions endpoint URL by appending the standard
    /// path to the configured base.
    pub(crate) fn with_azure(
        mut self,
        azure: crate::azure_transport::AzureConnection,
    ) -> ProviderResult<Self> {
        self.client = Some(
            crate::inference_http::client_builder()
                .build()
                .map_err(|_| {
                    ProviderError::NetworkError("Azure HTTP client initialization failed".into())
                })?,
        );
        self.azure = Some(azure);
        Ok(self)
    }

    pub(crate) fn endpoint_url(&self) -> String {
        if let Some(azure) = &self.azure {
            return azure.endpoint.clone();
        }
        let base = self.base_url.trim_end_matches('/');
        format!("{base}{CHAT_COMPLETIONS_PATH}")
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
            let builder = if let Some(azure) = &self.azure {
                azure.request(client, &self.api_key, body)?
            } else {
                client
                    .post(self.endpoint_url())
                    .bearer_auth(&self.api_key)
                    .header("Content-Type", "application/json")
                    .json(&body)
            };
            dispatch.check()?;
            let request_fut = crate::inference_http::send(client, builder);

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
                                "retrying openai dispatch timeout"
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
                    let body_text = if self.azure.is_some() {
                        "Azure request failed".into()
                    } else {
                        crate::inference_http::static_error_summary(resp).await
                    };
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
                                "retrying openai provider request"
                            );
                            tokio::time::sleep(Duration::from_millis(delay_ms)).await;
                            attempt = new_attempt;
                            continue;
                        }
                        RetryDecision::DoNotRetry => return Err(error),
                    }
                }
                Err(e) => {
                    let error = ProviderError::NetworkError(if self.azure.is_some() {
                        "Azure transport failed".into()
                    } else {
                        e.to_string()
                    });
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
                                "retrying openai network error"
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
impl LanguageModel for OpenAIProvider {
    async fn probe_protocol_capabilities(&self, tools: &[ToolDefinition]) -> CapabilityProbe {
        if tools.is_empty() {
            return CapabilityProbe::Unknown;
        }
        let probe = ToolDefinition::new(
            "__talos_protocol_probe",
            "Internal capability probe; do not execute",
            serde_json::json!({"type":"object","properties":{}}),
        );
        let mut body = self.request_body(
            &self.model,
            &[Message::User {
                content: "Respond with the probe tool call.".into(),
            }],
            &[probe],
            self.reasoning.as_ref(),
            Some(8),
        );
        body["stream"] = json!(false);
        body["tool_choice"] = json!("required");
        let Ok(response) = self.send_request(&body, None).await else {
            return CapabilityProbe::Unknown;
        };
        if !response.status().is_success() {
            return CapabilityProbe::Unknown;
        }
        let Ok(value) = response.json::<Value>().await else {
            return CapabilityProbe::Unknown;
        };
        let native = value
            .get("choices")
            .and_then(Value::as_array)
            .and_then(|c| c.first())
            .and_then(|c| c.get("message"))
            .and_then(|m| m.get("tool_calls"))
            .and_then(Value::as_array)
            .is_some_and(|calls| !calls.is_empty());
        if native {
            CapabilityProbe::Known(ProtocolCapabilities {
                native_tools: true,
                compatibility: true,
            })
        } else {
            CapabilityProbe::Unknown
        }
    }
    async fn stream_decision(
        &self,
        messages: &[Message],
        limits: talos_core::provider::DecisionRequestLimits,
    ) -> ProviderResult<mpsc::Receiver<AgentEvent>> {
        self.isolated_decision(messages, limits, false).await
    }

    async fn stream_auto_review(
        &self,
        messages: &[Message],
        limits: talos_core::provider::DecisionRequestLimits,
    ) -> ProviderResult<mpsc::Receiver<AgentEvent>> {
        self.isolated_decision(messages, limits, true).await
    }

    fn protocol_capability_scope(&self) -> Option<String> {
        if let Some(azure) = &self.azure {
            return crate::protocol_scope(
                &azure.identity(),
                "https://azure.invalid",
                &self.model,
                self.reasoning.as_ref(),
                self.output_limit,
            );
        }
        crate::protocol_scope(
            "openai",
            &self.base_url,
            &self.model,
            self.reasoning.as_ref(),
            self.output_limit,
        )
    }

    fn protocol_capabilities(&self) -> CapabilityProbe {
        // Neither the adapter nor an official URL proves this model supports tools.
        // Keep evidence unknown until a model-specific observation is available.
        CapabilityProbe::Unknown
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
        let native = matches!(protocol, talos_core::tool::ToolProtocol::Native);
        let projected = if native {
            messages.to_vec()
        } else {
            crate::compatibility_messages(messages)
        };
        let body = self.request_body(
            &self.model,
            &projected,
            if native { tools } else { &[] },
            self.reasoning.as_ref(),
            self.output_limit,
        );
        let response = self.send_request(&body, Some(&progress_tx)).await?;
        let (tx, rx) = mpsc::channel(32);
        let timeout_config = self.timeout_config.clone();
        tokio::spawn(crate::openai_sse::parse_sse_stream_with_mode(
            response,
            tx,
            Duration::from_secs(timeout_config.first_packet_timeout_secs),
            Duration::from_secs(timeout_config.stream_idle_timeout_secs),
            protocol,
        ));
        Ok(self.azure_stream(rx))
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
        // Native Chat Completions carries private, per-index rejection evidence
        // even when no protected tools or images were supplied.
        if browser_tools.is_empty()
            && images.is_empty()
            && protocol != talos_core::tool::ToolProtocol::Native
        {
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
            crate::compatibility_messages(messages)
        };
        let mut body = self.request_body(
            &self.model,
            &projected,
            if native { tools } else { &[] },
            self.reasoning.as_ref(),
            self.output_limit,
        );
        let deadline = crate::image_io::append_ephemeral_images(&mut body, images, false)?;
        let response = self
            .send_request_with_deadline(&body, Some(&progress_tx), deadline)
            .await?;
        let (tx, rx) = mpsc::channel(32);
        tokio::spawn(crate::openai_sse::parse_sse_stream_with_integrity(
            response,
            crate::openai_sse::InvocationSender::Original {
                tx,
                browser_tools: browser_tools.to_vec(),
            },
            Duration::from_secs(self.timeout_config.first_packet_timeout_secs),
            Duration::from_secs(self.timeout_config.stream_idle_timeout_secs),
            protocol,
        ));
        let rx = if self.azure.is_some() {
            crate::azure_transport::project_stream(rx, |event| {
                if let talos_core::provider::ProviderInvocationEvent::Legacy(event) = event {
                    crate::azure_transport::redact_stream_error(event);
                }
            })
        } else {
            rx
        };
        Ok(ProviderInvocationStream::original(rx))
    }

    async fn stream(&self, messages: &[Message]) -> ProviderResult<mpsc::Receiver<AgentEvent>> {
        let response = self.make_request(messages).await?;
        let (tx, rx) = mpsc::channel(32);
        let timeout_config = self.timeout_config.clone();
        tokio::spawn(crate::openai_sse::parse_sse_stream(
            response,
            tx,
            Duration::from_secs(timeout_config.first_packet_timeout_secs),
            Duration::from_secs(timeout_config.stream_idle_timeout_secs),
        ));
        Ok(self.azure_stream(rx))
    }

    async fn stream_with_tools(
        &self,
        messages: &[Message],
        tools: &[ToolDefinition],
    ) -> ProviderResult<mpsc::Receiver<AgentEvent>> {
        let response = self.make_request_with_tools(messages, tools).await?;
        let (tx, rx) = mpsc::channel(32);
        let timeout_config = self.timeout_config.clone();
        tokio::spawn(crate::openai_sse::parse_sse_stream(
            response,
            tx,
            Duration::from_secs(timeout_config.first_packet_timeout_secs),
            Duration::from_secs(timeout_config.stream_idle_timeout_secs),
        ));
        Ok(self.azure_stream(rx))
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
        tokio::spawn(crate::openai_sse::parse_sse_stream(
            response,
            tx,
            Duration::from_secs(timeout_config.first_packet_timeout_secs),
            Duration::from_secs(timeout_config.stream_idle_timeout_secs),
        ));
        Ok(self.azure_stream(rx))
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
            "url": self.endpoint_url(),
            "headers": {
                "Authorization": format!("Bearer {}", redact_secret(&self.api_key)),
                "Content-Type": "application/json",
            },
            "body": body,
        });
        if let Some(headers) = preview["headers"].as_object_mut() {
            if !self.copilot_headers.is_empty() {
                headers.insert("Authorization".into(), json!("Bearer ***"));
            }
            headers.extend(self.copilot_headers.clone());
        }
        if let Some(azure) = &self.azure {
            azure.preview(&mut preview);
        }
        Some(preview)
    }
}

/// Build a redacted OpenAI-compatible chat completions request snapshot for mock diagnostics.
pub fn openai_request_debug_snapshot(
    api_key: &str,
    model: &str,
    base_url: Option<&str>,
    messages: &[Message],
) -> Value {
    let messages = crate::image_io::preview_messages(messages);
    let endpoint_url = match base_url {
        Some(url) => format!("{}{}", url.trim_end_matches('/'), CHAT_COMPLETIONS_PATH),
        None => format!("{OPENAI_API_URL}{CHAT_COMPLETIONS_PATH}"),
    };

    json!({
        "method": "POST",
        "url": endpoint_url,
        "headers": {
            "Authorization": format!("Bearer {}", redact_secret(api_key)),
            "Content-Type": "application/json",
        },
        "body": build_request_body(model, &messages, &[], None, None),
    })
}

#[cfg(test)]
mod temperature_tests {
    use super::*;

    #[test]
    fn sampling_temperature_is_explicit_and_bounded() {
        let provider = OpenAIProvider::new("example", "example");
        assert!(
            provider
                .request_preview(&[])
                .expect("request preview should be present")["body"]
                .get("temperature")
                .is_none()
        );
        let provider = provider
            .with_temperature(0.2)
            .expect("with temperature should succeed");
        assert_eq!(
            provider
                .request_preview(&[])
                .expect("request preview should be present")["body"]["temperature"],
            json!(0.2)
        );
        for endpoint in [0.0, 2.0] {
            let configured = provider
                .clone()
                .with_temperature(endpoint)
                .expect("with temperature should succeed");
            assert_eq!(
                configured
                    .request_preview(&[])
                    .expect("request preview should be present")["body"]["temperature"],
                json!(endpoint)
            );
        }
        for invalid in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -0.1, 2.1] {
            assert!(provider.clone().with_temperature(invalid).is_err());
        }
    }

    #[tokio::test]
    async fn standard_stream_sends_configured_temperature() {
        let mut server = mockito::Server::new_async().await;
        let mock = server
            .mock("POST", "/chat/completions")
            .match_body(mockito::Matcher::PartialJson(json!({"temperature": 0.2})))
            .with_status(200)
            .with_header("content-type", "text/event-stream")
            .with_body("data: [DONE]\n\n")
            .create_async()
            .await;
        let provider = OpenAIProvider::new("example", "example")
            .with_base_url(server.url())
            .with_temperature(0.2)
            .expect("with temperature should succeed");
        let _events = provider
            .stream(&[Message::User {
                content: "hello".into(),
            }])
            .await
            .expect("stream should succeed");
        mock.assert_async().await;
    }

    #[tokio::test]
    async fn isolated_decision_and_permission_review_omit_conversation_temperature() {
        let mut server = mockito::Server::new_async().await;
        let mock = server
            .mock("POST", "/chat/completions")
            .match_request(|request| {
                let body: Value =
                    serde_json::from_slice(request.body().expect("body should succeed"))
                        .expect("body should succeed");
                body.get("temperature").is_none() && body["max_completion_tokens"] == 32
            })
            .expect(2)
            .with_status(200)
            .with_header("content-type", "text/event-stream")
            .with_body("data: [DONE]\n\n")
            .create_async()
            .await;
        let provider = OpenAIProvider::new("example", "example")
            .with_base_url(server.url())
            .with_temperature(0.2)
            .expect("with temperature should succeed");
        let messages = [Message::User {
            content: "review".into(),
        }];
        let limits = talos_core::provider::DecisionRequestLimits {
            max_output_tokens: 32,
            max_retries: 0,
        };
        provider
            .stream_decision(&messages, limits)
            .await
            .expect("stream decision should succeed");
        provider
            .stream_auto_review(&messages, limits)
            .await
            .expect("stream auto review should succeed");
        mock.assert_async().await;
    }
}

#[cfg(test)]
mod inference_redirect_tests {
    use super::*;

    #[tokio::test]
    async fn static_loopback_sends_once_and_redirects_are_terminal() {
        crate::inference_http::tests::assert_static_redirect_policy(
            "/v1/chat/completions",
            "authorization",
            "Bearer fixture-only",
            |origin| async move {
                OpenAIProvider::new("fixture-only", "fixture-model")
                    .with_base_url(format!("{origin}/v1"))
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
