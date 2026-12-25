//! Local diagnostics never enter the engine's extension snapshot or a SessionOp.

use super::*;
use std::path::{Path, PathBuf};
use talos_conversation::LoadedPluginDiagnostic;
use talos_plugin::signed::discovery::{self, Kind, Report};
use tokio::sync::mpsc::Sender;
use tokio_util::sync::CancellationToken;

pub(super) fn store(
    sender: &Sender<SessionOp>,
    fallback: impl FnOnce() -> Option<PathBuf>,
) -> Option<PathBuf> {
    crate::session_transition::session_plugins(sender)
        .and_then(|plugins| plugins.languages)
        .and_then(|languages| languages.store.clone())
        .or_else(fallback)
}

/// Legacy explicit manifests accept free-form names. Keep unsafe labels out
/// of the existing WASM summary as well as the local inventory.
pub(super) fn display_packages(loaded: &[LoadedPluginDiagnostic]) -> Vec<LoadedPluginDiagnostic> {
    fn label(value: &str) -> String {
        if discovery::is_display_label(value) {
            value.to_owned()
        } else {
            "[hidden]".into()
        }
    }
    loaded
        .iter()
        .map(|package| LoadedPluginDiagnostic {
            name: label(&package.name),
            version: label(&package.version),
            carrier: label(&package.carrier),
            capabilities: package
                .capabilities
                .iter()
                .map(|name| label(name))
                .collect(),
        })
        .collect()
}

pub(super) struct Inspection {
    sender: Sender<SessionOp>,
    root: PathBuf,
    deadline: Instant,
    cancel: CancellationToken,
    job: tokio::task::JoinHandle<(
        Report,
        Option<Vec<talos_plugin::signed::download::Language>>,
    )>,
    saved: Option<Vec<talos_plugin::signed::download::Language>>,
}

impl Inspection {
    pub(super) fn start(
        sender: Sender<SessionOp>,
        root: PathBuf,
        sources: Option<Arc<[discovery::Source]>>,
    ) -> Self {
        let deadline = Instant::now() + Duration::from_secs(30);
        let cancel = CancellationToken::new();
        let token = cancel.clone();
        let directory = root.clone();
        let languages =
            crate::session_transition::session_plugins(&sender).and_then(|p| p.languages);
        let job = tokio::task::spawn_blocking(move || {
            let cancelled = || token.is_cancelled() || Instant::now() >= deadline;
            if let Some(languages) = languages {
                for binding in &languages.managed {
                    let _ = binding.recheck(cancelled);
                }
            }
            discovery::inspect_with_choices(&directory, sources.as_deref(), cancelled)
        });
        Self {
            sender,
            root,
            deadline,
            cancel,
            job,
            saved: None,
        }
    }

    pub(super) async fn result(&mut self) -> Result<Report, &'static str> {
        match tokio::time::timeout_at(self.deadline.into(), &mut self.job).await {
            Ok(result) if Instant::now() < self.deadline => {
                let (report, saved) = result.map_err(|_| "Local bundle inspection unavailable")?;
                self.saved = saved;
                Ok(report)
            }
            _ => Err("Local bundle inspection timed out"),
        }
    }

    pub(super) fn current(&self, sender: &Sender<SessionOp>, root: Option<&Path>) -> bool {
        self.sender.same_channel(sender)
            && !sender.is_closed()
            && Some(self.root.as_path()) == root
            && !self.cancel.is_cancelled()
    }

    pub(super) fn render_session(&self, mut report: Report) -> String {
        use std::fmt::Write;
        let mut session = String::new();
        if let Some(saved) = &self.saved {
            for lang in saved {
                let _ = writeln!(
                    session,
                    "[System] Saved record for {}. Rechecked at each new session.",
                    lang.id()
                );
            }
        }
        if let Some(languages) = crate::session_transition::session_plugins(&self.sender)
            .and_then(|plugins| plugins.languages)
        {
            for binding in &languages.direct {
                let state = if !binding.context.is_active() {
                    "retired"
                } else if binding.is_initialized() {
                    "initialized"
                } else {
                    "waiting for first use"
                };
                let _ = writeln!(
                    session,
                    "[System] Session {} {} {state} (direct GitHub Release, publisher unverified)",
                    binding.language.id(),
                    binding.version
                );
            }
            for binding in &languages.managed {
                let id = binding.language().id();
                let version = binding.version();
                let active = binding.is_active();
                for row in &mut report.rows {
                    if row.bundle_id.as_deref() == Some(id) {
                        row.loaded = Some(
                            active
                                && binding.is_initialized()
                                && row.version.as_deref() == Some(version),
                        );
                    }
                }
                let state = if active { "bound" } else { "retired" };
                let source = if binding.from_saved_choice() {
                    "saved choice"
                } else {
                    "explicit choice"
                };
                let progress = if binding.is_initialized() {
                    "initialized"
                } else {
                    "uninitialized"
                };
                let _ = writeln!(
                    session,
                    "[System] Session {id} {version} {state} ({source}, {progress})"
                );
            }
        }
        session + &render(&report)
    }
}

impl Drop for Inspection {
    fn drop(&mut self) {
        self.cancel.cancel();
        self.job.abort();
    }
}

pub(super) fn render(report: &Report) -> String {
    use std::fmt::Write;
    let mut text = if report.managed_only {
        String::from("[System] Local bundles (managed only, session use unknown)\n")
    } else {
        String::from("[System] Local bundles and session sources\n")
    };
    if !report.issues.is_empty() {
        let _ = writeln!(text, "[System] Incomplete inspection {:?}", report.issues);
    }
    let state = |v| match v {
        Some(true) => "yes",
        Some(false) => "no",
        None => "unknown",
    };
    // Keep the selected versions visible in an ordinary terminal. Conflicting
    // registrations always get individual rows.
    let mut builtins = Vec::new();
    for row in &report.rows {
        if row.source == Kind::BuiltIn && row.conflict != Some(true) {
            if let Some(name) = &row.component_id {
                builtins.push(name.as_str());
            }
            continue;
        }
        let _ = writeln!(
            text,
            "[System]   {:?} {} {} {} {} {:?}  policy={}  eligible={}  conflict={}  loaded={}",
            row.source,
            row.bundle_id.as_deref().unwrap_or("-"),
            row.component_id.as_deref().unwrap_or("-"),
            row.version.as_deref().unwrap_or("-"),
            row.carrier.unwrap_or("-"),
            row.evidence,
            match row.exclusion {
                Some(discovery::Exclusion::Disabled) => "disabled",
                Some(discovery::Exclusion::Removed) => "removed",
                None if report.issues.contains(&discovery::Issue::Policy)
                    || report.issues.contains(&discovery::Issue::Changed) =>
                    "unknown",
                None => "-",
            },
            state(row.eligible),
            state(row.conflict),
            state(row.loaded)
        );
    }
    if !builtins.is_empty() {
        let conflict = state(report.issues.is_empty().then_some(false));
        let _ = writeln!(
            text,
            "[System] Built-in tools ({}, loaded=yes, conflict={conflict})  {}",
            builtins.len(),
            builtins.join(", ")
        );
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session_transition::{
        SessionPlugins, attach_session_plugins, register_generation_bound_sender,
    };
    use talos_plugin::signed::discovery::Source;

    #[test]
    fn legacy_summary_hides_unsafe_labels_without_changing_the_package() {
        let packages = [LoadedPluginDiagnostic {
            name: "project/private".into(),
            version: "1.0.0-beta+test".into(),
            carrier: "wasm".into(),
            capabilities: vec!["demo.answer".into(), "bad\nlabel".into(), "x".repeat(129)],
        }];
        let displayed = display_packages(&packages);
        assert_eq!(displayed[0].name, "[hidden]");
        assert_eq!(displayed[0].version, "1.0.0-beta+test");
        assert_eq!(
            displayed[0].capabilities,
            ["demo.answer", "[hidden]", "[hidden]"]
        );
        assert_eq!(packages[0].name, "project/private");
    }

    #[test]
    fn group_builtin_names_without_hiding_collisions() -> anyhow::Result<()> {
        let tmp = tempfile::tempdir()?;
        let base = tmp.path().canonicalize()?;
        let mut sources: Vec<_> = (0..60)
            .map(|n| Source::BuiltIn(format!("tool-{n}")))
            .collect();
        sources.push(Source::Explicit {
            component: "tool-3".into(),
            version: "1.0.0".into(),
            directory: base.clone(),
            loaded: true,
        });
        let report = discovery::inspect(&base.join("absent"), Some(&sources), || false);
        let text = render(&report);
        assert!(text.contains("Built-in tools (59, loaded=yes, conflict=no)"));
        assert!(text.contains("tool-59") && text.lines().count() == 6);
        assert_eq!(text.matches("conflict=yes").count(), 2);
        assert!(text.contains("BuiltIn - tool-3 ") && text.contains("Explicit - tool-3 "));
        Ok(())
    }

    #[tokio::test]
    async fn root_session_and_cancellation_fence_results() -> anyhow::Result<()> {
        let tmp = tempfile::tempdir()?;
        let root = tmp.path().canonicalize()?.join("absent");
        let (active, _receiver) = tokio::sync::mpsc::channel(1);
        let (other, _next) = tokio::sync::mpsc::channel(1);
        register_generation_bound_sender(&active, 7);
        register_generation_bound_sender(&other, 7);
        let mut inspection = Inspection::start(
            active.clone(),
            root.clone(),
            Some(Arc::from([Source::BuiltIn("builtin-test".to_owned())])),
        );
        let report = inspection.result().await.expect("report");
        assert!(inspection.current(&active, Some(&root)));
        assert!(!inspection.current(&other, Some(&root)));
        assert!(!inspection.current(&active, Some(tmp.path())));
        assert!(!inspection.current(&active, None));
        assert!(render(&report).contains("builtin-test"));
        assert!(!render(&report).contains(tmp.path().to_string_lossy().as_ref()));
        let token = inspection.cancel.clone();
        drop(inspection);
        assert!(token.is_cancelled());
        assert!(!root.exists());
        Ok(())
    }

    #[tokio::test]
    async fn timeout_rejects_late_data_even_when_the_worker_finished() -> anyhow::Result<()> {
        let tmp = tempfile::tempdir()?;
        let root = tmp.path().canonicalize()?.join("absent");
        let (sender, _receiver) = tokio::sync::mpsc::channel(1);
        let mut scan = Inspection::start(sender.clone(), root.clone(), None);
        scan.deadline = Instant::now();
        assert_eq!(
            scan.result().await,
            Err("Local bundle inspection timed out")
        );
        assert!(scan.current(&sender, Some(&root)));
        assert!(!scan.current(&sender, None));
        Ok(())
    }

    async fn request_plugins(
        user: &tokio::sync::mpsc::UnboundedSender<UserInput>,
        ui: &mut tokio::sync::mpsc::UnboundedReceiver<UiOutput>,
    ) -> anyhow::Result<String> {
        user.send(UserInput::Message("/plugins".into()))
            .expect("command");
        Ok(tokio::time::timeout(Duration::from_secs(5), async {
            let mut text = String::new();
            while let Some(output) = ui.recv().await {
                if let UiOutput::Content(ContentOutput::Block {
                    source: MessageSource::System | MessageSource::Error,
                    text: block,
                }) = output
                {
                    text.push_str(&block);
                    if text.contains("Local bundles") {
                        break;
                    }
                }
            }
            text
        })
        .await?)
    }

    #[tokio::test]
    async fn plugins_tracks_replacement_even_when_generation_is_reused() -> anyhow::Result<()> {
        use crate::session_transition::SessionTransition;
        use crate::tui_runtime_builder::TuiRuntimeBuilder;

        let tmp = tempfile::tempdir()?;
        let base = tmp.path().canonicalize()?;
        let root = base.join("absent");
        let skills = crate::skill_runtime::discover_runtime_skills(&base, false)?;
        let manager = talos_session::SessionManager::with_dir(base.join("sessions"));
        let session = manager.create_session("replacement", "workspace")?;
        let (events, _prompts) = tokio::sync::mpsc::unbounded_channel();
        let approval = Arc::new(crate::registry::TuiApprovalHandler::new_with_trust(
            events,
            base.clone(),
            &base.join("talos"),
        ));
        let package = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../talos-plugin/tests/fixtures/read-only-demo")
            .canonicalize()?;
        let built = TuiRuntimeBuilder::new(
            Arc::new(talos_plugin::HookRegistry::new()),
            base.clone(),
            manager,
            approval,
            vec![package],
            false,
            true,
        )
        .build(&talos_config::Config::default(), &session, Vec::new())
        .await?;
        let replacement =
            SessionTransition::new(built.handle.sq_tx, session).map_err(anyhow::Error::msg)?;
        let (_agent, agent_rx) = tokio::sync::mpsc::unbounded_channel();
        let (user, user_rx) = tokio::sync::mpsc::unbounded_channel();
        let (ui_tx, mut ui) = tokio::sync::mpsc::unbounded_channel();
        let (command, mut submitted) = tokio::sync::mpsc::channel(4);
        register_generation_bound_sender(&command, replacement.active_generation());
        attach_session_plugins(
            &command,
            SessionPlugins {
                #[cfg(any(target_os = "linux", target_os = "macos", windows))]
                computer: None,
                retired: Default::default(),
                languages: None,
                sources: Arc::from([Source::Explicit {
                    directory: base.clone(),
                    component: "demo".into(),
                    version: "1.0.0".into(),
                    loaded: true,
                }]),
                loaded: Arc::from([talos_conversation::LoadedPluginDiagnostic {
                    name: "demo".into(),
                    version: "1.0.0".into(),
                    carrier: "wasm".into(),
                    capabilities: vec!["demo.answer".into()],
                }]),
            },
        );
        let (route, sq_tx_watch) = tokio::sync::watch::channel(command);
        let (_model, model_info_watch) = tokio::sync::watch::channel(ModelInfo::default());
        let (session_tx, mut lifecycle) = tokio::sync::mpsc::unbounded_channel();
        let engine = ConversationEngine::new("test".into(), "test".into());
        let io = ConversationLoopIo {
            agent_rx,
            user_rx,
            ui_tx,
            sq_tx_watch,
            model_info_watch,
            session_tx,
            runtime_skills: Arc::new(Mutex::new(skills)),
            permission_engine: None,
        };
        let directory = root.clone();
        let bridge = tokio::spawn(run_with_bundle_root(engine, io, move || {
            Some(directory.clone())
        }));
        let text = request_plugins(&user, &mut ui).await?;
        for label in [
            "MCP servers",
            "demo@1.0.0/wasm",
            "demo.answer",
            "talos-language-python",
            "talos-language-rust",
            "Explicit",
            "loaded=yes",
        ] {
            assert!(text.contains(label), "missing {label} in {text}");
        }
        assert!(!root.exists() && !text.contains(base.to_string_lossy().as_ref()));
        assert!(submitted.try_recv().is_err() && lifecycle.try_recv().is_err());
        assert!(!text.contains("read-only-demo"));
        let original = route.send_replace(replacement.bind_active_sender());
        let text = request_plugins(&user, &mut ui).await?;
        for label in [
            "MCP servers",
            "Explicit - read-only-demo 0.1.0",
            "read-only-demo@0.1.0/wasm",
            "read-only-demo.answer",
        ] {
            assert!(text.contains(label), "missing {label} in {text}");
        }
        assert!(!text.contains("demo@1.0.0") && !text.contains("Explicit - demo "));
        assert!(!text.contains(base.to_string_lossy().as_ref()) && !root.exists());
        assert!(lifecycle.try_recv().is_err());
        route.send_replace(original);
        let text = request_plugins(&user, &mut ui).await?;
        assert!(text.contains("demo@1.0.0/wasm") && text.contains("Explicit - demo "));
        assert!(!text.contains("read-only-demo"));
        assert!(submitted.try_recv().is_err() && lifecycle.try_recv().is_err());
        let (unknown, receiver) = tokio::sync::mpsc::channel(1);
        register_generation_bound_sender(&unknown, replacement.active_generation());
        let retired = route.send_replace(unknown);
        drop(submitted);
        assert!(crate::session_transition::session_plugins(&retired).is_none());
        let text = request_plugins(&user, &mut ui).await?;
        assert!(
            text.contains("MCP servers") && text.contains("Hook declarations"),
            "{text}"
        );
        assert!(text.contains("WASM plugin packages: unknown"), "{text}");
        assert!(text.contains("managed only, session use unknown"));
        assert!(!text.contains("none loaded") && !text.contains("demo"));
        drop(receiver);
        user.send(UserInput::Message("/plugins".into()))
            .expect("command on closed route");
        tokio::time::timeout(Duration::from_secs(5), async {
            while let Some(output) = ui.recv().await {
                if let UiOutput::Content(ContentOutput::Block { text, .. }) = output {
                    assert!(!text.contains("demo") && !text.contains("none loaded"));
                    if text.contains("MCP servers") {
                        assert!(text.contains("WASM plugin packages: unknown"));
                        return;
                    }
                }
            }
            panic!("missing diagnostics after route closure");
        })
        .await?;
        user.send(UserInput::Exit).expect("exit");
        bridge.await?;
        Ok(())
    }
}
