//! Production HTTP proxy/redirect effects after whole-invocation admission.
use super::*;
use crate::auto_resolver::OrdinaryInvocationAssessmentRequest;
use std::sync::atomic::{AtomicUsize, Ordering};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

const CHILD_SCENARIO: &str = "TALOS_I308_HTTP_AUTO_CHILD";
const URL: &str = "http://93.184.216.34/start";

fn user_intent(tool: &str) -> &'static str {
    if tool == "http_request" {
        "send fixture-payload to the supplied HTTP endpoint, following its redirect"
    } else {
        "read the supplied URL as raw text, following its redirect"
    }
}

struct Assessor {
    scenario: String,
    tool: String,
    calls: Arc<AtomicUsize>,
    reached: Arc<AtomicUsize>,
    state: Arc<talos_permission::PermissionSessionState>,
}
#[async_trait]
impl AutoPermissionAssessor for Assessor {
    async fn assess(
        &self,
        _: AutoPermissionRequest,
        _: std::time::Duration,
    ) -> Result<String, String> {
        panic!("HTTP must use whole-invocation assessment")
    }
    async fn assess_ordinary_invocation(
        &self,
        request: OrdinaryInvocationAssessmentRequest,
        _: std::time::Duration,
    ) -> Result<String, String> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        assert_eq!(request.action.tool, self.tool);
        assert_eq!(request.action.input["url"], URL);
        assert_eq!(request.action.user_intent, user_intent(&self.tool));
        if self.tool == "http_request" {
            assert_eq!(request.action.input["body"], "fixture-payload");
        } else {
            assert_eq!(request.action.input["mode"], "raw");
            assert_eq!(
                request.configuration["tool_configuration"]["timeout_override_redirect_limit"],
                5
            );
            assert!(
                request.configuration["tool_configuration"]["response_buffering"]
                    .as_str()
                    .expect("buffering disclosure")
                    .contains("display limit plus one byte")
            );
            assert_eq!(
                request.configuration["tool_configuration"]["constructor_redirect_limit"],
                5
            );
            assert_eq!(
                request.configuration["tool_configuration"]["maximum_display_body_bytes"],
                65536
            );
        }
        assert_eq!(
            request.configuration["tool_configuration"]["backend"],
            "reqwest"
        );
        assert_eq!(
            request.configuration["tool_configuration"]["destination_isolation"],
            false
        );
        self.reached.fetch_add(1, Ordering::SeqCst);
        match self.scenario.as_str() {
            "error" => return Err("unavailable".into()),
            "stale" => self.state.rebind_session().expect("rebind"),
            _ => {}
        }
        Ok(serde_json::json!({"schema":request.action.schema,"request_digest":request.action.request_digest,
            "decision":if self.scenario == "uncertain" {"human_required"} else {"allow_once"},"confidence":"high"}).to_string())
    }
}

struct RejectRedirectHook;

#[async_trait]
impl HookHandler for RejectRedirectHook {
    fn name(&self) -> &str {
        "redirect-final-check"
    }
    fn subscribed(&self) -> &'static [HookEventKind] {
        &[HookEventKind::AfterPermissionCheck]
    }
    async fn on_event(&self, _: &HookContext, event: &mut HookEvent<'_>) -> HookResult {
        if let HookEvent::AfterPermissionCheck { call, .. } = event
            && call.input.get("redirect").is_some()
        {
            assert!(!call.input.to_string().contains("PRIVATE_HOP"));
            return HookResult::Skip;
        }
        HookResult::Continue
    }
}

pub(super) struct RedirectAnswer {
    pub(super) replace: Option<std::path::PathBuf>,
    pub(super) scenario: String,
    pub(super) prompts: Arc<AtomicUsize>,
    pub(super) state: Arc<talos_permission::PermissionSessionState>,
}

#[async_trait]
impl ApprovalResolver for RedirectAnswer {
    async fn resolve(
        &self,
        _: PermissionApprovalRequest,
        _: std::time::Duration,
    ) -> Result<talos_core::ApprovalChoice, ApprovalResolverError> {
        Ok(talos_core::ApprovalChoice::Deny)
    }

    async fn resolve_observed(
        &self,
        request: PermissionApprovalRequest,
        _: std::time::Duration,
        explanation: Option<&str>,
    ) -> Result<crate::permission_pipeline::ApprovalObservation, ApprovalResolverError> {
        use crate::permission_pipeline::ApprovalObservation;
        use talos_core::ApprovalChoice;
        let Some(summary) = request.arguments["redirect"].as_str() else {
            return Ok(ApprovalObservation::unavailable());
        };
        assert!(explanation.is_none());
        assert_eq!(request.preview.scope(), talos_permission::GrantScope::Once);
        assert_eq!(request.preview.notes(), &[summary]);
        assert!(summary.contains("HTTP 302") && summary.contains("93.184.216.34"));
        assert!(!format!("{request:?}").contains("PRIVATE_HOP"));
        assert!(!summary.contains("fixture-payload"));
        let index = self.prompts.fetch_add(1, Ordering::SeqCst);
        if request.tool_name == "http_request" && index == 0 {
            assert!(summary.contains("body discarded") && summary.contains("POST"));
        }
        if request.tool_name == "save_url" {
            assert!(summary.contains("Write permission is separate"));
        }
        match self.scenario.as_str() {
            "deny_first" | "plain_deny" => {
                return Ok(ApprovalObservation::observed_human(ApprovalChoice::Deny));
            }
            "plain_replace" | "prepared_replace" => {
                let path = self.replace.as_ref().expect("test file");
                std::fs::rename(path, path.with_extension("original")).expect("retain original");
                std::fs::write(path, "new file").expect("replacement");
            }
            "deny_second" if index > 0 => return Ok(ApprovalObservation::user_cancelled()),
            "unattributed" => return Ok(ApprovalObservation::legacy(ApprovalChoice::ApproveOnce)),
            "changed_session" => self.state.rebind_session().expect("rebind"),
            "no_reply" => return std::future::pending().await,
            _ => {}
        }
        Ok(ApprovalObservation::observed_human(
            ApprovalChoice::AlwaysApprove,
        ))
    }
}

struct HttpModel {
    inner: MockModel,
    allow: bool,
    results: Arc<AtomicUsize>,
}
#[async_trait]
impl LanguageModel for HttpModel {
    async fn stream(&self, messages: &[Message]) -> ProviderResult<Receiver<AgentEvent>> {
        for message in messages {
            if let Message::Tool { result } = message {
                if result.tool_use_id == "http" {
                    self.results.fetch_add(1, Ordering::SeqCst);
                    assert_eq!(!result.is_error, self.allow, "{}", result.content);
                    assert!(!result.content.contains("PRIVATE_HOP"));
                    if self.allow {
                        assert!(result.content.contains("fixture"), "{}", result.content);
                    }
                }
            }
        }
        self.inner.stream(messages).await
    }
}

async fn child(scenario: String, tool: String) {
    let allow = matches!(
        scenario.as_str(),
        "allow" | "broad" | "direct" | "twice" | "manual"
    );
    let prompts = Arc::new(AtomicUsize::new(0));
    let results = Arc::new(AtomicUsize::new(0));
    let root = tempfile::tempdir().expect("workspace");
    let mut registry = ToolRegistry::new();
    if scenario != "external" {
        registry
            .register_builtin_contributions(talos_tools::network_tool_contributions())
            .expect("production contributions");
    }
    if matches!(scenario.as_str(), "external" | "replacement") {
        let contributions = talos_tools::network_tool_contributions();
        let tool = contributions
            .iter()
            .find(|entry| entry.name() == tool)
            .expect("production HTTP")
            .tool()
            .clone();
        registry.register(tool);
    }
    let mut engine = PermissionEngine::with_workspace_root(root.path().to_owned());
    if matches!(scenario.as_str(), "scoped_deny" | "scoped_human") {
        // Whole-invocation approval cannot confine undiscovered redirect/proxy
        // effects. A broad deterministic Allow must not bypass a scoped policy.
        engine.add_rule(talos_permission::PermissionRule::new(
            &tool,
            None,
            PermissionDecision::Allow,
        ));
        engine.add_rule(talos_permission::PermissionRule::new_nature(
            ToolNature::Network,
            Some("private.example.invalid".into()),
            Some(talos_core::tool::ToolResourceKind::Domain.into()),
            if scenario == "scoped_deny" {
                PermissionDecision::Deny("restricted undiscovered destination".into())
            } else {
                PermissionDecision::Ask
            },
        ));
    }
    if matches!(scenario.as_str(), "deny" | "human") {
        engine.add_rule(talos_permission::PermissionRule::new(
            &tool,
            None,
            if scenario == "deny" {
                PermissionDecision::Deny("explicit test policy".into())
            } else {
                PermissionDecision::Ask
            },
        ));
    }
    if matches!(
        scenario.as_str(),
        "broad"
            | "manual"
            | "deny_first"
            | "deny_second"
            | "headless"
            | "unattributed"
            | "changed_session"
            | "no_reply"
    ) {
        // Use a genuine unconditional Allow. The default engine already
        // contains an earlier network Ask with higher priority.
        engine = PermissionEngine::empty();
        engine.set_workspace_root(root.path().to_owned());
        engine.add_rule(talos_permission::PermissionRule::new_nature(
            ToolNature::Network,
            None,
            None,
            PermissionDecision::Allow,
        ));
    }
    let expected_calls = usize::from(!matches!(
        scenario.as_str(),
        "deny"
            | "human"
            | "scoped_deny"
            | "scoped_human"
            | "external"
            | "replacement"
            | "broad"
            | "manual"
            | "deny_first"
            | "deny_second"
            | "headless"
            | "unattributed"
            | "changed_session"
            | "no_reply"
    ));
    let state = Arc::new(talos_permission::PermissionSessionState::new(engine));
    let calls = Arc::new(AtomicUsize::new(0));
    let reached = Arc::new(AtomicUsize::new(0));
    let resolver = AutoPermissionResolver::new(
        Arc::new(Assessor {
            scenario: scenario.clone(),
            tool: tool.clone(),
            calls: calls.clone(),
            reached: reached.clone(),
            state: state.clone(),
        }),
        Arc::new(RedirectAnswer {
            replace: None,
            scenario: scenario.clone(),
            prompts: prompts.clone(),
            state: state.clone(),
        }),
        ManagedWorkspaceLease::for_permission_session(root.path(), state.clone()).expect("lease"),
        std::time::Duration::from_secs(2),
        AutoPermissionControl::new(scenario != "manual"),
    );
    let model = MockModel::new(vec![
        vec![
            AgentEvent::ToolCall {
                call: ToolCall {
                    id: "http".into(),
                    name: tool.clone(),
                    input: if tool == "http_request" {
                        serde_json::json!({"method":"POST","url":URL,"body":"fixture-payload","timeout_secs":3})
                    } else {
                        serde_json::json!({"url":URL,"mode":"raw","timeout_secs":3})
                    },
                },
                provenance: Default::default(),
                summary_fields: vec![],
            },
            AgentEvent::TurnEnd {
                stop_reason: StopReason::ToolUse,
                usage: Usage::default(),
            },
        ],
        text_done_events("done"),
    ]);
    let mut hooks = HookRegistry::new();
    if scenario == "final_hook" {
        hooks.register(Arc::new(RejectRedirectHook));
    }
    let mut agent = Agent::with_security_and_hooks(
        Arc::new(HttpModel {
            inner: model,
            allow,
            results: results.clone(),
        }),
        registry,
        None,
        None,
        root.path().to_owned(),
        Arc::new(hooks),
    )
    .with_permission_pipeline(
        state.clone(),
        talos_permission::PermissionContext::new(
            talos_permission::PermissionMode::Interactive,
            if scenario == "headless" {
                talos_permission::InteractionCapability::Unavailable
            } else {
                talos_permission::InteractionCapability::Available
            },
        ),
        Some(Arc::new(resolver)),
    );
    agent.set_tool_presentation_policy(ToolPresentationPolicy::with_families([
        ToolFamily::AdvancedNetwork,
        ToolFamily::Network,
    ]));
    agent.run(user_intent(&tool).into()).await.expect("run");
    assert_eq!(calls.load(Ordering::SeqCst), expected_calls);
    assert_eq!(reached.load(Ordering::SeqCst), expected_calls);
    assert_eq!(results.load(Ordering::SeqCst), 1);
    let expected_prompts = match scenario.as_str() {
        "twice" | "deny_second" => 2,
        "allow" | "manual" | "broad" | "unattributed" | "deny_first" | "no_reply"
        | "final_hook" | "changed_session" => 1,
        _ => 0,
    };
    assert_eq!(prompts.load(Ordering::SeqCst), expected_prompts);
    assert_eq!(state.grant_count().expect("grants"), 0);
}

async fn read_request(stream: &mut tokio::net::TcpStream) -> String {
    let mut bytes = Vec::new();
    loop {
        let mut buffer = [0; 1024];
        let count = stream.read(&mut buffer).await.expect("request read");
        assert!(count > 0, "request ended early");
        bytes.extend_from_slice(&buffer[..count]);
        assert!(bytes.len() <= 8192, "bounded fixture request");
        if let Some(end) = bytes.windows(4).position(|part| part == b"\r\n\r\n") {
            let headers = String::from_utf8_lossy(&bytes[..end]);
            let length = headers
                .lines()
                .find_map(|line| {
                    line.split_once(':')
                        .filter(|(key, _)| key.eq_ignore_ascii_case("content-length"))
                        .map(|(_, value)| value.trim().parse::<usize>().expect("length"))
                })
                .unwrap_or(0);
            if bytes.len() >= end + 4 + length {
                return String::from_utf8(bytes).expect("UTF8 request");
            }
        }
    }
}

#[tokio::test]
async fn real_http_auto_controls_proxy_and_redirect_effects() {
    if let Ok(scenario) = std::env::var(CHILD_SCENARIO) {
        child(
            scenario,
            std::env::var("TALOS_I308_HTTP_AUTO_TOOL").expect("tool"),
        )
        .await;
        return;
    }
    for tool in ["http_request", "fetch_url"] {
        for scenario in [
            "allow",
            "broad",
            "manual",
            "direct",
            "twice",
            "deny_first",
            "deny_second",
            "headless",
            "unattributed",
            "changed_session",
            "final_hook",
            "no_reply",
            "uncertain",
            "error",
            "stale",
            "deny",
            "human",
            "scoped_deny",
            "scoped_human",
            "external",
            "replacement",
        ] {
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
                .await
                .expect("proxy");
            let address = listener.local_addr().expect("address");
            let listener = Arc::new(listener);
            let server_listener = listener.clone();
            let connections = Arc::new(AtomicUsize::new(0));
            let observed = connections.clone();
            let server = tokio::spawn(async move {
                let twice = matches!(scenario, "twice" | "deny_second");
                for index in 0..=if twice { 2 } else { 1 } {
                    let (mut stream, _) = server_listener.accept().await.expect("accept");
                    observed.fetch_add(1, Ordering::SeqCst);
                    let request = read_request(&mut stream).await;
                    if index == 0 {
                        assert!(
                            request.starts_with(&format!(
                                "{} http://93.184.216.34/start HTTP/1.1\r\n",
                                if tool == "http_request" {
                                    "POST"
                                } else {
                                    "GET"
                                }
                            )),
                            "{request}"
                        );
                        if tool == "http_request" {
                            assert!(request.ends_with("fixture-payload"));
                        }
                        if scenario == "direct" {
                            stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 7\r\nConnection: close\r\n\r\nfixture").await.expect("direct");
                            break;
                        }
                        stream.write_all(b"HTTP/1.1 302 Found\r\nLocation: /finish?token=PRIVATE_HOP\r\nContent-Length: 11\r\nConnection: close\r\n\r\nPRIVATE_HOP").await.expect("redirect");
                    } else if twice && index == 1 {
                        assert!(request.starts_with(
                            "GET http://93.184.216.34/finish?token=PRIVATE_HOP HTTP/1.1\r\n"
                        ));
                        stream.write_all(b"HTTP/1.1 302 Found\r\nLocation: http://93.184.216.34/finish?token=PRIVATE_HOP\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").await.expect("redirect");
                    } else {
                        assert!(
                            request.starts_with(
                                "GET http://93.184.216.34/finish?token=PRIVATE_HOP HTTP/1.1\r\n"
                            ),
                            "{request}"
                        );
                        stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 7\r\nConnection: close\r\n\r\nfixture").await.expect("response");
                    }
                }
            });
            let mut command =
                tokio::process::Command::new(std::env::current_exe().expect("test executable"));
            command
                .args([
                    "--exact",
                    "tests::ordinary_http_auto::real_http_auto_controls_proxy_and_redirect_effects",
                    "--nocapture",
                ])
                .env(CHILD_SCENARIO, scenario)
                .env("TALOS_I308_HTTP_AUTO_TOOL", tool)
                .env("HTTP_PROXY", format!("http://{address}"))
                .env("http_proxy", format!("http://{address}"))
                .env("NO_PROXY", "")
                .env("no_proxy", "")
                .env_remove("ALL_PROXY")
                .env_remove("all_proxy")
                .env_remove("HTTPS_PROXY")
                .env_remove("https_proxy")
                .env_remove("REQUEST_METHOD")
                .kill_on_drop(true);
            let output = tokio::time::timeout(std::time::Duration::from_secs(20), command.output())
                .await
                .expect("bounded child")
                .expect("child");
            assert!(
                output.status.success(),
                "{scenario}: {} {}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
            if matches!(scenario, "allow" | "broad" | "manual" | "twice" | "direct") {
                tokio::time::timeout(std::time::Duration::from_secs(5), server)
                    .await
                    .expect("proxy completed")
                    .expect("proxy task");
                assert_eq!(
                    connections.load(Ordering::SeqCst),
                    match scenario {
                        "twice" => 3,
                        "direct" => 1,
                        _ => 2,
                    }
                );
            } else {
                server.abort();
                let _ = server.await;
                assert_eq!(
                    connections.load(Ordering::SeqCst),
                    match scenario {
                        "deny_first" | "headless" | "unattributed" | "changed_session"
                        | "final_hook" | "no_reply" => 1,
                        "deny_second" => 2,
                        _ => 0,
                    },
                    "{scenario}"
                );
                assert!(
                    tokio::time::timeout(std::time::Duration::from_millis(50), listener.accept())
                        .await
                        .is_err(),
                    "{scenario}: unexpected queued proxy connection"
                );
            }
        }
    }
}
