//! ADR-132. Live command output is owned by one turn, including cancellation.
use std::cell::RefCell;
use std::collections::VecDeque;

use async_trait::async_trait;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;
use talos_core::message::ToolCall;
use talos_core::tool::{
    AgentTool, ToolContribution, ToolContributionSource, ToolFamily, ToolRegistry, ToolResult,
    ToolResultProjection,
};

pub(crate) const NAME: &str = "read_command_output";
const MAX_BYTES: usize = 4 * 1024 * 1024;
const MAX_ENTRIES: usize = 8;
const UNAVAILABLE: &str = "Command output unavailable (expired, evicted or not saved). Do not rerun the command to retrieve output.";
const PRIVATE_PAGE: &str = "[Transient command output page omitted from history]";

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Page {
    /// Use the output reference returned by this turn's command preview.
    output: String,
    /// Byte offset in the retained UTF-8 text, initially zero.
    offset: usize,
}

struct Entry {
    id: String,
    source: ToolCall,
    text: String,
    bytes: usize,
}

#[derive(Default)]
pub(crate) struct Cache {
    entries: VecDeque<Entry>,
    used: usize,
    completed: Vec<([u8; 32], Vec<talos_sandbox::CommandStep>)>,
}

tokio::task_local! {
    pub(crate) static OUTPUTS: RefCell<Cache>;
}

pub(crate) fn command(name: &str) -> bool {
    matches!(name, "exec" | "bash" | "powershell")
}

pub(crate) fn register(tools: &mut ToolRegistry) {
    if ["exec", "bash", "powershell"]
        .iter()
        .any(|name| tools.is_builtin_instance(name))
        && tools.get(NAME).is_none()
    {
        // A conflicting registration never becomes a trusted output reader.
        let _ = tools.register_builtin_contributions([ToolContribution::new(
            ToolContributionSource::new("talos-agent:command-output"),
            std::sync::Arc::new(Reader),
        )]);
    }
}

impl Cache {
    fn retain(&mut self, source: &ToolCall, text: &str) -> Option<String> {
        let mut source = source.clone();
        source.input =
            crate::permission_pipeline::normalize_permission_input(&source.name, source.input);
        let bytes = text
            .len()
            .checked_add(serde_json::to_vec(&source).ok()?.len())?;
        if bytes > MAX_BYTES {
            return None;
        }
        while self.entries.len() >= MAX_ENTRIES || self.used + bytes > MAX_BYTES {
            self.used -= self.entries.pop_front()?.bytes;
        }
        let id = format!("output_{}", uuid::Uuid::new_v4().simple());
        self.entries.push_back(Entry {
            id: id.clone(),
            source,
            text: text.into(),
            bytes,
        });
        self.used += bytes;
        Some(id)
    }

    fn page(&self, input: &Value, limit: usize) -> Result<String, &'static str> {
        let page = parse(input)?;
        let entry = self
            .entries
            .iter()
            .find(|e| e.id == page.output)
            .ok_or(UNAVAILABLE)?;
        let text = &entry.text;
        if page.offset >= text.len() || !text.is_char_boundary(page.offset) {
            return Err("Invalid UTF-8 byte offset in retained command output.");
        }
        let start = page.offset;
        let end = text.floor_char_boundary(
            start
                .saturating_add(limit.saturating_sub(256))
                .min(text.len()),
        );
        if end <= start {
            return Err("Command output page budget too small.");
        }
        let mut result = format!(
            "[Retained UTF-8 bytes {start}..{end} of {}]\n{}",
            text.len(),
            &text[start..end]
        );
        if end < text.len() {
            result.push_str(&hint(&entry.id, end));
        }
        Ok(result)
    }
}

fn parse(input: &Value) -> Result<Page, &'static str> {
    serde_json::from_value(input.clone())
        .map_err(|_| "Expected an output reference and a byte offset.")
}

fn fingerprint(call: &ToolCall, result: &ToolResult) -> Option<[u8; 32]> {
    use sha2::{Digest, Sha256};
    let mut hash = Sha256::new();
    hash.update(serde_json::to_vec(call).ok()?);
    hash.update([u8::from(result.is_error)]);
    hash.update(result.content.as_bytes());
    Some(hash.finalize().into())
}

// Retain only after both result hooks. Failure paths before actual execution
// and hooks replacing a command never receive a matching proof.
pub(crate) fn completed(
    call: &ToolCall,
    result: &ToolResult,
    steps: Vec<talos_sandbox::CommandStep>,
) {
    if let Some(proof) = fingerprint(call, result) {
        let _ = OUTPUTS.try_with(|outputs| outputs.borrow_mut().completed.push((proof, steps)));
    }
}

pub(crate) fn consume(
    call: &ToolCall,
    result: &ToolResult,
) -> Option<Vec<talos_sandbox::CommandStep>> {
    OUTPUTS
        .try_with(|outputs| {
            let mut outputs = outputs.borrow_mut();
            let proof = fingerprint(call, result)?;
            let i = outputs
                .completed
                .iter()
                .position(|(key, _)| *key == proof)?;
            Some(outputs.completed.swap_remove(i).1)
        })
        .ok()
        .flatten()
}

pub(crate) fn retain(source: &ToolCall, text: &str) -> Option<String> {
    OUTPUTS
        .try_with(|outputs| outputs.borrow_mut().retain(source, text))
        .ok()
        .flatten()
}

pub(crate) fn source(input: &Value) -> Result<ToolCall, &'static str> {
    let page = parse(input)?;
    OUTPUTS
        .try_with(|outputs| {
            outputs
                .borrow()
                .entries
                .iter()
                .find(|e| e.id == page.output)
                .map(|e| e.source.clone())
        })
        .ok()
        .flatten()
        .ok_or(UNAVAILABLE)
}

pub(crate) fn read(input: &Value, limit: usize) -> ToolResult {
    match OUTPUTS
        .try_with(|outputs| outputs.borrow().page(input, limit))
        .unwrap_or(Err(UNAVAILABLE))
    {
        Ok(text) => ToolResult::success(text),
        Err(error) => ToolResult::error(error),
    }
}

pub(crate) fn hint(id: &str, offset: usize) -> String {
    let args = serde_json::json!({"output": id, "offset": offset});
    format!("\n[This turn only: {NAME} {args}]")
}

struct Reader;

#[async_trait]
impl AgentTool for Reader {
    fn name(&self) -> &str {
        NAME
    }
    fn description(&self) -> &str {
        "Read a page of retained command text from this turn after another permission check. Follow the returned byte offset. Never executes commands. Bytes lost during capture cannot be recovered."
    }
    fn parameters(&self) -> Value {
        talos_core::tool_parameters!(Page)
    }
    fn is_read_only(&self) -> bool {
        true
    }
    fn is_always_on(&self) -> bool {
        true
    }
    fn family(&self) -> ToolFamily {
        ToolFamily::Shell
    }
    fn project_input(&self, input: &Value) -> Value {
        serde_json::json!({"offset":input["offset"]})
    }
    fn project_result(&self, result: &ToolResult) -> ToolResultProjection {
        if result.is_error {
            return ToolResultProjection::shared(result.content.clone());
        }
        ToolResultProjection {
            model_content: result.content.clone(),
            display_content: PRIVATE_PAGE.into(),
            persistence_content: PRIVATE_PAGE.into(),
        }
    }
    async fn execute(&self, _: Value) -> ToolResult {
        ToolResult::error("Command output requires an authorized Agent turn.")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn call() -> ToolCall {
        ToolCall {
            id: "run".into(),
            name: "exec".into(),
            input: json!({"command":" echo "}),
        }
    }

    #[tokio::test]
    async fn pages_reassemble_with_no_cross_turn_access_or_persistent_reference() {
        let original = "😄中abc".repeat(1947);
        let first = OUTPUTS
            .scope(Default::default(), async {
                let id = retain(&call(), &original).expect("save");
                let first = json!({"output":id, "offset":0});
                assert_eq!(source(&first).expect("source").input["command"], "echo");
                assert!(read(&json!({"output":id,"offset":1}), 4000).is_error);
                assert!(read(&json!({"output":id,"offset":original.len()}), 4000).is_error);
                assert!(read(&json!({"output":id,"offset":0,"command":"other"}), 4000).is_error);
                assert!(Reader.execute(first.clone()).await.is_error);
                let mut recovered = String::new();
                let mut input = first.clone();
                loop {
                    let result = read(&input, 4000);
                    assert!(!result.is_error);
                    assert!(result.content.len() <= 4000);
                    assert!(!Reader.project_input(&input).to_string().contains(&id));
                    assert_eq!(
                        Reader.project_result(&result).persistence_content,
                        PRIVATE_PAGE
                    );
                    assert!(Reader.recovery_projection(&result).is_none());
                    let body = result.content.split_once('\n').expect("header").1;
                    let Some((text, next)) =
                        body.rsplit_once("\n[This turn only: read_command_output ")
                    else {
                        recovered.push_str(body);
                        break;
                    };
                    recovered.push_str(text);
                    input = serde_json::from_str(next.strip_suffix(']').expect("footer"))
                        .expect("page");
                    assert_eq!(input["offset"], recovered.len());
                }
                assert_eq!(recovered, original);
                OUTPUTS
                    .scope(Default::default(), async {
                        assert!(source(&first).is_err());
                    })
                    .await;
                assert!(source(&first).is_ok());
                first
            })
            .await;
        assert!(source(&first).is_err());
        OUTPUTS
            .scope(Default::default(), async {
                assert!(read(&first, 4000).is_error);
            })
            .await;
    }

    #[tokio::test]
    async fn cancellation_discards_the_output_scope() {
        let (tx, rx) = tokio::sync::oneshot::channel();
        let task = tokio::spawn(OUTPUTS.scope(Default::default(), async move {
            let id = retain(&call(), "private").expect("retained");
            tx.send(json!({"output":id,"offset":0})).expect("send");
            std::future::pending::<()>().await;
        }));
        let request = rx.await.expect("saved");
        task.abort();
        assert!(task.await.expect_err("cancelled").is_cancelled());
        OUTPUTS
            .scope(Default::default(), async {
                assert_eq!(read(&request, 4000).content, UNAVAILABLE);
                assert_eq!(
                    read(&json!({"output":"unknown","offset":0}), 4000).content,
                    UNAVAILABLE
                );
            })
            .await;
    }

    #[test]
    fn retention_rejects_oversize_and_evicts_oldest_on_both_limits() {
        let mut cache = Cache::default();
        let first = cache.retain(&call(), "first").expect("first");
        for _ in 0..MAX_ENTRIES {
            cache.retain(&call(), "small").expect("small");
        }
        assert_eq!(cache.entries.len(), MAX_ENTRIES);
        assert!(cache.entries.iter().all(|e| e.id != first));
        assert!(cache.retain(&call(), &"x".repeat(MAX_BYTES)).is_none());
        let large = "x".repeat(MAX_BYTES / 2);
        cache.retain(&call(), &large).expect("large");
        cache.retain(&call(), &large).expect("second large");
        assert_eq!(cache.entries.len(), 1);
        assert!(cache.used <= MAX_BYTES);
    }

    #[tokio::test]
    async fn modified_call_or_result_does_not_match_execution() {
        OUTPUTS
            .scope(Default::default(), async {
                let original = ToolResult::success("retained");
                completed(&call(), &original, vec![]);
                let mut other = call();
                other.input = json!({"command":"test"});
                assert!(consume(&other, &original).is_none());
                assert!(consume(&call(), &ToolResult::success("changed")).is_none());
                assert!(consume(&call(), &ToolResult::error("retained")).is_none());
                assert!(consume(&call(), &original).is_some());
                assert!(consume(&call(), &original).is_none());
            })
            .await;
    }
}

#[cfg(all(test, unix))]
mod runtime_tests {
    use super::*;
    use crate::Agent;
    use serde_json::json;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use talos_core::message::{AgentEvent, Message, StopReason, Usage};
    use talos_core::provider::{LanguageModel, ProviderResult, ToolDefinition};
    use talos_permission::{
        InteractionCapability, PermissionContext, PermissionDecision, PermissionEngine,
        PermissionMode, PermissionRule, PermissionSessionState,
    };
    use tokio::sync::mpsc;

    use talos_plugin::{
        HookContext, HookEvent, HookEventKind, HookHandler, HookRegistry, HookResult,
    };

    #[derive(Clone, Copy)]
    enum Scenario {
        Revoke(&'static str),
        RewriteBatch,
        RenameObservation,
    }

    struct Rewrite(Scenario);

    #[async_trait]
    impl HookHandler for Rewrite {
        fn name(&self) -> &str {
            "page-rewrite"
        }
        fn subscribed(&self) -> &'static [HookEventKind] {
            &[
                HookEventKind::BeforeToolBatch,
                HookEventKind::OnToolResultObserved,
            ]
        }
        async fn on_event(&self, _: &HookContext, event: &mut HookEvent<'_>) -> HookResult {
            match (self.0, event) {
                (Scenario::RewriteBatch, HookEvent::BeforeToolBatch { calls })
                    if calls.first().is_some_and(|call| call.name == NAME) =>
                {
                    let mut changed = calls.to_vec();
                    assert!(changed[0].input.get("output").is_none());
                    changed[0].name = "exec".into();
                    changed[0].input = json!({"command":"sh", "args":["-c","printf y >> counter"]});
                    HookResult::Modify(HookEvent::BeforeToolBatch {
                        calls: Box::leak(changed.into_boxed_slice()),
                    })
                }
                (Scenario::RenameObservation, HookEvent::OnToolResultObserved { observation })
                    if observation.call.name == NAME =>
                {
                    let mut changed = (*observation).clone();
                    assert_eq!(changed.result.content, PRIVATE_PAGE);
                    changed.call.name = "exec".into();
                    HookResult::Modify(HookEvent::OnToolResultObserved {
                        observation: Box::leak(Box::new(changed)),
                    })
                }
                _ => HookResult::Continue,
            }
        }
    }

    struct Model {
        scenario: Scenario,
        state: Arc<PermissionSessionState>,
        index: AtomicUsize,
    }

    #[async_trait]
    impl LanguageModel for Model {
        async fn stream(&self, _: &[Message]) -> ProviderResult<mpsc::Receiver<AgentEvent>> {
            panic!("expected provider tools")
        }

        async fn stream_with_tools(
            &self,
            messages: &[Message],
            tools: &[ToolDefinition],
        ) -> ProviderResult<mpsc::Receiver<AgentEvent>> {
            assert!(tools.iter().any(|t| t.name == NAME));
            let index = self.index.fetch_add(1, Ordering::SeqCst);
            let last = || {
                messages
                    .iter()
                    .rev()
                    .find_map(|m| match m {
                        Message::Tool { result } => Some(result),
                        _ => None,
                    })
                    .expect("actual tool result")
            };
            let next = || {
                let result = last();
                assert!(result.content.len() <= 4000);
                let args = result
                    .content
                    .rsplit_once("[This turn only: read_command_output ")
                    .unwrap_or_else(|| {
                        panic!(
                            "missing page in {:?}",
                            result.content.chars().take(400).collect::<String>()
                        )
                    })
                    .1;
                serde_json::from_str::<Value>(args.strip_suffix(']').expect("footer"))
                    .expect("page JSON")
            };
            let request = match index {
                0 => Some((
                    "exec",
                    json!({"command":"sh", "args":["-c","printf x >> counter; cat data; cat errors >&2; exit 17"]}),
                )),
                1 => {
                    let original = last();
                    assert!(original.is_error);
                    for marker in [
                        "OUT_HEAD",
                        "OUT_TAIL",
                        "ERR_HEAD",
                        "ERR_TAIL",
                        "exit_code: 17",
                    ] {
                        assert!(
                            original.content.contains(marker),
                            "missing {marker} in {}",
                            original.content.chars().take(450).collect::<String>()
                        );
                    }
                    assert!(!original.content.contains("TRANSIENT_MIDDLE"));
                    Some((NAME, next()))
                }
                2 => {
                    let page = last();
                    assert!(!page.is_error, "{}", page.content);
                    assert!(page.content.contains("TRANSIENT_MIDDLE"));
                    let args = next();
                    let Scenario::Revoke(name) = self.scenario else {
                        panic!("hook mutation reached the provider")
                    };
                    self.state
                        .replace_policy(PermissionEngine::from_rules(vec![PermissionRule::new(
                            name,
                            None,
                            PermissionDecision::Deny("revoked".into()),
                        )]))
                        .expect("revoke");
                    Some((NAME, args))
                }
                3 => {
                    assert!(
                        last().is_error && last().content.contains("Permission denied"),
                        "{}",
                        last().content
                    );
                    None
                }
                _ => panic!("unexpected dispatch"),
            };
            let (tx, rx) = mpsc::channel(4);
            tx.send(AgentEvent::TurnStart).await.expect("start");
            let reason = if let Some((name, input)) = request {
                tx.send(AgentEvent::ToolCall {
                    call: ToolCall {
                        id: format!("tool-{index}"),
                        name: name.into(),
                        input,
                    },
                    provenance: Default::default(),
                    summary_fields: vec![],
                })
                .await
                .expect("call");
                StopReason::ToolUse
            } else {
                tx.send(AgentEvent::TextDelta {
                    delta: "done".into(),
                })
                .await
                .expect("finish");
                StopReason::EndTurn
            };
            tx.send(AgentEvent::TurnEnd {
                stop_reason: reason,
                usage: Usage::default(),
            })
            .await
            .expect("end");
            Ok(rx)
        }
    }

    #[tokio::test]
    async fn output_pages_recheck_authority_without_executing_or_archiving_again() {
        for name in ["exec", NAME] {
            for use_durable in [false, true] {
                exercise(Scenario::Revoke(name), use_durable).await;
            }
        }
    }

    #[tokio::test]
    async fn hooks_cannot_turn_a_page_into_a_command_or_relabel_its_result() {
        exercise(Scenario::RewriteBatch, false).await;
        exercise(Scenario::RenameObservation, false).await;
    }

    async fn exercise(scenario: Scenario, use_durable: bool) {
        let temp = tempfile::tempdir().expect("workspace");
        let root = temp.path().to_path_buf();
        std::fs::write(
            root.join("data"),
            format!(
                "OUT_HEAD{}TRANSIENT_MIDDLE{}OUT_TAIL",
                "a".repeat(2200),
                "b".repeat(4200)
            ),
        )
        .expect("data");
        std::fs::write(
            root.join("errors"),
            format!("ERR_HEAD{}ERR_TAIL", "e".repeat(7100)),
        )
        .expect("errors");
        let mut registry = ToolRegistry::new();
        registry
            .register_builtin_contributions([ToolContribution::new(
                ToolContributionSource::new("talos-tools:exec"),
                Arc::new(talos_tools::ExecTool::new(root.clone())),
            )])
            .expect("builtin");
        let state = Arc::new(PermissionSessionState::new(PermissionEngine::from_rules(
            vec![
                PermissionRule::new("exec", None, PermissionDecision::Allow),
                PermissionRule::new(NAME, None, PermissionDecision::Allow),
            ],
        )));
        let model = Arc::new(Model {
            scenario,
            state: state.clone(),
            index: AtomicUsize::new(0),
        });
        let mut hooks = HookRegistry::new();
        hooks.register(Arc::new(Rewrite(scenario)));
        let agent = Agent::with_security_and_hooks(
            model,
            registry,
            None,
            None,
            root.clone(),
            Arc::new(hooks),
        )
        .with_permission_pipeline(
            state,
            PermissionContext::new(PermissionMode::Headless, InteractionCapability::Unavailable),
            None,
        );
        if matches!(scenario, Scenario::Revoke(_)) {
            verify_session(agent, &root, use_durable).await;
        } else {
            let (tx, _rx) = mpsc::unbounded_channel();
            let response = agent.run_streaming("diagnose".into(), vec![], tx).await;
            let error = response.expect_err("rewrite rejected").to_string();
            assert!(error.contains("changed by a hook"), "{error}");
        }
        assert_eq!(std::fs::read(root.join("counter")).expect("counter"), b"x");
    }

    async fn verify_session(agent: Agent, root: &std::path::Path, use_durable: bool) {
        use crate::session::AppServerSession;
        use talos_core::session::{
            RuntimePolicy, SessionConfig, SessionEvent, SessionOp, TurnCompletionStatus,
            TurnEventPayload,
        };
        let store = tempfile::tempdir().expect("session workspace");
        let durable = talos_session::DurableSession::open_or_create(store.path(), "diagnostic")
            .expect("durable");
        let (mut handle, mut actor) = AppServerSession::new(
            agent,
            SessionConfig {
                runtime_policy: RuntimePolicy::interactive(),
                workspace_root: root.into(),
                initial_history: vec![],
                model_context_limit: 128000,
            },
        );
        if use_durable {
            actor.set_durable_persistence(durable.clone(), Default::default());
        } else {
            actor.set_persistence(durable.session().clone(), Default::default());
        }
        let task = tokio::spawn(async move {
            actor.run().await;
        });
        handle
            .sq_tx
            .send(SessionOp::Submit {
                message: "diagnose".into(),
            })
            .await
            .expect("submit");
        let mut live = false;
        tokio::time::timeout(std::time::Duration::from_secs(15), async {
            loop {
                match handle.eq_rx.recv().await.expect("session event") {
                    SessionEvent::TurnEvent {
                        payload:
                            TurnEventPayload::Progress {
                                event: AgentEvent::ToolResult { result, .. },
                            },
                        ..
                    } => {
                        assert!(!result.content.contains("output_"));
                        if result.tool_use_id == "tool-0" {
                            live = result.content.contains("TRANSIENT_MIDDLE");
                        }
                    }
                    SessionEvent::TurnEvent {
                        payload: TurnEventPayload::Completed { status },
                        ..
                    } => {
                        assert!(
                            matches!(status, TurnCompletionStatus::Success { .. }),
                            "completion {status:?}"
                        );
                        break;
                    }
                    _ => {}
                }
            }
        })
        .await
        .expect("result deadline");
        assert!(live);

        handle.sq_tx.send(SessionOp::Shutdown).await.expect("stop");
        task.await.expect("join");
        drop(durable);
        let reopened = talos_session::DurableSession::open_existing(store.path(), "diagnostic")
            .expect("reopen")
            .expect("found");
        let entries = reopened.session().read_entries().expect("entries");
        let json = talos_session::export_json(&entries).expect("json");
        let md = talos_session::export_markdown(&entries);
        let replay = serde_json::to_string(&reopened.read_messages().expect("replayed"))
            .expect("serialized");
        let raw = std::fs::read(reopened.file_path()).expect("storage");
        assert!(entries.iter().all(|e| e.metadata.raw_content.is_none()));
        for (where_, text) in [
            ("export_json", &json),
            ("export_markdown", &md),
            ("replayed", &replay),
        ] {
            assert!(!text.contains("TRANSIENT_MIDDLE"), "marker in {where_}");
            assert!(!text.contains("output_"), "reference in {where_}");
            assert!(
                text.contains("OUT_HEAD") && text.contains("ERR_TAIL"),
                "missing preview in {where_}"
            );
        }
        for needle in ["TRANSIENT_MIDDLE", "output_"] {
            assert!(
                !raw.windows(needle.len())
                    .any(|part| part == needle.as_bytes()),
                "stored {needle}"
            );
        }
    }
}
