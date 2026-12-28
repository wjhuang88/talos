//! Interactive language requests stay on a local channel, separate from
//! conversation input, tool approval, transcripts and session persistence.

#[cfg(test)]
mod tests;

use crate::{inline_terminal::TerminalSession, private_review::Review};
use crossterm::event::{Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::{layout::Rect, widgets::Paragraph};
use std::{io, time::Duration};
use tokio::sync::{mpsc, oneshot};

/// Live choices supported by the language panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    /// Ask about an external provider even though a built-in is available.
    External,
    /// Change the preferred site without connecting.
    Swap,
    /// Request authenticated metadata only.
    Review,
    /// Request a private policy preview only.
    Disable,
    /// Confirm this exact policy change.
    ConfirmDisable,
    /// Confirm the installation and future use described on this page.
    Install,
}

/// One screen and a response channel never reused for another screen.
pub struct Page {
    /// Private, local text. Do not include untrusted terminal instructions.
    pub text: String,
    /// Choices allowed on this page. At most one may require confirmation.
    pub choices: Vec<Choice>,
    /// Absent for a report without actions.
    pub reply: Option<oneshot::Sender<Choice>>,
}

/// Host-owned work for one interactive request. No dependency on a plugin runtime.
pub struct Request {
    /// Progress, private choices and the result, in order.
    pub pages: mpsc::UnboundedReceiver<Page>,
    /// False after session replacement, including a reused generation.
    pub current: Box<dyn Fn() -> bool + Send + Sync>,
    /// Serialize cancellation with the host's final publication.
    pub cancel: Box<dyn Fn() + Send + Sync>,
}

impl Drop for Request {
    fn drop(&mut self) {
        (self.cancel)();
    }
}

pub(crate) type Handler = Box<dyn FnMut(&str, bool) -> Request + Send>;

pub(crate) fn menu_item() -> crate::panel_state::PanelItem {
    use crate::panel_state::{PanelItem, PanelItemAction};
    PanelItem {
        label: "/language".into(),
        description: "Check rust, python or go locally in this session".into(),
        action: PanelItemAction::SlashCommand {
            command: "/language".into(),
            arg_hint: Some("rust|python|go [retry]".into()),
            execution_mode: talos_conversation::CommandExecutionMode::RequireInput,
        },
        is_current: false,
    }
}

#[derive(Default)]
pub(crate) struct Panel {
    pub(crate) handler: Option<Handler>,
    job: Option<Request>,
    screen: Option<Screen>,
    interrupted: bool,
}

struct Screen {
    page: Page,
    review: Review,
}

impl Screen {
    fn new(page: Page) -> Self {
        Self {
            page,
            review: Review::new(),
        }
    }

    fn confirm(&self) -> Option<Choice> {
        let mut actions = self
            .page
            .choices
            .iter()
            .copied()
            .filter(|a| matches!(a, Choice::Review | Choice::Install | Choice::ConfirmDisable));
        let action = actions.next()?;
        actions.next().is_none().then_some(action)
    }

    fn instructions(&self) -> String {
        let mut lines = Vec::new();
        for choice in &self.page.choices {
            let label = match choice {
                Choice::Swap => "[M] Swap site order",
                Choice::External => "[E] Consider an external provider",
                Choice::Disable => "[D] Preview disabling this package",
                Choice::Review | Choice::Install | Choice::ConfirmDisable => continue,
            };
            lines.push(label);
        }
        lines.join("\n")
    }

    fn draw(&mut self, terminal: &mut TerminalSession) -> io::Result<()> {
        let label = self.confirm().map(|action| match action {
            Choice::Review => "Review online",
            Choice::Install => "Confirm install",
            _ => "Confirm disable",
        });
        let text = format!("{}\n{}", self.page.text, self.instructions());
        self.review
            .draw(terminal, "Language packages  /  Private", &text, label)
    }
}

impl Panel {
    pub(crate) fn active(&self) -> bool {
        self.job.is_some() || self.interrupted
    }

    pub(crate) fn close(&mut self) {
        self.job = None;
        self.screen = None;
        self.interrupted = false;
    }

    // Cancel now, but keep owning input across batches. Trailing digits and
    // Enter must never reach an unrelated approval or a new session's chat.
    pub(crate) fn interrupt(&mut self) {
        if self.job.is_some() {
            self.close();
            self.interrupted = true;
        }
    }

    pub(crate) fn start(&mut self, text: &str) -> bool {
        let mut words = text.split_whitespace();
        if words.next() != Some("/language") {
            return false;
        }
        if self.active() {
            return true;
        }
        let Some(handler) = self.handler.as_mut() else {
            return false;
        };
        let name = words.next().unwrap_or("");
        let retry = words.next();
        let valid = matches!(retry, None | Some("retry")) && words.next().is_none();
        self.job = Some(handler(if valid { name } else { "" }, retry.is_some()));
        true
    }

    pub(crate) async fn changed(&mut self) {
        let Some(job) = self.job.as_mut() else {
            return std::future::pending().await;
        };
        tokio::select! {
            Some(page) = job.pages.recv() => self.screen = Some(Screen::new(page)),
            _ = tokio::time::sleep(Duration::from_millis(125)) => {}
        }
        if !(job.current)() {
            self.interrupt();
        }
    }

    pub(crate) fn draw(&mut self, terminal: &mut TerminalSession) -> io::Result<bool> {
        if !self.active() {
            return Ok(false);
        }
        if self.job.as_ref().is_some_and(|job| !(job.current)()) {
            self.interrupt();
        }
        if let Some(screen) = self.screen.as_mut() {
            screen.draw(terminal)?;
        } else {
            let size = terminal.size()?;
            let message = if self.interrupted {
                "Language request interrupted. Esc to dismiss"
            } else {
                "Checking language package...   Esc to cancel"
            };
            terminal.draw_with_cursor(size, None, |frame| {
                frame.render_widget(
                    Paragraph::new(message),
                    Rect::new(0, 0, size.width, size.height),
                )
            })?;
        }
        Ok(true)
    }

    pub(crate) fn input(&mut self, event: &Event) {
        if self.interrupted {
            if matches!(event, Event::Key(key) if key.kind == KeyEventKind::Press
                && key.code == KeyCode::Esc && key.modifiers.is_empty())
            {
                self.close();
            }
            return;
        }
        let Some(job) = &self.job else {
            return;
        };
        if !(job.current)() || matches!(event, Event::FocusLost) {
            self.interrupt();
            return;
        }
        if let Event::Key(key) = event
            && key.kind == KeyEventKind::Press
            && (key.code == KeyCode::Esc
                || key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL))
        {
            self.close();
            return;
        }
        let Some(screen) = self.screen.as_mut() else {
            return;
        };
        let Some(key) = screen.review.key(event) else {
            return;
        };
        let choice = match key {
            KeyCode::Char('e') => Some(Choice::External),
            KeyCode::Char('m') => Some(Choice::Swap),
            KeyCode::Char('d') => Some(Choice::Disable),
            KeyCode::Enter => screen.confirm(),
            _ => return,
        };
        if let Some(action) = choice.filter(|a| screen.page.choices.contains(a))
            && let Some(response) = screen.page.reply.take()
        {
            self.screen = None;
            if response.send(action).is_err() {
                self.interrupt();
            }
        }
    }
}
