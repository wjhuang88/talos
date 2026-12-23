use super::*;
use crate::session_transition::register_generation_bound_sender;
use crate::tui_bridge::{ConversationLoopIo, run_conversation_loop};
use talos_conversation::{ContentOutput, MessageSource, ModelInfo, UserInput};
use talos_core::model::ImageInputCapability;
use talos_core::session::{
    SessionEvent, SessionOp, SubmissionKind, SubmissionReceiptDisposition,
    SubmissionRejectionReason,
};
use tokio::sync::{Mutex, mpsc, watch};

fn image(name: &str, bytes: u64) -> ContentPart {
    ContentPart::Image {
        path: name.into(),
        byte_count: bytes,
        mime: "image/png".into(),
        content_digest: Default::default(),
    }
}

fn at(id: u64, offset: usize) -> ImagePlacement {
    ImagePlacement { id, offset }
}

#[test]
fn inline_images_validate_identity_offsets_and_preserve_unmarked_images() -> anyhow::Result<()> {
    let mut engine = ConversationEngine::new("test".into(), "test".into());
    let tail = image("explicit", 5);
    engine.pending_image_attachments.push(tail.clone());
    let mut draft = Draft::default();
    let a = image("a", 10);
    let b = image("b", 20);
    draft.accept(11, a.clone(), &mut engine)?;
    draft.accept(12, b.clone(), &mut engine)?;
    let held = &engine.pending_image_attachments;
    for bad in [
        vec![],
        vec![at(11, 0)],
        vec![at(11, 0), at(11, 1)],
        vec![at(10, 0), at(12, 1)],
        vec![at(11, 1), at(12, 0)],
        vec![at(11, 0), at(12, 2)],
        vec![at(11, 1), at(12, usize::MAX)],
    ] {
        assert!(draft.assemble("a文", &bad, held).is_none());
    }
    let (leading, parts) = draft
        .assemble("a文", &[at(12, 1), at(11, 1)], held)
        .expect("layout");
    assert_eq!(leading, "a");
    assert_eq!(
        parts,
        [b, a, ContentPart::Text { text: "文".into() }, tail.clone()]
    );
    draft.remove(12, &mut engine);
    assert!(
        draft
            .accept(
                13,
                image("too big", crate::image_validation::max_total_image_bytes()),
                &mut engine
            )
            .is_err()
    );
    let (ui, _rx) = mpsc::unbounded_channel();
    draft.discard(&mut engine, &ui);
    assert_eq!(engine.pending_image_attachments, [tail]);
    Ok(())
}

async fn response(rx: &mut mpsc::UnboundedReceiver<UiOutput>) -> UiOutput {
    tokio::time::timeout(Duration::from_secs(8), async {
        loop {
            let output = rx.recv().await.expect("bridge output");
            if !matches!(
                output,
                UiOutput::Status(_)
                    | UiOutput::CompactionPending(_)
                    | UiOutput::ClipboardPastePending(_)
            ) {
                return output;
            }
        }
    })
    .await
    .expect("bridge timeout")
}

async fn result(rx: &mut mpsc::UnboundedReceiver<UiOutput>, expected: u64, ok: bool) {
    assert!(
        matches!(response(rx).await, UiOutput::ImageDrop { id, attached } if id == expected && attached == ok),
        "expected acknowledgement for image {expected}, attached={ok}"
    );
}

async fn error(rx: &mut mpsc::UnboundedReceiver<UiOutput>, expected: &str) {
    let UiOutput::Content(ContentOutput::Block {
        source: MessageSource::Error,
        text,
    }) = response(rx).await
    else {
        panic!("expected a visible error")
    };
    assert!(text.contains(expected), "{text}");
    assert!(!text.contains(".png"), "{text}");
}

#[tokio::test]
async fn inline_images_changed_route_or_model_returns_text_even_if_no_file_survives()
-> anyhow::Result<()> {
    let tmp = tempfile::tempdir()?;
    for change_model in [false, true] {
        let (old, mut old_rx) = mpsc::channel(1);
        let (new, mut new_rx) = mpsc::channel(1);
        register_generation_bound_sender(&old, 7);
        register_generation_bound_sender(&new, 7);
        let (switch, commands) = watch::channel(old.clone());
        let (update, model) = watch::channel(ModelInfo {
            image_input_capability: ImageInputCapability::Supported,
            ..Default::default()
        });
        let route = Route {
            commands,
            sender: old,
            generation: 7,
            model,
        };
        let mut engine = ConversationEngine::new("model".into(), "provider".into());
        let mut draft = Draft::default();
        let missing = tmp.path().join("gone.png");
        draft.accept(1, image(missing.to_str().expect("path"), 10), &mut engine)?;
        assert!(route.current());
        if change_model {
            update.send(ModelInfo::default())?;
        } else {
            switch.send(new)?;
        }
        let (ui_tx, mut ui) = mpsc::unbounded_channel();
        assert!(
            draft
                .submit(
                    route,
                    "你好".into(),
                    vec![at(1, 3)],
                    &mut engine,
                    &ui_tx,
                    &mut Default::default()
                )
                .await
                .is_none()
        );
        assert!(matches!(response(&mut ui).await,
            UiOutput::RestoreImageDraft { text, images } if text == "你好" && images.is_empty()
        ));
        error(&mut ui, "conversation changed").await;
        assert!(draft.is_empty() && engine.pending_image_attachments.is_empty());
        assert!(!engine.has_steering());
        assert!(new_rx.try_recv().is_err() && old_rx.try_recv().is_err());
    }
    Ok(())
}

#[tokio::test]
async fn inline_images_busy_or_rejected_messages_cannot_follow_a_replacement_route()
-> anyhow::Result<()> {
    let tmp = tempfile::tempdir()?;
    let workspace = tmp.path().canonicalize()?;
    image::RgbaImage::new(8, 8).save(workspace.join("fixture.png"))?;
    for failure in ["busy", "event", "rejected", "not accepted"] {
        let (agent, agent_rx) = mpsc::unbounded_channel();
        let (user, user_rx) = mpsc::unbounded_channel();
        let (ui_tx, mut ui) = mpsc::unbounded_channel();
        let (command, mut old) = mpsc::channel(1);
        register_generation_bound_sender(&command, 7);
        if failure == "busy" {
            command.try_send(SessionOp::Interrupt)?;
        }
        let (switch, sq_tx_watch) = watch::channel(command);
        let (_model, model_info_watch) = watch::channel(ModelInfo {
            image_input_capability: ImageInputCapability::Supported,
            ..Default::default()
        });
        let (session_tx, _session) = mpsc::unbounded_channel();
        let bridge = tokio::spawn(run_conversation_loop(
            ConversationEngine::new("model".into(), "provider".into())
                .with_workspace_root(workspace.clone()),
            ConversationLoopIo {
                agent_rx,
                user_rx,
                ui_tx,
                sq_tx_watch,
                model_info_watch,
                session_tx,
                runtime_skills: Arc::new(Mutex::new(
                    crate::skill_runtime::discover_runtime_skills(&workspace, false)?,
                )),
                permission_engine: Some(Arc::new(PermissionSessionState::new(
                    talos_permission::PermissionEngine::with_workspace_root(workspace.clone()),
                ))),
            },
        ));
        user.send(UserInput::DropImage {
            id: 1,
            path: "fixture.png".into(),
        })?;
        result(&mut ui, 1, true).await;
        user.send(UserInput::SubmitImages {
            text: "before后".into(),
            images: vec![at(1, 6)],
        })?;
        if failure != "busy" {
            let Some(SessionOp::SubmitStructured { submission }) =
                tokio::time::timeout(Duration::from_secs(5), old.recv()).await?
            else {
                panic!("expected original image submission")
            };
            let reason = SubmissionRejectionReason::SessionBusy;
            agent.send(if failure == "event" {
                SessionEvent::SubmissionRejected {
                    session_id: "old".into(),
                    submission_id: submission.id,
                    sender_generation: 7,
                    reason,
                }
            } else {
                SessionEvent::SubmissionReceipt {
                    session_id: "old".into(),
                    session_generation: 7,
                    reservation_id: format!("reservation:{}", submission.id),
                    receipt_id: String::new(),
                    source: submission.source,
                    item_count: 1,
                    total_text_bytes: submission.total_text_bytes(),
                    submission_id: submission.id,
                    disposition: if failure == "rejected" {
                        SubmissionReceiptDisposition::Rejected { reason }
                    } else {
                        SubmissionReceiptDisposition::NotAccepted
                    },
                }
            })?;
        }
        let mut restored = None;
        loop {
            match response(&mut ui).await {
                UiOutput::RestoreImageDraft { text, images } => restored = Some((text, images)),
                UiOutput::Content(ContentOutput::Block {
                    source: MessageSource::Error,
                    ..
                }) => break,
                UiOutput::SteeringQueueSnapshot(_) => {}
                _ => panic!("unexpected response"),
            }
        }
        let (replacement, mut new) = mpsc::channel(1);
        register_generation_bound_sender(&replacement, 8);
        switch.send(replacement)?;
        while !matches!(response(&mut ui).await, UiOutput::SteeringQueueSnapshot(_)) {}
        user.send(UserInput::Message("fresh".into()))?;
        let Some(SessionOp::SubmitStructured { submission }) =
            tokio::time::timeout(Duration::from_secs(5), new.recv()).await?
        else {
            panic!("expected plain input")
        };
        assert_eq!(submission.sender_generation, 8);
        assert_eq!(submission.items.len(), 1, "{failure}");
        assert_eq!(submission.items[0].text, "fresh");
        assert!(submission.items[0].attachments.is_empty());
        let expected = if failure == "busy" {
            vec![at(1, 6)]
        } else {
            vec![]
        };
        assert_eq!(restored, Some(("before后".into(), expected)), "{failure}");
        user.send(UserInput::Exit)?;
        bridge.await?;
    }
    Ok(())
}

#[tokio::test]
async fn inline_images_bridge_gates_reads_retires_stale_requests_and_sends_in_order()
-> anyhow::Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    let workspace = root.join("workspace");
    std::fs::create_dir(&workspace)?;
    let external = root.join("outside.png");
    let file = workspace.join("fixture.png");
    for path in [&external, &file] {
        image::RgbaImage::new(8, 8).save_with_format(path, image::ImageFormat::Png)?;
    }
    let engine = ConversationEngine::new("model".into(), "provider".into())
        .with_workspace_root(workspace.clone());
    let (_agent, agent_rx) = mpsc::unbounded_channel();
    let (user, user_rx) = mpsc::unbounded_channel();
    let (ui_tx, mut ui) = mpsc::unbounded_channel();
    let (command, _unused) = mpsc::channel(4);
    register_generation_bound_sender(&command, 7);
    let (switch, sq_tx_watch) = watch::channel(command);
    let (model, model_info_watch) = watch::channel(ModelInfo::default());
    let (session_tx, _session) = mpsc::unbounded_channel();
    let permissions = Arc::new(PermissionSessionState::new(
        talos_permission::PermissionEngine::with_workspace_root(workspace.clone()),
    ));
    let bridge = tokio::spawn(run_conversation_loop(
        engine,
        ConversationLoopIo {
            agent_rx,
            user_rx,
            ui_tx,
            sq_tx_watch,
            model_info_watch,
            session_tx,
            runtime_skills: Arc::new(Mutex::new(crate::skill_runtime::discover_runtime_skills(
                &workspace, false,
            )?)),
            permission_engine: Some(permissions),
        },
    ));
    let drop_image = |id, path: &std::path::Path| {
        user.send(UserInput::DropImage {
            id,
            path: path.to_str().expect("path").into(),
        })
        .expect("drop")
    };
    drop_image(1, &external);
    error(&mut ui, "confirmed image support").await;
    result(&mut ui, 1, false).await;
    model.send(ModelInfo {
        model_name: "vision".into(),
        image_input_capability: ImageInputCapability::Supported,
        ..Default::default()
    })?;
    // Synchronize with the model watch before requesting a file.
    tokio::time::timeout(Duration::from_secs(8),async {
        while !matches!(ui.recv().await.expect("model status"), UiOutput::Status(status) if status.model_name == "vision") {}
    }).await?;
    drop_image(2, &external);
    let UiOutput::ToolApprovalRequest {
        response: approval,
        arguments,
        ..
    } = response(&mut ui).await
    else {
        panic!("expected exact path approval")
    };
    assert_eq!(arguments["path"], external.to_str().expect("path"));
    user.send(UserInput::RemoveImage(2))?;
    result(&mut ui, 2, false).await;
    assert!(
        approval
            .send(talos_core::ApprovalChoice::ApproveOnce)
            .is_err()
    );

    drop_image(3, &file);
    result(&mut ui, 3, true).await;
    drop_image(4, &external);
    let UiOutput::ToolApprovalRequest {
        response: stale, ..
    } = response(&mut ui).await
    else {
        panic!("expected approval")
    };
    let (replacement, mut submitted) = mpsc::channel(4);
    register_generation_bound_sender(&replacement, 8);
    switch.send(replacement)?;
    result(&mut ui, 3, false).await;
    result(&mut ui, 4, false).await;
    error(&mut ui, "conversation changed").await;
    assert!(
        matches!(response(&mut ui).await, UiOutput::SteeringQueueSnapshot(snapshot) if snapshot.total_count == 0)
    );
    assert!(stale.send(talos_core::ApprovalChoice::ApproveOnce).is_err());

    drop_image(5, std::path::Path::new("fixture.png"));
    result(&mut ui, 5, true).await;
    user.send(UserInput::Message("/detach all".into()))?;
    error(&mut ui, "remove the dropped images").await;
    user.send(UserInput::SubmitImages {
        text: "oops".into(),
        images: vec![at(4, 0)],
    })?;
    assert!(matches!(response(&mut ui).await,
        UiOutput::RestoreImageDraft { text, images } if text == "oops" && images.is_empty()
    ));
    error(&mut ui, "stale image layout").await;
    assert!(submitted.try_recv().is_err());
    let changed = workspace.join("changed.png");
    std::fs::copy(&file, &changed)?;
    drop_image(6, &changed);
    result(&mut ui, 6, true).await;
    image::RgbaImage::new(9, 8).save_with_format(&changed, image::ImageFormat::Png)?;
    user.send(UserInput::SubmitImages {
        text: "keep".into(),
        images: vec![at(6, 0), at(5, 1)],
    })?;
    assert!(matches!(response(&mut ui).await,
        UiOutput::RestoreImageDraft { text, images } if text == "keep" && images == [at(5, 1)]
    ));
    error(&mut ui, "image changed or unreadable").await;
    assert!(submitted.try_recv().is_err());
    user.send(UserInput::SubmitImages {
        text: "/plugins".into(),
        images: vec![at(5, 0)],
    })?;
    let Some(SessionOp::SubmitStructured { submission }) =
        tokio::time::timeout(Duration::from_secs(8), submitted.recv()).await?
    else {
        panic!("expected submission")
    };
    assert!(submission.validate().is_ok());
    assert_eq!(submission.sender_generation, 8);
    assert_eq!(submission.common_kind(), Some(SubmissionKind::UserTurn));
    let [item] = submission.items.as_slice() else {
        panic!("expected one item")
    };
    assert!(item.text.is_empty());
    let expected = crate::image_validation::create_image_content_part(&file, 0, 0).expect("image");
    assert_eq!(
        item.attachments,
        [
            expected,
            ContentPart::Text {
                text: "/plugins".into()
            }
        ]
    );
    user.send(UserInput::Exit)?;
    bridge.await?;
    Ok(())
}
