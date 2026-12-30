//! Common terminal review for private, one-use decisions. The caller owns
//! the response channel and checks the lifetime again on delivery.
use crate::inline_terminal::TerminalSession;
use crossterm::event::{Event, KeyCode, KeyEventKind};
use ratatui::{
    layout::Rect,
    style::{Color, Style},
    widgets::Paragraph,
};
use std::{hash::BuildHasher, io};
use unicode_width::UnicodeWidthChar;

// A readability aid for non-ASCII text, never a substitute for
// the complete escaped request below it. Keep untrusted text on its own
// rows. Escape control codes, format characters and zero-width glyphs.
fn literal_rows(value: &str, width: usize) -> Vec<String> {
    let mut rows = vec![String::from("Text preview")];
    let mut row = String::new();
    let mut used = 0;
    let mut escaped = String::new();
    for ch in value.chars() {
        if ch.width().unwrap_or_default() == 0 {
            escaped.extend(ch.escape_default());
        } else {
            escaped.extend(ch.escape_debug());
        }
    }
    for ch in escaped.chars() {
        let cells = ch.width().unwrap_or(1);
        if used + cells > width {
            rows.push(std::mem::take(&mut row));
            used = 0;
        }
        row.push(ch);
        used += cells;
    }
    rows.push(row);
    rows
}

pub(crate) struct Review {
    pub(crate) code: String,
    typed: String,
    pub(crate) replacement: Option<String>,
    offset: usize,
    next: usize,
    size: (u16, u16),
    visible: bool,
    armed: bool,
}

impl Review {
    pub(crate) fn new() -> Self {
        // A fresh visual challenge prevents queued input from accepting the
        // next prompt. It is neither a credential nor a reusable grant.
        let nonce = std::collections::hash_map::RandomState::new().hash_one(());
        Self {
            code: format!("{:06}", nonce % 1_000_000),
            typed: String::new(),
            replacement: None,
            offset: 0,
            next: 0,
            size: (0, 0),
            visible: false,
            armed: false,
        }
    }

    pub(crate) fn draw(
        &mut self,
        terminal: &mut TerminalSession,
        title: &str,
        text: &str,
        confirm: Option<&str>,
    ) -> io::Result<()> {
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
        // Keep the review geometry exact for digests, paths and escaped values.
        let mut rows = match self.replacement.as_deref() {
            Some(value) if !value.is_ascii() => literal_rows(value, usize::from(width - 2)),
            _ => Vec::new(),
        };
        for line in text.lines() {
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
        } else if let Some(label) = confirm {
            format!("{label}  Type {} + Enter  {}", self.code, self.typed)
        } else {
            String::new()
        };
        let title = Paragraph::new(title).style(Style::default().fg(Color::Cyan));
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

    // Enter is returned only after drawing the complete review followed by
    // a frame with the correct code. Never grant from a paste or key repeat.
    pub(crate) fn key(&mut self, event: &Event) -> Option<KeyCode> {
        let Event::Key(key) = event else {
            if matches!(event, Event::Paste(_) | Event::Resize(..)) {
                self.typed.clear();
                self.armed = false;
                self.visible = false;
            }
            return None;
        };
        if key.kind != KeyEventKind::Press || !key.modifiers.is_empty() {
            return None;
        }
        if matches!(key.code, KeyCode::PageUp | KeyCode::PageDown) {
            self.offset = if key.code == KeyCode::PageUp {
                self.offset
                    .saturating_sub(usize::from(self.size.1.saturating_sub(3)))
            } else {
                self.next
            };
            self.typed.clear();
            self.armed = false;
            self.visible = false;
            return None;
        }
        if !self.visible {
            return None;
        }
        self.armed = match key.code {
            KeyCode::Char(n) if n.is_ascii_digit() && self.typed.len() < 6 => {
                self.typed.push(n);
                false
            }
            KeyCode::Backspace => {
                self.typed.pop();
                false
            }
            KeyCode::Enter if !self.armed => {
                self.typed.clear();
                false
            }
            KeyCode::Char(_) => {
                self.armed = false;
                self.typed.clear();
                return Some(key.code);
            }
            _ => return Some(key.code),
        };
        None
    }
}

#[cfg(test)]
mod tests {
    use super::literal_rows;
    use unicode_width::UnicodeWidthStr;

    #[test]
    fn preview_wraps_double_width_and_escapes_terminal_and_invisible_text() {
        let rows = literal_rows("中文A🙂B\n\\\x1b[31m\u{202e}\u{200b}Z", 5);
        assert_eq!(rows[0], "Text preview");
        assert_eq!(rows[1], "中文A");
        assert!(rows[1..].iter().all(|row| row.width() <= 5));
        assert_eq!(
            rows[1..].concat(),
            r"中文A🙂B\n\\\u{1b}[31m\u{202e}\u{200b}Z"
        );
    }
}
