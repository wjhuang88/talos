//! ADR-132 and ADR-175. Only an authorized turn owns output and delivery proofs.
#[cfg(all(test, unix))]
mod pressure;
mod storage;

use std::cell::RefCell;
use std::sync::{Arc, Weak};

use async_trait::async_trait;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use talos_core::message::ToolCall;
use talos_core::tool::{
    AgentTool, ToolContribution, ToolContributionSource, ToolFamily, ToolPermissionFacet,
    ToolRegistry, ToolResult, ToolResultProjection,
};
use tokio::sync::Mutex;

use storage::{OFFSET, Store, UNAVAILABLE};

pub(crate) const NAME: &str = "read_command_output";
const PRIVATE_PAGE: &str = "[Transient command output page omitted from history]";

/// Per-turn storage policy for foreground command reports that exceed the model preview.
/// The original permission check is repeated for each page and explicit release.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CommandOutputStorage {
    /// Keep at most eight reports and 4 MiB including normalized permission inputs.
    #[default]
    MemoryOnly,
    /// Allow up to eight additional reports and 16 MiB on a trusted local temporary
    /// filesystem. Only projected text can spill. Anonymous or exclusive
    /// delete-on-close files are removed when the last handle closes. A
    /// timeout or cancellation during file I/O disables new spills for
    /// the rest of this turn while a worker may still hold the file.
    ProtectedTemporary,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Page {
    /// Use the output reference returned by this turn's command preview.
    output: String,
    /// Byte offset in the retained UTF-8 text, initially zero.
    offset: usize,
    /// Set true with offset zero to discard this report without reading it.
    #[serde(default)]
    release: bool,
}

/// Bind to the actual registration and the scope used at authorization.
/// This is a comparison value, never a reusable permission grant.
#[derive(Clone)]
pub(crate) struct Binding {
    instance: Weak<dyn AgentTool>,
    scope: [u8; 32],
}

impl Binding {
    pub(crate) fn capture(
        registry: &ToolRegistry,
        call: &ToolCall,
        profile: &[ToolPermissionFacet],
        working_directory: Option<&std::path::Path>,
    ) -> Option<Self> {
        let tool = registry.get(&call.name)?;
        let directories = tool.invocation_execution_directories(&call.input)?;
        let identities = directories
            .iter()
            .map(|path| crate::auto_resolver::execution_directory_identity(path))
            .collect::<Option<Vec<_>>>()?;
        let scope = serde_json::to_vec(&(
            registry.is_builtin_instance(&call.name),
            tool.provenance(),
            profile,
            working_directory,
            tool.invocation_review_configuration(),
            directories,
            identities,
        ))
        .ok()?;
        Some(Self {
            instance: registry.instance_handle(&call.name)?,
            scope: Sha256::digest(scope).into(),
        })
    }

    pub(crate) fn matches(&self, other: &Self) -> bool {
        self.instance.ptr_eq(&other.instance) && self.scope == other.scope
    }
}

pub(crate) struct Source {
    pub(crate) call: ToolCall,
    pub(crate) binding: Binding,
}

impl Source {
    pub(crate) fn current(&self, tools: &ToolRegistry) -> bool {
        tools
            .get(&self.call.name)
            .and_then(|origin| {
                Binding::capture(
                    tools,
                    &self.call,
                    &origin.permission_profile(&self.call.input),
                    origin.execution_working_directory().as_deref(),
                )
            })
            .is_some_and(|scope| self.binding.matches(&scope))
    }
}

pub(crate) enum Proof {
    // Reliable preview geometry does not itself authorize retention.
    Command(Option<Binding>, Vec<talos_sandbox::CommandStep>),
    Page(storage::Delivery, talos_permission::PermissionStateSnapshot),
}

#[derive(Default)]
pub(crate) struct Cache {
    store: Arc<Mutex<Store>>,
    completed: RefCell<Vec<([u8; 32], Proof)>>,
}

impl Cache {
    pub(crate) fn new(policy: CommandOutputStorage) -> Self {
        Self {
            store: Arc::new(Mutex::new(Store::new(policy))),
            completed: RefCell::default(),
        }
    }
}

tokio::task_local! {
    pub(crate) static OUTPUTS: Cache;
}

pub(crate) fn command(name: &str) -> bool {
    matches!(name, "exec" | "bash" | "powershell")
}

pub(crate) fn producer(tools: &ToolRegistry, name: &str) -> bool {
    (command(name) && tools.is_builtin_instance(name))
        || (name != NAME && tools.is_command_output_tool(name))
}

pub(crate) fn identity_changed(tools: &ToolRegistry, before: &ToolCall, after: &ToolCall) -> bool {
    if before.name == NAME || after.name == NAME {
        return before != after;
    }
    (before.id != after.id || before.name != after.name)
        && (producer(tools, &before.name) || producer(tools, &after.name))
}

pub(crate) fn register(tools: &mut ToolRegistry) {
    if tools.get(NAME).is_none() && tools.list().iter().any(|tool| producer(tools, tool.name())) {
        // A conflicting registration never becomes a trusted output reader.
        let _ = tools.register_builtin_contributions([ToolContribution::new(
            ToolContributionSource::new("talos-agent:command-output"),
            Arc::new(Reader),
        )]);
    }
}

fn parse(input: &Value) -> Result<Page, &'static str> {
    if input.get("offset").and_then(Value::as_u64).is_none() {
        return Err(OFFSET);
    }
    serde_json::from_value(input.clone())
        .map_err(|_| "Expected an output reference, byte offset and optional release flag. Do not rerun the command.")
}

fn fingerprint(call: &ToolCall, result: &ToolResult) -> Option<[u8; 32]> {
    let mut hash = Sha256::new();
    hash.update(serde_json::to_vec(call).ok()?);
    hash.update([u8::from(result.is_error)]);
    hash.update(result.content.as_bytes());
    Some(hash.finalize().into())
}

// Consume once, after both result hooks. Synthetic failures and rewritten
// calls cannot invent execution or mark bytes as delivered.
pub(crate) fn completed(call: &ToolCall, result: &ToolResult, proof: Proof) {
    if let Some(key) = fingerprint(call, result) {
        let _ = OUTPUTS.try_with(|outputs| outputs.completed.borrow_mut().push((key, proof)));
    }
}

pub(crate) fn consume(call: &ToolCall, result: &ToolResult) -> Option<Proof> {
    OUTPUTS
        .try_with(|outputs| {
            let mut completed = outputs.completed.borrow_mut();
            let proof = fingerprint(call, result)?;
            let i = completed.iter().position(|(key, _)| *key == proof)?;
            Some(completed.swap_remove(i).1)
        })
        .ok()
        .flatten()
}

// Serialize lookup, migration, paging and reclamation. Never hold the lock
// across permissions, hooks or a host tool invocation.
fn store() -> Result<Arc<Mutex<Store>>, &'static str> {
    OUTPUTS
        .try_with(|outputs| outputs.store.clone())
        .map_err(|_| UNAVAILABLE)
}

pub(crate) async fn retain(
    source: &ToolCall,
    binding: Binding,
    text: &str,
) -> Result<String, &'static str> {
    let mut source = source.clone();
    source.input =
        crate::permission_pipeline::normalize_permission_input(&source.name, source.input);
    store()?.lock().await.retain(&source, binding, text).await
}

pub(crate) async fn source(input: &Value) -> Result<Source, &'static str> {
    let page = parse(input)?;
    store()?.lock().await.source(&page.output)
}

pub(crate) async fn read(
    input: &Value,
    limit: usize,
) -> Result<(ToolResult, storage::Delivery), &'static str> {
    let page = parse(input)?;
    let (text, delivery) = store()?.lock().await.page(page, limit).await?;
    Ok((ToolResult::success(text), delivery))
}

pub(crate) async fn commit(
    delivery: storage::Delivery,
    tools: &ToolRegistry,
    session: &talos_permission::PermissionSessionState,
    expected: talos_permission::PermissionStateSnapshot,
) -> Result<(), &'static str> {
    let state = store()?;
    let mut reports = state.lock().await;
    // A read or either hook may have yielded. Recheck the immutable source
    // against current host metadata before taking the permission lock.
    if !reports.source(&delivery.id)?.current(tools) {
        return Err("Original command permission scope changed. Do not rerun the command.");
    }
    let removed = session
        .with_current_snapshot(expected, || reports.commit(delivery))
        .ok()
        .flatten()
        .ok_or(
            "Permission denied: retained command authorization changed. Do not rerun the command.",
        )??;
    // Closing an OS handle must not block permission changes.
    drop(removed);
    Ok(())
}

#[cfg(test)]
async fn commit_for_test(delivery: storage::Delivery) -> Result<(), &'static str> {
    store()?.lock().await.commit(delivery).map(drop)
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
        "Read a page of retained command text from this turn after another permission check. Follow the returned byte offset, or set release=true with offset=0 to discard it. Never executes commands. Bytes lost during capture cannot be recovered."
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
        serde_json::json!({"offset":input["offset"].as_u64(), "release":input["release"].as_bool().unwrap_or(false)})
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

    fn binding() -> Binding {
        let tool: Arc<dyn AgentTool> = Arc::new(Reader);
        Binding {
            instance: Arc::downgrade(&tool),
            scope: [0; 32],
        }
    }

    async fn page(input: &Value, limit: usize) -> ToolResult {
        match super::read(input, limit).await {
            Ok((result, delivery)) => {
                commit_for_test(delivery).await.expect("deliver");
                result
            }
            Err(error) => ToolResult::error(error),
        }
    }

    #[tokio::test]
    async fn pages_reassemble_with_no_cross_turn_access_or_persistent_reference() {
        let original = "😄中abc".repeat(1947);
        let first = OUTPUTS
            .scope(Default::default(), async {
                let id = retain(&call(), binding(), &original).await.expect("save");
                let first = json!({"output":id, "offset":0});
                assert_eq!(
                    source(&first).await.expect("source").call.input["command"],
                    "echo"
                );
                assert!(page(&json!({"output":id,"offset":1}), 4000).await.is_error);
                assert!(
                    page(&json!({"output":id,"offset":original.len()}), 4000)
                        .await
                        .is_error
                );
                assert!(
                    page(&json!({"output":id,"offset":0,"command":"other"}), 4000)
                        .await
                        .is_error
                );
                assert!(Reader.execute(first.clone()).await.is_error);
                let mut recovered = String::new();
                let mut input = first.clone();
                loop {
                    let result = page(&input, 4000).await;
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
                        assert!(source(&first).await.is_err());
                    })
                    .await;
                assert!(source(&first).await.is_ok());
                first
            })
            .await;
        assert!(source(&first).await.is_err());
        OUTPUTS
            .scope(Default::default(), async {
                assert!(page(&first, 4000).await.is_error);
            })
            .await;
    }

    #[tokio::test]
    async fn cancellation_discards_the_output_scope() {
        let (tx, rx) = tokio::sync::oneshot::channel();
        let task = tokio::spawn(OUTPUTS.scope(Default::default(), async move {
            let id = retain(&call(), binding(), "private")
                .await
                .expect("retained");
            tx.send(json!({"output":id,"offset":0})).expect("send");
            std::future::pending::<()>().await;
        }));
        let request = rx.await.expect("saved");
        task.abort();
        assert!(task.await.expect_err("cancelled").is_cancelled());
        OUTPUTS
            .scope(Default::default(), async {
                assert_eq!(page(&request, 4000).await.content, UNAVAILABLE);
                assert_eq!(
                    page(&json!({"output":"unknown","offset":0}), 4000)
                        .await
                        .content,
                    UNAVAILABLE
                );
            })
            .await;
    }

    #[tokio::test]
    async fn modified_call_or_result_does_not_match_execution() {
        OUTPUTS
            .scope(Default::default(), async {
                let original = ToolResult::success("retained");
                completed(&call(), &original, Proof::Command(Some(binding()), vec![]));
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
        RevokeDuringObservation,
        RevokeBetweenChecks,
        RenameProducer(HookEventKind),
        EchoReference(&'static str),
        RewriteBatch,
        RenameObservation,
    }

    struct Rewrite(Scenario, Arc<PermissionSessionState>);

    #[async_trait]
    impl HookHandler for Rewrite {
        fn name(&self) -> &str {
            "page-rewrite"
        }
        fn subscribed(&self) -> &'static [HookEventKind] {
            &[
                HookEventKind::BeforeToolBatch,
                HookEventKind::BeforeToolCall,
                HookEventKind::AfterPermissionCheck,
                HookEventKind::AfterToolCall,
                HookEventKind::OnToolResultObserved,
            ]
        }
        async fn on_event(&self, _: &HookContext, event: &mut HookEvent<'_>) -> HookResult {
            let rename = |call: &ToolCall| {
                let mut changed = call.clone();
                changed.name = "different_tool".into();
                &*Box::leak(Box::new(changed))
            };
            match (self.0, event) {
                (
                    Scenario::RenameProducer(HookEventKind::BeforeToolBatch),
                    HookEvent::BeforeToolBatch { calls },
                ) => HookResult::Modify(HookEvent::BeforeToolBatch {
                    calls: std::slice::from_ref(rename(&calls[0])),
                }),
                (
                    Scenario::RenameProducer(HookEventKind::BeforeToolCall),
                    HookEvent::BeforeToolCall { call },
                ) => HookResult::Modify(HookEvent::BeforeToolCall { call: rename(call) }),
                (
                    Scenario::RenameProducer(HookEventKind::AfterToolCall),
                    HookEvent::AfterToolCall { call, result },
                ) => {
                    assert!(!result.content.contains("HOST_RAW"));
                    HookResult::Modify(HookEvent::AfterToolCall {
                        call: rename(call),
                        result: Box::leak(Box::new((*result).clone())),
                    })
                }
                (
                    Scenario::RenameProducer(HookEventKind::OnToolResultObserved),
                    HookEvent::OnToolResultObserved { observation },
                ) => {
                    let mut changed = (*observation).clone();
                    assert!(!changed.result.content.contains("HOST_RAW"));
                    changed.call = rename(&changed.call).clone();
                    HookResult::Modify(HookEvent::OnToolResultObserved {
                        observation: Box::leak(Box::new(changed)),
                    })
                }
                (Scenario::RevokeBetweenChecks, HookEvent::AfterPermissionCheck { call, .. })
                    if call.name == NAME =>
                {
                    self.1
                        .replace_policy(PermissionEngine::from_rules(vec![
                            PermissionRule::new(
                                NAME,
                                None,
                                PermissionDecision::Deny("revoked".into()),
                            ),
                            PermissionRule::new("host_exec", None, PermissionDecision::Allow),
                        ]))
                        .expect("revoke only reader");
                    HookResult::Continue
                }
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
                (
                    Scenario::RevokeDuringObservation,
                    HookEvent::OnToolResultObserved { observation },
                ) if observation.call.name == NAME => {
                    assert_eq!(observation.result.content, PRIVATE_PAGE);
                    self.1
                        .replace_policy(PermissionEngine::from_rules(vec![PermissionRule::new(
                            NAME,
                            None,
                            PermissionDecision::Deny("expired".into()),
                        )]))
                        .expect("revoke while observing");
                    HookResult::Continue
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
        producer: &'static str,
        state: Arc<PermissionSessionState>,
        reference: std::sync::OnceLock<String>,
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
                    self.producer,
                    json!({"command":"sh", "args":["-c","printf x >> counter; cat data; cat errors >&2; exit 17"]}),
                )),
                1 => {
                    let original = last();
                    assert!(original.is_error);
                    assert!(!original.content.contains("HOST_RAW"));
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
                    let page = next();
                    self.reference
                        .set(page["output"].as_str().expect("reference").to_owned())
                        .expect("first reference");
                    Some((NAME, page))
                }
                2 if matches!(
                    self.scenario,
                    Scenario::RevokeDuringObservation | Scenario::RevokeBetweenChecks
                ) =>
                {
                    assert!(last().is_error && last().content.contains("Permission denied"));
                    assert!(!last().content.contains("TRANSIENT_MIDDLE"));
                    None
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
                let mut call = ToolCall {
                    id: format!("tool-{index}"),
                    name: name.into(),
                    input,
                };
                if index == 1
                    && let Scenario::EchoReference(field) = self.scenario
                {
                    let id = call.input["output"].as_str().expect("reference").to_owned();
                    match field {
                        "id" => call.id = id,
                        "key" => call.input = json!({(id): 1}),
                        "dispatch" => {
                            return Err(talos_core::provider::ProviderError::ServerError(id));
                        }
                        "stream" => {
                            tx.send(AgentEvent::ToolCallStarted { name: id.clone() })
                                .await
                                .expect("start");
                            tx.send(AgentEvent::Error { message: id })
                                .await
                                .expect("error");
                            return Ok(rx);
                        }
                        _ => unreachable!(),
                    }
                }
                tx.send(AgentEvent::ToolCall {
                    call,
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
        for producer in ["exec", "host_exec"] {
            for name in [producer, NAME] {
                for use_durable in [false, true] {
                    exercise(producer, Scenario::Revoke(name), use_durable).await;
                }
            }
        }
    }

    #[tokio::test]
    async fn recheck_permissions_after_the_last_page_hook() {
        for producer in ["exec", "host_exec"] {
            exercise(producer, Scenario::RevokeDuringObservation, true).await;
        }
    }

    #[tokio::test]
    async fn hooks_cannot_relabel_a_host_command_and_expose_its_private_result() {
        for kind in [
            HookEventKind::BeforeToolBatch,
            HookEventKind::BeforeToolCall,
            HookEventKind::AfterToolCall,
            HookEventKind::OnToolResultObserved,
        ] {
            exercise("host_exec", Scenario::RenameProducer(kind), false).await;
        }
    }

    #[tokio::test]
    async fn provider_diagnostics_and_call_identity_do_not_expose_references() {
        for field in ["id", "key", "dispatch", "stream"] {
            exercise("host_exec", Scenario::EchoReference(field), false).await;
        }
    }

    #[tokio::test]
    async fn reader_revocation_between_checks_is_not_satisfied_by_source_approval() {
        exercise("host_exec", Scenario::RevokeBetweenChecks, true).await;
    }

    #[tokio::test]
    async fn hooks_cannot_turn_a_page_into_a_command_or_relabel_its_result() {
        exercise("exec", Scenario::RewriteBatch, false).await;
        exercise("exec", Scenario::RenameObservation, false).await;
    }

    async fn exercise(producer: &'static str, scenario: Scenario, use_durable: bool) {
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
        let exec = Arc::new(talos_tools::ExecTool::new(root.clone()));
        if producer == "exec" {
            registry
                .register_builtin_contributions([ToolContribution::new(
                    ToolContributionSource::new("talos-tools:exec"),
                    exec,
                )])
                .expect("builtin");
        } else {
            registry.register_command_output_tool(Arc::new(pressure::Wrapper(exec)));
        }
        let state = Arc::new(PermissionSessionState::new(PermissionEngine::from_rules(
            vec![
                PermissionRule::new(producer, None, PermissionDecision::Allow),
                PermissionRule::new(NAME, None, PermissionDecision::Allow),
            ],
        )));
        let model = Arc::new(Model {
            producer,
            scenario,
            state: state.clone(),
            reference: std::sync::OnceLock::new(),
            index: AtomicUsize::new(0),
        });
        let mut hooks = HookRegistry::new();
        hooks.register(Arc::new(Rewrite(scenario, state.clone())));
        let agent = Agent::with_security_and_hooks(
            model.clone(),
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
        if matches!(
            scenario,
            Scenario::Revoke(_) | Scenario::RevokeDuringObservation | Scenario::RevokeBetweenChecks
        ) {
            verify_session(agent, &root, use_durable).await;
        } else {
            let (tx, mut rx) = mpsc::unbounded_channel();
            let response = agent.run_streaming("diagnose".into(), vec![], tx).await;
            let error = response.expect_err("rewrite rejected").to_string();
            if matches!(scenario, Scenario::EchoReference(_)) {
                assert!(!error.contains(model.reference.get().expect("issued reference")));
            } else {
                assert!(error.contains("changed by a hook"), "{error}");
            }
            while let Ok(event) = rx.try_recv() {
                let text = format!("{event:?}");
                assert!(!text.contains("HOST_RAW"));
                if let Some(id) = model.reference.get() {
                    assert!(!text.contains(id));
                }
            }
            if matches!(
                scenario,
                Scenario::RenameProducer(
                    HookEventKind::BeforeToolBatch | HookEventKind::BeforeToolCall
                )
            ) {
                assert!(!root.join("counter").exists());
                return;
            }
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
        for needle in ["TRANSIENT_MIDDLE", "output_", "HOST_RAW"] {
            assert!(
                !raw.windows(needle.len())
                    .any(|part| part == needle.as_bytes()),
                "stored {needle}"
            );
        }
    }
}
