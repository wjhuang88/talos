//! Invocation-local delivery evidence for remote MCP tools.

use std::cell::Cell;
use std::sync::{Arc, OnceLock};

/// What the client can prove about one `tools/call`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum McpDelivery {
    /// No tool POST passed the local dispatch gate. Discovery may have run.
    Unsent,
    /// The server returned a correlated result or RPC error. Inspect the result
    /// separately to determine whether the tool succeeded.
    Replied,
    /// The tool may have run. Check its effects before considering another call.
    Unknown,
}

impl McpDelivery {
    pub(super) fn advice(self) -> &'static str {
        match self {
            Self::Unsent => "MCP tool call not sent. ",
            Self::Unknown => "MCP tool outcome unknown. Check the server before calling again. ",
            Self::Replied => "",
        }
    }
}

/// Why a remote session had to be discarded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum McpSessionLoss {
    /// The transport closed or failed.
    Closed,
    /// The HTTP server rejected the current session with a 404.
    Expired,
}

/// Delivery evidence for one invocation, independent of tool success.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct McpCallOutcome {
    /// Delivery of the requested tool call, excluding setup requests.
    pub delivery: McpDelivery,
    /// Session loss encountered by this call, including successful recovery.
    pub session_loss: Option<McpSessionLoss>,
}

#[derive(Default)]
struct Observation {
    calls: Cell<usize>,
    outcome: Arc<OnceLock<McpCallOutcome>>,
}

tokio::task_local! {
    static OBSERVED: Observation;
}

/// Observe one already authorized remote MCP invocation on the current task.
///
/// Wrap the future that invokes a tool from
/// [`McpClientManager::discover_tools`](super::McpClientManager::discover_tools)
/// or [`McpDispatcher::call_tool`](super::McpDispatcher::call_tool). This
/// preserves the original output and does not grant permission or retry.
/// Nested observations are isolated. Spawned tasks do not inherit the scope.
/// No completed remote call, or more than one call, yields `None`. Absence
/// of evidence never means the call was unsent.
///
/// ```no_run
/// # async fn invoke(tool: &dyn talos_core::tool::AgentTool, input: serde_json::Value) {
/// use talos_mcp::client::{McpDelivery, observe_mcp_call};
/// // The host has already authorized this tool and input.
/// let (result, evidence) = observe_mcp_call(tool.execute(input)).await;
/// if evidence.is_some_and(|call| call.delivery == McpDelivery::Unknown) {
///     // Reconcile the operation with the server before any new invocation.
/// }
/// # }
/// ```
pub fn observe_mcp_call<F: Future>(
    invocation: F,
) -> impl Future<Output = (F::Output, Option<McpCallOutcome>)> {
    OBSERVED.scope(Observation::default(), async move {
        let output = invocation.await;
        let outcome = OBSERVED.with(|scope| match scope.calls.get() {
            1 => scope.outcome.get().copied(),
            _ => None,
        });
        (output, outcome)
    })
}

// Count at the start, even if cancelled. Bind the writer to this scope so a
// future resumed in a different observation cannot publish its result there.
pub(super) fn begin() -> Option<Arc<OnceLock<McpCallOutcome>>> {
    OBSERVED
        .try_with(|scope| {
            scope.calls.set(scope.calls.get().saturating_add(1));
            scope.outcome.clone()
        })
        .ok()
}
