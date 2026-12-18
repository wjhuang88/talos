//! Private decisions for one live task. Only the host can admit a package.
use super::*;
use crate::runtime_host::{
    RuntimeCommand,
    languages::{Review, Update},
};
use talos_runtime::managed_languages::LanguageStatus;

#[derive(Default)]
pub(super) struct Pending {
    pub prompt: Option<String>,
    pub review: Option<Review>,
}

impl LiveTask {
    pub(super) fn send_prompt(&mut self, prompt: String) {
        if self
            .commands
            .as_ref()
            .is_some_and(|tx| tx.try_send(RuntimeCommand::Submit(prompt)).is_ok())
        {
            self.running = true;
            self.output.clear();
            self.turn_id = None;
            self.unavailable_tools.clear();
            self.status = LiveStatus::Connecting;
        } else {
            self.status = LiveStatus::HostBusy;
        }
    }

    fn matches_input(&self, workspace: &str, prompt: &str) -> bool {
        self.workspace.as_deref() == Some(workspace)
            && self.pending.as_ref().is_some_and(|pending| {
                pending
                    .prompt
                    .as_deref()
                    .is_none_or(|queued| queued == prompt)
            })
    }

    pub(super) fn decide(&mut self, id: uuid::Uuid, allow: bool, workspace: &str, prompt: &str) {
        if self.closing
            || self
                .pending
                .as_ref()
                .and_then(|p| p.review.as_ref())
                .is_none_or(|r| r.id != id)
        {
            return;
        }
        if !allow
            || !self.matches_input(workspace, prompt)
            || !self
                .pending
                .as_mut()
                .and_then(|p| p.review.take())
                .is_some_and(Review::approve)
        {
            self.request_cancel();
        }
    }

    pub(super) fn language_event(&mut self, update: Update, workspace: &str, prompt: &str) {
        if self.closing || self.status == LiveStatus::Cancelling {
            return;
        }
        if self.pending.is_some() && !self.matches_input(workspace, prompt) {
            self.request_cancel();
            return;
        }
        match update {
            Update::Review(review) => {
                if let Some(pending) = &mut self.pending {
                    pending.review = Arc::into_inner(review);
                    if pending.review.is_none() {
                        self.request_cancel();
                    }
                }
            }
            Update::Selected(status) => {
                self.selected = status;
                if let Some(pending) = self.pending.take() {
                    self.status = LiveStatus::Ready;
                    if let Some(prompt) = pending.prompt {
                        self.send_prompt(prompt);
                    }
                }
            }
            Update::Rejected => {
                self.pending = None;
                self.status = LiveStatus::ReviewFailed;
            }
        }
    }
}

fn name(language: Language) -> &'static str {
    match language {
        Language::Rust => "Rust",
        Language::Python => "Python",
    }
}

impl DesktopWindow {
    pub(super) fn language_picker(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let zh = self.state.locale == Locale::Chinese;
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .flex_shrink_0()
            .child(div().text_sm().child(if zh {
                "本次任务的已安装语言包（可选）"
            } else {
                "Installed packages for this task (optional)"
            }))
            .children(
                [Language::Rust, Language::Python]
                    .into_iter()
                    .map(|language| {
                        self.command(
                            language.id(),
                            name(language),
                            Command::ToggleLanguage(language),
                            cx,
                        )
                        .into_any_element()
                    }),
            )
    }

    pub(super) fn language_report(&self, status: &[LanguageStatus]) -> impl IntoElement {
        let zh = self.state.locale == Locale::Chinese;
        div()
            .flex()
            .flex_wrap()
            .flex_shrink_0()
            .gap_2()
            .children(status.iter().map(|row| {
                let state = match (row.retired, row.initialized, zh) {
                    (true, _, true) => "已停用",
                    (true, _, false) => "Retired",
                    (_, true, true) => "已初始化",
                    (_, true, false) => "Initialized",
                    (_, false, true) => "等待首次使用",
                    (_, false, false) => "Waiting for first use",
                };
                div()
                    .rounded_md()
                    .bg(rgb(0xe5e9f0))
                    .px_3()
                    .py_2()
                    .text_sm()
                    .child(format!("{} {} · {state}", name(row.language), row.version))
            }))
    }

    pub(super) fn review_key(
        &mut self,
        event: &gpui::KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(live) = self.live.as_mut().filter(|live| live.pending.is_some()) else {
            return;
        };
        let scroll = &self.live_form_scroll;
        let mut offset = scroll.offset();
        let page = scroll.bounds().size.height * 0.8;
        let end = -scroll.max_offset().y;
        match event.keystroke.key.as_str() {
            "pageup" => offset.y = (offset.y + page).min(px(0.)),
            "pagedown" => offset.y = (offset.y - page).max(end),
            "home" => offset.y = px(0.),
            "end" => offset.y = end,
            "escape" => {
                live.request_cancel();
                offset.y = px(0.);
            }
            _ => return,
        }
        scroll.set_offset(offset);
        window.prevent_default();
        cx.stop_propagation();
        cx.notify();
    }

    pub(super) fn language_review(
        &self,
        pending: &Pending,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let zh = self.state.locale == Locale::Chinese;
        let panel = div()
            .id("review-language")
            .size_full()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.live_form_scroll)
            .flex()
            .flex_col()
            .p_6()
            .gap_3()
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .child(div().text_xl().child(if zh {
                        "核对本次任务的语言包"
                    } else {
                        "Review packages for this task"
                    }))
                    .child(self.command(
                        "cancel-review",
                        if zh { "取消" } else { "Cancel" },
                        Command::CancelLive,
                        cx,
                    )),
            );
        let Some(review) = &pending.review else {
            return panel.child(if zh {
                "正在核验本地安装记录…"
            } else {
                "Checking local installation records…"
            });
        };
        let package = name(review.language);
        let proof = &review.evidence;
        panel.child(div().flex_shrink_0().p_3().rounded_md().bg(rgb(0xe5e9f0))
            .child(div().text_lg().child(format!("{package} {}", proof.version)))
            .child(div().text_sm().child(if zh {
                format!("有效期至 {}\n初始根元数据指纹（SHA-256）\n{}", proof.expiry, proof.fingerprint)
            } else {
                format!("Expires {}\nInitial root fingerprint (SHA-256)\n{}", proof.expiry, proof.fingerprint)
            })))
        .child(div().flex_shrink_0().child(if zh {
            format!("Talos Desktop 将在本次任务中使用 {package}。工具获准查询符号后，WASM 插件可以读取匹配的源代码。工具权限仍需单独判断。")
        } else {
            format!("Use {package} in this Talos Desktop task. Its WASM guest can read matching source during permitted symbol queries. Tool permissions still apply.")
        }))
        .child(div().flex_shrink_0().text_sm().child(if zh {
            "请通过独立渠道核对发布者的初始指纹，并检查下方的工作区和任务。摘要只能比对内容。每个包需在五分钟内确认。"
        } else {
            "Verify the initial fingerprint independently. Check the workspace and task below. A digest only compares content. Each review expires in five minutes."
        }))
        .child(div().flex_shrink_0().rounded_md().bg(rgb(0xffffff)).p_3().text_sm()
            .child(proof.details.clone()))
        .child(div().flex().flex_shrink_0().flex_wrap().gap_2()
            .child(self.command("decline-package", if zh {"拒绝并停止"} else {"Decline and stop"}, Command::DecideLanguage(review.id, false), cx))
            .child(self.command(review.id,
                if zh { format!("仅本次使用 {package}") } else { format!("Use {package} for this task") },
                Command::DecideLanguage(review.id, true), cx)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime_host::languages::Evidence;
    use tokio::sync::{mpsc, oneshot};
    use uuid::Uuid;

    fn task() -> (LiveTask, mpsc::Receiver<RuntimeCommand>) {
        let (commands, rx) = mpsc::channel(4);
        (
            LiveTask {
                workspace: Some("project".into()),
                commands: Some(commands),
                host_generation: Some(Uuid::new_v4()),
                pending: Some(Pending {
                    prompt: Some("run".into()),
                    review: None,
                }),
                ..Default::default()
            },
            rx,
        )
    }

    fn request(live: &mut LiveTask, lang: Language) -> (Uuid, oneshot::Receiver<()>) {
        let (review, rx) = Review::channel(
            lang,
            Evidence {
                version: "1.0.0".into(),
                expiry: "expiry".into(),
                fingerprint: "initial".into(),
                details: "private".into(),
            },
        );
        let id = review.id;
        live.language_event(Update::Review(Arc::new(review)), "project", "run");
        (id, rx)
    }

    #[test]
    fn reply_is_single_use_and_a_partial_batch_never_submits() {
        let (mut live, mut commands) = task();
        let (first, mut rust) = request(&mut live, Language::Rust);
        live.decide(first, true, "project", "run");
        assert_eq!(rust.try_recv(), Ok(()));
        let (second, mut python) = request(&mut live, Language::Python);
        live.decide(first, true, "project", "run");
        assert_eq!(python.try_recv(), Err(oneshot::error::TryRecvError::Empty));
        assert!(commands.try_recv().is_err());
        live.decide(second, false, "project", "run");
        assert_eq!(python.try_recv(), Err(oneshot::error::TryRecvError::Closed));
        assert!(matches!(commands.try_recv(), Ok(RuntimeCommand::Shutdown)));
        assert!(live.pending.is_none());
        live.language_event(Update::Selected(Vec::new()), "project", "run");
        assert!(commands.try_recv().is_err());
    }

    #[test]
    fn workspace_or_prompt_drift_withholds_the_request_and_message() {
        for (workspace, prompt) in [("other", "run"), ("project", "edited")] {
            let (mut live, mut commands) = task();
            let (id, mut decision) = request(&mut live, Language::Python);
            live.decide(id, true, workspace, prompt);
            assert_eq!(
                decision.try_recv(),
                Err(oneshot::error::TryRecvError::Closed)
            );
            assert!(matches!(commands.try_recv(), Ok(RuntimeCommand::Shutdown)));
            assert!(live.pending.is_none());
            assert!(commands.try_recv().is_err());
        }
    }

    #[test]
    fn close_switch_and_rejection_discard_late_controls() {
        for action in ["switch", "close", "reject"] {
            let (mut live, mut commands) = task();
            let (id, mut decision) = request(&mut live, Language::Rust);
            match action {
                "switch" => assert_eq!(
                    live.request_switch(AfterHostStop::NewTask),
                    HostSwitchRequest::WaitingForStop
                ),
                "close" => assert!(!live.request_close()),
                _ => live.language_event(Update::Rejected, "project", "run"),
            }
            live.decide(id, true, "project", "run");
            assert!(live.pending.is_none());
            assert_eq!(
                decision.try_recv(),
                Err(oneshot::error::TryRecvError::Closed)
            );
            if action != "reject" {
                assert!(matches!(commands.try_recv(), Ok(RuntimeCommand::Shutdown)));
            }
            let (next, quit) = live.stopped();
            assert_eq!(quit, action == "close");
            assert_eq!(next.is_some(), action == "switch");
            assert_eq!(live.status == LiveStatus::ReviewFailed, action == "reject");
            assert!(commands.try_recv().is_err());
        }
    }
}
