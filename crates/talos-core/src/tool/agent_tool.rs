use std::collections::HashSet;

use async_trait::async_trait;
use serde_json::Value;

use crate::background_job::{BackgroundJobPermit, ToolExecutionAdmission};

use super::{
    ToolBackend, ToolExecutionAuthorization, ToolExecutionOutput, ToolFamily, ToolNature,
    ToolPermissionFacet, ToolProvenance, ToolResult, ToolResultProjection,
};

/// Host-owned Computer access for one live user submission. The Agent
/// revokes it on withdrawal, new steering input, failure and turn exit.
/// Creating the handle must not enumerate applications or grant access.
/// These synchronous callbacks must return promptly without blocking,
/// including when shutdown runs concurrently with an approval. The host
/// must check revocation again at dispatch.
pub trait ComputerTask: Send + Sync {
    /// Narrow the tool schema to the live binding and the current model.
    /// The host must also enforce these limits at admission. By default the
    /// original schema stays in effect.
    fn parameters_for_model(&self, _image_input: bool) -> Option<Value> {
        None
    }

    /// Prepare one original model request without touching the desktop.
    fn prepare(
        self: std::sync::Arc<Self>,
        original: &[u8],
    ) -> Result<Box<dyn super::PreparedToolInvocation>, super::PreparedInvocationError>;

    /// Stop pending reviews and prevent further dispatch, including through
    /// previously issued grants. Safe to repeat from another thread.
    fn revoke(&self);

    /// Report a terminal refusal, expiry or withdrawal to the turn owner.
    fn revoked(&self) -> bool;
}

/// A pluggable agent tool that can be registered and invoked dynamically.
///
/// Implementors must provide a name, description, parameter schema, and
/// execution logic. The trait is object-safe and can be used as
/// `dyn AgentTool` behind an `Arc`.
#[async_trait]
pub trait AgentTool: Send + Sync {
    /// Returns the stable owner handle for bounded cancellation/shutdown cleanup.
    /// Composition roots retain it before dispatch and across registry replacement.
    /// Wrappers must forward the inner handle. None preserves legacy behavior and
    /// makes no claim that this tool provides managed cleanup evidence.
    fn cleanup_receipt(&self) -> Option<std::sync::Arc<dyn super::ToolCleanupOwner>> {
        None
    }

    /// Activates host-bound workspace state when this runtime starts executing.
    /// Only trusted built-in instances may supply this composition lifecycle hook.
    fn activate_session_workspace(&self) -> Result<(), String> {
        Ok(())
    }

    /// Returns the unique name of this tool.
    fn name(&self) -> &str;

    /// Returns a human-readable description of what this tool does.
    fn description(&self) -> &str;

    /// Returns the JSON Schema describing the expected input parameters.
    ///
    /// The default implementation uses `schemars` to generate a schema from
    /// the associated `Parameters` type. Override this method to provide a
    /// custom schema.
    fn parameters(&self) -> Value;

    /// Opts into invocation-bound network execution. Unmigrated tools retain their old path.
    fn requires_network_invocation(&self) -> bool {
        false
    }

    /// Prepares validated input/configuration locally, with no HTTP, DNS or probes.
    /// Required tools and their wrappers must provide this path; missing preparation fails closed.
    fn prepare_network_invocation(
        &self,
        _input: &Value,
    ) -> Result<
        Option<Box<dyn super::PreparedNetworkToolInvocation>>,
        super::ToolNetworkPreparationError,
    > {
        Ok(None)
    }

    /// Requires original provider argument evidence and a separate prepared invocation path.
    /// Ordinary tools retain the existing parsed-JSON dispatch by default.
    fn requires_original_invocation(&self) -> bool {
        false
    }

    /// Admits original transport arguments into a separately authorized one-shot route.
    /// Default deny keeps existing tools and unmigrated wrappers off this protected path.
    async fn prepare_original_invocation(
        &self,
        _arguments: super::BrowserRawArguments,
    ) -> Result<Box<dyn super::PreparedToolInvocation>, super::PreparedInvocationError> {
        Err(super::PreparedInvocationError::Denied)
    }

    /// An optional session-selected Computer binding. Static tools return None.
    /// A selection proxy always returns Some, using an empty weak reference
    /// when disabled. The agent pins the instance for the turn without keeping
    /// it alive. This grants no permission. The selected tool must require
    /// original arguments and independently enforce revocation at dispatch.
    fn session_computer(&self) -> Option<std::sync::Weak<dyn AgentTool>> {
        None
    }

    /// Initial model-facing application request for an opt-in Computer
    /// profile, before any task authority exists. Defaults to static parameters.
    fn computer_access_schema(&self, _image_input: bool) -> Option<Value> {
        None
    }

    /// Start an optional task-scoped Computer route on the pinned tool.
    /// The opaque session ID is stable for one Agent instance. A local
    /// setup must reject reuse by another session, even between turns.
    /// Manual and injected per-operation tools retain their existing path.
    fn begin_computer_task(
        &self,
        _session: uuid::Uuid,
    ) -> Option<std::sync::Arc<dyn ComputerTask>> {
        None
    }

    /// Prepare original desktop transport bytes. Composition must pass the unmodified
    /// provider payload; unadapted tools and wrappers deny this route.
    async fn prepare_computer_invocation(
        &self,
        _original: &[u8],
    ) -> Result<Box<dyn super::PreparedToolInvocation>, super::PreparedInvocationError> {
        Err(super::PreparedInvocationError::Denied)
    }

    /// Selects and validates the execution mode before permission evaluation.
    ///
    /// Schema validation remains owned by [`ToolRegistry`](super::ToolRegistry).
    /// Tools use this hook only for constraints that must fail before an
    /// approval/grant can be installed, such as unsupported background process
    /// shapes or platforms. The default preserves existing behavior.
    fn execution_admission(&self, _input: &Value) -> Result<ToolExecutionAdmission, String> {
        Ok(ToolExecutionAdmission::Foreground)
    }

    /// Prepares a normal parsed-input operation before permission evaluation.
    ///
    /// The default preserves the existing route. Tools whose effects depend on
    /// repository or other mutable state can return one owned operation that
    /// supplies the reviewed facets and is consumed at execution. Prepared
    /// operations require a permission-aware composition root.
    fn prepare_normalized_invocation(
        &self,
        _input: &Value,
    ) -> Result<Option<Box<dyn super::PreparedNormalToolInvocation>>, String> {
        Ok(None)
    }

    /// Prepares with provenance supplied by the trusted dispatch entrypoint.
    /// The default preserves legacy preparation; migrated tools retain this
    /// source in their exact execution proof rather than reading caller JSON.
    fn prepare_normalized_with_provenance(
        &self,
        input: &Value,
        _provenance: ToolProvenance,
    ) -> Result<Option<Box<dyn super::PreparedNormalToolInvocation>>, String> {
        self.prepare_normalized_invocation(input)
    }

    /// Commits a semantically admitted background execution after permission succeeds.
    ///
    /// Only tools with an explicit background contract override this method. The default fails
    /// closed so remote or standalone composition roots cannot start unmanaged processes.
    async fn execute_background_authorized_with_output(
        &self,
        _input: Value,
        _permit: Box<dyn BackgroundJobPermit>,
        _authorizations: &[ToolExecutionAuthorization],
    ) -> ToolExecutionOutput {
        ToolExecutionOutput::error("background execution is not supported for this tool")
    }

    /// Executes the tool with the given input and returns a result.
    ///
    /// The `input` is expected to conform to the schema returned by
    /// [`parameters`](Self::parameters).
    async fn execute(&self, input: Value) -> ToolResult;

    /// Executes with concrete authorizations produced by a permission-aware
    /// composition root.
    ///
    /// Most tools do not need a path capability and retain their existing
    /// behavior. File tools override this method to validate external paths.
    async fn execute_authorized(
        &self,
        input: Value,
        _authorizations: &[ToolExecutionAuthorization],
    ) -> ToolResult {
        self.execute(input).await
    }

    /// Executes with concrete authorizations and returns an output that
    /// may carry a provider-neutral continuation artifact (ADR-051).
    ///
    /// The default implementation delegates to [`execute_authorized`]
    /// and returns the result with no continuation parts. Tools that
    /// produce one-shot provider artifacts (e.g. `read_image`) override
    /// this method.
    ///
    /// Permission wrappers MUST forward this method after obtaining the
    /// same authorizations they would use for [`execute_authorized`].
    async fn execute_authorized_with_output(
        &self,
        input: Value,
        authorizations: &[ToolExecutionAuthorization],
    ) -> ToolExecutionOutput {
        ToolExecutionOutput::from_result(self.execute_authorized(input, authorizations).await)
    }

    /// Supplies a gate borrowed from the current admitted HTTP invocation.
    /// Only the three native HTTP tools consume this gate. Hosts without one
    /// retain their existing entry points, which cannot follow HTTP 302.
    async fn execute_with_http_redirects(
        &self,
        input: Value,
        authorizations: &[ToolExecutionAuthorization],
        _gate: &dyn super::ToolHttpRedirectGate,
    ) -> ToolExecutionOutput {
        self.execute_authorized_with_output(input, authorizations)
            .await
    }

    /// Executes the tool and returns an output that may carry a
    /// provider-neutral continuation artifact (ADR-051).
    ///
    /// The default implementation delegates to [`execute`] and returns
    /// no continuation parts. Permission wrappers override this to
    /// perform the same approval flow as [`execute`] and return the
    /// full [`ToolExecutionOutput`] including any continuation parts
    /// produced by the inner tool's [`execute_authorized_with_output`].
    async fn execute_with_output(&self, input: Value) -> ToolExecutionOutput {
        ToolExecutionOutput::from_result(self.execute(input).await)
    }

    /// Returns the observer-safe form of a tool input.
    ///
    /// Execution and permission evaluation always receive the original input.
    /// This projection is used only for UI events, approval presentation, and
    /// durable replay. The default preserves the complete input.
    fn project_input(&self, input: &Value) -> Value {
        input.clone()
    }

    /// Splits one execution result into model, display, and persistence views.
    ///
    /// The default keeps existing tools fully backward compatible.
    fn project_result(&self, result: &ToolResult) -> ToolResultProjection {
        ToolResultProjection::shared(result.content.clone())
    }

    /// Explicitly permit a recovery view when model and persistence text differ.
    ///
    /// Called only for a live, provenance-verified model-facing result. Returning
    /// text does not bypass session persistence policy or private-token filtering.
    /// A different permitted view is retained in a bounded versioned receipt,
    /// bound to the final stored result. Default refusal prevents model-only data from
    /// acquiring persistence permission merely because the model observed it.
    fn recovery_projection(&self, _result: &ToolResult) -> Option<String> {
        None
    }

    /// Whether this registered implementation produces native Todo display geometry.
    ///
    /// Defaults to false, including for extensions with a Todo-like name. Only native
    /// Todo producers and known wrappers forwarding their inner producer opt in.
    /// This grants no execution or permission authority; content must still validate.
    fn produces_todo_presentation(&self) -> bool {
        false
    }

    /// Returns concrete transient strings that may appear only in the active
    /// provider context and must be removed from observer projections.
    fn model_private_tokens(&self, _result: &ToolResult) -> Vec<String> {
        Vec::new()
    }

    /// Returns whether this tool is read-only (does not modify external state).
    ///
    /// The default implementation returns `false`. Override for tools that
    /// only read data (e.g., file readers, web fetchers).
    fn is_read_only(&self) -> bool {
        false
    }

    fn nature(&self) -> ToolNature {
        if self.is_read_only() {
            ToolNature::Read
        } else {
            ToolNature::Write
        }
    }

    /// Returns the stable presentation family for this tool.
    fn family(&self) -> ToolFamily {
        ToolFamily::Extension
    }

    /// Returns whether this tool belongs to the always-on presentation set.
    fn is_always_on(&self) -> bool {
        false
    }

    /// Returns conditional backends supported by this tool.
    ///
    /// Tools with no conditional execution paths should rely on the default
    /// empty list.
    fn conditional_backends(&self) -> Vec<ToolBackend> {
        Vec::new()
    }

    /// Returns the backend selected by this concrete input, if any.
    ///
    /// The agent runtime checks this value against the presentation policy
    /// before permission evaluation or execution. Returning `None` means the
    /// tool is using its base path.
    fn backend_for_input(&self, _input: &Value) -> Option<String> {
        None
    }

    /// Returns a model-facing description for the disclosed backend set.
    fn description_for_backends(&self, _backends: &HashSet<String>) -> String {
        self.description().to_string()
    }

    /// Returns an input schema for the disclosed backend set.
    fn parameters_for_backends(&self, _backends: &HashSet<String>) -> Value {
        self.parameters()
    }

    /// Returns the permission facets touched by this concrete invocation.
    ///
    /// Tools that only touch one risk surface can rely on the default
    /// single-facet profile derived from [`nature`](Self::nature). Hybrid tools
    /// should override this to expose every relevant risk surface.
    fn permission_profile(&self, _input: &Value) -> Vec<ToolPermissionFacet> {
        vec![ToolPermissionFacet::new(self.nature())]
    }

    /// Returns the tool-owned working directory used for execution, when known.
    ///
    /// This is trusted implementation metadata, not a caller-supplied argument or a
    /// permission grant. Wrappers must forward it without substituting a workspace
    /// default. Consumers must still validate and bind the directory before admission;
    /// `None` means that no execution-directory guarantee is available.
    fn execution_working_directory(&self) -> Option<std::path::PathBuf> {
        None
    }

    /// Returns all initial execution directories selected by this exact input.
    ///
    /// Input-dependent process tools must override this using their execution
    /// parser and resolver. `None` means resolution failed; an empty list means
    /// the tool does not execute in a filesystem directory. This is review
    /// metadata, not confinement or authority over child-process directory changes.
    /// Wrappers must forward both the input and result unchanged.
    fn invocation_execution_directories(&self, _input: &Value) -> Option<Vec<std::path::PathBuf>> {
        Some(self.execution_working_directory().into_iter().collect())
    }

    /// Returns implementation-owned configuration for exact invocation review.
    ///
    /// This metadata grants no trust or permission. Admission must separately verify
    /// built-in registration and bind this complete value with the execution input.
    /// Wrappers must forward it unchanged; `None` leaves this review unavailable.
    fn invocation_review_configuration(&self) -> Option<Value> {
        None
    }

    fn summary_fields(&self) -> &'static [&'static str] {
        &[]
    }

    /// Returns the provenance of this tool.
    ///
    /// The default implementation returns [`ToolProvenance::Native`].
    /// Override for tools that live in another process or behind a
    /// network boundary (e.g., MCP remote tools) so consumers can
    /// render an origin marker in the UI.
    fn provenance(&self) -> ToolProvenance {
        ToolProvenance::Native
    }
}
