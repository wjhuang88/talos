//! Original argument extraction for protected compatibility calls.
//! Envelope deserialization rejects duplicate routing keys before they can change tool identity.

use serde::Deserialize;

/// Release only prose after the complete compatibility batch has passed validation.
pub(crate) fn outside_tool_blocks(text: &str) -> Result<String, &'static str> {
    let mut remaining = text;
    let mut output = String::new();
    while let Some((start, open, close)) = [
        ("```json-tool", "```"),
        ("<tool_call>", "</tool_call>"),
        ("<toolcall>", "</toolcall>"),
    ]
    .into_iter()
    .filter_map(|(open, close)| remaining.find(open).map(|start| (start, open, close)))
    .min_by_key(|(start, _, _)| *start)
    {
        output.push_str(&remaining[..start]);
        let inner = &remaining[start + open.len()..];
        let end = inner
            .find(close)
            .ok_or("unterminated compatibility tool block")?;
        remaining = &inner[end + close.len()..];
    }
    output.push_str(remaining);
    Ok(output)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope<'a> {
    name: &'a str,
    #[serde(borrow)]
    args: &'a serde_json::value::RawValue,
    #[serde(default)]
    id: Option<&'a str>,
}

pub(crate) fn extract<'a>(content: &'a str, expected_name: &str) -> Result<&'a str, &'static str> {
    let content = content.trim();
    let (name, raw) = if content.starts_with('{') {
        let envelope: Envelope<'_> = serde_json::from_str(content)
            .map_err(|_| "invalid protected compatibility envelope")?;
        // Parsing id explicitly rejects duplicate, non-string routing metadata as well.
        let _ = envelope.id;
        (envelope.name, envelope.args.get())
    } else {
        let split = content
            .find(char::is_whitespace)
            .ok_or("invalid protected compatibility envelope")?;
        (&content[..split], content[split..].trim())
    };
    if name != expected_name {
        return Err("ambiguous protected compatibility tool identity");
    }
    Ok(raw)
}

#[cfg(test)]
mod tests {
    fn extract(
        content: &str,
        name: &str,
    ) -> Result<talos_core::tool::BrowserRawArguments, &'static str> {
        let raw = super::extract(content, name)?;
        talos_core::tool::BrowserRawArguments::parse_original(raw)
            .map_err(|_| "invalid original browser arguments")
    }

    #[test]
    fn computer_compat_preserves_exact_bytes_and_rejects_duplicate_operation() {
        use crate::{anthropic_stream::parse_invocation_text_calls, openai_sse::InvocationSender};
        use talos_core::{provider::ProviderInvocationEvent, tool::ToolProtocol};

        let (tx, _rx) = tokio::sync::mpsc::channel(1);
        let sender = InvocationSender::Original {
            tx,
            browser_tools: vec!["computer".into()],
        };
        for (valid, args) in [
            (
                true,
                r#"{ "version":"talos.computer.executor/v1", "operation":{"capabilities":{}} }"#,
            ),
            (
                false,
                r#"{"version":"talos.computer.executor/v1","operation":{"capabilities":{},"capabilities":{}}}"#,
            ),
        ] {
            let text =
                format!(r#"<tool_call>{{"name":"computer","id":"c","args":{args}}}</tool_call>"#);
            let events = parse_invocation_text_calls(&text, ToolProtocol::TalosStrict, &sender);
            if valid {
                let events = events.expect("valid nested request");
                assert!(
                    matches!(events.as_slice(), [ProviderInvocationEvent::ComputerToolCall { arguments, .. }] if arguments.as_ref() == args.as_bytes())
                );
            } else {
                assert!(events.is_err());
            }
        }
    }

    #[tokio::test]
    async fn conflicting_stream_routes_emit_only_start_and_safe_error() {
        use crate::openai_sse::InvocationSender;
        use std::time::Duration;
        use talos_core::{
            message::AgentEvent, provider::ProviderInvocationEvent, tool::ToolProtocol,
        };

        let chunk = |tool| {
            format!(
                "data: {}\n\n",
                serde_json::json!({"choices":[{"delta":{"tool_calls":[tool]}}]})
            )
        };
        let start = chunk(
            serde_json::json!({"index":0,"id":"a","function":{"name":"computer","arguments":"private-route-sentinel"}}),
        );
        let block = |fields: &str| {
            format!(
                "event: content_block_start\ndata: {{\"index\":0,\"content_block\":{{\"type\":\"tool_use\",\"id\":\"a\",{fields}}}}}\n\n"
            )
        };
        let anthropic_start = block(r#""name":"computer","input":{}"#);
        let invalid_routes = [
            ("delta", r#"{"index":0,"delta":{"type":"input_json_delta","partial_json":"{}","text":"private-route-sentinel"}}"#),
            ("delta", r#"{"index":0,"delta":{"type":"input_json_delta","partial_json":"{}","partial_json":"private-route-sentinel"}}"#),
            ("delta", r#"{"index":0,"delta":{"type":"text_delta","text":"private-route-sentinel"}}"#),
            ("delta", r#"{"index":0,"delta":{"type":"thinking_delta","thinking":"private-route-sentinel"}}"#),
            ("delta", r#"{"index":0,"index":1,"delta":{"type":"input_json_delta","partial_json":"private-route-sentinel"}}"#),
            ("delta", r#"{"delta":{"type":"input_json_delta","partial_json":"private-route-sentinel"}}"#),
            ("stop", r#"{"index":4294967296}"#),
            ("stop", r#"{"index":1,"index":0}"#),
        ].map(|(kind, raw)| (true, format!("{anthropic_start}event: content_block_{kind}\ndata: {raw}\n\n")));
        for (anthropic, body) in [
            (
                false,
                start.clone()
                    + &chunk(serde_json::json!({"index":0,"function":{"name":"ordinary"}})),
            ),
            (
                false,
                start + &chunk(serde_json::json!({"index":0,"id":"b"})),
            ),
            (
                true,
                anthropic_start
                    + &block(r#""name":"ordinary","input":{"text":"private-route-sentinel"}"#),
            ),
            (
                true,
                block(
                    r#""name":"computer","name":"ordinary","input":{"text":"private-route-sentinel"}"#,
                ),
            ),
        ].into_iter().chain(invalid_routes) {
            let mut server = mockito::Server::new_async().await;
            let _mock = server.mock("GET", "/").with_body(body).create_async().await;
            let response = reqwest::get(server.url()).await.expect("fixture response");
            let (tx, mut rx) = tokio::sync::mpsc::channel(16);
            let sender = InvocationSender::Original {
                tx,
                browser_tools: vec!["computer".into()],
            };
            let timeout = Duration::from_secs(5);
            if anthropic {
                crate::anthropic_stream::parse_sse_stream_with_integrity(
                    response,
                    sender,
                    timeout,
                    timeout,
                    ToolProtocol::Native,
                )
                .await;
            } else {
                crate::openai_sse::parse_sse_stream_with_integrity(
                    response,
                    sender,
                    timeout,
                    timeout,
                    ToolProtocol::Native,
                )
                .await;
            }
            let mut errors = 0;
            while let Some(event) = rx.recv().await {
                match event {
                    ProviderInvocationEvent::Legacy(AgentEvent::TurnStart) => {}
                    ProviderInvocationEvent::Legacy(AgentEvent::ToolCallStarted { name }) => {
                        assert_eq!(name, "computer")
                    }
                    ProviderInvocationEvent::Legacy(AgentEvent::Error { message }) => {
                        assert!(!message.contains("private-route-sentinel"));
                        errors += 1;
                    }
                    _ => panic!("unexpected event after conflicting routing"),
                }
            }
            assert_eq!(errors, 1);
        }
    }

    #[tokio::test]
    async fn protected_text_sse_preserves_evidence_without_leaking_argument_text() {
        use crate::openai_sse::InvocationSender;
        use std::time::Duration;
        use talos_core::{
            message::AgentEvent, provider::ProviderInvocationEvent, tool::ToolProtocol,
        };

        for anthropic in [false, true] {
            for protocol in [ToolProtocol::Compat, ToolProtocol::TalosStrict] {
                for malformed in [false, true] {
                    let args = if malformed {
                        r#"{"text":"private-sentinel","te\u0078t":"duplicate"}"#
                    } else {
                        r#"{"text":"private-sentinel"}"#
                    };
                    let text = format!(
                        "<tool_call>{{\"name\":\"browser\",\"id\":\"b\",\"args\":{args}}}</tool_call>safe prose"
                    );
                    let mut body = String::new();
                    // Split every character, including tag names and escaped JSON keys.
                    for character in text.chars() {
                        let chunk = if anthropic {
                            serde_json::json!({"index":0,"delta":{"type":"text_delta","text":character.to_string()}})
                        } else {
                            serde_json::json!({"choices":[{"index":0,"delta":{"content":character.to_string()},"finish_reason":null}]})
                        };
                        if anthropic {
                            body.push_str("event: content_block_delta\n");
                        }
                        body.push_str(&format!("data: {chunk}\n\n"));
                    }
                    if anthropic {
                        body.push_str("event: message_delta\ndata: {\"delta\":{\"stop_reason\":\"tool_use\"},\"usage\":{\"output_tokens\":1}}\n\n");
                    } else {
                        body.push_str("data: [DONE]\n\n");
                    }
                    let mut server = mockito::Server::new_async().await;
                    let mock = server
                        .mock("GET", "/stream")
                        .with_status(200)
                        .with_header("content-type", "text/event-stream")
                        .with_body(body)
                        .create_async()
                        .await;
                    let response = reqwest::get(format!("{}/stream", server.url()))
                        .await
                        .expect("response");
                    let (tx, mut rx) = tokio::sync::mpsc::channel(16);
                    let sender = InvocationSender::Original {
                        tx,
                        browser_tools: vec!["browser".into()],
                    };
                    if anthropic {
                        crate::anthropic_stream::parse_sse_stream_with_integrity(
                            response,
                            sender,
                            Duration::from_secs(2),
                            Duration::from_secs(2),
                            protocol,
                        )
                        .await;
                    } else {
                        crate::openai_sse::parse_sse_stream_with_integrity(
                            response,
                            sender,
                            Duration::from_secs(2),
                            Duration::from_secs(2),
                            protocol,
                        )
                        .await;
                    }
                    let (mut calls, mut errors, mut endings) = (0, 0, 0);
                    let mut prose = String::new();
                    while let Some(event) = rx.recv().await {
                        match event {
                            ProviderInvocationEvent::BrowserToolCall { arguments, .. } => {
                                calls += 1;
                                assert_eq!(arguments.fields()["text"], "private-sentinel");
                            }
                            ProviderInvocationEvent::TransientReplay(_) => {
                                panic!("unexpected private replay in legacy fixture")
                            }
                            ProviderInvocationEvent::Legacy(event) => {
                                assert!(!format!("{event:?}").contains("private-sentinel"));
                                match event {
                                    AgentEvent::TextDelta { delta } => prose.push_str(&delta),
                                    AgentEvent::Error { .. } => errors += 1,
                                    AgentEvent::TurnEnd { .. } => endings += 1,
                                    AgentEvent::ToolCall { .. } => panic!("lost raw evidence"),
                                    _ => {}
                                }
                            }
                            _ => panic!("unsupported invocation event"),
                        }
                    }
                    assert_eq!(calls, usize::from(!malformed));
                    assert_eq!(errors, usize::from(malformed));
                    assert_eq!(endings, usize::from(!malformed));
                    assert_eq!(prose, if malformed { "" } else { "safe prose" });
                    mock.assert_async().await;
                }
            }
        }
    }

    #[test]
    fn protected_compat_batches_preserve_order_and_fail_atomically() {
        use crate::{anthropic_stream::parse_invocation_text_calls, openai_sse::InvocationSender};
        use talos_core::{provider::ProviderInvocationEvent, tool::ToolProtocol};
        let (tx, _rx) = tokio::sync::mpsc::channel(4);
        let sender = InvocationSender::Original {
            tx,
            browser_tools: vec!["browser".into()],
        };
        let browser =
            r#"<tool_call>{"name":"browser","id":"b","args":{"text":"original"}}</tool_call>"#;
        let ordinary = r#"<toolcall>{"name":"read","args":{"path":"note"}}</toolcall>"#;
        let events = parse_invocation_text_calls(
            &format!("{ordinary}{browser}"),
            ToolProtocol::Compat,
            &sender,
        )
        .expect("mixed batch");
        assert!(matches!(&events[0], ProviderInvocationEvent::Legacy(_)));
        assert!(
            matches!(&events[1], ProviderInvocationEvent::BrowserToolCall { id, arguments, .. }
            if id == "b" && arguments.fields()["text"] == "original")
        );
        assert!(matches!(
            parse_invocation_text_calls(browser, ToolProtocol::TalosStrict, &sender)
                .expect("strict")
                .first(),
            Some(ProviderInvocationEvent::BrowserToolCall { .. })
        ));
        for malformed in [
            r#"<tool_call>browser {"text":"a","te\u0078t":"b"}</tool_call>"#,
            r#"<tool_call>{"name":"browser","args":{},"args":{}}</tool_call>"#,
        ] {
            assert!(
                parse_invocation_text_calls(
                    &format!("{ordinary}{malformed}"),
                    ToolProtocol::Compat,
                    &sender
                )
                .is_err()
            );
        }
    }

    #[test]
    fn original_arguments_preserve_duplicates_in_both_compatibility_forms() {
        for raw in [
            r#"browser {"text":"first","te\u0078t":"second"}"#,
            r#"{"name":"browser","args":{"text":"first","text":"second"}}"#,
            r#"{"name":"other","name":"browser","args":{}}"#,
            r#"{"name":"browser","args":{},"args":{}}"#,
            r#"{"name":"browser","args":{},"id":"a","id":"b"}"#,
            r#"{"name":"browser","args":{},"extra":true}"#,
            r#"other {}"#,
        ] {
            assert!(extract(raw, "browser").is_err(), "{raw}");
        }
        for raw in [
            r#"browser {"text":"original"}"#,
            r#"{"name":"browser","args":{"text":"original"},"id":"call"}"#,
        ] {
            let arguments = extract(raw, "browser").expect("original carrier");
            assert_eq!(arguments.fields()["text"], "original");
        }
    }
}
