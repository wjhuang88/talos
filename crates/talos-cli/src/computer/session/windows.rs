//! Use the existing console event reader. Do not leave a blocking stdin task
//! behind after the operator, approval timer or session cancels a prompt.
use anyhow::{Result, bail, ensure};
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    terminal,
};
use std::{
    io::{self, Write},
    time::Duration,
};

struct Restore;

impl Drop for Restore {
    fn drop(&mut self) {
        let _ = std::panic::catch_unwind(terminal::disable_raw_mode);
    }
}

pub(super) async fn line() -> Result<String> {
    ensure!(
        !terminal::is_raw_mode_enabled()?,
        "expected a local console in line mode"
    );
    terminal::enable_raw_mode()?;
    let _restore = Restore;
    let mut line = String::new();
    loop {
        let next = std::panic::catch_unwind(|| -> io::Result<_> {
            if event::poll(Duration::ZERO)? {
                event::read().map(Some)
            } else {
                Ok(None)
            }
        })
        .map_err(|_| anyhow::anyhow!("console input failed"))??;
        match next {
            None => tokio::time::sleep(Duration::from_millis(15)).await,
            Some(Event::FocusLost | Event::Paste(_)) => bail!("Computer input interrupted"),
            Some(Event::Key(key)) if key.kind != KeyEventKind::Release => {
                let mut out = io::stderr().lock();
                match key.code {
                    KeyCode::Enter => {
                        write!(out, "\r\n")?;
                        return Ok(line);
                    }
                    KeyCode::Backspace => {
                        if line.pop().is_some() {
                            write!(out, "\x08 \x08")?;
                        }
                    }
                    KeyCode::Esc => bail!("Computer input interrupted"),
                    KeyCode::Char(ch)
                        if !ch.is_control() && !key.modifiers.contains(KeyModifiers::CONTROL) =>
                    {
                        ensure!(
                            line.len() + ch.len_utf8() <= talos_core::computer::MAX_REQUEST_BYTES,
                            "Computer input too long"
                        );
                        line.push(ch);
                        write!(out, "{ch}")?;
                    }
                    _ => bail!("expected one complete terminal line"),
                }
                out.flush()?;
            }
            _ => {}
        }
    }
}
