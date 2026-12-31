//! Map shared task events to private TUI surfaces only.
use super::{
    Binding, CLEANUP, ComputerTasks, Mode, Operation, RECOVERY, SelectionError, SessionUi, Slot,
    TipKind, UiOutput, operation,
};
use anyhow::{Result, ensure};
use std::sync::Arc;
use talos_core::computer::{ComputerIntent, ComputerOperation};
use talos_tools::computer_host::local::{ComputerActionScope, ComputerEvent, ComputerTarget};
use talos_tui::computer::TaskUpdate;
use tokio::sync::{mpsc, watch};

fn identity(app: &ComputerTarget) -> String {
    format!("PID {}  {:?}", app.pid, app.executable)
}

impl SessionUi {
    fn task_event(&self, event: ComputerEvent, visual: bool) -> Option<()> {
        let decline = if visual {
            "Esc stops this visual task."
        } else {
            "Esc keeps semantic access only."
        };
        match event {
            ComputerEvent::Choose { candidates, reply } => self
                .updates
                .try_send(TaskUpdate::Pick(
                    candidates.iter().map(identity).collect(),
                    reply,
                ))
                .ok(),
            ComputerEvent::Access {
                target,
                intent,
                approve,
            } => {
                let scope = match intent {
                    ComputerIntent::Inspect => "Inspect only. No changes allowed.",
                    ComputerIntent::Replace => {
                        "Locate the only editable control. Each overwrite requires separate confirmation."
                    }
                };
                let review = format!(
                    "{}\nAllow this task to inspect this application?\n{scope}\nFor up to 10 minutes, list windows and editable control IDs without further prompts. No screenshots or text readback. OS accessibility is separate.\nCheck the process independently. Esc to decline.",
                    identity(&target)
                );
                self.operations
                    .try_send(Operation {
                        review,
                        replacement: None,
                        approve,
                    })
                    .ok()
            }
            ComputerEvent::ActionAccess {
                target,
                scope,
                approve,
            } => {
                let scope = match scope {
                    ComputerActionScope::Inspect => "Inspect only. No changes.",
                    ComputerActionScope::Replace => {
                        "Ask before each complete replacement of an editable value."
                    }
                    ComputerActionScope::Act if cfg!(unix) && !visual => {
                        "Ask before each button invocation."
                    }
                    ComputerActionScope::Act => {
                        "Ask before each control invocation, click, scroll, key or insertion."
                    }
                    _ => return None,
                };
                let capture = if cfg!(unix) && !visual {
                    "No screenshots or gestures."
                } else {
                    "Screenshots require two additional decisions."
                };
                let review = format!(
                    "{}\nAllow this task to inspect this isolated app and share eligible control labels and state with the current model?\n{scope}\nUp to 10 minutes. Only use synthetic content. {capture} Check the process independently. Esc declines.",
                    identity(&target)
                );
                self.operations
                    .try_send(Operation {
                        review,
                        replacement: None,
                        approve,
                    })
                    .ok()
            }
            ComputerEvent::Capture {
                target,
                window,
                approve,
            } => {
                let review = format!(
                    "{}\nWindow {}\nAllow local capture of this one approved client area for the current task, including verification after each visual action? Only use an isolated window with synthetic content. {decline} A separate decision controls sending images.",
                    identity(&target),
                    window.window
                );
                self.operations
                    .try_send(Operation {
                        review,
                        replacement: None,
                        approve,
                    })
                    .ok()
            }
            ComputerEvent::Disclose {
                target,
                window,
                approve,
            } => {
                let review = format!(
                    "{}\nWindow {}\nSend each requested image of this window, including verification images, to this conversation's current model for the task? The provider can retain it. {decline}",
                    identity(&target),
                    window.window
                );
                self.operations
                    .try_send(Operation {
                        review,
                        replacement: None,
                        approve,
                    })
                    .ok()
            }
            ComputerEvent::Action {
                target,
                request,
                effect,
                approve,
            } => {
                let exact = serde_json::to_string(&request).ok()?;
                let replacement = match request.into_operation() {
                    ComputerOperation::SetValue { value, .. }
                    | ComputerOperation::TypeText { text: value, .. } => Some(value),
                    ComputerOperation::InvokeElement(_) => Some(effect.clone()),
                    _ => None,
                };
                let review = format!(
                    "{}\n{effect}\nExact request\n{exact}\nVerify the target and impact. Allow this action once? Esc declines.",
                    identity(&target)
                );
                self.operations
                    .try_send(Operation {
                        review,
                        replacement,
                        approve,
                    })
                    .ok()
            }
            ComputerEvent::Replace {
                target,
                request,
                approve,
            } => {
                let (effect, text) = operation(&request)?;
                let ComputerOperation::SetValue { value, .. } = request.into_operation() else {
                    return None;
                };
                let review = format!(
                    "{}\nOne window and one editable control. {effect}\nExact request\n{text}\nAllow this overwrite once?",
                    identity(&target)
                );
                self.operations
                    .try_send(Operation {
                        review,
                        replacement: Some(value),
                        approve,
                    })
                    .ok()
            }
            ComputerEvent::Activity {
                target,
                action,
                stop,
            } => {
                let name = target.executable.file_name()?.to_string_lossy();
                self.updates
                    .try_send(TaskUpdate::Activity {
                        label: format!("{action}  |  {name} (PID {})", target.pid),
                        stop: Box::new(move || stop.cancel()),
                    })
                    .ok()
            }
            ComputerEvent::Idle => self.updates.try_send(TaskUpdate::Idle).ok(),
            ComputerEvent::Notice(text) => self
                .notices
                .send(UiOutput::Tip {
                    text: text.into(),
                    kind: TipKind::Error,
                })
                .ok(),
            _ => None,
        }
    }
}

impl Binding {
    pub(super) fn setup(
        &self,
        tool: ComputerTasks,
        mut events: mpsc::Receiver<ComputerEvent>,
        info: String,
        ui: SessionUi,
        deadline: tokio::time::Instant,
    ) -> Result<()> {
        let mut slot = self.slot.lock().map_err(|_| anyhow::anyhow!(CLEANUP))?;
        ensure!(
            slot.is_none()
                && !self.retired.is_cancelled()
                && !ui.unsafe_cleanup.is_cancelled()
                && !ui.operations.is_closed()
                && !ui.updates.is_closed()
                && tokio::time::Instant::now() < deadline,
            "Computer unavailable"
        );
        let tool = Arc::new(tool);
        let stop = self.retired.child_token();
        let (finished, receipt) = watch::channel(None);
        *slot = Some(Slot {
            info,
            mode: Mode::Tasks(Arc::downgrade(&tool)),
            stop: stop.clone(),
            finished: receipt,
        });
        let cleanup = ui.unsafe_cleanup.clone().drop_guard();
        let revoke = stop.clone().drop_guard();
        tokio::spawn(async move {
            while tool.available() {
                tokio::select! {
                    biased;
                    () = stop.cancelled() => break,
                    () = ui.updates.closed() => break,
                    () = ui.operations.closed() => break,
                    event = events.recv() => {
                        if event.and_then(|event| ui.task_event(event, tool.visual_enabled())).is_none() { break; }
                    }
                }
            }
            drop(revoke);
            let outcome = match tool.shutdown().await {
                Ok(()) => Ok(()),
                Err(SelectionError::Pending) => Err(RECOVERY),
                Err(_) => Err(CLEANUP),
            };
            if outcome != Err(CLEANUP) {
                cleanup.disarm();
            } else {
                drop(cleanup);
            }
            if let Err(text) = outcome {
                let _ = ui.task_event(ComputerEvent::Notice(text), false);
            }
            let _ = ui.task_event(ComputerEvent::Idle, false);
            finished.send_replace(Some(outcome));
        });
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn visual_review_requires_two_distinct_private_answers() {
        let (operations, mut rx) = mpsc::channel(2);
        let ui = SessionUi {
            operations,
            updates: mpsc::channel(1).0,
            notices: mpsc::unbounded_channel().0,
            unsafe_cleanup: Default::default(),
        };
        let target = ComputerTarget {
            pid: 42,
            executable: "fixture".into(),
        };
        let window = talos_core::computer::WindowRef {
            session: uuid::Uuid::new_v4(),
            window: uuid::Uuid::new_v4(),
        };
        for disclose in [false, true] {
            let (approve, mut answer) = tokio::sync::oneshot::channel();
            let target = target.clone();
            let window = window.clone();
            let event = if disclose {
                ComputerEvent::Disclose {
                    target,
                    window,
                    approve,
                }
            } else {
                ComputerEvent::Capture {
                    target,
                    window,
                    approve,
                }
            };
            ui.task_event(event, true).expect("private decision");
            let prompt = rx.try_recv().expect("prompt");
            assert!(prompt.review.contains("Esc stops this visual task"));
            assert_eq!(prompt.review.contains("provider can retain"), disclose);
            assert!(answer.try_recv().is_err());
            prompt.approve.send(()).expect("answer");
            answer.try_recv().expect("approved");
        }
    }
}
