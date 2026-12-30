//! Real installed guests behind the production Agent permission controller.
#![cfg(feature = "plugin-acceptance")]

use async_trait::async_trait;
use serde_json::{Value, json};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicUsize, Ordering},
};
use talos_agent::Agent;
use talos_core::{
    capability::CapabilityRegistry,
    message::AgentEvent,
    tool::{AgentTool, ToolFamily, ToolPermissionFacet, ToolRegistry, ToolResult},
};
use talos_permission::{PermissionDecision, PermissionEngine, PermissionRule};
use talos_plugin::{install_bundle, lifecycle::PluginLifecycle, wasm::WasmRuntime};
use talos_provider::mock::MockProvider;
use talos_tools::symbol::ListSymbolsTool;

struct CountedTool {
    inner: ListSymbolsTool,
    calls: Arc<AtomicUsize>,
}

#[async_trait]
impl AgentTool for CountedTool {
    fn name(&self) -> &str {
        self.inner.name()
    }
    fn description(&self) -> &str {
        self.inner.description()
    }
    fn parameters(&self) -> Value {
        self.inner.parameters()
    }
    fn is_read_only(&self) -> bool {
        self.inner.is_read_only()
    }
    fn family(&self) -> ToolFamily {
        self.inner.family()
    }
    fn permission_profile(&self, input: &Value) -> Vec<ToolPermissionFacet> {
        self.inner.permission_profile(input)
    }
    async fn execute(&self, input: Value) -> ToolResult {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.inner.execute(input).await
    }
}

#[tokio::test]
async fn installed_language_tool_obeys_production_agent_deny() {
    let bundles = std::path::PathBuf::from(
        std::env::var_os("TALOS_LANGUAGE_BUNDLE_ROOT")
            .expect("provide real packaged Bundles for plugin-acceptance"),
    );
    let temp = tempfile::tempdir().expect("test directory");
    let mut cases = vec![
        ("rust", "rs", "fn acceptance_symbol() {}"),
        ("python", "py", "def acceptance_symbol():\n    pass\n"),
    ];
    // The standalone development-directory check still accepts a preview pair.
    if std::env::var_os("TALOS_DIRECT_TEST_ROOT").is_some() {
        cases.extend([
            ("go", "go", "package demo\nfunc acceptance_symbol() {}\n"),
            ("c", "h", "void acceptance_symbol(void);"),
            ("cpp", "hpp", "void acceptance_symbol() {}"),
            ("java", "java", "class Test { void acceptance_symbol() {} }"),
            ("kotlin", "kts", "fun acceptance_symbol() {}"),
            (
                "c-sharp",
                "cs",
                "class Test { void acceptance_symbol() {} }",
            ),
            ("dart", "dart", "void acceptance_symbol() {}"),
            ("swift", "swift", "func acceptance_symbol() {}"),
            ("bash", "sh", "acceptance_symbol() { echo ok; }"),
            (
                "powershell",
                "ps1",
                "function acceptance_symbol { Write-Output 1 }",
            ),
            ("lua", "lua", "function acceptance_symbol() end"),
            ("php", "php", "<?php function acceptance_symbol() {}"),
            ("ruby", "rb", "def acceptance_symbol\n  42\nend\n"),
            ("json", "json", r#"{"acceptance_symbol": 42}"#),
            ("toml", "toml", "acceptance_symbol = 42"),
            ("sql", "sql", "CREATE TABLE Probe (acceptance_symbol INT);"),
            ("html", "html", "<p>acceptance_symbol</p>"),
            ("css", "css", ".acceptance_symbol { color: teal; }"),
            ("markdown", "md", "# acceptance_symbol"),
            ("javascript", "mjs", "function acceptance_symbol() {}"),
            ("typescript", "tsx", "function acceptance_symbol(): void {}"),
        ]);
    }
    for (language, extension, source) in cases {
        let package = temp.path().join(format!("package-{language}"));
        install_bundle(&bundles.join(language), &package).expect("verified install");
        let mut lifecycle =
            PluginLifecycle::new(Arc::new(Mutex::new(CapabilityRegistry::default())));
        lifecycle.load(&package).expect("load");
        lifecycle
            .initialize(Arc::new(WasmRuntime::new(100_000, 250).expect("runtime")))
            .expect("initialize");
        lifecycle.activate().expect("activate");
        let context = lifecycle
            .take_language_provider_context()
            .expect("context state")
            .expect("provider");
        let workspace = temp.path().join(language);
        std::fs::create_dir(&workspace).expect("workspace");
        std::fs::write(workspace.join(format!("sample.{extension}")), source).expect("source");
        let calls = Arc::new(AtomicUsize::new(0));
        let tool = Arc::new(CountedTool {
            inner: ListSymbolsTool::with_provider(workspace.clone(), context),
            calls: calls.clone(),
        });
        // Both controls traverse the same production controller and installed guest.
        for allowed in [true, false] {
            calls.store(0, Ordering::SeqCst);
            let mut registry = ToolRegistry::new();
            registry.register(tool.clone());
            let mut permissions = PermissionEngine::empty();
            permissions.add_rule(PermissionRule::new(
                "list_symbols",
                None,
                if allowed {
                    PermissionDecision::Allow
                } else {
                    PermissionDecision::Deny("blocked by plugin acceptance".into())
                },
            ));
            let query = match language {
                "java" | "c-sharp" => json!({"path":".", "kind":"method"}),
                "json" | "toml" | "sql" | "html" | "css" | "markdown" => json!({"path":"."}),
                _ => json!({"path":".", "kind":"function"}),
            };
            let model = MockProvider::new()
                .with_tool_call("list_symbols", query)
                .with_response("done");
            let agent = Agent::with_security(
                Arc::new(model),
                registry,
                Some(Arc::new(permissions)),
                None,
                workspace.clone(),
            );
            let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
            agent
                .run_streaming("list symbols".into(), vec![], tx)
                .await
                .expect("agent turn");
            let mut results = Vec::new();
            while let Ok(event) = rx.try_recv() {
                if let AgentEvent::ToolResult { result, .. } = event {
                    results.push(result);
                }
            }
            assert_eq!(results.len(), 1);
            assert_eq!(calls.load(Ordering::SeqCst), usize::from(allowed));
            assert_eq!(results[0].is_error, !allowed);
            if allowed {
                // Match native query results, including empty outlines. A final
                // traversal notice would indicate a provider failure.
                let rows: Vec<Value> =
                    serde_json::from_str(&results[0].content).expect("symbol list");
                if matches!(
                    language,
                    "c" | "cpp"
                        | "kotlin"
                        | "dart"
                        | "swift"
                        | "bash"
                        | "powershell"
                        | "ruby"
                        | "json"
                        | "toml"
                        | "html"
                        | "css"
                        | "markdown"
                ) {
                    assert!(rows.is_empty(), "{language}: {rows:?}");
                } else {
                    assert_eq!(rows.len(), 1, "{language}: {rows:?}");
                    assert_eq!(rows[0]["name"], "acceptance_symbol", "{language}");
                }
            } else {
                assert!(
                    results[0].content.contains("Permission denied"),
                    "{:?}",
                    results[0]
                );
            }
        }
        lifecycle.stop().expect("stop");
    }
}
