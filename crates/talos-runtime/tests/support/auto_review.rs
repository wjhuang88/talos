use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use serde_json::{Value, json};
use talos_core::message::{AgentEvent, Message};
use talos_core::provider::{DecisionRequestLimits, LanguageModel, ProviderResult};
use talos_core::tool::{ToolPermissionFacet, ToolResourceKind};
use talos_provider::mock::MockProvider;
use talos_runtime::{AgentTool, ToolNature, ToolResult};
use tokio::sync::mpsc;

pub(crate) struct CountingExec {
    pub(crate) executions: Arc<AtomicUsize>,
    pub(crate) gate: Option<(Arc<tokio::sync::Notify>, Arc<tokio::sync::Notify>)>,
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

#[derive(Default)]
pub(crate) struct ReplayFirstDecision(pub(crate) Mutex<Vec<String>>);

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
