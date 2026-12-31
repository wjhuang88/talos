//! Exercise the same admission and tool composition paths as the CLI and TUI.
use super::*;
use crate::registry::{load_explicit_plugin_tools, take_explicit_languages};
use std::{fs, path::PathBuf};

fn fixture(root: &Path, name: &str, language: &str, run: &str) -> PathBuf {
    let dir = root.join(name);
    fs::create_dir(&dir).expect("fixture directory");
    fs::write(
        dir.join("talos-plugin.toml"),
        format!(
            r#"
[plugin]
name = "{name}"
version = "1.0.0"
carrier = "wasm"
artifact = "provider.wat"
[language_provider]
language = "{language}"
artifact = "provider.wat"
"#
        ),
    )
    .expect("manifest");
    fs::write(
        dir.join("provider.wat"),
        format!(
            r#"(module
        (memory (export "memory") 1)
        (func (export "talos_language_abi_version") (result i32) i32.const 1)
        (func (export "talos_language_run") (param i32 i32) (result i64) {run}))"#
        ),
    )
    .expect("fixture module");
    dir
}

fn admit(roots: &[PathBuf]) -> Result<Arc<SessionLanguages>, String> {
    let mut batch = load_explicit_plugin_tools(roots)?;
    take_explicit_languages(&mut batch)?.ok_or_else(|| "no explicit inputs".into())
}

// Keep withdrawal distinct from a single failed guest call.
pub(crate) fn failing_rust(root: &Path) -> (Arc<SessionLanguages>, impl FnOnce()) {
    let package = fixture(root, "other-rust", "rust", "unreachable");
    let routes = admit(&[package]).expect("admit an alternate Rust provider");
    let active = routes.clone();
    (routes, move || active.owners[0].stop().expect("stop"))
}

#[test]
fn duplicate_alias_and_failed_admission_leave_the_running_selection_untouched() {
    let root = tempfile::tempdir().expect("root");
    let a = fixture(root.path(), "zeta", "rust", "i64.const 0");
    let b = fixture(root.path(), "alpha", "rust", "i64.const 0");
    let alias = fixture(root.path(), "alias", "rs", "i64.const 0");
    let active = admit(std::slice::from_ref(&a)).expect("active selection");
    active.publish();
    let forward = admit(&[a.clone(), b.clone()]).err().expect("duplicate");
    let reverse = admit(&[b.clone(), a.clone()]).err().expect("duplicate");
    assert_eq!(forward, reverse);
    assert!(forward.contains(r#"duplicate explicit language "rust" in "alpha" and "zeta""#));
    assert!(admit(&[a.clone(), a.clone()]).is_err());
    assert!(
        admit(&[a.clone(), alias])
            .err()
            .expect("alias")
            .contains("noncanonical")
    );
    let path = b.join("provider.wat");
    let valid = fs::read_to_string(&path).expect("fixture");
    for invalid in [
        valid.replace("i32.const 1", "i32.const 999"),
        "invalid module".to_owned(),
    ] {
        fs::write(&path, &invalid).expect("invalid fixture");
        assert!(load_explicit_plugin_tools(&[a.clone(), b.clone()]).is_err());
        assert_eq!(fs::read_to_string(&path).expect("unchanged"), invalid);
        assert!(
            active
                .context
                .supports(&LanguageId::parse("rust").expect("rust"))
        );
    }
}

#[tokio::test]
async fn mixed_language_conflicts_are_rejected_before_inspecting_the_store() {
    use talos_plugin::signed::download::Language;

    let root = tempfile::tempdir().expect("root");
    let selection = crate::bundle::SessionChoices {
        bundle_root: Some(root.path().join("unavailable")),
        choices: vec![(Language::Rust, "0".repeat(64))],
        ..Default::default()
    };
    let alias = fixture(root.path(), "alias", "rs", "i64.const 0");
    let rust = fixture(root.path(), "local", "rust", "i64.const 0");
    let a = fixture(root.path(), "zeta", "python", "i64.const 0");
    let b = fixture(root.path(), "alpha", "python", "i64.const 0");
    for (packages, reason) in [
        (vec![alias], "noncanonical language"),
        (vec![rust], r#"duplicate explicit language "rust""#),
        (vec![a, b], r#"duplicate explicit language "python""#),
    ] {
        let error = crate::registry::prepare_plugins(
            &talos_core::tool::ToolRegistry::new(),
            &packages,
            &selection,
        )
        .await
        .err()
        .expect("reject conflicting declarations before session binding");
        assert!(error.to_string().contains(reason), "{error}");
    }
}

#[test]
fn admitted_identity_survives_manifest_change_and_guest_failure_never_retries() {
    let root = tempfile::tempdir().expect("root");
    let rust = LanguageId::parse("rust").expect("rust");
    for (name, run) in [
        ("trap", "unreachable"),
        ("empty", "i64.const 0"),
        ("loop", "(loop br 0) unreachable"),
        ("invalid", "i64.const 4294967295"),
    ] {
        let dir = fixture(root.path(), name, "rust", run);
        let mut batch = load_explicit_plugin_tools(std::slice::from_ref(&dir)).expect("batch");
        fs::write(dir.join("talos-plugin.toml"), "replaced after admission").expect("replace");
        let selected = take_explicit_languages(&mut batch)
            .expect("same instance")
            .expect("selection");
        assert!(!selected.context.supports(&rust));
        selected.publish();
        assert!(selected.context.supports(&rust));
        let source = "fn fallback_would_find_this() {}";
        assert_eq!(
            selected.context.highlight(&rust, source),
            HighlightResult::PlainText
        );
        assert!(
            selected
                .context
                .with_symbols(|p| p.list_symbols("rust", source, "x.rs", None))
                .expect("published route")
                .is_err()
        );
        let other = selected
            .context
            .with_symbols(|p| p.list_symbols("python", "def still_here():\n    pass", "x.py", None))
            .expect("published route");
        let python = LanguageId::parse("python").expect("python");
        if BuiltinHighlighter::symbol_only().supports(&python) {
            assert_eq!(other.expect("other built-in")[0].name, "still_here");
        } else {
            assert_eq!(other.expect_err("no Python grammar"), "language not loaded");
        }
    }
}

#[tokio::test]
async fn failed_tool_withdraws_only_its_own_language() {
    use talos_plugin::lifecycle::PluginState;

    let root = tempfile::tempdir().expect("root");
    let mixed = fixture(root.path(), "mixed", "rust", "i64.const 0");
    let manifest = mixed.join("talos-plugin.toml");
    let mut contents = fs::read_to_string(&manifest).expect("language");
    contents.push_str("\n[[tools]]\nname = \"broken\"\nhandler = \"tool.wat\"\n");
    fs::write(manifest, contents).expect("mixed package");
    fs::write(
        mixed.join("tool.wat"),
        r#"(module (func (export "run") (result i32) unreachable))"#,
    )
    .expect("tool");
    let other = fixture(root.path(), "other", "python", "i64.const 0");
    let selected = admit(&[mixed, other]).expect("both providers");
    selected.publish();
    let retained = selected.context.clone();
    let rust = LanguageId::parse("rust").expect("rust");
    let python = LanguageId::parse("python").expect("python");
    let owner = &selected.owners[0];
    let tool = owner.tools().remove(0);
    assert!(retained.supports(&rust));
    assert!(tool.execute(serde_json::json!({})).await.is_error);
    assert_eq!(owner.state(), PluginState::Stopped);
    assert!(!retained.supports(&rust));
    let source = "fn should_not_fall_back() {}";
    assert_eq!(
        retained.highlight(&rust, source),
        HighlightResult::PlainText
    );
    assert!(
        retained
            .with_symbols(|p| p.list_symbols("rust", source, "file.rs", None))
            .expect("active session")
            .is_err()
    );
    assert!(retained.supports(&python));
    assert_eq!(selected.owners[1].state(), PluginState::Active);
}

#[tokio::test]
async fn cli_registry_retires_retained_symbols_and_mixed_tools_together() {
    use crate::approval::ApprovalPrompt;
    use crate::mode_print::configured_registry::build_cli_tool_registry;
    use serde_json::json;
    use talos_provider::mock::MockProvider;

    let temp = tempfile::tempdir().expect("workspace");
    let root = temp.path();
    let mixed = fixture(root, "mixed", "rust", "unreachable");
    let manifest = mixed.join("talos-plugin.toml");
    let original = fs::read_to_string(&manifest).expect("language");
    fs::write(
        &manifest,
        format!("{original}\n[[tools]]\nname = \"answer\"\nhandler = \"tool.wat\"\n"),
    )
    .expect("mixed package");
    fs::write(
        mixed.join("tool.wat"),
        r#"(module (func (export "run") (result i32) i32.const 7))"#,
    )
    .expect("tool");
    fs::write(root.join("x.rs"), "fn builtin_would_find_this() {}").expect("rust");
    fs::write(root.join("x.py"), "def other():\n    pass").expect("python");
    let compose = async |mcp_tools: &[Arc<dyn talos_core::tool::AgentTool>]| {
        build_cli_tool_registry(
            vec![],
            root.to_owned(),
            talos_tools::SearchToolConfiguration::Auto,
            std::slice::from_ref(&mixed),
            &Default::default(),
            mcp_tools,
            Arc::new(std::sync::Mutex::new(ApprovalPrompt::new(
                crate::registry::product_permission_engine(root.to_owned()),
            ))),
        )
        .await
    };
    let (registry, _scheduler, plugins) = compose(&[]).await.expect("prepared");
    for op in [
        "list_symbols",
        "list_imports",
        "find_references",
        "find_symbol",
    ] {
        assert!(registry.is_builtin_instance(op));
    }
    let retain = |name| {
        registry
            .instance_handle(name)
            .expect("registered")
            .upgrade()
            .expect("held")
    };
    let symbols = retain("list_symbols");
    let answer = retain("mixed.answer");
    let python = || symbols.execute(json!({"path":"x.py"}));
    assert!(python().await.is_error);
    let mut agent = talos_agent::Agent::with_security(
        Arc::new(MockProvider::new()),
        registry,
        None,
        None,
        root.to_owned(),
    );
    plugins.publish(&mut agent);
    let error = compose(std::slice::from_ref(&answer))
        .await
        .err()
        .expect("tool collision");
    assert!(
        error
            .to_string()
            .contains("duplicate tool registration 'mixed.answer'")
    );
    fs::write(manifest, "changed after admission").expect("mutate manifest");
    for _ in 0..2 {
        assert!(symbols.execute(json!({"path":"x.rs"})).await.is_error);
        let result = python().await;
        let id = LanguageId::parse("python").expect("python");
        if BuiltinHighlighter::symbol_only().supports(&id) {
            assert!(!result.is_error && result.content.contains("other"));
        } else {
            assert!(result.is_error && result.content.contains("language not loaded"));
        }
        assert!(
            answer
                .execute(json!({}))
                .await
                .content
                .contains("returned 7")
        );
    }
    drop(plugins);
    assert!(python().await.is_error);
    let stopped = answer.execute(json!({})).await;
    assert!(stopped.is_error && stopped.content.contains("not active"));
}

type ObservedCall = (String, &'static str, String);

#[derive(Clone, Default)]
struct Calls(Arc<std::sync::Mutex<Vec<ObservedCall>>>);

struct Observed {
    id: &'static str,
    calls: Calls,
}

impl Observed {
    fn record(&self, language: &str, operation: &'static str, source: &str) {
        self.calls.0.lock().expect("calls").push((
            format!("{}:{language}", self.id),
            operation,
            source.to_owned(),
        ));
    }
}

impl HighlightProvider for Observed {
    fn supports(&self, _: &LanguageId) -> bool {
        true
    }
    fn highlight(&mut self, id: &LanguageId, source: &str) -> HighlightResult {
        self.record(id.as_str(), "highlight", source);
        HighlightResult::PlainText
    }
}

impl SymbolProvider for Observed {
    fn find_symbol(
        &mut self,
        id: &str,
        source: &str,
        _: &Path,
        _: &Path,
        _: &str,
    ) -> Option<SymbolResult> {
        self.record(id, "find_symbol", source);
        None
    }
    fn find_references(
        &mut self,
        id: &str,
        source: &str,
        _: &Path,
        _: &str,
    ) -> Result<Vec<SourceLocation>, String> {
        self.record(id, "find_references", source);
        Ok(vec![])
    }
    fn list_symbols(
        &mut self,
        id: &str,
        source: &str,
        _: &str,
        _: Option<&str>,
    ) -> Result<Vec<SymbolInfo>, String> {
        self.record(id, "list_symbols", source);
        Ok(vec![])
    }
    fn list_imports(
        &mut self,
        id: &str,
        source: &str,
        _: &Path,
    ) -> Result<Vec<ImportInfo>, String> {
        self.record(id, "list_imports", source);
        Ok(vec![])
    }
}

#[test]
fn original_symbol_provider_gets_one_call_and_a_successful_miss() {
    let calls = Calls::default();
    let mut original = Observed {
        id: "old",
        calls: calls.clone(),
    };
    let provider: &mut dyn SymbolProvider = &mut original;
    assert!(
        provider
            .try_find_symbol(
                "rust",
                "fn other() {}",
                Path::new(""),
                Path::new("peer.rs"),
                "missing"
            )
            .expect("old provider cannot report an error")
            .is_none()
    );
    assert_eq!(calls.0.lock().expect("calls").len(), 1);
}

#[tokio::test]
async fn exact_guest_and_source_for_both_orders_and_zero_dispatch_on_denial() {
    use crate::mode_print::configured_registry::build_product_tool_registry_with_search;
    use serde_json::json;
    use talos_core::message::AgentEvent;
    use talos_permission::{PermissionDecision, PermissionEngine, PermissionRule};
    use talos_provider::mock::MockProvider;

    let root = tempfile::tempdir().expect("root");
    let inputs = [
        ("rust", "one.rs", "fn red() {}"),
        ("python", "one.py", "def blue():\n    pass"),
    ];
    for (_, file, source) in inputs {
        fs::write(root.path().join(file), source).expect("source");
    }
    for file in ["unrelated.ts", "unrelated.go", "ignored.RS", "unknown.xyz"] {
        fs::write(root.path().join(file), "// unrelated").expect("control");
    }
    for order in [["rust", "python"], ["python", "rust"]] {
        let calls = Calls::default();
        let routes = LanguageRoutes::new(
            order
                .into_iter()
                .map(|id| {
                    let provider = Observed {
                        id,
                        calls: calls.clone(),
                    };
                    (
                        id.to_owned(),
                        id.to_owned(),
                        SharedLanguageProvider::new(Box::new(provider)),
                    )
                })
                .collect(),
        )
        .expect("routes");
        let selected = SessionLanguages::new(routes, vec![]);
        selected.publish();
        let make_registry = || {
            build_product_tool_registry_with_search(
                root.path().to_owned(),
                uuid::Uuid::new_v4(),
                vec![],
                None,
                Some(selected.context.clone()),
                talos_tools::SearchToolConfiguration::Auto,
            )
            .expect("composition")
        };
        let registry = make_registry();
        let mut expected = Vec::new();
        for (lang, file, source) in inputs {
            let id = LanguageId::parse(lang).expect("language");
            assert_eq!(
                selected.context.highlight(&id, source),
                HighlightResult::PlainText
            );
            for (op, input) in [
                ("list_symbols", json!({"path":file})),
                ("find_references", json!({"file":file,"name":"red"})),
                ("list_imports", json!({"file":file})),
            ] {
                let result = registry.get(op).expect("registered").execute(input).await;
                assert!(!result.is_error, "{result:?}");
            }
            for op in [
                "highlight",
                "list_symbols",
                "find_references",
                "list_imports",
                "find_symbol",
            ] {
                expected.push((format!("{lang}:{lang}"), op, source.to_owned()));
            }
        }
        let result = registry
            .get("find_symbol")
            .expect("registered")
            .execute(json!({"name":"red","path":"."}))
            .await;
        assert!(!result.is_error, "{result:?}");
        expected.sort();
        let mut recorded = std::mem::take(&mut *calls.0.lock().expect("calls"));
        recorded.sort();
        assert_eq!(recorded, expected);

        for allow in [false, true] {
            let mut permissions = PermissionEngine::empty();
            let decision = if allow {
                PermissionDecision::Allow
            } else {
                PermissionDecision::Deny("test refusal".into())
            };
            permissions.add_rule(PermissionRule::new("list_symbols", None, decision));
            let model = MockProvider::new()
                .with_tool_call("list_symbols", json!({"path":"one.py"}))
                .with_response("done");
            let agent = talos_agent::Agent::with_security(
                Arc::new(model),
                make_registry(),
                Some(Arc::new(permissions)),
                None,
                root.path().to_owned(),
            );
            let (events, mut receiver) = mpsc::unbounded_channel();
            agent
                .run_streaming("inspect".into(), vec![], events)
                .await
                .expect("turn");
            let mut results = vec![];
            while let Ok(event) = receiver.try_recv() {
                if let AgentEvent::ToolResult { result, .. } = event {
                    results.push(result);
                }
            }
            assert_eq!(results.len(), 1);
            assert_eq!(results[0].is_error, !allow);
            if !allow {
                assert!(results[0].content.contains("Permission denied"));
            }
            assert_eq!(calls.0.lock().expect("calls").len(), usize::from(allow));
        }
    }
}

#[tokio::test]
async fn rpc_session_interrupt_keeps_the_selection_for_the_next_turn() {
    use crate::mode_print::configured_registry::build_product_tool_registry_with_search;
    use crate::runtime_adapter::AgentRuntime;
    use talos_agent::session::AppServerSession;
    use talos_core::message::{AgentEvent, Message};
    use talos_core::provider::{LanguageModel, ProviderResult};
    use talos_core::session::{RuntimePolicy, SessionConfig};
    use talos_provider::mock::MockProvider;
    use talos_rpc::Runtime;

    // Stdio is sequential. Interrupt the actor while its first model response is pending.
    struct HoldFirst {
        pending: AtomicBool,
        entered: tokio::sync::Notify,
        next: MockProvider,
    }

    #[async_trait::async_trait]
    impl LanguageModel for HoldFirst {
        async fn stream(&self, messages: &[Message]) -> ProviderResult<mpsc::Receiver<AgentEvent>> {
            if self.pending.swap(false, Ordering::Relaxed) {
                self.entered.notify_one();
                return std::future::pending().await;
            }
            self.next.stream(messages).await
        }
    }

    let temp = tempfile::tempdir().expect("workspace");
    let root = temp.path().to_owned();
    let source = "def after_interrupt():\n    pass";
    fs::write(root.join("sample.py"), source).expect("source");
    let calls = Calls::default();
    let provider = Observed {
        id: "guest",
        calls: calls.clone(),
    };
    let routes = LanguageRoutes::new(vec![(
        "python".into(),
        "sample".into(),
        SharedLanguageProvider::new(Box::new(provider)),
    )])
    .expect("route");
    let languages = SessionLanguages::new(routes, vec![]);
    let registry = build_product_tool_registry_with_search(
        root.clone(),
        uuid::Uuid::new_v4(),
        vec![],
        None,
        Some(languages.context.clone()),
        talos_tools::SearchToolConfiguration::Auto,
    )
    .expect("symbol tools");
    let model = Arc::new(HoldFirst {
        pending: AtomicBool::new(true),
        entered: tokio::sync::Notify::new(),
        next: MockProvider::new()
            .with_tool_call("list_symbols", serde_json::json!({"path":"sample.py"}))
            .with_response("second turn"),
    });
    let agent = talos_agent::Agent::with_security(
        model.clone(),
        registry,
        Some(Arc::new(
            talos_permission::PermissionEngine::with_workspace_root(root.clone()),
        )),
        None,
        root.clone(),
    );
    languages.publish();
    let (handle, mut actor) = AppServerSession::new(
        agent,
        SessionConfig {
            runtime_policy: RuntimePolicy::headless_deny(),
            workspace_root: root,
            initial_history: vec![],
            model_context_limit: 128_000,
        },
    );
    let commands = handle.sq_tx.clone();
    let rpc = AgentRuntime::new(handle, actor.generation());
    let task = tokio::spawn(async move { actor.run().await });
    tokio::time::timeout(std::time::Duration::from_secs(15), async {
        let (cancelled, ()) = tokio::join!(rpc.run("first".into()), async {
            model.entered.notified().await;
            commands
                .send(SessionOp::Interrupt)
                .await
                .expect("interrupt");
        });
        assert!(
            cancelled
                .expect_err("cancelled")
                .to_string()
                .contains("turn cancelled")
        );
        assert!(calls.0.lock().expect("calls").is_empty());
        assert_eq!(
            rpc.run("inspect".into()).await.expect("retry"),
            "second turn"
        );
        assert_eq!(
            *calls.0.lock().expect("calls"),
            [("guest:python".to_owned(), "list_symbols", source.to_owned())]
        );
        commands.send(SessionOp::Shutdown).await.expect("shutdown");
        task.await.expect("actor");
    })
    .await
    .expect("bounded turns");
    languages.retire();
}

#[tokio::test]
async fn same_session_rebuild_uses_only_the_published_selection() {
    use crate::session_transition::{SessionTransition, session_plugins};
    use crate::tui_runtime_builder::TuiRuntimeBuilder;
    use talos_session::SessionManager;

    let root = tempfile::tempdir().expect("root");
    let workspace = root.path().to_owned();
    let manager = SessionManager::with_dir(workspace.join("sessions"));
    let session = manager
        .create_session("rebuild", "workspace")
        .expect("session");
    let (ui, _outputs) = mpsc::unbounded_channel();
    let approval = Arc::new(crate::registry::TuiApprovalHandler::new(
        ui,
        workspace.clone(),
    ));
    let builder = |name, language| {
        TuiRuntimeBuilder::new(
            Arc::new(talos_plugin::HookRegistry::new()),
            workspace.clone(),
            manager.clone(),
            approval.clone(),
            vec![fixture(&workspace, name, language, "unreachable")],
            false,
            true,
        )
    };
    let config = talos_config::Config::default();
    let original = builder("first", "rust")
        .build(&config, &session, vec![])
        .await
        .expect("initial");
    let mut owner =
        SessionTransition::new(original.handle.sq_tx, session.clone()).expect("initial owner");
    let (route_tx, route_rx) = watch::channel(owner.bind_active_sender());
    let (session_tx, _session_rx) = watch::channel(session.clone());
    let (bridge_tx, _bridge_rx) = mpsc::unbounded_channel();
    let mut renderer = SessionHighlighter(route_tx.clone());
    let mut actor = original.actor;
    let join = tokio::spawn(async move { actor.run().await });
    let stop = tokio_util::sync::CancellationToken::new();
    let scheduler = original.pending_scheduler.spawn(
        route_rx.borrow().clone(),
        owner.active_generation(),
        stop.clone(),
    );
    owner
        .attach_active_runtime(join, stop, scheduler)
        .expect("runtime");

    let current = || session_plugins(&route_rx.borrow()).expect("published plugins");
    let old = current().languages.expect("first selection");
    let rust = LanguageId::parse("rust").expect("rust");
    let source = "fn example() {}";
    let outline = |s: &SessionLanguages| {
        s.context
            .with_symbols(|p| p.list_symbols("rust", source, "sample.rs", None))
    };
    assert_eq!(
        renderer.highlight(&rust, source),
        HighlightResult::PlainText
    );
    assert!(outline(&old).expect("published").is_err());

    let builder = builder("second", "python");
    let cancelled = builder
        .build(&config, &session, vec![])
        .await
        .expect("candidate");
    let unused = session_plugins(&cancelled.handle.sq_tx)
        .expect("prepared")
        .languages
        .expect("unused");
    let cancelled_sender = cancelled.handle.sq_tx.clone();
    let unused_owner = Arc::downgrade(&unused);
    let unused_context = unused.context.clone();
    drop(unused);
    owner
        .prepare(cancelled.handle, session.clone())
        .expect("prepare");
    assert!(unused_owner.upgrade().is_some());
    owner.rollback();
    assert!(session_plugins(&cancelled_sender).is_none());
    assert!(unused_owner.upgrade().is_none());
    assert!(unused_context.with_symbols(|_| ()).is_none());
    assert!(outline(&old).expect("still published").is_err());
    assert_eq!(current().loaded[0].name, "first");

    let prepared = builder.prepare(&config, &session).await.expect("prepared");
    owner.quiesce_same_session(&session).await.expect("retire");
    assert!(outline(&old).is_none());
    assert!(!renderer.supports(&rust));
    let replacement = prepared.finish(Vec::new());
    owner
        .prepare(replacement.handle, session.clone())
        .expect("prepare new route");
    let committed = owner
        .commit(replacement.actor, replacement.pending_scheduler)
        .await
        .expect("commit");
    let proposed = session_plugins(&committed.new_handle.sq_tx)
        .expect("prepared")
        .languages
        .expect("proposed");
    assert!(outline(&proposed).is_none());
    owner
        .publish_commit(
            committed,
            session.clone(),
            &session_tx,
            &route_tx,
            &bridge_tx,
        )
        .await
        .expect("publication");
    assert_eq!(owner.active_session().id, session.id);
    assert_eq!(owner.active_generation(), 1);
    assert!(outline(&old).is_none());
    assert!(unused_context.with_symbols(|_| ()).is_none());
    let symbols = outline(&proposed).expect("published");
    if BuiltinHighlighter::symbol_only().supports(&rust) {
        assert_eq!(symbols.expect("built-in")[0].name, "example");
        assert!(matches!(
            renderer.highlight(&rust, source),
            HighlightResult::Spans(_)
        ));
    } else {
        assert_eq!(symbols.expect_err("no Rust grammar"), "language not loaded");
        assert_eq!(
            renderer.highlight(&rust, source),
            HighlightResult::PlainText
        );
    }
    let plugins = current();
    assert_eq!(plugins.loaded[0].name, "second");
    assert!(
        matches!(&plugins.sources[0],talos_plugin::signed::discovery::Source::Explicit {component, loaded:true,..} if component=="second")
    );
    assert!(Arc::ptr_eq(
        &proposed,
        plugins.languages.as_ref().expect("current")
    ));
    owner.shutdown().await.expect("provider shutdown");
    assert!(outline(&proposed).is_none());
    assert!(!renderer.supports(&rust));
}

/// Uses either the local compatibility builds or a standalone producer download.
#[cfg(feature = "plugin-acceptance")]
#[test]
fn two_real_guests_keep_independent_lifetimes() {
    use talos_plugin::lifecycle::PluginState;
    let root = PathBuf::from(
        std::env::var_os("TALOS_LANGUAGE_BUNDLE_ROOT").expect("real language packages"),
    );
    let temp = tempfile::tempdir().expect("verified input");
    let rust = temp.path().join("rust");
    let python = temp.path().join("python");
    for (language, target) in [("rust", &rust), ("python", &python)] {
        talos_plugin::install_bundle(&root.join(language), target).expect("verify");
    }
    let samples = [
        ("rust", "fn first() {}", "fn second() {}"),
        (
            "python",
            "def first():\n    pass",
            "def second():\n    pass",
        ),
    ];
    for (order, first) in [
        ([rust.clone(), python.clone()], 0),
        ([python.clone(), rust.clone()], 1),
    ] {
        let selected = admit(&order).expect("both guests");
        assert_eq!(selected.owners.len(), 2);
        selected.publish();
        let retained = selected.context.clone();
        for stopped in [false, true] {
            if stopped {
                selected.owners[0].stop().expect("stop first");
            }
            // Unselected languages keep their own build settings.
            for (name, source, file) in [
                ("typescript", "function peer() {}", "peer.ts"),
                ("go", "package sample\nfunc peer() {}", "peer.go"),
            ] {
                let id = LanguageId::parse(name).expect("known language");
                let native = BuiltinHighlighter::symbol_only().supports(&id);
                assert_eq!(retained.supports(&id), native);
                let symbols = retained
                    .with_symbols(|p| p.list_symbols(name, source, file, None))
                    .expect("session active");
                if native {
                    assert_eq!(symbols.expect("native")[0].name, "peer");
                    let result = retained.highlight(&id, source);
                    let spans = result.validated_spans(source).expect("native highlights");
                    assert!(
                        spans.iter().any(|s| &source[s.start..s.end] == "peer"),
                        "{name}: {spans:?}"
                    );
                } else {
                    assert!(symbols.is_err());
                    assert_eq!(retained.highlight(&id, source), HighlightResult::PlainText);
                }
            }
            for (i, (language, a, b)) in samples.iter().enumerate() {
                let id = LanguageId::parse(language).expect("known language");
                let available = !stopped || i != first;
                assert_eq!(retained.supports(&id), available);
                for (name, source) in [("first", *a), ("second", *b)] {
                    let spans = retained.highlight(&id, source);
                    let outline = retained
                        .with_symbols(|p| p.list_symbols(language, source, "sample", None))
                        .expect("session active");
                    if available {
                        assert!(
                            !spans
                                .validated_spans(source)
                                .expect("valid spans")
                                .is_empty()
                        );
                        let symbols = outline.expect("outline");
                        assert_eq!(symbols[0].name, name);
                        assert_eq!(symbols[0].file, "sample");
                    } else {
                        assert_eq!(spans, HighlightResult::PlainText);
                        assert!(outline.is_err());
                    }
                }
            }
        }
        selected.retire();
        assert!(
            selected
                .owners
                .iter()
                .all(|owner| owner.state() == PluginState::Stopped)
        );
        assert!(retained.with_symbols(|_| ()).is_none());
    }
}
