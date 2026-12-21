//! Interactive language requests stay on a local channel, separate from
//! conversation input, tool approval, transcripts and session persistence.

#[cfg(test)]
mod tests;

use crate::inline_terminal::TerminalSession;
use crossterm::event::{Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::{
    layout::Rect,
    style::{Color, Style},
    widgets::Paragraph,
};
use std::{hash::BuildHasher, io, time::Duration};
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
        description: "Check rust or python locally in this session".into(),
        action: PanelItemAction::SlashCommand {
            command: "/language".into(),
            arg_hint: Some("rust|python [retry]".into()),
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
    code: String,
    typed: String,
    offset: usize,
    next: usize,
    size: (u16, u16),
    visible: bool,
    armed: bool,
}

impl Screen {
    fn new(page: Page) -> Self {
        // A fresh visual challenge prevents a queued key sequence from
        // accepting a later prompt. It is never a credential or a stored grant.
        let nonce = std::collections::hash_map::RandomState::new().hash_one(());
        Self {
            page,
            code: format!("{:06}", nonce % 1_000_000),
            typed: String::new(),
            offset: 0,
            next: 0,
            size: (0, 0),
            visible: false,
            armed: false,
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
        let size = terminal.size()?;
        let (width, height) = (size.width, size.height);
        if self.size != (width, height) {
            self.offset = 0;
            self.typed.clear();
            self.size = (width, height);
        }
        self.visible = false;
        self.armed = false;
        if width < 48 || height < 7 {
            return terminal.draw_with_cursor(size, None, |frame| {
                frame.render_widget(
                    Paragraph::new("Enlarge terminal or Esc to close"),
                    Rect::new(0, 0, width, height),
                )
            });
        }
        // Keep the review geometry exact, including very long URLs, paths,
        // digests and characters with ambiguous terminal width.
        let mut rows = Vec::new();
        for line in self.page.text.lines().chain(self.instructions().lines()) {
            let mut safe = String::with_capacity(line.len());
            for c in line.chars() {
                if c.is_ascii_graphic() || c == ' ' {
                    safe.push(c);
                } else {
                    safe.extend(c.escape_default());
                }
            }
            if safe.is_empty() {
                rows.push(String::new());
            }
            for chunk in safe.as_bytes().chunks(usize::from(width - 2)) {
                rows.push(String::from_utf8_lossy(chunk).into_owned());
            }
        }
        let count = usize::from(height - 3);
        let last = (self.offset + count).min(rows.len());
        let complete = last == rows.len();
        self.next = if complete { self.offset } else { last };
        let body = rows[self.offset..last].join("\n");
        let hint = if !complete {
            "PgDn to review more".to_owned()
        } else if let Some(action) = self.confirm() {
            let label = match action {
                Choice::Review => "Review online",
                Choice::Install => "Confirm install",
                _ => "Confirm disable",
            };
            format!("{label}  Type {} + Enter  {}", self.code, self.typed)
        } else {
            String::new()
        };
        let title =
            Paragraph::new("Language packages  /  Private").style(Style::default().fg(Color::Cyan));
        let nav = if self.offset == 0 {
            "Esc to close or skip"
        } else {
            "PgUp to go back  /  Esc to close or skip"
        };
        terminal.draw_with_cursor(size, None, |frame| {
            frame.render_widget(title, Rect::new(1, 0, width - 2, 1));
            frame.render_widget(Paragraph::new(body), Rect::new(1, 1, width - 2, height - 3));
            frame.render_widget(Paragraph::new(hint), Rect::new(1, height - 2, width - 2, 1));
            frame.render_widget(Paragraph::new(nav), Rect::new(1, height - 1, width - 2, 1));
        })?;
        self.visible = complete;
        self.armed = complete && self.typed == self.code;
        Ok(())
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
        let Event::Key(key) = event else {
            if matches!(event, Event::Paste(_) | Event::Resize(..)) {
                screen.typed.clear();
                screen.armed = false;
                screen.visible = false;
            }
            return;
        };
        if key.kind != KeyEventKind::Press || !key.modifiers.is_empty() {
            return;
        }
        if matches!(key.code, KeyCode::PageUp | KeyCode::PageDown) {
            screen.offset = if key.code == KeyCode::PageUp {
                screen
                    .offset
                    .saturating_sub(usize::from(screen.size.1.saturating_sub(3)))
            } else {
                screen.next
            };
            screen.typed.clear();
            screen.armed = false;
            screen.visible = false;
            return;
        }
        if !screen.visible {
            return;
        }
        let choice = match key.code {
            KeyCode::Char('e') => Some(Choice::External),
            KeyCode::Char('m') => Some(Choice::Swap),
            KeyCode::Char('d') => Some(Choice::Disable),
            KeyCode::Char(n) if n.is_ascii_digit() && screen.typed.len() < 6 => {
                screen.typed.push(n);
                screen.armed = false;
                return;
            }
            KeyCode::Backspace => {
                screen.typed.pop();
                screen.armed = false;
                return;
            }
            KeyCode::Enter if screen.armed => screen.confirm(),
            KeyCode::Enter | KeyCode::Char(_) => {
                screen.armed = false;
                screen.typed.clear();
                return;
            }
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
