use super::*;
use serde_json::{Value, json};
use talos_core::tool::{AgentTool, ToolResult};
use talos_provider::mock::MockProvider;

struct Caller(&'static str);

#[async_trait::async_trait]
impl AgentTool for Caller {
    fn name(&self) -> &str {
        self.0
    }
    fn description(&self) -> &str {
        "Overridden tool"
    }
    fn parameters(&self) -> Value {
        json!({"type": "object"})
    }
    async fn execute(&self, _: Value) -> ToolResult {
        panic!("construction must not execute a tool")
    }
}

fn rust() -> ApprovedLanguage {
    ApprovedLanguage(Language::Rust, "0".repeat(64))
}

#[test]
fn honors_the_actual_winning_instance_for_every_symbol_tool() {
    let make = RuntimeBuilder::new;
    for name in [
        "list_symbols",
        "find_symbol",
        "find_references",
        "list_imports",
    ] {
        let caller = Arc::new(Caller(name));
        for mut builder in [
            make(),
            make().shared_tools().tool(caller.clone()),
            make().tool(caller.clone()).coding_preset(),
            make().coding_preset().tool(caller.clone()),
        ] {
            let registry = builder.prepare_registry().expect("assemble");
            assert!(matches!(
                inventory(&registry, &[rust()]),
                Err(AdmissionError::Conflict)
            ));
        }
        for mut builder in [
            make().coding_preset(),
            make().tool(caller.clone()).shared_tools(),
            make()
                .shared_tools()
                .tool(caller.clone())
                .shared_tools()
                .coding_preset(),
        ] {
            let registry = builder.prepare_registry().expect("assemble");
            let observed = inventory(&registry, &[rust()]).expect("all built in");
            assert_eq!(observed.len(), registry.list().len());
            assert!(
                observed
                    .iter()
                    .any(|source| matches!(source, Source::BuiltIn(id) if id == name))
            );
        }
    }
}

#[test]
fn checks_caller_collisions_without_granting_builtin_identity() {
    for name in [Language::Rust.id(), "language.rust"] {
        let registry = RuntimeBuilder::new()
            .coding_preset()
            .tool(Arc::new(Caller(name)))
            .prepare_registry()
            .expect("assemble");
        assert!(matches!(
            inventory(&registry, &[rust()]),
            Err(AdmissionError::Conflict)
        ));
        let python = ApprovedLanguage(Language::Python, "1".repeat(64));
        let observed = inventory(&registry, &[python]).expect("no overlap");
        assert!(
            !observed
                .iter()
                .any(|s| matches!(s, Source::BuiltIn(id) if id == name))
        );
        assert!(!registry.is_builtin_instance(name));
    }
}

#[tokio::test]
async fn duplicate_decisions_wrong_workspace_and_cancellation_publish_nothing() {
    let root = tempfile::tempdir().expect("temp");
    let store = root.path().join("must-stay-private");
    let build = || {
        RuntimeBuilder::new()
            .provider(Arc::new(MockProvider::new()))
            .shared_tools()
    };
    let rejected = build()
        .build_with_languages(
            store.clone(),
            vec![rust(), rust()],
            CancellationToken::new(),
        )
        .await;
    assert!(matches!(
        rejected,
        Err(RuntimeError::LanguageAdmission(AdmissionError::Choice))
    ));
    let changed = build()
        .workspace_root(root.path())
        .build_with_languages(store.clone(), vec![rust()], CancellationToken::new())
        .await;
    assert!(matches!(
        changed,
        Err(RuntimeError::LanguageAdmission(AdmissionError::Conflict))
    ));
    let token = CancellationToken::new();
    token.cancel();
    let cancelled = build()
        .build_with_languages(store.clone(), vec![rust()], token)
        .await;
    assert!(matches!(cancelled, Err(RuntimeError::StartupCancelled)));
    let Err(error) = preview(store.clone(), Language::Rust, CancellationToken::new()).await else {
        panic!("missing store")
    };
    assert!(matches!(
        error,
        RuntimeError::LanguageAdmission(AdmissionError::Store)
    ));
    assert!(!format!("{error:?} {error}").contains("must-stay-private"));
    assert!(!store.exists());
}

#[tokio::test]
async fn shutdown_waits_for_the_last_tool_context_even_when_a_turn_can_finish() {
    let gate = Arc::new(std::sync::atomic::AtomicBool::new(true));
    let provider = SharedLanguageProvider::new_with_gate(
        Box::new(talos_text::BuiltinHighlighter::default()),
        gate.clone(),
    );
    let session = Session::new(Vec::new(), gate);
    assert!(session.seal_during_grace());
    let mut cleanup = session.finalize();
    assert!(!provider.is_active());
    assert!(
        tokio::time::timeout(Duration::from_millis(20), &mut cleanup)
            .await
            .is_err()
    );
    drop(provider);
    tokio::time::timeout(Duration::from_secs(2), cleanup)
        .await
        .expect("released")
        .expect("clean");
}

#[tokio::test]
async fn cancelling_a_started_worker_discards_its_result_and_signals_the_scan() {
    let token = CancellationToken::new();
    let (started, ready) = tokio::sync::oneshot::channel();
    let (stopped, done) = tokio::sync::oneshot::channel();
    let stop = token.clone();
    let task = tokio::spawn(async move {
        worker(&stop, move |worker_stop| {
            let _ = started.send(());
            let deadline = std::time::Instant::now() + Duration::from_secs(5);
            while !worker_stop.is_cancelled() && std::time::Instant::now() < deadline {
                std::thread::yield_now();
            }
            let _ = stopped.send(worker_stop.is_cancelled());
            Ok(())
        })
        .await
    });
    ready.await.expect("started");
    token.cancel();
    assert!(matches!(
        task.await.expect("join"),
        Err(RuntimeError::StartupCancelled)
    ));
    assert!(done.await.expect("bounded worker stopped"));
}
