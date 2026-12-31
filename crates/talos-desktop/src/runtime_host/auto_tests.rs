use super::*;
use std::sync::atomic::AtomicUsize;
use std::time::Duration;
use talos_provider::mock::MockProvider;
use talos_runtime::{DecisionRequestLimits, Message, ProviderResult, Receiver};

struct AssessmentProvider {
    conversation: MockProvider,
    assessments: AtomicUsize,
    validated: AtomicUsize,
    payloads: Mutex<Vec<serde_json::Value>>,
    allow: bool,
}

#[async_trait]
impl LanguageModel for AssessmentProvider {
    async fn stream(&self, messages: &[Message]) -> ProviderResult<Receiver<AgentEvent>> {
        self.conversation.stream(messages).await
    }

    async fn stream_auto_review(
        &self,
        messages: &[Message],
        limits: DecisionRequestLimits,
    ) -> ProviderResult<Receiver<AgentEvent>> {
        self.assessments.fetch_add(1, Ordering::SeqCst);
        assert_eq!(messages.len(), 2, "review must use isolated context");
        assert_eq!(limits.max_retries, 0);
        assert!(limits.max_output_tokens > 0);
        let Message::System { content, .. } = &messages[0] else {
            panic!("review system instruction expected");
        };
        assert!(content.contains("transitive effects"));
        let Message::User { content } = &messages[1] else {
            panic!("review payload expected");
        };
        let payload: serde_json::Value =
            serde_json::from_str(content).expect("valid assessment payload");
        assert_eq!(payload["schema"], "ordinary-invocation/v1");
        assert_eq!(
            payload["tool"],
            if cfg!(windows) { "powershell" } else { "bash" }
        );
        assert_eq!(payload["input"]["command"], "pwd");
        assert_eq!(payload["user_intent"], "Inspect the working directory.");
        assert!(payload["configuration"].is_object());
        assert!(
            payload["directory_identity"]
                .as_str()
                .is_some_and(|v| !v.is_empty())
        );
        self.payloads
            .lock()
            .expect("payloads")
            .push(payload.clone());
        let digest = payload["request_digest"]
            .as_str()
            .expect("request-bound digest");
        assert!(digest.starts_with("sha256:"));
        self.validated.fetch_add(1, Ordering::SeqCst);
        let response = serde_json::json!({
            "schema": "ordinary-invocation/v1",
            "request_digest": digest,
            "decision": if self.allow { "allow_once" } else { "human_required" },
            "confidence": if self.allow { "high" } else { "low" }
        });
        MockProvider::new()
            .with_response(response.to_string())
            .stream(&[])
            .await
    }
}

// Fixed stage labels only: never retain event payloads, paths, commands or results.
struct AutoStages {
    started: std::time::Instant,
    observed: Mutex<Vec<(&'static str, Duration)>>,
}

impl AutoStages {
    fn snapshot(&self) -> Vec<(&'static str, Duration)> {
        self.observed.lock().expect("stage observer").clone()
    }
}

#[async_trait]
impl talos_plugin::HookHandler for AutoStages {
    fn name(&self) -> &str {
        "desktop-auto-stage-observer"
    }
    fn subscribed(&self) -> &'static [talos_plugin::HookEventKind] {
        use talos_plugin::HookEventKind as Kind;
        &[
            Kind::BeforeToolCall,
            Kind::AfterPermissionCheck,
            Kind::BeforeBashSandboxExec,
            Kind::AfterToolCall,
            Kind::TurnComplete,
        ]
    }
    async fn on_event(
        &self,
        _context: &talos_plugin::HookContext,
        event: &mut talos_plugin::HookEvent<'_>,
    ) -> talos_plugin::HookResult {
        let stage = match event {
            talos_plugin::HookEvent::BeforeToolCall { .. } => Some("before_tool_call"),
            talos_plugin::HookEvent::AfterPermissionCheck { .. } => Some("after_permission_check"),
            talos_plugin::HookEvent::BeforeBashSandboxExec { .. } => Some("before_shell_sandbox"),
            talos_plugin::HookEvent::AfterToolCall { .. } => Some("after_tool_call"),
            talos_plugin::HookEvent::TurnComplete { .. } => Some("turn_complete"),
            _ => None,
        };
        if let Some(stage) = stage {
            let mut observed = self.observed.lock().expect("stage observer");
            if observed.len() < 32 {
                observed.push((stage, self.started.elapsed()));
            }
        }
        talos_plugin::HookResult::Continue
    }
}

struct Workspace(PathBuf);

impl Drop for Workspace {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

async fn exercise_auto(enabled: bool, allow: bool) {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let parent = if enabled && allow {
        PathBuf::from(".")
    } else {
        std::env::temp_dir()
    };
    let workspace = Workspace(parent.join(format!(
        "talos-desktop-auto-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::SeqCst)
    )));
    std::fs::create_dir(&workspace.0).expect("unique workspace");
    #[cfg(windows)]
    let native = talos_tools::windows_shell_test_observer::ShellObserver::register(&workspace.0)
        .expect("register unique shell workspace");
    let shell = if cfg!(windows) { "powershell" } else { "bash" };
    let calls = if enabled && !allow { 2 } else { 1 };
    let mut conversation = MockProvider::new();
    for _ in 0..calls {
        conversation = conversation.with_tool_call(shell, serde_json::json!({"command": "pwd"}));
    }
    let provider = Arc::new(AssessmentProvider {
        conversation: conversation.with_response("Inspection request finished."),
        assessments: AtomicUsize::new(0),
        validated: AtomicUsize::new(0),
        payloads: Mutex::new(Vec::new()),
        allow,
    });
    let configured = provider.clone();
    let observed = Arc::new(AutoStages {
        started: std::time::Instant::now(),
        observed: Mutex::new(Vec::new()),
    });
    let mut host = RuntimeHost::start_with_evaluation_observed(
        move |_| Ok((configured, 128_000, enabled, None)),
        workspace.0.clone(),
        None,
        None,
        Vec::new(),
        None,
        Some(observed.clone()),
    )
    .expect("host starts");
    host.try_send(RuntimeCommand::Submit(
        "Inspect the working directory.".into(),
    ))
    .expect("submit");
    let mut reports = Vec::new();
    let mut approvals = 0;
    let mut results = Vec::new();
    let mut explanations = Vec::new();
    let started = observed.started;
    let mut stages = Vec::new();
    let outcome = tokio::time::timeout(Duration::from_secs(15), async {
        loop {
            match host.recv().await.expect("host event") {
                RuntimeOutput::AutoDecision {
                    outcome, evaluator, ..
                } => {
                    stages.push(("auto_decision", started.elapsed()));
                    reports.push((outcome, evaluator));
                }
                RuntimeOutput::ApprovalRequested {
                    request_id,
                    explanation,
                    ..
                } => {
                    stages.push(("approval_requested", started.elapsed()));
                    approvals += 1;
                    explanations.push(explanation);
                    host.try_send(RuntimeCommand::ApprovalResponse {
                        request_id,
                        choice: ApprovalChoice::Deny,
                    })
                    .expect("human denial");
                }
                RuntimeOutput::ToolResult {
                    is_error, content, ..
                } => {
                    stages.push(("tool_result", started.elapsed()));
                    results.push((is_error, content));
                }
                RuntimeOutput::ToolStarted { .. } => {
                    stages.push(("tool_requested", started.elapsed()));
                }
                RuntimeOutput::Completed { .. } => break,
                RuntimeOutput::Error(error) => panic!("host failed: {error}"),
                _ => {}
            }
        }
    })
    .await;
    let execution_before_shutdown = observed.snapshot();
    if outcome.is_err() {
        #[cfg(windows)]
        eprintln!(
            "Windows foreground stage before shutdown: {}",
            native.stage()
        );
        // Preserve evidence even if the independent cleanup watchdog also fails.
        eprintln!(
            "Auto test watchdog: stages={stages:?}, assessments={}, reports={reports:?}, approvals={approvals}, results={results:?}, explanations={explanations:?}, execution_before_shutdown={execution_before_shutdown:?}",
            provider.assessments.load(Ordering::SeqCst),
        );
    }
    host.try_send(RuntimeCommand::Shutdown).expect("shutdown");
    tokio::time::timeout(Duration::from_secs(10), async {
        while !matches!(host.recv().await, Some(RuntimeOutput::Stopped) | None) {}
    })
    .await
    .expect("host shutdown completes");
    assert!(
        outcome.is_ok(),
        "approval flow timed out: stages={stages:?}, assessments={}, reports={reports:?}, approvals={approvals}, results={results:?}, explanations={explanations:?}, execution_before_shutdown={execution_before_shutdown:?}, execution_after_shutdown={:?}",
        provider.assessments.load(Ordering::SeqCst),
        observed.snapshot(),
    );
    // A successful run must prove that this diagnostic observer was installed.
    assert!(
        execution_before_shutdown
            .iter()
            .any(|(stage, _)| *stage == "before_tool_call")
    );
    assert_eq!(results.len(), calls, "one authoritative result per call");
    assert_eq!(approvals, calls * usize::from(!(enabled && allow)));
    if !allow {
        assert!(results[0].0, "manual Deny must reach the tool result");
        assert!(results[0].1.to_ascii_lowercase().contains("denied"));
    } else if results[0].0 {
        assert!(
            results[0].1.to_ascii_lowercase().contains("sandbox"),
            "Auto allowance must not mask an unrelated execution failure: {:?}",
            results[0]
        );
    } else {
        #[cfg(windows)]
        assert_eq!(native.stage(), "leader_exit_observed");
        let expected = workspace.0.canonicalize().expect("canonical workspace");
        // Windows canonicalize may add the extended-path prefix while shell
        // output intentionally uses the user-facing drive path.
        let expected = expected
            .to_string_lossy()
            .trim_start_matches(r"\\?\")
            .to_owned();
        assert!(
            results[0].1.contains(&expected),
            "command must execute in the assessed workspace: {:?}",
            results[0]
        );
    }
    if enabled && !allow {
        assert!(
            explanations[0].contains("Model assessment requires your decision"),
            "explanations={explanations:?}, reports={reports:?}"
        );
    }
    assert_eq!(
        provider.assessments.load(Ordering::SeqCst),
        calls * usize::from(enabled)
    );
    assert_eq!(
        provider.validated.load(Ordering::SeqCst),
        calls * usize::from(enabled),
        "review evidence assertions must run, even when panic containment falls back"
    );
    if enabled {
        assert_eq!(
            reports,
            vec![
                (
                    if allow {
                        "allow_once"
                    } else {
                        "human_required"
                    }
                    .into(),
                    "configured-model".into()
                );
                calls
            ]
        );
        if !allow {
            let payloads = provider.payloads.lock().expect("payloads");
            assert_eq!(payloads.len(), 2);
            assert!(
                payloads[0]["approval_history"]["entries"]
                    .as_array()
                    .expect("first history")
                    .is_empty()
            );
            let entries = payloads[1]["approval_history"]["entries"]
                .as_array()
                .expect("next history");
            assert_eq!(entries.len(), 1, "second identical call excludes itself");
            assert_eq!(
                entries[0]["fallback"],
                serde_json::json!(["denied", "observed_human"]),
                "real Desktop RuntimeCommand response must reach next model request"
            );
            assert_ne!(payloads[0]["request_digest"], payloads[1]["request_digest"]);
            assert!(results.iter().all(|result| result.0));
        }
    } else {
        assert!(
            reports.is_empty(),
            "disabled Auto must not invent an assessment"
        );
    }
}

#[tokio::test(flavor = "current_thread")]
async fn enabled_auto_consults_provider_reports_and_falls_back_to_human() {
    exercise_auto(true, false).await;
}

#[tokio::test(flavor = "current_thread")]
async fn disabled_auto_uses_human_approval_without_assessment() {
    exercise_auto(false, false).await;
}

#[tokio::test(flavor = "current_thread")]
async fn enabled_auto_allow_once_reports_without_manual_approval() {
    // Execution still passes through the real platform sandbox after approval;
    // this test asserts permission behavior, not host sandbox availability.
    exercise_auto(true, true).await;
}
