//! Explicit operator entry only. No configuration, provider or tool inventory.
use clap::{CommandFactory, FromArgMatches, Parser, Subcommand};
use std::ffi::OsString;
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

pub(crate) fn parse(
    args: impl IntoIterator<Item = OsString>,
) -> Result<(crate::Cli, Option<BrowserCommand>), clap::Error> {
    let args: Vec<_> = args.into_iter().collect();
    // Valid ordinary invocations retain exactly the original clap parsing.
    // Help and nested subcommands are both handled by the extended grammar.
    if let Ok(cli) = crate::Cli::try_parse_from(&args) {
        return Ok((cli, None));
    }
    let browser = clap::Command::new("browser")
        .about("Run an explicitly selected, isolated Browser fixture")
        .subcommand_required(true);
    let mut matches = crate::Cli::command()
        .subcommand(BrowserCommand::augment_subcommands(browser))
        .try_get_matches_from(&args)?;
    let command = if matches.subcommand_name() == Some("browser") {
        if !args.get(1).is_some_and(|arg| arg == "browser") {
            return Err(clap::Error::raw(
                clap::error::ErrorKind::ArgumentConflict,
                "Browser sessions reject top-level options. Start with talos browser",
            ));
        }
        matches
            .remove_subcommand()
            .map(|(_, mut sub)| BrowserCommand::from_arg_matches_mut(&mut sub))
            .transpose()?
    } else {
        None
    };
    Ok((crate::Cli::from_arg_matches_mut(&mut matches)?, command))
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bare_browser_is_a_prompt_and_a_session_requires_explicit_inputs() {
        for args in [
            vec!["talos", "browser"],
            vec!["talos", "-p", "browser"],
            vec!["talos", "browser", "--print"],
            vec!["talos", "--model", "browser", "browser"],
        ] {
            let (cli, command) = parse(args.into_iter().map(OsString::from)).expect("prompt");
            assert_eq!(cli.prompt.as_deref(), Some("browser"));
            assert!(cli.command.is_none() && command.is_none());
        }
        assert!(parse(["talos", "browser", "session"].map(OsString::from)).is_err());
        for args in [vec!["talos", "--help"], vec!["talos", "browser", "--help"]] {
            let Err(help) = parse(args.into_iter().map(OsString::from)) else {
                panic!("expected help");
            };
            assert_eq!(help.kind(), clap::error::ErrorKind::DisplayHelp);
            assert!(help.to_string().contains("browser"));
        }
    }
}
