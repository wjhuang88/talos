//! MCP method dispatcher.

use std::sync::Arc;

use serde_json::{Value, json};

use crate::client::transport::McpTransport;
use crate::client::{McpCallOutcome, McpRemoteTool, facade};
use crate::error::{McpError, Result};
use crate::types::McpToolDescriptor;

/// Method dispatcher bound to one MCP server transport.
#[derive(Clone)]
pub struct McpDispatcher {
    server: String,
    transport: Arc<McpTransport>,
}

impl McpDispatcher {
    /// Creates a dispatcher for one MCP server transport.
    pub fn new(server: String, transport: McpTransport) -> Self {
        Self {
            server,
            transport: Arc::new(transport),
        }
    }

    /// Performs the MCP initialize handshake when the server requires it.
    pub async fn initialize(&self) -> Result<()> {
        self.transport.initialize().await
    }

    /// Lists tools exposed by the remote server.
    pub async fn list_tools(&self) -> Result<Vec<McpToolDescriptor>> {
        let result = self
            .transport
            .request("tools/list", Some(json!({})))
            .await
            .map_err(|error| self.method_error("tools/list", error))?;
        facade::decode_tools_list(result, &self.server)
    }

    /// Calls one remote tool by name with JSON input.
    ///
    /// For HTTP and SSE, discovery binds the original server and tool. A
    /// replacement session must advertise the same unique definition. Use
    /// [`observe_mcp_call`](super::observe_mcp_call) to distinguish an unsent
    /// request from one that may have run, even on timeout. As with any direct
    /// dispatch, the caller must authorize the operation first.
    pub async fn call_tool(&self, tool_name: &str, input: Value) -> Result<Value> {
        self.transport
            .request(
                "tools/call",
                Some(json!({
                    "name": tool_name,
                    "arguments": input,
                })),
            )
            .await
            .map_err(|error| self.method_error("tools/call", error))
    }

    pub(super) async fn call_discovered(
        &self,
        remote: &McpRemoteTool,
        input: Value,
    ) -> (Result<Value>, Option<McpCallOutcome>) {
        let name = &remote.original.name;
        if !self.transport.is_remote() {
            return (self.call_tool(name, input).await, None);
        }
        let params = json!({"name": name, "arguments": input});
        let (result, evidence) = self.transport.remote_call(Some(params), Some(remote)).await;
        (
            result.map_err(|error| self.method_error("tools/call", error)),
            Some(evidence),
        )
    }

    /// Returns the bound server name.
    pub fn server(&self) -> &str {
        &self.server
    }

    fn method_error(&self, method: &str, error: McpError) -> McpError {
        match error {
            McpError::Timeout { .. } | McpError::Rpc { .. } => error,
            _ => McpError::Rpc {
                server: self.server.clone(),
                method: method.to_string(),
                message: error.to_string(),
            },
        }
    }
}
