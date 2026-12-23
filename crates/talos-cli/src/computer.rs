//! Explicit local Computer selection. No configuration or workspace fallback.
use clap::Subcommand;
use std::path::PathBuf;

#[cfg(target_os = "linux")]
mod linux;

#[derive(Clone, Subcommand)]
pub(crate) enum ComputerCommand {
    /// Select a trusted Linux Computer build for one interactive terminal session.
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
    #[cfg(target_os = "linux")]
    return linux::run(command).await;
    #[cfg(not(target_os = "linux"))]
    {
        let _ = command;
        anyhow::bail!("managed Computer sessions currently require Linux and AT-SPI")
    }
}
