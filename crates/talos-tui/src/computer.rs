//! Local Computer controls. No selection, decision or approval uses the
//! conversation, transcript, credential or normal tool approval channels.
use crate::{inline_terminal::TerminalSession, private_review::Review};
use crossterm::event::{Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::{
    layout::Rect,
    style::{Color, Style},
    widgets::Paragraph,
};
use std::{io, time::Duration};
use tokio::sync::{mpsc, oneshot};

/// One host-owned page. Dropping its reply declines the action.
pub enum Page {
    /// A private local result, dismissed with Escape.
    Report(String),
    /// Application labels in the exact order of the host's snapshot.
    Pick(Vec<String>, oneshot::Sender<usize>),
    /// A review requiring an independent, fresh decision.
    Confirm(String, oneshot::Sender<()>),
}

/// One slash command, bound to the selected conversation.
pub struct Request {
    /// Progress and questions in order, ending in a report.
    pub pages: mpsc::UnboundedReceiver<Page>,
    /// False after the session is withdrawn.
    pub current: Box<dyn Fn() -> bool + Send + Sync>,
    /// Withdraw outstanding work before releasing the terminal.
    pub cancel: Box<dyn Fn() + Send + Sync>,
}

impl Drop for Request {
    fn drop(&mut self) {
        (self.cancel)();
    }
}

/// One pending model operation. The host closes the receiver on expiration.
pub struct Operation {
    /// The specific application, action and complete canonical input.
    pub review: String,
    /// Readable preview of the literal text or button effect alongside the escaped request.
    pub replacement: Option<String>,
    /// Only an explicit confirmation sends a response.
    pub approve: oneshot::Sender<()>,
}

/// Private task updates. The host supplies only matching applications and
/// revokes each reply on cancellation. Never put these events in history.
#[non_exhaustive]
pub enum TaskUpdate {
    /// Choose an instance before reviewing its identity and scope.
    Pick(Vec<String>, oneshot::Sender<usize>),
    /// Display local activity until the host confirms teardown.
    Activity {
        /// A single-line label for the application and operation.
        label: String,
        /// Stop this task immediately, even before the Actor observes Esc.
        stop: Box<dyn Fn() + Send + Sync>,
    },
    /// Clear the application and its stop handle.
    Idle,
}

type Handler = Box<dyn FnMut(&str, bool) -> Request + Send>;

#[derive(Default)]
pub(crate) struct Panel {
    pub(crate) handler: Option<Handler>,
    pub(crate) operations: Option<mpsc::Receiver<Operation>>,
    pub(crate) tasks: Option<mpsc::Receiver<TaskUpdate>>,
    activity: Option<(String, Box<dyn Fn() + Send + Sync>)>,
    job: Option<Request>,
    screen: Option<Screen>,
}

enum Screen {
    Review(Review, Page),
    Pick(Picker),
    Interrupted,
}

impl Panel {
    pub(crate) fn activity(&self) -> Option<&str> {
        self.activity.as_ref().map(|(label, _)| label.as_str())
    }

    pub(crate) fn stop_task(&self) {
        if let Some((_, stop)) = &self.activity {
            stop();
        }
    }

    pub(crate) fn detach_tasks(&mut self) {
        self.stop_task();
        self.activity = None;
        self.tasks = None;
    }

    pub(crate) fn active(&self) -> bool {
        self.job.is_some() || self.screen.is_some()
    }

    pub(crate) fn close(&mut self) {
        self.job = None;
        self.screen = None;
    }

    pub(crate) fn interrupt(&mut self) {
        if self.active() {
            self.close();
            // Keep consuming typed digits and Enter after a cancelled review.
            self.screen = Some(Screen::Interrupted);
        }
    }

    pub(crate) fn start(&mut self, text: &str, busy: bool) -> bool {
        let Some(args) = text.trim().strip_prefix("/computer") else {
            return false;
        };
        if !args.is_empty() && !args.starts_with(char::is_whitespace) {
            return false;
        }
        let Some(handler) = self.handler.as_mut() else {
            return false;
        };
        self.job = Some(handler(args.trim(), busy));
        true
    }

    fn stale(&self) -> bool {
        self.job.as_ref().is_some_and(|job| !(job.current)())
            || match &self.screen {
                Some(Screen::Review(_, Page::Confirm(_, reply))) => reply.is_closed(),
                Some(Screen::Pick(picker)) => picker.reply.is_closed(),
                _ => false,
            }
    }

    pub(crate) async fn changed(&mut self) {
        let active = self.active();
        tokio::select! {
            update = async {
                match &mut self.tasks {
                    Some(rx) => rx.recv().await,
                    None => std::future::pending().await,
                }
            } => match update {
                None => self.detach_tasks(),
                Some(TaskUpdate::Idle) => self.activity = None,
                Some(TaskUpdate::Activity {label, stop}) => {
                    self.activity = Some((format!("Esc to stop  |  {}", label.escape_default()), stop));
                }
                Some(TaskUpdate::Pick(labels, reply)) if !active && !reply.is_closed() => {
                    self.screen = Some(Screen::Pick(Picker::new(labels, reply)));
                }
                _ => {}
            },
            op = async {
                match &mut self.operations {
                    Some(rx) => rx.recv().await,
                    None => std::future::pending().await,
                }
            } => match op {
                None => self.operations = None,
                Some(op) if !active && !op.approve.is_closed() => {
                    let mut review = Review::new();
                    review.replacement = op.replacement;
                    self.screen = Some(Screen::Review(review, Page::Confirm(op.review, op.approve)));
                }
                _ => {} // Never queue an approval behind another private decision.
            },
            page = async {
                match &mut self.job {
                    Some(job) => job.pages.recv().await,
                    None => std::future::pending().await,
                }
            }, if self.screen.is_none() => match page {
                Some(Page::Pick(labels, reply)) => self.screen = Some(Screen::Pick(Picker::new(labels, reply))),
                Some(page) => self.screen = Some(Screen::Review(Review::new(), page)),
                None => self.interrupt(),
            },
            _ = tokio::time::sleep(Duration::from_millis(125)), if active => {}
        }
        if self.stale() {
            self.interrupt();
        }
    }

    pub(crate) fn input(&mut self, event: &Event) {
        if matches!(event, Event::Key(k) if k.kind == KeyEventKind::Press &&
            (k.code == KeyCode::Esc || k.code == KeyCode::Char('c') && k.modifiers.contains(KeyModifiers::CONTROL)))
        {
            self.close();
            return;
        }
        if self.stale() || matches!(event, Event::FocusLost) {
            self.interrupt();
            return;
        }
        match self.screen.as_mut() {
            Some(Screen::Review(review, page)) => {
                if review.key(event) == Some(KeyCode::Enter)
                    && matches!(page, Page::Confirm(..))
                    && let Some(Screen::Review(_, Page::Confirm(_, answer))) = self.screen.take()
                    && answer.send(()).is_err()
                {
                    self.screen = Some(Screen::Interrupted);
                }
            }
            Some(Screen::Pick(picker)) => {
                if let Some(index) = picker.input(event)
                    && let Some(Screen::Pick(picker)) = self.screen.take()
                    && picker.reply.send(index).is_err()
                {
                    self.interrupt();
                }
            }
            _ => {}
        }
    }

    pub(crate) fn draw(&mut self, terminal: &mut TerminalSession) -> io::Result<bool> {
        if !self.active() {
            return Ok(false);
        }
        if self.stale() {
            self.interrupt();
        }
        match self.screen.as_mut() {
            Some(Screen::Review(review, Page::Report(text))) => {
                review.draw(terminal, "Computer  /  Private", text, None)?
            }
            Some(Screen::Review(review, Page::Confirm(text, _))) => review.draw(
                terminal,
                "Computer  /  Private review",
                text,
                Some("Approve once"),
            )?,
            Some(Screen::Pick(picker)) => picker.draw(terminal)?,
            other => {
                let size = terminal.size()?;
                let text = if other.is_none() {
                    "Checking Computer...   Esc to cancel"
                } else {
                    "Computer request interrupted or expired. Esc to dismiss"
                };
                terminal.draw_with_cursor(size, None, |frame| {
                    frame.render_widget(
                        Paragraph::new(text),
                        Rect::new(0, 0, size.width, size.height),
                    );
                })?;
            }
        }
        Ok(true)
    }
}

struct Picker {
    labels: Vec<String>,
    reply: oneshot::Sender<usize>,
    filter: String,
    row: usize,
    shown: Option<usize>,
}

impl Picker {
    fn new(labels: Vec<String>, reply: oneshot::Sender<usize>) -> Self {
        Self {
            labels,
            reply,
            filter: String::new(),
            row: 0,
            shown: None,
        }
    }

    fn input(&mut self, event: &Event) -> Option<usize> {
        let Event::Key(k) = event else {
            self.shown = None;
            return None;
        };
        if k.kind != KeyEventKind::Press || !k.modifiers.is_empty() {
            return None;
        }
        match k.code {
            KeyCode::Enter => return self.shown.take(),
            KeyCode::Down => self.row = self.row.saturating_add(1),
            KeyCode::Up => self.row = self.row.saturating_sub(1),
            KeyCode::Backspace => {
                self.filter.pop();
                self.row = 0;
            }
            KeyCode::Char(c) if c.is_ascii_graphic() && self.filter.len() < 32 => {
                self.filter.push(c.to_ascii_lowercase());
                self.row = 0;
            }
            _ => return None,
        }
        self.shown = None;
        None
    }

    fn draw(&mut self, terminal: &mut TerminalSession) -> io::Result<()> {
        self.shown = None;
        let size = terminal.size()?;
        let (w, h) = (size.width, size.height);
        if w < 48 || h < 7 {
            return terminal.draw_with_cursor(size, None, |frame| {
                frame.render_widget(
                    Paragraph::new("Enlarge terminal or Esc to cancel"),
                    Rect::new(0, 0, w, h),
                );
            });
        }
        let matches: Vec<_> = self
            .labels
            .iter()
            .enumerate()
            .filter(|(_, name)| name.to_ascii_lowercase().contains(&self.filter))
            .collect();
        self.row = self.row.min(matches.len().saturating_sub(1));
        let count = usize::from(h - 4);
        let start = self
            .row
            .saturating_sub(count / 2)
            .min(matches.len().saturating_sub(count));
        let header = format!("Filter by name or PID > {}", self.filter);
        terminal.draw_with_cursor(size, None, |frame| {
            frame.render_widget(Paragraph::new("Computer  /  Select a running application").style(Style::default().fg(Color::Cyan)), Rect::new(1,0,w-2,1));
            frame.render_widget(Paragraph::new(header), Rect::new(1,1,w-2,1));
            if matches.is_empty() {
                frame.render_widget(Paragraph::new("No matches. Backspace to edit."), Rect::new(1,2,w-2,1));
            }
            for (i, (_, label)) in matches.iter().skip(start).take(count).enumerate() {
                let pointer = if self.row == start+i { "> " } else { "  " };
                let row = format!("{pointer}{}", label.escape_default());
                frame.render_widget(Paragraph::new(row), Rect::new(1,i as u16+2,w-2,1));
            }
            frame.render_widget(Paragraph::new("Same user. Accessibility checked on use.\nUp/Down  Enter to review  Esc to cancel"), Rect::new(1,h-2,w-2,2));
        })?;
        self.shown = matches.get(self.row).map(|(index, _)| *index);
        Ok(())
    }
}

pub(crate) fn menu_item() -> crate::panel_state::PanelItem {
    use crate::panel_state::{PanelItem, PanelItemAction};
    let modes = if cfg!(all(windows, target_arch = "x86_64", target_env = "msvc")) {
        "setup|actions|enable|status|stop|disable"
    } else {
        "setup|enable|status|stop|disable"
    };
    PanelItem {
        label: "/computer".into(),
        description: "Set up task access or select one application".into(),
        action: PanelItemAction::SlashCommand {
            command: "/computer".into(),
            arg_hint: Some(modes.into()),
            execution_mode: talos_conversation::CommandExecutionMode::RequireInput,
        },
        is_current: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::KeyEvent;
    use ratatui::layout::Size;

    fn press(code: KeyCode) -> Event {
        Event::Key(KeyEvent::new(code, KeyModifiers::NONE))
    }

    #[test]
    fn command_menu_limits_actions_to_windows_x64_msvc() {
        let crate::panel_state::PanelItemAction::SlashCommand {
            arg_hint: Some(hint),
            ..
        } = menu_item().action
        else {
            panic!("expected Computer command and modes");
        };
        let modes: Vec<_> = hint.split('|').collect();
        for mode in ["setup", "enable", "status", "stop", "disable"] {
            assert!(modes.contains(&mode));
        }
        assert_eq!(
            modes.contains(&"actions"),
            cfg!(all(windows, target_arch = "x86_64", target_env = "msvc"))
        );
    }

    #[tokio::test]
    async fn task_picker_and_stop_handles_remain_local_and_expire() -> io::Result<()> {
        use std::sync::{
            Arc,
            atomic::{AtomicBool, Ordering},
        };
        let (tx, rx) = mpsc::channel(4);
        let mut panel = Panel {
            tasks: Some(rx),
            ..Default::default()
        };
        let (reply, picked) = oneshot::channel();
        tx.try_send(TaskUpdate::Pick(vec!["A".into(), "B".into()], reply))
            .expect("pick");
        panel.changed().await;
        let mut term = TerminalSession::test_instance();
        term.set_test_size(Size::new(80, 20));
        panel.input(&press(KeyCode::Down));
        panel.draw(&mut term)?;
        panel.input(&press(KeyCode::Enter));
        assert_eq!(picked.await, Ok(1));
        assert!(!panel.active());
        let (reply, picked) = oneshot::channel();
        drop(picked);
        tx.try_send(TaskUpdate::Pick(vec!["old".into()], reply))
            .expect("closed");
        panel.changed().await;
        assert!(!panel.active());
        for idle in [true, false] {
            let stopped = Arc::new(AtomicBool::default());
            let signal = stopped.clone();
            tx.try_send(TaskUpdate::Activity {
                label: "Listing windows | Editor\n".into(),
                stop: Box::new(move || signal.store(true, Ordering::SeqCst)),
            })
            .expect("activity");
            panel.changed().await;
            assert!(!panel.active());
            assert_eq!(
                panel.activity(),
                Some("Esc to stop  |  Listing windows | Editor\\n")
            );
            if idle {
                tx.try_send(TaskUpdate::Idle).expect("idle");
                panel.changed().await;
            } else {
                panel.detach_tasks();
            }
            panel.stop_task();
            assert_eq!(stopped.load(Ordering::SeqCst), !idle);
            assert!(panel.activity().is_none());
        }
        Ok(())
    }

    #[tokio::test]
    async fn only_visible_selection_and_live_review_can_answer() -> io::Result<()> {
        let mut term = TerminalSession::test_instance();
        term.set_test_size(Size::new(80, 20));
        let (reply, picked) = oneshot::channel();
        let mut picker = Picker::new(vec!["1 editor".into(), "2 editor".into()], reply);
        picker.draw(&mut term)?;
        picker.input(&press(KeyCode::Char('2')));
        assert!(picker.input(&press(KeyCode::Enter)).is_none());
        picker.draw(&mut term)?;
        assert_eq!(picker.input(&press(KeyCode::Enter)), Some(1));
        drop(picker);
        assert!(picked.await.is_err());

        let (tx, rx) = mpsc::channel(1);
        let mut panel = Panel {
            operations: Some(rx),
            ..Default::default()
        };
        for test in ["expired", "lost", "reject", "approve"] {
            let (approve, mut response) = oneshot::channel();
            tx.send(Operation {
                review: "review".into(),
                replacement: None,
                approve,
            })
            .await
            .expect("active");
            panel.changed().await;
            panel.draw(&mut term)?;
            let Some(Screen::Review(review, _)) = &panel.screen else {
                panic!("review")
            };
            let code = review.code.clone();
            panel.input(&Event::Paste(code.clone()));
            panel.input(&press(KeyCode::Enter));
            panel.draw(&mut term)?;
            assert!(response.try_recv().is_err());
            for ch in code.chars() {
                panel.input(&press(KeyCode::Char(ch)));
            }
            panel.draw(&mut term)?;
            match test {
                "expired" => response.close(),
                "lost" => panel.input(&Event::FocusLost),
                "reject" => panel.input(&press(KeyCode::Esc)),
                _ => {}
            }
            panel.input(&press(KeyCode::Enter));
            assert_eq!(response.await.is_ok(), test == "approve");
            assert_eq!(panel.active(), matches!(test, "lost" | "expired"));
            panel.close();
        }
        Ok(())
    }
}
