//! Preview, tool, projection and local owner regression tests at cutover.
#[cfg(unix)]
use serde_json::Value;
use serde_json::json;
use std::sync::Arc;
#[cfg(unix)]
use std::{
    io::Write,
    process::{Command, Output, Stdio},
};
use talos_agent::Agent;
use talos_core::tool::ToolRegistry;
use talos_permission::PermissionEngine;
use talos_provider::mock::MockProvider;
use talos_runtime::notebook::{self, Action, Notebook, Scope};

fn agent(notes: &Notebook, provider: MockProvider, decision: &str) -> Agent {
    let mut tools = ToolRegistry::new();
    let workspace = notes
        .database_path()
        .parent()
        .expect("private workspace")
        .to_owned();
    notebook::register(&mut tools, notes, &workspace).expect("register");
    let mut policy = PermissionEngine::with_workspace_root(workspace.clone());
    policy
        .load_from_config(
            &json!({"rules":[{"tool_name":"memory","path_pattern":null,"decision":decision}]}),
        )
        .expect("fixture policy");
    Agent::with_security(
        Arc::new(provider),
        tools,
        Some(Arc::new(policy)),
        None,
        workspace,
    )
}

#[tokio::test]
async fn preview_has_only_static_guidance_for_enabled_notebook() {
    let dir = tempfile::tempdir().expect("private profile");
    let notes = Notebook::new(dir.path(), None);
    let preview = || {
        agent(
            &notes,
            MockProvider::new().with_request_debug_builder(|messages| format!("{messages:?}")),
            "Deny",
        )
    };
    let disabled = preview()
        .run("/mock-request hello".into())
        .await
        .expect("preview");
    assert!(!disabled.contains("# Notebook"));
    assert!(!dir.path().join("notebook.db").exists());
    notes.enable().expect("opt in");
    notes
        .manage(&Action::Write {
            scope: Scope::Global,
            id: None,
            expected_revision: None,
            title: None,
            content: "fixture-canary-dont-inject".into(),
        })
        .expect("create");
    let enabled = preview()
        .run("/mock-request hello".into())
        .await
        .expect("preview");
    assert!(enabled.contains("# Notebook"), "{enabled}");
    assert!(!enabled.contains("fixture-canary-dont-inject"));
    assert!(!enabled.contains("## Relevant Memory"));
    let diagnostic = preview()
        .preview_request("inspect my current request".into(), Vec::new())
        .await
        .expect("diagnostic")
        .expect("provider preview");
    assert!(diagnostic.contains("# Notebook"));
    assert!(!diagnostic.contains("fixture-canary-dont-inject"));
    assert!(!diagnostic.contains("## Relevant Memory"));
}

#[tokio::test]
async fn preview_matches_dispatch_across_protocols_identities_and_visibility_changes() {
    use std::sync::Mutex;
    use talos_core::message::{AgentEvent, Message};
    use talos_core::provider::{LanguageModel, ProviderProgress, ProviderResult, ToolDefinition};
    use talos_core::tool::{ToolPresentationPolicy, ToolProtocol};
    use tokio::sync::mpsc;

    fn prefix(messages: &[Message]) -> &str {
        let [
            Message::System {
                content,
                cache_markers,
            },
            Message::User { .. },
        ] = messages
        else {
            panic!("expected a single system message and the current question");
        };
        assert_eq!(cache_markers.len(), 1);
        assert_eq!(cache_markers[0].offset, 0);
        let (stable, suffix) = content.split_at(cache_markers[0].length);
        assert!(!stable.contains("Host suffix.") && !stable.contains("question canary"));
        assert_eq!(stable.matches("# Activated Skill: drafting").count(), 1);
        assert_eq!(stable.matches("skill body canary").count(), 1);
        for value in ["project canary", "advisory canary", "preference canary"] {
            assert!(!stable.contains(value));
            assert_eq!(suffix.matches(value).count(), 1);
        }
        assert!(!suffix.contains("skill body canary"));
        assert!(suffix.contains("# Session Todos (advisory)"));
        assert!(suffix.contains("# Runtime Context"));
        assert_eq!(suffix.matches("Host suffix.").count(), 1);
        assert!(!suffix.contains("# Notebook"));
        stable
    }

    #[derive(Default)]
    struct Capture(Mutex<Option<String>>);

    #[async_trait::async_trait]
    impl LanguageModel for Capture {
        async fn stream(&self, messages: &[Message]) -> ProviderResult<mpsc::Receiver<AgentEvent>> {
            MockProvider::new()
                .with_response("ok")
                .stream(messages)
                .await
        }

        fn request_preview(&self, messages: &[Message]) -> Option<serde_json::Value> {
            *self.0.lock().expect("preview") = Some(prefix(messages).to_owned());
            Some(serde_json::Value::Null)
        }

        async fn stream_with_protocol(
            &self,
            messages: &[Message],
            tools: &[ToolDefinition],
            protocol: ToolProtocol,
            _: mpsc::UnboundedSender<ProviderProgress>,
        ) -> ProviderResult<mpsc::Receiver<AgentEvent>> {
            let stable = prefix(messages);
            assert!(!stable.contains("host scope override"));
            assert!(!stable.contains("invented_parameter"));
            assert_eq!(
                self.0.lock().expect("preview").take().as_deref(),
                Some(stable)
            );
            assert_eq!(
                tools.iter().any(|t| t.name == "memory"),
                stable.contains("# Notebook")
            );
            if let Some(tool) = tools.iter().find(|t| t.name == "memory") {
                assert!(tool.description.contains("global only"));
                assert!(!tool.description.contains("scope session"));
                assert!(stable.contains("global only"));
                assert!(!stable.contains("scope session"));
                assert!(stable.contains("Never use global for task state"));
            }
            let hint = match protocol {
                ToolProtocol::Native => "Native tool calling is enabled",
                ToolProtocol::Compat => "# Tool Calling Format",
                ToolProtocol::TalosStrict => "# Tool Calling Rules",
                ToolProtocol::Auto => panic!("unresolved protocol"),
            };
            assert_eq!(stable.matches(hint).count(), 1);
            self.stream(messages).await
        }
    }

    let home = tempfile::tempdir().expect("profile");
    let notes = Notebook::new(home.path(), None);
    notes.enable().expect("opt in");
    for identity in [
        None,
        Some("Host override."),
        Some("Host override.\n{{tool_protocol_hint}}"),
    ] {
        let mut tools = ToolRegistry::new();
        notebook::register(&mut tools, &notes, home.path()).expect("register");
        let capture = Arc::new(Capture::default());
        let mut agent =
            Agent::with_security(capture.clone(), tools, None, None, home.path().into());
        agent.set_activated_skill_context(Some(talos_agent::ActivatedSkillContext {
            name: "drafting".into(),
            content: "skill body canary".into(),
        }));
        agent.set_context_files(vec![talos_agent::ContextFile {
            path: "AGENTS.md".into(),
            content: "project canary".into(),
        }]);
        agent.set_user_preferences("preference canary".into());
        agent.set_todo_section_provider(Arc::new(|| Some("advisory canary".into())));
        agent.set_append_prompt("Host suffix.".into());
        if let Some(text) = identity {
            agent.set_custom_prompt(text.into());
        }
        for protocol in [
            ToolProtocol::Native,
            ToolProtocol::Compat,
            ToolProtocol::TalosStrict,
        ] {
            agent.set_tool_protocol(protocol);
            for present in [true, false, true] {
                let mut policy = ToolPresentationPolicy::always_on();
                policy.include_always_on = false;
                policy.include_all = present;
                agent.set_tool_presentation_policy(policy);
                // The host cannot hide a presented notebook by omission,
                // restore a hidden one or advertise a phantom Todo tool.
                let mut overrides = vec![talos_agent::ToolDescription {
                    name: "todo_create".into(),
                    ..Default::default()
                }];
                if !present || identity.is_some() {
                    overrides.push(talos_agent::ToolDescription {
                        name: "memory".into(),
                        description: "host scope override".into(),
                        parameters: json!({
                            "properties": {"invented_parameter": {"type":"string"}},
                            "required": ["invented_parameter"],
                        }),
                        ..Default::default()
                    });
                }
                agent.set_tools(overrides);
                let question = "question canary";
                agent
                    .preview_request(question.into(), vec![])
                    .await
                    .expect("preview");
                {
                    let preview = capture.0.lock().expect("preview");
                    let stable = preview.as_ref().expect("captured preview");
                    assert_eq!(stable.contains("Host override."), identity.is_some());
                    assert_eq!(stable.matches("# Notebook").count(), usize::from(present));
                    assert!(!stable.contains("todo_create"));
                }
                assert_eq!(agent.run(question.into()).await.expect("dispatch"), "ok");
                assert!(capture.0.lock().expect("capture").is_none());
            }
        }
    }
}

#[tokio::test]
async fn current_user_evidence_and_permission_are_both_required() {
    let dir = tempfile::tempdir().expect("private profile");
    let notes = Notebook::new(dir.path(), Some(uuid::Uuid::new_v4()));
    notes.enable().expect("opt in");
    let write = json!({"scope":"global","action":"write","content":"I prefer teal"});
    for (decision, text, count) in [
        ("Deny", "I prefer teal", 0),
        ("Allow", "What do I prefer?", 0),
        ("Allow", "Remember I prefer teal", 1),
    ] {
        let provider = MockProvider::new()
            .with_tool_call("memory", write.clone())
            .with_response("done");
        let result = agent(&notes, provider, decision).run(text.to_owned()).await;
        assert_eq!(
            notes.status().expect("count").global,
            count,
            "{decision} {text} {result:?}"
        );
    }
}

#[cfg(unix)]
fn invoke(root: &std::path::Path, args: &[&str], input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_talos"))
        .current_dir(root)
        .env("HOME", root)
        .arg("memory")
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start cli");
    if !input.is_empty() {
        child
            .stdin
            .take()
            .expect("input")
            .write_all(input.as_bytes())
            .expect("write input");
    }
    child.wait_with_output().expect("wait")
}

#[cfg(unix)]
#[test]
fn owner_cli_is_explicit_revision_checked_and_denial_is_terminal() {
    let dir = tempfile::tempdir().expect("private profile");
    let root = dir.path();
    let run = |args: &[&str], body: &str| -> Value {
        let out = invoke(root, args, body);
        assert!(
            out.status.success(),
            "{args:?} {}",
            String::from_utf8_lossy(&out.stderr)
        );
        serde_json::from_slice(&out.stdout).expect("owner JSON")
    };
    assert_eq!(run(&["status"], "")["enabled"], false);
    for old in ["retention", "consolidate"] {
        let rejected = invoke(root, &[old], "");
        assert!(!rejected.status.success());
        assert!(String::from_utf8_lossy(&rejected.stderr).contains("retired"));
    }
    let home = root.join(".talos");
    assert!(!home.join("memory.db").exists() && !home.join("notebook.db").exists());
    assert_eq!(run(&["enable"], "")["enabled"], true);
    let created = run(&["write"], "A newline\nand a second line");
    let id = created["id"].as_str().expect("id");
    assert_eq!(
        run(&["export", id], "")["content"],
        "A newline\nand a second line"
    );
    assert_eq!(run(&["search", "newline"], "")["pages"][0]["id"], id);
    assert_eq!(
        run(&["write", "--id", id, "--revision", "1"], "updated")["revision"],
        2
    );
    assert!(
        !invoke(root, &["delete", id, "--revision", "1"], "")
            .status
            .success()
    );
    run(&["disable"], "");
    assert!(!invoke(root, &["write"], "blocked").status.success());
    assert_eq!(run(&["read", id], "")["content"], "updated");
    run(&["delete", id, "--revision", "2"], "");
    assert_eq!(run(&["list"], "")["pages"], json!([]));
    std::fs::write(
        home.join("permissions.json"),
        json!({"rules":[{"tool_name":"memory","path_pattern":null,"decision":"Deny"}]}).to_string(),
    )
    .expect("policy");
    for command in ["enable", "list", "status"] {
        assert!(!invoke(root, &[command], "").status.success(), "{command}");
    }
    assert!(!Notebook::new(home, None).status().expect("status").enabled);
}

#[cfg(unix)]
#[test]
fn storage_maintenance_obeys_notebook_policy_and_denied_counts_stay_private() {
    let profile = tempfile::tempdir().expect("private profile");
    let root = profile.path();
    assert!(invoke(root, &["enable"], "").status.success());
    assert!(invoke(root, &["write"], "Owner page").status.success());
    let storage = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_talos"))
            .current_dir(root)
            .env("HOME", root)
            .arg("storage")
            .args(args)
            .output()
            .expect("storage command")
    };
    let before = storage(&["status"]);
    assert!(before.status.success());
    assert!(String::from_utf8_lossy(&before.stdout).contains("Global pages: 1"));
    for rule in [
        json!({"tool_name":"memory","path_pattern":null,"decision":"Deny"}),
        json!({"tool_name":"memory","path_pattern":"[","decision":"Deny"}),
    ] {
        std::fs::write(
            root.join(".talos/permissions.json"),
            json!({"rules":[rule]}).to_string(),
        )
        .expect("policy");
        let status = storage(&["status"]);
        assert!(status.status.success());
        assert!(!String::from_utf8_lossy(&status.stdout).contains("Global pages: 1"));
        for flag in ["--vacuum", "--checkpoint"] {
            assert!(!storage(&["maintenance", flag]).status.success());
        }
    }
}

#[path = "../../../tests/fixtures/notebook_scenario.rs"]
mod notebook_scenario;

#[tokio::test]
async fn terminal_notebook_shared_scenario() {
    use talos_permission::{PermissionDecision, PermissionRule};
    let home = tempfile::tempdir().expect("profile");
    let profile = talos_runtime::local_storage::LocalStorageProfile::under_home_dir(home.path());
    profile.notebook(None).enable().expect("opt in");
    notebook_scenario::exercise(
        &profile,
        || {
            profile
                .custom_session_manager()
                .create_or_open_session("alpha")
                .expect("reopen")
                .session()
                .clone()
        },
        async |name, provider, text| {
            let session = profile
                .custom_session_manager()
                .create_or_open_session(name)
                .expect("session");
            let notes = profile.notebook(Some(session.id()));
            let mut registry = ToolRegistry::new();
            notebook::register(&mut registry, &notes, home.path()).expect("trusted tool");
            let mut policy = PermissionEngine::from_rules(vec![PermissionRule::new(
                "memory",
                None,
                PermissionDecision::Allow,
            )]);
            policy.set_workspace_root(home.path().to_owned());
            let agent = Agent::with_security(
                provider,
                registry,
                Some(Arc::new(policy)),
                None,
                home.path().to_owned(),
            );
            assert_eq!(agent.run(text.into()).await.expect("turn"), "done");
        },
    )
    .await;
}
