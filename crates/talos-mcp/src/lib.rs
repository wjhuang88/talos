//! Talos MCP integration crate.

// Talos uses the initialize handshake. Later revisions move it to per-request metadata.
const INITIALIZE_VERSION: rmcp::model::ProtocolVersion = rmcp::model::ProtocolVersion::V_2025_11_25;

fn handshake_versions() -> &'static [rmcp::model::ProtocolVersion] {
    rmcp::model::ProtocolVersion::known_up_to(&INITIALIZE_VERSION)
}

// I009-S3 begin
pub mod client;
pub mod error;
// I009-S3 end

// I009-S4 begin
/// MCP server implementation for exposing Talos tools.
pub mod server;
// I009-S4 end

pub mod types;

pub use error::{McpError, Result};
pub use types::{
    McpCallRequest, McpClientConfig, McpServerLaunchConfig, McpServerStatus, McpToolDescriptor,
};
