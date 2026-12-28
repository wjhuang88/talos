//! Explicit local Computer selection. No configuration or workspace fallback.
use clap::Subcommand;
use std::path::PathBuf;

#[cfg(any(target_os = "linux", target_os = "macos", windows))]
mod session;
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
pub(crate) mod tui;

#[derive(Clone, Subcommand)]
pub(crate) enum ComputerCommand {
    /// Select a trusted local Computer build for one interactive terminal session.
    Session {
        /// Absolute path to a trusted local talos-computer 0.1.0 TBND.
        #[arg(long)]
        bundle: PathBuf,
        /// Independently checked lowercase SHA-256 of the entire package.
        #[arg(long)]
        sha256: String,
        /// One running, operator-selected accessible application.
        #[arg(long)]
        pid: u32,
        /// Ask the configured model for one turn. Each operation still requires human consent.
        #[arg(long)]
        agent: bool,
    },
    /// Reconcile a possible write after inspecting the application independently.
    Recover,
}

pub(crate) async fn run(command: ComputerCommand) -> anyhow::Result<()> {
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    return session::run(command).await;
    #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
    {
        let _ = command;
        anyhow::bail!("managed Computer sessions are unavailable on this platform")
    }
}

pub(crate) fn attach(
    ui: &mut talos_tui::Tui,
    route: tokio::sync::watch::Sender<tokio::sync::mpsc::Sender<talos_core::session::SessionOp>>,
    notices: tokio::sync::mpsc::UnboundedSender<talos_conversation::UiOutput>,
) {
    let (tx, rx) = tokio::sync::mpsc::channel(1);
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    {
        let (updates, task_rx) = tokio::sync::mpsc::channel(16);
        ui.set_computer_handler(tui::handler(route, tx, updates, notices), rx);
        ui.set_computer_task_updates(task_rx);
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
    {
        let _ = (route, tx, notices);
        ui.set_computer_handler(
            |_, _| report("Computer is unavailable on this platform."),
            rx,
        );
    }
}

fn report(text: &str) -> talos_tui::computer::Request {
    let (tx, pages) = tokio::sync::mpsc::unbounded_channel();
    let _ = tx.send(talos_tui::computer::Page::Report(text.to_owned()));
    talos_tui::computer::Request {
        pages,
        current: Box::new(|| true),
        cancel: Box::new(|| {}),
    }
}
