//! One optional desktop binding per TUI Actor, never per durable session ID.
//! The route stays in the registry for redaction even after it is revoked.
mod applications;
mod command;
mod tasks;

pub(crate) use command::handler;

use super::session::{INTERACTION, operation};
use anyhow::{Result, ensure};
use std::{
    sync::{Arc, Mutex, Weak},
    time::Duration,
};
use talos_conversation::{TipKind, UiOutput};
use talos_core::{
    computer::ComputerRequest,
    tool::{
        AgentTool, ToolContribution, ToolContributionSource, ToolRegistry, ToolResult,
        ToolResultProjection,
    },
};
use talos_tools::computer_host::local::LocalApplication as Application;
use talos_tools::computer_host::{
    ComputerGrant, ComputerPermissionResolver, ManagedComputerTool,
    local::{ComputerTasks, LocalComputer, SelectionError},
};
use talos_tui::computer::Operation;
use tokio::{
    sync::{mpsc, oneshot, watch},
    time::Instant,
};
use tokio_util::sync::CancellationToken;

const RECOVERY: &str = "A write may have taken effect. Check the application and helper independently before running talos computer recover. Never replay.";
const CLEANUP: &str =
    "Computer shutdown unconfirmed. Inspect the application and helper before restarting Talos.";

#[derive(Clone)]
struct SessionUi {
    operations: mpsc::Sender<Operation>,
    updates: mpsc::Sender<talos_tui::computer::TaskUpdate>,
    notices: mpsc::UnboundedSender<UiOutput>,
    // Shared by all Actors in this TUI. No replacement after lost cleanup.
    unsafe_cleanup: CancellationToken,
}

// The supervisor owns the only persistent strong reference to the tool.
// A retained proxy or old request must not extend the helper lifetime.
enum Mode {
    Manual(Weak<ManagedComputerTool>),
    Tasks(Weak<ComputerTasks>),
}

struct Slot {
    info: String,
    mode: Mode,
    stop: CancellationToken,
    finished: watch::Receiver<Option<Result<(), &'static str>>>,
}

#[derive(Default)]
pub(crate) struct Binding {
    retired: CancellationToken,
    slot: Mutex<Option<Slot>>,
}

impl Binding {
    pub(crate) fn reserve(registry: &mut ToolRegistry) -> Result<Arc<Self>> {
        let binding = Arc::new(Self::default());
        registry.register_contribution(ToolContribution::new(
            ToolContributionSource::new("talos-cli:session-computer"),
            binding.clone(),
        ))?;
        Ok(binding)
    }

    fn tool(&self) -> Option<Arc<dyn AgentTool>> {
        let slot = self.slot.lock().ok()?;
        let active = slot.as_ref()?;
        if active.stop.is_cancelled() {
            return None;
        }
        match &active.mode {
            Mode::Manual(tool) => Some(tool.upgrade()?),
            Mode::Tasks(tool) => Some(tool.upgrade().filter(|t| t.available())?),
        }
    }

    fn tasks(&self) -> Option<Arc<ComputerTasks>> {
        let guard = self.slot.lock().ok()?;
        let slot = guard.as_ref()?;
        match &slot.mode {
            Mode::Tasks(tasks) => tasks.upgrade(),
            Mode::Manual(_) => None,
        }
    }

    fn status(&self) -> Result<String> {
        use talos_tools::computer_host::local::Reconciliation;
        let state = {
            let guard = self.slot.lock().map_err(|_| anyhow::anyhow!(CLEANUP))?;
            match guard.as_ref() {
                None if talos_plugin::archive::computer_target().is_some() => {
                    "Computer is off. Use /computer setup for task requests, /computer actions SHA256 PATH for a trusted local 0.2.0 package, /computer visual ROUTE SHA256 PATH for full actions or /computer enable for manual selection."
                }
                None => {
                    "Computer is off. Use /computer setup for task requests or /computer enable for manual selection."
                }
                Some(slot) if slot.stop.is_cancelled() => match *slot.finished.borrow() {
                    Some(Err(CLEANUP)) => return Ok(CLEANUP.into()),
                    Some(_) => {
                        "Computer session ended. Use /computer setup or /computer enable to start again."
                    }
                    None => return Ok("Stopping Computer...".into()),
                },
                Some(slot) => {
                    return Ok(format!(
                        "Computer enabled in this conversation.\n{}\n/computer disable to stop.",
                        slot.info
                    ));
                }
            }
        };
        let home =
            dirs::home_dir().ok_or_else(|| anyhow::anyhow!("Computer needs a local profile."))?;
        Ok(if Reconciliation::needs_recovery(&home)? {
            RECOVERY
        } else {
            state
        }
        .into())
    }

    pub(crate) fn retire(&self) {
        self.retired.cancel();
        if let Some(tasks) = self.tasks() {
            tasks.disable();
        }
    }

    async fn finish(&self, disable: bool) -> Result<(), &'static str> {
        let mut done = {
            let state = self.slot.lock().map_err(|_| CLEANUP)?;
            let Some(slot) = state.as_ref() else {
                return Ok(());
            };
            if !disable && !slot.stop.is_cancelled() {
                return Err("Already enabled. Use /computer disable before choosing again.");
            }
            if let Mode::Tasks(tasks) = &slot.mode
                && let Some(tool) = tasks.upgrade()
            {
                tool.disable();
            }
            slot.stop.cancel();
            slot.finished.clone()
        };
        let result = *done.wait_for(Option::is_some).await.map_err(|_| CLEANUP)?;
        if result != Some(Err(CLEANUP)) {
            let mut slot = self.slot.lock().map_err(|_| CLEANUP)?;
            if slot
                .as_ref()
                .is_some_and(|s| s.finished.same_channel(&done))
            {
                *slot = None;
            }
        }
        result.ok_or(CLEANUP)?
    }

    pub(crate) async fn shutdown(&self) -> Result<(), &'static str> {
        self.finish(true).await
    }

    fn enable(
        &self,
        selected: LocalComputer,
        target: Arc<Application>,
        info: String,
        ui: SessionUi,
        deadline: Instant,
    ) -> Result<()> {
        let mut slot = self.slot.lock().map_err(|_| anyhow::anyhow!(CLEANUP))?;
        ensure!(
            slot.is_none()
                && !self.retired.is_cancelled()
                && !ui.unsafe_cleanup.is_cancelled()
                && !ui.operations.is_closed()
                && Instant::now() < deadline,
            "Computer unavailable or review expired"
        );
        let stop = self.retired.child_token();
        let policy = Arc::new(Human {
            target,
            operations: ui.operations,
            stop: stop.clone(),
        });
        let tool = Arc::new(ManagedComputerTool::new(
            Arc::new(selected.host(policy.clone())),
            stop.clone(),
            INTERACTION,
        ));
        let (finished, receipt) = watch::channel(None);
        *slot = Some(Slot {
            info,
            mode: Mode::Manual(Arc::downgrade(&tool)),
            stop: stop.clone(),
            finished: receipt,
        });
        // Create the guards before spawn so even a task dropped before its
        // first poll revokes this route and blocks replacement.
        let cleanup = ui.unsafe_cleanup.drop_guard();
        let revoke = stop.clone().drop_guard();
        tokio::spawn(async move {
            let _cancel = revoke;
            tokio::select! {
                () = stop.cancelled() => {},
                () = selected.ended() => {},
                () = policy.operations.closed() => {},
                () = selected.revoked() => {},
            }
            stop.cancel();
            drop(tool);
            let outcome = match selected.shutdown().await {
                Ok(()) => Ok(()),
                Err(SelectionError::Pending) => Err(RECOVERY),
                Err(_) => Err(CLEANUP),
            };
            if outcome == Err(CLEANUP) {
                drop(cleanup);
            } else {
                cleanup.disarm();
            }
            if let Err(error) = outcome {
                let text = if error == RECOVERY {
                    "Computer write uncertain. Check the application and /computer status."
                } else {
                    CLEANUP
                };
                let _ = ui.notices.send(UiOutput::Tip {
                    text: text.into(),
                    kind: TipKind::Error,
                });
            }
            finished.send_replace(Some(outcome));
        });
        Ok(())
    }
}

struct Human {
    target: Arc<Application>,
    operations: mpsc::Sender<Operation>,
    stop: CancellationToken,
}

// A short session transition may be visible during review but fall between
// two supervisor samples. Revoke the entire binding on the first observation.
fn retain_selection(stop: &CancellationToken, live: bool) -> bool {
    if !live {
        stop.cancel();
    }
    !stop.is_cancelled()
}

#[async_trait::async_trait]
impl ComputerPermissionResolver for Human {
    fn take_grant(&self, _: &ComputerRequest) -> Option<ComputerGrant> {
        None
    }

    async fn request_grant(&self, request: &ComputerRequest) -> Option<ComputerGrant> {
        let (action, text) = operation(request)?;
        if !retain_selection(&self.stop, self.target.live()) {
            return None;
        }
        let review = format!(
            "{}\n{action}\nExact request\n{text}\nAllow this operation once?",
            applications::details(&self.target)
        );
        let (approve, response) = oneshot::channel();
        let replacement = match request.clone().into_operation() {
            talos_core::computer::ComputerOperation::SetValue { value, .. } => Some(value),
            _ => None,
        };
        self.operations
            .try_send(Operation {
                review,
                replacement,
                approve,
            })
            .ok()?;
        response.await.ok()?;
        if !retain_selection(&self.stop, self.target.live()) {
            return None;
        }
        Some(ComputerGrant::new(
            request.clone(),
            Instant::now() + Duration::from_secs(20),
            self.stop.child_token(),
        ))
    }
}

#[async_trait::async_trait]
impl AgentTool for Binding {
    fn name(&self) -> &str {
        "computer"
    }
    fn description(&self) -> &str {
        if let Some(tasks) = self.tasks() {
            return if tasks.visual_enabled() {
                ComputerTasks::VISUAL_DESCRIPTION
            } else if tasks.actions_enabled() {
                ComputerTasks::ACTION_DESCRIPTION
            } else {
                ComputerTasks::DESCRIPTION
            };
        }
        concat!(
            "One user-selected local application. Ask for one operation at a time. Start with ",
            r#"{"version":"talos.computer.executor/v1","operation":{"open_session":{}}}. "#,
            "Keep the same envelope and use returned IDs. Next operations: ",
            r#"{"list_windows":{"session":SESSION_ID}}, {"observe_semantic":WINDOW_OBJECT}. "#,
            "Only opaque IDs are returned. Never infer content or focus. For an explicit, unambiguous replacement only use ",
            r#"{"set_value":{"target":{"observation":OBSERVATION_OBJECT,"element":ELEMENT_ID},"value":"replacement"}}. "#,
            r#"{"close_session":{"session":SESSION_ID}} ends this binding. "#,
            "Stop on denial, failure or uncertainty. Never replay. No pixels or global input."
        )
    }
    fn parameters(&self) -> serde_json::Value {
        if let Some(tasks) = self.tasks() {
            return tasks.parameters();
        }
        ManagedComputerTool::request_schema()
    }
    fn computer_access_schema(&self, image_input: bool) -> Option<serde_json::Value> {
        self.tasks()?.computer_access_schema(image_input)
    }

    fn session_computer(&self) -> Option<Weak<dyn AgentTool>> {
        Some(match self.tool() {
            Some(tool) => Arc::downgrade(&tool),
            None => Weak::<ManagedComputerTool>::new(),
        })
    }
    fn requires_original_invocation(&self) -> bool {
        true
    }
    async fn execute(&self, _: serde_json::Value) -> ToolResult {
        ToolResult::error("original desktop invocation required")
    }
    fn project_input(&self, _: &serde_json::Value) -> serde_json::Value {
        serde_json::json!({})
    }
    fn project_result(&self, result: &ToolResult) -> ToolResultProjection {
        ToolResultProjection {
            model_content: result.content.clone(),
            display_content: "desktop invocation finished".into(),
            persistence_content: "desktop invocation finished".into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use talos_core::tool::ToolPresentationPolicy;

    #[test]
    fn observed_loss_revokes_pending_and_future_reviews_even_after_unlock() {
        let stop = CancellationToken::new();
        let pending = stop.child_token();
        assert!(retain_selection(&stop, true));
        assert!(!retain_selection(&stop, false));
        assert!(pending.is_cancelled());
        assert!(!retain_selection(&stop, true));
        assert!(stop.child_token().is_cancelled());
    }

    #[tokio::test]
    async fn disabled_binding_never_presents_executes_or_leaks_and_cannot_be_replaced() {
        let mut registry = ToolRegistry::new();
        let binding = Binding::reserve(&mut registry).expect("slot");
        assert!(Binding::reserve(&mut registry).is_err());
        assert_eq!(
            binding.parameters(),
            crate::computer_entry::managed_tool().parameters()
        );
        for policy in [
            ToolPresentationPolicy::full(),
            ToolPresentationPolicy::runtime_default().disclose_tool("computer"),
        ] {
            assert!(!policy.allows_tool(&*binding));
        }
        let input = serde_json::json!({"value":"private"});
        assert_eq!(binding.project_input(&input), serde_json::json!({}));
        let result = binding.project_result(&ToolResult::success("ephemeral".to_owned()));
        assert!(!result.display_content.contains("ephemeral"));
        assert!(!result.persistence_content.contains("ephemeral"));
        assert!(binding.requires_original_invocation());
        assert!(binding.execute(input).await.is_error);
        assert!(
            binding
                .prepare_computer_invocation(
                    br#"{"version":"talos.computer.executor/v1","operation":{"open_session":{}}}"#
                )
                .await
                .is_err()
        );
        binding.retire();
        binding.shutdown().await.expect("no helper");
        assert!(
            binding
                .session_computer()
                .expect("proxy")
                .upgrade()
                .is_none()
        );
    }
}
