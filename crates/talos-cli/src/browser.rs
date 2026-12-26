//! Explicit operator entry only. No configuration, provider or tool inventory.
use clap::Subcommand;
use std::path::PathBuf;

#[cfg(all(
    target_os = "linux",
    target_arch = "x86_64",
    target_pointer_width = "64",
    any(target_env = "gnu", target_env = "musl")
))]
mod session;

#[derive(Clone, Subcommand)]
pub(crate) enum BrowserCommand {
    /// Select a trusted local Browser package for one private test session on Linux x86_64.
    Session {
        /// Absolute path to the trusted talos-browser 0.1.0 static musl TBND.
        #[arg(long)]
        bundle: PathBuf,
        /// Independently verified lowercase SHA-256 of the complete package.
        #[arg(long)]
        sha256: String,
        /// System binary at /opt/google/chrome/chrome or /usr/lib/chromium/chromium.
        #[arg(long)]
        chromium: PathBuf,
    },
}

pub(crate) async fn run(command: BrowserCommand) -> anyhow::Result<()> {
    let BrowserCommand::Session {
        bundle,
        sha256,
        chromium,
    } = command;
    #[cfg(all(
        target_os = "linux",
        target_arch = "x86_64",
        target_pointer_width = "64",
        any(target_env = "gnu", target_env = "musl")
    ))]
    return session::run(&bundle, &sha256, &chromium).await;
    #[cfg(not(all(
        target_os = "linux",
        target_arch = "x86_64",
        target_pointer_width = "64",
        any(target_env = "gnu", target_env = "musl")
    )))]
    {
        let _ = (bundle, sha256, chromium);
        anyhow::bail!("Local Browser sessions require Linux x86_64 GNU or musl")
    }
}
