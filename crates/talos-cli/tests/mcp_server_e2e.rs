use std::process::Stdio;

use rmcp::ServiceExt;
use rmcp::model::{CallToolRequestParams, PaginatedRequestParams};
use rmcp::transport::{ConfigureCommandExt, TokioChildProcess};
use tokio::process::Command;

use rmcp::transport::Transport;
use talos_mcp::client::{McpDispatcher, transport::spawn_stdio_transport};

/// Transport wrapper that captures all outbound JSON-RPC frames.
struct CapturingTransport {
    inner: TokioChildProcess,
    sent_frames: std::sync::Arc<tokio::sync::Mutex<Vec<String>>>,
}

impl CapturingTransport {
    fn new(
        inner: TokioChildProcess,
        sent_frames: std::sync::Arc<tokio::sync::Mutex<Vec<String>>>,
    ) -> Self {
        Self { inner, sent_frames }
    }
}

impl Transport<rmcp::RoleClient> for CapturingTransport {
    type Error = std::io::Error;

    fn send(
        &mut self,
        item: rmcp::service::TxJsonRpcMessage<rmcp::RoleClient>,
    ) -> impl std::future::Future<Output = Result<(), Self::Error>> + Send + 'static {
        let raw = serde_json::to_string(&item).unwrap_or_else(|_| "{}".to_string());
        let frames = self.sent_frames.clone();
        let fut = self.inner.send(item);
        async move {
            frames.lock().await.push(raw);
            fut.await
        }
    }

    fn receive(
        &mut self,
    ) -> impl std::future::Future<Output = Option<rmcp::service::RxJsonRpcMessage<rmcp::RoleClient>>>
    + Send {
        self.inner.receive()
    }

    fn close(&mut self) -> impl std::future::Future<Output = Result<(), Self::Error>> + Send {
        self.inner.close()
    }
}

#[tokio::test]
async fn mcp_server_e2e() {
    let child = Command::new(env!("CARGO_BIN_EXE_talos")).configure(|cmd| {
        cmd.args(["--mode", "mcp-server"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
    });

    let transport = TokioChildProcess::new(child).expect("spawn talos mcp server");
    let frames = std::sync::Arc::new(tokio::sync::Mutex::new(Vec::new()));
    let transport = CapturingTransport::new(transport, frames.clone());
    let client = ().serve(transport).await.expect("connect rmcp client to talos");

    let tools = client
        .peer()
        .list_tools(Some(PaginatedRequestParams::default()))
        .await
        .expect("tools/list succeeds");
    assert!(
        tools.tools.len() >= 5,
        "expected >=5 tools, got {}",
        tools.tools.len()
    );

    #[cfg(windows)]
    let shell_tool = "powershell";
    #[cfg(not(windows))]
    let shell_tool = "bash";
    assert!(
        tools.tools.iter().any(|tool| tool.name == shell_tool),
        "expected platform shell tool '{shell_tool}' in tools/list"
    );

    let denied = client
        .peer()
        .call_tool(
            CallToolRequestParams::new(shell_tool).with_arguments(
                serde_json::json!({"command": "echo denied"})
                    .as_object()
                    .cloned()
                    .expect("object"),
            ),
        )
        .await;
    assert!(denied.is_err(), "expected denied tool call to return error");

    let sent = frames.lock().await;
    assert!(!sent.is_empty(), "expected outbound JSON-RPC frames");
    for frame in sent.iter() {
        assert!(
            serde_json::from_str::<serde_json::Value>(frame).is_ok(),
            "non-json frame: {frame}"
        );
    }

    let _ = client.cancel().await;
}

#[tokio::test]
async fn generic_stdio_initializes_lists_calls_and_reaps_talos_child() {
    let home = tempfile::tempdir().expect("isolated server home");
    let path = home.path().to_str().expect("fixture path").to_owned();
    let env = ["HOME", "USERPROFILE", "XDG_CONFIG_HOME"]
        .map(|name| (name.to_owned(), path.clone()))
        .into();
    let (transport, mut child) = spawn_stdio_transport(
        "local",
        env!("CARGO_BIN_EXE_talos"),
        &["--mode".into(), "mcp-server".into()],
        &env,
        Some(home.path()),
    )
    .await
    .expect("spawn native Talos MCP child");

    // Generic stdio also accepts an explicit method-not-found reply. Require the
    // negotiated peer information so that compatibility fallback cannot pass here.
    let peer = transport
        .request("initialize", None)
        .await
        .expect("handshake");
    assert!(peer["capabilities"]["tools"].is_object());
    let dispatcher = McpDispatcher::new("local".into(), transport);
    let tools = dispatcher.list_tools().await.expect("list tools");
    assert!(tools.iter().any(|tool| tool.name == "status"));
    let reply = dispatcher
        .call_tool("status", serde_json::json!({}))
        .await
        .expect("call local status tool");
    assert_eq!(reply["content"][0]["text"], "talos mcp server alive");
    assert!(child.try_wait().expect("query child status").is_none());

    drop(dispatcher);
    let status = match tokio::time::timeout(std::time::Duration::from_secs(15), child.wait()).await
    {
        Ok(result) => result.expect("reap MCP child"),
        Err(_) => {
            child.kill().await.expect("kill and reap stuck fixture");
            panic!("MCP child did not exit after stdio closed");
        }
    };
    assert!(status.success(), "MCP server shutdown failed: {status}");
}
