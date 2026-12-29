//! Explicit Bundle administration before configuration or model startup.

#[cfg(target_os = "linux")]
pub(crate) mod computer;
pub(crate) mod direct;
pub(crate) mod interactive;
mod transport;

use anyhow::{Context, Result};
use clap::{Args, Subcommand};
use std::path::PathBuf;
use talos_plugin::{
    ResolutionLimits,
    signed::{
        self, Action, Request,
        download::{self, DirectLanguage, Language},
    },
};
use tokio_util::sync::CancellationToken;

#[derive(Clone, Subcommand)]
pub(crate) enum BundleCommand {
    /// Download one language from GitHub Releases for future sessions. No publisher verification.
    Add {
        /// Use a canonical ID from `talos diagnostics languages` with a download ID.
        /// The isolated WASM guest can process matching source.
        #[arg(value_parser = direct_language)]
        language: DirectLanguage,
        /// Restore a pinned release offline, including the original Rust or Python 0.3.0 preview.
        #[arg(long, value_name = "FILE")]
        from_file: Option<PathBuf>,
    },
    /// Remove one direct download for future sessions. Signed choices are separate.
    Remove {
        #[arg(value_parser = direct_language)]
        language: DirectLanguage,
    },
    /// Check a native TBND for an expected target offline. Never installs or runs it.
    InspectNative {
        /// Expected target triple of the archive, independent of this machine.
        #[arg(long)]
        target: String,
        /// Explicit path to a regular .tbnd file.
        file: PathBuf,
    },
    /// Check recorded helper messages offline without starting a helper.
    CheckProtocol {
        /// Expected native capability, for example test.computer.
        #[arg(long)]
        capability: String,
        /// Explicit path to a regular local recording.
        file: PathBuf,
    },
    /// List local Bundles. The default profile also shows direct language downloads.
    List {
        /// Absolute private directory. Defaults to ~/.talos/bundles.
        #[arg(long)]
        root: Option<PathBuf>,
    },
    /// Review one installed language for use during an invocation. Does not run it.
    Session {
        /// Canonical language name (rust or python).
        #[arg(value_parser = language)]
        language: Language,
        /// Absolute private directory. Defaults to ~/.talos/bundles.
        #[arg(long)]
        root: Option<PathBuf>,
    },
    /// Migrate one default-store language for future choices. Older clients will reject it.
    PrepareChoice(ChoiceArgs),
    /// Select one installed language for later CLI and TUI use across workspaces.
    Remember(ChoiceArgs),
    /// Withdraw future use. Existing sessions stay pinned until disabled or closed.
    Forget(ChoiceArgs),
    /// Preview or approve one local exclusion. Managed sessions check it before use.
    Policy {
        #[command(flatten)]
        store: Store,
        /// Record a choice or clear it without granting consent.
        #[arg(value_enum)]
        choice: PolicyChoice,
        /// SHA-256 of the complete operator-reviewed policy preview.
        #[arg(long)]
        approve: Option<String>,
    },
    /// Inspect or explicitly remove all versions of one managed Bundle. Keeps trust and receipts.
    Uninstall {
        #[command(flatten)]
        store: Store,
        /// SHA-256 of this exact reviewed uninstall preview.
        #[arg(long)]
        approve: Option<String>,
    },
    /// Preview one language over HTTPS. Supply a reviewed approval to install it inactive.
    Download(Download),
    /// Review a renewal or withdrawal for one installed language. Fetch signed metadata only.
    Refresh(Refresh),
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
    /// Inspect the selected TBND file and its offline eligibility.
    Status {
        #[command(flatten)]
        store: Store,
        /// Compare a Rust or Python Bundle with this host's publisher records offline.
        #[arg(long)]
        publisher: bool,
    },
    /// Preview or approve returning to the retained eligible previous version.
    Rollback {
        #[command(flatten)]
        repository: Repository,
        /// SHA-256 of the complete operator-reviewed rollback preview.
        #[arg(long)]
        approve: Option<String>,
    },
}

#[derive(Clone, Copy, clap::ValueEnum)]
pub(crate) enum PolicyChoice {
    Disabled,
    Removed,
    Clear,
}

#[derive(Clone, Args)]
pub(crate) struct Download {
    /// Exactly one portable language (rust or python).
    #[arg(value_parser = language)]
    language: Language,
    /// Direct public HTTPS repository base, or github for the exact talos-plugins release.
    #[arg(long)]
    source: String,
    /// Optional second HTTPS base for the same signed files. Try it once on temporary outages.
    #[arg(long)]
    mirror: Option<String>,
    /// Exact X.Y.Z package version to install.
    #[arg(long)]
    version: String,
    /// GitHub snapshot X.Y.Z containing the signed index. Defaults to the package version.
    #[arg(long, value_name = "X.Y.Z")]
    release: Option<String>,
    /// Independently authenticated SHA-256 of metadata/1.root.json.
    #[arg(long)]
    root_sha256: String,
    /// Absolute private directory. Defaults to ~/.talos/bundles.
    #[arg(long)]
    root: Option<PathBuf>,
    /// SHA-256 of the complete operator-reviewed download preview.
    #[arg(long)]
    approve: Option<String>,
}

#[derive(Clone, Args)]
pub(crate) struct Refresh {
    /// Installed language (rust or python).
    #[arg(value_parser = language)]
    language: Language,
    /// Use the exact talos-plugins GitHub Release.
    #[arg(long, value_parser = ["github"])]
    source: String,
    /// Exact X.Y.Z tag containing the index. Can differ from the installed version.
    #[arg(long)]
    release: String,
    /// Independently authenticated SHA-256 of the same initial root used at install.
    #[arg(long)]
    root_sha256: String,
    /// Absolute private directory. Defaults to ~/.talos/bundles.
    #[arg(long)]
    root: Option<PathBuf>,
    /// Save metadata after reviewing this exact refresh preview.
    #[arg(long, value_name = "SHA256")]
    approve: Option<String>,
}

fn direct_language(name: &str) -> Result<DirectLanguage, &'static str> {
    DirectLanguage::from_name(name)
        .ok_or("choose a language with a download ID in `talos diagnostics languages`")
}

fn language(name: &str) -> Result<Language, &'static str> {
    Language::from_name(name).ok_or("choose rust or python")
}

#[derive(Clone, Args)]
pub(crate) struct ChoiceArgs {
    /// Canonical language name (rust or python) in ~/.talos/bundles.
    #[arg(value_parser = language)]
    language: Language,
    /// SHA-256 of the exact preview for this operation.
    #[arg(long)]
    approve: Option<String>,
}

#[derive(Clone, Default, Args)]
pub(crate) struct SessionChoices {
    /// Skip direct downloads and saved language choices for this invocation.
    #[arg(long)]
    pub(crate) no_saved_languages: bool,
    /// Use a reviewed installed language for this invocation. Repeat once per language.
    #[arg(long = "use-language", value_name = "NAME=SHA256", value_parser = choice)]
    pub(crate) choices: Vec<(Language, String)>,
    /// Absolute private store used for the session approvals. Defaults to ~/.talos/bundles.
    #[arg(long, value_name = "PATH", requires = "choices")]
    pub(crate) bundle_root: Option<PathBuf>,
}

fn choice(value: &str) -> Result<(Language, String), &'static str> {
    let (name, token) = value.split_once('=').ok_or("expected NAME=SHA256")?;
    if token.len() != 64
        || !token
            .bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
    {
        return Err("expected a lowercase SHA-256 from bundle session");
    }
    Ok((language(name)?, token.to_owned()))
}

#[derive(Clone, Args)]
pub(crate) struct Store {
    /// Bundle ID, for example talos-language-rust.
    id: String,
    /// Absolute private directory. Defaults to ~/.talos/bundles.
    #[arg(long)]
    root: Option<PathBuf>,
}

#[derive(Clone, Args)]
pub(crate) struct Repository {
    /// Select the signed native archive for this Talos build. Never extract or run it.
    #[arg(long)]
    native: bool,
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

pub(crate) fn store_path(root: &Option<PathBuf>) -> Result<PathBuf> {
    root.clone()
        .or_else(|| dirs::home_dir().map(|p| p.join(".talos").join("bundles")))
        .context("no user directory, supply an absolute --root")
}

pub(crate) async fn run(command: BundleCommand) -> Result<()> {
    let cancellation = CancellationToken::new();
    let _on_drop = cancellation.clone().drop_guard();
    let token = cancellation.clone();
    let mut job = tokio::task::spawn_blocking(move || execute(&command, token));
    tokio::select! {
        result = &mut job => result.context("bundle worker failed")?,
        _ = tokio::signal::ctrl_c() => {
            cancellation.cancel();
            job.await.context("bundle worker failed")?
        }
    }
}

fn edit_choice(
    args: &ChoiceArgs,
    operation: signed::session::choice::Operation,
    cancellation: CancellationToken,
) -> Result<()> {
    use signed::session::choice::{self, Operation};
    let root = store_path(&None).map_err(|_| anyhow::anyhow!("default user store unavailable"))?;
    let limits = ResolutionLimits::default();
    let cancelled = || cancellation.is_cancelled();
    if let Some(approval) = args.approve.as_deref() {
        choice::apply(&root, args.language, operation, approval, limits, cancelled)?;
        let message = match operation {
            Operation::Prepare => {
                "Prepared without saving a choice. Review bundle remember separately."
            }
            Operation::Remember => {
                "Saved for future CLI and TUI sessions. Use --no-saved-languages to skip for one invocation."
            }
            Operation::Forget => {
                "Forgot future use. Disable the package to withdraw access from existing sessions."
            }
        };
        println!("{}  {message}", args.language.name());
    } else {
        let preview = choice::preview(&root, args.language, operation, limits, cancelled)?;
        println!(
            "{}",
            serde_json::to_string_pretty(&serde_json::json!({
                "preview": preview, "approval_sha256": preview.approval_digest()?,
            }))?
        );
        eprintln!(
            "Read only. Review the scope and compatibility warning before repeating this command with --approve SHA256."
        );
    }
    Ok(())
}

fn execute(command: &BundleCommand, cancellation: CancellationToken) -> Result<()> {
    let limits = ResolutionLimits::default();
    let (repo, action, approval) = match command {
        BundleCommand::Add {
            language,
            from_file,
        } => {
            let name = language.name();
            let version = if let Some(file) = from_file {
                eprintln!(
                    "Restoring {name} from a local copy of a pinned release. {}",
                    direct::NOTICE
                );
                direct::restore(&direct::directory()?, *language, file, &cancellation)?
            } else {
                eprintln!(
                    "Adding {name} {} from {}",
                    language.version(),
                    direct::NOTICE
                );
                direct::add(
                    &direct::directory()?,
                    *language,
                    transport::Client::default(),
                    &cancellation,
                    || Ok(()),
                )?
            };
            println!(
                "Added {name} {version}. Start a new session to use it. To undo, run talos bundle remove {name}."
            );
            return Ok(());
        }
        BundleCommand::Remove { language } => {
            direct::remove(&direct::directory()?, *language)?;
            println!(
                "No direct {} download remains. Existing sessions and signed choices are unchanged.",
                language.name()
            );
            return Ok(());
        }
        BundleCommand::InspectNative { target, file } => {
            let report = talos_plugin::archive::inspect_native(file, target, || {
                cancellation.is_cancelled()
            })?;
            std::io::Write::write_all(&mut std::io::stdout().lock(), report.as_bytes())?;
            return Ok(());
        }
        BundleCommand::CheckProtocol { capability, file } => {
            let report = talos_plugin::archive::check_protocol(file, capability, || {
                cancellation.is_cancelled()
            })?;
            std::io::Write::write_all(&mut std::io::stdout().lock(), report.as_bytes())?;
            return Ok(());
        }
        BundleCommand::PrepareChoice(args) => {
            return edit_choice(
                args,
                signed::session::choice::Operation::Prepare,
                cancellation,
            );
        }
        BundleCommand::Remember(args) => {
            return edit_choice(
                args,
                signed::session::choice::Operation::Remember,
                cancellation,
            );
        }
        BundleCommand::Forget(args) => {
            return edit_choice(
                args,
                signed::session::choice::Operation::Forget,
                cancellation,
            );
        }
        BundleCommand::Session { language, root } => {
            let preview = signed::session::preview(&store_path(root)?, *language, limits, || {
                cancellation.is_cancelled()
            })?;
            println!(
                "{}",
                serde_json::to_string_pretty(&serde_json::json!({
                    "preview": preview, "approval_sha256": preview.approval_digest()?,
                }))?
            );
            eprintln!(
                "Read only. Check the publisher and initial root independently. To use this selection, pass --use-language {}=SHA256 to Talos with the same store (--bundle-root for a custom path).",
                language.name()
            );
            return Ok(());
        }
        BundleCommand::List { root } => {
            let (report, choices) =
                signed::discovery::inspect_with_choices(&store_path(root)?, None, || {
                    cancellation.is_cancelled()
                });
            let mut output = serde_json::to_value(&report)?;
            output["saved_languages"] = serde_json::to_value(choices)?;
            if root.is_none() {
                let mut direct = Vec::new();
                let dir = direct::directory()?;
                for (language, package) in direct::inventory(&dir) {
                    let version = package.ok().map(|p| p.version);
                    direct.push(serde_json::json!({
                        "language": language.name(), "version": version, "valid": version.is_some(),
                        "publisher_verified": false,
                        "enabled": version.is_some() && direct::enabled(&dir, language).is_ok(),
                    }));
                }
                if !direct.is_empty() {
                    output["direct_languages"] = direct.into();
                }
            }
            println!("{}", serde_json::to_string_pretty(&output)?);
            return Ok(());
        }
        BundleCommand::Policy {
            store,
            choice,
            approve,
        } => {
            use signed::{discovery::Exclusion, policy};
            let root = store_path(&store.root)?;
            let req = policy::Request {
                root: &root,
                id: &store.id,
                exclusion: match choice {
                    PolicyChoice::Disabled => Some(Exclusion::Disabled),
                    PolicyChoice::Removed => Some(Exclusion::Removed),
                    PolicyChoice::Clear => None,
                },
            };
            let cancelled = || cancellation.is_cancelled();
            if let Some(approval) = approve {
                policy::apply(&req, approval, limits, cancelled)?;
                println!(
                    "Policy confirmed for {}. Files retained. Managed sessions check exclusions before use.",
                    req.id
                );
            } else {
                let preview = policy::preview(&req, limits, cancelled)?;
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "preview": preview,
                        "approval_sha256": preview.approval_digest()?,
                    }))?
                );
                eprintln!(
                    "Read only. Review the policy change before repeating this command with --approve SHA256. A null requested_exclusion clears the entry. No uninstall or activation."
                );
            }
            return Ok(());
        }
        BundleCommand::Uninstall { store, approve } => {
            let root = store_path(&store.root)?;
            let cancelled = || cancellation.is_cancelled();
            if let Some(token) = approve {
                signed::uninstall::apply(&root, &store.id, token, limits, cancelled)?;
                println!(
                    "Removed the approved payloads for {}. Trust and receipts retained. Reinstall requires fresh consent.",
                    store.id
                );
            } else {
                let preview = signed::uninstall::preview(&root, &store.id, limits, cancelled)?;
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "preview": preview, "approval_sha256": preview.approval_digest()?,
                    }))?
                );
                eprintln!(
                    "Read only. Stop older hosts. Review every version and the loss of rollback before repeating this command with --approve SHA256."
                );
            }
            return Ok(());
        }
        BundleCommand::Refresh(args) => {
            let report = args
                .retrieve(limits, cancellation, transport::Client::default())
                .context("refresh failed, inspect bundle status for retained trust progress")?;
            println!("{}", serde_json::to_string_pretty(&report)?);
            if args.approve.is_none() {
                eprintln!(
                    "Read only. Review the signed index and its effect before repeating this refresh with --approve SHA256."
                );
            }
            return Ok(());
        }
        BundleCommand::Download(args) => {
            let result = args
                .retrieve(limits, cancellation, transport::Client::default())
                .context("download failed, inspect bundle status for retained trust progress")?;
            if let Some(report) = result {
                println!("{}", serde_json::to_string_pretty(&report)?);
                if args.approve.is_none() {
                    eprintln!(
                        "Read only. Requested metadata only. Check the publisher and pin independently. Review the preview before using --approve SHA256 on the same download command."
                    );
                }
            } else {
                println!(
                    "Selected inactive bundle {}. No activation or permissions granted.",
                    args.language.id()
                );
            }
            return Ok(());
        }
        BundleCommand::Status { store, publisher } => {
            let root = store_path(&store.root)?;
            let output = if *publisher {
                let report = signed::publisher::inspect(&root, &store.id, limits, || {
                    cancellation.is_cancelled()
                })?;
                let output = serde_json::to_string_pretty(&report)?;
                if cancellation.is_cancelled() {
                    return Err(signed::Error::Cancelled.into());
                }
                output
            } else {
                let status =
                    signed::status(&root, &store.id, limits, || cancellation.is_cancelled())?;
                serde_json::to_string_pretty(&status)?
            };
            println!("{output}");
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
    let root = store_path(&repo.store.root)?;
    let req = Request {
        root: &root,
        source: &repo.source,
        id: &repo.store.id,
        pin: &repo.root_sha256,
        action,
    };
    let cancelled = || cancellation.is_cancelled();
    if let Some(approval) = approval {
        if repo.native {
            signed::native::apply(&req, approval, limits, cancelled)
        } else {
            signed::apply(&req, approval, limits, cancelled)
        }
        .context("operation failed, inspect bundle status for retained trust progress")?;
        println!(
            "Selected inactive bundle {}. No activation or permissions granted.",
            req.id
        );
        return Ok(());
    }
    let preview = match (repo.native, matches!(command, BundleCommand::Verify(_))) {
        (true, true) => signed::native::verify(&req, limits, cancelled),
        (true, false) => signed::native::preview(&req, limits, cancelled),
        (false, true) => signed::verify(&req, limits, cancelled),
        (false, false) => signed::preview(&req, limits, cancelled),
    }?;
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

// Share cancellation, deadline and alternate-site budgets with the private TUI.
fn requests<'a>(
    client: &'a mut transport::Client,
    base: &'a str,
    paired: bool,
    cancellation: &'a CancellationToken,
    deadline: tokio::time::Instant,
) -> impl FnMut(&str, &str, usize) -> Result<Option<Vec<u8>>, signed::Error> + 'a {
    let handle = tokio::runtime::Handle::current();
    move |site, path, limit| {
        handle.block_on(async {
            let now = tokio::time::Instant::now();
            if now >= deadline {
                return Err(signed::Error::Cancelled);
            }
            // Reserve half the remaining time for replay and the second route.
            let cut = if paired && site == base {
                now + (deadline - now) / 2
            } else {
                deadline
            };
            let response = tokio::time::timeout_at(cut, client.fetch(site, path, limit));
            tokio::select! {
                biased;
                _ = cancellation.cancelled() => Err(signed::Error::Cancelled),
                result = response => match result {
                    Ok(value) => value,
                    Err(_) if tokio::time::Instant::now() < deadline => Err(signed::Error::Unavailable),
                    Err(_) => Err(signed::Error::Cancelled),
                },
            }
        })
    }
}

impl Refresh {
    fn retrieve(
        &self,
        limits: ResolutionLimits,
        cancellation: CancellationToken,
        mut client: transport::Client,
    ) -> Result<serde_json::Value> {
        use signed::refresh;
        let deadline = tokio::time::Instant::now() + limits.timeout;
        let root = store_path(&self.root)?;
        if self.source != "github" {
            return Err(signed::Error::Endpoint.into());
        }
        let base = self.language.github_base(&self.release)?;
        client.configure((&base, None), self.language, &self.release)?;
        let request = refresh::Request {
            root: &root,
            language: self.language,
            release: &self.release,
            pin: &self.root_sha256,
        };
        let cancelled = || cancellation.is_cancelled() || tokio::time::Instant::now() >= deadline;
        let mut get = requests(&mut client, &base, false, &cancellation, deadline);
        let fetch = |path: &str, limit: usize| get(&base, path, limit);
        if let Some(approval) = &self.approve {
            let report = refresh::apply(&request, approval, limits, cancelled, fetch)?;
            Ok(serde_json::json!({ "refreshed": report }))
        } else {
            let preview = refresh::preview(&request, limits, cancelled, fetch)?;
            Ok(serde_json::json!({
                "preview": preview,
                "approval_sha256": preview.approval_digest()?,
            }))
        }
    }
}

impl Download {
    // Runs only on a blocking worker. No workspace configuration or model
    // state can override this explicit source, destination or initial pin.
    fn retrieve(
        &self,
        limits: ResolutionLimits,
        cancellation: CancellationToken,
        mut client: transport::Client,
    ) -> Result<Option<serde_json::Value>> {
        let deadline = tokio::time::Instant::now() + limits.timeout;
        let root = store_path(&self.root)?;
        let canonical = |value: &str| {
            if value.ends_with('/') {
                value.to_owned()
            } else {
                format!("{value}/")
            }
        };
        let release = match self.release.as_deref() {
            Some(tag) if self.source == "github" && self.mirror.is_none() => tag,
            Some(_) => anyhow::bail!("--release requires --source github without --mirror"),
            None => &self.version,
        };
        let base = if self.source == "github" {
            self.language.github_base(release)?
        } else {
            canonical(&self.source)
        };
        let alternate = self.mirror.as_deref().map(canonical);
        client.configure((&base, alternate.as_deref()), self.language, release)?;
        let request = download::Request {
            root: &root,
            base: &base,
            language: self.language,
            version: &self.version,
            pin: &self.root_sha256,
        };
        let cancelled = || cancellation.is_cancelled() || tokio::time::Instant::now() >= deadline;
        let mut fetch = requests(
            &mut client,
            &base,
            alternate.is_some(),
            &cancellation,
            deadline,
        );
        if let Some(site) = alternate.as_deref() {
            let report = if let Some(approval) = &self.approve {
                let delivery =
                    download::mirror::apply(&request, site, approval, limits, cancelled, fetch)?;
                serde_json::json!({
                    "selected_inactive": self.language.id(),
                    "metadata_source": delivery.metadata_source,
                    "target_source": delivery.target_source,
                    "cache_reused": delivery.target_source.is_none(),
                })
            } else {
                let (preview, responding) =
                    download::mirror::preview(&request, site, limits, cancelled, fetch)?;
                serde_json::json!({
                    "preview": preview,
                    "approval_sha256": preview.approval_digest()?,
                    "metadata_source": responding,
                    "archive_verified": false,
                })
            };
            return Ok(Some(report));
        }
        let fetch = |path: &str, limit: usize| fetch(&base, path, limit);
        if let Some(approval) = &self.approve {
            download::apply(&request, approval, limits, cancelled, fetch)?;
            Ok(None)
        } else {
            let preview = download::preview(&request, limits, cancelled, fetch)?;
            Ok(Some(serde_json::json!({
                "preview": preview,
                "approval_sha256": preview.approval_digest()?,
                "archive_verified": false,
            })))
        }
    }
}

#[cfg(test)]
mod tests {
    use clap::{CommandFactory, Parser};

    #[test]
    fn session_names_and_approvals_are_exact() {
        fn parse(args: Vec<&str>) -> Result<crate::Cli, clap::Error> {
            crate::Cli::try_parse_from(args)
        }
        let digest = "ab".repeat(32);
        for name in ["rust", "python"] {
            parse(vec!["talos", "bundle", "session", name]).expect("offline review");
            let choice = format!("{name}={digest}");
            parse(vec![
                "talos",
                "--use-language",
                &choice,
                "--bundle-root",
                "/store",
            ])
            .expect("explicit session use");
        }
        for name in ["rs", "py", "Python", " rust", "go"] {
            assert!(parse(vec!["talos", "bundle", "session", name]).is_err());
            assert!(parse(vec!["talos", "--use-language", &format!("{name}={digest}")]).is_err());
        }
        for value in [
            "rust",
            "rust=",
            "rust=123",
            &format!("rust={}", digest.to_uppercase()),
        ] {
            assert!(parse(vec!["talos", "--use-language", value]).is_err());
        }
        assert!(parse(vec!["talos", "--bundle-root", "/store"]).is_err());
    }

    #[test]
    fn refresh_requires_an_explicit_language_and_exact_github_source() {
        let mut args = vec![
            "talos",
            "bundle",
            "refresh",
            "rust",
            "--source",
            "github",
            "--release",
            "1.0.0",
            "--root-sha256",
            "pin",
        ];
        crate::Cli::try_parse_from(&args).expect("metadata only");
        for option in ["--mirror", "--version", "--native"] {
            let mut extra = args.clone();
            extra.extend([option, "unexpected"]);
            assert!(crate::Cli::try_parse_from(extra).is_err());
        }
        for (i, value) in [
            (3, "go"),
            (5, "https://github.com/"),
            (5, "local"),
            (6, "--version"),
        ] {
            let mut extra = args.clone();
            extra[i] = value;
            assert!(crate::Cli::try_parse_from(extra).is_err());
        }
        args.drain(4..6);
        assert!(crate::Cli::try_parse_from(args).is_err());
    }

    #[test]
    fn publisher_view_is_explicit_and_read_only() {
        let mut args = vec![
            "talos",
            "bundle",
            "status",
            "talos-language-python",
            "--publisher",
        ];
        crate::Cli::try_parse_from(&args).expect("offline publisher inspection");
        for option in ["--approve", "--source", "--root-sha256"] {
            let mut extra = args.clone();
            extra.extend([option, "private"]);
            assert!(crate::Cli::try_parse_from(extra).is_err());
        }
        args[2] = "list";
        args.remove(3);
        assert!(crate::Cli::try_parse_from(args).is_err());
    }

    #[test]
    fn offline_commands_parse_before_model_setup() {
        crate::Cli::command().debug_assert();
        crate::Cli::try_parse_from(["talos", "bundle", "list"]).expect("managed inventory");
        for subcommand in ["install", "verify", "rollback", "status"] {
            let mut args = vec!["talos", "bundle", subcommand, "talos-languages"];
            if subcommand != "status" {
                args.extend(["--source", "some-local-directory", "--root-sha256", "pin"])
            }
            if matches!(subcommand, "install" | "verify") {
                args.extend(["--version", "0.2.0"])
            }
            crate::Cli::try_parse_from(&args).expect("valid offline command");
            args.push("--native");
            assert_eq!(
                crate::Cli::try_parse_from(&args).is_ok(),
                subcommand != "status"
            );
            args.extend(["--target", "x86_64-pc-windows-msvc"]);
            assert!(crate::Cli::try_parse_from(&args).is_err());
        }
    }
}
