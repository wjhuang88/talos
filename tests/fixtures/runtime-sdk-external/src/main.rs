use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use anyhow::Result;
use async_trait::async_trait;
use serde_json::Value;
mod api_surface;
mod automation;
#[cfg(feature = "local-storage")]
mod local_storage;
mod network;
#[cfg(feature = "notebook")]
mod notebook;
mod provider;
mod safety;
mod tool_recovery;
use provider::FixtureProvider as MockProvider;
use talos_runtime::{
    AgentTool, ApprovalChoice, ApprovalHandler, LanguageModel, PermissionDecision, PermissionRule,
    RuntimeBuilder, RuntimeError, RuntimeTurnCompletionStatus, SandboxFallbackPolicy,
    SessionManager, ShutdownOptions, ToolNature, ToolProtocol, ToolResult,
    collect_until_turn_completed, create_sandbox,
};

#[derive(Default)]
struct ReadOnlyGreeting {
    calls: AtomicUsize,
}

#[async_trait]
impl AgentTool for ReadOnlyGreeting {
    fn name(&self) -> &str {
        "fixture_greeting"
    }

    fn description(&self) -> &str {
        "Returns a deterministic greeting for fixture validation"
    }

    fn parameters(&self) -> Value {
        serde_json::json!({"type": "object", "properties": {}})
    }

    async fn execute(&self, _input: Value) -> ToolResult {
        self.calls.fetch_add(1, Ordering::Relaxed);
        ToolResult::success("hello from the external fixture")
    }

    fn is_read_only(&self) -> bool {
        true
    }

    fn nature(&self) -> ToolNature {
        ToolNature::Read
    }
}

struct DenyApproval;

#[async_trait]
impl ApprovalHandler for DenyApproval {
    async fn request_approval(
        &self,
        _tool_name: &str,
        _arguments: &Value,
        _summary_fields: &[String],
    ) -> ApprovalChoice {
        ApprovalChoice::Deny
    }
}

fn provider(response: &str) -> Arc<dyn LanguageModel> {
    Arc::new(MockProvider::new().with_response(response))
}

fn classify_runtime_error(error: &RuntimeError) -> &'static str {
    match error {
        RuntimeError::RuntimeClosing => "closing",
        RuntimeError::ShutdownIncomplete { .. } => "shutdown_incomplete",
        _ => "other_runtime_error",
    }
}

async fn run_minimal_runtime() -> Result<()> {
    verify_compact_outcome_contract()?;
    verify_automatic_compact_contract()?;
    let mut runtime = RuntimeBuilder::new()
        .provider(Arc::new(
            MockProvider::new()
                .with_tool_call("fixture_greeting", serde_json::json!({}))
                .with_response("fixture turn completed"),
        ))
        .workspace_root(".")
        .tool(Arc::new(ReadOnlyGreeting::default()))
        .approval_handler(Arc::new(DenyApproval))
        .sandbox(create_sandbox())
        .permission_rule(PermissionRule::new_nature(
            ToolNature::Read,
            None,
            None,
            PermissionDecision::Allow,
        ))
        .build()?;

    runtime.compact(1).await?;
    loop {
        let event = tokio::time::timeout(Duration::from_secs(5), runtime.next_event())
            .await?.ok_or_else(|| anyhow::anyhow!("runtime ended during compact"))?;
        match event {
            talos_runtime::SessionEvent::CompactStatus {
                operation_id: 1,
                state: talos_runtime::CompactState::Completed { outcome, replayed: false }, ..
            } => {
                assert!(matches!(outcome, talos_runtime::CompactOutcome::NotEligible { .. }));
                break;
            }
            talos_runtime::SessionEvent::TurnEvent { .. } => panic!("compact created a transcript turn"),
            _ => {},
        }
    }
    runtime.submit("run the fixture greeting").await?;
    let status = collect_until_turn_completed(&mut runtime)
        .await
        .ok_or_else(|| anyhow::anyhow!("fixture runtime ended before completion"))?;
    assert!(matches!(
        status,
        RuntimeTurnCompletionStatus::Success { .. }
    ));
    let report = runtime
        .shutdown_controller()
        .shutdown(ShutdownOptions::interrupt(Duration::from_secs(1))?)
        .await?;
    assert!(report.is_complete());
    assert_eq!(report.finalizers().len(), 2);
    let finalizer_ids: Vec<_> = report
        .finalizers()
        .iter()
        .map(|finalizer| finalizer.identifier().as_str())
        .collect();
    assert!(finalizer_ids.contains(&"sandbox_commands"));
    assert!(finalizer_ids.contains(&"background_jobs"));
    assert_eq!(
        classify_runtime_error(&RuntimeError::RuntimeClosing),
        "closing"
    );
    runtime.shutdown().await?;
    Ok(())
}

// Exhaustive downstream matching deliberately fails compilation when the public
// outcome contract changes. JSON round trips cover the external event boundary.
fn verify_compact_outcome_contract() -> Result<()> {
    use talos_runtime::{CompactFailureReason, CompactOutcome};
    fn estimate(outcome: CompactOutcome) -> Option<u32> {
        match outcome {
            CompactOutcome::Applied { before, .. }
            | CompactOutcome::NotEligible { before }
            | CompactOutcome::CancelledWithEstimate { before } => Some(before),
            CompactOutcome::FailedWithEstimate { before, reason } => {
                match reason {
                    CompactFailureReason::Preparation
                    | CompactFailureReason::Provider
                    | CompactFailureReason::Timeout
                    | CompactFailureReason::CommitRejected => {}
                }
                Some(before)
            }
            CompactOutcome::Failed | CompactOutcome::Cancelled => None,
        }
    }
    for (outcome, expected) in [
        (CompactOutcome::Applied { before: 100, after: 50 }, Some(100)),
        (CompactOutcome::NotEligible { before: 10 }, Some(10)),
        (CompactOutcome::Failed, None),
        (CompactOutcome::Cancelled, None),
        (CompactOutcome::CancelledWithEstimate { before: 80 }, Some(80)),
    ].into_iter().chain([
        CompactFailureReason::Preparation,
        CompactFailureReason::Provider,
        CompactFailureReason::Timeout,
        CompactFailureReason::CommitRejected,
    ].into_iter().map(|reason| (
        CompactOutcome::FailedWithEstimate { before: 90, reason }, Some(90),
    ))) {
        let encoded = serde_json::to_value(outcome)?;
        let decoded: CompactOutcome = serde_json::from_value(encoded)?;
        assert_eq!(decoded, outcome);
        assert_eq!(estimate(decoded), expected);
    }
    Ok(())
}

fn verify_automatic_compact_contract() -> Result<()> {
    use talos_runtime::{
        AutomaticCompactFailure as Failure, AutomaticCompactSkipReason as Reason,
        AutomaticCompactState as State, SessionEvent,
    };
    fn before(state: State) -> u32 {
        match state {
            State::Started { before }
            | State::Applied { before, .. }
            | State::SkippedSourceUnavailable { before }
            | State::Cancelled { before } => before,
            State::Failed { before, reason } => {
                match reason {
                    Failure::Provider | Failure::Preparation | Failure::CommitRejected => {}
                }
                before
            }
        }
    }
    let legacy: State = serde_json::from_value(serde_json::json!({
        "status": "skipped_source_unavailable", "before": 95
    }))?;
    assert_eq!(before(legacy), 95);
    for reason in [
        Reason::NoEligibleRange,
        Reason::RequiredContentTooLarge,
        Reason::RetrySuppressed,
    ] {
        let event = SessionEvent::AutomaticCompactSkipped {
            session_id: "fixture".into(),
            session_generation: 2,
            before: 105,
            limit: 100,
            reason,
        };
        let encoded = serde_json::to_value(event)?;
        assert_eq!(encoded["type"], "automatic_compact_skipped");
        assert!(matches!(serde_json::from_value::<SessionEvent>(encoded)?,
            SessionEvent::AutomaticCompactSkipped {
                before: 105, limit: 100, reason: decoded, session_generation: 2, ..
            } if decoded == reason));
    }
    Ok(())
}

async fn run_durable_session() -> Result<()> {
    struct RecoveredContextProvider(MockProvider);
    #[async_trait]
    impl LanguageModel for RecoveredContextProvider {
        async fn stream(
            &self,
            messages: &[talos_runtime::Message],
        ) -> talos_runtime::ProviderResult<talos_runtime::Receiver<talos_runtime::AgentEvent>> {
            use talos_runtime::Message;
            let original_user = messages.iter().position(|m| matches!(m,
                Message::User { content } if content == "persist this fixture turn"))
                .expect("original user turn reaches reopened provider");
            let original_answer = messages.iter().position(|m| matches!(m,
                Message::Assistant { content, .. } if content == "durable fixture turn"))
                .expect("original assistant answer reaches reopened provider");
            let continuation = messages.iter().position(|m| matches!(m,
                Message::User { content } if content == "continue after reopen"))
                .expect("new continuation reaches provider");
            assert!(original_user < original_answer && original_answer < continuation);
            assert_eq!(messages.iter().filter(|m| matches!(m,
                Message::User { content } if content == "persist this fixture turn")).count(), 1);
            self.0.stream(messages).await
        }
    }
    let directory = tempfile::tempdir()?;
    let manager = SessionManager::with_dir(directory.path().to_path_buf());
    let session = manager.create_or_open_session("fixture:durable")?;
    let greeting = Arc::new(ReadOnlyGreeting::default());
    let mut runtime = RuntimeBuilder::new()
        .provider(Arc::new(MockProvider::new()
            .with_tool_call("fixture_greeting", serde_json::json!({}))
            .with_response("durable fixture turn")))
        .tool(greeting.clone())
        .permission_rule(PermissionRule::new_nature(
            ToolNature::Read, None, None, PermissionDecision::Allow,
        ))
        .durable_session(session)
        .build_async()
        .await?;
    use talos_runtime::{
        PendingSubmissionState, StructuredSubmission, SubmissionItem, SubmissionKind,
        SubmissionReceiptDisposition, SubmissionRejectionReason, SubmissionSource,
    };

    let batch = StructuredSubmission {
        id: "external-sdk-durable-turn".into(),
        sender_generation: runtime.session_generation(),
        source: SubmissionSource::User,
        items: vec![SubmissionItem {
            id: "external-sdk-durable-item".into(),
            enqueue_sequence: 1,
            kind: SubmissionKind::UserTurn,
            text: "persist this fixture turn".into(),
            attachments: vec![],
        }],
    };
    // Discard the acknowledgement as a host with uncertain delivery would.
    drop(runtime.submit_structured_tracked(batch.clone()).await?);
    let status = collect_until_turn_completed(&mut runtime)
        .await
        .ok_or_else(|| anyhow::anyhow!("durable fixture ended before completion"))?;
    assert!(matches!(
        status,
        RuntimeTurnCompletionStatus::Success { .. }
    ));
    let settled = runtime.reconcile_structured_tracked(batch.clone()).await?;
    assert!(matches!(
        settled.disposition,
        SubmissionReceiptDisposition::AlreadyAccepted { state: PendingSubmissionState::Committed, .. }
    ));
    let retry = runtime.submit_structured_tracked(batch.clone()).await?;
    assert_eq!(retry.receipt_id, settled.receipt_id);
    assert_eq!(retry.disposition, settled.disposition);
    let mut conflict = batch.clone();
    conflict.items[0].text.push_str(" changed");
    assert_eq!(
        runtime.submit_structured_tracked(conflict).await?.disposition,
        SubmissionReceiptDisposition::Rejected { reason: SubmissionRejectionReason::IdentityConflict }
    );
    runtime.shutdown().await?;
    let reopened = manager.create_or_open_session("fixture:durable")?;
    let messages = reopened.read_messages()?;
    assert!(serde_json::to_string(&messages)?.contains("durable fixture turn"));
    let mut resumed = RuntimeBuilder::new()
        .provider(Arc::new(RecoveredContextProvider(MockProvider::new().with_response("resumed durable fixture"))))
        .tool(greeting.clone())
        .durable_session(reopened)
        .build_async()
        .await?;
    let replay = resumed.submit_structured_tracked(batch.clone()).await?;
    assert_eq!(replay.receipt_id, settled.receipt_id);
    assert_eq!(replay.disposition, settled.disposition);
    resumed.submit("continue after reopen").await?;
    let status = collect_until_turn_completed(&mut resumed)
        .await
        .ok_or_else(|| anyhow::anyhow!("reopened fixture ended before completion"))?;
    assert!(matches!(
        status,
        RuntimeTurnCompletionStatus::Success { .. }
    ));
    resumed.shutdown().await?;
    assert_eq!(greeting.calls.load(Ordering::Relaxed), 1);
    let recovered = manager
        .create_or_open_session("fixture:durable")?
        .read_messages()?;
    use talos_runtime::Message;
    assert_eq!(recovered.iter().filter(|message| matches!(message,
        Message::User { content } if content == "persist this fixture turn")).count(), 1);
    assert_eq!(recovered.iter().filter(|message| matches!(message,
        Message::Tool { result } if result.tool_use_id == "fixture-call")).count(), 1);
    assert!(recovered.iter().any(|message| matches!(message,
        Message::Assistant { content, .. } if content == "resumed durable fixture")));
    Ok(())
}

#[cfg(feature = "coding")]
async fn run_coding_preset() -> Result<()> {
    let directory = tempfile::tempdir()?;
    std::fs::write(directory.path().join("note.txt"), "sdk-coding-sentinel")?;
    let mut runtime = RuntimeBuilder::new()
        .workspace_root(directory.path())
        .coding_preset()
        .provider(Arc::new(
            MockProvider::new()
                .with_tool_call("read", serde_json::json!({"path":"note.txt"}))
                .with_response("coding done"),
        ))
        .build()?;
    runtime.submit("read the fixture file").await?;
    let status = collect_until_turn_completed(&mut runtime)
        .await
        .ok_or_else(|| anyhow::anyhow!("coding fixture ended early"))?;
    match status {
        RuntimeTurnCompletionStatus::Success { new_messages, .. } => {
            assert!(serde_json::to_string(&new_messages)?.contains("sdk-coding-sentinel"));
        }
        other => anyhow::bail!("coding fixture failed: {other:?}"),
    }
    runtime.shutdown().await?;
    Ok(())
}

fn validate_fallback_policies() {
    for policy in [
        SandboxFallbackPolicy::Deny,
        SandboxFallbackPolicy::Ask,
        SandboxFallbackPolicy::AllowUnsandboxed,
    ] {
        let builder = RuntimeBuilder::new()
            .provider(provider("fallback policy fixture"))
            .sandbox_fallback_policy(policy);
        #[cfg(feature = "coding")]
        let builder = builder.coding_preset();
        builder.build().expect("policy-only runtime should build");
    }
}

#[cfg(feature = "bundle-discovery")]
fn verify_local_discovery() -> Result<()> {
    use talos_runtime::bundle_discovery::{Evidence, Source, inspect};
    assert_eq!(inspect(None, None, || panic!("disabled")), None);
    let home = tempfile::tempdir()?;
    let root = home.path().canonicalize()?.join("absent");
    let report = inspect(Some(&root), None, || false).expect("enabled");
    assert!(report.managed_only && report.issues.is_empty());
    assert_eq!(report.rows.len(), 2);
    assert!(
        report
            .rows
            .iter()
            .all(|row| row.evidence == Evidence::Missing && row.loaded.is_none())
    );
    let session = [Source::BuiltIn("fixture".to_owned())];
    let report = inspect(Some(&root), Some(&session), || false).expect("session");
    assert!(
        report
            .rows
            .iter()
            .any(|row| row.component_id.as_deref() == Some("fixture") && row.loaded == Some(true))
    );
    assert!(!root.exists());
    Ok(())
}

#[cfg(feature = "managed-languages")]
async fn check_language_opt_in() -> Result<()> {
    use talos_runtime::managed_languages::{AdmissionError, CancellationToken, Language, preview};
    let private = tempfile::tempdir()?;
    let store = private.path().canonicalize()?.join("absent");
    let token = CancellationToken::new();
    let runtime = RuntimeBuilder::new()
        .provider(provider("unused"))
        .coding_preset()
        .build_async()
        .await?;
    assert!(runtime.managed_languages().is_empty());
    runtime.shutdown().await?;
    let rejected = RuntimeBuilder::new()
        .provider(provider("unused"))
        .shared_tools()
        .build_with_languages(store.clone(), Vec::new(), token.clone())
        .await;
    assert!(matches!(
        rejected,
        Err(RuntimeError::LanguageAdmission(AdmissionError::Choice))
    ));
    assert!(matches!(
        preview(store.clone(), Language::Rust, token.clone()).await,
        Err(RuntimeError::LanguageAdmission(AdmissionError::Store))
    ));
    token.cancel();
    assert!(matches!(
        preview(store.clone(), Language::Python, token).await,
        Err(RuntimeError::StartupCancelled)
    ));
    assert!(!store.exists());
    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
    match std::env::args().nth(1).as_deref() {
        Some("--automation-trace") => return automation::verify().await,
        Some("--trace-writer") => return automation::child(true).await,
        Some("--trace-reader") => return automation::child(false).await,
        _ => {}
    }
    #[cfg(feature = "managed-languages")]
    check_language_opt_in().await?;
    #[cfg(feature = "bundle-discovery")]
    verify_local_discovery()?;
    tokio::time::timeout(Duration::from_secs(30), run()).await??;
    Ok(())
}

async fn run() -> Result<()> {
    automation::verify().await?;
    api_surface::verify();
    verify_legacy_content_surface();
    verify_ephemeral_default_refusal().await?;
    verify_browser_is_opt_in().await?;
    run_minimal_runtime().await?;
    tool_recovery::verify().await?;
    network::verify().await?;
    run_durable_session().await?;
    #[cfg(feature = "local-storage")]
    local_storage::verify().await?;
    #[cfg(feature = "notebook")]
    notebook::verify().await?;
    #[cfg(feature = "coding")]
    run_coding_preset().await?;
    validate_fallback_policies();
    safety::run().await?;
    println!("talos-runtime external fixture passed");
    Ok(())
}

struct InventoryProvider(MockProvider);

#[async_trait]
impl LanguageModel for InventoryProvider {
    async fn stream(
        &self,
        messages: &[talos_runtime::Message],
    ) -> talos_runtime::ProviderResult<talos_runtime::Receiver<talos_runtime::AgentEvent>> {
        self.0.stream(messages).await
    }

    async fn stream_with_tools(
        &self,
        messages: &[talos_runtime::Message],
        tools: &[talos_runtime::ToolDefinition],
    ) -> talos_runtime::ProviderResult<talos_runtime::Receiver<talos_runtime::AgentEvent>> {
        assert!(!tools.iter().any(|tool| tool.name == "browser"));
        self.0.stream(messages).await
    }
}

async fn verify_browser_is_opt_in() -> Result<()> {
    let builder = RuntimeBuilder::new().provider(Arc::new(InventoryProvider(
        MockProvider::new().with_response("default inventory excludes browser"),
    )));
    #[cfg(feature = "coding")]
    let builder = builder.coding_preset();
    let mut runtime = builder.build()?;
    runtime.submit("inventory probe").await?;
    assert!(matches!(
        collect_until_turn_completed(&mut runtime).await,
        Some(RuntimeTurnCompletionStatus::Success { .. })
    ));
    runtime.shutdown().await?;
    Ok(())
}

fn verify_legacy_content_surface() {
    // Downstream exhaustive matches and struct literals must remain source-compatible.
    let part = talos_runtime::ContentPart::Text {
        text: "legacy".into(),
    };
    let text = match part {
        talos_runtime::ContentPart::Text { text } => text,
        talos_runtime::ContentPart::Image {
            path,
            mime,
            byte_count,
            content_digest,
        } => {
            format!("{path:?}{mime}{byte_count}{content_digest:?}")
        }
    };
    let output = talos_runtime::ToolExecutionOutput {
        result: ToolResult::success(text),
        next_provider_parts: vec![],
    };
    let prepared: talos_runtime::PreparedExecutionOutput = output.into();
    assert!(prepared.images.is_empty());
}

async fn verify_ephemeral_default_refusal() -> Result<()> {
    let provider = MockProvider::new().with_response("not consumed by refusal");
    let image = talos_runtime::EphemeralImage::png(
        vec![137, 80, 78, 71, 13, 10, 26, 10],
        std::time::Instant::now() + Duration::from_secs(10),
    )
    .expect("valid carrier header");
    let (progress, _) = tokio::sync::mpsc::unbounded_channel();
    assert!(
        provider
            .stream_with_ephemeral_images(
                &[],
                &[],
                ToolProtocol::Native,
                progress,
                &[],
                vec![image],
            )
            .await
            .is_err()
    );
    // The legacy provider queue remains untouched: refusal happened before dispatch.
    assert!(provider.stream(&[]).await.is_ok());
    Ok(())
}
