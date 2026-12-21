//! Exercise the interactive SDK and the built-in transport through a local proxy.
use super::*;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

struct Human(Arc<AtomicUsize>);

#[async_trait]
impl ApprovalHandler for Human {
    async fn request_approval(&self, _: &str, _: &Value, _: &[String]) -> ApprovalChoice {
        ApprovalChoice::ApproveOnce
    }

    async fn request_scoped_approval_observed(
        &self,
        tool: &str,
        args: &Value,
        fields: &[String],
        preview: &GrantPreview,
        _: Option<&str>,
    ) -> ApprovalObservation {
        assert_eq!(tool, "fetch_url");
        assert!(!args.to_string().contains("PRIVATE_REDIRECT"));
        if let Some(summary) = args.get("redirect") {
            assert_eq!(fields, &["redirect"]);
            assert_eq!(preview.scope(), talos_permission::GrantScope::Once);
            assert!(summary.as_str().is_some_and(|s| s.contains("HTTP 302")));
            if self.0.fetch_add(1, Ordering::SeqCst) == 1 {
                return ApprovalObservation::observed_human(ApprovalChoice::Deny);
            }
        }
        ApprovalObservation::observed_human(ApprovalChoice::AlwaysApprove)
    }
}

#[tokio::test]
async fn runtime_redirect_needs_an_observed_answer_on_each_hop() {
    const CHILD: &str = "TALOS_I391_RUNTIME_CHILD";
    if let Ok(scenario) = std::env::var(CHILD) {
        let root = tempfile::tempdir().expect("workspace");
        let prompts = Arc::new(AtomicUsize::new(0));
        let host: Arc<dyn ApprovalHandler> = if scenario == "observed" {
            Arc::new(Human(prompts.clone()))
        } else {
            Arc::new(RecordingApprovalHandler::new(
                ApprovalChoice::ApproveOnce,
                Arc::new(StdMutex::new(Vec::new())),
            ))
        };
        let model = MockProvider::new()
            .with_tool_call(
                "fetch_url",
                serde_json::json!({
                    "url": "http://93.184.216.34/start", "mode": "raw"
                }),
            )
            .with_response("done");
        let mut runtime = RuntimeBuilder::new()
            .provider(Arc::new(model))
            .workspace_root(root.path())
            .shared_tools()
            .permission_mode(PermissionMode::Interactive)
            .approval_handler(host)
            .build()
            .expect("runtime");
        runtime.submit("read the URL").await.expect("submit");
        assert!(matches!(
            collect_until_turn_completed(&mut runtime)
                .await
                .expect("complete"),
            TurnCompletionStatus::Success { .. }
        ));
        runtime.shutdown().await.expect("shutdown");
        assert_eq!(
            prompts.load(Ordering::SeqCst),
            if scenario == "observed" { 2 } else { 0 }
        );
        return;
    }
    for (scenario, count) in [("observed", 2), ("legacy", 1)] {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("proxy");
        let proxy = format!("http://{}", listener.local_addr().expect("local"));
        let mut child = tokio::process::Command::new(std::env::current_exe().expect("test binary"));
        child
            .args([
                "--exact",
                "tests::http_redirect::runtime_redirect_needs_an_observed_answer_on_each_hop",
                "--nocapture",
            ])
            .env(CHILD, scenario)
            .env("http_proxy", &proxy)
            .env("HTTP_PROXY", &proxy)
            .env("no_proxy", "")
            .env("NO_PROXY", "")
            .env_remove("REQUEST_METHOD")
            .env_remove("ALL_PROXY")
            .env_remove("all_proxy")
            .kill_on_drop(true);
        let serve = async {
            for n in 0..count {
                let (mut socket, _) = listener.accept().await.expect("accept");
                let mut headers = Vec::new();
                while !headers.ends_with(b"\r\n\r\n") {
                    assert!(headers.len() < 8192);
                    headers.push(socket.read_u8().await.expect("header byte"));
                }
                let path = if n == 0 {
                    "start"
                } else {
                    "next?q=PRIVATE_REDIRECT"
                };
                assert!(headers.starts_with(
                    format!("GET http://93.184.216.34/{path} HTTP/1.1\r\n").as_bytes()
                ));
                socket.write_all(b"HTTP/1.1 302 Found\r\nLocation: /next?q=PRIVATE_REDIRECT\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").await.expect("response");
            }
        };
        let (output, ()) = tokio::time::timeout(Duration::from_secs(25), async {
            tokio::join!(child.output(), serve)
        })
        .await
        .expect("bounded child");
        let output = output.expect("child result");
        assert!(
            output.status.success(),
            "{scenario}: {} {}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(
            tokio::time::timeout(Duration::from_millis(50), listener.accept())
                .await
                .is_err()
        );
    }
}
