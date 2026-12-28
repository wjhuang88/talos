/// Default identity text for the Talos agent.
///
/// Prompt assets live under `crates/talos-agent/prompts/` and are embedded at
/// compile time via `include_str!` per ADR-015. This keeps the binary
/// self-contained while making prompt text reviewable as standalone files.
pub const DEFAULT_IDENTITY: &str = include_str!("../../prompts/identity.txt");

/// Compatibility protocol for textual JSON tool calls.
pub const TOOL_CALLING_FORMAT: &str = include_str!("../../prompts/tool_calling_format.txt");
/// Strict Talos textual tool-call protocol.
pub const TOOL_CALLING_STRICT: &str = include_str!("../../prompts/tool_calling_strict.txt");

/// Shared guidance for the explicitly enabled notebook.
pub const MEMORY_PROMPT: &str = include_str!("../../prompts/memory.md");

/// Shared routing guidance retained even when a custom identity is supplied.
pub(super) const TOOL_SELECTION: &str = include_str!("../../prompts/tool_selection.txt");

/// Execution guidance for hosts that can launch commands.
pub(super) const EXECUTION: &str = include_str!("../../prompts/execution.txt");

/// Each self-contained line starts with the exact tool name in backticks.
pub(super) const TOOL_HINTS: &str = include_str!("../../prompts/tool_hints.txt");
