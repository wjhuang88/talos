//! Local diagnostics never enter the engine's extension snapshot or a SessionOp.

use super::*;
use std::path::{Path, PathBuf};
use talos_plugin::signed::discovery::{self, Kind, Report};
use tokio::sync::mpsc::Sender;
use tokio_util::sync::CancellationToken;

pub(super) struct Inspection {
    sender: Sender<SessionOp>,
    root: PathBuf,
    deadline: Instant,
    cancel: CancellationToken,
    job: tokio::task::JoinHandle<Report>,
}

impl Inspection {
    pub(super) fn start(sender: Sender<SessionOp>, root: PathBuf) -> Self {
        let deadline = Instant::now() + Duration::from_secs(30);
        let cancel = CancellationToken::new();
        let token = cancel.clone();
        let sources = crate::session_transition::discovery_sources(&sender);
        let directory = root.clone();
        let job = tokio::task::spawn_blocking(move || {
            discovery::inspect(&directory, sources.as_deref(), || {
                token.is_cancelled() || Instant::now() >= deadline
            })
        });
        Self {
            sender,
            root,
            deadline,
            cancel,
            job,
        }
    }

    pub(super) async fn result(&mut self) -> Result<Report, &'static str> {
        match tokio::time::timeout_at(self.deadline.into(), &mut self.job).await {
            Ok(result) if Instant::now() < self.deadline => {
                result.map_err(|_| "Local bundle inspection unavailable")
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
    use crate::session_transition::{attach_discovery_sources, register_generation_bound_sender};
    use talos_plugin::signed::discovery::Source;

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
        attach_discovery_sources(
            &active,
            Arc::from([Source::BuiltIn("builtin-test".to_owned())]),
        );
        let mut inspection = Inspection::start(active.clone(), root.clone());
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
        let mut scan = Inspection::start(sender.clone(), root.clone());
        scan.deadline = Instant::now();
        assert_eq!(
            scan.result().await,
            Err("Local bundle inspection timed out")
        );
        assert!(scan.current(&sender, Some(&root)));
        assert!(!scan.current(&sender, None));
        Ok(())
    }

    #[tokio::test]
    async fn plugins_stays_local_and_preserves_existing_diagnostics() -> anyhow::Result<()> {
        let tmp = tempfile::tempdir()?;
        let base = tmp.path().canonicalize()?;
        let root = base.join("absent");
        let skills = crate::skill_runtime::discover_runtime_skills(&base, false)?;
        let (_agent, agent_rx) = tokio::sync::mpsc::unbounded_channel();
        let (user, user_rx) = tokio::sync::mpsc::unbounded_channel();
        let (ui_tx, mut ui) = tokio::sync::mpsc::unbounded_channel();
        let (command, mut submitted) = tokio::sync::mpsc::channel(4);
        register_generation_bound_sender(&command, 4);
        attach_discovery_sources(
            &command,
            Arc::from([Source::Explicit {
                directory: base.clone(),
                component: "demo".into(),
                version: "1.0.0".into(),
                loaded: true,
            }]),
        );
        let (_route, sq_tx_watch) = tokio::sync::watch::channel(command);
        let (_model, model_info_watch) = tokio::sync::watch::channel(ModelInfo::default());
        let (session_tx, mut lifecycle) = tokio::sync::mpsc::unbounded_channel();
        let engine =
            ConversationEngine::new("test".into(), "test".into()).with_loaded_plugins(vec![
                talos_conversation::LoadedPluginDiagnostic {
                    name: "demo".into(),
                    version: "1.0.0".into(),
                    carrier: "wasm".into(),
                    capabilities: vec!["demo.answer".into()],
                },
            ]);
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
        user.send(UserInput::Message("/plugins".into()))
            .expect("command");
        let text = tokio::time::timeout(Duration::from_secs(5), async {
            let mut text = String::new();
            while let Some(output) = ui.recv().await {
                if let UiOutput::Content(ContentOutput::Block {
                    source: MessageSource::System,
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
        .await?;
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
        user.send(UserInput::Exit).expect("exit");
        bridge.await?;
        Ok(())
    }
}
