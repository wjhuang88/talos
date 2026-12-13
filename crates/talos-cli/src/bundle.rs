//! Explicit offline Bundle administration before configuration or model startup.

use anyhow::{Context, Result};
use clap::{Args, Subcommand};
use std::path::PathBuf;
use talos_plugin::{
    ResolutionLimits,
    signed::{self, Action, Request},
};

#[derive(Clone, Subcommand)]
pub(crate) enum BundleCommand {
    /// Verify the signed metadata and entire TBND file without recording trust.
    Verify(ReleaseArgs),
    /// Preview an exact release, or install it with explicit approval.
    Install {
        #[command(flatten)]
        install: ReleaseArgs,
        /// SHA-256 of the complete operator-reviewed install preview.
        #[arg(long)]
        approve: Option<String>,
    },
    /// Inspect the selected inactive TBND file and its offline eligibility.
    Status(Store),
    /// Preview or approve returning to the retained eligible previous version.
    Rollback {
        #[command(flatten)]
        repository: Repository,
        /// SHA-256 of the complete operator-reviewed rollback preview.
        #[arg(long)]
        approve: Option<String>,
    },
}

#[derive(Clone, Args)]
pub(crate) struct Store {
    /// Bundle ID, for example talos-languages.
    id: String,
    /// Absolute private directory. Defaults to ~/.talos/bundles.
    #[arg(long)]
    root: Option<PathBuf>,
}

#[derive(Clone, Args)]
pub(crate) struct Repository {
    #[command(flatten)]
    store: Store,
    /// Absolute local signed repository path.
    #[arg(long)]
    source: PathBuf,
    /// Independently authenticated SHA-256 of metadata/1.root.json.
    #[arg(long)]
    root_sha256: String,
}

#[derive(Clone, Args)]
pub(crate) struct ReleaseArgs {
    #[command(flatten)]
    repository: Repository,
    /// Exact X.Y.Z release.
    #[arg(long)]
    version: String,
}

impl Store {
    fn path(&self) -> Result<PathBuf> {
        self.root
            .clone()
            .or_else(|| dirs::home_dir().map(|p| p.join(".talos").join("bundles")))
            .context("no user directory, supply an absolute --root")
    }
}

pub(crate) fn run(command: &BundleCommand) -> Result<()> {
    let limits = ResolutionLimits::default();
    let (repo, action, approval) = match command {
        BundleCommand::Status(store) => {
            let status = signed::status(&store.path()?, &store.id, limits, || false)?;
            println!("{}", serde_json::to_string_pretty(&status)?);
            return Ok(());
        }
        BundleCommand::Verify(install) => {
            (&install.repository, Action::Install(&install.version), None)
        }
        BundleCommand::Install { install, approve } => (
            &install.repository,
            Action::Install(&install.version),
            approve.as_deref(),
        ),
        BundleCommand::Rollback {
            repository,
            approve,
        } => (repository, Action::Rollback, approve.as_deref()),
    };
    let root = repo.store.path()?;
    let req = Request {
        root: &root,
        source: &repo.source,
        id: &repo.store.id,
        pin: &repo.root_sha256,
        action,
    };
    if let Some(approval) = approval {
        signed::apply(&req, approval, limits, || false)
            .context("operation failed, inspect bundle status for retained trust progress")?;
        println!(
            "Selected inactive bundle {}. No activation or permissions granted.",
            req.id
        );
        return Ok(());
    }
    let preview = if matches!(command, BundleCommand::Verify(_)) {
        signed::verify(&req, limits, || false)?
    } else {
        signed::preview(&req, limits, || false)?
    };
    println!(
        "{}",
        serde_json::to_string_pretty(&serde_json::json!({
            "preview":preview,"approval_sha256":preview.approval_digest()?,
            "archive_verified":matches!(command,BundleCommand::Verify(_)),
        }))?
    );
    eprintln!(
        "Read only. Review the preview before passing --approve SHA256 to the matching install or rollback command."
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use clap::{CommandFactory, Parser};

    #[test]
    fn offline_commands_parse_before_model_setup() {
        crate::Cli::command().debug_assert();
        for subcommand in ["install", "verify", "rollback", "status"] {
            let mut args = vec!["talos", "bundle", subcommand, "talos-languages"];
            if subcommand != "status" {
                args.extend(["--source", "some-local-directory", "--root-sha256", "pin"])
            }
            if matches!(subcommand, "install" | "verify") {
                args.extend(["--version", "0.2.0"])
            }
            crate::Cli::try_parse_from(args).expect("valid offline command");
        }
    }
}
