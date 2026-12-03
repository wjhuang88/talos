use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use serde_json::{Value, json};

#[path = "support/auto_review.rs"]
mod fixture;
use fixture::{CountingExec, ReplayFirstDecision};
use talos_provider::mock::MockProvider;
use talos_runtime::{
    ApprovalChoice, ApprovalHandler, AutoRiskClass, PermissionMode,
    RuntimeAutoEvaluator, RuntimeBuilder, RuntimeReviewOutcome,
    collect_until_turn_completed,
};

struct DenyingHost(Arc<AtomicUsize>);

#[async_trait]
impl ApprovalHandler for DenyingHost {
    async fn request_approval(&self, _: &str, _: &Value, _: &[String]) -> ApprovalChoice {
        self.0.fetch_add(1, Ordering::SeqCst);
        ApprovalChoice::Deny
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
