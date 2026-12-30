//! MCP client module.

pub mod adapter;
mod delivery;
pub mod dispatcher;
pub mod facade;
pub mod manager;
pub mod transport;

pub use adapter::{McpRemoteTool, McpToolAdapter};
pub use delivery::{McpCallOutcome, McpDelivery, McpSessionLoss, observe_mcp_call};
pub use dispatcher::McpDispatcher;
pub use manager::{McpClientManager, McpStartupFailure};
