use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use serde_json::{Value, json};
use talos_core::message::{AgentEvent, Message};
use talos_core::provider::{DecisionRequestLimits, LanguageModel, ProviderResult};
use talos_core::tool::{ToolPermissionFacet, ToolResourceKind};
use talos_provider::mock::MockProvider;
use talos_runtime::{
    AgentTool, ApprovalChoice, ApprovalHandler, AutoRiskClass, PermissionMode,
    RuntimeAutoEvaluator, RuntimeBuilder, RuntimeReviewOutcome, ToolNature, ToolResult,
    collect_until_turn_completed,
};
use tokio::sync::mpsc;

struct CountingExec {
    executions: Arc<AtomicUsize>,
    gate: Option<(Arc<tokio::sync::Notify>, Arc<tokio::sync::Notify>)>,
}

#[async_trait]
impl AgentTool for CountingExec {
    fn name(&self) -> &str {
        "exec"
    }

    fn description(&self) -> &str {
        "Count a simulated pwd call"
    }

    fn parameters(&self) -> Value {
        json!({"type": "object", "properties": {"command": {"type": "string"}}})
    }

    fn nature(&self) -> ToolNature {
        ToolNature::Execute
    }

    fn permission_profile(&self, _: &Value) -> Vec<ToolPermissionFacet> {
        vec![ToolPermissionFacet::with_resource(
            ToolNature::Execute,
            "pwd",
            ToolResourceKind::Command,
        )]
    }

    async fn execute(&self, _: Value) -> ToolResult {
        let previous = self.executions.fetch_add(1, Ordering::SeqCst);
        if previous == 0
            && let Some((entered, release)) = &self.gate
        {
            entered.notify_one();
            release.notified().await;
        }
        ToolResult::success("simulated workspace")
    }
}

struct DenyingHost(Arc<AtomicUsize>);

#[async_trait]
impl ApprovalHandler for DenyingHost {
    async fn request_approval(&self, _: &str, _: &Value, _: &[String]) -> ApprovalChoice {
        self.0.fetch_add(1, Ordering::SeqCst);
        ApprovalChoice::Deny
    }
}

#[derive(Default)]
struct ReplayFirstDecision(Mutex<Vec<String>>);

#[async_trait]
impl LanguageModel for ReplayFirstDecision {
    async fn stream(&self, _: &[Message]) -> ProviderResult<mpsc::Receiver<AgentEvent>> {
        panic!("assessment must use the isolated decision entry point")
    }

    async fn stream_decision(
        &self,
        messages: &[Message],
        limits: DecisionRequestLimits,
    ) -> ProviderResult<mpsc::Receiver<AgentEvent>> {
        assert_eq!(limits.max_retries, 0);
        let [Message::System { .. }, Message::User { content }] = messages else {
            panic!("unexpected assessment messages");
        };
        let (_, body) = content.split_once('\n').expect("assessment payload");
        let payload: Value = serde_json::from_str(body).expect("valid JSON");
        let digest = payload["request_digest"].as_str().expect("request digest");
        let response = {
            let mut seen = self.0.lock().expect("observed digests");
            seen.push(digest.to_owned());
            json!({
                "schema_version": 1,
                "request_digest": seen[0],
                "decision": "allow_once",
                "reason_code": "bounded_read_only_command",
                "confidence": "high",
                "effect": "read_only"
            })
        };
        MockProvider::new()
            .with_response(response.to_string())
            .stream(messages)
            .await
    }
}

#[tokio::test]
async fn valid_auto_response_executes_once_and_replay_falls_back() {
    exercise_two_calls(false).await;
}

#[tokio::test]
async fn disabling_after_admission_allows_only_the_started_call() {
    exercise_two_calls(true).await;
}

async fn exercise_two_calls(disable_after_admission: bool) {
    let workspace = tempfile::tempdir().expect("workspace");
    let provider = MockProvider::new()
        .with_tool_call("exec", json!({"command": "pwd"}))
        .with_response("first done")
        .with_tool_call("exec", json!({"command": "pwd"}))
        .with_response("done");
    let model = Arc::new(ReplayFirstDecision::default());
    let executions = Arc::new(AtomicUsize::new(0));
    let prompts = Arc::new(AtomicUsize::new(0));
    let events = Arc::new(Mutex::new(Vec::new()));
    let captured = events.clone();
    let entered = Arc::new(tokio::sync::Notify::new());
    let release = Arc::new(tokio::sync::Notify::new());
    let mut runtime = RuntimeBuilder::new()
        .workspace_root(workspace.path())
        .provider(Arc::new(provider))
        .permission_mode(PermissionMode::Interactive)
        .approval_handler(Arc::new(DenyingHost(prompts.clone())))
        .tool(Arc::new(CountingExec {
            executions: executions.clone(),
            gate: disable_after_admission.then(|| (entered.clone(), release.clone())),
        }))
        .auto_assistance(true)
        .auto_evaluator(RuntimeAutoEvaluator {
            model: model.clone(),
            timeout: Duration::from_secs(5),
            max_assessments: 2,
            allowed_risks: vec![AutoRiskClass::BoundedReadOnlyCommand],
        })
        .expect("valid settings")
        .review_sink(Arc::new(move |event| {
            captured.lock().expect("event sink").push(event);
        }))
        .build()
        .expect("runtime");
    for turn in 0..2 {
        runtime
            .submit("report the directory")
            .await
            .expect("submit");
        if turn == 0 && disable_after_admission {
            tokio::time::timeout(Duration::from_secs(5), entered.notified())
                .await
                .expect("first call admitted");
            runtime.set_auto_enabled(false).expect("disable Auto");
            release.notify_one();
        }
        collect_until_turn_completed(&mut runtime)
            .await
            .expect("turn");
        assert_eq!(executions.load(Ordering::SeqCst), 1);
        assert_eq!(prompts.load(Ordering::SeqCst), turn);
    }
    runtime.shutdown().await.expect("shutdown");

    assert_eq!(executions.load(Ordering::SeqCst), 1);
    assert_eq!(prompts.load(Ordering::SeqCst), 1);
    let digests = model.0.lock().expect("assessments");
    if disable_after_admission {
        assert_eq!(digests.len(), 1);
    } else {
        assert_eq!(digests.len(), 2);
        assert_ne!(digests[0], digests[1]);
    }
    let events = events.lock().expect("review events");
    assert_eq!(events.len(), 3);
    assert_eq!(events[0].outcome, RuntimeReviewOutcome::AutoApproveOnce);
    assert_eq!(events[1].outcome, RuntimeReviewOutcome::FallbackToHost);
    assert_eq!(events[2].outcome, RuntimeReviewOutcome::Denied);
    assert_eq!(events[0].session_id, events[2].session_id);
    assert_eq!(events[1].call_id_digest, events[2].call_id_digest);
}
