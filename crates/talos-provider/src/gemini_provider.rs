//! Composition of admitted Gemini HTTP, request and SSE boundaries into LanguageModel.

use crate::gemini_stream::GeminiOutput;
use crate::gemini_transport::GeminiTransport;
use crate::openai_sse::InvocationSender;
use std::time::{Duration, Instant};
use talos_config::ProviderTimeoutConfig;
use talos_core::message::{AgentEvent, Message};
use talos_core::provider::{
    LanguageModel, ProviderError, ProviderProgress, ProviderResult, ToolDefinition,
};
use talos_core::tool::{CapabilityProbe, ProtocolCapabilities, ToolProtocol};
use tokio::sync::mpsc;

#[derive(Clone)]
pub(crate) struct GeminiProvider {
    transport: Option<GeminiTransport>,
    vertex: Option<std::sync::Arc<VertexProfile>>,
    provider: String,
    model: String,
    output_limit: Option<u32>,
    thinking: Option<serde_json::Value>,
    reasoning_disabled: bool,
    timeout: ProviderTimeoutConfig,
}

struct VertexProfile {
    project: String,
    location: String,
    allow_metadata: bool,
    transport: tokio::sync::OnceCell<Option<GeminiTransport>>,
    closed: tokio::sync::watch::Sender<bool>,
}

/// Owner-only control for a factory-created Vertex profile and all its clones.
/// Dropping this handle does not close the model. Call shutdown before runtime teardown.
pub struct VertexShutdown(std::sync::Arc<VertexProfile>);

fn closed_error() -> ProviderError {
    ProviderError::AuthenticationFailed("Vertex profile closed".into())
}

impl VertexShutdown {
    /// Permanently stop new dispatch and wait for file credential producers until the
    /// absolute deadline. On timeout the profile stays closed and shutdown can be retried.
    /// This does not recall transmitted bytes or drain already admitted response streams.
    pub async fn shutdown(&self, deadline: Instant) -> ProviderResult<()> {
        self.0.closed.send_replace(true);
        // A terminal empty cell prevents discovery after close. If a discovery already
        // owns the slot, wait for its cancellation or take responsibility for its result.
        let transport = tokio::time::timeout_at(
            deadline.into(),
            self.0.transport.get_or_init(|| async { None }),
        )
        .await
        .map_err(|_| ProviderError::InvalidResponse("Vertex shutdown incomplete".into()))?;
        if let Some(transport) = transport {
            transport.shutdown(deadline).await?;
        }
        Ok(())
    }
}

impl GeminiProvider {
    pub(crate) fn shutdown_handle(&self) -> Option<VertexShutdown> {
        self.vertex.clone().map(VertexShutdown)
    }

    /// Transport must already be admitted for the same provider/model identity.
    pub(crate) fn new(
        transport: GeminiTransport,
        provider: String,
        model: String,
        output_limit: Option<u32>,
        timeout: ProviderTimeoutConfig,
    ) -> ProviderResult<Self> {
        if provider.is_empty() || model != transport.model() || !transport.is_streaming() {
            return Err(ProviderError::InvalidResponse(
                "Gemini transport identity mismatch".into(),
            ));
        }
        Ok(Self {
            transport: Some(transport),
            vertex: None,
            provider,
            model,
            output_limit,
            thinking: None,
            reasoning_disabled: false,
            timeout,
        })
    }

    pub(crate) fn vertex(
        project: String,
        location: String,
        allow_metadata: bool,
        provider: String,
        model: String,
        output_limit: Option<u32>,
        timeout: ProviderTimeoutConfig,
    ) -> ProviderResult<Self> {
        crate::gemini_endpoint::vertex(&project, &location, &model, true)
            .map_err(|message| ProviderError::InvalidResponse(message.into()))?;
        if provider.is_empty() {
            return Err(ProviderError::InvalidResponse(
                "missing Gemini provider identity".into(),
            ));
        }
        Ok(Self {
            transport: None,
            vertex: Some(std::sync::Arc::new(VertexProfile {
                project,
                location,
                allow_metadata,
                transport: tokio::sync::OnceCell::new(),
                closed: tokio::sync::watch::channel(false).0,
            })),
            provider,
            model,
            output_limit,
            thinking: None,
            reasoning_disabled: false,
            timeout,
        })
    }

    pub(crate) fn with_reasoning(
        mut self,
        options: Option<&talos_config::ReasoningOptions>,
    ) -> ProviderResult<Self> {
        let thinking = crate::gemini_reasoning::thinking_config(&self.model, options)?;
        self.thinking = if self.reasoning_disabled {
            None
        } else {
            thinking
        };
        Ok(self)
    }

    pub(crate) fn with_reasoning_disabled(mut self, disabled: bool) -> Self {
        self.reasoning_disabled = disabled;
        if disabled {
            self.thinking = None;
        }
        self
    }

    async fn selected_stream(
        &self,
        messages: &[Message],
        tools: &[ToolDefinition],
        protocol: ToolProtocol,
        progress: mpsc::UnboundedSender<ProviderProgress>,
        images: Vec<talos_core::provider::EphemeralImage>,
    ) -> ProviderResult<mpsc::Receiver<AgentEvent>> {
        match protocol {
            ToolProtocol::Native => {
                self.dispatch_with_images(messages, tools, Some(&progress), false, images)
                    .await
            }
            ToolProtocol::Auto => Err(ProviderError::InvalidResponse(
                "automatic tool protocol must be resolved before Gemini dispatch".into(),
            )),
            ToolProtocol::Compat | ToolProtocol::TalosStrict => {
                let deadline = Instant::now()
                    .checked_add(Duration::from_secs(self.timeout.dispatch_timeout_secs))
                    .ok_or_else(|| {
                        ProviderError::InvalidResponse("invalid Gemini timeout".into())
                    })?;
                let projected =
                    crate::gemini_compat::project(&self.provider, &self.model, messages, protocol)?;
                let source = self
                    .dispatch_with_images(&projected, &[], Some(&progress), false, images)
                    .await?;
                Ok(crate::gemini_compat::forward(source, protocol, deadline))
            }
        }
    }

    async fn dispatch(
        &self,
        messages: &[Message],
        tools: &[ToolDefinition],
        progress: Option<&mpsc::UnboundedSender<ProviderProgress>>,
        decision_only: bool,
    ) -> ProviderResult<mpsc::Receiver<AgentEvent>> {
        self.dispatch_with_images(messages, tools, progress, decision_only, vec![])
            .await
    }

    async fn dispatch_with_images(
        &self,
        messages: &[Message],
        tools: &[ToolDefinition],
        progress: Option<&mpsc::UnboundedSender<ProviderProgress>>,
        decision_only: bool,
        images: Vec<talos_core::provider::EphemeralImage>,
    ) -> ProviderResult<mpsc::Receiver<AgentEvent>> {
        let (tx, rx) = mpsc::channel(32);
        self.dispatch_to_sink(
            messages,
            tools,
            progress,
            decision_only,
            images,
            InvocationSender::Legacy(tx),
            None,
        )
        .await?;
        Ok(rx)
    }

    #[allow(clippy::too_many_arguments)]
    async fn dispatch_to_sink(
        &self,
        messages: &[Message],
        tools: &[ToolDefinition],
        progress: Option<&mpsc::UnboundedSender<ProviderProgress>>,
        decision_only: bool,
        images: Vec<talos_core::provider::EphemeralImage>,
        sink: InvocationSender,
        private_response: Option<(bool, ToolProtocol)>,
    ) -> ProviderResult<()> {
        let started = Instant::now();
        let deadline = started
            .checked_add(Duration::from_secs(self.timeout.dispatch_timeout_secs))
            .ok_or_else(|| ProviderError::InvalidResponse("invalid Gemini timeout".into()))?;
        let mut body = crate::gemini_request::build_request_for_identity(
            &self.provider,
            &self.model,
            messages,
            tools,
            self.output_limit,
        )?;
        if let Some(thinking) = &self.thinking {
            body["generationConfig"]["thinkingConfig"] = thinking.clone();
        }
        let dispatch = crate::image_io::append_gemini_ephemeral_images(&mut body, images)?;
        let image_deadline = dispatch.deadline;
        // ADR-051: an ephemeral overlay is consumed on its first dispatch, even on error.
        let max_attempts = if image_deadline.is_some() {
            0
        } else {
            self.timeout.max_attempts
        };
        // Image lifetime bounds initialization, credentials and every retry, not the response stream.
        let dispatch_deadline = image_deadline.map_or(deadline, |expires| expires.min(deadline));
        let send = async {
            let transport = match &self.transport {
                Some(transport) => transport,
                None => {
                    let profile = self.vertex.as_ref().ok_or_else(|| {
                        ProviderError::InvalidResponse("missing Gemini transport".into())
                    })?;
                    tokio::time::timeout_at(
                        dispatch_deadline.into(),
                        profile.transport.get_or_try_init(|| async {
                            GeminiTransport::vertex_adc(
                                &profile.project,
                                &profile.location,
                                &self.model,
                                true,
                                profile.allow_metadata,
                                dispatch_deadline,
                            )
                            .await
                            .map(Some)
                        }),
                    )
                    .await
                    .map_err(|_| {
                        ProviderError::InvalidResponse("Vertex initialization timed out".into())
                    })??
                    .as_ref()
                    .ok_or_else(closed_error)?
                }
            };
            if self
                .vertex
                .as_ref()
                .is_some_and(|profile| *profile.closed.borrow())
            {
                return Err(closed_error());
            }
            let mut attempt = 0;
            let mut recovered = false;
            loop {
                if Instant::now() >= dispatch_deadline {
                    return Err(ProviderError::InvalidResponse(
                        "Gemini dispatch timed out".into(),
                    ));
                }
                if let Some(tx) = progress {
                    let event = if attempt == 0 {
                        ProviderProgress::InitialDispatch {
                            attempt,
                            max_attempts,
                        }
                    } else {
                        ProviderProgress::RetryDispatch {
                            attempt,
                            max_attempts,
                        }
                    };
                    let _ = tx.send(event);
                }
                let attempt_started = Instant::now();
                let allow_recovery = !recovered && attempt < max_attempts;
                match transport
                    .attempt(&body, dispatch_deadline, allow_recovery, &dispatch)
                    .await
                {
                    Ok(Some(response)) => break Ok((response, attempt_started, attempt)),
                    Ok(None) => {
                        recovered = true;
                        attempt += 1;
                    }
                    Err(error) => match crate::retry::classify_retry_with_backoff(
                        &error,
                        attempt,
                        max_attempts,
                        self.timeout.backoff_base_ms,
                        self.timeout.backoff_max_ms,
                    ) {
                        crate::retry::RetryDecision::DoNotRetry => return Err(error),
                        crate::retry::RetryDecision::Retry {
                            attempt: next,
                            delay_ms,
                        } => {
                            if let Some(tx) = progress {
                                let _ = tx.send(ProviderProgress::ScheduledBackoff {
                                    attempt: next,
                                    max_attempts,
                                    delay_ms,
                                });
                            }
                            tokio::time::timeout_at(
                                dispatch_deadline.into(),
                                tokio::time::sleep(Duration::from_millis(delay_ms)),
                            )
                            .await
                            .map_err(|_| {
                                ProviderError::InvalidResponse(
                                    "Gemini retry deadline exceeded".into(),
                                )
                            })?;
                            attempt = next;
                        }
                    },
                }
            }
        };
        let send = async {
            let Some(profile) = &self.vertex else {
                return send.await;
            };
            let mut closing = profile.closed.subscribe();
            if *closing.borrow_and_update() {
                return Err(closed_error());
            }
            tokio::select! {
                biased;
                _ = closing.changed()=> Err(closed_error()),
                result=send=>result,
            }
        };
        let (response, attempt_started, attempt) = if let Some(expires) = image_deadline {
            if Instant::now() >= expires {
                return Err(ProviderError::InvalidResponse(
                    "ephemeral image expired before dispatch".into(),
                ));
            }
            let result = tokio::time::timeout_at(expires.into(), send).await;
            if Instant::now() >= expires {
                return Err(ProviderError::InvalidResponse(
                    "ephemeral image expired during request".into(),
                ));
            }
            result.map_err(|_| {
                ProviderError::InvalidResponse("ephemeral image expired during request".into())
            })??
        } else {
            send.await?
        };
        if let Some(tx) = progress {
            let _ = tx.send(ProviderProgress::FirstPacketWait {
                attempt,
                max_attempts,
            });
        }
        let first_deadline = attempt_started
            .checked_add(Duration::from_secs(self.timeout.first_packet_timeout_secs))
            .unwrap_or(deadline)
            .min(deadline);
        if Instant::now() >= first_deadline {
            return Err(ProviderError::InvalidResponse(
                "Gemini first event timed out".into(),
            ));
        }
        let first = first_deadline.saturating_duration_since(Instant::now());
        let idle = Duration::from_secs(self.timeout.stream_idle_timeout_secs);
        let provider = self.provider.clone();
        let model = self.model.clone();
        tokio::spawn(async move {
            if sink.send(AgentEvent::TurnStart).await.is_err() {
                return;
            }
            let (raw_tx, mut raw_rx) = mpsc::channel(32);
            let reader_provider = provider.clone();
            let reader_model = model.clone();
            let reader = async move {
                let result = crate::gemini_sse::read_response(
                    response,
                    &reader_provider,
                    &reader_model,
                    &raw_tx,
                    deadline,
                    first,
                    idle,
                )
                .await;
                drop(raw_tx);
                result
            };
            tokio::pin!(reader);
            let mut finished = false;
            let mut terminal = Vec::new();
            let mut private_text = String::new();
            let mut private_thoughts = String::new();
            loop {
                tokio::select! {
                    _ = sink.closed() => return,
                    result = &mut reader, if !finished => {
                        finished = true;
                        if let Err(error) = result {
                            let _ = sink.try_send(AgentEvent::Error {message:error.to_string()});
                            return;
                        }
                    }
                    event = raw_rx.recv() => match event {
                        Some(GeminiOutput::Event(event @ (AgentEvent::TextDelta{..} | AgentEvent::ThinkingDelta{..}))) => {
                            if decision_only && matches!(event, AgentEvent::ThinkingDelta{..}) { continue; }
                            if private_response.is_some() {
                                match event { AgentEvent::TextDelta{delta} => private_text.push_str(&delta), AgentEvent::ThinkingDelta{delta} => private_thoughts.push_str(&delta), _=>{} }
                                continue;
                            }
                            if Instant::now() >= deadline { return; }
                            if !matches!(tokio::time::timeout_at(deadline.into(), sink.send(event)).await, Ok(Ok(()))) { return; }
                        }
                        Some(event) => terminal.push(event),
                        None => {
                            // The reader drops its sender only after return. Poll its result first.
                            if !finished && let Err(error) = (&mut reader).await {
                                let _ = sink.try_send(AgentEvent::Error{message:error.to_string()});
                                return;
                            }
                            if decision_only && terminal.iter().any(|event| matches!(event,GeminiOutput::FunctionCall{..})) {
                                let _ = sink.try_send(AgentEvent::Error{message:"Gemini isolated decision returned a tool call".into()});
                                return;
                            }
                            if let Some((had_private_history, private_protocol)) = private_response {
                                let has_browser_call = terminal.iter().any(|event| matches!(event, GeminiOutput::FunctionCall{name,..} if sink.is_browser(name)));
                                if had_private_history || has_browser_call || private_protocol != ToolProtocol::Native {
                                match crate::gemini_private_replay::prepare(&provider, &model, &private_text, &private_thoughts, terminal, &sink, private_protocol, had_private_history) {
                                    Ok(events) => for event in events {
                                        if !matches!(tokio::time::timeout_at(deadline.into(), sink.send_invocation(event)).await, Ok(Ok(()))) {return;}
                                    },
                                    Err(error) => { let _=sink.try_send(AgentEvent::Error {message:error.to_string()}); }
                                }
                                return;
                                }
                                // Merely presenting browser tools does not make an ordinary
                                // response non-recoverable or consume private-history quota.
                                for event in [AgentEvent::TextDelta{delta:private_text}, AgentEvent::ThinkingDelta{delta:private_thoughts}] {
                                    if !matches!(tokio::time::timeout_at(deadline.into(), sink.send(event)).await, Ok(Ok(()))) {return;}
                                }
                            }
                            for event in terminal {
                                if decision_only && matches!(event,GeminiOutput::Event(AgentEvent::ReasoningComplete{..})) { continue; }
                                if Instant::now() >= deadline { return; }
                                let sent = tokio::time::timeout_at(deadline.into(), async { match event {
                                    GeminiOutput::Event(event) => sink.send(event).await,
                                    GeminiOutput::FunctionCall{id,name,arguments} => sink.native_call(id,name,&arguments).await,
                                }}).await;
                                if !matches!(sent, Ok(Ok(()))) { return; }
                            }
                            return;
                        }
                    }
                }
            }
        });
        Ok(())
    }
}

fn redact_preview(value: &mut serde_json::Value) {
    match value {
        serde_json::Value::Object(fields) => {
            if fields.get("thought").and_then(serde_json::Value::as_bool) == Some(true)
                && fields.contains_key("text")
            {
                fields.insert("text".into(), serde_json::json!("***"));
            }
            for (key, value) in fields {
                if key == "thoughtSignature" || key == "inlineData" {
                    *value = serde_json::json!("***");
                } else {
                    redact_preview(value);
                }
            }
        }
        serde_json::Value::Array(values) => values.iter_mut().for_each(redact_preview),
        _ => {}
    }
}

#[async_trait::async_trait]
impl LanguageModel for GeminiProvider {
    fn request_preview(&self, messages: &[Message]) -> Option<serde_json::Value> {
        // Preview never opens ADC/image files or acquires credentials.
        let messages: Vec<_> = messages
            .iter()
            .map(|message| match message {
                Message::Multimodal { parts } => Message::Multimodal {
                    parts: parts
                        .iter()
                        .map(|part| match part {
                            talos_core::message::ContentPart::Text { .. } => part.clone(),
                            talos_core::message::ContentPart::Image { .. } => {
                                talos_core::message::ContentPart::Text {
                                    text: "[image omitted in preview]".into(),
                                }
                            }
                        })
                        .collect(),
                },
                _ => message.clone(),
            })
            .collect();
        let mut preview = if let Some(transport) = &self.transport {
            transport.preview_connection()
        } else {
            let vertex = self.vertex.as_ref()?;
            serde_json::json!({"method":"POST","url":crate::gemini_endpoint::vertex(
                &vertex.project, &vertex.location, &self.model, true).ok()?,
                "headers":{"Authorization":"Bearer ***"}})
        };
        preview["headers"]["Content-Type"] = serde_json::json!("application/json");
        match crate::gemini_request::build_request_for_identity(
            &self.provider,
            &self.model,
            &messages,
            &[],
            self.output_limit,
        ) {
            Ok(mut body) => {
                if let Some(thinking) = &self.thinking {
                    body["generationConfig"]["thinkingConfig"] = thinking.clone();
                }
                redact_preview(&mut body);
                preview["body"] = body;
            }
            Err(_) => preview["error"] = serde_json::json!("Gemini history cannot be previewed"),
        }
        Some(preview)
    }

    async fn stream_with_replay_context(
        &self,
        messages: &[Message],
        tools: &[ToolDefinition],
        protocol: ToolProtocol,
        progress: mpsc::UnboundedSender<ProviderProgress>,
        browser_tools: &[String],
        images: Vec<talos_core::provider::EphemeralImage>,
        replay: Vec<std::sync::Arc<talos_core::provider::TransientReplay>>,
    ) -> ProviderResult<talos_core::provider::ProviderInvocationStream> {
        if browser_tools.is_empty() && replay.is_empty() {
            // Detect persisted markers even when the caller lost its private custody.
            talos_core::provider::TransientReplay::restore_history(
                messages,
                &self.provider,
                &self.model,
                &[],
            )?;
            return self
                .stream_with_ephemeral_images(
                    messages,
                    tools,
                    protocol,
                    progress,
                    browser_tools,
                    images,
                )
                .await;
        }
        if protocol == ToolProtocol::Auto {
            return Err(ProviderError::InvalidResponse(
                "automatic tool protocol must be resolved before Gemini dispatch".into(),
            ));
        }
        let messages = talos_core::provider::TransientReplay::restore_history(
            messages,
            &self.provider,
            &self.model,
            &replay,
        )?;
        let messages = if protocol == ToolProtocol::Native {
            messages
        } else {
            crate::gemini_compat::project(&self.provider, &self.model, &messages, protocol)?
        };
        let selected_tools = if protocol == ToolProtocol::Native {
            tools
        } else {
            &[]
        };
        let (tx, rx) = mpsc::channel(32);
        self.dispatch_to_sink(
            &messages,
            selected_tools,
            Some(&progress),
            false,
            images,
            InvocationSender::Original {
                tx,
                browser_tools: browser_tools.to_vec(),
            },
            Some((!replay.is_empty(), protocol)),
        )
        .await?;
        Ok(talos_core::provider::ProviderInvocationStream::original(rx))
    }

    async fn stream_with_protocol(
        &self,
        messages: &[Message],
        tools: &[ToolDefinition],
        protocol: ToolProtocol,
        progress: mpsc::UnboundedSender<ProviderProgress>,
    ) -> ProviderResult<mpsc::Receiver<AgentEvent>> {
        self.selected_stream(messages, tools, protocol, progress, vec![])
            .await
    }

    async fn stream_with_ephemeral_images(
        &self,
        messages: &[Message],
        tools: &[ToolDefinition],
        protocol: talos_core::tool::ToolProtocol,
        progress: mpsc::UnboundedSender<ProviderProgress>,
        browser_tools: &[String],
        images: Vec<talos_core::provider::EphemeralImage>,
    ) -> ProviderResult<talos_core::provider::ProviderInvocationStream> {
        if !browser_tools.is_empty() {
            return Err(ProviderError::InvalidResponse(
                "Gemini browser arguments require transient signature replay".into(),
            ));
        }
        self.selected_stream(messages, tools, protocol, progress, images)
            .await
            .map(talos_core::provider::ProviderInvocationStream::legacy)
    }

    async fn stream_decision(
        &self,
        messages: &[Message],
        limits: talos_core::provider::DecisionRequestLimits,
    ) -> ProviderResult<mpsc::Receiver<AgentEvent>> {
        crate::validate_decision_messages(messages, limits)?;
        let mut isolated = self.clone();
        isolated.output_limit = Some(limits.max_output_tokens);
        isolated.thinking = if self.reasoning_disabled {
            None
        } else {
            crate::gemini_reasoning::decision_config(&self.model)
        };
        isolated.timeout.max_attempts = limits.max_retries.min(self.timeout.max_attempts);
        isolated.dispatch(messages, &[], None, true).await
    }

    fn protocol_capabilities(&self) -> CapabilityProbe {
        CapabilityProbe::Known(ProtocolCapabilities {
            native_tools: true,
            compatibility: true,
        })
    }
    async fn stream(&self, messages: &[Message]) -> ProviderResult<mpsc::Receiver<AgentEvent>> {
        self.dispatch(messages, &[], None, false).await
    }
    async fn stream_with_tools(
        &self,
        messages: &[Message],
        tools: &[ToolDefinition],
    ) -> ProviderResult<mpsc::Receiver<AgentEvent>> {
        self.dispatch(messages, tools, None, false).await
    }
    async fn stream_with_tools_and_progress(
        &self,
        messages: &[Message],
        tools: &[ToolDefinition],
        progress: mpsc::UnboundedSender<ProviderProgress>,
    ) -> ProviderResult<mpsc::Receiver<AgentEvent>> {
        self.dispatch(messages, tools, Some(&progress), false).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn preview_keeps_adc_lazy_and_hides_signed_thoughts() {
        use talos_core::message::AssistantReasoning;
        let provider = GeminiProvider::vertex(
            "project".into(),
            "global".into(),
            false,
            "vertex".into(),
            "model".into(),
            Some(512),
            Default::default(),
        )
        .expect("provider");
        let blocks = vec![crate::gemini_replay::encode("vertex", "model", &[
            json!({"text":"private-thought","thought":true,"thoughtSignature":"private-signature"}),
            json!({"text":"answer"}),
        ], &[]).expect("replay")];
        let preview = provider
            .request_preview(&[Message::Assistant {
                content: "answer".into(),
                tool_calls: vec![],
                reasoning: Some(AssistantReasoning {
                    provider: "vertex".into(),
                    model: "model".into(),
                    blocks,
                }),
            }])
            .expect("preview");
        assert!(preview.get("error").is_none());
        assert_eq!(preview["headers"]["Authorization"], "Bearer ***");
        assert_eq!(preview["body"]["generationConfig"]["maxOutputTokens"], 512);
        assert!(!preview.to_string().contains("private-thought"));
        assert!(!preview.to_string().contains("private-signature"));
        assert!(preview.to_string().contains("answer"));
        assert!(
            provider
                .vertex
                .as_ref()
                .expect("profile")
                .transport
                .get()
                .is_none()
        );
    }

    #[test]
    fn preview_omits_image_paths_bytes_and_api_key() {
        use talos_core::message::{ContentDigest, ContentPart};
        let provider = GeminiProvider::new(
            GeminiTransport::ai_studio("model", "private-api-key", true).expect("transport"),
            "google".into(),
            "model".into(),
            None,
            Default::default(),
        )
        .expect("provider");
        let preview = provider
            .request_preview(&[Message::Multimodal {
                parts: vec![
                    ContentPart::Text {
                        text: "visible user text".into(),
                    },
                    ContentPart::Image {
                        path: "private-image-path".into(),
                        mime: "image/png".into(),
                        byte_count: 1,
                        content_digest: ContentDigest::from_raw([0; 32]),
                    },
                ],
            }])
            .expect("preview");
        assert_eq!(preview["headers"]["x-goog-api-key"], "***");
        assert!(preview["body"]["contents"][0]["parts"][1]["text"] == "[image omitted in preview]");
        let text = preview.to_string();
        assert!(text.contains("visible user text"));
        for private in ["private-image-path", "private-api-key", "inlineData"] {
            assert!(!text.contains(private));
        }
    }

    #[test]
    fn invalid_replay_preview_returns_static_error_without_envelope() {
        use talos_core::message::{AssistantReasoning, ReasoningBlock};
        let provider = fixture_provider("https://generativelanguage.googleapis.com/".into());
        let preview = provider
            .request_preview(&[Message::Assistant {
                content: String::new(),
                tool_calls: vec![],
                reasoning: Some(AssistantReasoning {
                    provider: "foreign".into(),
                    model: "model".into(),
                    blocks: vec![ReasoningBlock::Redacted {
                        data: "private-invalid-envelope".into(),
                    }],
                }),
            }])
            .expect("preview");
        assert_eq!(preview["error"], "Gemini history cannot be previewed");
        assert!(preview.get("body").is_none());
        assert!(!preview.to_string().contains("private-invalid-envelope"));
    }

    fn ephemeral_fixture(bytes: &[u8], lifetime: Duration) -> talos_core::provider::EphemeralImage {
        talos_core::provider::EphemeralImage::png(bytes.to_vec(), Instant::now() + lifetime)
            .expect("PNG carrier")
    }

    fn fixture_provider(endpoint: String) -> GeminiProvider {
        GeminiProvider::new(
            GeminiTransport::ai_studio("model", "key", true)
                .expect("transport")
                .with_test_endpoint(endpoint),
            "google".into(),
            "model".into(),
            None,
            Default::default(),
        )
        .expect("provider")
    }

    #[tokio::test]
    async fn textual_modes_keep_browser_and_auto_admission_closed() {
        use talos_core::provider::LanguageModel;
        let mut server = mockito::Server::new_async().await;
        let unexpected = server.mock("POST", "/").expect(0).create_async().await;
        let provider = fixture_provider(server.url());
        assert_eq!(
            provider.protocol_capabilities(),
            CapabilityProbe::Known(ProtocolCapabilities {
                native_tools: true,
                compatibility: true,
            })
        );
        let (progress, _) = mpsc::unbounded_channel();
        assert!(
            provider
                .stream_with_protocol(&[], &[], ToolProtocol::Auto, progress)
                .await
                .is_err()
        );
        for protocol in [
            ToolProtocol::Native,
            ToolProtocol::Compat,
            ToolProtocol::TalosStrict,
        ] {
            let (progress, _) = mpsc::unbounded_channel();
            assert!(
                provider
                    .stream_with_invocation_integrity(
                        &[],
                        &[],
                        protocol,
                        progress,
                        &["browser".into()]
                    )
                    .await
                    .is_err()
            );
            for images in [
                vec![],
                vec![ephemeral_fixture(
                    b"\x89PNG\r\n\x1a\nprivate",
                    Duration::from_secs(30),
                )],
            ] {
                let (progress, _) = mpsc::unbounded_channel();
                assert!(
                    provider
                        .stream_with_ephemeral_images(
                            &[],
                            &[],
                            protocol,
                            progress,
                            &["browser".into()],
                            images
                        )
                        .await
                        .is_err()
                );
            }
        }
        unexpected.assert_async().await;
    }

    #[tokio::test]
    async fn ephemeral_images_are_ordered_request_owned_and_not_replayed() {
        use base64::Engine;
        for protocol in [
            ToolProtocol::Native,
            ToolProtocol::Compat,
            ToolProtocol::TalosStrict,
        ] {
            let mut server = mockito::Server::new_async().await;
            let first = b"\x89PNG\r\n\x1a\nfirst";
            let second = b"\x89PNG\r\n\x1a\nsecond";
            let a = base64::engine::general_purpose::STANDARD.encode(first);
            let b = base64::engine::general_purpose::STANDARD.encode(second);
            let wire = format!(
                "data: {}\n\n",
                json!({"candidates":[{"content":{"parts":[{"text":"ok"}]},"finishReason":"STOP"}]})
            );
            let with_images = server
                .mock("POST", "/")
                .match_body(mockito::Matcher::Json(json!({"contents":[
                    {"role":"user","parts":[{"text":"look"}]},
                    {"role":"user","parts":[
                        {"inlineData":{"mimeType":"image/png","data":a}},
                        {"inlineData":{"mimeType":"image/png","data":b}}]}
                ]})))
                .with_body(wire.clone())
                .expect(1)
                .create_async()
                .await;
            let without_images = server
                .mock("POST", "/")
                .match_body(mockito::Matcher::Json(
                    json!({"contents":[{"role":"user","parts":[{"text":"look"}]}]}),
                ))
                .with_body(wire)
                .expect(1)
                .create_async()
                .await;
            let provider = fixture_provider(server.url());
            let messages = vec![Message::User {
                content: "look".into(),
            }];
            let saved = serde_json::to_value(&messages).expect("history");
            let (progress, _) = mpsc::unbounded_channel();
            let mut stream = provider
                .stream_with_ephemeral_images(
                    &messages,
                    &[],
                    protocol,
                    progress,
                    &[],
                    vec![
                        ephemeral_fixture(first, Duration::from_secs(30)),
                        ephemeral_fixture(second, Duration::from_secs(30)),
                    ],
                )
                .await
                .expect("image request");
            let mut ended = false;
            while let Some(event) = stream.recv().await {
                if let talos_core::provider::ProviderInvocationEvent::Legacy(event) = event {
                    assert!(!matches!(event, AgentEvent::Error { .. }));
                    ended |= matches!(event, AgentEvent::TurnEnd { .. });
                }
            }
            assert!(ended);
            assert_eq!(serde_json::to_value(&messages).expect("history"), saved);
            let mut next = provider.stream(&messages).await.expect("next request");
            while next.recv().await.is_some() {}
            with_images.assert_async().await;
            without_images.assert_async().await;
        }
    }

    #[tokio::test]
    async fn ephemeral_expiry_and_unsupported_protocol_refuse_before_http() {
        let mut server = mockito::Server::new_async().await;
        let unexpected = server.mock("POST", "/").expect(0).create_async().await;
        let provider = fixture_provider(server.url());
        let image = ephemeral_fixture(b"\x89PNG\r\n\x1a\nprivate", Duration::from_millis(5));
        tokio::time::sleep(Duration::from_millis(10)).await;
        let (progress, _) = mpsc::unbounded_channel();
        assert!(
            provider
                .stream_with_ephemeral_images(
                    &[],
                    &[],
                    talos_core::tool::ToolProtocol::Native,
                    progress,
                    &[],
                    vec![image]
                )
                .await
                .is_err()
        );
        for protocol in [
            talos_core::tool::ToolProtocol::Auto,
            talos_core::tool::ToolProtocol::Native,
        ] {
            let (progress, _) = mpsc::unbounded_channel();
            let browser = if protocol == talos_core::tool::ToolProtocol::Native {
                vec!["browser".into()]
            } else {
                vec![]
            };
            assert!(
                provider
                    .stream_with_ephemeral_images(
                        &[],
                        &[],
                        protocol,
                        progress,
                        &browser,
                        vec![ephemeral_fixture(
                            b"\x89PNG\r\n\x1a\nprivate",
                            Duration::from_secs(30)
                        )]
                    )
                    .await
                    .is_err()
            );
        }
        unexpected.assert_async().await;
    }

    #[tokio::test]
    async fn ephemeral_deadline_bounds_headers_but_not_response_body() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        for early_headers in [false, true] {
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
                .await
                .expect("listener");
            let endpoint = format!("http://{}", listener.local_addr().expect("address"));
            let (seen_tx, seen_rx) = tokio::sync::oneshot::channel();
            let server = tokio::spawn(async move {
                let (mut socket, _) = listener.accept().await.expect("accept");
                let mut bytes = Vec::new();
                loop {
                    let mut buffer = [0; 4096];
                    let count = socket.read(&mut buffer).await.expect("read");
                    assert!(count > 0);
                    bytes.extend_from_slice(&buffer[..count]);
                    if bytes.windows(4).any(|part| part == b"\r\n\r\n") {
                        break;
                    }
                }
                let wire = format!(
                    "data: {}\n\n",
                    json!({"candidates":[{"content":{"parts":[{"text":"ok"}]},"finishReason":"STOP"}]})
                );
                if early_headers {
                    socket.write_all(format!("HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",wire.len()).as_bytes()).await.expect("headers");
                }
                let _ = seen_tx.send(());
                tokio::time::sleep(Duration::from_millis(500)).await;
                if early_headers {
                    socket.write_all(wire.as_bytes()).await.expect("body");
                }
            });
            let provider = fixture_provider(endpoint);
            let (progress, _) = mpsc::unbounded_channel();
            let result = tokio::time::timeout(
                Duration::from_secs(2),
                provider.stream_with_ephemeral_images(
                    &[Message::User {
                        content: "look".into(),
                    }],
                    &[],
                    talos_core::tool::ToolProtocol::Native,
                    progress,
                    &[],
                    vec![ephemeral_fixture(
                        b"\x89PNG\r\n\x1a\nprivate",
                        Duration::from_millis(250),
                    )],
                ),
            )
            .await
            .expect("bounded headers");
            tokio::time::timeout(Duration::from_secs(2), seen_rx)
                .await
                .expect("HTTP receipt deadline")
                .expect("HTTP reached");
            if early_headers {
                let mut stream = result.expect("headers within lifetime");
                let mut ended = false;
                tokio::time::timeout(Duration::from_secs(2), async {
                    while let Some(event) = stream.recv().await {
                        if let talos_core::provider::ProviderInvocationEvent::Legacy(event) = event
                        {
                            assert!(!matches!(event, AgentEvent::Error { .. }));
                            ended |= matches!(event, AgentEvent::TurnEnd { .. });
                        }
                    }
                })
                .await
                .expect("body deadline");
                assert!(
                    ended,
                    "image expiry must not terminate an admitted response"
                );
            } else {
                assert!(
                    matches!(result,Err(ProviderError::InvalidResponse(message)) if message.contains("ephemeral image expired"))
                );
            }
            server.abort();
            let _ = server.await;
        }
    }

    #[tokio::test]
    async fn ephemeral_expiry_cancels_vertex_token_without_generation_dispatch() {
        use tokio::io::AsyncReadExt;
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("listener");
        let token_endpoint = format!("http://{}", listener.local_addr().expect("address"));
        let (seen_tx, seen_rx) = tokio::sync::oneshot::channel();
        let token_server = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.expect("accept token");
            let mut buffer = [0; 4096];
            assert!(socket.read(&mut buffer).await.expect("token request") > 0);
            let _ = seen_tx.send(());
            // A cancelled caller must drop the in-flight token exchange.
            loop {
                match socket.read(&mut buffer).await {
                    Ok(0) | Err(_) => break,
                    Ok(_) => continue,
                }
            }
        });
        let source = crate::gemini_auth::VertexTokenSource::from_bytes(
            br#"{"type":"authorized_user","client_id":"fixture-client","client_secret":"fixture-secret","refresh_token":"fixture-refresh"}"#
        ).expect("credentials").with_test_endpoint(token_endpoint);
        let mut generation_server = mockito::Server::new_async().await;
        let never = generation_server
            .mock("POST", "/")
            .expect(0)
            .create_async()
            .await;
        let transport = GeminiTransport::ai_studio("model", "key", true)
            .expect("transport")
            .with_test_endpoint(generation_server.url())
            .with_test_vertex_source(source);
        let provider = GeminiProvider::new(
            transport,
            "google-vertex".into(),
            "model".into(),
            None,
            Default::default(),
        )
        .expect("provider");
        let (progress, _) = mpsc::unbounded_channel();
        let result = tokio::time::timeout(
            Duration::from_secs(2),
            provider.stream_with_ephemeral_images(
                &[Message::User {
                    content: "look".into(),
                }],
                &[],
                talos_core::tool::ToolProtocol::Native,
                progress,
                &[],
                vec![ephemeral_fixture(
                    b"\x89PNG\r\n\x1a\nprivate",
                    Duration::from_millis(250),
                )],
            ),
        )
        .await
        .expect("bounded credentials");
        assert!(
            matches!(result,Err(ProviderError::InvalidResponse(message)) if message.contains("ephemeral image expired"))
        );
        tokio::time::timeout(Duration::from_secs(2), seen_rx)
            .await
            .expect("token receipt deadline")
            .expect("token exchange reached");
        tokio::time::timeout(Duration::from_secs(2), token_server)
            .await
            .expect("token request cancelled")
            .expect("server");
        never.assert_async().await;
    }

    async fn assert_single_use_image(vertex: bool, status: usize) {
        let mut server = mockito::Server::new_async().await;
        let mut tokens = mockito::Server::new_async().await;
        let grant = tokens
            .mock("POST", "/")
            .with_body(r#"{"access_token":"one","token_type":"Bearer","expires_in":3600}"#)
            .expect(usize::from(vertex))
            .create_async()
            .await;
        let rejected = server
            .mock("POST", "/")
            .with_status(status)
            .with_header("www-authenticate", r#"Bearer error="invalid_token""#)
            .expect(1)
            .create_async()
            .await;
        let mut provider = if vertex {
            vertex_fixture(&server.url(), &tokens.url(), 2)
        } else {
            fixture_provider(server.url())
        };
        provider.timeout.backoff_base_ms = 1;
        provider.timeout.backoff_max_ms = 1;
        provider.timeout.max_attempts = 2;
        let (progress, mut events) = mpsc::unbounded_channel();
        let result = provider
            .stream_with_ephemeral_images(
                &[Message::User {
                    content: "look".into(),
                }],
                &[],
                ToolProtocol::Native,
                progress,
                &[],
                vec![ephemeral_fixture(
                    b"\x89PNG\r\n\x1a\nprivate",
                    Duration::from_secs(30),
                )],
            )
            .await;
        rejected.assert_async().await;
        grant.assert_async().await;
        match status {
            401 => assert!(matches!(
                result,
                Err(ProviderError::AuthenticationFailed(_))
            )),
            429 => assert!(matches!(result, Err(ProviderError::RateLimited(_)))),
            _ => assert!(matches!(result, Err(ProviderError::ServerError(_)))),
        }
        assert!(matches!(
            events.recv().await,
            Some(ProviderProgress::InitialDispatch {
                attempt: 0,
                max_attempts: 0
            })
        ));
        assert!(events.recv().await.is_none());
    }

    #[tokio::test]
    async fn vertex_withdrawal_during_exchange_blocks_image_dispatch() {
        use std::sync::{
            Arc,
            atomic::{AtomicBool, Ordering},
        };
        struct Grant(AtomicBool);
        #[async_trait::async_trait]
        impl talos_core::provider::ImageDisclosure for Grant {
            fn live(&self) -> bool {
                self.0.load(Ordering::Acquire)
            }
            async fn withdrawn(&self) {
                std::future::pending::<()>().await
            }
        }
        let grant = Arc::new(Grant(true.into()));
        let observed = grant.clone();
        let mut tokens = mockito::Server::new_async().await;
        let token = tokens
            .mock("POST", "/")
            .match_request(move |_| {
                observed.0.store(false, Ordering::Release);
                true
            })
            .with_body(r#"{"access_token":"fixture","token_type":"Bearer","expires_in":3600}"#)
            .expect(1)
            .create_async()
            .await;
        let mut server = mockito::Server::new_async().await;
        let never = server.mock("POST", "/").expect(0).create_async().await;
        let provider = vertex_fixture(&server.url(), &tokens.url(), 2);
        let (progress, _) = mpsc::unbounded_channel();
        let result = provider
            .stream_with_ephemeral_images(
                &[Message::User {
                    content: "look".into(),
                }],
                &[],
                ToolProtocol::Native,
                progress,
                &[],
                vec![
                    ephemeral_fixture(b"\x89PNG\r\n\x1a\nprivate", Duration::from_secs(30))
                        .restrict(grant),
                ],
            )
            .await;
        assert!(matches!(result, Err(ProviderError::InvalidResponse(_))));
        token.assert_async().await;
        never.assert_async().await;
    }

    #[tokio::test]
    async fn ephemeral_single_use_vertex_invalid_token() {
        assert_single_use_image(true, 401).await;
    }

    #[tokio::test]
    async fn ephemeral_single_use_vertex_transient() {
        for status in [503, 429] {
            assert_single_use_image(true, status).await;
        }
    }

    #[tokio::test]
    async fn ephemeral_single_use_studio_transient() {
        assert_single_use_image(false, 503).await;
    }

    #[tokio::test]
    async fn isolated_decision_caps_output_without_mutating_conversation_settings() {
        use talos_core::provider::DecisionRequestLimits;
        for (model, decision_budget) in [
            ("gemini-2.5-flash", 0),
            ("gemini-2.5-pro", 128),
            ("gemini-2.5-flash-lite", 0),
        ] {
            let mut server = mockito::Server::new_async().await;
            let wire = format!(
                "data: {}\n\n",
                json!({"candidates":[{"content":{"parts":[{"text":"private-decision-thought","thought":true,"thoughtSignature":"private-decision-signature"},{"text":"yes"}]},"finishReason":"STOP"}]})
            );
            let decision = server
                .mock("POST", "/")
                .match_body(mockito::Matcher::PartialJson(
                    json!({"generationConfig":{"maxOutputTokens":17}}),
                ))
                .match_request(move |request| {
                    let body: serde_json::Value =
                        serde_json::from_slice(request.body().expect("body")).expect("JSON");
                    body.get("tools").is_none()
                        && body["generationConfig"]["thinkingConfig"]
                            == json!({"includeThoughts":false,"thinkingBudget":decision_budget})
                })
                .with_body(wire.clone())
                .create_async()
                .await;
            let conversation = server
            .mock("POST", "/")
            .match_body(mockito::Matcher::PartialJson(
                json!({"generationConfig":{"maxOutputTokens":100,"thinkingConfig":{"thinkingBudget":1024,"includeThoughts":true}}}),
            ))
            .with_body(wire)
            .create_async()
            .await;
            let transport = GeminiTransport::ai_studio(model, "key", true)
                .expect("transport")
                .with_test_endpoint(server.url());
            let provider = GeminiProvider::new(
                transport,
                "google".into(),
                model.into(),
                Some(100),
                Default::default(),
            )
            .expect("provider")
            .with_reasoning(Some(&talos_config::ReasoningOptions {
                budget_tokens: Some(1024),
                ..Default::default()
            }))
            .expect("conversation reasoning");
            let messages = [Message::User {
                content: "decide".into(),
            }];
            let mut events = provider
                .stream_auto_review(
                    &messages,
                    DecisionRequestLimits {
                        max_output_tokens: 17,
                        max_retries: 0,
                    },
                )
                .await
                .expect("decision");
            let mut ended = false;
            while let Some(event) = events.recv().await {
                assert!(!matches!(
                    event,
                    AgentEvent::ToolCall { .. }
                        | AgentEvent::ReasoningComplete { .. }
                        | AgentEvent::ThinkingDelta { .. }
                        | AgentEvent::Error { .. }
                ));
                ended |= matches!(event, AgentEvent::TurnEnd { .. });
            }
            assert!(ended);
            let mut events = provider.stream(&messages).await.expect("conversation");
            while events.recv().await.is_some() {}
            decision.assert_async().await;
            conversation.assert_async().await;
        }
    }

    #[tokio::test]
    async fn confirmed_effort_profiles_reach_native_http_without_budget_fields() {
        use talos_config::{ReasoningEffort, ReasoningOptions};
        for (model, options, level) in [
            (
                "gemini-3.8-flash",
                ReasoningOptions {
                    effort: Some(ReasoningEffort::High),
                    ..Default::default()
                },
                "high",
            ),
            ("gemini-4-argon", ReasoningOptions::default(), "medium"),
        ] {
            let mut server = mockito::Server::new_async().await;
            let decision=server.mock("POST","/")
                .match_body(mockito::Matcher::PartialJson(json!({"generationConfig":{
                    "maxOutputTokens":17,"thinkingConfig":{"includeThoughts":false,"thinkingLevel":"low"}
                }})))
                .with_body(format!("data: {}\n\n",json!({"candidates":[{"content":{"parts":[{"text":"yes"}]},"finishReason":"STOP"}]})))
                .expect(1).create_async().await;
            let request = server.mock("POST","/")
                .match_body(mockito::Matcher::PartialJson(json!({"generationConfig":{
                    "maxOutputTokens":64,"thinkingConfig":{"includeThoughts":true,"thinkingLevel":level}
                }})))
                .match_request(|request| {
                    let body:serde_json::Value=serde_json::from_slice(request.body().expect("body")).expect("JSON");
                    body["generationConfig"]["thinkingConfig"].get("thinkingBudget").is_none()
                })
                .with_body(format!("data: {}\n\n",json!({"candidates":[{"content":{"parts":[{"text":"ok"}]},"finishReason":"STOP"}]})))
                .expect(1).create_async().await;
            let transport = GeminiTransport::ai_studio(model, "key", true)
                .expect("transport")
                .with_test_endpoint(server.url());
            let provider = GeminiProvider::new(
                transport,
                "google".into(),
                model.into(),
                Some(64),
                Default::default(),
            )
            .expect("provider")
            .with_reasoning(Some(&options))
            .expect("confirmed reasoning");
            let mut isolated = provider
                .stream_decision(
                    &[Message::User {
                        content: "decide".into(),
                    }],
                    talos_core::provider::DecisionRequestLimits {
                        max_output_tokens: 17,
                        max_retries: 0,
                    },
                )
                .await
                .expect("isolated level");
            let mut decision_ended = false;
            while let Some(event) = isolated.recv().await {
                assert!(!matches!(
                    event,
                    AgentEvent::Error { .. }
                        | AgentEvent::ThinkingDelta { .. }
                        | AgentEvent::ReasoningComplete { .. }
                ));
                decision_ended |= matches!(event, AgentEvent::TurnEnd { .. });
            }
            assert!(decision_ended);
            let mut stream = provider
                .stream(&[Message::User {
                    content: "hello".into(),
                }])
                .await
                .expect("dispatch");
            let mut ended = false;
            while let Some(event) = stream.recv().await {
                assert!(!matches!(event, AgentEvent::Error { .. }));
                ended |= matches!(event, AgentEvent::TurnEnd { .. });
            }
            assert!(ended);
            decision.assert_async().await;
            request.assert_async().await;
        }
    }

    #[tokio::test]
    async fn disabled_reasoning_capability_suppresses_normal_and_decision_controls() {
        let mut server = mockito::Server::new_async().await;
        let request = server
            .mock("POST", "/")
            .match_request(|request| {
                let body: serde_json::Value =
                    serde_json::from_slice(request.body().expect("body")).expect("JSON");
                body["generationConfig"].get("thinkingConfig").is_none()
            })
            .with_body(format!(
                "data: {}\n\n",
                json!({"candidates":[{"content":{"parts":[{"text":"ok"}]},"finishReason":"STOP"}]})
            ))
            .expect(2)
            .create_async()
            .await;
        let transport = GeminiTransport::ai_studio("gemini-2.5-flash", "key", true)
            .expect("transport")
            .with_test_endpoint(server.url());
        let provider = GeminiProvider::new(
            transport,
            "google".into(),
            "gemini-2.5-flash".into(),
            Some(100),
            Default::default(),
        )
        .expect("provider")
        .with_reasoning(Some(&talos_config::ReasoningOptions {
            budget_tokens: Some(1024),
            ..Default::default()
        }))
        .expect("options")
        .with_reasoning_disabled(true)
        .with_reasoning(Some(&talos_config::ReasoningOptions {
            budget_tokens: Some(2048),
            ..Default::default()
        }))
        .expect("reapplying options must not override disabled capability");
        let messages = [Message::User {
            content: "hello".into(),
        }];
        let mut decision = provider
            .stream_auto_review(
                &messages,
                talos_core::provider::DecisionRequestLimits {
                    max_output_tokens: 17,
                    max_retries: 0,
                },
            )
            .await
            .expect("decision");
        while let Some(event) = decision.recv().await {
            assert!(!matches!(event, AgentEvent::Error { .. }));
        }
        let mut normal = provider.stream(&messages).await.expect("normal");
        while let Some(event) = normal.recv().await {
            assert!(!matches!(event, AgentEvent::Error { .. }));
        }
        request.assert_async().await;
    }

    #[tokio::test]
    async fn isolated_decision_refuses_tools_and_respects_zero_retries() {
        use talos_core::provider::DecisionRequestLimits;
        let mut server = mockito::Server::new_async().await;
        let wire = format!(
            "data: {}\n\n",
            json!({"candidates":[{"content":{"parts":[{"functionCall":{"name":"write","args":{}}}]},"finishReason":"STOP"}]})
        );
        let malicious = server
            .mock("POST", "/")
            .with_body(wire)
            .expect(1)
            .create_async()
            .await;
        let transport = GeminiTransport::ai_studio("model", "key", true)
            .expect("transport")
            .with_test_endpoint(server.url());
        let provider = GeminiProvider::new(
            transport,
            "google".into(),
            "model".into(),
            None,
            Default::default(),
        )
        .expect("provider");
        let messages = [Message::User {
            content: "decide".into(),
        }];
        let limits = DecisionRequestLimits {
            max_output_tokens: 17,
            max_retries: 0,
        };
        let mut events = provider
            .stream_decision(&messages, limits)
            .await
            .expect("decision");
        let mut failed = false;
        while let Some(event) = events.recv().await {
            assert!(!matches!(
                event,
                AgentEvent::ToolCall { .. }
                    | AgentEvent::TurnEnd { .. }
                    | AgentEvent::ReasoningComplete { .. }
            ));
            failed |= matches!(event, AgentEvent::Error { .. });
        }
        assert!(failed);
        malicious.assert_async().await;
        malicious.remove_async().await;
        let limited = server
            .mock("POST", "/")
            .with_status(429)
            .expect(1)
            .create_async()
            .await;
        assert!(matches!(
            provider.stream_decision(&messages, limits).await,
            Err(ProviderError::RateLimited(_))
        ));
        limited.assert_async().await;
        assert!(
            provider
                .stream_decision(
                    &[Message::Assistant {
                        content: "history".into(),
                        tool_calls: vec![],
                        reasoning: None
                    }],
                    limits
                )
                .await
                .is_err()
        );
    }

    fn lazy_vertex() -> GeminiProvider {
        GeminiProvider::vertex(
            "project".into(),
            "global".into(),
            false,
            "google-vertex".into(),
            "model".into(),
            None,
            Default::default(),
        )
        .expect("lazy profile")
    }

    #[tokio::test]
    async fn vertex_shutdown_timeout_during_discovery_stays_closed_and_can_be_retried() {
        let provider = lazy_vertex();
        let owner = provider.shutdown_handle().expect("owner");
        let profile = provider.vertex.as_ref().expect("profile");
        let mut discovery = Box::pin(profile.transport.get_or_init(std::future::pending));
        tokio::select! {
            biased;
            _=&mut discovery=>panic!("discovery must be parked"),
            ()=std::future::ready(())=>{}
        }
        assert!(owner.shutdown(Instant::now()).await.is_err());
        let messages = [Message::User {
            content: "hello".into(),
        }];
        assert!(matches!(
            provider.clone().stream(&messages).await,
            Err(ProviderError::AuthenticationFailed(_))
        ));
        drop(discovery);
        owner
            .shutdown(Instant::now() + Duration::from_secs(2))
            .await
            .expect("retry shutdown");
        assert!(matches!(profile.transport.get(), Some(None)));
    }

    #[tokio::test]
    async fn vertex_shutdown_joins_active_refresh_before_success() {
        use tokio::io::AsyncReadExt;
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("listener");
        let token = format!("http://{}", listener.local_addr().expect("addr"));
        let mut server = mockito::Server::new_async().await;
        let never = server.mock("POST", "/").expect(0).create_async().await;
        let provider = lazy_vertex();
        let owner = provider.shutdown_handle().expect("owner");
        let profile = provider.vertex.as_ref().expect("profile");
        let fixture = vertex_fixture(&server.url(), &token, 2);
        assert!(profile.transport.set(fixture.transport).is_ok());
        let messages = [Message::User {
            content: "hello".into(),
        }];
        tokio::time::timeout(Duration::from_secs(5), async {
            let mut call = Box::pin(provider.stream(&messages));
            let (mut socket, _) = tokio::select! {
                _=&mut call=>panic!("ended before acquisition"),
                result=listener.accept()=>result.expect("token request"),
            };
            let mut buffer = [0; 4096];
            assert!(socket.read(&mut buffer).await.expect("read") > 0);
            // Keep the borrower parked. Owner shutdown itself must cancel and join.
            owner
                .shutdown(Instant::now() + Duration::from_secs(3))
                .await
                .expect("join");
            while let Ok(n) = socket.read(&mut buffer).await {
                if n == 0 {
                    break;
                }
            }
            assert!(matches!(
                call.await,
                Err(ProviderError::AuthenticationFailed(_))
            ));
            assert!(matches!(
                provider.clone().stream(&messages).await,
                Err(ProviderError::AuthenticationFailed(_))
            ));
            never.assert_async().await;
        })
        .await
        .expect("bounded shutdown");
    }

    fn vertex_fixture(server: &str, token: &str, retries: u32) -> GeminiProvider {
        let source = crate::gemini_auth::VertexTokenSource::from_bytes(
            br#"{"type":"authorized_user","client_id":"client","client_secret":"secret","refresh_token":"refresh"}"#
        ).expect("credentials").with_test_endpoint(token.to_owned());
        let transport = GeminiTransport::ai_studio("model", "key", true)
            .expect("transport")
            .with_test_endpoint(server.to_owned())
            .with_test_vertex_source(source);
        GeminiProvider::new(
            transport,
            "google-vertex".into(),
            "model".into(),
            None,
            ProviderTimeoutConfig {
                max_attempts: retries,
                backoff_base_ms: 1,
                backoff_max_ms: 1,
                ..Default::default()
            },
        )
        .expect("provider")
    }

    #[tokio::test]
    async fn vertex_recovery_consumes_one_shared_retry_and_streams_replacement() {
        for (first, second, budget, rotate) in [
            (401, 200, 1, true),
            (401, 401, 3, true),
            (401, 503, 1, true),
            (403, 200, 2, false),
            (401, 200, 0, false),
        ] {
            let mut tokens = mockito::Server::new_async().await;
            let mut server = mockito::Server::new_async().await;
            let initial = tokens
                .mock("POST", "/")
                .with_body(r#"{"access_token":"first","token_type":"Bearer","expires_in":3600}"#)
                .expect(1)
                .create_async()
                .await;
            let next = tokens
                .mock("POST", "/")
                .with_body(r#"{"access_token":"second","token_type":"Bearer","expires_in":3600}"#)
                .expect(usize::from(rotate))
                .create_async()
                .await;
            let rejected = server
                .mock("POST", "/")
                .match_header("authorization", "Bearer first")
                .with_status(first)
                .with_header("www-authenticate", r#"Bearer error="invalid_token""#)
                .expect(1)
                .create_async()
                .await;
            let replacement=server.mock("POST","/").match_header("authorization","Bearer second").with_status(second)
                .with_header("www-authenticate",r#"Bearer error="invalid_token""#)
                .with_body("data: {\"candidates\":[{\"content\":{\"parts\":[{\"text\":\"ok\"}]},\"finishReason\":\"STOP\"}]}\n\n")
                .expect(usize::from(rotate)).create_async().await;
            let provider = vertex_fixture(&server.url(), &tokens.url(), budget);
            let result = provider
                .stream(&[Message::User {
                    content: "hello".into(),
                }])
                .await;
            if rotate && second == 200 {
                let mut stream = result.expect("recovered");
                let mut ended = false;
                while let Some(event) = stream.recv().await {
                    assert!(!matches!(event, AgentEvent::Error { .. }));
                    ended |= matches!(event, AgentEvent::TurnEnd { .. });
                }
                assert!(ended);
            } else if second == 503 {
                assert!(matches!(result, Err(ProviderError::ServerError(_))));
            } else {
                assert!(matches!(
                    result,
                    Err(ProviderError::AuthenticationFailed(_))
                ));
            }
            for mock in [initial, next, rejected, replacement] {
                mock.assert_async().await;
            }
        }
    }

    #[tokio::test]
    async fn vertex_dropping_one_waiter_keeps_other_file_request_alive() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("listener");
        let token = format!("http://{}", listener.local_addr().expect("addr"));
        let mut server = mockito::Server::new_async().await;
        let sent = server
            .mock("POST", "/")
            .match_header("authorization", "Bearer shared")
            .with_status(403)
            .expect(1)
            .create_async()
            .await;
        let provider = vertex_fixture(&server.url(), &token, 0);
        let clone = provider.clone();
        let messages = [Message::User {
            content: "hello".into(),
        }];
        tokio::time::timeout(Duration::from_secs(5), async {
            let mut first = Box::pin(provider.stream(&messages));
            let (mut socket, _) = tokio::select! {
                _=&mut first=>panic!("early completion"),
                accepted=listener.accept()=>accepted.expect("accept"),
            };
            let mut bytes = Vec::new();
            while !bytes.windows(4).any(|w| w == b"\r\n\r\n") {
                assert!(bytes.len() < 8192);
                assert!(socket.read_buf(&mut bytes).await.expect("read") > 0);
            }
            let mut other = Box::pin(clone.stream(&messages));
            tokio::select! {
                biased;
                _=&mut other=>panic!("second request failed before grant"),
                ()=std::future::ready(())=>{}
            }
            drop(first);
            let body = r#"{"access_token":"shared","token_type":"Bearer","expires_in":3600}"#;
            let wire = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            socket.write_all(wire.as_bytes()).await.expect("reply");
            assert!(matches!(
                other.await,
                Err(ProviderError::AuthenticationFailed(_))
            ));
            sent.assert_async().await;
        })
        .await
        .expect("shared refresh");
    }

    #[tokio::test]
    async fn rate_limit_retries_are_bounded_and_report_progress() {
        let mut server = mockito::Server::new_async().await;
        let request = server
            .mock("POST", "/")
            .with_status(429)
            .expect(2)
            .create_async()
            .await;
        let transport = GeminiTransport::ai_studio("model", "key", true)
            .expect("transport")
            .with_test_endpoint(server.url());
        let config = ProviderTimeoutConfig {
            max_attempts: 1,
            backoff_base_ms: 1,
            backoff_max_ms: 1,
            ..ProviderTimeoutConfig::default()
        };
        let provider =
            GeminiProvider::new(transport, "google".into(), "model".into(), None, config)
                .expect("provider");
        let (tx, mut rx) = mpsc::unbounded_channel();
        let result = provider
            .stream_with_tools_and_progress(
                &[Message::User {
                    content: "hello".into(),
                }],
                &[],
                tx,
            )
            .await;
        assert!(matches!(result, Err(ProviderError::RateLimited(_))));
        assert!(matches!(
            rx.recv().await,
            Some(ProviderProgress::InitialDispatch { attempt: 0, .. })
        ));
        assert!(matches!(
            rx.recv().await,
            Some(ProviderProgress::ScheduledBackoff { attempt: 1, .. })
        ));
        assert!(matches!(
            rx.recv().await,
            Some(ProviderProgress::RetryDispatch { attempt: 1, .. })
        ));
        assert!(rx.recv().await.is_none());
        request.assert_async().await;
    }

    #[test]
    fn rejects_nonstreaming_or_mismatched_transport_before_dispatch() {
        for (stream, model) in [(false, "model"), (true, "other")] {
            let transport = GeminiTransport::ai_studio("model", "key", stream).expect("transport");
            assert!(
                GeminiProvider::new(
                    transport,
                    "google".into(),
                    model.into(),
                    None,
                    ProviderTimeoutConfig::default()
                )
                .is_err()
            );
        }
    }

    #[tokio::test]
    async fn stalled_consumer_does_not_release_tools_after_deadline() {
        let mut server = mockito::Server::new_async().await;
        let mut parts = (0..100).map(|_| json!({"text":"x"})).collect::<Vec<_>>();
        parts.push(json!({"functionCall":{"name":"lookup","args":{}}}));
        let wire = format!(
            "data: {}\n\n",
            json!({"candidates":[{"content":{"parts":parts},"finishReason":"STOP"}]})
        );
        let request = server
            .mock("POST", "/")
            .with_body(wire)
            .create_async()
            .await;
        let transport = GeminiTransport::ai_studio("model", "key", true)
            .expect("transport")
            .with_test_endpoint(server.url());
        let timeout = ProviderTimeoutConfig {
            dispatch_timeout_secs: 1,
            ..ProviderTimeoutConfig::default()
        };
        let provider =
            GeminiProvider::new(transport, "google".into(), "model".into(), None, timeout)
                .expect("identity");
        let mut events = provider
            .stream(&[Message::User {
                content: "hello".into(),
            }])
            .await
            .expect("stream");
        tokio::time::sleep(Duration::from_millis(1100)).await;
        let drain = async {
            while let Some(event) = events.recv().await {
                assert!(!matches!(
                    event,
                    AgentEvent::ToolCall { .. }
                        | AgentEvent::TurnEnd { .. }
                        | AgentEvent::ReasoningComplete { .. }
                ));
            }
        };
        tokio::time::timeout(Duration::from_secs(1), drain)
            .await
            .expect("sender closed at deadline");
        request.assert_async().await;
    }

    #[tokio::test]
    async fn language_model_composes_real_http_signed_tools_and_terminal_usage() {
        let mut server = mockito::Server::new_async().await;
        let wire = format!(
            "data: {}\n\n",
            json!({"candidates":[{"content":{"parts":[
            {"functionCall":{"name":"lookup","args":{"q":1}},"thoughtSignature":"fixture-signature"}]},"finishReason":"STOP"}],
            "usageMetadata":{"promptTokenCount":7,"candidatesTokenCount":2}})
        );
        let request = server
            .mock("POST", "/")
            .match_header("x-goog-api-key", "fixture-key")
            .match_body(mockito::Matcher::PartialJson(
                json!({"contents":[{"role":"user","parts":[{"text":"hello"}]}]}),
            ))
            .with_body(wire)
            .create_async()
            .await;
        let transport = GeminiTransport::ai_studio("model", "fixture-key", true)
            .expect("transport")
            .with_test_endpoint(server.url());
        let provider = GeminiProvider::new(
            transport,
            "google".into(),
            "model".into(),
            Some(100),
            ProviderTimeoutConfig::default(),
        )
        .expect("provider identity");
        let mut events = provider
            .stream_with_tools(
                &[Message::User {
                    content: "hello".into(),
                }],
                &[ToolDefinition {
                    name: "lookup".into(),
                    description: "lookup".into(),
                    parameters: json!({"type":"object"}),
                }],
            )
            .await
            .expect("stream");
        let mut saw_replay = false;
        let mut saw_call = false;
        let mut saw_end = false;
        while let Some(event) = events.recv().await {
            match event {
                AgentEvent::ReasoningComplete { blocks } => {
                    assert!(!format!("{blocks:?}").contains("fixture-signature"));
                    saw_replay = true;
                }
                AgentEvent::ToolCall { call, .. } => {
                    assert!(saw_replay);
                    assert_eq!(call.name, "lookup");
                    saw_call = true;
                }
                AgentEvent::TurnEnd { usage, .. } => {
                    assert!(saw_call);
                    assert_eq!(usage.input_tokens, 7);
                    saw_end = true;
                }
                AgentEvent::Error { message } => panic!("unexpected error: {message}"),
                _ => {}
            }
        }
        assert!(saw_end);
        request.assert_async().await;
    }
}
