use super::{Binding, CLEANUP, INTERACTION, SessionUi, UiOutput, applications};
use crate::session_transition::session_plugins;
use anyhow::{Context, Result, bail, ensure};
use std::{
    io::{self, IsTerminal},
    path::PathBuf,
    sync::{Arc, Mutex, MutexGuard},
};
use talos_core::session::SessionOp;
use talos_tools::computer_host::local::{ComputerPackageTarget, ComputerTasks, LocalComputer};
use talos_tui::computer::{Operation, Page, Request};
use tokio::{
    sync::{mpsc, oneshot, watch},
    time::Instant,
};
use tokio_util::sync::CancellationToken;

const USAGE: &str = "Use /computer setup for ordinary chat or /computer enable to select manually.\nFor local 0.2.0 actions use /computer actions SHA256 PATH.\nFor full actions use /computer visual windows|macos|x11|wayland SHA256 PATH.\nFor a trusted local build append SHA256 /absolute/file.tbnd.\n/computer status, /computer stop or /computer disable";
type Sender = mpsc::Sender<SessionOp>;

fn visual_choice(choice: &str) -> Result<(ComputerPackageTarget, &str)> {
    let (route, rest) = choice.split_once(' ').context(USAGE)?;
    let target = match route {
        "windows" => ComputerPackageTarget::WindowsVisual,
        "macos" => ComputerPackageTarget::MacVisual,
        "x11" => ComputerPackageTarget::X11Visual,
        "wayland" => ComputerPackageTarget::WaylandVisual,
        _ => bail!(USAGE),
    };
    Ok((target, rest.trim_start()))
}

fn platform() -> Result<&'static str> {
    talos_plugin::archive::computer_target().context("Unsupported build target for Computer.")
}

pub(crate) fn handler(
    route: watch::Sender<Sender>,
    operations: mpsc::Sender<Operation>,
    updates: mpsc::Sender<talos_tui::computer::TaskUpdate>,
    notices: mpsc::UnboundedSender<UiOutput>,
) -> impl FnMut(&str, bool) -> Request + Send {
    let ui = SessionUi {
        operations,
        updates,
        notices,
        unsafe_cleanup: CancellationToken::new(),
    };
    move |args, busy| {
        let origin = route.borrow().clone();
        let Some((binding, retired)) =
            session_plugins(&origin).and_then(|p| Some((p.computer?, p.retired)))
        else {
            return super::super::report("No active Computer route.");
        };
        if !io::stdin().is_terminal() || !io::stdout().is_terminal() || !io::stderr().is_terminal()
        {
            return super::super::report("Computer requires a local interactive terminal.");
        }
        if ui.unsafe_cleanup.is_cancelled() {
            return super::super::report(CLEANUP);
        }
        let (tx, pages) = mpsc::unbounded_channel();
        let dialog = Arc::new(Dialog {
            binding,
            retired,
            origin,
            route: route.clone(),
            ui: ui.clone(),
            pages: tx.clone(),
            stop: CancellationToken::new(),
        });
        let worker = dialog.clone();
        let command = args.to_owned();
        tokio::spawn(async move {
            let message = match worker.run(&command, busy).await {
                Ok(text) => text,
                Err(error) => error.to_string(),
            };
            if worker.current() {
                let _ = tx.send(Page::Report(message));
            }
        });
        let live = dialog.clone();
        Request {
            pages,
            current: Box::new(move || live.current()),
            cancel: Box::new(move || dialog.cancel()),
        }
    }
}

struct Dialog {
    binding: Arc<Binding>,
    origin: Sender,
    route: watch::Sender<Sender>,
    retired: Arc<Mutex<bool>>,
    ui: SessionUi,
    pages: mpsc::UnboundedSender<Page>,
    stop: CancellationToken,
}

impl Dialog {
    fn current(&self) -> bool {
        self.permit().is_ok()
    }

    // As with the language dialog, serialize publication with route
    // replacement, retirement and local withdrawal. No lock spans an await.
    fn permit(&self) -> Result<(watch::Ref<'_, Sender>, MutexGuard<'_, bool>)> {
        let route = self.route.borrow();
        let retired = self
            .retired
            .lock()
            .map_err(|_| anyhow::anyhow!("Session changed."))?;
        ensure!(
            !*retired
                && !self.stop.is_cancelled()
                && !self.binding.retired.is_cancelled()
                && !self.route.is_closed()
                && route.same_channel(&self.origin)
                && session_plugins(&self.origin).is_some_and(|p| Arc::ptr_eq(
                    &self.retired,
                    &p.retired
                ) && p
                    .computer
                    .is_some_and(|b| Arc::ptr_eq(&b, &self.binding))),
            "Session changed."
        );
        Ok((route, retired))
    }

    fn cancel(&self) {
        let _guard = self.retired.lock();
        self.stop.cancel();
    }

    fn approval(
        &self,
        deadline: Instant,
    ) -> Result<(watch::Ref<'_, Sender>, MutexGuard<'_, bool>)> {
        let permit = self.permit()?;
        ensure!(Instant::now() < deadline, "Computer review expired.");
        Ok(permit)
    }

    async fn ask<T>(&self, page: impl FnOnce(oneshot::Sender<T>) -> Page) -> Result<(T, Instant)> {
        self.permit().map(drop)?;
        let deadline = Instant::now() + INTERACTION;
        let (answer, response) = oneshot::channel();
        self.pages
            .send(page(answer))
            .map_err(|_| anyhow::anyhow!("cancelled"))?;
        let choice = tokio::time::timeout_at(deadline, response)
            .await
            .context("Computer review expired.")??;
        self.approval(deadline).map(drop)?;
        Ok((choice, deadline))
    }

    async fn run(&self, args: &str, busy: bool) -> Result<String> {
        ensure!(self.current(), "Session changed.");
        match args {
            "" | "status" => return self.binding.status(),
            "stop" => {
                let tasks = self.binding.tasks().context(
                    "No Computer task setup. Use /computer disable to stop manual mode.",
                )?;
                tasks.take_over();
                return Ok("Computer task stopped. Check any change already dispatched. Use /computer status to check setup and recovery.".into());
            }
            "disable" => {
                self.binding.shutdown().await.map_err(anyhow::Error::msg)?;
                return Ok("Computer disabled. No permissions retained.".into());
            }
            _ => {}
        }
        let (mode, choice) = args.split_once(' ').unwrap_or((args, ""));
        if !matches!(mode, "setup" | "enable" | "actions" | "visual") {
            bail!(USAGE);
        }
        ensure!(
            !busy,
            "Wait for this turn to finish before enabling Computer."
        );
        match self.binding.finish(false).await {
            Ok(()) | Err(super::RECOVERY) => {} // Recheck the journal, including after outside recovery.
            Err(reason) => bail!(reason),
        }
        self.permit().map(drop)?;
        tokio::select! {
            biased;
            () = self.stop.cancelled() => bail!("cancelled"),
            () = self.binding.retired.cancelled() => bail!("Session changed."),
            result = self.select(choice.trim(), mode) => result,
        }
    }

    async fn select(&self, choice: &str, mode: &str) -> Result<String> {
        let tasks = mode != "enable";
        let (route, choice) = if mode == "visual" {
            let (target, rest) = visual_choice(choice)?;
            (Some(target), rest)
        } else {
            (None, choice)
        };
        let actions = mode == "actions" || route.is_some();
        ensure!(
            !actions || !choice.is_empty(),
            "Use /computer actions SHA256 PATH with a trusted local 0.2.0 package. Run talos diagnostics computer for the required build."
        );
        let home = dirs::home_dir().context("Computer needs a local profile.")?;
        let platform = platform()?;
        let (file, digest, source) = match choice {
            #[cfg(target_os = "linux")]
            "" if let Some(release) = crate::bundle::computer::current() => {
                self.official(&home, release).await?
            }
            "" => bail!(
                "No qualified Computer release for {platform}. For a trusted matching build use /computer {} SHA256 /absolute/file.tbnd",
                if tasks { "setup" } else { "enable" }
            ),
            _ => {
                let (digest, path) = choice.split_once(' ').context(USAGE)?;
                let file = PathBuf::from(path.trim_start());
                ensure!(
                    !choice.contains(['\n', '\r'])
                        && file.is_absolute()
                        && file.extension().is_some_and(|e| e == "tbnd")
                        && digest.len() == 64
                        && digest.bytes().all(|b| matches!(b,b'0'..=b'9'|b'a'..=b'f')),
                    USAGE
                );
                ensure!(
                    !talos_tools::computer_host::local::Reconciliation::needs_recovery(&home)?,
                    super::RECOVERY
                );
                (file, digest.to_owned(), "Local build".to_owned())
            }
        };
        if tasks {
            let profile = if route.is_some() {
                "Full visual actions (0.2.0)"
            } else if actions && cfg!(unix) {
                "Semantic actions (0.2.0)"
            } else if actions {
                "Window actions (0.2.0)"
            } else {
                "Task requests (0.1.0)"
            };
            let mut info = format!(
                "{profile} in this conversation\n{source}\nTarget {platform}\nFile {file:?}\nSHA-256 {digest}"
            );
            let (tool, requests) = if let Some(target) = route {
                info.push_str(&format!("\nRoute {target:?}"));
                ComputerTasks::setup_visual(&home, file, digest, target).await?
            } else if actions {
                ComputerTasks::setup_actions(&home, file, digest).await?
            } else {
                ComputerTasks::setup(&home, file, digest).await?
            };
            if platform != tool.package_target() {
                info.push_str(&format!("\nHelper {} (static musl)", tool.package_target()));
            }
            let prompt = if actions {
                let limits = if cfg!(unix) && route.is_none() {
                    "Each invocation or complete replacement needs approval. No screenshots or gestures."
                } else {
                    "Capture, model disclosure and each action require separate decisions. Use a separate review surface. Local input can invalidate the target."
                };
                format!(
                    "{info}\nSet up native Computer 0.2.0 actions for an isolated test app? This code runs with your privileges. Verify the publisher independently. Setup grants no app access. Control labels can reach the model after app approval. {limits}"
                )
            } else {
                format!(
                    "{info}\nSet up native Computer 0.1.0 for task requests?\nThis code will run with your privileges. A digest cannot verify the publisher. Trust this program before continuing.\nOS accessibility is separate. Setup grants no app access. When the model requests an app, Talos checks local executable names and asks before inspecting that app. Each overwrite needs a separate review."
                )
            };
            let ((), deadline) = self.ask(|reply| Page::Confirm(prompt, reply)).await?;
            let _permit = self.approval(deadline)?;
            self.binding
                .setup(tool, requests, info, self.ui.clone(), deadline)?;
            if actions {
                let usage = if cfg!(unix) && route.is_none() {
                    "Ask to inspect controls, invoke a named button or replace the only editable value."
                } else {
                    "Request a control by name. For a custom region request window observation."
                };
                return Ok(format!(
                    "Computer actions ready for an isolated test app. Esc to chat. {usage} /computer stop withdraws the task. /computer disable removes setup."
                ));
            }
            return Ok("Computer task requests ready. Esc to chat.\nAsk to inspect an open app or replace its only editable value.\nEsc during a task stops it. /computer disable removes setup.".into());
        }
        let mut apps = tokio::time::timeout(
            std::time::Duration::from_secs(10),
            tokio::task::spawn_blocking(applications::list),
        )
        .await
        .context("Listing applications timed out.")?
        .context("Cannot list applications.")??;
        let labels = apps.iter().map(applications::label).collect();
        let (index, _) = self.ask(|reply| Page::Pick(labels, reply)).await?;
        ensure!(index < apps.len(), "Invalid application selection.");
        let app = Arc::new(apps.swap_remove(index));
        drop(apps);
        ensure!(app.live(), "The selected application changed.");
        let info = format!(
            "{}\n{source}\nTarget {platform}\nFile {file:?}\nSHA-256 {digest}",
            applications::details(&app)
        );
        let selected = LocalComputer::select_application(&home, file, digest, app.clone()).await?;
        let prompt = format!(
            "{info}\nEnable native Computer 0.1.0 in this conversation?\nThis code will run with your privileges. A digest cannot verify the publisher. Trust this program and identify the application before continuing. Each action requires your approval."
        );
        let ((), deadline) = tokio::select! {
            biased;
            () = selected.revoked() => bail!("The selected application or session changed."),
            result = self.ask(|reply| Page::Confirm(prompt, reply)) => result?,
        };
        let _permit = self.approval(deadline)?;
        ensure!(app.live(), "The selected application changed.");
        self.binding
            .enable(selected, app, info, self.ui.clone(), deadline)?;
        Ok("Computer enabled for this conversation. Esc to chat.\nAsk to list windows or replace one editable value.\n/computer status or /computer disable".into())
    }

    #[cfg(target_os = "linux")]
    async fn official(
        &self,
        home: &std::path::Path,
        release: crate::bundle::computer::Release,
    ) -> Result<(PathBuf, String, String)> {
        use talos_tools::computer_host::local::Reconciliation;
        // Enforce the host's existing profile ownership, lock and journal
        // checks before opening the private cache. Selection checks again.
        ensure!(Reconciliation::pending(home)?.is_none(), super::RECOVERY);
        let root = home.join(".talos/computer");
        let source = release.source();
        let path = match release
            .lookup(root.clone())
            .await
            .context("Invalid Computer cache. Inspect the local copy before retrying.")?
        {
            Some(path) => path,
            None => {
                let prompt = format!(
                    "Download this native package to the private cache?\n{source}\nSHA-256 {}\nThis allows one GitHub Releases download. Execution requires a separate decision.",
                    release.sha256
                );
                let ((), deadline) = self.ask(|reply| Page::Confirm(prompt, reply)).await?;
                self.approval(deadline).map(drop)?;
                release.acquire(&root, self.stop.clone()).await.context("Computer release unavailable or invalid. Retry later or append SHA256 /absolute/file.tbnd for a trusted local build.")?
            }
        };
        Ok((path, release.sha256.to_owned(), source))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session_transition::{SessionPlugins, attach_session_plugins};

    #[test]
    fn visual_choice_requires_an_explicit_route() {
        use ComputerPackageTarget::*;
        for (name, target) in [
            ("x11", X11Visual),
            ("wayland", WaylandVisual),
            ("macos", MacVisual),
            ("windows", WindowsVisual),
        ] {
            let input = format!("{name} digest /absolute/package.tbnd");
            assert_eq!(
                visual_choice(&input).expect("route"),
                (target, "digest /absolute/package.tbnd")
            );
        }
        for input in ["", "auto digest /file", "x11", "digest /file"] {
            assert!(visual_choice(input).is_err());
        }
    }

    #[tokio::test]
    async fn reviewed_answer_is_invalid_after_expiry_cancel_or_actor_change() {
        for interruption in ["expired", "cancel", "replaced", "retired", "foreign"] {
            let (origin, _actor) = mpsc::channel(1);
            let (route, _watch) = watch::channel(origin.clone());
            let (pages, mut rx) = mpsc::unbounded_channel();
            let (operations, _ops) = mpsc::channel(1);
            let (notices, _alerts) = mpsc::unbounded_channel();
            let dialog = Dialog {
                binding: Arc::new(Binding::default()),
                origin,
                route,
                pages,
                retired: Arc::default(),
                ui: SessionUi {
                    operations,
                    updates: mpsc::channel(1).0,
                    notices,
                    unsafe_cleanup: CancellationToken::new(),
                },
                stop: CancellationToken::new(),
            };
            let mut plugins = SessionPlugins {
                retired: dialog.retired.clone(),
                computer: Some(dialog.binding.clone()),
                languages: None,
                sources: Arc::new([]),
                loaded: Arc::new([]),
            };
            attach_session_plugins(&dialog.origin, plugins.clone());
            let (decision, ()) =
                tokio::join!(dialog.ask(|tx| Page::Confirm("Enable".into(), tx)), async {
                    let Some(Page::Confirm(_, reply)) = rx.recv().await else {
                        panic!("confirmation")
                    };
                    reply.send(()).expect("answer");
                });
            let ((), mut deadline) = decision.expect("approved");
            assert!(dialog.approval(deadline).is_ok());
            let (next, _next_actor) = mpsc::channel(1);
            match interruption {
                "expired" => deadline = Instant::now(),
                "cancel" => dialog.cancel(),
                "replaced" => {
                    dialog.route.send_replace(next);
                }
                "retired" => *dialog.retired.lock().expect("retire") = true,
                _ => {
                    plugins.computer = Some(Arc::new(Binding::default()));
                    attach_session_plugins(&dialog.origin, plugins);
                }
            }
            assert!(dialog.approval(deadline).is_err(), "{interruption}");
            assert!(dialog.binding.tool().is_none());
        }
    }
}
