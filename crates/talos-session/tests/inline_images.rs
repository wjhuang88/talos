use std::time::{Duration, Instant};

use talos_core::message::{ContentDigest, ContentPart, Message};
use talos_session::SessionManager;

#[test]
fn inline_images_reopen_as_inert_ordered_text_in_both_readers() {
    let dir = tempfile::tempdir().expect("tempdir");
    let manager = SessionManager::with_dir(dir.path().to_owned());
    let session = manager.create_or_open_session("inline").expect("create");
    let image = ContentPart::Image {
        path: dir.path().join("private-filename.png"),
        mime: "image/png".into(),
        byte_count: 123,
        content_digest: ContentDigest::default(),
    };
    let text = |value: &str| ContentPart::Text { text: value.into() };
    let message = Message::Multimodal {
        parts: vec![
            text("看"),
            image.clone(),
            text("和"),
            image,
            text("。\n[Image #1] is literal"),
        ],
    };
    let legacy_path = dir.path().join("legacy.jsonl");
    std::fs::File::create(&legacy_path).expect("empty legacy log");
    let legacy = talos_session::Session::new(
        uuid::Uuid::new_v4(),
        "test".into(),
        String::new(),
        legacy_path.clone(),
    );
    legacy.append(&message).expect("write legacy log");
    assert!(
        !std::fs::read_to_string(legacy_path)
            .expect("legacy file")
            .contains("private-filename")
    );
    session
        .commit_turn("one", &[message], &Default::default())
        .expect("commit");
    drop(session);
    let reopened = manager
        .get_session_by_external_id("inline")
        .expect("reopen")
        .expect("saved session");
    let expected = Message::User {
        content: "看[Image #1]和[Image #2]。\n[Image #1] is literal".into(),
    };
    assert_eq!(
        legacy.read_messages().expect("legacy reader"),
        std::slice::from_ref(&expected)
    );
    assert_eq!(
        reopened.read_messages().expect("whole"),
        std::slice::from_ref(&expected)
    );
    let mut scan = reopened.begin_history_scan().expect("scan");
    let deadline = Instant::now() + Duration::from_secs(10);
    while !scan.step(deadline, || false).expect("read page") {}
    let snapshot = scan.finish().expect("complete");
    assert_eq!(snapshot.entries().len(), 1);
    assert_eq!(snapshot.entries()[0].1, expected);
}

#[test]
fn inline_images_recover_the_exact_pending_parts_and_count_continuations() {
    use talos_core::submission::{
        MAX_PENDING_SUBMISSION_BYTES, MAX_SUBMISSION_ITEM_BYTES, StructuredSubmission,
        SubmissionReceiptDisposition, SubmissionRejectionReason,
    };
    use talos_session::PendingSubmissionStore;
    let dir = tempfile::tempdir().expect("tempdir");
    let file = dir.path().join("messages.tlog");
    let journal = || PendingSubmissionStore::for_session_file(&file, "session");
    let generation = journal().runtime_generation().expect("generation");
    let original = StructuredSubmission::user_turn(
        generation,
        "开头".into(),
        vec![
            ContentPart::Image {
                path: "image.png".into(),
                mime: "image/png".into(),
                byte_count: 12,
                content_digest: Default::default(),
            },
            ContentPart::Text {
                text: "界".repeat((MAX_SUBMISSION_ITEM_BYTES - "开头".len()) / 3),
            },
        ],
    );
    let (_, receipt) = journal().accept(&original).expect("accept");
    assert!(receipt.has_durable_custody());
    let records = journal().recover_unstarted().expect("reopen");
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].submission, original);
    // Fill the remaining journal text budget with ordinary messages.
    let mut remaining = MAX_PENDING_SUBMISSION_BYTES - original.total_text_bytes();
    while remaining > 0 {
        let bytes = remaining.min(MAX_SUBMISSION_ITEM_BYTES);
        let next = StructuredSubmission::user_turn(generation, "x".repeat(bytes), vec![]);
        assert!(
            journal()
                .accept(&next)
                .expect("fill")
                .1
                .has_durable_custody()
        );
        remaining -= bytes;
    }
    let extra = StructuredSubmission::user_turn(generation, "x".into(), vec![]);
    assert_eq!(
        journal().accept(&extra).expect("limit").1,
        SubmissionReceiptDisposition::Rejected {
            reason: SubmissionRejectionReason::LimitExceeded
        }
    );
}
