// Bridge between the conversation engine and the TUI.
//
// Contains the conversation loop that mediates between agent events,
// user input, and UI output channels.

mod bundles;
mod inline_images;
mod legacy_projection;

use std::sync::Arc;
use std::time::{Duration, Instant};

use tokio::sync::Mutex;
use tokio::time::MissedTickBehavior;

use crate::background_projection::format_background_terminal;
use crate::mode_runtime::request_preview_payload;
use crate::session_transition::authoritative_generation_for_sender;
use crate::skill_runtime::RuntimeSkills;
use talos_conversation::MessageSource;
use talos_conversation::{
    ContentOutput, ConversationEngine, CredentialResponseData, ModelInfo, ModelSwitchRequest,
    SessionDeleteRequest, SessionForkRequest, SessionNewRequest, SessionResumeRequest,
    SkillCommandRequest, TipKind, TodoCommandRequest, UiOutput, UserInput,
};
use talos_core::message::AgentEvent;
use talos_core::session::{
    PendingSubmissionState, SessionEvent, SessionOp, StructuredSubmission, SubmissionKind,
    SubmissionReceiptDisposition, SubmissionSource, TurnCompletionStatus, TurnEventPayload,
};

const RECEIPT_RECONCILE_AFTER: Duration = Duration::from_secs(1);
const RECEIPT_RECONCILE_TICK: Duration = Duration::from_millis(250);
const RECEIPT_WARNING_ATTEMPT: u32 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ProgressMode {
    Unknown,
    Legacy,
    Structured,
}

#[derive(Debug)]
struct DeferredAcceptedSubmission {
    session_id: String,
    session_generation: u64,
    submission_id: String,
    receipt_id: String,
    submission: StructuredSubmission,
    projected: bool,
    cancel_requested: bool,
}

impl DeferredAcceptedSubmission {
    fn into_paused_state(self) -> BridgeTurnState {
        BridgeTurnState::PreStartPaused {
            session_id: self.session_id,
            session_generation: self.session_generation,
            submission_id: self.submission_id,
            receipt_id: self.receipt_id,
        }
    }

    fn into_turn_state(self) -> BridgeTurnState {
        BridgeTurnState::AcceptedByActor {
            session_id: self.session_id,
            session_generation: self.session_generation,
            submission_id: self.submission_id,
            receipt_id: self.receipt_id,
            submission: self.submission,
            projected: self.projected,
            cancel_requested: self.cancel_requested,
        }
    }
}

#[derive(Debug)]
struct BoundarySubmission {
    submission: StructuredSubmission,
    sender_generation: u64,
    command_sender: tokio::sync::mpsc::Sender<SessionOp>,
    cancel_requested: bool,
    last_reconcile: Instant,
    reconcile_attempts: u32,
    continuation_allowed: Option<bool>,
}

#[derive(Debug)]
pub(super) enum BridgeTurnState {
    Idle,
    Submitting {
        submission: StructuredSubmission,
        inline: bool,
        session_id: Option<String>,
        sender_generation: u64,
        command_sender: tokio::sync::mpsc::Sender<SessionOp>,
        cancel_requested: bool,
        last_reconcile: Instant,
        reconcile_attempts: u32,
    },
    AcceptedByActor {
        session_id: String,
        session_generation: u64,
        submission_id: String,
        receipt_id: String,
        submission: StructuredSubmission,
        projected: bool,
        cancel_requested: bool,
    },
    StructuredRunning {
        session_id: String,
        session_generation: u64,
        submission_id: String,
        receipt_id: String,
        turn_id: String,
        next_structured_sequence: u64,
        next_legacy_sequence: u64,
        progress_mode: ProgressMode,
    },
    StructuredCancelling {
        session_id: String,
        session_generation: u64,
        submission_id: String,
        receipt_id: String,
        turn_id: String,
        next_structured_sequence: u64,
        next_legacy_sequence: u64,
        progress_mode: ProgressMode,
    },
    LegacyRunning {
        session_id: String,
        turn_id: String,
        next_sequence: u64,
        sender_generation: u64,
    },
    LegacyCancelling {
        session_id: String,
        turn_id: String,
        next_sequence: u64,
        sender_generation: u64,
    },
    /// Exact durable submission that failed before Provider start. New user
    /// input remains Engine-owned until this identity is explicitly resolved.
    PreStartPaused {
        session_id: String,
        session_generation: u64,
        submission_id: String,
        receipt_id: String,
    },
    PreStartCancelling {
        session_id: String,
        session_generation: u64,
        submission_id: String,
        receipt_id: String,
    },
    PausedAfterFailure,
    /// A durable submission terminated before any Turn started.
    PreStartFailed,
}

impl BridgeTurnState {
    fn submitting(
        submission: &StructuredSubmission,
        sender: &tokio::sync::mpsc::Sender<SessionOp>,
        inline: bool,
    ) -> Self {
        Self::Submitting {
            submission: submission.clone(),
            inline,
            session_id: None,
            sender_generation: submission.sender_generation,
            command_sender: sender.clone(),
            cancel_requested: false,
            last_reconcile: Instant::now(),
            reconcile_attempts: 0,
        }
    }

    fn accepts_queued_input(&self) -> bool {
        !matches!(
            self,
            Self::Idle | Self::PausedAfterFailure | Self::PreStartFailed
        )
    }

    fn blocks_session_mutation(&self) -> bool {
        !matches!(self, Self::Idle | Self::PreStartFailed)
    }
}

fn session_mutation_blocked(state: &BridgeTurnState, engine: &ConversationEngine) -> bool {
    state.blocks_session_mutation()
        || engine.has_steering()
        || !engine.pending_image_attachments.is_empty()
}

fn completion_allows_queued_continuation(
    status: &TurnCompletionStatus,
    cancellation_requested: bool,
) -> bool {
    matches!(status, TurnCompletionStatus::Success { .. })
        || cancellation_requested && matches!(status, TurnCompletionStatus::Cancelled)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum QueuedDispatch {
    None,
    CurrentRoute,
    Generation(u64),
}

pub(crate) struct ConversationLoopIo {
    pub agent_rx: tokio::sync::mpsc::UnboundedReceiver<SessionEvent>,
    pub user_rx: tokio::sync::mpsc::UnboundedReceiver<UserInput>,
    pub ui_tx: tokio::sync::mpsc::UnboundedSender<UiOutput>,
    pub sq_tx_watch:
        tokio::sync::watch::Receiver<tokio::sync::mpsc::Sender<talos_core::session::SessionOp>>,
    pub model_info_watch: tokio::sync::watch::Receiver<ModelInfo>,
    pub session_tx: tokio::sync::mpsc::UnboundedSender<SessionLifecycleRequest>,
    pub runtime_skills: Arc<Mutex<RuntimeSkills>>,
    /// Optional SEC-001/ADR-047 permission engine for image attachment
    /// authorization (P1-A). When `Some`, the bridge evaluates every
    /// `/attach` path against this engine and prompts the user for
    /// external paths. When `None`, the bridge refuses file attachments.
    pub permission_engine: Option<Arc<talos_permission::PermissionSessionState>>,
}

fn admit_pending_image(
    part: talos_core::message::ContentPart,
    count: usize,
    total: u64,
) -> anyhow::Result<talos_core::message::ContentPart> {
    anyhow::ensure!(
        count < crate::image_validation::max_image_count(),
        "image attachment count limit reached"
    );
    let talos_core::message::ContentPart::Image { byte_count, .. } = &part else {
        anyhow::bail!("expected an image attachment")
    };
    anyhow::ensure!(
        total
            .checked_add(*byte_count)
            .is_some_and(|sum| sum <= crate::image_validation::max_total_image_bytes()),
        "image attachment total byte limit reached"
    );
    Ok(part)
}

async fn acquire_clipboard_attachment(
    cancel: tokio_util::sync::CancellationToken,
    ui_tx: tokio::sync::mpsc::UnboundedSender<UiOutput>,
    permission_engine: Option<Arc<talos_permission::PermissionSessionState>>,
    count: usize,
    total: u64,
) -> anyhow::Result<crate::clipboard_image::Capture> {
    let capture = crate::clipboard_image::acquire(cancel.clone()).await?;
    authorize_clipboard_capture(capture, cancel, &ui_tx, &permission_engine, count, total).await
}

async fn authorize_clipboard_capture(
    capture: crate::clipboard_image::Capture,
    cancel: tokio_util::sync::CancellationToken,
    ui_tx: &tokio::sync::mpsc::UnboundedSender<UiOutput>,
    permission_engine: &Option<Arc<talos_permission::PermissionSessionState>>,
    count: usize,
    total: u64,
) -> anyhow::Result<crate::clipboard_image::Capture> {
    let crate::clipboard_image::Capture::Files(files) = capture else {
        return Ok(capture);
    };
    let path = files
        .first()
        .and_then(|p| p.to_str())
        .ok_or_else(|| anyhow::anyhow!("clipboard file path unsupported"))?;
    let authorized = tokio::select! {
        biased;
        _ = cancel.cancelled() => return Err(anyhow::anyhow!("clipboard paste cancelled")),
        path = authorize_attach_image(ui_tx, permission_engine, path) => path,
    }
    .ok_or_else(|| anyhow::anyhow!("clipboard file not authorized"))?;
    anyhow::ensure!(!cancel.is_cancelled(), "clipboard paste cancelled");
    let part = crate::image_validation::create_image_content_part(&authorized, count, total)
        .map_err(|error| anyhow::anyhow!(error.to_string()))?;
    Ok(crate::clipboard_image::Capture::Authorized(part))
}

pub(crate) async fn run_conversation_loop(engine: ConversationEngine, io: ConversationLoopIo) {
    run_with_bundle_root(engine, io, || crate::bundle::store_path(&None).ok()).await;
}

async fn run_with_bundle_root(
    mut engine: ConversationEngine,
    io: ConversationLoopIo,
    bundle_root: impl Fn() -> Option<std::path::PathBuf> + Send,
) {
    let ConversationLoopIo {
        mut agent_rx,
        mut user_rx,
        ui_tx,
        mut sq_tx_watch,
        mut model_info_watch,
        session_tx,
        runtime_skills,
        permission_engine,
    } = io;

    engine.set_model_info(&model_info_watch.borrow().clone());
    let _ = ui_tx.send(UiOutput::Status(engine.status_snapshot()));
    let mut turn_state = BridgeTurnState::Idle;
    let mut deferred_accepted = None;
    let mut pending_compact: Option<(u64, u64)> = None;
    let mut boundary_submission: Option<BoundarySubmission> = None;
    let mut known_sender = sq_tx_watch.borrow().clone();
    let mut sender_generation = authoritative_generation_for_sender(&known_sender).unwrap_or(0);
    let mut pending_attachment_generation =
        (!engine.pending_image_attachments.is_empty()).then_some(sender_generation);
    let mut inspection: Option<bundles::Inspection> = None;
    let mut clipboard_job = None;
    let mut clipboard_generation = 0;
    let mut clipboard_cancel = tokio_util::sync::CancellationToken::new();
    let mut clipboard_staging = crate::clipboard_image::Staging::default();
    let mut inline = inline_images::Draft::default();
    let mut receipt_tick = tokio::time::interval(RECEIPT_RECONCILE_TICK);
    receipt_tick.set_missed_tick_behavior(MissedTickBehavior::Delay);

    loop {
        clipboard_staging.retain_pending(&engine.pending_image_attachments);
        tokio::select! {
            (id, result) = inline.next(), if inline.checking() => {
                let attached = if turn_state.blocks_session_mutation() || engine.has_steering()
                {
                    emit_bridge_error(&ui_tx, "image discarded because the conversation changed");
                    false
                } else if let Some(part) = result {
                    match inline.accept(id, part, &mut engine) {
                        Ok(()) => true,
                        Err(error) => {
                            emit_bridge_error(&ui_tx, &error.to_string());
                            false
                        }
                    }
                } else {
                    false
                };
                let _ = ui_tx.send(UiOutput::ImageDrop { id, attached });
                let _ = ui_tx.send(UiOutput::Status(engine.status_snapshot()));
            }
            result = async { inspection.as_mut().expect("active inspection").result().await }, if inspection.is_some() => {
                let current = sq_tx_watch.borrow();
                if let Some(scan) = inspection.take()
                    && scan.current(&current, bundles::store(&current, &bundle_root).as_deref())
                {
                    match result {
                        Ok(report) => {
                            let _ = ui_tx.send(UiOutput::Content(ContentOutput::Block {
                                source: MessageSource::System, text: scan.render_session(report),
                            }));
                        }
                        Err(message) => emit_bridge_error(&ui_tx, message),
                    }
                }
            }
            result = async { clipboard_job.as_mut().expect("guarded clipboard future").await }, if clipboard_job.is_some() => {
                clipboard_job = None;
                let _ = ui_tx.send(UiOutput::ClipboardPastePending(false));
                if clipboard_cancel.is_cancelled() || Some(clipboard_generation) != authoritative_generation_for_sender(&sq_tx_watch.borrow()) || turn_state.blocks_session_mutation() || engine.has_steering() {
                    emit_bridge_error(&ui_tx, "clipboard result discarded: conversation changed; paste again");
                    continue;
                }
                if !model_info_watch.borrow().image_input_capability.allows_attachment() {
                    emit_bridge_error(&ui_tx, "active model no longer supports images");
                    continue;
                }
                let count = engine.pending_image_attachments.len();
                let total = engine.pending_image_attachments.iter().map(|p| match p {
                    talos_core::message::ContentPart::Image { byte_count, .. } => *byte_count,
                    _ => 0,
                }).sum::<u64>();
                let part = match result {
                    Ok(crate::clipboard_image::Capture::Png(bytes)) => clipboard_staging.stage(&bytes, count, total),
                    Ok(crate::clipboard_image::Capture::Authorized(part)) => admit_pending_image(part, count, total),
                    Ok(crate::clipboard_image::Capture::Files(_)) => Err(anyhow::anyhow!("unauthorized clipboard file response")),
                    Err(error) => Err(error),
                };
                match part {
                    Ok(part) => {
                        engine.pending_image_attachments.push(part);
                        pending_attachment_generation = Some(sender_generation);
                        let _ = ui_tx.send(UiOutput::Content(ContentOutput::Block {
                            source: MessageSource::System,
                            text: "[System] Clipboard image attached. Enter sends it with your message.\n".into(),
                        }));
                        let _ = ui_tx.send(UiOutput::Status(engine.status_snapshot()));
                    }
                    Err(error) => emit_bridge_error(&ui_tx, &format!("clipboard image: {error}")),
                }
            }
            changed = sq_tx_watch.changed() => {
                inline.discard(&mut engine, &ui_tx);
                if changed.is_ok() {
                    let current_sender = sq_tx_watch.borrow().clone();
                    if !known_sender.same_channel(&current_sender) {
                        if let Some(current_generation) =
                            authoritative_generation_for_sender(&current_sender)
                        {
                            pending_compact = None;
                            // The command may already have observed the new sender before
                            // this watch notification won the select.
                            inspection = inspection.filter(|scan| {
                                scan.current(&current_sender, bundles::store(&current_sender, &bundle_root).as_deref())
                            });
                            let _ = ui_tx.send(UiOutput::CompactionPending(false));
                            clipboard_cancel.cancel();
                            let _ = ui_tx.send(UiOutput::ClipboardPastePending(false));
                            sender_generation = current_generation;
                            known_sender = current_sender;
                            // A new/resumed/forked session publishes a fresh command sender.
                            // Clear the prior session's non-persistent auto override only after
                            // the replacement runtime is authoritative.
                            engine.reset_auto_override();
                            reset_submission_preview(&mut engine, &ui_tx);
                            if !engine.pending_image_attachments.is_empty() {
                                pending_attachment_generation = Some(sender_generation);
                                send_bridge_stream(
                                    &ui_tx,
                                    MessageSource::System,
                                    "[System] Pending attachments were retained across the session runtime replacement.\n".into(),
                                );
                            }
                        } else {
                            emit_bridge_error(
                                &ui_tx,
                                "session lifecycle published a command Sender without an authoritative generation",
                            );
                        }
                    }
                }
            }
            changed = model_info_watch.changed() => {
                inline.discard(&mut engine, &ui_tx);
                if changed.is_ok() {
                    let info = model_info_watch.borrow().clone();
                    engine.set_model_info(&info);
                    let _ = ui_tx.send(UiOutput::Status(engine.status_snapshot()));
                }
            }
            _ = receipt_tick.tick() => {
                retry_submission_receipt(&mut turn_state, &mut boundary_submission, &ui_tx);
            }
            event = agent_rx.recv() => {
                match event {
                    Some(event) => {
                        if let SessionEvent::CompactStatus { session_generation, operation_id, state, .. } = &event
                            && pending_compact == Some((*session_generation, *operation_id))
                            && matches!(state, talos_core::session::CompactState::Completed { .. }
                                | talos_core::session::CompactState::Busy
                                | talos_core::session::CompactState::Expired
                                | talos_core::session::CompactState::StaleGeneration) {
                            pending_compact = None;
                            let _ = ui_tx.send(UiOutput::CompactionPending(false));
                        }
                        handle_session_event(
                            event,
                            &mut engine,
                            &mut turn_state,
                            &mut deferred_accepted,
                            &mut boundary_submission,
                            &sq_tx_watch,
                            &mut known_sender,
                            &mut sender_generation,
                            &ui_tx,
                        ).await;
                    }
                    None => break,
                }
            }
            Some(input) = user_rx.recv() => {
                let image_route = || inline_images::Route {
                    commands: sq_tx_watch.clone(),
                    sender: known_sender.clone(),
                    generation: sender_generation,
                    model: model_info_watch.clone(),
                };
                match input {
                    UserInput::DropImage { id, path } => {
                        let result = if turn_state.blocks_session_mutation() || engine.has_steering() || clipboard_job.is_some() {
                            Err("finish or cancel pending work before dropping images")
                        } else if !model_info_watch.borrow().image_input_capability.allows_attachment() {
                            Err("active model does not have confirmed image support; no file was read")
                        } else {
                            inline.queue(id, path, &engine, &ui_tx, &permission_engine, image_route())
                        };
                        if let Err(message) = result {
                            emit_bridge_error(&ui_tx, message);
                            let _ = ui_tx.send(UiOutput::ImageDrop { id, attached: false });
                        }
                    }
                    UserInput::RemoveImage(id) => {
                        inline.remove(id, &mut engine);
                        let _ = ui_tx.send(UiOutput::ImageDrop { id, attached: false });
                        let _ = ui_tx.send(UiOutput::Status(engine.status_snapshot()));
                    }
                    UserInput::SubmitImages { text, images } => {
                        if turn_state.blocks_session_mutation() || engine.has_steering() || clipboard_job.is_some() {
                            let _ = ui_tx.send(UiOutput::RestoreImageDraft { text, images });
                            emit_bridge_error(&ui_tx, "finish or cancel pending work before sending images");
                        } else if let Some(state) = inline.submit(
                            image_route(), text, images, &mut engine, &ui_tx, &mut clipboard_staging,
                        ).await {
                            turn_state = state;
                            pending_attachment_generation = None;
                        }
                    }
                    UserInput::Message(msg) => {
                        if msg.trim() == "/paste-image" {
                            let _ = ui_tx.send(UiOutput::ClipboardPastePending(clipboard_job.is_some()));
                            if inline.checking() {
                                emit_bridge_error(&ui_tx, "wait for image validation before pasting from the clipboard");
                            } else if clipboard_job.is_some() {
                                emit_bridge_error(&ui_tx, "clipboard busy; try again");
                            } else if turn_state.blocks_session_mutation() || engine.has_steering() {
                                emit_bridge_error(&ui_tx, "finish or cancel queued work before changing attachments");
                            } else if !engine.image_input_capability.allows_attachment() {
                                emit_bridge_error(&ui_tx, "active model does not support images; clipboard was not read");
                            } else if engine.pending_image_attachments.len() >= crate::image_validation::max_image_count() {
                                emit_bridge_error(&ui_tx, "image attachment count limit reached; clipboard was not read");
                            } else {
                                let _ = ui_tx.send(UiOutput::ClipboardPastePending(true));
                                clipboard_generation = sender_generation;
                                clipboard_cancel = tokio_util::sync::CancellationToken::new();
                                clipboard_job = Some(Box::pin(acquire_clipboard_attachment(
                                    clipboard_cancel.clone(), ui_tx.clone(), permission_engine.clone(),
                                    engine.pending_image_attachments.len(),
                                    engine.pending_image_attachments.iter().map(|p| match p {
                                        talos_core::message::ContentPart::Image { byte_count, .. } => *byte_count,
                                        _ => 0,
                                    }).sum(),
                                )));
                            }
                            continue;
                        }
                        if !inline.is_empty() {
                            emit_bridge_error(&ui_tx, "finish or remove the dropped images before sending plain input");
                            continue;
                        }
                        if msg.starts_with('/')
                            && !ConversationEngine::is_model_passthrough_slash_command(&msg)
                        {
                            if msg.split(' ').next() == Some("/plugins") {
                                let sender = sq_tx_watch.borrow().clone();
                                let plugins = crate::session_transition::session_plugins(&sender);
                                inspection = match (sender.is_closed(), bundles::store(&sender, &bundle_root)) {
                                    (true, _) => None,
                                    (false, Some(root)) => Some(bundles::Inspection::start(
                                        sender, root, plugins.as_ref().map(|p| p.sources.clone()),
                                    )),
                                    (false, None) => {
                                        emit_bridge_error(&ui_tx, "No private bundle directory available");
                                        None
                                    }
                                };
                                let loaded = plugins.map(|p| bundles::display_packages(&p.loaded));
                                let _ = ui_tx.send(engine.plugin_diagnostics(loaded.as_deref()));
                                continue;
                            }
                            let outputs = engine.handle_slash_command(&msg);
                            for output in outputs {
                                match output {
                                    UiOutput::Exit => {
                                        let _ = ui_tx.send(UiOutput::Exit);
                                        return;
                                    }
                                    UiOutput::CompactRequest => {
                                        if pending_compact.is_some() {
                                            emit_bridge_error(&ui_tx, "manual compaction already pending");
                                            continue;
                                        }
                                        let sender = sq_tx_watch.borrow().clone();
                                        match authoritative_generation_for_sender(&sender)
                                            .ok_or_else(|| anyhow::anyhow!("active session generation unavailable"))
                                            .and_then(crate::mode_runtime::manual_compact_operation)
                                        {
                                            Ok(operation) => {
                                                if let SessionOp::Compact { session_generation, operation_id } = &operation {
                                                    pending_compact = Some((*session_generation, *operation_id));
                                                }
                                                if sender.try_send(operation).is_err() {
                                                    pending_compact = None;
                                                    emit_bridge_error(&ui_tx, "manual compaction queue unavailable");
                                                } else {
                                                    let _ = ui_tx.send(UiOutput::CompactionPending(true));
                                                }
                                            },
                                            Err(error) => emit_bridge_error(&ui_tx, &error.to_string()),
                                        }
                                    }
                                    UiOutput::SessionNew(req) => {
                                        if session_mutation_blocked(&turn_state, &engine) {
                                            emit_bridge_error(&ui_tx, "finish or cancel queued work before changing sessions");
                                        } else {
                                            let _ = session_tx.send(SessionLifecycleRequest::New(req));
                                        }
                                    }
                                    UiOutput::SessionResume(req) => {
                                        if session_mutation_blocked(&turn_state, &engine) {
                                            emit_bridge_error(&ui_tx, "finish or cancel queued work before changing sessions");
                                        } else {
                                            let _ = session_tx.send(SessionLifecycleRequest::Resume(req));
                                        }
                                    }
                                    UiOutput::SessionFork(req) => {
                                        if session_mutation_blocked(&turn_state, &engine) {
                                            emit_bridge_error(&ui_tx, "finish or cancel queued work before changing sessions");
                                        } else {
                                            let _ = session_tx.send(SessionLifecycleRequest::Fork(req));
                                        }
                                    }
                                    UiOutput::SessionDelete(req) => {
                                        if session_mutation_blocked(&turn_state, &engine) {
                                            emit_bridge_error(&ui_tx, "finish or cancel queued work before changing sessions");
                                        } else {
                                            let _ = session_tx.send(SessionLifecycleRequest::Delete(req));
                                        }
                                    }
                                    UiOutput::TodoCommand(req) => {
                                        if session_mutation_blocked(&turn_state, &engine) {
                                            emit_bridge_error(&ui_tx, "finish or cancel queued work before changing session state");
                                        } else {
                                            let _ = session_tx.send(SessionLifecycleRequest::Todo(req));
                                        }
                                    }
                                    UiOutput::ModelSwitchRequest(req) => {
                                        if session_mutation_blocked(&turn_state, &engine) {
                                            emit_bridge_error(&ui_tx, "finish or cancel queued work before changing models");
                                            continue;
                                        }
                                        if req.model_id.trim().is_empty() {
                                            let _ = session_tx.send(SessionLifecycleRequest::ModelSwitch(req));
                                        } else {
                                            let _ = ui_tx.send(UiOutput::Content(ContentOutput::Block {
                                                source: MessageSource::System,
                                                text: format!(
                                                    "[System] /model no longer accepts arguments. Opening the model picker — use the panel search to find '{}'.\n",
                                                    req.model_id.trim()
                                                ),
                                            }));
                                            let _ = session_tx.send(SessionLifecycleRequest::ModelSwitch(
                                                ModelSwitchRequest {
                                                    model_id: String::new(),
                                                    provider_needs_credential: false,
                                                    provider_hint: None,
                                                },
                                            ));
                                        }
                                    }
                                    UiOutput::ConnectProviderRequest { provider } => {
                                        if session_mutation_blocked(&turn_state, &engine) {
                                            emit_bridge_error(&ui_tx, "finish or cancel queued work before changing providers");
                                            continue;
                                        }
                                        if provider.trim().is_empty() {
                                            let _ = session_tx.send(SessionLifecycleRequest::ConnectRequest { provider });
                                        } else {
                                            let _ = ui_tx.send(UiOutput::Content(ContentOutput::Block {
                                                source: MessageSource::System,
                                                text: format!(
                                                    "[System] /connect no longer accepts arguments. Opening the provider picker — use the panel search to find '{}'.\n",
                                                    provider.trim()
                                                ),
                                            }));
                                            let _ = session_tx.send(SessionLifecycleRequest::ConnectRequest {
                                                provider: String::new(),
                                            });
                                        }
                                    }
                                    UiOutput::SkillCommand(req) => {
                                        if session_mutation_blocked(&turn_state, &engine) {
                                            emit_bridge_error(&ui_tx, "finish or cancel queued work before changing skills");
                                        } else {
                                            handle_skill_command(
                                                req,
                                                &mut engine,
                                                &ui_tx,
                                                &sq_tx_watch,
                                                runtime_skills.clone(),
                                            ).await;
                                        }
                                    }
                                    UiOutput::AttachImageRequest { path } => {
                                        if turn_state.blocks_session_mutation() || engine.has_steering() {
                                            emit_bridge_error(&ui_tx, "finish or cancel queued work before changing attachments");
                                            continue;
                                        }
                                        if !engine.image_input_capability.allows_attachment() {
                                            let _ = ui_tx.send(UiOutput::Content(ContentOutput::Block {
                                                source: MessageSource::Error,
                                                text: format!(
                                                    "[Error] Active model does not support image input (capability: {:?}). /attach rejected before any file read. Use /model to switch to a vision-capable model.\n",
                                                    engine.image_input_capability
                                                ),
                                            }));
                                            continue;
                                        }
                                        let Some(authorized_canonical) = authorize_attach_image(&ui_tx, &permission_engine, &path).await else {
                                            continue;
                                        };
                                        match crate::image_validation::create_image_content_part(
                                            &authorized_canonical,
                                            engine.pending_image_attachments.len(),
                                            engine.pending_image_attachments.iter().map(|p| {
                                                match p {
                                                    talos_core::message::ContentPart::Image { byte_count, .. } => *byte_count,
                                                    _ => 0,
                                                }
                                            }).sum::<u64>(),
                                        ) {
                                            Ok(content_part) => {
                                                let summary = match &content_part {
                                                    talos_core::message::ContentPart::Image { path, mime, byte_count, .. } =>
                                                        attachment_summary(path, mime, *byte_count),
                                                    _ => String::new(),
                                                };
                                                engine.pending_image_attachments.push(content_part);
                                                pending_attachment_generation = Some(sender_generation);
                                                let _ = ui_tx.send(UiOutput::Content(ContentOutput::Block {
                                                    source: MessageSource::System,
                                                    text: format!("[System] Attached image: {summary}\n"),
                                                }));
                                                let _ = ui_tx.send(UiOutput::Status(engine.status_snapshot()));
                                            }
                                            Err(e) => {
                                                let _ = ui_tx.send(UiOutput::Content(ContentOutput::Block {
                                                    source: MessageSource::Error,
                                                    text: format!("[Error] Image attachment failed: {e}\n"),
                                                }));
                                            }
                                        }
                                    }
                                    other => {
                                        let _ = ui_tx.send(other);
                                    }
                                }
                            }
                        } else {
                            let (kind, text) = match request_preview_payload(&msg) {
                                Some(payload) => (SubmissionKind::PreviewRequest, payload),
                                None => (SubmissionKind::UserTurn, msg),
                            };
                            if !engine.pending_image_attachments.is_empty() {
                                pending_attachment_generation = Some(sender_generation);
                            }
                            let attachments = std::mem::take(&mut engine.pending_image_attachments);
                            let attachment_generation = pending_attachment_generation.take();
                            let queued_behind_active_turn = turn_state.accepts_queued_input();
                            let (accepted, outputs) = engine.enqueue_structured_steering(
                                text,
                                kind,
                                attachments.clone(),
                            );
                            if accepted {
                                clipboard_staging.commit(&attachments);
                            } else {
                                engine.pending_image_attachments = attachments;
                                pending_attachment_generation = attachment_generation;
                            }
                            for output in outputs {
                                if should_forward_enqueue_output(
                                    &output,
                                    queued_behind_active_turn,
                                ) {
                                    let _ = ui_tx.send(output);
                                }
                            }
                            if !queued_behind_active_turn {
                                dispatch_prepared_submission(
                                    &mut engine,
                                    &mut turn_state,
                                    &sq_tx_watch,
                                    &mut known_sender,
                                    &mut sender_generation,
                                    &ui_tx,
                                    QueuedDispatch::CurrentRoute,
                                )
                                .await;
                            } else if accepted
                                && matches!(turn_state, BridgeTurnState::StructuredRunning { .. })
                            {
                                prepare_boundary_submission(
                                    &mut engine,
                                    &mut boundary_submission,
                                    &mut deferred_accepted,
                                    &sq_tx_watch,
                                    sender_generation,
                                    &ui_tx,
                                );
                            }
                        }
                    }
                    UserInput::Credential(resp) => {
                        if session_mutation_blocked(&turn_state, &engine) {
                            emit_bridge_error(&ui_tx, "finish or cancel queued work before applying credentials");
                        } else if resp.connect_mode {
                            let _ = session_tx.send(SessionLifecycleRequest::ConnectWithCredential(resp));
                        } else {
                            let _ = session_tx.send(SessionLifecycleRequest::ModelSwitchWithCredential(resp));
                        }
                    }
                    UserInput::ProviderSetup(provider) => {
                        if session_mutation_blocked(&turn_state, &engine) {
                            emit_bridge_error(&ui_tx, "finish or cancel queued work before changing providers");
                        } else {
                            let _ = session_tx.send(SessionLifecycleRequest::ProviderSetup(provider));
                        }
                    }
                    UserInput::SwitchModel { provider, model_id, variant } => {
                        if session_mutation_blocked(&turn_state, &engine) {
                            emit_bridge_error(&ui_tx, "finish or cancel queued work before changing models");
                            continue;
                        }
                        let value = match variant {
                            Some(v) if !v.is_empty() => format!("{model_id}@{v}"),
                            _ => model_id,
                        };
                        let _ = session_tx.send(SessionLifecycleRequest::ModelSwitch(
                            ModelSwitchRequest {
                                model_id: value,
                                provider_needs_credential: false,
                                provider_hint: if provider.is_empty() { None } else { Some(provider) },
                            },
                        ));
                    }
                    UserInput::ConnectSelect { provider } => {
                        if session_mutation_blocked(&turn_state, &engine) {
                            emit_bridge_error(&ui_tx, "finish or cancel queued work before changing providers");
                        } else {
                            let _ = session_tx.send(SessionLifecycleRequest::ConnectRequest { provider });
                        }
                    }
                    UserInput::RegisterCustomProvider { name, protocol, base_url, api_key } => {
                        if session_mutation_blocked(&turn_state, &engine) {
                            emit_bridge_error(&ui_tx, "finish or cancel queued work before changing providers");
                        } else {
                            let _ = session_tx.send(SessionLifecycleRequest::RegisterCustomProvider {
                                name,
                                protocol,
                                base_url,
                                api_key,
                            });
                        }
                    }
                    UserInput::Cancel => {
                        inspection = None;
                        clipboard_cancel.cancel();
                        let _ = ui_tx.send(UiOutput::ClipboardPastePending(false));
                        if let Some((session_generation, operation_id)) = pending_compact {
                            let sender = sq_tx_watch.borrow().clone();
                            if authoritative_generation_for_sender(&sender) == Some(session_generation)
                                && sender.try_send(SessionOp::CancelCompact { session_generation, operation_id }).is_err() {
                                emit_bridge_error(&ui_tx, "manual compaction cancellation queue unavailable");
                            }
                        }
                        request_cancel(&mut turn_state, &sq_tx_watch, &ui_tx);
                    }
                    UserInput::Exit => {
                        clipboard_cancel.cancel();
                        if let Some(job) = clipboard_job.take() { let _ = job.await; }
                        let _ = ui_tx.send(UiOutput::Exit);
                        break;
                    }
                }
            }
        }
    }
}

fn should_forward_enqueue_output(output: &UiOutput, queued_behind_active_turn: bool) -> bool {
    queued_behind_active_turn
        || !matches!(
            output,
            UiOutput::Tip {
                kind: TipKind::QueueHint,
                ..
            }
        )
}

#[cfg(test)]
mod enqueue_output_tests {
    use super::*;

    #[test]
    fn idle_first_submit_suppresses_only_the_queue_hint() {
        let hint = UiOutput::Tip {
            text: "Message queued and will send after current turn.".into(),
            kind: TipKind::QueueHint,
        };
        let status = UiOutput::Status(Default::default());

        assert!(!should_forward_enqueue_output(&hint, false));
        assert!(should_forward_enqueue_output(&status, false));
        assert!(should_forward_enqueue_output(&hint, true));
    }
}

#[allow(clippy::too_many_arguments)]
async fn handle_session_event(
    event: SessionEvent,
    engine: &mut ConversationEngine,
    turn_state: &mut BridgeTurnState,
    deferred_accepted: &mut Option<DeferredAcceptedSubmission>,
    boundary_submission: &mut Option<BoundarySubmission>,
    sq_tx_watch: &tokio::sync::watch::Receiver<tokio::sync::mpsc::Sender<SessionOp>>,
    known_sender: &mut tokio::sync::mpsc::Sender<SessionOp>,
    sender_generation: &mut u64,
    ui_tx: &tokio::sync::mpsc::UnboundedSender<UiOutput>,
) {
    match event {
        SessionEvent::AutomaticCompactSkipped {
            session_generation,
            before,
            limit,
            reason,
            ..
        } => {
            if authoritative_generation_for_sender(&sq_tx_watch.borrow())
                == Some(session_generation)
            {
                let text = talos_conversation::format_automatic_compact_skip(reason, before, limit);
                let _ = ui_tx.send(UiOutput::Tip {
                    text,
                    kind: TipKind::Info,
                });
            }
        }
        SessionEvent::AutomaticCompactStatus {
            session_generation,
            state,
            ..
        } => {
            if authoritative_generation_for_sender(&sq_tx_watch.borrow())
                == Some(session_generation)
            {
                let active = matches!(
                    state,
                    talos_core::session::AutomaticCompactState::Started { .. }
                );
                let text = talos_conversation::format_automatic_compact_status(state);
                let _ = ui_tx.send(UiOutput::CompactionPending(active));
                if !active {
                    // Keep the typed terminal reason visible after transient tips expire.
                    // This is presentation only, not an authoritative transcript write.
                    let _ = ui_tx.send(UiOutput::Content(ContentOutput::Block {
                        source: MessageSource::System,
                        text: format!("{text}\n"),
                    }));
                }
                let _ = ui_tx.send(UiOutput::Tip {
                    text,
                    kind: TipKind::Info,
                });
            }
        }
        SessionEvent::ModelCheckpointTerminal {
            session_generation,
            operation_id,
            outcome,
            ..
        } => {
            if authoritative_generation_for_sender(&sq_tx_watch.borrow())
                == Some(session_generation)
            {
                let _ = ui_tx.send(UiOutput::Tip {
                    text: format!(
                        "Model {}",
                        talos_conversation::format_compact_status(
                            operation_id,
                            talos_core::session::CompactState::Completed {
                                outcome,
                                replayed: false
                            }
                        )
                    ),
                    kind: TipKind::Info,
                });
            }
        }
        SessionEvent::CompactStatus {
            session_generation,
            operation_id,
            state,
            ..
        } => {
            if authoritative_generation_for_sender(&sq_tx_watch.borrow())
                == Some(session_generation)
            {
                let _ = ui_tx.send(UiOutput::Tip {
                    text: talos_conversation::format_compact_status(operation_id, state),
                    kind: TipKind::Info,
                });
            }
        }
        SessionEvent::SubmissionReceipt {
            session_id,
            session_generation,
            submission_id,
            reservation_id,
            receipt_id,
            source,
            item_count,
            total_text_bytes,
            disposition,
        } => {
            handle_submission_receipt(
                engine,
                turn_state,
                boundary_submission,
                deferred_accepted,
                sq_tx_watch,
                ui_tx,
                session_id,
                session_generation,
                submission_id,
                reservation_id,
                receipt_id,
                source,
                item_count,
                total_text_bytes,
                disposition,
            );
        }
        SessionEvent::BackgroundJobTerminal { summary, .. } => {
            let _ = ui_tx.send(UiOutput::Content(ContentOutput::Block {
                source: MessageSource::System,
                text: format_background_terminal(&summary),
            }));
        }
        SessionEvent::StructuredSubmissionStarted {
            session_id,
            session_generation,
            submission,
            receipt_id,
            turn_id,
        } => {
            handle_structured_submission_started(
                engine,
                turn_state,
                ui_tx,
                session_id,
                session_generation,
                submission,
                receipt_id,
                turn_id,
            );
        }
        SessionEvent::StructuredSubmissionInjected {
            session_id,
            session_generation,
            submission,
            receipt_id,
            turn_id,
        } => {
            let matches_active_turn = matches!(
                turn_state,
                BridgeTurnState::StructuredRunning {
                    session_id: active_session,
                    session_generation: active_generation,
                    turn_id: active_turn,
                    ..
                } | BridgeTurnState::StructuredCancelling {
                    session_id: active_session,
                    session_generation: active_generation,
                    turn_id: active_turn,
                    ..
                } if active_session == &session_id
                    && *active_generation == session_generation
                    && active_turn == &turn_id
            );
            let matches_deferred = deferred_accepted.as_ref().is_some_and(|accepted| {
                accepted.session_id == session_id
                    && accepted.session_generation == session_generation
                    && accepted.submission_id == submission.id
                    && accepted.receipt_id == receipt_id
                    && accepted.submission == submission
            });
            if matches_active_turn && matches_deferred {
                emit_submission_projection(engine, ui_tx, &submission);
                deferred_accepted.take();
                if matches!(turn_state, BridgeTurnState::StructuredRunning { .. }) {
                    prepare_boundary_submission(
                        engine,
                        boundary_submission,
                        deferred_accepted,
                        sq_tx_watch,
                        *sender_generation,
                        ui_tx,
                    );
                }
            } else {
                emit_bridge_error(ui_tx, "ignored uncorrelated boundary steering injection");
            }
        }
        SessionEvent::StructuredTurnEvent {
            session_id,
            session_generation,
            source,
            submission_id,
            receipt_id,
            turn_id,
            sequence,
            payload,
        } => {
            let mut dispatch = QueuedDispatch::None;
            handle_structured_turn_event(
                engine,
                turn_state,
                deferred_accepted,
                sq_tx_watch,
                ui_tx,
                session_id,
                session_generation,
                source,
                submission_id,
                receipt_id,
                turn_id,
                sequence,
                payload,
                &mut dispatch,
                boundary_submission,
                *sender_generation,
            );
            if !matches!(dispatch, QueuedDispatch::None)
                && matches!(turn_state, BridgeTurnState::Idle)
            {
                dispatch_prepared_submission(
                    engine,
                    turn_state,
                    sq_tx_watch,
                    known_sender,
                    sender_generation,
                    ui_tx,
                    dispatch,
                )
                .await;
            }
        }
        SessionEvent::TurnEvent {
            session_id,
            turn_id,
            sequence,
            payload,
        } => {
            let dispatch = legacy_projection::handle_legacy_turn_event(
                engine,
                turn_state,
                ui_tx,
                session_id,
                turn_id,
                sequence,
                payload,
                *sender_generation,
            );
            if !matches!(dispatch, QueuedDispatch::None) {
                dispatch_prepared_submission(
                    engine,
                    turn_state,
                    sq_tx_watch,
                    known_sender,
                    sender_generation,
                    ui_tx,
                    dispatch,
                )
                .await;
            }
        }
        SessionEvent::SubmissionRejected {
            session_id,
            submission_id,
            sender_generation: rejected_generation,
            ..
        } => {
            let state = std::mem::replace(turn_state, BridgeTurnState::Idle);
            match state {
                BridgeTurnState::Submitting {
                    submission,
                    inline,
                    session_id: expected_session,
                    sender_generation: expected_generation,
                    command_sender: _,
                    cancel_requested: _,
                    last_reconcile: _,
                    reconcile_attempts: _,
                } if submission.id == submission_id
                    && expected_generation == rejected_generation
                    && expected_session
                        .as_ref()
                        .is_none_or(|expected| expected == &session_id) =>
                {
                    reject_submission(
                        engine,
                        turn_state,
                        &submission,
                        inline,
                        ui_tx,
                        "session rejected the queued submission",
                    );
                }
                other => {
                    *turn_state = other;
                }
            }
        }
        SessionEvent::SubmissionContextBudget {
            session_id,
            session_generation,
            submission_id,
            budget,
        } => {
            let correlated = matches!(turn_state,
                BridgeTurnState::AcceptedByActor {
                    session_id: active_session,
                    session_generation: active_generation,
                    submission_id: active_submission,
                    ..
                } | BridgeTurnState::StructuredRunning {
                    session_id: active_session,
                    session_generation: active_generation,
                    submission_id: active_submission,
                    ..
                } if active_session == &session_id && *active_generation == session_generation
                    && active_submission == &submission_id);
            if correlated {
                for output in engine
                    .handle_agent_event(&talos_core::message::AgentEvent::ContextBudget { budget })
                {
                    let _ = ui_tx.send(output);
                }
            }
        }
        SessionEvent::SubmissionPaused {
            session_id,
            session_generation,
            submission_id,
            receipt_id,
            reason,
        } => {
            let state = std::mem::replace(turn_state, BridgeTurnState::Idle);
            match state {
                BridgeTurnState::AcceptedByActor {
                    session_id: expected_session,
                    session_generation: expected_generation,
                    submission_id: expected_submission,
                    receipt_id: expected_receipt,
                    ..
                } if expected_session == session_id
                    && expected_generation == session_generation
                    && expected_submission == submission_id
                    && expected_receipt == receipt_id =>
                {
                    *turn_state = BridgeTurnState::PreStartPaused {
                        session_id,
                        session_generation,
                        submission_id,
                        receipt_id,
                    };
                    emit_bridge_error(
                        ui_tx,
                        &format!(
                            "accepted submission paused before Provider start ({reason:?}); press cancel to terminalize it without execution"
                        ),
                    );
                }
                BridgeTurnState::AcceptedByActor {
                    session_id: expected_session,
                    session_generation: expected_generation,
                    submission_id: expected_submission,
                    receipt_id: expected_receipt,
                    submission,
                    projected,
                    cancel_requested,
                } if expected_session == session_id
                    && expected_generation == session_generation
                    && (expected_submission != submission_id || expected_receipt != receipt_id) =>
                {
                    if deferred_accepted.is_none() {
                        *deferred_accepted = Some(DeferredAcceptedSubmission {
                            session_id: expected_session,
                            session_generation: expected_generation,
                            submission_id: expected_submission.clone(),
                            receipt_id: expected_receipt,
                            submission,
                            projected,
                            cancel_requested,
                        });
                    }
                    *turn_state = BridgeTurnState::PreStartPaused {
                        session_id,
                        session_generation,
                        submission_id: submission_id.clone(),
                        receipt_id,
                    };
                    emit_bridge_error(
                        ui_tx,
                        &format!(
                            "older retained submission {submission_id} paused before {expected_submission}; press cancel to terminalize the paused identity and continue"
                        ),
                    );
                }
                other => {
                    *turn_state = other;
                }
            }
        }
        SessionEvent::SubmissionResolved {
            session_id,
            session_generation,
            submission_id,
            receipt_id,
            state: PendingSubmissionState::TerminalCancelled,
        } => {
            let state = std::mem::replace(turn_state, BridgeTurnState::Idle);
            let matches = matches!(
                &state,
                BridgeTurnState::PreStartPaused {
                    session_id: expected_session,
                    session_generation: expected_generation,
                    submission_id: expected_submission,
                    receipt_id: expected_receipt,
                } | BridgeTurnState::PreStartCancelling {
                    session_id: expected_session,
                    session_generation: expected_generation,
                    submission_id: expected_submission,
                    receipt_id: expected_receipt,
                } if expected_session == &session_id
                    && *expected_generation == session_generation
                    && expected_submission == &submission_id
                    && expected_receipt == &receipt_id
            );
            if !matches {
                *turn_state = state;
                emit_bridge_error(ui_tx, "ignored stale paused-submission resolution");
                return;
            }
            clear_submission_preview(engine, ui_tx, &submission_id);
            *turn_state = deferred_accepted.take().map_or(
                BridgeTurnState::Idle,
                DeferredAcceptedSubmission::into_turn_state,
            );
            send_bridge_stream(
                ui_tx,
                MessageSource::System,
                format!(
                    "[System] Cancelled paused submission {submission_id} before Provider execution.\n"
                ),
            );
            if matches!(turn_state, BridgeTurnState::Idle) {
                dispatch_prepared_submission(
                    engine,
                    turn_state,
                    sq_tx_watch,
                    known_sender,
                    sender_generation,
                    ui_tx,
                    QueuedDispatch::CurrentRoute,
                )
                .await;
            }
        }
        SessionEvent::SubmissionResolved {
            session_id,
            session_generation,
            submission_id,
            receipt_id,
            state: PendingSubmissionState::TerminalError,
        } => {
            let matches_active = matches!(turn_state,
                BridgeTurnState::AcceptedByActor {
                    session_id: expected_session, session_generation: expected_generation,
                    submission_id: expected_submission, receipt_id: expected_receipt, ..
                } | BridgeTurnState::PreStartPaused {
                    session_id: expected_session, session_generation: expected_generation,
                    submission_id: expected_submission, receipt_id: expected_receipt,
                } if expected_session == &session_id && *expected_generation == session_generation
                    && expected_submission == &submission_id && expected_receipt == &receipt_id
            );
            let matches_deferred = deferred_accepted.as_ref().is_some_and(|accepted| {
                accepted.session_id == session_id
                    && accepted.session_generation == session_generation
                    && accepted.submission_id == submission_id
                    && accepted.receipt_id == receipt_id
            });
            if matches_active || matches_deferred {
                clear_submission_preview(engine, ui_tx, &submission_id);
                if matches_active {
                    *turn_state = deferred_accepted.take().map_or(
                        BridgeTurnState::PreStartFailed,
                        DeferredAcceptedSubmission::into_turn_state,
                    );
                }
                if matches_deferred {
                    deferred_accepted.take();
                }
                emit_bridge_error(
                    ui_tx,
                    "submission failed before model visibility; the input was not executed or automatically retried; review the failure and submit it again explicitly",
                );
            } else {
                emit_bridge_error(ui_tx, "ignored stale boundary-submission resolution");
            }
        }
        SessionEvent::SubmissionResolved { .. } => {
            emit_bridge_error(
                ui_tx,
                "ignored unsupported paused-submission terminal state",
            );
        }
        SessionEvent::SubmissionQueued { .. } | SessionEvent::SubmissionStarted { .. } => {
            // Compatibility projections only. Durable SubmissionReceipt,
            // StructuredSubmissionStarted and StructuredTurnEvent own transfer,
            // visible ordering and lifecycle authority.
        }
        SessionEvent::Error { message } => {
            emit_bridge_error(ui_tx, &message);
        }
        _ => {}
    }
}

#[allow(clippy::too_many_arguments)]
fn handle_submission_receipt(
    engine: &mut ConversationEngine,
    turn_state: &mut BridgeTurnState,
    boundary_submission: &mut Option<BoundarySubmission>,
    deferred_accepted: &mut Option<DeferredAcceptedSubmission>,
    _sq_tx_watch: &tokio::sync::watch::Receiver<tokio::sync::mpsc::Sender<SessionOp>>,
    ui_tx: &tokio::sync::mpsc::UnboundedSender<UiOutput>,
    session_id: String,
    session_generation: u64,
    submission_id: String,
    reservation_id: String,
    receipt_id: String,
    source: SubmissionSource,
    item_count: usize,
    total_text_bytes: usize,
    disposition: SubmissionReceiptDisposition,
) {
    if let Some(boundary) = boundary_submission.take() {
        let metadata_matches = boundary.submission.id == submission_id
            && reservation_id == format!("reservation:{}", boundary.submission.id)
            && boundary.submission.sender_generation == session_generation
            && boundary.sender_generation == session_generation
            && source == SubmissionSource::User
            && item_count == boundary.submission.items.len()
            && total_text_bytes == boundary.submission.total_text_bytes();
        if !metadata_matches {
            *boundary_submission = Some(boundary);
            emit_bridge_error(ui_tx, "ignored mismatched boundary submission receipt");
            return;
        }
        match disposition {
            SubmissionReceiptDisposition::AcceptedPending
            | SubmissionReceiptDisposition::AlreadyAccepted {
                state:
                    PendingSubmissionState::AcceptedPending | PendingSubmissionState::PausedPending,
                ..
            } => {
                if receipt_id.is_empty()
                    || !engine.commit_prepared_steering_with_preview(&submission_id)
                {
                    *boundary_submission = Some(boundary);
                    emit_bridge_error(
                        ui_tx,
                        "boundary receipt did not match the frozen Engine reservation",
                    );
                    return;
                }
                let _ = ui_tx.send(UiOutput::SteeringQueueSnapshot(
                    engine.steering_queue_snapshot(),
                ));
                let _ = ui_tx.send(UiOutput::Status(engine.status_snapshot()));
                let accepted = DeferredAcceptedSubmission {
                    session_id,
                    session_generation,
                    submission_id,
                    receipt_id,
                    submission: boundary.submission,
                    projected: false,
                    cancel_requested: boundary.cancel_requested,
                };
                match boundary.continuation_allowed {
                    Some(true) => *turn_state = accepted.into_turn_state(),
                    Some(false) => {
                        *turn_state = accepted.into_paused_state();
                        emit_bridge_error(
                            ui_tx,
                            "accepted steering is paused before execution; press Esc to cancel this retained input",
                        );
                    }
                    None => *deferred_accepted = Some(accepted),
                }
            }
            SubmissionReceiptDisposition::NotAccepted
            | SubmissionReceiptDisposition::Rejected { .. } => {
                engine.rollback_prepared_steering(&submission_id);
                *boundary_submission = Some(boundary);
                emit_bridge_error(
                    ui_tx,
                    "boundary submission was not accepted; input was retained",
                );
            }
            SubmissionReceiptDisposition::AlreadyAccepted { state, .. } => {
                *boundary_submission = Some(boundary);
                emit_bridge_error(
                    ui_tx,
                    &format!("boundary submission custody recovered in terminal state {state:?}"),
                );
            }
        }
        return;
    }
    let state = std::mem::replace(turn_state, BridgeTurnState::Idle);
    let BridgeTurnState::Submitting {
        submission,
        inline,
        session_id: expected_session,
        sender_generation,
        command_sender,
        cancel_requested,
        last_reconcile,
        reconcile_attempts,
    } = state
    else {
        *turn_state = state;
        return;
    };

    let metadata_matches = submission.id == submission_id
        && reservation_id == format!("reservation:{}", submission.id)
        && submission.sender_generation == session_generation
        && sender_generation == session_generation
        && source == submission.source
        && source == SubmissionSource::User
        && item_count == submission.items.len()
        && total_text_bytes == submission.total_text_bytes()
        && expected_session
            .as_ref()
            .is_none_or(|expected| expected == &session_id);
    if !metadata_matches {
        *turn_state = BridgeTurnState::Submitting {
            submission,
            inline,
            session_id: expected_session,
            sender_generation,
            command_sender,
            cancel_requested,
            last_reconcile,
            reconcile_attempts,
        };
        emit_bridge_error(ui_tx, "ignored mismatched durable submission receipt");
        return;
    }

    match disposition {
        SubmissionReceiptDisposition::AcceptedPending
        | SubmissionReceiptDisposition::AlreadyAccepted {
            state: PendingSubmissionState::AcceptedPending | PendingSubmissionState::PausedPending,
            ..
        } => {
            if receipt_id.is_empty() {
                *turn_state = BridgeTurnState::Submitting {
                    submission,
                    inline,
                    session_id: Some(session_id),
                    sender_generation,
                    command_sender,
                    cancel_requested,
                    last_reconcile,
                    reconcile_attempts,
                };
                emit_bridge_error(
                    ui_tx,
                    "ignored an accepted submission receipt without identity",
                );
                return;
            }
            if !commit_actor_custody(engine, ui_tx, &submission) {
                *turn_state = BridgeTurnState::PausedAfterFailure;
                return;
            }
            *turn_state = BridgeTurnState::AcceptedByActor {
                session_id,
                session_generation,
                submission_id,
                receipt_id,
                submission,
                projected: false,
                cancel_requested,
            };
        }
        SubmissionReceiptDisposition::AlreadyAccepted { state, .. } => {
            if !commit_actor_custody(engine, ui_tx, &submission) {
                *turn_state = BridgeTurnState::PausedAfterFailure;
                return;
            }
            clear_submission_preview(engine, ui_tx, &submission.id);
            *turn_state = BridgeTurnState::PausedAfterFailure;
            emit_bridge_error(
                ui_tx,
                &format!(
                    "submission custody was recovered in terminal or running state {state:?}; reload the session before continuing"
                ),
            );
        }
        SubmissionReceiptDisposition::NotAccepted => {
            reject_submission(
                engine,
                turn_state,
                &submission,
                inline,
                ui_tx,
                "the session authoritatively reported that the queued submission was not accepted",
            );
        }
        SubmissionReceiptDisposition::Rejected { reason } => {
            reject_submission(
                engine,
                turn_state,
                &submission,
                inline,
                ui_tx,
                &format!("the session rejected the queued submission ({reason:?})"),
            );
        }
    }
}

// An authoritative refusal returns an inline message to the editor, never
// to the next route. Commit only the matching frozen prefix back to the user.
// A missing receipt is not a refusal and remains in reconciliation.
fn reject_submission(
    engine: &mut ConversationEngine,
    turn_state: &mut BridgeTurnState,
    submission: &StructuredSubmission,
    inline: bool,
    ui_tx: &tokio::sync::mpsc::UnboundedSender<UiOutput>,
    reason: &str,
) {
    *turn_state = BridgeTurnState::PausedAfterFailure;
    if !inline {
        engine.rollback_prepared_steering(&submission.id);
        emit_bridge_error(ui_tx, &format!("{reason}; input was retained"));
        return;
    }
    if let [item] = submission.items.as_slice()
        && engine.commit_prepared_steering(&submission.id)
    {
        if !engine.has_steering() {
            *turn_state = BridgeTurnState::Idle;
        }
        let _ = ui_tx.send(UiOutput::SteeringQueueSnapshot(
            engine.steering_queue_snapshot(),
        ));
        let _ = ui_tx.send(UiOutput::Status(engine.status_snapshot()));
        let _ = ui_tx.send(UiOutput::RestoreImageDraft {
            text: item.text_runs().collect(),
            images: vec![],
        });
        emit_bridge_error(
            ui_tx,
            &format!("{reason}; attach the images again before retrying"),
        );
    } else {
        emit_bridge_error(
            ui_tx,
            "submission refusal did not match the frozen image message",
        );
    }
}

fn commit_actor_custody(
    engine: &mut ConversationEngine,
    ui_tx: &tokio::sync::mpsc::UnboundedSender<UiOutput>,
    submission: &StructuredSubmission,
) -> bool {
    if !engine.commit_prepared_steering_with_preview(&submission.id) {
        emit_bridge_error(
            ui_tx,
            "durable receipt did not match the frozen Engine reservation",
        );
        return false;
    }
    let _ = ui_tx.send(UiOutput::SteeringQueueSnapshot(
        engine.steering_queue_snapshot(),
    ));
    let _ = ui_tx.send(UiOutput::Status(engine.status_snapshot()));
    true
}

fn reset_submission_preview(
    engine: &mut ConversationEngine,
    ui_tx: &tokio::sync::mpsc::UnboundedSender<UiOutput>,
) {
    engine.reset_accepted_steering_preview();
    let _ = ui_tx.send(UiOutput::SteeringQueueSnapshot(
        engine.steering_queue_snapshot(),
    ));
    let _ = ui_tx.send(UiOutput::Status(engine.status_snapshot()));
}

fn clear_submission_preview(
    engine: &mut ConversationEngine,
    ui_tx: &tokio::sync::mpsc::UnboundedSender<UiOutput>,
    submission_id: &str,
) {
    engine.clear_accepted_steering_preview(submission_id);
    let _ = ui_tx.send(UiOutput::SteeringQueueSnapshot(
        engine.steering_queue_snapshot(),
    ));
    let _ = ui_tx.send(UiOutput::Status(engine.status_snapshot()));
}

fn emit_submission_projection(
    engine: &mut ConversationEngine,
    ui_tx: &tokio::sync::mpsc::UnboundedSender<UiOutput>,
    submission: &StructuredSubmission,
) {
    clear_submission_preview(engine, ui_tx, &submission.id);
    for item in &submission.items {
        let _ = ui_tx.send(engine.start_submission_item(item));
    }
}

#[allow(clippy::too_many_arguments)]
fn handle_structured_submission_started(
    engine: &mut ConversationEngine,
    turn_state: &mut BridgeTurnState,
    ui_tx: &tokio::sync::mpsc::UnboundedSender<UiOutput>,
    session_id: String,
    session_generation: u64,
    submission: StructuredSubmission,
    receipt_id: String,
    turn_id: String,
) {
    if submission.sender_generation != session_generation
        || submission.source == SubmissionSource::Compatibility
        || submission.validate().is_err()
        || receipt_id.is_empty()
        || turn_id.is_empty()
    {
        emit_bridge_error(ui_tx, "ignored invalid structured submission projection");
        return;
    }

    if submission.source == SubmissionSource::Scheduler
        && matches!(turn_state, BridgeTurnState::Idle)
    {
        emit_submission_projection(engine, ui_tx, &submission);
        return;
    }

    let BridgeTurnState::AcceptedByActor {
        session_id: expected_session,
        session_generation: expected_generation,
        submission_id: expected_submission,
        receipt_id: expected_receipt,
        submission: expected_payload,
        projected,
        ..
    } = turn_state
    else {
        emit_bridge_error(
            ui_tx,
            "ignored uncorrelated structured submission projection",
        );
        return;
    };

    if expected_session != &session_id || *expected_generation != session_generation {
        emit_bridge_error(ui_tx, "ignored stale structured submission projection");
        return;
    }

    let matches_expected = expected_submission == &submission.id && expected_receipt == &receipt_id;
    if matches_expected {
        if expected_payload != &submission {
            emit_bridge_error(
                ui_tx,
                "ignored conflicting structured submission projection",
            );
            return;
        }
        if !*projected {
            emit_submission_projection(engine, ui_tx, &submission);
            *projected = true;
        }
        return;
    }

    let retained_predecessor =
        expected_submission != &submission.id && expected_receipt != &receipt_id;
    if !retained_predecessor {
        emit_bridge_error(ui_tx, "ignored mismatched structured submission projection");
        return;
    }
    emit_submission_projection(engine, ui_tx, &submission);
}

#[allow(clippy::too_many_arguments)]
fn handle_structured_turn_event(
    engine: &mut ConversationEngine,
    turn_state: &mut BridgeTurnState,
    deferred_accepted: &mut Option<DeferredAcceptedSubmission>,
    sq_tx_watch: &tokio::sync::watch::Receiver<tokio::sync::mpsc::Sender<SessionOp>>,
    ui_tx: &tokio::sync::mpsc::UnboundedSender<UiOutput>,
    session_id: String,
    session_generation: u64,
    source: SubmissionSource,
    submission_id: String,
    receipt_id: String,
    turn_id: String,
    sequence: u64,
    payload: TurnEventPayload,
    queued_dispatch: &mut QueuedDispatch,
    boundary_submission: &mut Option<BoundarySubmission>,
    sender_generation: u64,
) {
    let state = std::mem::replace(turn_state, BridgeTurnState::Idle);
    match payload {
        TurnEventPayload::Started => match state {
            BridgeTurnState::Idle
                if source == SubmissionSource::Scheduler
                    && sequence == 0
                    && !submission_id.is_empty()
                    && !receipt_id.is_empty()
                    && !turn_id.is_empty() =>
            {
                for output in engine.handle_turn_started() {
                    let _ = ui_tx.send(output);
                }
                *turn_state = BridgeTurnState::StructuredRunning {
                    session_id,
                    session_generation,
                    submission_id,
                    receipt_id,
                    turn_id,
                    next_structured_sequence: 1,
                    next_legacy_sequence: 1,
                    progress_mode: ProgressMode::Unknown,
                };
            }
            BridgeTurnState::AcceptedByActor {
                session_id: expected_session,
                session_generation: expected_generation,
                submission_id: expected_submission,
                receipt_id: expected_receipt,
                submission,
                projected,
                cancel_requested,
            } if source == SubmissionSource::User
                && expected_session == session_id
                && expected_generation == session_generation
                && expected_submission == submission_id
                && expected_receipt == receipt_id
                && sequence == 0 =>
            {
                if !projected {
                    emit_submission_projection(engine, ui_tx, &submission);
                }
                for output in engine.handle_turn_started() {
                    let _ = ui_tx.send(output);
                }
                if cancel_requested {
                    if send_targeted_interrupt(sq_tx_watch, session_generation, &turn_id, ui_tx) {
                        *turn_state = BridgeTurnState::StructuredCancelling {
                            session_id,
                            session_generation,
                            submission_id,
                            receipt_id,
                            turn_id,
                            next_structured_sequence: 1,
                            next_legacy_sequence: 1,
                            progress_mode: ProgressMode::Unknown,
                        };
                    } else {
                        *turn_state = BridgeTurnState::StructuredRunning {
                            session_id,
                            session_generation,
                            submission_id,
                            receipt_id,
                            turn_id,
                            next_structured_sequence: 1,
                            next_legacy_sequence: 1,
                            progress_mode: ProgressMode::Unknown,
                        };
                    }
                } else {
                    *turn_state = BridgeTurnState::StructuredRunning {
                        session_id,
                        session_generation,
                        submission_id,
                        receipt_id,
                        turn_id,
                        next_structured_sequence: 1,
                        next_legacy_sequence: 1,
                        progress_mode: ProgressMode::Unknown,
                    };
                }
            }
            BridgeTurnState::AcceptedByActor {
                session_id: expected_session,
                session_generation: expected_generation,
                submission_id: expected_submission,
                receipt_id: expected_receipt,
                submission: expected_payload,
                projected,
                cancel_requested,
            } if source != SubmissionSource::Compatibility
                && expected_session == session_id
                && expected_generation == session_generation
                && sequence == 0
                && !receipt_id.is_empty()
                && (expected_submission != submission_id || expected_receipt != receipt_id) =>
            {
                if deferred_accepted.is_some() {
                    *turn_state = BridgeTurnState::AcceptedByActor {
                        session_id: expected_session,
                        session_generation: expected_generation,
                        submission_id: expected_submission,
                        receipt_id: expected_receipt,
                        submission: expected_payload,
                        projected,
                        cancel_requested,
                    };
                    emit_bridge_error(
                        ui_tx,
                        "cannot adopt more than one retained submission lifecycle at a time",
                    );
                    return;
                }
                *deferred_accepted = Some(DeferredAcceptedSubmission {
                    session_id: expected_session,
                    session_generation: expected_generation,
                    submission_id: expected_submission,
                    receipt_id: expected_receipt,
                    submission: expected_payload,
                    projected,
                    cancel_requested,
                });
                for output in engine.handle_turn_started() {
                    let _ = ui_tx.send(output);
                }
                *turn_state = BridgeTurnState::StructuredRunning {
                    session_id,
                    session_generation,
                    submission_id,
                    receipt_id,
                    turn_id,
                    next_structured_sequence: 1,
                    next_legacy_sequence: 1,
                    progress_mode: ProgressMode::Unknown,
                };
            }
            other => {
                *turn_state = other;
                emit_bridge_error(ui_tx, "ignored stale structured turn start");
            }
        },
        TurnEventPayload::Progress { event } => {
            let (matches, should_emit, next_state) = match state {
                BridgeTurnState::StructuredRunning {
                    session_id: expected_session,
                    session_generation: expected_generation,
                    submission_id: expected_submission,
                    receipt_id: expected_receipt,
                    turn_id: expected_turn,
                    mut next_structured_sequence,
                    next_legacy_sequence,
                    mut progress_mode,
                } => {
                    let matches = expected_session == session_id
                        && expected_generation == session_generation
                        && expected_submission == submission_id
                        && expected_receipt == receipt_id
                        && expected_turn == turn_id
                        && next_structured_sequence == sequence;
                    let should_emit = matches && progress_mode != ProgressMode::Legacy;
                    if matches {
                        next_structured_sequence = next_structured_sequence.saturating_add(1);
                        if progress_mode == ProgressMode::Unknown {
                            progress_mode = ProgressMode::Structured;
                        }
                    }
                    (
                        matches,
                        should_emit,
                        BridgeTurnState::StructuredRunning {
                            session_id: expected_session,
                            session_generation: expected_generation,
                            submission_id: expected_submission,
                            receipt_id: expected_receipt,
                            turn_id: expected_turn,
                            next_structured_sequence,
                            next_legacy_sequence,
                            progress_mode,
                        },
                    )
                }
                BridgeTurnState::StructuredCancelling {
                    session_id: expected_session,
                    session_generation: expected_generation,
                    submission_id: expected_submission,
                    receipt_id: expected_receipt,
                    turn_id: expected_turn,
                    mut next_structured_sequence,
                    next_legacy_sequence,
                    mut progress_mode,
                } => {
                    let matches = expected_session == session_id
                        && expected_generation == session_generation
                        && expected_submission == submission_id
                        && expected_receipt == receipt_id
                        && expected_turn == turn_id
                        && next_structured_sequence == sequence;
                    let should_emit = matches && progress_mode != ProgressMode::Legacy;
                    if matches {
                        next_structured_sequence = next_structured_sequence.saturating_add(1);
                        if progress_mode == ProgressMode::Unknown {
                            progress_mode = ProgressMode::Structured;
                        }
                    }
                    (
                        matches,
                        should_emit,
                        BridgeTurnState::StructuredCancelling {
                            session_id: expected_session,
                            session_generation: expected_generation,
                            submission_id: expected_submission,
                            receipt_id: expected_receipt,
                            turn_id: expected_turn,
                            next_structured_sequence,
                            next_legacy_sequence,
                            progress_mode,
                        },
                    )
                }
                other => (false, false, other),
            };
            *turn_state = next_state;
            if !matches {
                emit_bridge_error(ui_tx, "ignored stale or out-of-order structured progress");
            } else if should_emit && !matches!(event, AgentEvent::Error { .. }) {
                for output in engine.handle_agent_event(&event) {
                    let _ = ui_tx.send(output);
                }
                if matches!(
                    event,
                    AgentEvent::TurnEnd {
                        stop_reason: talos_core::message::StopReason::ToolUse,
                        ..
                    }
                ) {
                    prepare_boundary_submission(
                        engine,
                        boundary_submission,
                        deferred_accepted,
                        sq_tx_watch,
                        sender_generation,
                        ui_tx,
                    );
                }
            }
        }
        TurnEventPayload::Completed { status } => {
            let cancellation_requested =
                matches!(&state, BridgeTurnState::StructuredCancelling { .. });
            let matching = match &state {
                BridgeTurnState::StructuredRunning {
                    session_id: expected_session,
                    session_generation: expected_generation,
                    submission_id: expected_submission,
                    receipt_id: expected_receipt,
                    turn_id: expected_turn,
                    next_structured_sequence,
                    ..
                }
                | BridgeTurnState::StructuredCancelling {
                    session_id: expected_session,
                    session_generation: expected_generation,
                    submission_id: expected_submission,
                    receipt_id: expected_receipt,
                    turn_id: expected_turn,
                    next_structured_sequence,
                    ..
                } => {
                    expected_session == &session_id
                        && *expected_generation == session_generation
                        && expected_submission == &submission_id
                        && expected_receipt == &receipt_id
                        && expected_turn == &turn_id
                        && *next_structured_sequence == sequence
                }
                _ => false,
            };
            if !matching {
                *turn_state = state;
                emit_bridge_error(ui_tx, "ignored stale or out-of-order structured completion");
                return;
            }
            for output in engine.handle_turn_completed(&status) {
                let _ = ui_tx.send(output);
            }
            let continuation_allowed =
                completion_allows_queued_continuation(&status, cancellation_requested);
            if let Some(boundary) = boundary_submission.as_mut() {
                boundary.continuation_allowed = Some(continuation_allowed);
            }
            *turn_state = if continuation_allowed {
                deferred_accepted.take().map_or(
                    BridgeTurnState::Idle,
                    DeferredAcceptedSubmission::into_turn_state,
                )
            } else {
                deferred_accepted.take().map_or(
                    if continuation_allowed { BridgeTurnState::Idle } else { BridgeTurnState::PausedAfterFailure },
                    |accepted| {
                        emit_bridge_error(ui_tx, "accepted steering is paused before execution; press Esc to cancel this retained input");
                        accepted.into_paused_state()
                    },
                )
            };
            let _ = ui_tx.send(UiOutput::SteeringQueueSnapshot(
                engine.steering_queue_snapshot(),
            ));
            if continuation_allowed {
                *queued_dispatch = if cancellation_requested {
                    QueuedDispatch::Generation(session_generation)
                } else {
                    QueuedDispatch::CurrentRoute
                };
            }
        }
        _ => {
            *turn_state = state;
        }
    }
}

#[cfg(test)]
mod completion_continuation_tests {
    use super::*;

    #[tokio::test]
    async fn submission_budget_requires_all_identity_fields_before_and_after_start() {
        for started in [false, true] {
            for mismatch in 0..4 {
                let (mut sender, mut commands) = tokio::sync::mpsc::channel(8);
                let (_watch_tx, watch_rx) = tokio::sync::watch::channel(sender.clone());
                let (ui_tx, mut ui_rx) = tokio::sync::mpsc::unbounded_channel();
                let mut engine = ConversationEngine::new("model".into(), "provider".into());
                engine.enqueue_steering("test request".into());
                let submission = engine.prepare_steering_submission().expect("submission");
                let mut state = if started {
                    BridgeTurnState::StructuredRunning {
                        session_id: "session".into(),
                        session_generation: 7,
                        submission_id: "submission".into(),
                        receipt_id: "receipt".into(),
                        turn_id: "turn".into(),
                        next_structured_sequence: 1,
                        next_legacy_sequence: 1,
                        progress_mode: ProgressMode::Unknown,
                    }
                } else {
                    BridgeTurnState::AcceptedByActor {
                        session_id: "session".into(),
                        session_generation: 7,
                        submission_id: "submission".into(),
                        receipt_id: "receipt".into(),
                        submission,
                        projected: false,
                        cancel_requested: false,
                    }
                };
                let budget = talos_core::message::ContextBudget {
                    estimated_tokens: 128006,
                    limit: Some(128000),
                    omitted_tool_exchanges: 0,
                };
                handle_session_event(
                    SessionEvent::SubmissionContextBudget {
                        session_id: if mismatch == 1 { "other" } else { "session" }.into(),
                        session_generation: if mismatch == 2 { 8 } else { 7 },
                        submission_id: if mismatch == 3 { "other" } else { "submission" }.into(),
                        budget,
                    },
                    &mut engine,
                    &mut state,
                    &mut None,
                    &mut None,
                    &watch_rx,
                    &mut sender,
                    &mut 7,
                    &ui_tx,
                )
                .await;
                assert_eq!(
                    engine.status_snapshot().context_budget,
                    (mismatch == 0).then_some(budget)
                );
                assert_eq!(ui_rx.try_recv().is_ok(), mismatch == 0);
                assert!(commands.try_recv().is_err());
            }
        }
    }

    #[test]
    fn only_success_or_requested_cancellation_allows_queued_continuation() {
        let success = TurnCompletionStatus::Success {
            final_text: String::new(),
            new_messages: Vec::new(),
        };
        assert!(completion_allows_queued_continuation(&success, false));
        assert!(completion_allows_queued_continuation(
            &TurnCompletionStatus::Cancelled,
            true
        ));
        assert!(!completion_allows_queued_continuation(
            &TurnCompletionStatus::Cancelled,
            false
        ));
        assert!(!completion_allows_queued_continuation(
            &TurnCompletionStatus::Error {
                message: "provider failed".into(),
            },
            true
        ));
    }

    #[tokio::test]
    async fn generation_change_after_esc_retains_queue_without_cross_generation_submit() {
        let (generation_eight, mut generation_eight_rx) = tokio::sync::mpsc::channel(4);
        crate::session_transition::register_generation_bound_sender(&generation_eight, 8);
        let (_watch_tx, watch_rx) = tokio::sync::watch::channel(generation_eight.clone());
        let (ui_tx, mut ui_rx) = tokio::sync::mpsc::unbounded_channel();
        let mut engine = ConversationEngine::new("model".into(), "provider".into());
        engine.enqueue_steering("generation-seven-queued".into());
        let mut turn_state = BridgeTurnState::Idle;
        let mut known_sender = generation_eight;
        let mut sender_generation = 8;

        dispatch_prepared_submission(
            &mut engine,
            &mut turn_state,
            &watch_rx,
            &mut known_sender,
            &mut sender_generation,
            &ui_tx,
            QueuedDispatch::Generation(7),
        )
        .await;

        assert!(matches!(turn_state, BridgeTurnState::PausedAfterFailure));
        assert_eq!(engine.steering_queue_snapshot().total_count, 1);
        assert!(generation_eight_rx.try_recv().is_err());
        assert!(matches!(
            ui_rx.try_recv(),
            Ok(UiOutput::Content(ContentOutput::Block {
                source: MessageSource::Error,
                text,
            })) if text.contains("session generation changed after cancellation")
        ));
    }
}

#[cfg(test)]
mod boundary_submission_tests {
    use super::*;

    #[test]
    fn prestart_terminalization_does_not_relax_started_failure_guard() {
        assert!(!BridgeTurnState::PreStartFailed.blocks_session_mutation());
        assert!(BridgeTurnState::PausedAfterFailure.blocks_session_mutation());
        assert!(!BridgeTurnState::PreStartFailed.accepts_queued_input());
    }

    #[tokio::test]
    async fn unacknowledged_boundary_resolution_releases_waiting_identity() {
        for receipt_matches in [false, true] {
            let (mut sender, mut commands) = tokio::sync::mpsc::channel(8);
            let (_watch_tx, watch_rx) = tokio::sync::watch::channel(sender.clone());
            let (ui_tx, _ui_rx) = tokio::sync::mpsc::unbounded_channel();
            let mut engine = ConversationEngine::new("model".into(), "provider".into());
            let mut state = BridgeTurnState::PreStartPaused {
                session_id: "session".into(),
                session_generation: 7,
                submission_id: "steering".into(),
                receipt_id: "receipt".into(),
            };
            let mut deferred = None;
            let mut boundary = None;
            let mut generation = 7;
            handle_session_event(
                SessionEvent::SubmissionResolved {
                    session_id: "session".into(),
                    session_generation: 7,
                    submission_id: "steering".into(),
                    receipt_id: if receipt_matches { "receipt" } else { "stale" }.into(),
                    state: PendingSubmissionState::TerminalError,
                },
                &mut engine,
                &mut state,
                &mut deferred,
                &mut boundary,
                &watch_rx,
                &mut sender,
                &mut generation,
                &ui_tx,
            )
            .await;
            if receipt_matches {
                assert!(matches!(state, BridgeTurnState::PreStartFailed));
            } else {
                assert!(matches!(state, BridgeTurnState::PreStartPaused { .. }));
            }
            assert!(
                commands.try_recv().is_err(),
                "must not retry ambiguous handoff"
            );
        }
    }

    #[test]
    fn accepted_uninjected_input_remains_cancellable_before_or_after_terminal_receipt() {
        for receipt_first in [false, true] {
            for cancelled in [false, true] {
                let (sender, mut commands) = tokio::sync::mpsc::channel(8);
                crate::session_transition::register_generation_bound_sender(&sender, 7);
                let (_watch_tx, watch_rx) = tokio::sync::watch::channel(sender);
                let (ui_tx, mut ui_rx) = tokio::sync::mpsc::unbounded_channel();
                let mut engine = ConversationEngine::new("model".into(), "provider".into());
                engine.enqueue_steering("retained".into());
                let mut boundary = None;
                let mut deferred = None;
                prepare_boundary_submission(
                    &mut engine,
                    &mut boundary,
                    &mut deferred,
                    &watch_rx,
                    7,
                    &ui_tx,
                );
                let SessionOp::SubmitStructured { submission } =
                    commands.try_recv().expect("submit")
                else {
                    panic!("structured submit");
                };
                let mut state = BridgeTurnState::StructuredRunning {
                    session_id: "session".into(),
                    session_generation: 7,
                    submission_id: "original".into(),
                    receipt_id: "original-receipt".into(),
                    turn_id: "turn".into(),
                    next_structured_sequence: 1,
                    next_legacy_sequence: 1,
                    progress_mode: ProgressMode::Unknown,
                };
                if cancelled {
                    request_cancel(&mut state, &watch_rx, &ui_tx);
                    assert!(matches!(
                        commands.try_recv(),
                        Ok(SessionOp::InterruptTurn { .. })
                    ));
                }
                let receive =
                    |engine: &mut ConversationEngine,
                     state: &mut BridgeTurnState,
                     boundary: &mut Option<BoundarySubmission>,
                     deferred: &mut Option<DeferredAcceptedSubmission>| {
                        handle_submission_receipt(
                            engine,
                            state,
                            boundary,
                            deferred,
                            &watch_rx,
                            &ui_tx,
                            "session".into(),
                            7,
                            submission.id.clone(),
                            format!("reservation:{}", submission.id),
                            "receipt".into(),
                            SubmissionSource::User,
                            submission.items.len(),
                            submission.total_text_bytes(),
                            SubmissionReceiptDisposition::AcceptedPending,
                        );
                    };
                if receipt_first {
                    receive(&mut engine, &mut state, &mut boundary, &mut deferred);
                }
                let mut dispatch = QueuedDispatch::None;
                handle_structured_turn_event(
                    &mut engine,
                    &mut state,
                    &mut deferred,
                    &watch_rx,
                    &ui_tx,
                    "session".into(),
                    7,
                    SubmissionSource::User,
                    "original".into(),
                    "original-receipt".into(),
                    "turn".into(),
                    1,
                    TurnEventPayload::Completed {
                        status: if cancelled {
                            TurnCompletionStatus::Cancelled
                        } else {
                            TurnCompletionStatus::Error {
                                message: "fixture failure".into(),
                            }
                        },
                    },
                    &mut dispatch,
                    &mut boundary,
                    7,
                );
                if !receipt_first {
                    receive(&mut engine, &mut state, &mut boundary, &mut deferred);
                }
                // Actor custody must not erase a still-unexecuted user message
                // from the queue shown by the TUI, including paused/error paths.
                let mut displayed_queue = None;
                while let Ok(output) = ui_rx.try_recv() {
                    if let UiOutput::SteeringQueueSnapshot(snapshot) = output {
                        displayed_queue = Some(snapshot);
                    }
                }
                let displayed_queue = displayed_queue.expect("queue presentation after receipt");
                assert!(
                    displayed_queue
                        .entries
                        .iter()
                        .any(|entry| entry.text == "retained"),
                    "accepted but uninjected input disappeared: receipt_first={receipt_first}, cancelled={cancelled}"
                );
                if cancelled {
                    assert!(
                        matches!(&state, BridgeTurnState::AcceptedByActor { submission_id, .. } if submission_id == &submission.id)
                    );
                    continue;
                }
                assert!(
                    matches!(&state, BridgeTurnState::PreStartPaused { submission_id, .. } if submission_id == &submission.id)
                );
                request_cancel(&mut state, &watch_rx, &ui_tx);
                assert!(
                    matches!(commands.try_recv(), Ok(SessionOp::CancelPausedSubmission { submission_id, session_generation: 7 }) if submission_id == submission.id)
                );
                assert!(matches!(state, BridgeTurnState::PreStartCancelling { .. }));
            }
        }
    }

    #[tokio::test]
    async fn injection_acknowledgement_submits_later_queued_input_without_ending_turn() {
        let (mut sender, mut commands) = tokio::sync::mpsc::channel(8);
        crate::session_transition::register_generation_bound_sender(&sender, 7);
        let (_watch_tx, watch_rx) = tokio::sync::watch::channel(sender.clone());
        let (ui_tx, _ui_rx) = tokio::sync::mpsc::unbounded_channel();
        let mut engine = ConversationEngine::new("model".into(), "provider".into());
        engine.enqueue_steering("first".into());
        let mut submission = engine.prepare_steering_submission().expect("first batch");
        submission.sender_generation = 7;
        assert!(engine.commit_prepared_steering_with_preview(&submission.id));
        engine.enqueue_steering("later".into());
        let mut deferred = Some(DeferredAcceptedSubmission {
            session_id: "session".into(),
            session_generation: 7,
            submission_id: submission.id.clone(),
            receipt_id: "receipt".into(),
            submission: submission.clone(),
            projected: false,
            cancel_requested: false,
        });
        let mut state = BridgeTurnState::StructuredRunning {
            session_id: "session".into(),
            session_generation: 7,
            submission_id: "original".into(),
            receipt_id: "original-receipt".into(),
            turn_id: "turn".into(),
            next_structured_sequence: 1,
            next_legacy_sequence: 1,
            progress_mode: ProgressMode::Unknown,
        };
        let mut boundary = None;
        let mut generation = 7;
        handle_session_event(
            SessionEvent::StructuredSubmissionInjected {
                session_id: "session".into(),
                session_generation: 7,
                submission,
                receipt_id: "receipt".into(),
                turn_id: "turn".into(),
            },
            &mut engine,
            &mut state,
            &mut deferred,
            &mut boundary,
            &watch_rx,
            &mut sender,
            &mut generation,
            &ui_tx,
        )
        .await;
        assert!(
            matches!(state, BridgeTurnState::StructuredRunning { turn_id, .. } if turn_id == "turn")
        );
        assert!(deferred.is_none());
        let snapshot = engine.steering_queue_snapshot();
        assert_eq!(snapshot.total_count, 1);
        assert_eq!(snapshot.entries[0].text, "later");
        assert!(boundary.is_some());
        let SessionOp::SubmitStructured { submission } =
            commands.try_recv().expect("later submission")
        else {
            panic!("expected queued steering transfer");
        };
        assert_eq!(submission.items[0].text, "later");
        assert_eq!(submission.sender_generation, 7);
    }

    #[tokio::test]
    async fn accepted_preview_clears_only_for_correlated_terminal_resolution() {
        for terminal in [
            PendingSubmissionState::TerminalCancelled,
            PendingSubmissionState::TerminalError,
        ] {
            let (mut sender, _commands) = tokio::sync::mpsc::channel(8);
            let (_watch_tx, watch_rx) = tokio::sync::watch::channel(sender.clone());
            let (ui_tx, mut ui_rx) = tokio::sync::mpsc::unbounded_channel();
            let mut engine = ConversationEngine::new("model".into(), "provider".into());
            engine.enqueue_steering("pending-body".into());
            let submission = engine.prepare_steering_submission().expect("prepared");
            assert!(engine.commit_prepared_steering_with_preview(&submission.id));
            let mut state = BridgeTurnState::PreStartPaused {
                session_id: "session".into(),
                session_generation: 7,
                submission_id: submission.id.clone(),
                receipt_id: "receipt".into(),
            };
            let mut deferred = None;
            let mut boundary = None;
            let mut generation = 7;
            for receipt in ["stale", "receipt"] {
                handle_session_event(
                    SessionEvent::SubmissionResolved {
                        session_id: "session".into(),
                        session_generation: 7,
                        submission_id: submission.id.clone(),
                        receipt_id: receipt.into(),
                        state: terminal,
                    },
                    &mut engine,
                    &mut state,
                    &mut deferred,
                    &mut boundary,
                    &watch_rx,
                    &mut sender,
                    &mut generation,
                    &ui_tx,
                )
                .await;
                assert_eq!(
                    engine.steering_queue_snapshot().total_count,
                    usize::from(receipt == "stale")
                );
            }
            let mut last_snapshot = None;
            while let Ok(output) = ui_rx.try_recv() {
                if let UiOutput::SteeringQueueSnapshot(snapshot) = output {
                    last_snapshot = Some(snapshot);
                }
            }
            assert_eq!(last_snapshot.expect("terminal presentation").total_count, 0);
            assert!(
                !engine.has_steering(),
                "terminal preview must never be requeued"
            );
        }
    }

    #[tokio::test]
    async fn replacement_sender_discards_old_preview_without_requeuing_it() {
        let (mut old_sender, _old_rx) = tokio::sync::mpsc::channel(4);
        let (new_sender, mut new_rx) = tokio::sync::mpsc::channel(4);
        crate::session_transition::register_generation_bound_sender(&new_sender, 8);
        let (_watch_tx, watch_rx) = tokio::sync::watch::channel(new_sender);
        let (ui_tx, _ui_rx) = tokio::sync::mpsc::unbounded_channel();
        let mut engine = ConversationEngine::new("model".into(), "provider".into());
        engine.enqueue_steering("old-actor-owned".into());
        let old = engine.prepare_steering_submission().expect("old");
        assert!(engine.commit_prepared_steering_with_preview(&old.id));
        engine.enqueue_steering("new-engine-owned".into());
        dispatch_prepared_submission(
            &mut engine,
            &mut BridgeTurnState::Idle,
            &watch_rx,
            &mut old_sender,
            &mut 7,
            &ui_tx,
            QueuedDispatch::CurrentRoute,
        )
        .await;
        let SessionOp::SubmitStructured { submission } = new_rx.try_recv().expect("new batch")
        else {
            panic!("structured submission");
        };
        assert_eq!(submission.items.len(), 1);
        assert_eq!(submission.items[0].text, "new-engine-owned");
        assert!(engine.commit_prepared_steering_with_preview(&submission.id));
        assert_eq!(engine.steering_queue_snapshot().total_count, 1);
        assert_eq!(
            engine.steering_queue_snapshot().entries[0].text,
            "new-engine-owned"
        );
    }

    #[test]
    fn reconciled_running_or_terminal_receipt_does_not_leave_queued_preview() {
        for recovered in [
            PendingSubmissionState::Running,
            PendingSubmissionState::Committed,
            PendingSubmissionState::TerminalCancelled,
            PendingSubmissionState::TerminalError,
        ] {
            let (sender, _rx) = tokio::sync::mpsc::channel(4);
            let (_watch_tx, watch_rx) = tokio::sync::watch::channel(sender.clone());
            let (ui_tx, _ui_rx) = tokio::sync::mpsc::unbounded_channel();
            let mut engine = ConversationEngine::new("model".into(), "provider".into());
            engine.enqueue_steering("reconciled".into());
            let mut submission = engine.prepare_steering_submission().expect("prepared");
            submission.sender_generation = 7;
            let mut state = BridgeTurnState::Submitting {
                submission: submission.clone(),
                inline: false,
                session_id: Some("session".into()),
                sender_generation: 7,
                command_sender: sender,
                cancel_requested: false,
                last_reconcile: Instant::now(),
                reconcile_attempts: 0,
            };
            handle_submission_receipt(
                &mut engine,
                &mut state,
                &mut None,
                &mut None,
                &watch_rx,
                &ui_tx,
                "session".into(),
                7,
                submission.id.clone(),
                format!("reservation:{}", submission.id),
                "receipt".into(),
                SubmissionSource::User,
                submission.items.len(),
                submission.total_text_bytes(),
                SubmissionReceiptDisposition::AlreadyAccepted {
                    state: recovered,
                    turn_id: None,
                },
            );
            assert!(matches!(state, BridgeTurnState::PausedAfterFailure));
            assert!(!engine.has_steering());
            assert_eq!(engine.steering_queue_snapshot().total_count, 0);
        }
    }

    #[test]
    fn model_tool_boundary_transfers_one_fifo_batch_without_replacing_active_turn() {
        let (tx, mut rx) = tokio::sync::mpsc::channel(2);
        crate::session_transition::register_generation_bound_sender(&tx, 7);
        let (_watch_tx, watch_rx) = tokio::sync::watch::channel(tx);
        let (ui_tx, _ui_rx) = tokio::sync::mpsc::unbounded_channel();
        let mut engine = ConversationEngine::new("model".into(), "provider".into());
        engine.enqueue_steering("first".into());
        let mut boundary = None;
        let mut deferred = None;
        prepare_boundary_submission(
            &mut engine,
            &mut boundary,
            &mut deferred,
            &watch_rx,
            7,
            &ui_tx,
        );
        assert!(boundary.is_some());
        assert!(deferred.is_none());
        assert_eq!(engine.steering_queue_snapshot().total_count, 1);
        assert!(matches!(
            rx.try_recv(),
            Ok(SessionOp::SubmitStructured { .. })
        ));
    }
}

fn retry_submission_receipt(
    turn_state: &mut BridgeTurnState,
    boundary_submission: &mut Option<BoundarySubmission>,
    ui_tx: &tokio::sync::mpsc::UnboundedSender<UiOutput>,
) {
    if let Some(boundary) = boundary_submission.as_mut()
        && boundary.last_reconcile.elapsed() >= RECEIPT_RECONCILE_AFTER
    {
        boundary.last_reconcile = Instant::now();
        boundary.reconcile_attempts = boundary.reconcile_attempts.saturating_add(1);
        if boundary
            .command_sender
            .try_send(SessionOp::ReconcileStructured {
                submission: boundary.submission.clone(),
            })
            .is_err()
            && boundary.reconcile_attempts == RECEIPT_WARNING_ATTEMPT
        {
            emit_bridge_error(
                ui_tx,
                "boundary submission receipt reconciliation is waiting for its original session route",
            );
        }
        return;
    }
    let (submission, command_sender, attempts) = match turn_state {
        BridgeTurnState::Submitting {
            submission,
            command_sender,
            last_reconcile,
            reconcile_attempts,
            ..
        } if last_reconcile.elapsed() >= RECEIPT_RECONCILE_AFTER => {
            *last_reconcile = Instant::now();
            *reconcile_attempts = reconcile_attempts.saturating_add(1);
            (
                Some(submission.clone()),
                Some(command_sender.clone()),
                *reconcile_attempts,
            )
        }
        _ => (None, None, 0),
    };
    let (Some(submission), Some(command_sender)) = (submission, command_sender) else {
        return;
    };
    if command_sender
        .try_send(SessionOp::ReconcileStructured { submission })
        .is_err()
        && attempts == RECEIPT_WARNING_ATTEMPT
    {
        emit_bridge_error(
            ui_tx,
            "submission receipt reconciliation is waiting for its original generation-bound command route; Engine escrow remains frozen",
        );
    } else if attempts == RECEIPT_WARNING_ATTEMPT {
        emit_bridge_error(
            ui_tx,
            "submission receipt was delayed; reconciliation is continuing on the original command route with the same immutable identity",
        );
    }
}

fn request_cancel(
    turn_state: &mut BridgeTurnState,
    sq_tx_watch: &tokio::sync::watch::Receiver<tokio::sync::mpsc::Sender<SessionOp>>,
    ui_tx: &tokio::sync::mpsc::UnboundedSender<UiOutput>,
) {
    match turn_state {
        BridgeTurnState::Submitting {
            cancel_requested, ..
        }
        | BridgeTurnState::AcceptedByActor {
            cancel_requested, ..
        } => {
            // No Turn identity exists yet. Remember intent and send the exact
            // targeted interrupt only after a matching Structured Started event.
            *cancel_requested = true;
        }
        BridgeTurnState::PreStartPaused {
            session_id,
            session_generation,
            submission_id,
            receipt_id,
        } => {
            if !send_paused_submission_cancel(
                sq_tx_watch,
                *session_generation,
                submission_id,
                ui_tx,
            ) {
                return;
            }
            *turn_state = BridgeTurnState::PreStartCancelling {
                session_id: session_id.clone(),
                session_generation: *session_generation,
                submission_id: submission_id.clone(),
                receipt_id: receipt_id.clone(),
            };
        }
        BridgeTurnState::StructuredRunning {
            session_id,
            session_generation,
            submission_id,
            receipt_id,
            turn_id,
            next_structured_sequence,
            next_legacy_sequence,
            progress_mode,
        } => {
            if !send_targeted_interrupt(sq_tx_watch, *session_generation, turn_id, ui_tx) {
                return;
            }
            *turn_state = BridgeTurnState::StructuredCancelling {
                session_id: session_id.clone(),
                session_generation: *session_generation,
                submission_id: submission_id.clone(),
                receipt_id: receipt_id.clone(),
                turn_id: turn_id.clone(),
                next_structured_sequence: *next_structured_sequence,
                next_legacy_sequence: *next_legacy_sequence,
                progress_mode: *progress_mode,
            };
        }
        BridgeTurnState::LegacyRunning {
            session_id,
            turn_id,
            next_sequence,
            sender_generation,
        } => {
            if !send_legacy_interrupt(sq_tx_watch, ui_tx) {
                return;
            }
            *turn_state = BridgeTurnState::LegacyCancelling {
                session_id: session_id.clone(),
                turn_id: turn_id.clone(),
                next_sequence: *next_sequence,
                sender_generation: *sender_generation,
            };
        }
        _ => {}
    }
}

fn send_paused_submission_cancel(
    sq_tx_watch: &tokio::sync::watch::Receiver<tokio::sync::mpsc::Sender<SessionOp>>,
    session_generation: u64,
    submission_id: &str,
    ui_tx: &tokio::sync::mpsc::UnboundedSender<UiOutput>,
) -> bool {
    match sq_tx_watch
        .borrow()
        .clone()
        .try_send(SessionOp::CancelPausedSubmission {
            session_generation,
            submission_id: submission_id.to_owned(),
        }) {
        Ok(()) => true,
        Err(_) => {
            emit_bridge_error(
                ui_tx,
                "session command channel is busy; paused submission was not resolved",
            );
            false
        }
    }
}

fn send_targeted_interrupt(
    sq_tx_watch: &tokio::sync::watch::Receiver<tokio::sync::mpsc::Sender<SessionOp>>,
    session_generation: u64,
    turn_id: &str,
    ui_tx: &tokio::sync::mpsc::UnboundedSender<UiOutput>,
) -> bool {
    match sq_tx_watch
        .borrow()
        .clone()
        .try_send(SessionOp::InterruptTurn {
            session_generation,
            turn_id: turn_id.to_owned(),
        }) {
        Ok(()) => true,
        Err(_) => {
            emit_bridge_error(
                ui_tx,
                "session command channel is busy; targeted cancel was not accepted",
            );
            false
        }
    }
}

fn send_legacy_interrupt(
    sq_tx_watch: &tokio::sync::watch::Receiver<tokio::sync::mpsc::Sender<SessionOp>>,
    ui_tx: &tokio::sync::mpsc::UnboundedSender<UiOutput>,
) -> bool {
    match sq_tx_watch.borrow().clone().try_send(SessionOp::Interrupt) {
        Ok(()) => true,
        Err(_) => {
            emit_bridge_error(
                ui_tx,
                "session command channel is busy; cancel was not accepted",
            );
            false
        }
    }
}

async fn dispatch_prepared_submission(
    engine: &mut ConversationEngine,
    turn_state: &mut BridgeTurnState,
    sq_tx_watch: &tokio::sync::watch::Receiver<tokio::sync::mpsc::Sender<SessionOp>>,
    known_sender: &mut tokio::sync::mpsc::Sender<SessionOp>,
    sender_generation: &mut u64,
    ui_tx: &tokio::sync::mpsc::UnboundedSender<UiOutput>,
    dispatch: QueuedDispatch,
) {
    let current_sender = sq_tx_watch.borrow().clone();
    if !known_sender.same_channel(&current_sender) {
        let Some(current_generation) = authoritative_generation_for_sender(&current_sender) else {
            emit_bridge_error(
                ui_tx,
                "cannot submit through a command Sender without an authoritative generation",
            );
            return;
        };
        *sender_generation = current_generation;
        *known_sender = current_sender.clone();
        reset_submission_preview(engine, ui_tx);
    }
    if let QueuedDispatch::Generation(expected_generation) = dispatch
        && *sender_generation != expected_generation
    {
        *turn_state = BridgeTurnState::PausedAfterFailure;
        emit_bridge_error(
            ui_tx,
            "session generation changed after cancellation; queued input was retained",
        );
        return;
    }
    let Some(mut submission) = engine.prepare_steering_submission() else {
        return;
    };
    submission.sender_generation = *sender_generation;
    let submission_id = submission.id.clone();
    *turn_state = BridgeTurnState::submitting(&submission, &current_sender, false);
    let reserve = tokio::time::timeout(
        Duration::from_secs(1),
        current_sender.clone().reserve_owned(),
    )
    .await;
    let sent = match reserve {
        Ok(Ok(permit))
            if current_sender.same_channel(&sq_tx_watch.borrow())
                && authoritative_generation_for_sender(&current_sender)
                    .is_none_or(|generation| generation == *sender_generation) =>
        {
            permit.send(SessionOp::SubmitStructured { submission });
            true
        }
        _ => false,
    };
    if !sent {
        engine.rollback_prepared_steering(&submission_id);
        *turn_state = BridgeTurnState::PausedAfterFailure;
        emit_bridge_error(
            ui_tx,
            "session command channel unavailable; queued input was retained",
        );
    }
}

/// Transfers one queued steering batch into durable Actor custody. The Actor
/// may inject it after a complete tool batch in the current Turn, or retain it
/// for the next eligible Turn when no tool boundary remains.
fn prepare_boundary_submission(
    engine: &mut ConversationEngine,
    boundary_submission: &mut Option<BoundarySubmission>,
    deferred_accepted: &mut Option<DeferredAcceptedSubmission>,
    sq_tx_watch: &tokio::sync::watch::Receiver<tokio::sync::mpsc::Sender<SessionOp>>,
    sender_generation: u64,
    ui_tx: &tokio::sync::mpsc::UnboundedSender<UiOutput>,
) {
    if boundary_submission.is_some() || deferred_accepted.is_some() {
        return;
    }
    let Some(mut submission) = engine.prepare_steering_submission() else {
        return;
    };
    submission.sender_generation = sender_generation;
    let submission_id = submission.id.clone();
    let command_sender = sq_tx_watch.borrow().clone();
    if authoritative_generation_for_sender(&command_sender) != Some(sender_generation) {
        engine.rollback_prepared_steering(&submission_id);
        emit_bridge_error(
            ui_tx,
            "session generation changed at model boundary; queued input was retained",
        );
        return;
    }
    match command_sender.try_send(SessionOp::SubmitStructured {
        submission: submission.clone(),
    }) {
        Ok(()) => {
            *boundary_submission = Some(BoundarySubmission {
                submission,
                sender_generation,
                command_sender,
                cancel_requested: false,
                last_reconcile: Instant::now(),
                reconcile_attempts: 0,
                continuation_allowed: None,
            });
        }
        Err(_) => {
            engine.rollback_prepared_steering(&submission_id);
            emit_bridge_error(
                ui_tx,
                "session command channel unavailable at model boundary; queued input was retained",
            );
        }
    }
}

pub(super) fn emit_bridge_error(
    ui_tx: &tokio::sync::mpsc::UnboundedSender<UiOutput>,
    message: &str,
) {
    let _ = ui_tx.send(UiOutput::Content(ContentOutput::Block {
        source: MessageSource::Error,
        text: format!("[Error] {message}.\n"),
    }));
}

/// Produces the user-visible, path-safe summary for a pending image attachment.
///
/// The basename is deliberately fenced so the scrollback Markdown renderer does
/// not interpret underscores or other filename characters as formatting.
fn attachment_summary(path: &std::path::Path, mime: &str, byte_count: u64) -> String {
    format!(
        "```{}``` ({} bytes, {})",
        path.file_name().unwrap_or_default().to_string_lossy(),
        byte_count,
        mime
    )
}

fn propose_attach_grants(
    ui_tx: &tokio::sync::mpsc::UnboundedSender<UiOutput>,
    state: &talos_permission::PermissionSessionState,
    request: &talos_permission::PermissionRequest<'_>,
    context: &talos_permission::PermissionContext,
) -> Option<(
    talos_permission::ProposedGrant,
    talos_permission::ProposedGrant,
)> {
    let once = match state.propose(request, context, talos_permission::GrantScope::Once) {
        Ok(proposal) => proposal,
        Err(error) => {
            let _ = ui_tx.send(UiOutput::Content(ContentOutput::Block {
                source: MessageSource::Error,
                text: format!(
                    "[Error] /attach permission proposal failed: {error}. No file was read.\n"
                ),
            }));
            return None;
        }
    };
    let session = match state.propose(request, context, talos_permission::GrantScope::Session) {
        Ok(proposal) => proposal,
        Err(error) => {
            let _ = ui_tx.send(UiOutput::Content(ContentOutput::Block {
                source: MessageSource::Error,
                text: format!(
                    "[Error] /attach permission proposal failed: {error}. No file was read.\n"
                ),
            }));
            return None;
        }
    };
    Some((once, session))
}

/// P1-A: evaluates an image attachment path against the SEC-001
/// permission pipeline before opening file contents. Returns the
/// authorized canonical PathBuf on success, or None when rejected
/// (Deny, no engine available, or denied approval). The caller MUST
/// pass the returned canonical path to create_image_content_part —
/// NOT the original user-supplied path — so that symlink drift
/// between authorization and ingestion is impossible.
async fn authorize_attach_image(
    ui_tx: &tokio::sync::mpsc::UnboundedSender<UiOutput>,
    permission_engine: &Option<Arc<talos_permission::PermissionSessionState>>,
    path: &str,
) -> Option<std::path::PathBuf> {
    use crate::image_authorization::{ATTACH_IMAGE_TOOL_NAME, ImageAuthorization};
    use talos_core::ApprovalChoice;
    use talos_core::tool::{ToolNature, ToolPermissionFacet, ToolProvenance, ToolResourceKind};
    use talos_permission::{
        GrantSource, InteractionCapability, PermissionContext, PermissionMode, PermissionRequest,
    };

    let Some(engine_ref) = permission_engine else {
        emit_bridge_error(
            ui_tx,
            "/attach refused: no permission engine available (fail-closed). No file was read",
        );
        return None;
    };

    let canonical =
        match tokio::time::timeout(Duration::from_secs(15), tokio::fs::canonicalize(path)).await {
            Ok(Ok(c)) => c,
            Ok(Err(error)) => {
                emit_bridge_error(
                    ui_tx,
                    &format!("/attach failed to canonicalize: {error}. No file was read"),
                );
                return None;
            }
            Err(_) => {
                emit_bridge_error(ui_tx, "/attach path lookup timed out. No file was read");
                return None;
            }
        };
    let Some(canonical_str) = canonical.to_str() else {
        emit_bridge_error(
            ui_tx,
            "/attach has a non-UTF-8 canonical path that cannot be represented safely. No file was read",
        );
        return None;
    };

    let context = PermissionContext::new(
        PermissionMode::Interactive,
        InteractionCapability::Available,
    );
    let input = serde_json::json!({ "path": canonical_str });
    let facets = [ToolPermissionFacet::with_resource(
        ToolNature::Read,
        canonical_str,
        ToolResourceKind::Path,
    )];
    let request = PermissionRequest::new(
        ATTACH_IMAGE_TOOL_NAME,
        ToolProvenance::Native,
        &facets,
        &input,
    );
    let decision = match ImageAuthorization::evaluate(&canonical, engine_ref, &context) {
        Ok(decision) => decision,
        Err(error) => {
            let _ = ui_tx.send(UiOutput::Content(ContentOutput::Block {
                source: MessageSource::Error,
                text: format!(
                    "[Error] /attach permission evaluation failed: {error}. No file was read.\n"
                ),
            }));
            return None;
        }
    };

    match decision {
        ImageAuthorization::Allow => {
            let pending = match engine_ref.prepare_authorized(&request, &context) {
                Ok(Some(pending)) => pending,
                Ok(None) => {
                    let _ = ui_tx.send(UiOutput::Content(ContentOutput::Block {
                        source: MessageSource::Error,
                        text:
                            "[Error] /attach authorization is no longer valid. No file was read.\n"
                                .to_string(),
                    }));
                    return None;
                }
                Err(error) => {
                    let _ = ui_tx.send(UiOutput::Content(ContentOutput::Block {
                        source: MessageSource::Error,
                        text: format!(
                            "[Error] /attach authorization failed: {error}. No file was read.\n"
                        ),
                    }));
                    return None;
                }
            };
            match engine_ref.admit(pending, &request, &context) {
                Ok(_) => Some(canonical),
                Err(error) => {
                    let _ = ui_tx.send(UiOutput::Content(ContentOutput::Block {
                        source: MessageSource::Error,
                        text: format!("[Error] /attach authorization became stale: {error}. No file was read.\n"),
                    }));
                    None
                }
            }
        }
        ImageAuthorization::Deny(_) => {
            emit_bridge_error(ui_tx, "/attach denied by permission rule. No file was read");
            None
        }
        ImageAuthorization::Ask => {
            let (once, session) = propose_attach_grants(ui_tx, engine_ref, &request, &context)?;
            let (response_tx, response_rx) =
                tokio::sync::oneshot::channel::<talos_core::ApprovalChoice>();
            let summary_fields = vec!["path".to_string()];
            if ui_tx
                .send(UiOutput::ToolApprovalRequest {
                    tool_name: ATTACH_IMAGE_TOOL_NAME.to_string(),
                    arguments: serde_json::json!({ "path": canonical_str }),
                    summary_fields,
                    presentation: None,
                    preview: Some(crate::approval::format_grant_preview(session.preview())),
                    response: response_tx,
                })
                .is_err()
            {
                return None;
            }
            match response_rx.await {
                Ok(ApprovalChoice::Deny) => {
                    emit_bridge_error(ui_tx, "/attach denied by user. No file was read");
                    None
                }
                Ok(choice @ (ApprovalChoice::AlwaysApprove | ApprovalChoice::ApproveOnce)) => {
                    let result = match choice {
                        ApprovalChoice::AlwaysApprove => engine_ref.approve_session(
                            session,
                            &request,
                            &context,
                            GrantSource::InteractiveHuman,
                        ),
                        ApprovalChoice::ApproveOnce => {
                            engine_ref.approve_once(once, &request, &context)
                        }
                        ApprovalChoice::Deny => unreachable!(),
                    }
                    .and_then(|pending| engine_ref.admit(pending, &request, &context));
                    match result {
                        Ok(_) => Some(canonical),
                        Err(error) => {
                            let _ = ui_tx.send(UiOutput::Content(ContentOutput::Block {
                                source: MessageSource::Error,
                                text: format!("[Error] /attach authorization became stale: {error}. No file was read.\n"),
                            }));
                            None
                        }
                    }
                }
                Err(_) => {
                    emit_bridge_error(ui_tx, "/attach approval channel closed. No file was read");
                    None
                }
            }
        }
    }
}

async fn handle_skill_command(
    req: SkillCommandRequest,
    engine: &mut ConversationEngine,
    ui_tx: &tokio::sync::mpsc::UnboundedSender<UiOutput>,
    sq_tx_watch: &tokio::sync::watch::Receiver<
        tokio::sync::mpsc::Sender<talos_core::session::SessionOp>,
    >,
    runtime_skills: Arc<Mutex<RuntimeSkills>>,
) {
    let mut skills = runtime_skills.lock().await;
    let result = match req {
        SkillCommandRequest::Activate { name } => {
            let trimmed = name.trim().to_string();
            skills
                .activate(&trimmed)
                .map(|content| (Some(trimmed), Some(content), "activated"))
        }
        SkillCommandRequest::Reference { path } => {
            let active = skills.active_name().map(str::to_string);
            skills
                .load_reference(path.trim())
                .map(|content| (active, Some(content), "loaded reference"))
        }
    };

    match result {
        Ok((name, content, action)) => {
            let sq_tx = sq_tx_watch.borrow().clone();
            let _ = sq_tx
                .send(talos_core::session::SessionOp::SetSkillContext {
                    name: name.clone(),
                    content,
                })
                .await;
            engine.set_skills(skills.diagnostics());
            let label = name.unwrap_or_else(|| "active skill".to_string());
            send_bridge_stream(
                ui_tx,
                MessageSource::System,
                format!(
                    "[System] Skill {action}: {label}. Content added to provider context only.\n"
                ),
            );
        }
        Err(error) => {
            send_bridge_stream(ui_tx, MessageSource::Error, format!("[Error] {error}\n"));
        }
    }
}

fn send_bridge_stream(
    ui_tx: &tokio::sync::mpsc::UnboundedSender<UiOutput>,
    source: MessageSource,
    text: String,
) {
    let _ = ui_tx.send(UiOutput::Content(ContentOutput::Block { source, text }));
}

/// Session lifecycle request forwarded from the conversation loop to the mode runner.
pub(crate) enum SessionLifecycleRequest {
    New(SessionNewRequest),
    Resume(SessionResumeRequest),
    Fork(SessionForkRequest),
    Delete(SessionDeleteRequest),
    Todo(TodoCommandRequest),
    ModelSwitch(ModelSwitchRequest),
    ModelSwitchWithCredential(CredentialResponseData),
    ProviderSetup(String),
    ConnectRequest {
        provider: String,
    },
    ConnectWithCredential(CredentialResponseData),
    RegisterCustomProvider {
        name: String,
        protocol: String,
        base_url: String,
        api_key: String,
    },
}

#[cfg(test)]
mod background_terminal_projection_tests {
    use super::*;
    use talos_core::background_job::{
        BackgroundCleanupOutcome, BackgroundJobId, BackgroundJobState, BackgroundJobTerminalSummary,
    };

    fn terminal_summary(job_id: &str, state: BackgroundJobState) -> BackgroundJobTerminalSummary {
        BackgroundJobTerminalSummary {
            job_id: BackgroundJobId::new(job_id),
            tool_name: "bash".to_string(),
            state,
            exit_code: matches!(state, BackgroundJobState::Completed).then_some(0),
            stdout_bytes: 12,
            stderr_bytes: 3,
            earliest_cursor: 1,
            next_cursor: 4,
            truncated: false,
            started_at_unix_ms: 1,
            finished_at_unix_ms: 2,
            cleanup_outcome: BackgroundCleanupOutcome::Natural,
            cleanup_error: None,
        }
    }

    #[tokio::test]
    async fn real_session_terminal_events_project_exactly_once_for_each_lifecycle_path() {
        let cases = [
            ("natural-exit", BackgroundJobState::Completed),
            ("timeout", BackgroundJobState::TimedOut),
            ("cancel", BackgroundJobState::Cancelled),
            ("shutdown", BackgroundJobState::Cancelled),
            ("failure", BackgroundJobState::Failed),
        ];

        for (job_id, state) in cases {
            let mut engine = ConversationEngine::new("test-model".into(), "test-provider".into());
            let mut turn_state = BridgeTurnState::Idle;
            let mut deferred_accepted = None;
            let mut boundary_submission = None;
            let (session_tx, _session_rx) = tokio::sync::mpsc::channel(1);
            let (_watch_tx, watch_rx) = tokio::sync::watch::channel(session_tx.clone());
            let mut known_sender = session_tx;
            let mut sender_generation = 0;
            let (ui_tx, mut ui_rx) = tokio::sync::mpsc::unbounded_channel();

            handle_session_event(
                SessionEvent::BackgroundJobTerminal {
                    session_id: "session-1".into(),
                    session_generation: 1,
                    summary: terminal_summary(job_id, state),
                },
                &mut engine,
                &mut turn_state,
                &mut deferred_accepted,
                &mut boundary_submission,
                &watch_rx,
                &mut known_sender,
                &mut sender_generation,
                &ui_tx,
            )
            .await;

            let output = ui_rx.try_recv().expect("one terminal projection");
            let UiOutput::Content(ContentOutput::Block {
                source: MessageSource::System,
                text,
            }) = output
            else {
                panic!("expected a system terminal block");
            };
            assert!(text.contains(&format!("[background {job_id}] terminal:")));
            assert!(text.contains(&format!("{state:?}")));
            assert!(
                ui_rx.try_recv().is_err(),
                "terminal event projected more than once"
            );
        }
    }
}

#[cfg(test)]
mod attachment_authorization_tests {
    use super::*;
    #[cfg(unix)]
    use talos_core::ApprovalChoice;

    #[cfg(unix)]
    fn write_png(path: &std::path::Path, width: u32) {
        image::RgbaImage::new(width, 1)
            .save_with_format(path, image::ImageFormat::Png)
            .expect("operation should succeed");
    }

    #[test]
    fn attachment_summary_fences_filename_without_mutating_it() {
        assert_eq!(
            attachment_summary(
                std::path::Path::new("/tmp/ScreenShot_2026-07-22_151225_812.png"),
                "image/png",
                246_943,
            ),
            "```ScreenShot_2026-07-22_151225_812.png``` (246943 bytes, image/png)"
        );
    }

    #[test]
    fn attachment_proposal_failure_is_visible_and_fail_closed() {
        use talos_core::tool::{ToolNature, ToolPermissionFacet, ToolProvenance, ToolResourceKind};
        use talos_permission::{
            InteractionCapability, PermissionContext, PermissionMode, PermissionRequest,
        };

        let state = talos_permission::PermissionSessionState::new(
            talos_permission::PermissionEngine::new(),
        );
        let input = serde_json::json!({ "path": "/private/tmp/not-read.png" });
        let facets = [ToolPermissionFacet::with_resource(
            ToolNature::Read,
            "/private/tmp/not-read.png",
            ToolResourceKind::Path,
        )];
        let request = PermissionRequest::new(
            crate::image_authorization::ATTACH_IMAGE_TOOL_NAME,
            ToolProvenance::Native,
            &facets,
            &input,
        );
        let context = PermissionContext::new(
            PermissionMode::Interactive,
            InteractionCapability::Available,
        );
        let (ui_tx, mut ui_rx) = tokio::sync::mpsc::unbounded_channel();

        assert!(propose_attach_grants(&ui_tx, &state, &request, &context).is_none());
        let output = ui_rx.try_recv().expect("visible proposal failure");
        let UiOutput::Content(ContentOutput::Block {
            source: MessageSource::Error,
            text,
        }) = output
        else {
            panic!("expected visible attachment error");
        };
        assert!(text.contains("permission proposal failed"));
        assert!(text.contains("No file was read"));
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn approved_symlink_drift_cannot_redirect_attachment_ingestion() {
        let workspace = tempfile::tempdir().expect("operation should succeed");
        let external = tempfile::tempdir().expect("operation should succeed");
        let approved = external.path().join("approved.png");
        let replacement = external.path().join("replacement.png");
        write_png(&approved, 2);
        write_png(&replacement, 9);

        let link = workspace.path().join("selected.png");
        std::os::unix::fs::symlink(&approved, &link).expect("operation should succeed");
        let approved_canonical = approved.canonicalize().expect("operation should succeed");

        let permission_engine = Some(Arc::new(talos_permission::PermissionSessionState::new(
            talos_permission::PermissionEngine::with_workspace_root(workspace.path().to_path_buf()),
        )));
        let (ui_tx, mut ui_rx) = tokio::sync::mpsc::unbounded_channel();
        let mut authorization = Box::pin(authorize_attach_image(
            &ui_tx,
            &permission_engine,
            link.to_str().expect("operation should succeed"),
        ));

        let approval = tokio::select! {
            output = ui_rx.recv() => output.expect("authorization output"),
            _ = &mut authorization => panic!("external attachment must request approval"),
        };
        let UiOutput::ToolApprovalRequest { response, .. } = approval else {
            panic!("expected attachment approval request");
        };
        response
            .send(ApprovalChoice::ApproveOnce)
            .expect("operation should succeed");
        let canonical = authorization.await.expect("approved canonical path");
        assert_eq!(canonical, approved_canonical);

        std::fs::remove_file(&link).expect("operation should succeed");
        std::os::unix::fs::symlink(&replacement, &link).expect("operation should succeed");

        let part = crate::image_validation::create_image_content_part(&canonical, 0, 0)
            .expect("authorized canonical target remains readable");
        let talos_core::message::ContentPart::Image { path, .. } = part else {
            panic!("expected image content part");
        };
        assert_eq!(path, approved_canonical);
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn stale_attachment_approval_reports_error_without_reading() {
        let workspace = tempfile::tempdir().expect("operation should succeed");
        let external = tempfile::tempdir().expect("operation should succeed");
        let target = external.path().join("stale.png");
        write_png(&target, 2);
        let permission_state = Arc::new(talos_permission::PermissionSessionState::new(
            talos_permission::PermissionEngine::with_workspace_root(workspace.path().to_path_buf()),
        ));
        let permission_engine = Some(permission_state.clone());
        let (ui_tx, mut ui_rx) = tokio::sync::mpsc::unbounded_channel();
        let mut authorization = Box::pin(authorize_attach_image(
            &ui_tx,
            &permission_engine,
            target.to_str().expect("operation should succeed"),
        ));

        let approval = tokio::select! {
            output = ui_rx.recv() => output.expect("authorization output"),
            _ = &mut authorization => panic!("external attachment must request approval"),
        };
        let UiOutput::ToolApprovalRequest { response, .. } = approval else {
            panic!("expected attachment approval request");
        };
        permission_state
            .rebind_session()
            .expect("invalidate approval");
        response
            .send(ApprovalChoice::ApproveOnce)
            .expect("operation should succeed");
        assert!(authorization.await.is_none());

        let error = ui_rx.recv().await.expect("visible stale error");
        let UiOutput::Content(ContentOutput::Block {
            source: MessageSource::Error,
            text,
        }) = error
        else {
            panic!("expected visible attachment error");
        };
        assert!(text.contains("authorization became stale"));
        assert!(text.contains("No file was read"));
    }
    #[tokio::test]
    async fn clipboard_file_authorization_is_cancellable_without_reading_or_approval() {
        let workspace = tempfile::tempdir().expect("workspace");
        let external = tempfile::tempdir().expect("external directory");
        let path = external.path().join("image.png");
        std::fs::write(&path, b"not an image; must not be read").expect("unread image fixture");
        let permission_engine = Some(Arc::new(talos_permission::PermissionSessionState::new(
            talos_permission::PermissionEngine::with_workspace_root(workspace.path().to_path_buf()),
        )));
        let (ui_tx, mut ui_rx) = tokio::sync::mpsc::unbounded_channel();
        let cancel = tokio_util::sync::CancellationToken::new();
        let mut job = Box::pin(authorize_clipboard_capture(
            crate::clipboard_image::Capture::Files(vec![path]),
            cancel.clone(),
            &ui_tx,
            &permission_engine,
            0,
            0,
        ));
        let approval = tokio::select! {
            output = ui_rx.recv() => output.expect("approval request"),
            _ = &mut job => panic!("must wait for approval"),
        };
        let UiOutput::ToolApprovalRequest { response, .. } = approval else {
            panic!("approval")
        };
        cancel.cancel();
        let error = job.await.expect_err("authorization cancelled");
        assert!(error.to_string().contains("cancelled"));
        assert!(response.is_closed());
        assert!(
            ui_rx.try_recv().is_err(),
            "no validation/read error after cancellation"
        );
    }
    #[test]
    fn clipboard_final_admission_uses_current_attachment_limits() {
        let part = talos_core::message::ContentPart::Image {
            path: std::path::PathBuf::from("unused-no-read.png"),
            mime: "image/png".into(),
            byte_count: 1024,
            content_digest: crate::image_validation::compute_content_digest(b"fixture"),
        };
        assert!(
            admit_pending_image(part.clone(), crate::image_validation::max_image_count(), 0)
                .is_err()
        );
        assert!(
            admit_pending_image(
                part.clone(),
                0,
                crate::image_validation::max_total_image_bytes()
            )
            .is_err()
        );
        assert!(admit_pending_image(part.clone(), 0, u64::MAX).is_err());
        assert!(admit_pending_image(part, 0, 0).is_ok());
    }
}
