use std::time::{Duration, Instant};

use talos_core::message::{Message, MessageToolResult, ToolCall};
use talos_session::{DurableSession, SessionManager, history_page::HISTORY_PAGE_BYTES};

fn call(id: &str, text: &str) -> ToolCall {
    ToolCall {
        id: id.into(),
        name: format!("tool_{id}"),
        input: serde_json::json!({"text": text}),
    }
}

fn result(id: &str, content: &str, is_error: bool) -> Message {
    Message::Tool {
        result: MessageToolResult {
            tool_use_id: id.into(),
            content: content.into(),
            is_error,
        },
    }
}

fn reopen(root: &tempfile::TempDir, messages: &[Message]) -> DurableSession {
    let manager = SessionManager::with_dir(root.path().to_owned());
    let session = manager.create_or_open_session("case").expect("create");
    session
        .commit_turn("one", messages, &Default::default())
        .expect("commit");
    drop(session);
    manager
        .get_session_by_external_id("case")
        .expect("reopen")
        .expect("existing session")
}

fn check_history(session: &DurableSession, expected: &[Message]) {
    let mut scan = session.begin_history_scan().expect("begin");
    let deadline = Instant::now() + Duration::from_secs(10);
    while !scan.step(deadline, || false).expect("read page") {}
    let snapshot = scan.finish().expect("complete scan");
    let whole = session.read_messages().expect("read");
    assert_eq!(whole.len(), expected.len(), "whole history length");
    assert_eq!(
        snapshot.entries().len(),
        expected.len(),
        "paged history length"
    );
    for (index, expected) in expected.iter().enumerate() {
        assert!(
            &whole[index] == expected,
            "whole history at message {index}"
        );
        assert!(
            &snapshot.entries()[index].1 == expected,
            "paged history at message {index}"
        );
    }
}

#[test]
fn both_results_survive_reopening_in_either_argument_length_order() {
    for (a, b) in [(1, 160), (160, 1)] {
        let root = tempfile::tempdir().expect("tempdir");
        let messages = [
            Message::User {
                content: "run both".into(),
            },
            Message::Assistant {
                content: String::new(),
                reasoning: None,
                tool_calls: vec![call("a", &"x".repeat(a)), call("b", &"x".repeat(b))],
            },
            result("a", "done a", false),
            result("b", "done b", false),
        ];
        let session = reopen(&root, &messages);
        let ids: Vec<_> = session
            .transcript(None, 10)
            .expect("transcript")
            .into_iter()
            .filter_map(|entry| entry.tool_call_id)
            .collect();
        assert_eq!(ids, ["a", "b"]);
        check_history(&session, &messages);
    }
}

#[test]
fn a_malformed_example_in_assistant_text_does_not_hide_the_recorded_batch() {
    let batch = |content: &str| {
        [
            Message::Assistant {
                content: content.into(),
                reasoning: None,
                tool_calls: vec![call("a", "one"), call("b", "two")],
            },
            result("a", "first", false),
            result("b", "second", false),
        ]
    };
    for example in [
        "示例\n```json-tool\n{oops}\n```",
        "示例\n```json-tool\n{oops}\n```  ",
        "示例\r\n```json-tool\r\n{oops}\r\n```\t\r\n",
        "示例```json-tool invalid ``` 后续正文",
    ] {
        let root = tempfile::tempdir().expect("tempdir");
        let session = reopen(&root, &batch(example));
        check_history(&session, &batch("示例"));
    }
}

#[test]
fn parallel_results_pair_once_by_id_across_a_page_boundary() {
    let root = tempfile::tempdir().expect("tempdir");
    // Force the first result onto a new page while each record fits on its own.
    let messages = [
        Message::User {
            content: "x".repeat(HISTORY_PAGE_BYTES / 2),
        },
        Message::Assistant {
            content: "处理中".into(),
            reasoning: None,
            tool_calls: vec![
                call("a", "中文\n```rust\nlet s = \"内容\";\n```"),
                call("b", "two"),
                call("c", "三"),
            ],
        },
        result("c", &"z".repeat(HISTORY_PAGE_BYTES / 2), false),
        result("b", "失败", true),
        result("a", "完成", false),
        result("b", "duplicate", false),
        result("other", "orphan", false),
    ];
    let session = reopen(&root, &messages);
    let source = session.capture_recovery_source().expect("source");
    let first = source
        .read_page(0, Instant::now() + Duration::from_secs(10), || false)
        .expect("first page");
    assert!(!first.complete);
    assert_eq!(first.entries.last().expect("entry").role, "assistant");
    check_history(&session, &messages[..5]);
}
