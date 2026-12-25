use super::*;
use talos_runtime::{
    AgentEvent, LanguageModel, Message, ProviderInvocationStream, ProviderProgress, ProviderResult,
    Receiver, StopReason, ToolDefinition, ToolProtocol, Usage,
};
use tokio::sync::mpsc;

#[cfg(unix)]
#[tokio::test]
async fn darwin_cancelled_prompt_leaves_the_next_line_for_its_owner() -> Result<()> {
    use std::os::{fd::OwnedFd, unix::net::UnixStream};
    let (input, mut writer) = UnixStream::pair()?;
    input.set_nonblocking(true)?;
    let file = std::fs::File::from(OwnedFd::from(input));
    let mut buffer = [0; 32];
    assert!(
        timeout(
            Duration::from_millis(35),
            read_darwin_tty(&file, &mut buffer)
        )
        .await
        .is_err()
    );
    writer.write_all(b"next\n")?;
    drop(writer);
    let n = read_darwin_tty(&file, &mut buffer).await?;
    assert_eq!(&buffer[..n], b"next\n");
    assert_eq!(read_darwin_tty(&file, &mut buffer).await?, 0);
    Ok(())
}

struct Definitions;
#[async_trait::async_trait]
impl LanguageModel for Definitions {
    async fn stream(&self, _: &[Message]) -> ProviderResult<Receiver<AgentEvent>> {
        panic!("expected original invocation integrity")
    }
    async fn stream_with_invocation_integrity(
        &self,
        _: &[Message],
        tools: &[ToolDefinition],
        _: ToolProtocol,
        _: mpsc::UnboundedSender<ProviderProgress>,
        protected: &[String],
    ) -> ProviderResult<ProviderInvocationStream> {
        assert_eq!(
            tools
                .iter()
                .map(|tool| tool.name.as_str())
                .collect::<Vec<_>>(),
            ["computer"]
        );
        assert_eq!(protected, ["computer"]);
        let (tx, rx) = mpsc::channel(2);
        tx.send(AgentEvent::TextDelta {
            delta: "done".into(),
        })
        .await
        .expect("text");
        tx.send(AgentEvent::TurnEnd {
            stop_reason: StopReason::EndTurn,
            usage: Usage::default(),
        })
        .await
        .expect("end");
        Ok(ProviderInvocationStream::legacy(rx))
    }
}

#[tokio::test]
async fn local_model_turn_offers_only_computer_without_probing() {
    let agent = computer_agent(
        &talos_config::Config::default(),
        Arc::new(Definitions),
        crate::computer_entry::managed_tool(),
    )
    .expect("agent");
    assert_eq!(agent.run("test".into()).await.expect("turn"), "done");
}

#[test]
fn display_escapes_controls_and_keeps_the_entire_value() {
    let text = format!("{}\u{1b}[2J\n\u{202e}目标", "a".repeat(8000));
    let display = visible(&text);
    let literal = r#"{"value":"one\ntwo \"three\""}"#;
    assert_eq!(visible(literal), literal);
    assert!(display.starts_with(&"a".repeat(8000)));
    assert!(display.ends_with("目标"));
    assert!(!display.contains(['\u{1b}', '\n', '\u{202e}']));
}

#[test]
fn controls_are_one_based_and_invalidated_after_replacement() {
    let session = uuid::Uuid::new_v4();
    let window = WindowRef {
        session,
        window: uuid::Uuid::new_v4(),
    };
    let mut cursor = Cursor::default();
    assert!(cursor.request("windows").is_none());
    cursor.record(Success::SessionOpened(session));
    cursor.record(Success::Windows(vec![window.clone()]));
    assert!(cursor.request("observe 0").is_none());
    assert!(cursor.request("observe 1").is_some());
    cursor.record(Success::SemanticObserved {
        observation: talos_core::computer::ObservationRef {
            window,
            observation: uuid::Uuid::new_v4(),
        },
        elements: vec![uuid::Uuid::new_v4()],
    });
    assert!(cursor.request("set 1 unquoted").is_none());
    assert!(cursor.request(r#"set 1 "目标""#).is_some());
    cursor.record(Success::Completed {});
    assert!(cursor.request(r#"set 1 "目标""#).is_none());
    let raw = r#"{"version":"invalid","version":"talos.computer.executor/v1","operation":{"capabilities":{}}}"#;
    assert_eq!(cursor.request(raw).expect("original"), raw.as_bytes());
}
