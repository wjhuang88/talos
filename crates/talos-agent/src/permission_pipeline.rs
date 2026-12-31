//! Agent-owned permission evaluation, approval and admission pipeline.

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use futures_util::FutureExt;
use talos_core::ApprovalChoice;
use talos_core::tool::{
    ToolExecutionAuthorization, ToolNetworkAuthority, ToolNetworkManifest, ToolPermissionFacet,
    ToolProvenance,
};
use talos_permission::{
    GrantPreview, GrantSource, InteractionCapability, PermissionContext, PermissionDecision,
    PermissionDecisionSource, PermissionInvocation, PermissionMode, PermissionOutcome,
    PermissionRequest, PermissionRuleSource, PermissionSessionState, PermissionStateSnapshot,
};
use thiserror::Error;
use tokio::time::{Instant, timeout_at};

tokio::task_local! {
    pub(crate) static REVIEW_CALL_ID: String;
}

tokio::task_local! {
    static REVIEW_SESSION_ID: String;
}

/// Opaque permission session ID and SHA-256 of the product tool call ID.
/// Available synchronously within the current permission review callback.
pub fn review_correlation() -> Option<(String, String)> {
    use sha2::{Digest, Sha256};
    let session = REVIEW_SESSION_ID.try_with(Clone::clone).ok()?;
    let call = REVIEW_CALL_ID
        .try_with(|id| {
            Sha256::digest(id.as_bytes())
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect::<String>()
        })
        .ok()?;
    Some((session, call))
}

/// Normalizes the exact value shared by permission evaluation and execution.
#[must_use]
pub fn normalize_permission_input(tool_name: &str, input: serde_json::Value) -> serde_json::Value {
    crate::helpers::normalize_tool_input(tool_name, input)
}

/// Produces a structure-only projection for permission hooks and logs.
///
/// Authorization and execution retain the exact normalized input. This projection deliberately
/// removes every caller-provided value so hooks and logs cannot observe raw arguments, secrets, or
/// concrete resource paths. Approval resolvers instead receive the tool-defined safe presentation
/// projection supplied in [`PermissionAuthorizationRequest::presentation_input`].
#[must_use]
pub fn project_permission_input(input: &serde_json::Value) -> serde_json::Value {
    match input {
        serde_json::Value::Object(fields) => serde_json::Value::Object(
            fields
                .keys()
                .map(|key| {
                    (
                        key.clone(),
                        serde_json::Value::String("<redacted>".to_owned()),
                    )
                })
                .collect(),
        ),
        serde_json::Value::Array(values) => {
            serde_json::json!({"kind": "array", "length": values.len()})
        }
        _ => serde_json::Value::String("<redacted>".to_owned()),
    }
}

/// Approval request projected from an evaluated, normalized tool request.
#[derive(Debug, Clone)]
pub struct PermissionApprovalRequest {
    /// Tool name being approved.
    pub tool_name: String,
    /// Trusted tool provenance captured by the authoritative pipeline.
    pub provenance: ToolProvenance,
    /// Safe presentation projection; not used for authorization identity.
    pub arguments: serde_json::Value,
    /// Bounded summary fields for a local approval surface.
    pub summary_fields: Vec<String>,
    /// Exact capability-relative Session preview.
    pub preview: GrantPreview,
    /// Redaction-safe state binding captured at evaluation time.
    pub binding: PermissionBinding,
}

/// Opaque permission state identity supplied to bounded approval adapters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PermissionBinding {
    /// In-memory Session identity.
    pub session_id: String,
    /// Monotonic state generations in policy/mode/workspace order.
    pub revisions: [u64; 6],
    /// Evaluation mode.
    pub mode: PermissionMode,
    /// Whether a human approval surface is available.
    pub interaction: InteractionCapability,
}

/// Exact authorization inputs owned by the Agent permission pipeline.
pub struct PermissionAuthorizationRequest<'a> {
    /// Registered tool name.
    pub tool_name: &'a str,
    /// Tool implementation provenance.
    pub provenance: ToolProvenance,
    /// Permission facets derived from the normalized input.
    pub profile: &'a [ToolPermissionFacet],
    /// Exact normalized input shared with execution.
    pub input: &'a serde_json::Value,
    /// Safe presentation projection for an approval surface.
    pub presentation_input: serde_json::Value,
    /// Bounded fields highlighted by an approval surface.
    pub summary_fields: Vec<String>,
    /// Total remaining permission-pipeline budget.
    pub deadline: Duration,
}

/// Retained network evidence constructed by dispatch for a registered built-in instance.
pub struct BuiltinNetworkReviewEvidence<'a> {
    input: &'a serde_json::Value,
    profile: &'a [ToolPermissionFacet],
    manifest: &'a ToolNetworkManifest,
}

impl BuiltinNetworkReviewEvidence<'_> {
    /// Exact normalized execution input; private assessment material, not display text.
    pub fn input(&self) -> &serde_json::Value {
        self.input
    }
    /// Complete evaluated facets, all of which must be admitted together.
    pub fn profile(&self) -> &[ToolPermissionFacet] {
        self.profile
    }
    /// Retained transport-enforced network plan.
    pub fn manifest(&self) -> &ToolNetworkManifest {
        self.manifest
    }
}

enum InvocationReviewSource<'a> {
    Network(&'a ToolNetworkManifest, bool),
    UnregisteredPreparedInvocation,
    Builtin(&'a str, Option<&'a serde_json::Value>),
    CommandOutput {
        builtin: Option<(&'a str, Option<&'a serde_json::Value>)>,
        expected: &'a mut PermissionStateSnapshot,
    },
    FileMutation(&'a talos_core::tool::PreparedFileMutationEvidence),
}

/// Private file-change evidence supplied only for a registered built-in instance.
pub struct BuiltinFileMutationReviewEvidence<'a> {
    input: &'a serde_json::Value,
    profile: &'a [ToolPermissionFacet],
    mutation: &'a talos_core::tool::PreparedFileMutationEvidence,
}

impl BuiltinFileMutationReviewEvidence<'_> {
    /// Exact normalized execution arguments, not a display projection.
    pub fn input(&self) -> &serde_json::Value {
        self.input
    }
    /// Complete permission profile to admit atomically.
    pub fn profile(&self) -> &[ToolPermissionFacet] {
        self.profile
    }
    /// Complete before/after content bound to the retained prepared operation.
    pub fn mutation(&self) -> &talos_core::tool::PreparedFileMutationEvidence {
        self.mutation
    }
}

/// Evidence constructed only by dispatch for an explicitly registered built-in.
pub struct BuiltinInvocationReviewEvidence<'a> {
    input: &'a serde_json::Value,
    profile: &'a [ToolPermissionFacet],
    description: &'a str,
    working_directory: Option<&'a std::path::Path>,
    configuration: Option<&'a serde_json::Value>,
}

impl BuiltinInvocationReviewEvidence<'_> {
    /// Frozen implementation configuration; absent evidence cannot enable broad review.
    pub fn configuration(&self) -> Option<&serde_json::Value> {
        self.configuration
    }
    /// Exact normalized execution arguments, never presentation projections.
    pub fn input(&self) -> &serde_json::Value {
        self.input
    }
    /// Complete permission facets evaluated atomically by the pipeline.
    pub fn profile(&self) -> &[ToolPermissionFacet] {
        self.profile
    }
    /// Description supplied by the registered implementation, not caller JSON.
    pub fn description(&self) -> &str {
        self.description
    }
    /// Implementation-supplied execution directory, when available.
    pub fn working_directory(&self) -> Option<&std::path::Path> {
        self.working_directory
    }
}

/// Origin of a fallback response. Each ordinary HTTP 302 requires
/// [`ApprovalAttribution::ObservedHuman`]. Attribution alone grants no permission.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ApprovalAttribution {
    /// A surface observed a human selecting this exact response.
    ObservedHuman,
    /// A legacy host returned a choice without proving a human interaction.
    LegacyHostUnknown,
    /// The surface could not obtain a response.
    Unavailable,
    /// The surface observed an explicit user cancellation.
    ExplicitUserCancellation,
}

/// An approval response with independently attributed origin.
///
/// Unavailable and cancelled responses always deny. Redirect confirmation
/// also checks the origin of the response. Each decision still requires the
/// ordinary policy and scope checks and creates no reusable authority.
#[derive(Debug, Clone, PartialEq)]
pub struct ApprovalObservation {
    choice: ApprovalChoice,
    attribution: ApprovalAttribution,
}

impl ApprovalObservation {
    /// Records a choice observed at the actual human-input boundary.
    #[must_use]
    pub fn observed_human(choice: ApprovalChoice) -> Self {
        Self {
            choice,
            attribution: ApprovalAttribution::ObservedHuman,
        }
    }

    /// Preserves a legacy host choice without asserting human attribution.
    #[must_use]
    pub fn legacy(choice: ApprovalChoice) -> Self {
        Self {
            choice,
            attribution: ApprovalAttribution::LegacyHostUnknown,
        }
    }

    /// Records an unavailable surface without granting permission.
    #[must_use]
    pub fn unavailable() -> Self {
        Self {
            choice: ApprovalChoice::Deny,
            attribution: ApprovalAttribution::Unavailable,
        }
    }

    /// Records explicit user cancellation without granting permission.
    /// Dropping a caller's future is not evidence of this user action.
    #[must_use]
    pub fn user_cancelled() -> Self {
        Self {
            choice: ApprovalChoice::Deny,
            attribution: ApprovalAttribution::ExplicitUserCancellation,
        }
    }

    /// Returns the original response without upgrading its authority.
    #[must_use]
    pub fn choice(&self) -> &ApprovalChoice {
        &self.choice
    }

    /// Returns the independently recorded response origin.
    #[must_use]
    pub fn attribution(&self) -> ApprovalAttribution {
        self.attribution
    }

    /// Projects into the existing response contract for legacy callers.
    #[must_use]
    pub fn into_choice(self) -> ApprovalChoice {
        self.choice
    }
}

pub mod human_once;

mod http_redirect;
pub(crate) use http_redirect::HttpRedirectGate;

/// Surface adapter that resolves an already-evaluated `Ask`.
#[async_trait]
pub trait ApprovalResolver: Send + Sync {
    /// Request one human response for a server-selected destination.
    /// Unattributed legacy responses will not be accepted by the caller.
    async fn resolve_http_redirect(
        &self,
        request: PermissionApprovalRequest,
        remaining: Duration,
    ) -> Result<ApprovalObservation, ApprovalResolverError> {
        self.resolve_observed(request, remaining, None).await
    }

    /// Resolves while retaining response attribution for advisory history.
    ///
    /// Existing adapters preserve their exact legacy call path and remain unknown
    /// rather than being assumed human. An explanation is passed through unchanged.
    async fn resolve_observed(
        &self,
        request: PermissionApprovalRequest,
        remaining: Duration,
        explanation: Option<&str>,
    ) -> Result<ApprovalObservation, ApprovalResolverError> {
        let choice = match explanation {
            Some(text) => {
                self.resolve_with_explanation(request, remaining, text)
                    .await?
            }
            None => self.resolve(request, remaining).await?,
        };
        Ok(ApprovalObservation::legacy(choice))
    }

    /// Reviews a trusted retained file mutation. Legacy surfaces preserve their
    /// ordinary exact-input approval behavior; this default adds no Auto allowance.
    async fn resolve_builtin_file_mutation(
        &self,
        request: PermissionApprovalRequest,
        evidence: BuiltinFileMutationReviewEvidence<'_>,
        remaining: Duration,
        auto_assessment_allowed: bool,
        user_intent: Option<&str>,
    ) -> Result<ApprovalChoice, ApprovalResolverError> {
        self.resolve_with_execution_context(
            request,
            evidence.input(),
            None,
            remaining,
            auto_assessment_allowed,
            user_intent,
        )
        .await
    }
    /// Reviews an ordinary product-owned invocation. This evidence does not assert
    /// transport isolation or a retained execution plan. Legacy adapters preserve
    /// their existing resolution behavior.
    async fn resolve_builtin_invocation(
        &self,
        request: PermissionApprovalRequest,
        evidence: BuiltinInvocationReviewEvidence<'_>,
        remaining: Duration,
        auto_assessment_allowed: bool,
        user_intent: Option<&str>,
    ) -> Result<ApprovalChoice, ApprovalResolverError> {
        self.resolve_with_execution_context(
            request,
            evidence.input,
            evidence.working_directory,
            remaining,
            auto_assessment_allowed,
            user_intent,
        )
        .await
    }
    /// Reviews a network invocation whose implementation ownership was explicitly
    /// registered by the product. Evidence is constructed only by the Agent pipeline.
    async fn resolve_builtin_network(
        &self,
        request: PermissionApprovalRequest,
        evidence: BuiltinNetworkReviewEvidence<'_>,
        remaining: Duration,
        auto_assessment_allowed: bool,
        user_intent: Option<&str>,
    ) -> Result<ApprovalChoice, ApprovalResolverError> {
        self.resolve_network_invocation(
            request,
            evidence.input,
            evidence.manifest,
            remaining,
            auto_assessment_allowed,
            user_intent,
        )
        .await
    }
    /// Reviews the retained network plan separately from caller-controlled arguments.
    ///
    /// The manifest describes transport-enforced destinations, not native implementation
    /// ownership. Implementors must establish eligibility independently and redact/bound
    /// private input before model review. Existing adapters preserve their resolution path.
    async fn resolve_network_invocation(
        &self,
        request: PermissionApprovalRequest,
        execution_input: &serde_json::Value,
        _manifest: &ToolNetworkManifest,
        remaining: Duration,
        auto_assessment_allowed: bool,
        user_intent: Option<&str>,
    ) -> Result<ApprovalChoice, ApprovalResolverError> {
        self.resolve_with_execution_input(
            request,
            execution_input,
            remaining,
            auto_assessment_allowed,
            user_intent,
        )
        .await
    }

    /// Reviews implementation-owned command evidence. Legacy adapters retain
    /// their human resolution path and do not acquire automatic command approval.
    async fn resolve_prepared_command(
        &self,
        request: PermissionApprovalRequest,
        _evidence: &talos_core::tool::PreparedCommandEvidence,
        remaining: Duration,
        _auto_assessment_allowed: bool,
        user_intent: Option<&str>,
    ) -> Result<ApprovalChoice, ApprovalResolverError> {
        self.resolve_with_auto_assessment(request, remaining, false, user_intent)
            .await
    }
    /// Observes bounded user-authored messages for presentation-only session context.
    fn observe_user_messages(&self, _messages: &[String]) {}

    /// Observes messages only when they belong to the resolver's permission session.
    /// The default preserves compatibility with existing surface resolvers.
    fn observe_user_messages_for_session(&self, _session_id: &str, messages: &[String]) {
        self.observe_user_messages(messages);
    }

    /// Resolves only the bounded approval scope; policy and execution remain Agent-owned.
    async fn resolve(
        &self,
        request: PermissionApprovalRequest,
        remaining: Duration,
    ) -> Result<ApprovalChoice, ApprovalResolverError>;

    /// Resolves an approval with the authoritative pipeline's automatic-assessment eligibility.
    ///
    /// Existing human-only resolvers can rely on this default. Automatic resolvers override it so
    /// a configured or explicit `Ask` remains a human checkpoint without extending the public
    /// [`PermissionApprovalRequest`] data contract.
    /// A false eligibility flag prohibits automatic approval. ADR-081 allows shell
    /// resolvers to assess advisably before retaining the required human checkpoint.
    async fn resolve_with_auto_assessment(
        &self,
        request: PermissionApprovalRequest,
        remaining: Duration,
        auto_assessment_allowed: bool,
        user_intent: Option<&str>,
    ) -> Result<ApprovalChoice, ApprovalResolverError> {
        let _ = (auto_assessment_allowed, user_intent);
        self.resolve(request, remaining).await
    }

    /// Resolves with the exact normalized execution input, separately from display arguments.
    ///
    /// The input is untrusted and may contain secrets. Implementors must redact and bound it
    /// before sending it to a model or diagnostic sink. Existing adapters retain their display
    /// projection and behavior through this compatibility default. A false eligibility flag
    /// still forbids automatic approval, even when advisory assessment is performed.
    async fn resolve_with_execution_input(
        &self,
        request: PermissionApprovalRequest,
        execution_input: &serde_json::Value,
        remaining: Duration,
        auto_assessment_allowed: bool,
        user_intent: Option<&str>,
    ) -> Result<ApprovalChoice, ApprovalResolverError> {
        let _ = execution_input;
        self.resolve_with_auto_assessment(request, remaining, auto_assessment_allowed, user_intent)
            .await
    }

    /// Resolves with a working directory supplied by the registered tool, never caller JSON.
    /// Missing context is unknown, not an implicit workspace-root assertion.
    async fn resolve_with_execution_context(
        &self,
        request: PermissionApprovalRequest,
        execution_input: &serde_json::Value,
        _working_directory: Option<&std::path::Path>,
        remaining: Duration,
        auto_assessment_allowed: bool,
        user_intent: Option<&str>,
    ) -> Result<ApprovalChoice, ApprovalResolverError> {
        self.resolve_with_execution_input(
            request,
            execution_input,
            remaining,
            auto_assessment_allowed,
            user_intent,
        )
        .await
    }

    /// Resolves with a bounded, sanitized advisory explanation for the human surface.
    /// This text carries no execution or grant authority. Older adapters retain their behavior.
    async fn resolve_with_explanation(
        &self,
        request: PermissionApprovalRequest,
        remaining: Duration,
        _explanation: &str,
    ) -> Result<ApprovalChoice, ApprovalResolverError> {
        self.resolve(request, remaining).await
    }

    /// Identifies the bounded source recorded for a Session grant.
    fn grant_source(&self) -> GrantSource {
        GrantSource::InteractiveHuman
    }
}

/// A bounded approval adapter failed without producing an approval choice.
#[derive(Debug, Clone, Error)]
#[error("{message}")]
pub struct ApprovalResolverError {
    message: String,
}

impl ApprovalResolverError {
    /// Creates a redaction-safe resolver failure.
    #[must_use]
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

/// Fail-closed errors from the Agent-owned permission pipeline.
#[derive(Debug, Error)]
pub enum PermissionPipelineError {
    /// Permission state could not be read or committed.
    #[error("permission state error: {0}")]
    State(String),
    /// No resolver was available for an Ask decision.
    #[error("approval required but no resolver is configured")]
    ResolverUnavailable,
    /// The resolver exceeded the remaining invocation budget.
    #[error("approval deadline exceeded")]
    DeadlineExceeded,
    /// The approval adapter failed or was cancelled.
    #[error("approval resolver failed closed: {0}")]
    Resolver(String),
    /// The resolver returned a denial or the approval channel closed.
    #[error("approval denied")]
    Denied(PermissionDecision),
}

impl PermissionPipelineError {
    /// Returns the final decision available to the final execution hook.
    #[must_use]
    pub fn decision(&self) -> Option<&PermissionDecision> {
        match self {
            Self::Denied(decision) => Some(decision),
            _ => None,
        }
    }

    /// Projects every pipeline failure to the final fail-closed hook decision.
    #[must_use]
    pub fn final_decision(&self) -> PermissionDecision {
        self.decision()
            .cloned()
            .unwrap_or_else(|| PermissionDecision::Deny("permission pipeline failed closed".into()))
    }
}

/// One Agent-owned authorization pipeline for a shared permission Session.
pub struct PermissionPipeline {
    state: Arc<PermissionSessionState>,
    context: PermissionContext,
    resolver: Option<Arc<dyn ApprovalResolver>>,
}

impl PermissionPipeline {
    /// Creates a pipeline around a composition-root-owned Session state.
    #[must_use]
    pub fn new(
        state: Arc<PermissionSessionState>,
        context: PermissionContext,
        resolver: Option<Arc<dyn ApprovalResolver>>,
    ) -> Self {
        Self {
            state,
            context,
            resolver,
        }
    }

    /// Returns the shared Session state used by this pipeline.
    #[must_use]
    pub fn state(&self) -> Arc<PermissionSessionState> {
        self.state.clone()
    }

    /// Attaches a surface resolver before the pipeline is shared.
    pub fn set_resolver(&mut self, resolver: Arc<dyn ApprovalResolver>) {
        self.resolver = Some(resolver);
        self.context =
            PermissionContext::new(self.context.mode(), InteractionCapability::Available);
    }

    /// Evaluates, resolves and admits one exact normalized request.
    /// Feeds bounded user-authored messages to the resolver without changing authorization input.
    pub fn observe_user_messages(&self, messages: &[String]) {
        if let Some(resolver) = self.resolver.as_ref() {
            resolver.observe_user_messages(messages);
        }
    }

    /// Feeds presentation context while binding it to this pipeline's session identity.
    pub fn observe_user_messages_for_session(&self, messages: &[String]) {
        let Ok(session_id) = self.state.session_id() else {
            return;
        };
        if let Some(resolver) = self.resolver.as_ref() {
            let stable_id = session_id.stable_id();
            resolver.observe_user_messages_for_session(&stable_id, messages);
        }
    }

    pub async fn authorize(
        &self,
        authorization: PermissionAuthorizationRequest<'_>,
    ) -> Result<Vec<ToolExecutionAuthorization>, PermissionPipelineError> {
        self.authorize_inner(authorization, None, None, None, None)
            .await?
            .into_paths()
    }

    /// Evaluates, resolves and admits one request with bounded current-turn intent available to
    /// contextual automatic assessors. The intent is never added to the approval request API.
    pub async fn authorize_with_user_intent(
        &self,
        authorization: PermissionAuthorizationRequest<'_>,
        user_intent: Option<&str>,
    ) -> Result<Vec<ToolExecutionAuthorization>, PermissionPipelineError> {
        self.authorize_inner(authorization, user_intent, None, None, None)
            .await?
            .into_paths()
    }

    /// Evaluates a request with trusted execution context supplied by its registered tool.
    pub async fn authorize_with_execution_context(
        &self,
        authorization: PermissionAuthorizationRequest<'_>,
        user_intent: Option<&str>,
        working_directory: Option<&std::path::Path>,
    ) -> Result<Vec<ToolExecutionAuthorization>, PermissionPipelineError> {
        self.authorize_inner(authorization, user_intent, working_directory, None, None)
            .await?
            .into_paths()
    }

    /// Legacy entrypoint: refuses preparation without a bound plan identity.
    pub async fn authorize_prepared_with_user_intent(
        &self,
        authorization: PermissionAuthorizationRequest<'_>,
        user_intent: Option<&str>,
    ) -> Result<talos_permission::AdmittedInvocation, PermissionPipelineError> {
        let _ = (authorization, user_intent);
        Err(PermissionPipelineError::State(
            "prepared plan identity required".into(),
        ))
    }

    /// Admits the exact prepared plan, including its trusted request provenance.
    pub async fn authorize_prepared_plan(
        &self,
        authorization: PermissionAuthorizationRequest<'_>,
        user_intent: Option<&str>,
        plan: &talos_core::tool::PreparedPlanIdentity,
    ) -> Result<talos_permission::AdmittedInvocation, PermissionPipelineError> {
        self.authorize_inner(authorization, user_intent, None, Some((plan, None)), None)
            .await?
            .into_prepared()
    }

    /// Admits a retained command with producer evidence bound to the same plan.
    ///
    /// The caller must trust the evidence producer. Agent registry dispatch only
    /// forwards command evidence from positively identified built-in instances;
    /// a native provenance label or matching tool name does not establish trust.
    pub async fn authorize_prepared_plan_with_evidence(
        &self,
        authorization: PermissionAuthorizationRequest<'_>,
        user_intent: Option<&str>,
        plan: &talos_core::tool::PreparedPlanIdentity,
        evidence: Option<&talos_core::tool::PreparedCommandEvidence>,
    ) -> Result<talos_permission::AdmittedInvocation, PermissionPipelineError> {
        if evidence.is_some_and(|evidence| !evidence.belongs_to(plan)) {
            return Err(PermissionPipelineError::State(
                "command evidence plan mismatch".into(),
            ));
        }
        self.authorize_inner(
            authorization,
            user_intent,
            None,
            Some((plan, evidence)),
            None,
        )
        .await?
        .into_prepared()
    }

    /// Admits a retained mutation with complete producer-owned before/after evidence.
    ///
    /// The caller must verify the producer is the registered builtin instance;
    /// names, provenance labels and remote payloads do not establish ownership.
    /// The evidence must belong to this exact prepared plan. Callers without
    /// trusted evidence must use ordinary prepared admission instead.
    pub async fn authorize_prepared_file_mutation(
        &self,
        authorization: PermissionAuthorizationRequest<'_>,
        user_intent: Option<&str>,
        plan: &talos_core::tool::PreparedPlanIdentity,
        evidence: &talos_core::tool::PreparedFileMutationEvidence,
    ) -> Result<talos_permission::AdmittedInvocation, PermissionPipelineError> {
        self.authorize_registered_file_mutation(authorization, user_intent, plan, evidence, true)
            .await
    }

    pub(crate) async fn authorize_registered_file_mutation(
        &self,
        authorization: PermissionAuthorizationRequest<'_>,
        user_intent: Option<&str>,
        plan: &talos_core::tool::PreparedPlanIdentity,
        evidence: &talos_core::tool::PreparedFileMutationEvidence,
        builtin: bool,
    ) -> Result<talos_permission::AdmittedInvocation, PermissionPipelineError> {
        if !evidence.belongs_to(plan) {
            return Err(PermissionPipelineError::State(
                "file mutation evidence plan mismatch".into(),
            ));
        }
        self.authorize_inner(
            authorization,
            user_intent,
            None,
            Some((plan, None)),
            builtin.then_some(InvocationReviewSource::FileMutation(evidence)),
        )
        .await?
        .into_prepared()
    }

    /// Approves and admits a protected network invocation with its trusted manifest.
    pub async fn authorize_network(
        &self,
        authorization: PermissionAuthorizationRequest<'_>,
        manifest: &ToolNetworkManifest,
        user_intent: Option<&str>,
    ) -> Result<Arc<dyn ToolNetworkAuthority>, PermissionPipelineError> {
        self.authorize_registered_network(authorization, manifest, user_intent, false)
            .await
    }

    pub(crate) async fn authorize_registered_network(
        &self,
        authorization: PermissionAuthorizationRequest<'_>,
        manifest: &ToolNetworkManifest,
        user_intent: Option<&str>,
        builtin: bool,
    ) -> Result<Arc<dyn ToolNetworkAuthority>, PermissionPipelineError> {
        match self
            .authorize_inner(
                authorization,
                user_intent,
                None,
                None,
                Some(InvocationReviewSource::Network(manifest, builtin)),
            )
            .await?
        {
            PermissionAdmission::Network(authority) => Ok(authority),
            _ => Err(PermissionPipelineError::State(
                "network admission unavailable".into(),
            )),
        }
    }

    /// Admits a builtin prepared invocation using producer-owned configuration.
    ///
    /// This is a trusted embedder entrypoint. The caller must establish registered
    /// builtin ownership and obtain configuration from that exact prepared operation,
    /// never from remote request metadata. Admission remains bound to `plan`.
    pub async fn authorize_prepared_builtin_invocation(
        &self,
        authorization: PermissionAuthorizationRequest<'_>,
        user_intent: Option<&str>,
        plan: &talos_core::tool::PreparedPlanIdentity,
        description: &str,
        configuration: &serde_json::Value,
    ) -> Result<talos_permission::AdmittedInvocation, PermissionPipelineError> {
        self.authorize_prepared_builtin_invocation_with_working_directory(
            authorization,
            user_intent,
            plan,
            description,
            configuration,
            None,
        )
        .await
    }

    /// Admits a builtin prepared invocation with its implementation-owned working directory.
    ///
    /// This additive entrypoint preserves the existing API while making the directory available
    /// to ordinary invocation review. The caller must obtain it from the same registered tool.
    pub async fn authorize_prepared_builtin_invocation_with_working_directory(
        &self,
        authorization: PermissionAuthorizationRequest<'_>,
        user_intent: Option<&str>,
        plan: &talos_core::tool::PreparedPlanIdentity,
        description: &str,
        configuration: &serde_json::Value,
        working_directory: Option<&std::path::Path>,
    ) -> Result<talos_permission::AdmittedInvocation, PermissionPipelineError> {
        self.authorize_registered_prepared_invocation(
            authorization,
            user_intent,
            plan,
            description,
            configuration,
            working_directory,
        )
        .await
    }

    pub(crate) async fn authorize_registered_prepared_invocation(
        &self,
        authorization: PermissionAuthorizationRequest<'_>,
        user_intent: Option<&str>,
        plan: &talos_core::tool::PreparedPlanIdentity,
        description: &str,
        configuration: &serde_json::Value,
        working_directory: Option<&std::path::Path>,
    ) -> Result<talos_permission::AdmittedInvocation, PermissionPipelineError> {
        self.authorize_inner(
            authorization,
            user_intent,
            working_directory,
            Some((plan, None)),
            Some(InvocationReviewSource::Builtin(
                description,
                Some(configuration),
            )),
        )
        .await?
        .into_prepared()
    }

    pub(crate) async fn authorize_unregistered_prepared_invocation(
        &self,
        authorization: PermissionAuthorizationRequest<'_>,
        user_intent: Option<&str>,
        plan: &talos_core::tool::PreparedPlanIdentity,
    ) -> Result<talos_permission::AdmittedInvocation, PermissionPipelineError> {
        self.authorize_inner(
            authorization,
            user_intent,
            None,
            Some((plan, None)),
            Some(InvocationReviewSource::UnregisteredPreparedInvocation),
        )
        .await?
        .into_prepared()
    }

    pub(crate) async fn authorize_registered_invocation(
        &self,
        authorization: PermissionAuthorizationRequest<'_>,
        user_intent: Option<&str>,
        working_directory: Option<&std::path::Path>,
        description: &str,
        configuration: Option<&serde_json::Value>,
    ) -> Result<Vec<ToolExecutionAuthorization>, PermissionPipelineError> {
        self.authorize_inner(
            authorization,
            user_intent,
            working_directory,
            None,
            Some(InvocationReviewSource::Builtin(description, configuration)),
        )
        .await?
        .into_paths()
    }

    // Chain the reader and original command through ordinary admission.
    // Only the approval performed by this admission may advance the fence.
    pub(crate) async fn authorize_command_output(
        &self,
        authorization: PermissionAuthorizationRequest<'_>,
        user_intent: Option<&str>,
        working_directory: Option<&std::path::Path>,
        builtin: Option<(&str, Option<&serde_json::Value>)>,
        expected: &mut PermissionStateSnapshot,
    ) -> Result<Vec<ToolExecutionAuthorization>, PermissionPipelineError> {
        self.authorize_inner(
            authorization,
            user_intent,
            working_directory,
            None,
            Some(InvocationReviewSource::CommandOutput { builtin, expected }),
        )
        .await?
        .into_paths()
    }

    async fn authorize_inner(
        &self,
        authorization: PermissionAuthorizationRequest<'_>,
        user_intent: Option<&str>,
        working_directory: Option<&std::path::Path>,
        prepared: Option<(
            &talos_core::tool::PreparedPlanIdentity,
            Option<&talos_core::tool::PreparedCommandEvidence>,
        )>,
        review_source: Option<InvocationReviewSource<'_>>,
    ) -> Result<PermissionAdmission, PermissionPipelineError> {
        // Never route a restricted stage through ordinary Allow, model assessment
        // or a resolver that can persist a session grant.
        if prepared.is_some_and(|(plan, _)| plan.requires_human_once()) {
            return Err(PermissionPipelineError::State(
                "prepared stage requires a trusted one-use human approval channel".into(),
            ));
        }
        let unregistered_prepared = matches!(
            review_source,
            Some(InvocationReviewSource::UnregisteredPreparedInvocation)
        );
        let mut output_fence = None;
        let (network_context, builtin_description, file_mutation) = match review_source {
            Some(InvocationReviewSource::CommandOutput { builtin, expected }) => {
                output_fence = Some(expected);
                (None, builtin, None)
            }
            Some(InvocationReviewSource::Network(manifest, builtin)) => {
                (Some((manifest, builtin)), None, None)
            }
            Some(InvocationReviewSource::Builtin(description, configuration)) => {
                (None, Some((description, configuration)), None)
            }
            Some(InvocationReviewSource::FileMutation(evidence)) => (None, None, Some(evidence)),
            None | Some(InvocationReviewSource::UnregisteredPreparedInvocation) => {
                (None, None, None)
            }
        };
        let network_manifest = network_context.map(|(manifest, _)| manifest);
        let PermissionAuthorizationRequest {
            tool_name,
            provenance,
            profile,
            input,
            presentation_input,
            summary_fields,
            deadline,
        } = authorization;
        let deadline_at = Instant::now() + deadline;
        ensure_before(deadline_at)?;
        let binding_snapshot = self
            .state
            .state_snapshot()
            .map_err(|error| PermissionPipelineError::State(error.to_string()))?;
        let mut request = PermissionRequest::new(tool_name, provenance.clone(), profile, input);
        if (builtin_description.is_some() || file_mutation.is_some())
            && matches!(tool_name, "read" | "write" | "edit" | "grep" | "glob")
        {
            request = request.with_ordinary_workspace_file();
        }
        if (builtin_description.is_some() || unregistered_prepared)
            && matches!(
                tool_name,
                "bash" | "powershell" | "exec" | "http_request" | "fetch_url" | "save_url"
            )
        {
            request = request.with_transitive_effects();
        }
        if let Some(manifest) = network_manifest {
            request = request.with_network_manifest(manifest);
        }
        let (invocation, evaluation_report) = self
            .state
            .try_begin_invocation_with_report(&request, &self.context)
            .map_err(|error| PermissionPipelineError::State(error.to_string()))?;
        ensure_before(deadline_at)?;

        // Confirm the evaluation started in the same Session revision as
        // the preceding gate. A stale approval proposal also fails admission.
        if let Some(expected) = output_fence.as_deref()
            && self.state.state_snapshot().as_ref().ok() != Some(expected)
        {
            return Err(PermissionPipelineError::State(
                "command output authorization changed".into(),
            ));
        }

        let pending = match invocation {
            PermissionInvocation::Allow(pending) => *pending,
            PermissionInvocation::Deny(decision) => {
                return Err(PermissionPipelineError::Denied(decision));
            }
            PermissionInvocation::Ask { once, session } => {
                let resolver = self
                    .resolver
                    .as_ref()
                    .ok_or(PermissionPipelineError::ResolverUnavailable)?;
                // Configuration-level Ask is the normal baseline for shell execution and may
                // proceed to the bounded model classifier. A user-created explicit Ask remains
                // a hard human checkpoint and must never be overridden by model assistance.
                let auto_assessment_allowed = !evaluation_report.facets().iter().any(|facet| {
                    facet.outcome() == PermissionOutcome::Ask
                        && matches!(
                            facet.source(),
                            PermissionDecisionSource::Rule {
                                rule_source: PermissionRuleSource::Explicit,
                                ..
                            }
                        )
                });
                let approval = PermissionApprovalRequest {
                    tool_name: tool_name.to_owned(),
                    provenance,
                    arguments: presentation_input,
                    summary_fields,
                    preview: session.preview().clone(),
                    binding: PermissionBinding {
                        session_id: binding_snapshot.session_id.stable_id(),
                        revisions: binding_snapshot.revisions.as_array(),
                        mode: self.context.mode(),
                        interaction: self.context.interaction(),
                    },
                };
                let remaining = deadline_at.saturating_duration_since(Instant::now());
                let resolver_future = if let Some(mutation) = file_mutation {
                    std::panic::AssertUnwindSafe(resolver.resolve_builtin_file_mutation(
                        approval,
                        BuiltinFileMutationReviewEvidence {
                            input,
                            profile,
                            mutation,
                        },
                        remaining,
                        auto_assessment_allowed,
                        user_intent,
                    ))
                    .catch_unwind()
                } else if let Some((_, Some(evidence))) = prepared {
                    std::panic::AssertUnwindSafe(resolver.resolve_prepared_command(
                        approval,
                        evidence,
                        remaining,
                        auto_assessment_allowed,
                        user_intent,
                    ))
                    .catch_unwind()
                } else if let Some((manifest, true)) = network_context {
                    std::panic::AssertUnwindSafe(resolver.resolve_builtin_network(
                        approval,
                        BuiltinNetworkReviewEvidence {
                            input,
                            profile,
                            manifest,
                        },
                        remaining,
                        auto_assessment_allowed,
                        user_intent,
                    ))
                    .catch_unwind()
                } else if let Some(manifest) = network_manifest {
                    std::panic::AssertUnwindSafe(resolver.resolve_network_invocation(
                        approval,
                        input,
                        manifest,
                        remaining,
                        auto_assessment_allowed,
                        user_intent,
                    ))
                    .catch_unwind()
                } else if let Some((description, configuration)) = builtin_description {
                    std::panic::AssertUnwindSafe(resolver.resolve_builtin_invocation(
                        approval,
                        BuiltinInvocationReviewEvidence {
                            input,
                            profile,
                            description,
                            working_directory,
                            configuration,
                        },
                        remaining,
                        auto_assessment_allowed,
                        user_intent,
                    ))
                    .catch_unwind()
                } else if matches!(tool_name, "bash" | "powershell") {
                    std::panic::AssertUnwindSafe(resolver.resolve_with_execution_context(
                        approval,
                        input,
                        working_directory,
                        remaining,
                        auto_assessment_allowed,
                        user_intent,
                    ))
                    .catch_unwind()
                } else {
                    // Automatic assessors receive the exact normalized input as private
                    // assessment material. Human-facing fallbacks retain the separate safe
                    // presentation request above. Resolvers must project and redact before
                    // forwarding any assessment to a model.
                    std::panic::AssertUnwindSafe(resolver.resolve_with_execution_input(
                        approval,
                        input,
                        remaining,
                        auto_assessment_allowed,
                        user_intent,
                    ))
                    .catch_unwind()
                };
                let scoped = REVIEW_SESSION_ID
                    .scope(binding_snapshot.session_id.stable_id(), resolver_future);
                let choice = timeout_at(deadline_at, scoped)
                    .await
                    .map_err(|_| PermissionPipelineError::DeadlineExceeded)?
                    .map_err(|_| PermissionPipelineError::Resolver("resolver panicked".to_owned()))?
                    .map_err(|error| PermissionPipelineError::Resolver(error.to_string()))?;
                ensure_before(deadline_at)?;
                match choice {
                    ApprovalChoice::ApproveOnce => self
                        .state
                        .try_approve_once(*once, &request, &self.context)
                        .map_err(|error| PermissionPipelineError::State(error.to_string()))?,
                    ApprovalChoice::AlwaysApprove => self
                        .state
                        .try_approve_session(
                            *session,
                            &request,
                            &self.context,
                            resolver.grant_source(),
                        )
                        .map_err(|error| PermissionPipelineError::State(error.to_string()))?,
                    ApprovalChoice::Deny => {
                        return Err(PermissionPipelineError::Denied(PermissionDecision::Deny(
                            "User denied".into(),
                        )));
                    }
                }
            }
        };

        ensure_before(deadline_at)?;

        if network_manifest.is_some() {
            return self
                .state
                .try_admit_network(pending, &request, &self.context)
                .map(PermissionAdmission::Network)
                .map_err(|error| PermissionPipelineError::State(error.to_string()));
        }
        let admission = match prepared {
            Some((plan, _)) => {
                self.state
                    .try_admit_prepared_invocation(pending, &request, &self.context, plan)
            }
            None => self
                .state
                .try_admit_invocation(pending, &request, &self.context),
        }
        .map_err(|error| PermissionPipelineError::State(error.to_string()))?;
        ensure_before(deadline_at)?;
        if prepared.is_some() {
            Ok(PermissionAdmission::Prepared(Box::new(admission)))
        } else {
            if let Some(expected) = output_fence {
                // AlwaysApprove can install a Session grant. Sample before
                // consume_for, which checks the exact admitted revision under
                // lock. A concurrent change invalidates consumption.
                *expected = self
                    .state
                    .state_snapshot()
                    .map_err(|error| PermissionPipelineError::State(error.to_string()))?;
            }
            admission
                .consume_for(&request)
                .map(PermissionAdmission::Paths)
                .map_err(|error| PermissionPipelineError::State(error.to_string()))
        }
    }
}

enum PermissionAdmission {
    Paths(Vec<ToolExecutionAuthorization>),
    Prepared(Box<talos_permission::AdmittedInvocation>),
    Network(Arc<dyn ToolNetworkAuthority>),
}

impl PermissionAdmission {
    fn into_paths(self) -> Result<Vec<ToolExecutionAuthorization>, PermissionPipelineError> {
        match self {
            Self::Paths(paths) => Ok(paths),
            Self::Prepared(_) => Err(PermissionPipelineError::State(
                "admission route mismatch".into(),
            )),
            Self::Network(_) => Err(PermissionPipelineError::State(
                "admission route mismatch".into(),
            )),
        }
    }

    fn into_prepared(
        self,
    ) -> Result<talos_permission::AdmittedInvocation, PermissionPipelineError> {
        match self {
            Self::Prepared(admission) => Ok(*admission),
            Self::Paths(_) => Err(PermissionPipelineError::State(
                "admission route mismatch".into(),
            )),
            Self::Network(_) => Err(PermissionPipelineError::State(
                "admission route mismatch".into(),
            )),
        }
    }
}

fn ensure_before(deadline: Instant) -> Result<(), PermissionPipelineError> {
    if Instant::now() >= deadline {
        Err(PermissionPipelineError::DeadlineExceeded)
    } else {
        Ok(())
    }
}

/// Creates the default headless pipeline state for an engine.
#[must_use]
pub fn headless_pipeline(engine: talos_permission::PermissionEngine) -> PermissionPipeline {
    PermissionPipeline::new(
        Arc::new(PermissionSessionState::new(engine)),
        PermissionContext::new(PermissionMode::Headless, InteractionCapability::Unavailable),
        None,
    )
}

#[cfg(test)]
#[path = "permission_pipeline/execution_input_tests.rs"]
mod execution_input_tests;

#[cfg(test)]
mod file_mutation_tests;

#[cfg(test)]
#[path = "permission_pipeline/native_pull_command_tests.rs"]
mod native_pull_command_tests;

#[cfg(test)]
#[path = "permission_pipeline/prepared_command_tests.rs"]
mod prepared_command_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auto_resolver::{
        AutoPermissionAssessor, AutoPermissionControl, AutoPermissionRequest,
        AutoPermissionResolver, ManagedWorkspaceLease,
    };
    use std::path::Path;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use talos_core::tool::{ToolNature, ToolResourceKind};
    use talos_permission::{PermissionEngine, PermissionRule, ResourceKind};

    struct StaticResolver(ApprovalChoice);

    struct MatrixCapability;

    impl talos_core::tool::AtomicCreateCapability for MatrixCapability {
        fn create_new(&self, _relative_path: &Path, _contents: &[u8]) -> std::io::Result<()> {
            Ok(())
        }
    }

    struct MatrixAssessor {
        calls: Arc<AtomicUsize>,
    }

    struct ShellMatrixAssessor {
        calls: Arc<AtomicUsize>,
        invalidate: Option<Arc<PermissionSessionState>>,
    }

    fn matrix_approval_request(
        root: &Path,
        state: &PermissionSessionState,
        path: &str,
    ) -> PermissionApprovalRequest {
        let input = serde_json::json!({"path": path, "content": "hello"});
        let profile = [ToolPermissionFacet::with_resource(
            ToolNature::Write,
            root.join(path).display().to_string(),
            ToolResourceKind::Path,
        )];
        let request = PermissionRequest::new("write", ToolProvenance::Native, &profile, &input);
        let context = PermissionContext::new(
            PermissionMode::Interactive,
            InteractionCapability::Available,
        );
        let PermissionInvocation::Ask {
            session: proposal, ..
        } = state
            .begin_invocation(&request, &context)
            .expect("approval proposal")
        else {
            panic!("write should require approval");
        };
        PermissionApprovalRequest {
            tool_name: "write".to_owned(),
            provenance: ToolProvenance::Native,
            arguments: input,
            summary_fields: vec!["path".to_owned()],
            preview: proposal.preview().clone(),
            binding: PermissionBinding {
                session_id: state.session_id().expect("session id").stable_id(),
                revisions: state
                    .state_snapshot()
                    .expect("snapshot")
                    .revisions
                    .as_array(),
                mode: context.mode(),
                interaction: context.interaction(),
            },
        }
    }

    #[async_trait]
    impl AutoPermissionAssessor for MatrixAssessor {
        async fn assess(
            &self,
            request: AutoPermissionRequest,
            _remaining: Duration,
        ) -> Result<String, String> {
            self.calls.fetch_add(1, Ordering::AcqRel);
            Ok(format!(
                "{{\"schema_version\":1,\"request_digest\":\"{}\",\"decision\":\"allow_once\",\"effect\":\"read_only\",\"reason_code\":\"bounded_workspace_text_create\",\"confidence\":\"high\"}}",
                request.request_digest
            ))
        }
    }

    #[async_trait]
    impl AutoPermissionAssessor for ShellMatrixAssessor {
        async fn assess_with_script_evidence(
            &self,
            request: AutoPermissionRequest,
            context: crate::auto_resolver::AutoPermissionAssessmentContext,
            _evidence: crate::auto_resolver::AutoScriptEvidence,
            remaining: Duration,
        ) -> Result<String, String> {
            self.assess_with_context(request, context, remaining).await
        }

        async fn assess(
            &self,
            _request: AutoPermissionRequest,
            _remaining: Duration,
        ) -> Result<String, String> {
            Err("shell matrix requires contextual entrypoint".to_owned())
        }

        async fn assess_with_context(
            &self,
            request: AutoPermissionRequest,
            _context: crate::auto_resolver::AutoPermissionAssessmentContext,
            _remaining: Duration,
        ) -> Result<String, String> {
            self.calls.fetch_add(1, Ordering::AcqRel);
            if let Some(state) = &self.invalidate {
                state.clear().map_err(|error| error.to_string())?;
            }
            Ok(format!(
                "{{\"schema_version\":1,\"request_digest\":\"{}\",\"decision\":\"allow_once\",\"effect\":\"read_only\",\"reason_code\":\"bounded_read_only_command\",\"confidence\":\"high\"}}",
                request.request_digest
            ))
        }
    }

    #[async_trait]
    impl ApprovalResolver for StaticResolver {
        async fn resolve(
            &self,
            _request: PermissionApprovalRequest,
            _remaining: Duration,
        ) -> Result<ApprovalChoice, ApprovalResolverError> {
            Ok(self.0.clone())
        }
    }

    struct LegacyExplanationResolver;

    #[async_trait]
    impl ApprovalResolver for LegacyExplanationResolver {
        async fn resolve(
            &self,
            _request: PermissionApprovalRequest,
            _remaining: Duration,
        ) -> Result<ApprovalChoice, ApprovalResolverError> {
            Ok(ApprovalChoice::Deny)
        }
        async fn resolve_with_explanation(
            &self,
            _request: PermissionApprovalRequest,
            _remaining: Duration,
            explanation: &str,
        ) -> Result<ApprovalChoice, ApprovalResolverError> {
            assert_eq!(explanation, "bounded explanation");
            Ok(ApprovalChoice::ApproveOnce)
        }
    }

    #[tokio::test]
    async fn observed_default_preserves_legacy_dispatch_without_claiming_human() {
        let root = tempfile::tempdir().expect("workspace");
        let state =
            PermissionSessionState::new(PermissionEngine::with_workspace_root(root.path().into()));
        let request = matrix_approval_request(root.path(), &state, "target.txt");
        for (explanation, expected) in [
            (None, ApprovalChoice::Deny),
            (Some("bounded explanation"), ApprovalChoice::ApproveOnce),
        ] {
            let observation = LegacyExplanationResolver
                .resolve_observed(request.clone(), Duration::from_secs(1), explanation)
                .await
                .expect("legacy result");
            assert_eq!(
                observation.attribution(),
                ApprovalAttribution::LegacyHostUnknown
            );
            assert_eq!(observation.into_choice(), expected);
        }
        for observation in [
            ApprovalObservation::unavailable(),
            ApprovalObservation::user_cancelled(),
        ] {
            assert_eq!(observation.into_choice(), ApprovalChoice::Deny);
        }
    }

    struct SlowResolver;

    #[async_trait]
    impl ApprovalResolver for SlowResolver {
        async fn resolve(
            &self,
            _request: PermissionApprovalRequest,
            _remaining: Duration,
        ) -> Result<ApprovalChoice, ApprovalResolverError> {
            tokio::time::sleep(Duration::from_secs(60)).await;
            Ok(ApprovalChoice::ApproveOnce)
        }
    }

    struct InvalidatingResolver {
        state: Arc<PermissionSessionState>,
    }

    struct FailingResolver;

    #[async_trait]
    impl ApprovalResolver for FailingResolver {
        async fn resolve(
            &self,
            request: PermissionApprovalRequest,
            remaining: Duration,
        ) -> Result<ApprovalChoice, ApprovalResolverError> {
            assert_eq!(request.arguments["path"], "target.txt");
            assert!(request.arguments.get("secret").is_none());
            assert!(remaining <= Duration::from_secs(1));
            Err(ApprovalResolverError::new("approval channel closed"))
        }
    }

    struct PanickingResolver;

    #[async_trait]
    impl ApprovalResolver for PanickingResolver {
        async fn resolve(
            &self,
            _request: PermissionApprovalRequest,
            _remaining: Duration,
        ) -> Result<ApprovalChoice, ApprovalResolverError> {
            panic!("resolver panic")
        }
    }

    #[async_trait]
    impl ApprovalResolver for InvalidatingResolver {
        async fn resolve(
            &self,
            _request: PermissionApprovalRequest,
            _remaining: Duration,
        ) -> Result<ApprovalChoice, ApprovalResolverError> {
            self.state.clear().expect("invalidate permission revision");
            Ok(ApprovalChoice::ApproveOnce)
        }
    }

    fn write_profile(path: &Path) -> Vec<ToolPermissionFacet> {
        vec![ToolPermissionFacet::with_resource(
            ToolNature::Write,
            path.display().to_string(),
            ToolResourceKind::Path,
        )]
    }

    fn shell_profile(command: &str) -> Vec<ToolPermissionFacet> {
        vec![ToolPermissionFacet::with_resource(
            ToolNature::Execute,
            format!("bash:read_only_inspection:exact:{command}"),
            ToolResourceKind::Command,
        )]
    }

    fn shell_input(command: &str) -> serde_json::Value {
        serde_json::json!({"command": command, "background": false})
    }

    #[tokio::test]
    async fn ask_without_resolver_fails_closed() {
        let root = tempfile::tempdir().expect("tempdir");
        let target = root.path().join("target.txt");
        std::fs::write(&target, b"test").expect("fixture");
        let state = Arc::new(PermissionSessionState::new(
            PermissionEngine::with_workspace_root(root.path().to_path_buf()),
        ));
        let pipeline = PermissionPipeline::new(
            state,
            PermissionContext::new(PermissionMode::Headless, InteractionCapability::Unavailable),
            None,
        );
        let error = pipeline
            .authorize(PermissionAuthorizationRequest {
                tool_name: "write",
                provenance: ToolProvenance::Native,
                profile: &write_profile(root.path()),
                input: &serde_json::json!({"path": target}),
                presentation_input: serde_json::json!({"path": root.path()}),
                summary_fields: Vec::new(),
                deadline: Duration::from_secs(1),
            })
            .await
            .expect_err("Ask must deny without resolver");
        assert!(matches!(
            error,
            PermissionPipelineError::ResolverUnavailable
        ));
    }

    #[tokio::test]
    async fn resolver_error_and_panic_fail_closed_with_no_grant() {
        for resolver in [
            Arc::new(FailingResolver) as Arc<dyn ApprovalResolver>,
            Arc::new(PanickingResolver) as Arc<dyn ApprovalResolver>,
        ] {
            let root = tempfile::tempdir().expect("tempdir");
            let target = root.path().join("target.txt");
            let state = Arc::new(PermissionSessionState::new(
                PermissionEngine::with_workspace_root(root.path().to_path_buf()),
            ));
            let pipeline = PermissionPipeline::new(
                state.clone(),
                PermissionContext::new(
                    PermissionMode::Interactive,
                    InteractionCapability::Available,
                ),
                Some(resolver),
            );
            let input = serde_json::json!({"path": target, "secret": "sentinel"});
            let error = pipeline
                .authorize(PermissionAuthorizationRequest {
                    tool_name: "write",
                    provenance: ToolProvenance::Native,
                    profile: &write_profile(&target),
                    input: &input,
                    presentation_input: serde_json::json!({"path": "target.txt"}),
                    summary_fields: vec!["path".to_owned()],
                    deadline: Duration::from_secs(1),
                })
                .await
                .expect_err("resolver failure must deny");
            assert!(matches!(error, PermissionPipelineError::Resolver(_)));
            assert_eq!(state.grant_count().expect("grant count"), 0);
        }
    }

    struct I363Resolver(AtomicUsize);

    #[async_trait]
    impl ApprovalResolver for I363Resolver {
        async fn resolve(
            &self,
            _request: PermissionApprovalRequest,
            _remaining: Duration,
        ) -> Result<ApprovalChoice, ApprovalResolverError> {
            self.0.fetch_add(1, Ordering::SeqCst);
            Ok(ApprovalChoice::AlwaysApprove)
        }
    }

    #[tokio::test]
    async fn i363_human_once_refuses_before_resolution_or_grant_persistence() {
        use talos_core::tool::PreparedPlanIdentity;

        let root = tempfile::tempdir().expect("tempdir");
        let target = root.path().join("target.txt");
        std::fs::write(&target, b"test").expect("fixture");
        let input = serde_json::json!({"path": target});
        for (tool_name, nature, expected) in [
            ("read", ToolNature::Read, 0),
            ("write", ToolNature::Write, 1),
        ] {
            let state = Arc::new(PermissionSessionState::new(
                PermissionEngine::with_workspace_root(root.path().to_path_buf()),
            ));
            let resolver = Arc::new(I363Resolver(AtomicUsize::new(0)));
            let pipeline = PermissionPipeline::new(
                state.clone(),
                PermissionContext::new(
                    PermissionMode::Interactive,
                    InteractionCapability::Available,
                ),
                Some(resolver.clone()),
            );
            let profile = [ToolPermissionFacet::with_resource(
                nature,
                target.display().to_string(),
                ToolResourceKind::Path,
            )];
            let request = || PermissionAuthorizationRequest {
                tool_name,
                provenance: ToolProvenance::Native,
                profile: &profile,
                input: &input,
                presentation_input: input.clone(),
                summary_fields: Vec::new(),
                deadline: Duration::from_secs(1),
            };
            let restricted = PreparedPlanIdentity::new_human_once();
            assert!(matches!(
                pipeline
                    .authorize_prepared_plan(request(), None, &restricted)
                    .await,
                Err(PermissionPipelineError::State(reason))
                    if reason == "prepared stage requires a trusted one-use human approval channel"
            ));
            assert_eq!(resolver.0.load(Ordering::SeqCst), 0);
            assert_eq!(state.grant_count().expect("grant count"), 0);

            // Same request and state, changing only the plan requirement.
            let ordinary = PreparedPlanIdentity::new();
            pipeline
                .authorize_prepared_plan(request(), None, &ordinary)
                .await
                .expect("ordinary admission");
            assert_eq!(resolver.0.load(Ordering::SeqCst), expected);
            assert_eq!(state.grant_count().expect("grant count"), expected);
        }
    }

    #[tokio::test]
    async fn session_approval_is_admitted_once_and_reused() {
        let root = tempfile::tempdir().expect("tempdir");
        let target = root.path().join("target.txt");
        std::fs::write(&target, b"test").expect("fixture");
        let state = Arc::new(PermissionSessionState::new(
            PermissionEngine::with_workspace_root(root.path().to_path_buf()),
        ));
        let pipeline = PermissionPipeline::new(
            state.clone(),
            PermissionContext::new(
                PermissionMode::Interactive,
                InteractionCapability::Available,
            ),
            Some(Arc::new(StaticResolver(ApprovalChoice::AlwaysApprove))),
        );
        let profile = write_profile(&target);
        let input = serde_json::json!({"path": target});
        pipeline
            .authorize(PermissionAuthorizationRequest {
                tool_name: "write",
                provenance: ToolProvenance::Native,
                profile: &profile,
                input: &input,
                presentation_input: input.clone(),
                summary_fields: Vec::new(),
                deadline: Duration::from_secs(1),
            })
            .await
            .expect("first approval");
        assert_eq!(state.grant_count().expect("grant count"), 1);
        pipeline
            .authorize(PermissionAuthorizationRequest {
                tool_name: "write",
                provenance: ToolProvenance::Native,
                profile: &profile,
                input: &input,
                presentation_input: input.clone(),
                summary_fields: Vec::new(),
                deadline: Duration::from_secs(1),
            })
            .await
            .expect("matching Session grant");
        assert_eq!(state.grant_count().expect("grant count"), 1);
    }

    #[tokio::test(start_paused = true)]
    async fn resolver_timeout_fails_closed_without_resetting_budget() {
        let root = tempfile::tempdir().expect("tempdir");
        let target = root.path().join("target.txt");
        std::fs::write(&target, b"test").expect("fixture");
        let pipeline = PermissionPipeline::new(
            Arc::new(PermissionSessionState::new(
                PermissionEngine::with_workspace_root(root.path().to_path_buf()),
            )),
            PermissionContext::new(
                PermissionMode::Interactive,
                InteractionCapability::Available,
            ),
            Some(Arc::new(SlowResolver)),
        );

        let error = pipeline
            .authorize(PermissionAuthorizationRequest {
                tool_name: "write",
                provenance: ToolProvenance::Native,
                profile: &write_profile(&target),
                input: &serde_json::json!({"path": target}),
                presentation_input: serde_json::json!({"path": "target.txt"}),
                summary_fields: Vec::new(),
                deadline: Duration::from_millis(10),
            })
            .await
            .expect_err("timeout must deny");
        assert!(matches!(error, PermissionPipelineError::DeadlineExceeded));
        assert!(matches!(
            error.final_decision(),
            PermissionDecision::Deny(_)
        ));
    }

    #[tokio::test]
    async fn revision_change_during_resolution_fails_closed() {
        let root = tempfile::tempdir().expect("tempdir");
        let target = root.path().join("target.txt");
        std::fs::write(&target, b"test").expect("fixture");
        let state = Arc::new(PermissionSessionState::new(
            PermissionEngine::with_workspace_root(root.path().to_path_buf()),
        ));
        let pipeline = PermissionPipeline::new(
            state.clone(),
            PermissionContext::new(
                PermissionMode::Interactive,
                InteractionCapability::Available,
            ),
            Some(Arc::new(InvalidatingResolver { state })),
        );

        let error = pipeline
            .authorize(PermissionAuthorizationRequest {
                tool_name: "write",
                provenance: ToolProvenance::Native,
                profile: &write_profile(&target),
                input: &serde_json::json!({"path": target}),
                presentation_input: serde_json::json!({"path": "target.txt"}),
                summary_fields: Vec::new(),
                deadline: Duration::from_secs(1),
            })
            .await
            .expect_err("stale approval must deny");
        assert!(matches!(error, PermissionPipelineError::State(_)));
        assert!(matches!(
            error.final_decision(),
            PermissionDecision::Deny(_)
        ));
    }

    #[derive(Clone, Copy)]
    enum SurfaceProfile {
        Goal,
        InteractiveCli,
        InteractiveTui,
        Runtime,
        Mcp,
    }

    impl SurfaceProfile {
        fn context(self) -> PermissionContext {
            match self {
                Self::Goal | Self::InteractiveCli | Self::InteractiveTui => PermissionContext::new(
                    PermissionMode::Interactive,
                    InteractionCapability::Available,
                ),
                Self::Runtime | Self::Mcp => PermissionContext::new(
                    PermissionMode::Headless,
                    InteractionCapability::Unavailable,
                ),
            }
        }

        fn has_interaction(self) -> bool {
            matches!(
                self,
                Self::Goal | Self::InteractiveCli | Self::InteractiveTui
            )
        }

        fn provenance(self) -> ToolProvenance {
            match self {
                Self::Mcp => ToolProvenance::McpRemote {
                    server: "standalone-mcp".to_owned(),
                },
                _ => ToolProvenance::Native,
            }
        }
    }

    #[tokio::test]
    async fn i236_surface_matrix_preserves_approval_and_headless_fallback() {
        let profiles = [
            SurfaceProfile::Goal,
            SurfaceProfile::InteractiveCli,
            SurfaceProfile::InteractiveTui,
            SurfaceProfile::Runtime,
            SurfaceProfile::Mcp,
        ];

        for surface in profiles {
            let root = tempfile::tempdir().expect("tempdir");
            let target = root.path().join("new.txt");
            let state = Arc::new(PermissionSessionState::new(
                PermissionEngine::with_workspace_root(root.path().to_path_buf()),
            ));
            let calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
            let resolver = if surface.has_interaction() {
                let lease = ManagedWorkspaceLease::new(
                    root.path(),
                    state.session_id().expect("session id").stable_id(),
                )
                .expect("lease")
                .with_atomic_create_capability(Arc::new(MatrixCapability));
                Some(Arc::new(AutoPermissionResolver::new(
                    Arc::new(MatrixAssessor {
                        calls: calls.clone(),
                    }),
                    Arc::new(StaticResolver(ApprovalChoice::Deny)),
                    lease,
                    Duration::from_secs(8),
                    AutoPermissionControl::new(true),
                )) as Arc<dyn ApprovalResolver>)
            } else {
                None
            };
            let pipeline = PermissionPipeline::new(state.clone(), surface.context(), resolver);
            let profile = write_profile(&target);
            let result = pipeline
                .authorize(PermissionAuthorizationRequest {
                    tool_name: "write",
                    provenance: surface.provenance(),
                    profile: &profile,
                    input: &serde_json::json!({
                        "path": target.display().to_string(),
                        "content": "hello"
                    }),
                    presentation_input: serde_json::json!({
                        "path": "new.txt",
                        "content": "hello"
                    }),
                    summary_fields: vec!["path".to_owned()],
                    deadline: Duration::from_secs(1),
                })
                .await;

            if surface.has_interaction() {
                assert!(result.is_ok(), "interactive surface must resolve Ask");
                assert_eq!(calls.load(std::sync::atomic::Ordering::Acquire), 1);
            } else {
                assert!(matches!(
                    result,
                    Err(PermissionPipelineError::ResolverUnavailable)
                ));
                assert_eq!(state.grant_count().expect("grant count"), 0);
            }
        }
    }

    #[tokio::test]
    async fn i244_shell_classifier_preserves_interactive_and_headless_surface_contracts() {
        let profiles = [
            SurfaceProfile::Goal,
            SurfaceProfile::InteractiveCli,
            SurfaceProfile::InteractiveTui,
            SurfaceProfile::Runtime,
            SurfaceProfile::Mcp,
        ];

        for surface in profiles {
            let root = tempfile::tempdir().expect("tempdir");
            let command = "ls -la";
            let state = Arc::new(PermissionSessionState::new(
                PermissionEngine::with_workspace_root(root.path().to_path_buf()),
            ));
            let calls = Arc::new(AtomicUsize::new(0));
            let resolver = surface.has_interaction().then(|| {
                Arc::new(AutoPermissionResolver::new(
                    Arc::new(ShellMatrixAssessor {
                        calls: calls.clone(),
                        invalidate: None,
                    }),
                    Arc::new(StaticResolver(ApprovalChoice::Deny)),
                    ManagedWorkspaceLease::new(
                        root.path(),
                        state.session_id().expect("session id").stable_id(),
                    )
                    .expect("lease"),
                    Duration::from_secs(8),
                    AutoPermissionControl::new(true),
                )) as Arc<dyn ApprovalResolver>
            });
            let pipeline = PermissionPipeline::new(state.clone(), surface.context(), resolver);
            let input = shell_input(command);
            let result = pipeline
                .authorize_with_execution_context(
                    PermissionAuthorizationRequest {
                        tool_name: "bash",
                        provenance: surface.provenance(),
                        profile: &shell_profile(command),
                        input: &input,
                        presentation_input: input.clone(),
                        summary_fields: vec!["command".to_owned()],
                        deadline: Duration::from_secs(1),
                    },
                    surface
                        .has_interaction()
                        .then_some("inspect this workspace"),
                    Some(root.path()),
                )
                .await;

            if surface.has_interaction() {
                assert!(result.is_ok(), "interactive shell request should resolve");
                assert_eq!(calls.load(Ordering::Acquire), 1);
            } else {
                assert!(matches!(
                    result,
                    Err(PermissionPipelineError::ResolverUnavailable)
                ));
                assert_eq!(calls.load(Ordering::Acquire), 0);
            }
            assert_eq!(state.grant_count().expect("grant count"), 0);
        }
    }

    #[tokio::test]
    async fn i236_hard_deny_wins_over_every_surface_resolver() {
        let profiles = [
            SurfaceProfile::Goal,
            SurfaceProfile::InteractiveCli,
            SurfaceProfile::InteractiveTui,
            SurfaceProfile::Runtime,
            SurfaceProfile::Mcp,
        ];

        for surface in profiles {
            let root = tempfile::tempdir().expect("tempdir");
            let target = root.path().join("blocked.txt");
            let engine = PermissionEngine::from_rules(vec![PermissionRule::new_nature(
                ToolNature::Write,
                Some("**/blocked.txt".to_owned()),
                Some(ResourceKind::Path),
                PermissionDecision::Deny("policy deny".to_owned()),
            )]);
            let state = Arc::new(PermissionSessionState::new(engine));
            let resolver = surface.has_interaction().then(|| {
                Arc::new(StaticResolver(ApprovalChoice::ApproveOnce)) as Arc<dyn ApprovalResolver>
            });
            let pipeline = PermissionPipeline::new(state.clone(), surface.context(), resolver);
            let profile = write_profile(&target);
            let result = pipeline
                .authorize(PermissionAuthorizationRequest {
                    tool_name: "write",
                    provenance: surface.provenance(),
                    profile: &profile,
                    input: &serde_json::json!({"path": "blocked.txt", "content": "hello"}),
                    presentation_input: serde_json::json!({"path": "blocked.txt"}),
                    summary_fields: Vec::new(),
                    deadline: Duration::from_secs(1),
                })
                .await;
            assert!(matches!(
                result,
                Err(PermissionPipelineError::Denied(PermissionDecision::Deny(_)))
            ));
            assert_eq!(state.grant_count().expect("grant count"), 0);
        }
    }

    #[tokio::test]
    async fn i244_default_ask_uses_model_assessment() {
        let root = tempfile::tempdir().expect("tempdir");
        let command = "ls -la";
        let engine = PermissionEngine::with_workspace_root(root.path().to_path_buf());
        let state = Arc::new(PermissionSessionState::new(engine));
        let calls = Arc::new(AtomicUsize::new(0));
        let resolver = AutoPermissionResolver::new(
            Arc::new(ShellMatrixAssessor {
                calls: calls.clone(),
                invalidate: None,
            }),
            Arc::new(StaticResolver(ApprovalChoice::Deny)),
            ManagedWorkspaceLease::new(
                root.path(),
                state.session_id().expect("session id").stable_id(),
            )
            .expect("lease"),
            Duration::from_secs(8),
            AutoPermissionControl::new(true),
        );
        let pipeline = PermissionPipeline::new(
            state,
            PermissionContext::new(
                PermissionMode::Interactive,
                InteractionCapability::Available,
            ),
            Some(Arc::new(resolver)),
        );
        let input = shell_input(command);
        let result = pipeline
            .authorize_with_execution_context(
                PermissionAuthorizationRequest {
                    tool_name: "bash",
                    provenance: ToolProvenance::Native,
                    profile: &shell_profile(command),
                    input: &input,
                    presentation_input: input.clone(),
                    summary_fields: vec!["command".to_owned()],
                    deadline: Duration::from_secs(1),
                },
                Some("inspect this workspace"),
                Some(root.path()),
            )
            .await;

        assert!(result.is_ok());
        assert_eq!(calls.load(Ordering::Acquire), 1);

        // A caller-supplied cwd cannot substitute for tool-owned execution metadata.
        let mut spoofed_input = input.clone();
        spoofed_input["cwd"] = serde_json::json!(".");
        let unknown_cwd = pipeline
            .authorize_with_execution_context(
                PermissionAuthorizationRequest {
                    tool_name: "bash",
                    provenance: ToolProvenance::Native,
                    profile: &shell_profile(command),
                    input: &spoofed_input,
                    presentation_input: spoofed_input.clone(),
                    summary_fields: vec!["command".to_owned()],
                    deadline: Duration::from_secs(1),
                },
                Some("inspect this workspace"),
                None,
            )
            .await;
        assert!(matches!(
            unknown_cwd,
            Err(PermissionPipelineError::Denied(PermissionDecision::Deny(_)))
        ));
        assert_eq!(
            calls.load(Ordering::Acquire),
            1,
            "unknown cwd must not read scripts using attacker-supplied paths"
        );
    }

    #[tokio::test]
    async fn i281_explicit_ask_is_assessed_but_retains_human_authority() {
        let root = tempfile::tempdir().expect("tempdir");
        let command = "ls -la";
        let mut engine = PermissionEngine::empty();
        engine.add_rule(PermissionRule::new_nature(
            ToolNature::Execute,
            None,
            None,
            PermissionDecision::Ask,
        ));
        let state = Arc::new(PermissionSessionState::new(engine));
        let calls = Arc::new(AtomicUsize::new(0));
        let resolver = AutoPermissionResolver::new(
            Arc::new(ShellMatrixAssessor {
                calls: calls.clone(),
                invalidate: None,
            }),
            Arc::new(StaticResolver(ApprovalChoice::Deny)),
            ManagedWorkspaceLease::new(
                root.path(),
                state.session_id().expect("session id").stable_id(),
            )
            .expect("lease"),
            Duration::from_secs(8),
            AutoPermissionControl::new(true),
        );
        let pipeline = PermissionPipeline::new(
            state,
            PermissionContext::new(
                PermissionMode::Interactive,
                InteractionCapability::Available,
            ),
            Some(Arc::new(resolver)),
        );
        let input = shell_input(command);
        let result = pipeline
            .authorize_with_execution_context(
                PermissionAuthorizationRequest {
                    tool_name: "bash",
                    provenance: ToolProvenance::Native,
                    profile: &shell_profile(command),
                    input: &input,
                    presentation_input: input.clone(),
                    summary_fields: vec!["command".to_owned()],
                    deadline: Duration::from_secs(1),
                },
                Some("inspect this workspace"),
                Some(root.path()),
            )
            .await;

        assert!(matches!(
            result,
            Err(PermissionPipelineError::Denied(PermissionDecision::Deny(_)))
        ));
        assert_eq!(calls.load(Ordering::Acquire), 1);
    }

    #[tokio::test]
    async fn i244_default_shell_ask_is_assessed_then_admitted_once() {
        let root = tempfile::tempdir().expect("tempdir");
        let command = "ls -la";
        let state = Arc::new(PermissionSessionState::new(
            PermissionEngine::with_workspace_root(root.path().to_path_buf()),
        ));
        let calls = Arc::new(AtomicUsize::new(0));
        let resolver = AutoPermissionResolver::new(
            Arc::new(ShellMatrixAssessor {
                calls: calls.clone(),
                invalidate: None,
            }),
            Arc::new(StaticResolver(ApprovalChoice::Deny)),
            ManagedWorkspaceLease::new(
                root.path(),
                state.session_id().expect("session id").stable_id(),
            )
            .expect("lease"),
            Duration::from_secs(8),
            AutoPermissionControl::new(true),
        );
        let pipeline = PermissionPipeline::new(
            state.clone(),
            PermissionContext::new(
                PermissionMode::Interactive,
                InteractionCapability::Available,
            ),
            Some(Arc::new(resolver)),
        );
        let input = shell_input(command);
        pipeline
            .authorize_with_execution_context(
                PermissionAuthorizationRequest {
                    tool_name: "bash",
                    provenance: ToolProvenance::Native,
                    profile: &shell_profile(command),
                    input: &input,
                    presentation_input: input.clone(),
                    summary_fields: vec!["command".to_owned()],
                    deadline: Duration::from_secs(1),
                },
                Some("inspect this workspace"),
                Some(root.path()),
            )
            .await
            .expect("one exact shell invocation is admitted");

        assert_eq!(calls.load(Ordering::Acquire), 1);
        assert_eq!(state.grant_count().expect("grant count"), 0);
    }

    #[tokio::test]
    async fn i244_model_allow_cannot_cross_a_stale_admission_fence() {
        let root = tempfile::tempdir().expect("tempdir");
        let command = "ls -la";
        let state = Arc::new(PermissionSessionState::new(
            PermissionEngine::with_workspace_root(root.path().to_path_buf()),
        ));
        let calls = Arc::new(AtomicUsize::new(0));
        let resolver = AutoPermissionResolver::new(
            Arc::new(ShellMatrixAssessor {
                calls: calls.clone(),
                invalidate: Some(state.clone()),
            }),
            Arc::new(StaticResolver(ApprovalChoice::Deny)),
            ManagedWorkspaceLease::new(
                root.path(),
                state.session_id().expect("session id").stable_id(),
            )
            .expect("lease"),
            Duration::from_secs(8),
            AutoPermissionControl::new(true),
        );
        let pipeline = PermissionPipeline::new(
            state,
            PermissionContext::new(
                PermissionMode::Interactive,
                InteractionCapability::Available,
            ),
            Some(Arc::new(resolver)),
        );
        let input = shell_input(command);
        let result = pipeline
            .authorize_with_execution_context(
                PermissionAuthorizationRequest {
                    tool_name: "bash",
                    provenance: ToolProvenance::Native,
                    profile: &shell_profile(command),
                    input: &input,
                    presentation_input: input.clone(),
                    summary_fields: vec!["command".to_owned()],
                    deadline: Duration::from_secs(1),
                },
                Some("inspect this workspace"),
                Some(root.path()),
            )
            .await;

        assert!(matches!(result, Err(PermissionPipelineError::State(_))));
        assert_eq!(calls.load(Ordering::Acquire), 1);
    }

    #[tokio::test]
    async fn i236_auto_off_rolls_back_to_human_fallback_without_assessor_call() {
        let root = tempfile::tempdir().expect("tempdir");
        let state = Arc::new(PermissionSessionState::new(
            PermissionEngine::with_workspace_root(root.path().to_path_buf()),
        ));
        let calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let control = AutoPermissionControl::new(false);
        let lease = ManagedWorkspaceLease::new(
            root.path(),
            state.session_id().expect("session id").stable_id(),
        )
        .expect("lease")
        .with_atomic_create_capability(Arc::new(MatrixCapability));
        let resolver = AutoPermissionResolver::new(
            Arc::new(MatrixAssessor {
                calls: calls.clone(),
            }),
            Arc::new(StaticResolver(ApprovalChoice::Deny)),
            lease,
            Duration::from_secs(8),
            control.clone(),
        );
        let request = matrix_approval_request(root.path(), &state, "rollback.txt");
        assert_eq!(
            resolver
                .resolve(request, Duration::from_secs(1))
                .await
                .expect("fallback"),
            ApprovalChoice::Deny
        );
        assert_eq!(calls.load(std::sync::atomic::Ordering::Acquire), 0);
        assert!(resolver.last_report().is_none());
        control.set_enabled(true);
        let request = matrix_approval_request(root.path(), &state, "enabled.txt");
        assert_eq!(
            resolver
                .resolve(request, Duration::from_secs(1))
                .await
                .expect("assessor"),
            ApprovalChoice::ApproveOnce
        );
        let report = resolver.last_report().expect("redacted report");
        assert_eq!(report.outcome, "allow_once");
        assert_eq!(calls.load(std::sync::atomic::Ordering::Acquire), 1);
    }
}
