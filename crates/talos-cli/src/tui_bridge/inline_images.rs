//! The host owns all file paths and validated image parts. The editor knows
//! only draft-local IDs, which need not be in the order validation finished.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use talos_conversation::{ConversationEngine, ImagePlacement, ModelInfo, UiOutput};
use talos_core::message::ContentPart;
use talos_core::session::{SessionOp, SubmissionKind};
use talos_permission::PermissionSessionState;
use tokio::sync::mpsc::UnboundedSender;
use tokio::sync::{mpsc, watch};

use super::{BridgeTurnState, authorize_attach_image, emit_bridge_error};

#[cfg(test)]
mod tests;

// Watch clones retain the version observed for this gesture. A change, even
// back to the same value, invalidates it before another file read.
#[derive(Clone)]
pub(super) struct Route {
    pub(super) commands: watch::Receiver<mpsc::Sender<SessionOp>>,
    pub(super) sender: mpsc::Sender<SessionOp>,
    pub(super) generation: u64,
    pub(super) model: watch::Receiver<ModelInfo>,
}

impl Route {
    fn matches(&self, commands: &mpsc::Sender<SessionOp>, model: &ModelInfo) -> bool {
        !self.sender.is_closed()
            && self.sender.same_channel(commands)
            && super::authoritative_generation_for_sender(&self.sender) == Some(self.generation)
            && matches!(self.commands.has_changed(), Ok(false))
            && matches!(self.model.has_changed(), Ok(false))
            && model.image_input_capability.allows_attachment()
    }

    fn current(&self) -> bool {
        self.matches(&self.commands.borrow(), &self.model.borrow())
    }

    // Run only in a blocking task. Recheck both after any wait for approval
    // and immediately before opening the authorized canonical file.
    fn read(&self, approved: &Path) -> Result<ContentPart, String> {
        if !self.current()
            || !approved.canonicalize().is_ok_and(|path| path == approved)
            || !self.current()
        {
            return Err("conversation or approved path changed".into());
        }
        crate::image_validation::create_image_content_part(approved, 0, 0)
            .map_err(|error| error.to_string())
    }
}

struct Pending {
    id: u64,
    check: Pin<Box<dyn Future<Output = Option<ContentPart>> + Send>>,
}

#[derive(Default)]
pub(super) struct Draft {
    // These IDs correspond to the prefix of engine.pending_image_attachments.
    // Explicit /attach and native clipboard images remain an unmarked suffix.
    ready: Vec<u64>,
    pending: VecDeque<Pending>,
    last_id: u64,
}

impl Draft {
    pub(super) fn is_empty(&self) -> bool {
        self.ready.is_empty() && self.pending.is_empty()
    }

    pub(super) fn checking(&self) -> bool {
        !self.pending.is_empty()
    }

    pub(super) fn queue(
        &mut self,
        id: u64,
        path: String,
        engine: &ConversationEngine,
        ui_tx: &UnboundedSender<UiOutput>,
        permissions: &Option<Arc<PermissionSessionState>>,
        route: Route,
    ) -> Result<(), &'static str> {
        if !route.current() {
            return Err("image request requires the current session and model; no file was read");
        }
        if id <= self.last_id {
            return Err("stale image request");
        }
        self.last_id = id;
        if self.pending.len() + engine.pending_image_attachments.len()
            >= crate::image_validation::max_image_count()
        {
            return Err("image attachment count limit reached");
        }
        let mut path = PathBuf::from(path);
        if !path.is_absolute() {
            path = engine
                .workspace_root()
                .ok_or("no workspace for relative image path")?
                .join(path);
        }
        let path = path
            .into_os_string()
            .into_string()
            .map_err(|_| "invalid local image path")?;
        self.pending.push_back(Pending {
            id,
            check: Box::pin(validate(path, ui_tx.clone(), permissions.clone(), route)),
        });
        Ok(())
    }

    // Poll only the front so a multi-file drop cannot stack approval prompts.
    // Removing a pending ID also drops its approval receiver.
    pub(super) async fn next(&mut self) -> (u64, Option<ContentPart>) {
        let pending = self.pending.front_mut().expect("guarded by checking");
        let result = (pending.id, pending.check.as_mut().await);
        self.pending.pop_front();
        result
    }

    pub(super) fn accept(
        &mut self,
        id: u64,
        part: ContentPart,
        engine: &mut ConversationEngine,
    ) -> anyhow::Result<()> {
        let held = &mut engine.pending_image_attachments;
        let total = held
            .iter()
            .map(|part| match part {
                ContentPart::Image { byte_count, .. } => *byte_count,
                _ => 0,
            })
            .sum();
        let part = super::admit_pending_image(part, held.len(), total)?;
        held.insert(self.ready.len(), part);
        self.ready.push(id);
        Ok(())
    }

    pub(super) fn remove(&mut self, id: u64, engine: &mut ConversationEngine) {
        self.pending.retain(|item| item.id != id);
        if let Some(i) = self.ready.iter().position(|other| *other == id) {
            self.ready.remove(i);
            engine.pending_image_attachments.remove(i);
        }
    }

    pub(super) fn discard(
        &mut self,
        engine: &mut ConversationEngine,
        ui_tx: &UnboundedSender<UiOutput>,
    ) {
        if self.is_empty() {
            return;
        }
        engine.pending_image_attachments.drain(..self.ready.len());
        for id in self
            .ready
            .drain(..)
            .chain(self.pending.drain(..).map(|item| item.id))
        {
            let _ = ui_tx.send(UiOutput::ImageDrop {
                id,
                attached: false,
            });
        }
        let _ = ui_tx.send(UiOutput::Status(engine.status_snapshot()));
        emit_bridge_error(
            ui_tx,
            "image draft discarded because the conversation changed; drop images again",
        );
    }

    // Never place a dropped image in a retryable CurrentRoute queue. Reserve
    // its original actor first, then enqueue and freeze exactly one item
    // synchronously. Only an authoritative rejection can thaw that escrow.
    pub(super) async fn submit(
        &mut self,
        route: Route,
        text: String,
        mut images: Vec<ImagePlacement>,
        engine: &mut ConversationEngine,
        ui_tx: &UnboundedSender<UiOutput>,
        staging: &mut crate::clipboard_image::Staging,
    ) -> Option<BridgeTurnState> {
        let restore = |text, images| {
            let _ = ui_tx.send(UiOutput::RestoreImageDraft { text, images });
        };
        let Some((leading, parts)) =
            self.assemble(&text, &images, &engine.pending_image_attachments)
        else {
            restore(text, vec![]);
            emit_bridge_error(ui_tx, "invalid or stale image layout; message not sent");
            return None;
        };
        let unavailable = self.remove_unavailable(engine, &route).await;
        // Hold both watch snapshots through send. No await or filesystem I/O
        // occurs while holding them. Even a same-generation replacement fails.
        let commands = route.commands.borrow();
        let model = route.model.borrow();
        if !route.matches(&commands, &model) {
            restore(text, vec![]);
            if self.is_empty() {
                let _ = ui_tx.send(UiOutput::Status(engine.status_snapshot()));
                emit_bridge_error(ui_tx, "conversation changed; image message not sent");
            } else {
                self.discard(engine, ui_tx);
            }
            return None;
        }
        if !unavailable.is_empty() {
            images.retain(|image| !unavailable.contains(&image.id));
            restore(text, images);
            let _ = ui_tx.send(UiOutput::Status(engine.status_snapshot()));
            emit_bridge_error(
                ui_tx,
                "image changed or unreadable; removed affected images and stopped sending",
            );
            return None;
        }
        let Ok(permit) = route.sender.try_reserve() else {
            restore(text, images);
            emit_bridge_error(
                ui_tx,
                "session command channel busy; image message not sent",
            );
            return None;
        };
        let (accepted, outputs) =
            engine.enqueue_structured_steering(leading, SubmissionKind::UserTurn, parts);
        if !accepted {
            restore(text, images);
            for output in outputs {
                let _ = ui_tx.send(output);
            }
            return None;
        }
        let Some(mut submission) = engine.prepare_steering_submission() else {
            // This branch owns a previously empty queue and a single bounded item.
            let _ = engine.drain_steering_queue();
            restore(text, images);
            emit_bridge_error(ui_tx, "could not prepare image message");
            return None;
        };
        submission.sender_generation = route.generation;
        let state = BridgeTurnState::submitting(&submission, &route.sender, true);
        self.ready.clear();
        staging.commit(&engine.pending_image_attachments);
        engine.pending_image_attachments.clear();
        let _ = ui_tx.send(UiOutput::SteeringQueueSnapshot(
            engine.steering_queue_snapshot(),
        ));
        let _ = ui_tx.send(UiOutput::Status(engine.status_snapshot()));
        permit.send(SessionOp::SubmitStructured { submission });
        Some(state)
    }

    // Give a visible refusal before enqueue if a file disappeared or changed
    // while editing. The provider still checks again when building the wire
    // request, including after queue delays. Never read a redirected target.
    async fn remove_unavailable(
        &mut self,
        engine: &mut ConversationEngine,
        route: &Route,
    ) -> Vec<u64> {
        let route = route.clone();
        let held = &engine.pending_image_attachments;
        let images: Vec<_> = self
            .ready
            .iter()
            .copied()
            .zip(held.iter().cloned())
            .collect();
        let read = tokio::task::spawn_blocking(move || {
            images
                .into_iter()
                .filter_map(|(id, expected)| {
                    let ContentPart::Image { path, .. } = &expected else {
                        return Some(id);
                    };
                    let unchanged = route.read(path).is_ok_and(|actual| actual == expected);
                    (!unchanged).then_some(id)
                })
                .collect()
        });
        let unavailable = match tokio::time::timeout(Duration::from_secs(15), read).await {
            Ok(Ok(ids)) => ids,
            _ => self.ready.clone(),
        };
        for id in &unavailable {
            self.remove(*id, engine);
        }
        unavailable
    }

    /// Check the whole layout before transferring any ownership. A label in
    /// text, a repeated ID, or an omitted image cannot add or select a file.
    fn assemble(
        &self,
        text: &str,
        images: &[ImagePlacement],
        held: &[ContentPart],
    ) -> Option<(String, Vec<ContentPart>)> {
        if self.checking() || images.is_empty() || images.len() != self.ready.len() {
            return None;
        }
        let leading = text.get(..images[0].offset)?.to_owned();
        let mut parts = Vec::with_capacity(held.len() + images.len());
        for (i, image) in images.iter().enumerate() {
            if images[..i].iter().any(|other| other.id == image.id) {
                return None;
            }
            let index = self.ready.iter().position(|id| *id == image.id)?;
            parts.push(held.get(index)?.clone());
            let end = images.get(i + 1).map_or(text.len(), |next| next.offset);
            let run = text.get(image.offset..end)?;
            if !run.is_empty() {
                parts.push(ContentPart::Text { text: run.into() });
            }
        }
        parts.extend_from_slice(held.get(self.ready.len()..)?);
        Some((leading, parts))
    }
}

async fn validate(
    path: String,
    ui_tx: UnboundedSender<UiOutput>,
    permissions: Option<Arc<PermissionSessionState>>,
    route: Route,
) -> Option<ContentPart> {
    if !route.current() {
        emit_bridge_error(&ui_tx, "image discarded because the conversation changed");
        return None;
    }
    let approved = authorize_attach_image(&ui_tx, &permissions, &path).await?;
    // Decode on the blocking pool. Admission rechecks aggregate limits against
    // the current draft because the user may remove images during this read.
    let guard = route.clone();
    let read = tokio::task::spawn_blocking(move || guard.read(&approved));
    match tokio::time::timeout(Duration::from_secs(15), read).await {
        Ok(Ok(Ok(part))) if route.current() => return Some(part),
        Ok(Ok(Ok(_))) => {
            emit_bridge_error(&ui_tx, "image discarded because the conversation changed")
        }
        Ok(Ok(Err(error))) => {
            emit_bridge_error(&ui_tx, &format!("image attachment failed: {error}"))
        }
        Ok(Err(_)) => emit_bridge_error(&ui_tx, "image validation failed"),
        Err(_) => emit_bridge_error(&ui_tx, "image validation timed out"),
    }
    None
}
