use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use serde_json::Value;
use thiserror::Error;

use super::AgentTool;

/// Errors that can occur during tool registration, lookup, or execution.
#[derive(Debug, Error)]
pub enum ToolError {
    /// The requested tool is not registered in the registry.
    #[error("tool not found: {0}")]
    ToolNotFound(String),

    /// The input provided to a tool does not match its expected parameters.
    #[error("invalid input for tool: {0}")]
    InvalidInput(String),

    /// An error occurred during tool execution.
    #[error("tool execution error: {0}")]
    ExecutionError(String),
}

/// Stable, display-safe identity for the crate, product profile, or plugin
/// that contributed a tool.
///
/// Sources are diagnostics only: they do not grant permissions and must not
/// contain credentials, workspace paths, tool arguments, or projected input.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ToolContributionSource(String);

impl ToolContributionSource {
    /// Creates a stable contribution source identity.
    pub fn new(source: impl Into<String>) -> Self {
        Self(source.into())
    }

    /// Returns the source identity as a string slice.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for ToolContributionSource {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// One explicitly sourced tool instance ready for product composition.
#[derive(Clone)]
pub struct ToolContribution {
    source: ToolContributionSource,
    tool: Arc<dyn AgentTool>,
}

impl ToolContribution {
    /// Creates a sourced tool contribution.
    pub fn new(source: ToolContributionSource, tool: Arc<dyn AgentTool>) -> Self {
        Self { source, tool }
    }

    /// Returns the stable source identity.
    #[must_use]
    pub fn source(&self) -> &ToolContributionSource {
        &self.source
    }

    /// Returns the contributed tool name.
    #[must_use]
    pub fn name(&self) -> &str {
        self.tool.name()
    }

    /// Returns the contributed tool instance.
    #[must_use]
    pub fn tool(&self) -> &Arc<dyn AgentTool> {
        &self.tool
    }

    /// Applies an outer composition wrapper while preserving source identity.
    #[must_use]
    pub fn map_tool(mut self, wrap: impl FnOnce(Arc<dyn AgentTool>) -> Arc<dyn AgentTool>) -> Self {
        self.tool = wrap(self.tool);
        self
    }
}

/// Deterministic duplicate-name diagnostic for checked tool composition.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
#[error(
    "duplicate tool registration '{tool_name}': existing source '{existing_source}', incoming source '{incoming_source}'"
)]
pub struct ToolRegistrationError {
    /// Duplicate tool name.
    pub tool_name: String,
    /// Source that already owns the registered name.
    pub existing_source: ToolContributionSource,
    /// Source that attempted the duplicate registration.
    pub incoming_source: ToolContributionSource,
}

const LEGACY_TOOL_REGISTRATION_SOURCE: &str = "legacy:unchecked";

/// A registry for dynamically managing agent tools.
///
/// Tools are registered under their [`AgentTool::name`] and can be retrieved,
/// listed, or have their inputs validated against their parameter schemas.
#[derive(Default)]
pub struct ToolRegistry {
    tools: HashMap<String, Arc<dyn AgentTool>>,
    contribution_sources: HashMap<String, ToolContributionSource>,
    builtin_instances: HashSet<String>,
    command_output_tools: HashSet<String>,
    cleanup_owners: Vec<Arc<dyn super::ToolCleanupOwner>>,
}

impl ToolRegistry {
    /// Retained cleanup owners, including tools replaced through registration.
    /// Composition roots snapshot these after registration and before dispatch.
    /// Holding these handles does not seal, cancel or authorize any operation.
    pub fn cleanup_receipts(&self) -> Vec<Arc<dyn super::ToolCleanupOwner>> {
        self.cleanup_owners.clone()
    }

    fn retain_cleanup_owner(&mut self, tool: &dyn AgentTool) {
        if let Some(owner) = tool.cleanup_receipt()
            && !self
                .cleanup_owners
                .iter()
                .any(|existing| Arc::ptr_eq(existing, &owner))
        {
            self.cleanup_owners.push(owner);
        }
    }

    /// Creates a new empty tool registry.
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a tool in the registry, replacing any existing tool with the
    /// same name.
    ///
    /// This historical unchecked API remains temporarily source-compatible
    /// during I158 migration. New product composition should use
    /// [`register_contribution`](Self::register_contribution).
    pub fn register(&mut self, tool: Arc<dyn AgentTool>) {
        self.register_caller(tool, false);
    }

    fn register_caller(&mut self, tool: Arc<dyn AgentTool>, command_output: bool) {
        self.retain_cleanup_owner(tool.as_ref());
        let name = tool.name().to_owned();
        self.builtin_instances.remove(&name);
        if command_output {
            self.command_output_tools.insert(name.clone());
        } else {
            self.command_output_tools.remove(&name);
        }
        self.contribution_sources.remove(&name);
        self.tools.insert(name, tool);
    }

    /// Registers a caller-owned foreground command wrapper for turn-local output paging.
    ///
    /// The host must provide safe model, display and persistence projections and a
    /// complete permission profile. This grants no built-in identity or permission.
    /// Replacing the registration via [`Self::register`] clears the opt-in.
    pub fn register_command_output_tool(&mut self, tool: Arc<dyn AgentTool>) {
        self.register_caller(tool, true);
    }

    /// Whether the winning host registration opted into command output paging.
    #[must_use]
    pub fn is_command_output_tool(&self, name: &str) -> bool {
        self.command_output_tools.contains(name)
    }

    /// Registers one explicitly sourced contribution without replacing an
    /// existing tool.
    ///
    /// A duplicate returns both source identities and leaves the current
    /// registry entry unchanged.
    pub fn register_contribution(
        &mut self,
        contribution: ToolContribution,
    ) -> Result<(), ToolRegistrationError> {
        let ToolContribution { source, tool } = contribution;
        let tool_name = tool.name().to_owned();

        if let Some(existing_source) = self.registered_source(&tool_name) {
            return Err(ToolRegistrationError {
                tool_name,
                existing_source,
                incoming_source: source,
            });
        }

        self.retain_cleanup_owner(tool.as_ref());
        self.contribution_sources.insert(tool_name.clone(), source);
        self.tools.insert(tool_name, tool);
        Ok(())
    }

    /// Registers a contribution batch transactionally.
    ///
    /// The complete batch is checked against the current registry and against
    /// earlier entries in the same iteration order before any tool is inserted.
    /// On the first duplicate, the registry remains unchanged.
    pub fn register_contributions(
        &mut self,
        contributions: impl IntoIterator<Item = ToolContribution>,
    ) -> Result<(), ToolRegistrationError> {
        let contributions = contributions.into_iter().collect::<Vec<_>>();
        let mut pending_sources = HashMap::<String, ToolContributionSource>::new();

        for contribution in &contributions {
            let tool_name = contribution.name().to_owned();
            if let Some(existing_source) = self.registered_source(&tool_name) {
                return Err(ToolRegistrationError {
                    tool_name,
                    existing_source,
                    incoming_source: contribution.source().clone(),
                });
            }
            if let Some(existing_source) = pending_sources.get(&tool_name) {
                return Err(ToolRegistrationError {
                    tool_name,
                    existing_source: existing_source.clone(),
                    incoming_source: contribution.source().clone(),
                });
            }
            pending_sources.insert(tool_name, contribution.source().clone());
        }

        for ToolContribution { source, tool } in contributions {
            self.retain_cleanup_owner(tool.as_ref());
            let tool_name = tool.name().to_owned();
            self.contribution_sources.insert(tool_name.clone(), source);
            self.tools.insert(tool_name, tool);
        }
        Ok(())
    }

    /// Registers product-owned built-in implementations for model-assisted review.
    ///
    /// This is an explicit composition-root trust decision, not source/name inference.
    /// Call only with implementations and wrappers owned by the product. Plugin, MCP
    /// and embedder-supplied tools must use ordinary registration. This designation
    /// grants no permission: policy and invocation-local admission remain mandatory.
    /// A failed batch changes neither registrations nor built-in designations.
    pub fn register_builtin_contributions(
        &mut self,
        contributions: impl IntoIterator<Item = ToolContribution>,
    ) -> Result<(), ToolRegistrationError> {
        let contributions = contributions.into_iter().collect::<Vec<_>>();
        let names = contributions
            .iter()
            .map(|contribution| contribution.name().to_owned())
            .collect::<Vec<_>>();
        self.register_contributions(contributions)?;
        self.builtin_instances.extend(names);
        Ok(())
    }

    /// Replaces an existing built-in instance with host-configured implementation.
    /// This is a trusted composition API, never a model/plugin registration route.
    pub fn replace_builtin(&mut self, tool: Arc<dyn AgentTool>) -> Result<(), ToolError> {
        let name = tool.name().to_owned();
        if !self.is_builtin_instance(&name) {
            return Err(ToolError::ToolNotFound(name));
        }
        let source = self.contribution_sources.get(&name).cloned();
        self.register(tool);
        self.builtin_instances.insert(name.clone());
        if let Some(source) = source {
            self.contribution_sources.insert(name, source);
        }
        Ok(())
    }

    /// Reports explicit product ownership of the currently registered instance.
    /// Ordinary replacement clears this designation, even for an identical name.
    #[must_use]
    pub fn is_builtin_instance(&self, name: &str) -> bool {
        self.builtin_instances.contains(name)
    }

    fn registered_source(&self, tool_name: &str) -> Option<ToolContributionSource> {
        self.tools.contains_key(tool_name).then(|| {
            self.contribution_sources
                .get(tool_name)
                .cloned()
                .unwrap_or_else(|| ToolContributionSource::new(LEGACY_TOOL_REGISTRATION_SOURCE))
        })
    }

    /// Retrieves a tool by name, or `None` if not registered.
    pub fn get(&self, name: &str) -> Option<&dyn AgentTool> {
        self.tools.get(name).map(|t| t.as_ref())
    }

    /// Returns a weak identity handle for the currently registered instance.
    ///
    /// Comparing handles with `Weak::ptr_eq` detects same-name replacement without
    /// retaining tool resources. A handle is process-local, not durable provenance
    /// or permission to execute a tool.
    pub fn instance_handle(&self, name: &str) -> Option<std::sync::Weak<dyn AgentTool>> {
        self.tools.get(name).map(Arc::downgrade)
    }

    /// Returns a list of all registered tools.
    pub fn list(&self) -> Vec<&dyn AgentTool> {
        self.tools.values().map(|t| t.as_ref()).collect()
    }

    /// Validates that the given input conforms to the tool's parameter schema.
    ///
    /// Returns `Ok(())` if the tool exists and the input is an object, or
    /// `Err(ToolError)` if the tool is not found or the input is invalid.
    ///
    /// This performs a basic structural check (input must be a JSON object).
    /// Full JSON Schema validation can be added later via the `jsonschema` crate.
    pub fn validate_input(&self, name: &str, input: &Value) -> Result<(), ToolError> {
        let tool = self
            .get(name)
            .ok_or_else(|| ToolError::ToolNotFound(name.to_owned()))?;

        let params = tool.parameters();

        // Basic validation: input must be an object
        if !input.is_object() {
            return Err(ToolError::InvalidInput(format!(
                "expected object for tool '{name}', got {}",
                input_type_name(input)
            )));
        }

        // Check required fields if the schema specifies them
        if let Some(schema_obj) = params.as_object()
            && let Some(Value::Array(required)) = schema_obj.get("required")
            && let Some(input_obj) = input.as_object()
        {
            for req in required {
                if let Some(req_key) = req.as_str()
                    && !input_obj.contains_key(req_key)
                {
                    return Err(ToolError::InvalidInput(format!(
                        "missing required field '{req_key}' for tool '{name}'"
                    )));
                }
            }
        }

        Ok(())
    }
}

/// Returns a human-readable type name for a JSON value.
fn input_type_name(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

#[cfg(test)]
mod cleanup_tests {
    use super::*;
    use crate::tool::{ToolCleanupError, ToolCleanupOwner, ToolCleanupReceipt, ToolResult};
    use std::sync::atomic::{AtomicBool, Ordering};

    #[derive(Default)]
    struct Owner(AtomicBool);

    #[async_trait::async_trait]
    impl ToolCleanupReceipt for Owner {
        async fn wait(&self, _: std::time::Duration) -> Result<(), ToolCleanupError> {
            Ok(())
        }
    }
    impl ToolCleanupOwner for Owner {
        fn seal(&self) {
            self.0.store(true, Ordering::SeqCst);
        }
    }
    struct Tool(Arc<Owner>);
    #[async_trait::async_trait]
    impl AgentTool for Tool {
        fn name(&self) -> &str {
            "replacement"
        }
        fn description(&self) -> &str {
            "fixture"
        }
        fn parameters(&self) -> Value {
            serde_json::json!({"type":"object"})
        }
        fn cleanup_receipt(&self) -> Option<Arc<dyn ToolCleanupOwner>> {
            Some(self.0.clone())
        }
        async fn execute(&self, _: Value) -> ToolResult {
            ToolResult::success("fixture")
        }
    }

    #[test]
    fn replacement_retains_prior_owner_and_deduplicates_shared_owner() {
        let first = Arc::new(Owner::default());
        let second = Arc::new(Owner::default());
        let mut registry = ToolRegistry::new();
        registry.register(Arc::new(Tool(first.clone())));
        registry.register(Arc::new(Tool(second.clone())));
        registry.register(Arc::new(Tool(second.clone())));
        let retained = registry.cleanup_receipts();
        assert_eq!(retained.len(), 2);
        drop(registry);
        assert!(!first.0.load(Ordering::SeqCst));
        assert!(!second.0.load(Ordering::SeqCst));
        for owner in retained {
            owner.seal();
        }
        assert!(first.0.load(Ordering::SeqCst));
        assert!(second.0.load(Ordering::SeqCst));
    }
}

#[cfg(test)]
#[path = "registry_builtin_tests.rs"]
mod builtin_tests;
