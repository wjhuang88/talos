//! One ephemeral desktop authority per live user submission. No part of
//! this state is reconstructed from model output, history or tool arguments.

use std::sync::{Arc, Mutex, Weak};
use talos_core::{
    message::{ContentPart, Message, ToolCall},
    tool::{AgentTool, ComputerTask},
};

/// Shared only between an Actor, its active worker and its interrupt handle.
#[derive(Clone, Default, Debug)]
pub(crate) struct Control(Arc<Mutex<State>>);

#[derive(Default, Debug)]
struct State {
    current: Option<Weak<dyn ComputerTask>>,
    latest: Option<String>,
    stopped: bool,
}

impl Control {
    pub(crate) fn interrupt(&self) {
        self.withdraw(None);
    }

    /// Accepted steering invalidates even an outstanding one-shot approval.
    pub(crate) fn steer(&self, id: String) {
        self.withdraw(Some(id));
    }

    fn withdraw(&self, id: Option<String>) {
        let mut state = self.0.lock().unwrap_or_else(|e| e.into_inner());
        state.stopped |= id.is_none();
        state.latest = id;
        let current = state.current.take();
        drop(state);
        if let Some(task) = current.and_then(|task| task.upgrade()) {
            task.revoke();
        }
    }

    fn attach(&self, task: &Arc<dyn ComputerTask>, delivered: Option<&str>) {
        let mut state = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if state.latest.as_deref() == delivered {
            state.latest = None;
        }
        if state.stopped || state.latest.is_some() {
            drop(state);
            task.revoke();
        } else {
            state.current = Some(Arc::downgrade(task));
        }
    }

    fn pending(&self) -> bool {
        self.0.lock().is_ok_and(|state| state.latest.is_some())
    }
}

// Intent classification belongs to the model. Suppress access also for
// clear help-only requests, even if the model mistakenly calls the tool.
// No wording grants access or replaces the separate operator review.
pub(super) fn actionable(messages: &[Message]) -> bool {
    fn candidate(text: &str) -> bool {
        let text = text.trim().to_ascii_lowercase();
        let text = text.strip_prefix("请").unwrap_or(&text).trim_start();
        !text.is_empty()
            && ![
                "how ",
                "what ",
                "why ",
                "explain ",
                "tell me about ",
                "show me how ",
                "teach me ",
                "can you explain ",
                "could you explain ",
                "can you tell me ",
                "let's discuss ",
                "how-to",
                "do not operate",
                "如何",
                "怎么",
                "怎样",
                "问如何",
                "问怎么",
                "说说",
                "聊聊",
                "介绍",
                "解释",
                "只讨论",
                "不要操作",
            ]
            .iter()
            .any(|prefix| text.starts_with(prefix))
            && ![
                "怎么用",
                "如何使用",
                "使用方法",
                "是什么",
                "怎样使用",
                "有哪些功能",
                "如何操作",
                "how do i ",
                "how to use ",
            ]
            .iter()
            .any(|phrase| text.contains(phrase))
    }
    messages.iter().any(|message| match message {
        Message::User { content } => candidate(content),
        Message::Multimodal { parts } => parts
            .iter()
            .any(|part| matches!(part, ContentPart::Text { text } if candidate(text))),
        _ => false,
    })
}

pub(super) struct Turn {
    pub(super) task: Arc<dyn ComputerTask>,
    control: Control,
    eligible: bool,
    // A setup that is already unavailable must not prevent unrelated
    // chat tools. Once live or attempted, withdrawal blocks any fallback.
    guarded: bool,
}

impl Turn {
    pub(super) fn start(
        tool: &dyn AgentTool,
        session: uuid::Uuid,
        control: Control,
        eligible: bool,
        delivered: Option<&str>,
    ) -> Option<Self> {
        if tool.name() != "computer" || !tool.requires_original_invocation() {
            return None;
        }
        let task = tool.begin_computer_task(session)?;
        let guarded = !task.revoked();
        control.attach(&task, delivered);
        Some(Self {
            task,
            control,
            eligible,
            guarded,
        })
    }

    /// Stop before a follow-up call can reach a different tool. With
    /// steering pending we must instead finish the batch without effects
    /// and let the Actor inject the newer instruction at its boundary.
    pub(super) fn stopped(&self) -> bool {
        self.guarded && self.task.revoked() && !self.control.pending()
    }

    pub(super) fn admit(&mut self, original: &[ToolCall], effective: &[ToolCall]) -> bool {
        let desktop = original
            .iter()
            .chain(effective)
            .any(|call| call.name == "computer");
        self.guarded |= desktop;
        if (desktop && (!self.eligible || original.len() != 1 || original != effective))
            || (self.guarded && self.task.revoked())
        {
            self.task.revoke();
            return false;
        }
        true
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        self.task.revoke();
    }
}
