//! One ephemeral desktop authority per live user submission. No part of
//! this state is reconstructed from model output, history or tool arguments.

use std::{
    panic::{AssertUnwindSafe, catch_unwind},
    sync::{Arc, Mutex, Weak},
};
use talos_core::{
    message::{ContentPart, Message, ToolCall},
    tool::{
        AgentTool, AuthorizedToolInvocation, ComputerTask, PreparedInvocationError,
        PreparedToolInvocation,
    },
};
use tokio_util::sync::CancellationToken;

/// Shared only between an Actor, its active worker and its interrupt handle.
#[derive(Clone, Default, Debug)]
pub(crate) struct Control {
    state: Arc<Mutex<State>>,
    // Shared by the runtime so a failed SDK withdrawal cannot be forgotten
    // when this turn is released or a later caller joins shutdown.
    failed: CancellationToken,
}

#[derive(Default, Debug)]
struct State {
    current: Option<Weak<dyn ComputerTask>>,
    latest: Option<String>,
    stopped: bool,
}

impl Control {
    pub(crate) fn new(failed: CancellationToken) -> Self {
        Self {
            failed,
            ..Default::default()
        }
    }

    pub(super) fn failure(&self) -> Option<crate::AgentError> {
        self.failed
            .is_cancelled()
            .then(|| crate::AgentError::ToolError("Computer cleanup unconfirmed.".into()))
    }

    // Never run host callbacks under the actor or shutdown fence lock.
    // A panic must not strand the winning shutdown plan or unwind Drop.
    pub(super) fn host<T>(&self, callback: impl FnOnce() -> T) -> Option<T> {
        match catch_unwind(AssertUnwindSafe(callback)) {
            Ok(value) => Some(value),
            Err(_) => {
                self.failed.cancel();
                None
            }
        }
    }

    pub(crate) fn interrupt(&self) {
        self.withdraw(None);
    }

    /// Accepted steering invalidates even an outstanding one-shot approval.
    pub(crate) fn steer(&self, id: String) {
        self.withdraw(Some(id));
    }

    fn withdraw(&self, id: Option<String>) {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        state.stopped |= id.is_none();
        state.latest = id;
        let current = state.current.take();
        drop(state);
        if let Some(task) = current.and_then(|task| task.upgrade()) {
            self.host(move || task.revoke());
        }
    }

    fn attach(&self, task: &Arc<dyn ComputerTask>, delivered: Option<&str>) {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if state.latest.as_deref() == delivered {
            state.latest = None;
        }
        if state.stopped || state.latest.is_some() || self.failed.is_cancelled() {
            drop(state);
            self.host(|| task.revoke());
        } else {
            state.current = Some(Arc::downgrade(task));
        }
    }

    fn pending(&self) -> bool {
        self.state.lock().is_ok_and(|state| state.latest.is_some())
    }

    fn withdrawn(&self) -> bool {
        self.failed.is_cancelled()
            || !self
                .state
                .lock()
                .is_ok_and(|state| !state.stopped && state.latest.is_none())
    }
}

// Intent classification belongs to the model. Suppress access also for
// clear help-only requests, even if the model mistakenly calls the tool.
// No wording grants access or replaces the separate operator review.
pub(super) fn actionable(messages: &[Message]) -> bool {
    fn candidate(text: &str) -> bool {
        let text = text.trim().to_ascii_lowercase();
        let text = text.strip_prefix("请").unwrap_or(&text).trim_start();
        // Ignore a final quoted literal, while keeping questions that follow
        // a quoted application name visible to the help filter.
        let text = [
            ('"', '"'),
            ('“', '”'),
            ('「', '」'),
            ('『', '』'),
            ('\'', '\''),
        ]
        .into_iter()
        .find_map(|(open, close)| {
            text.trim_end_matches(['.', '。', '!', '！'])
                .strip_suffix(close)?
                .rsplit_once(open)
                .map(|(instruction, _)| instruction)
        })
        .unwrap_or(text);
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
    // Only a Computer proposal makes later tools possible fallbacks.
    attempted: bool,
}

impl Turn {
    pub(super) fn start(
        tool: &dyn AgentTool,
        session: uuid::Uuid,
        control: Control,
        eligible: bool,
        delivered: Option<&str>,
    ) -> Option<Self> {
        if control.failed.is_cancelled() {
            return None;
        }
        let task = control.host(|| {
            if tool.name() != "computer" || !tool.requires_original_invocation() {
                return None;
            }
            tool.begin_computer_task(session)
        })??;
        control.attach(&task, delivered);
        Some(Self {
            task,
            control,
            eligible,
            attempted: false,
        })
    }

    pub(super) fn refresh_schema(
        &self,
        tools: &mut [talos_core::provider::ToolDefinition],
        image_input: bool,
    ) -> bool {
        let Some(definition) = tools.iter_mut().find(|tool| tool.name == "computer") else {
            return false;
        };
        let Some(parameters) = self
            .control
            .host(|| self.task.parameters_for_model(image_input))
            .flatten()
        else {
            return false;
        };
        if definition.parameters == parameters {
            return false;
        }
        definition.parameters = parameters;
        true
    }

    pub(super) fn revoked(&self) -> bool {
        !self.eligible
            || self.control.withdrawn()
            || self.control.host(|| self.task.revoked()).unwrap_or(true)
    }

    pub(super) fn prepare(
        &self,
        original: &[u8],
    ) -> Result<Box<dyn PreparedToolInvocation>, PreparedInvocationError> {
        self.control
            .host(|| self.task.clone().prepare(original))
            .unwrap_or(Err(PreparedInvocationError::Denied))
    }

    pub(super) async fn authorize(
        &self,
        prepared: Box<dyn PreparedToolInvocation>,
    ) -> Result<Box<dyn AuthorizedToolInvocation>, PreparedInvocationError> {
        // The host may have panicked before signalling its own review.
        self.control
            .failed
            .run_until_cancelled(prepared.authorize())
            .await
            .unwrap_or(Err(PreparedInvocationError::Denied))
    }

    pub(super) fn revoke(&mut self) {
        self.eligible = false;
        self.control.host(|| self.task.revoke());
    }

    /// Stop before a follow-up call can reach a different tool. With
    /// steering pending we must instead finish the batch without effects
    /// and let the Actor inject the newer instruction at its boundary.
    pub(super) fn stopped(&self) -> bool {
        self.attempted && self.revoked() && !self.control.pending()
    }

    pub(super) fn admit(&mut self, original: &[ToolCall], effective: &[ToolCall]) -> bool {
        let desktop = original
            .iter()
            .chain(effective)
            .any(|call| call.name == "computer");
        self.attempted |= desktop;
        if (desktop && (original.len() != 1 || original != effective))
            || (self.attempted && self.revoked())
        {
            self.revoke();
            return false;
        }
        true
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        self.revoke();
    }
}

// A restricted image is moved into one provider future. Check consent
// before *every* poll, including the first one after a credential wait.
// Wake even when the provider never sends another progress event.
pub(super) async fn with_image_authority<T>(
    authority: Option<(
        Arc<dyn talos_core::provider::ImageDisclosure>,
        std::time::Instant,
    )>,
    dispatch: impl Future<Output = T>,
) -> Option<T> {
    use futures_util::FutureExt;
    let Some((grant, expiry)) = authority else {
        return Some(dispatch.await);
    };
    tokio::pin!(dispatch);
    let checked = std::future::poll_fn(|cx| {
        if !grant.permitted() || std::time::Instant::now() >= expiry {
            return std::task::Poll::Ready(None);
        }
        dispatch.as_mut().poll(cx).map(Some)
    });
    tokio::select! {
        biased;
        _ = AssertUnwindSafe(async { grant.withdrawn().await }).catch_unwind() => None,
        () = tokio::time::sleep_until(expiry.into()) => None,
        result = checked => result,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};
    use talos_core::provider::{EphemeralImage, ImageDisclosure};

    struct Authority(CancellationToken);

    #[async_trait::async_trait]
    impl ImageDisclosure for Authority {
        fn live(&self) -> bool {
            !self.0.is_cancelled()
        }
        async fn withdrawn(&self) {
            self.0.cancelled().await
        }
    }

    #[tokio::test(start_paused = true)]
    async fn image_credit_cannot_survive_revocation_or_a_stalled_dispatch() {
        for revoke in [true, false] {
            let stop = CancellationToken::new();
            let expires = Instant::now() + Duration::from_secs(30);
            let image = EphemeralImage::png(b"\x89PNG\r\n\x1a\nprivate".to_vec(), expires)
                .expect("image")
                .restrict(Arc::new(Authority(stop.clone())));
            let authority = image.disclosure();
            let (ready, encoded) = tokio::sync::oneshot::channel();
            let (go, send) = tokio::sync::oneshot::channel();
            let dispatch = async {
                let _pixels = image.into_live_png().expect("still live");
                let _ = ready.send(());
                let _ = send.await;
                panic!("withdrawn image was sent")
            };
            let (result, ()) =
                tokio::join!(with_image_authority(authority.clone(), dispatch), async {
                    encoded.await.expect("encoded");
                    if revoke {
                        stop.cancel()
                    } else {
                        tokio::time::advance(Duration::from_secs(31)).await;
                    }
                    let _ = go.send(());
                });
            assert_eq!(result, None::<()>);
            assert_eq!(
                with_image_authority(authority, async { panic!("started late") }).await,
                None::<()>
            );
        }
    }
}
