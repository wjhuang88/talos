//! Permission rules engine for gating tool execution.
//!
//! Rules match on [`talos_core::tool::ToolNature`] (Read/Write/Execute/Network)
//! plus an optional resource pattern (glob path or domain). Legacy rules that
//! only specify `tool_name` are supported for backward compatibility — their
//! nature is inferred from the tool name at config load time.
//!
//! # Default Behavior
//!
//! The engine ships with nature-based defaults:
//! - Read → [`PermissionDecision::Allow`]
//! - Write → [`PermissionDecision::Ask`]
//! - Execute → [`PermissionDecision::Ask`]
//! - Network → [`PermissionDecision::Ask`]
//!
//! # First-Class Scoped Grants
//!
//! [`PermissionSessionState`] keeps configured policy separate from explicit
//! approval authority. Call [`PermissionSessionState::propose`] only for an
//! unresolved `Ask`, render its compiler-derived [`GrantPreview`], then commit
//! either consuming [`GrantScope::Once`] or in-memory [`GrantScope::Session`]
//! authority. Official adapters must call [`PermissionSessionState::admit`]
//! immediately before execution. Current policy denies and state generations
//! are rechecked at that fence.
//!
//! Session grants are not serialized, do not appear in
//! [`PermissionEngine::rules`], and never cross a newly constructed
//! [`PermissionSessionState`].
//!
//! # Rule Precedence
//!
//! Every matching policy `Deny` is authoritative. When no `Deny` matches, the
//! first matching non-deny rule wins for backward compatibility. If no rule
//! matches, the default decision is applied based on the tool nature.
//!
//! # Path Patterns
//!
//! Path patterns use glob syntax. For example, `src/**/*.rs` matches any `.rs`
//! file under the `src/` directory. Patterns are matched against the `path` field
//! in the tool input JSON.
//!
//! # Example
//!
//! ```
//! use talos_permission::{PermissionEngine, PermissionDecision};
//!
//! let mut engine = PermissionEngine::new();
//!
//! // Read tools are allowed by default
//! let decision = engine.evaluate("read", &serde_json::json!({"path": "Cargo.toml"}));
//! assert!(matches!(decision, PermissionDecision::Allow));
//!
//! // Write tools require approval by default
//! let decision = engine.evaluate("write", &serde_json::json!({"path": "src/main.rs"}));
//! assert!(matches!(decision, PermissionDecision::Ask));
//!
//! // Load custom rules from config (prepended, higher precedence)
//! let config = serde_json::json!({
//!     "rules": [{
//!         "tool_name": "write",
//!         "path_pattern": "tmp/**",
//!         "decision": "Allow"
//!     }]
//! });
//! engine.load_from_config(&config).unwrap();
//!
//! let decision = engine.evaluate("write", &serde_json::json!({"path": "tmp/output.txt"}));
//! assert!(matches!(decision, PermissionDecision::Allow));
//! ```

mod access_evidence;
mod decision;
mod grant;
mod native_pull_command;
mod resource;
mod rule;
mod session;
mod workspace_trust;

pub use access_evidence::{AccessEvidence, AccessKind, EvidenceState, classify_command_access};
pub use decision::{
    InteractionCapability, PermissionContext, PermissionDecisionReport, PermissionDecisionSource,
    PermissionFacetDecision, PermissionMode, PermissionOutcome, PermissionReason,
    PermissionRequest, PermissionResourceState, PermissionRuleId, PermissionRuleSource,
    PermissionToolSource,
};
pub use grant::{
    GrantError, GrantId, GrantPreview, GrantPreviewFacet, GrantScope, GrantSource, ProposedGrant,
};
pub use session::{
    AdmittedInvocation, HumanOnceChallenge, HumanOnceDecision, HumanOnceResponder,
    PendingHumanOnce, PendingInvocation, PermissionEvaluation, PermissionInvocation,
    PermissionSessionId, PermissionSessionState, PermissionStateRevisions, PermissionStateSnapshot,
};
pub use workspace_trust::{WorkspaceTrustStore, is_git_workspace, is_within_repo};

pub use resource::{ResourceExtractor, ResourceKind};
pub use rule::{PermissionError, PermissionRule};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::{Path, PathBuf};
use talos_core::tool::{
    ToolAuthorizationScope, ToolExecutionAuthorization, ToolNature, ToolPermissionFacet,
    ToolResourceKind,
};

#[derive(Debug, Clone, Copy)]
struct PermissionRuleMetadata {
    id: PermissionRuleId,
    source: PermissionRuleSource,
}

/// The decision produced by the permission engine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum PermissionDecision {
    /// The tool call is permitted without user intervention.
    Allow,
    /// The tool call is blocked with the given reason.
    Deny(String),
    /// The tool call requires user approval before proceeding.
    Ask,
}

impl<'de> Deserialize<'de> for PermissionDecision {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        use serde::de::Error;
        let value = serde_json::Value::deserialize(deserializer)?;

        match value {
            Value::String(s) => match s.as_str() {
                "Allow" => Ok(PermissionDecision::Allow),
                "Ask" => Ok(PermissionDecision::Ask),
                "Deny" => Ok(PermissionDecision::Deny(String::new())),
                other => Err(Error::unknown_variant(other, &["Allow", "Deny", "Ask"])),
            },
            Value::Object(mut map) => {
                if let Some(reason) = map.remove("Deny") {
                    let reason = reason
                        .as_str()
                        .map(String::from)
                        .ok_or_else(|| Error::custom("Deny reason must be a string"))?;
                    Ok(PermissionDecision::Deny(reason))
                } else {
                    Err(Error::custom("expected Deny variant"))
                }
            }
            _ => Err(Error::custom(
                "expected string or object for PermissionDecision",
            )),
        }
    }
}

/// The permission rules engine.
///
/// Evaluates tool calls against a set of rules and returns a
/// [`PermissionDecision`]. Every matching policy `Deny` wins. Otherwise rules
/// are evaluated in insertion order and the first match wins. If no rule
/// matches, a default decision is applied based on the tool nature.
#[derive(Clone)]
pub struct PermissionEngine {
    rules: Vec<PermissionRule>,
    rule_metadata: Vec<PermissionRuleMetadata>,
    workspace_root: Option<PathBuf>,
    trusted_workspace: bool,
    ordinary_workspace_files: bool,
    additional_roots: Vec<std::sync::Arc<dyn talos_core::tool::WorkspaceRootCapability>>,
    protected_workspace_stores: Vec<PathBuf>,
    next_rule_id: u64,
}

impl PermissionEngine {
    pub fn new() -> Self {
        let mut engine = Self::empty();
        engine.add_default_rules();
        engine
    }

    /// Creates an engine without built-in rules.
    #[must_use]
    pub fn empty() -> Self {
        Self {
            rules: Vec::new(),
            rule_metadata: Vec::new(),
            workspace_root: None,
            trusted_workspace: false,
            ordinary_workspace_files: false,
            additional_roots: Vec::new(),
            protected_workspace_stores: Vec::new(),
            next_rule_id: 0,
        }
    }

    /// Creates an engine from explicit rules in evaluation order.
    #[must_use]
    pub fn from_rules(rules: Vec<PermissionRule>) -> Self {
        let mut engine = Self::empty();
        for rule in rules {
            engine.add_rule(rule);
        }
        engine
    }

    pub fn with_workspace_root(root: PathBuf) -> Self {
        let mut engine = Self::new();
        engine.workspace_root = Some(root);
        engine
    }

    /// Enables ordinary built-in workspace file defaults for interactive products.
    /// SDK engines retain their existing policy unless the host opts in.
    pub fn set_ordinary_workspace_files(&mut self, enabled: bool) {
        self.ordinary_workspace_files = enabled;
    }

    pub fn set_workspace_root(&mut self, root: PathBuf) {
        self.workspace_root = Some(root);
    }

    pub fn set_trusted_workspace(&mut self, trusted: bool) {
        self.trusted_workspace = trusted;
    }

    /// Returns whether trusted-workspace behavior is enabled.
    #[must_use]
    pub const fn is_trusted_workspace(&self) -> bool {
        self.trusted_workspace
    }

    /// Returns the ordered rules without exposing provenance mutation.
    #[must_use]
    pub fn rules(&self) -> &[PermissionRule] {
        &self.rules
    }

    /// Adds the default ruleset to the engine.
    ///
    /// Default rules use nature form (one rule per ToolNature variant):
    /// - Read → Allow
    /// - Write → Ask
    /// - Execute → Ask
    /// - Network → Ask
    /// - Internal → Allow (session plumbing, not user-visible)
    fn add_default_rules(&mut self) {
        self.add_rule_with_source(
            PermissionRule::new_nature(ToolNature::Read, None, None, PermissionDecision::Allow),
            PermissionRuleSource::Default,
        );
        self.add_rule_with_source(
            PermissionRule::new_nature(ToolNature::Write, None, None, PermissionDecision::Ask),
            PermissionRuleSource::Default,
        );
        self.add_rule_with_source(
            PermissionRule::new_nature(ToolNature::Execute, None, None, PermissionDecision::Ask),
            PermissionRuleSource::Default,
        );
        self.add_rule_with_source(
            PermissionRule::new_nature(ToolNature::Network, None, None, PermissionDecision::Ask),
            PermissionRuleSource::Default,
        );
        self.add_rule_with_source(
            PermissionRule::new_nature(ToolNature::Internal, None, None, PermissionDecision::Allow),
            PermissionRuleSource::Default,
        );
    }

    /// Adds a custom rule to the engine.
    ///
    /// Rules are appended to the end of the list, so they have lower precedence
    /// than existing rules. To override a default rule, add the custom rule
    /// before calling [`Self::new`] or use [`Self::load_from_config`] which
    /// prepends custom rules.
    pub fn add_rule(&mut self, rule: PermissionRule) {
        self.add_rule_with_source(rule, PermissionRuleSource::Explicit);
    }

    fn add_rule_with_source(&mut self, rule: PermissionRule, source: PermissionRuleSource) {
        let metadata = self.allocate_rule_metadata(source);
        self.rules.push(rule);
        self.rule_metadata.push(metadata);
    }

    fn allocate_rule_metadata(&mut self, source: PermissionRuleSource) -> PermissionRuleMetadata {
        let id = PermissionRuleId(self.next_rule_id);
        self.next_rule_id = self.next_rule_id.saturating_add(1);
        PermissionRuleMetadata { id, source }
    }

    /// Evaluates a tool call against the ruleset and returns a decision.
    ///
    /// Matching policy Deny rules are terminal and dominate all matching allows;
    /// within the non-Deny class, legacy first-match behavior is preserved.
    ///
    /// If no rule matches, the default decision is applied:
    /// - Tools with names containing "read" or "list" → [`PermissionDecision::Allow`]
    /// - Tools with names containing "write" or "edit" → [`PermissionDecision::Ask`]
    /// - All other tools → [`PermissionDecision::Ask`]
    ///
    /// When a [`workspace_root`](Self::workspace_root) is set, workspace paths
    /// receive the existing trusted-workspace default only after terminal
    /// policy Deny rules have been checked.
    pub fn evaluate(&self, tool_name: &str, input: &Value) -> PermissionDecision {
        let nature = infer_nature(tool_name);
        self.evaluate_with_nature(tool_name, nature, input)
    }

    pub fn evaluate_with_nature(
        &self,
        tool_name: &str,
        nature: talos_core::tool::ToolNature,
        input: &Value,
    ) -> PermissionDecision {
        self.evaluate_profile(tool_name, &[ToolPermissionFacet::new(nature)], input)
    }

    /// Evaluates a tool invocation with all risk facets considered.
    ///
    /// Aggregation is conservative: any denied facet denies the whole call,
    /// otherwise any ask facet asks for approval, otherwise the call is
    /// allowed.
    pub fn evaluate_profile(
        &self,
        tool_name: &str,
        profile: &[ToolPermissionFacet],
        input: &Value,
    ) -> PermissionDecision {
        let request = PermissionRequest::native(tool_name, profile, input);
        self.evaluate_request(&request, &PermissionContext::compatibility())
            .decision()
    }

    /// Evaluates one explicit permission facet through the structured evaluator.
    pub fn evaluate_facet(
        &self,
        tool_name: &str,
        facet: &ToolPermissionFacet,
        input: &Value,
    ) -> PermissionDecision {
        self.evaluate_profile(tool_name, std::slice::from_ref(facet), input)
    }

    /// Evaluates one structured request and returns the authoritative report.
    ///
    /// Every facet is evaluated so observer diagnostics remain complete even
    /// after a Deny is found. Aggregate severity is conservative and the first
    /// input-order Deny message remains the compatibility projection.
    #[must_use]
    pub fn evaluate_request(
        &self,
        request: &PermissionRequest<'_>,
        context: &PermissionContext,
    ) -> PermissionDecisionReport {
        let inferred_facet;
        let facets = if request.facets().is_empty() {
            inferred_facet = [ToolPermissionFacet::new(infer_nature(request.tool_name()))];
            &inferred_facet[..]
        } else {
            request.facets()
        };

        let mut first_deny = None;
        let mut saw_ask = false;
        let mut reports = Vec::with_capacity(facets.len());
        let transitive_restriction = request
            .transitive_effects()
            .then(|| self.ordinary_transitive_effect_restriction())
            .flatten();

        for (facet_index, facet) in facets.iter().enumerate() {
            let (decision, source) = transitive_restriction.clone().unwrap_or_else(|| {
                self.evaluate_facet_structured(
                    request.tool_name(),
                    facet,
                    request.input(),
                    self.ordinary_workspace_files && request.ordinary_workspace_file(),
                )
            });
            match &decision {
                PermissionDecision::Allow => {}
                PermissionDecision::Ask => saw_ask = true,
                PermissionDecision::Deny(reason) if first_deny.is_none() => {
                    first_deny = Some(reason.clone());
                }
                PermissionDecision::Deny(_) => {}
            }
            reports.push(PermissionFacetDecision::new(
                facet_index,
                facet,
                resource_state(facet, request.input()),
                &decision,
                source,
            ));
        }

        let decision = if let Some(reason) = first_deny {
            PermissionDecision::Deny(reason)
        } else if saw_ask {
            PermissionDecision::Ask
        } else {
            PermissionDecision::Allow
        };

        PermissionDecisionReport::new(
            decision,
            context,
            request.provenance(),
            self.workspace_root.is_some(),
            self.trusted_workspace,
            reports,
        )
    }

    fn evaluate_facet_structured(
        &self,
        tool_name: &str,
        facet: &ToolPermissionFacet,
        input: &Value,
        ordinary_workspace_file: bool,
    ) -> (PermissionDecision, PermissionDecisionSource) {
        debug_assert_eq!(self.rules.len(), self.rule_metadata.len());
        if let Some(restriction) = self.native_pull_command_restriction(tool_name, facet) {
            return restriction;
        }
        let nature = facet.nature;
        if facet.resource_kind == Some(ToolResourceKind::Path)
            && let Some(root) = &self.workspace_root
            && let Some(resource) = facet
                .resource
                .as_ref()
                .cloned()
                .or_else(|| ResourceExtractor::extract(nature, input))
            && let Ok(path) = talos_core::tool::normalize_authorized_path(root, &resource)
            && self.protected_workspace_stores.iter().any(|store| {
                path.starts_with(store) || (nature == ToolNature::Write && store.starts_with(&path))
            })
        {
            return (
                PermissionDecision::Deny("host-owned workspace receipt store".into()),
                PermissionDecisionSource::WorkspaceBoundary,
            );
        }

        let mut matched_rule = None;
        let mut matched_deny = None;
        for (index, rule) in self.rules.iter().enumerate() {
            match rule.matches(
                tool_name,
                nature,
                input,
                facet.resource.as_deref(),
                facet.resource_kind,
            ) {
                Ok(true) => {
                    if matched_rule.is_none() {
                        matched_rule = Some((rule, self.rule_metadata[index]));
                    }
                    if matches!(rule.decision, PermissionDecision::Deny(_)) {
                        matched_deny = Some((rule, self.rule_metadata[index]));
                        break;
                    }
                }
                Ok(false) | Err(_) => continue,
            }
        }

        let matched_source = |metadata: PermissionRuleMetadata| PermissionDecisionSource::Rule {
            rule_id: metadata.id,
            rule_source: metadata.source,
        };

        // A persisted workspace trust decision is deliberately narrower than a
        // general permission Allow: it applies only to repo-contained writes.
        // Explicit Deny rules remain authoritative.
        if let Some((
            PermissionRule {
                decision: PermissionDecision::Deny(reason),
                ..
            },
            metadata,
        )) = matched_deny
        {
            return (
                PermissionDecision::Deny(reason.clone()),
                matched_source(metadata),
            );
        }

        if ordinary_workspace_file {
            // Explicit human checkpoints are not defaults and must survive the
            // product's ordinary-file convenience policy.
            if let Some((_, metadata)) =
                self.rules
                    .iter()
                    .zip(&self.rule_metadata)
                    .find(|(rule, metadata)| {
                        metadata.source == PermissionRuleSource::Explicit
                            && rule.decision == PermissionDecision::Ask
                            && rule
                                .matches(
                                    tool_name,
                                    nature,
                                    input,
                                    facet.resource.as_deref(),
                                    facet.resource_kind,
                                )
                                .unwrap_or(false)
                    })
            {
                return (PermissionDecision::Ask, matched_source(*metadata));
            }
            if matches!(tool_name, "read" | "write" | "edit")
                && matches!(nature, ToolNature::Read | ToolNature::Write)
                && facet_uses_path_resource(facet, input)
                && let Some(root) = &self.workspace_root
                && let Some(resource) = facet.resource.as_deref()
                && self.workspace_path_allowed(input, root, Some(resource))
                && ordinary_file_target(root, resource)
            {
                return (
                    PermissionDecision::Allow,
                    PermissionDecisionSource::WorkspaceTrust,
                );
            }
        }

        if self.trusted_workspace
            && let Some(ref root) = self.workspace_root
            && nature == ToolNature::Write
            && is_workspace_path_allowed_with_resource(input, root, facet.resource.as_deref())
        {
            return (
                PermissionDecision::Allow,
                PermissionDecisionSource::WorkspaceTrust,
            );
        }

        // SEC-001: only concrete path resources participate in the workspace
        // boundary. Read-only tools without a path retain their previous
        // default behavior.
        if facet_uses_path_resource(facet, input)
            && let Some(root) = &self.workspace_root
        {
            let in_workspace =
                is_workspace_path_allowed_with_resource(input, root, facet.resource.as_deref())
                    || (ordinary_workspace_file
                        && self.workspace_path_allowed(input, root, facet.resource.as_deref()));
            if !in_workspace {
                if let Some((rule, metadata)) = matched_rule
                    && rule_has_concrete_path_scope(rule)
                    && rule.decision == PermissionDecision::Allow
                {
                    return (rule.decision.clone(), matched_source(metadata));
                }
                return (
                    PermissionDecision::Ask,
                    PermissionDecisionSource::WorkspaceBoundary,
                );
            }
        }

        if let Some((rule, metadata)) = matched_rule {
            return (rule.decision.clone(), matched_source(metadata));
        }

        let decision = match nature {
            ToolNature::Read | ToolNature::Internal => PermissionDecision::Allow,
            ToolNature::Write | ToolNature::Execute | ToolNature::Network => {
                PermissionDecision::Ask
            }
        };
        (decision, PermissionDecisionSource::DefaultBehavior)
    }

    fn workspace_path_allowed(&self, input: &Value, root: &Path, resource: Option<&str>) -> bool {
        if is_workspace_path_allowed_with_resource(input, root, resource) {
            return true;
        }
        let Some(resource) = resource.or_else(|| input.get("path").and_then(Value::as_str)) else {
            return false;
        };
        let Ok(path) = talos_core::tool::normalize_authorized_path(root, resource) else {
            return false;
        };
        self.additional_roots
            .iter()
            .any(|entry| path.starts_with(entry.root()) && entry.validate())
    }

    /// Returns the configured workspace root, if any.
    #[must_use]
    pub fn workspace_root(&self) -> Option<&Path> {
        self.workspace_root.as_deref()
    }

    /// Builds exact path authorizations after a permission decision has been
    /// resolved by a composition root.
    ///
    /// Only path facets and dedicated Git capabilities produce authorizations. This method does not
    /// evaluate permission and must only be called after `Allow` or explicit
    /// user approval.
    pub fn execution_authorizations(
        &self,
        tool_name: &str,
        profile: &[ToolPermissionFacet],
        input: &Value,
        scope: ToolAuthorizationScope,
    ) -> Result<Vec<ToolExecutionAuthorization>, PermissionError> {
        let Some(root) = self.workspace_root.as_deref() else {
            return Ok(Vec::new());
        };
        let mut authorizations = Vec::new();
        for facet in profile {
            if tool_name == "git_pull"
                && facet.nature == ToolNature::Read
                && facet.resource_kind == Some(ToolResourceKind::Remote)
                && facet.resource.as_deref() == Some("git:pull-bounded-discovery")
            {
                authorizations.push(ToolExecutionAuthorization::for_git_pull_bounded_discovery(
                    scope,
                ));
                continue;
            }
            if facet.nature == ToolNature::Read
                && facet.resource_kind == Some(ToolResourceKind::Remote)
                && facet.resource.as_deref() == Some("git:auxiliary-path-resolution")
            {
                authorizations.push(
                    ToolExecutionAuthorization::for_git_auxiliary_path_resolution(tool_name, scope),
                );
                continue;
            }
            if !facet_uses_path_resource(facet, input) {
                continue;
            }
            let resource = facet
                .resource
                .clone()
                .or_else(|| ResourceExtractor::extract(facet.nature, input))
                .ok_or_else(|| {
                    PermissionError::InvalidRule(
                        "path permission facet has no concrete resource".to_string(),
                    )
                })?;
            let authorization = ToolExecutionAuthorization::for_path(
                tool_name,
                facet.nature,
                root,
                &resource,
                scope,
            )
            .map_err(|error| {
                PermissionError::InvalidRule(format!(
                    "failed to normalize authorized path '{resource}': {error}"
                ))
            })?;
            let authorization = if let Some(guard) = self
                .additional_roots
                .iter()
                .find(|entry| authorization.normalized_path().starts_with(entry.root()))
            {
                if guard.validate() {
                    authorization.with_workspace_guard(guard.clone())
                } else {
                    return Err(PermissionError::InvalidRule(
                        "workspace identity changed during admission".into(),
                    ));
                }
            } else {
                authorization
            };
            authorizations.push(authorization);
        }
        Ok(authorizations)
    }

    /// Evaluates a command execution request with access evidence (ADR-040).
    ///
    /// Evidence is observation, not authority. This method NEVER returns
    /// `Allow` based on evidence alone — it always defers to explicit rules
    /// or returns `Ask`. The evidence parameter is recorded for diagnostic
    /// purposes and future structured-allowlist integration, but cannot
    /// broaden trust on its own.
    ///
    /// Security properties:
    /// - Deny rules always win.
    /// - Evidence NEVER produces Allow by itself.
    /// - Without an explicit Allow rule, the decision is always Ask.
    pub fn evaluate_command_with_evidence(
        &self,
        tool_name: &str,
        command: &str,
        _evidence: &crate::access_evidence::AccessEvidence,
        input: &Value,
    ) -> PermissionDecision {
        let nature = talos_core::tool::ToolNature::Execute;

        let mut matched_rule = None;
        let mut matched_deny = None;
        for rule in &self.rules {
            match rule.matches(tool_name, nature, input, None, None) {
                Ok(true) => {
                    if matched_rule.is_none() {
                        matched_rule = Some(rule.decision.clone());
                    }
                    if matches!(rule.decision, PermissionDecision::Deny(_)) {
                        matched_deny = Some(rule.decision.clone());
                        break;
                    }
                }
                Ok(false) => continue,
                Err(_) => continue,
            }
        }

        if let Some(PermissionDecision::Deny(reason)) = &matched_deny {
            return PermissionDecision::Deny(reason.clone());
        }

        if let Some(decision) = matched_rule {
            return decision;
        }

        let _ = command;
        PermissionDecision::Ask
    }

    /// Loads rules from a JSON configuration value.
    ///
    /// The config should be an object with a `rules` array, where each element
    /// has `tool_name`, optional `path_pattern`, and `decision` fields.
    ///
    /// Custom rules are prepended to the existing ruleset, giving them higher
    /// precedence than defaults.
    ///
    /// # Example config
    ///
    /// ```json
    /// {
    ///   "rules": [
    ///     {
    ///       "tool_name": "bash",
    ///       "path_pattern": null,
    ///       "decision": "Allow"
    ///     },
    ///     {
    ///       "tool_name": "write",
    ///       "path_pattern": "src/**/*.rs",
    ///       "decision": "Deny"
    ///     }
    ///   ]
    /// }
    /// ```
    pub fn load_from_config(&mut self, config: &Value) -> Result<(), PermissionError> {
        let rules_array = config
            .get("rules")
            .and_then(Value::as_array)
            .ok_or_else(|| {
                PermissionError::InvalidRule("config must contain a 'rules' array".to_owned())
            })?;

        let mut custom_rules = Vec::new();
        let mut custom_metadata = Vec::new();
        for (i, rule_value) in rules_array.iter().enumerate() {
            let mut rule: PermissionRule = serde_json::from_value(rule_value.clone())
                .map_err(|e| PermissionError::InvalidRule(format!("rule at index {i}: {e}")))?;

            // For legacy rules (no nature set), infer nature from tool_name
            // and migrate path_pattern → resource for nature-based matching
            if rule.nature.is_none() && !rule.tool_name.is_empty() {
                rule.nature = Some(infer_nature(&rule.tool_name));
                if let Some(ref pattern) = rule.path_pattern {
                    rule.resource = Some(pattern.clone());
                    rule.resource_kind = Some(ResourceKind::Path);
                }
            }

            custom_rules.push(rule);
            custom_metadata.push(self.allocate_rule_metadata(PermissionRuleSource::Configured));
        }

        // Prepend custom rules so they take precedence over defaults
        let mut all_rules = custom_rules;
        all_rules.append(&mut self.rules);
        self.rules = all_rules;
        let mut all_metadata = custom_metadata;
        all_metadata.append(&mut self.rule_metadata);
        self.rule_metadata = all_metadata;

        Ok(())
    }
}

/// Returns true if the tool is a file operation that should benefit from
/// workspace-relative auto-approval.
fn infer_nature(tool_name: &str) -> talos_core::tool::ToolNature {
    let name_lower = tool_name.to_lowercase();
    if name_lower.starts_with("todo_") {
        // Safety net: todo tools always set Internal via permission_profile,
        // but `evaluate` (which uses this heuristic) must agree.
        return talos_core::tool::ToolNature::Internal;
    }
    if name_lower.contains("read")
        || name_lower.contains("list")
        || name_lower == "grep"
        || name_lower == "glob"
        || name_lower == "ls"
        || name_lower == "diff"
        || name_lower == "stat"
        || name_lower.starts_with("find")
    {
        talos_core::tool::ToolNature::Read
    } else if name_lower == "bash" || name_lower == "sh" {
        talos_core::tool::ToolNature::Execute
    } else if name_lower == "http_request" || name_lower == "web_search" {
        talos_core::tool::ToolNature::Network
    } else {
        talos_core::tool::ToolNature::Write
    }
}

fn is_workspace_path_allowed_with_resource(
    input: &Value,
    root: &Path,
    explicit_resource: Option<&str>,
) -> bool {
    if let Some(resource) = explicit_resource {
        return is_path_in_workspace(resource, root);
    }

    for key in &["path", "file"] {
        if let Some(path_str) = input.get(*key).and_then(Value::as_str)
            && is_path_in_workspace(path_str, root)
        {
            return true;
        }
    }
    false
}

fn facet_uses_path_resource(facet: &ToolPermissionFacet, input: &Value) -> bool {
    let kind = facet
        .resource_kind
        .map(ResourceKind::from)
        .unwrap_or_else(|| match facet.nature {
            ToolNature::Read | ToolNature::Write => ResourceKind::Path,
            ToolNature::Execute => ResourceKind::Command,
            ToolNature::Network => ResourceKind::Domain,
            ToolNature::Internal => ResourceKind::Remote,
        });
    kind == ResourceKind::Path
        && (facet.resource.is_some() || ResourceExtractor::extract(facet.nature, input).is_some())
}

fn resource_state(facet: &ToolPermissionFacet, input: &Value) -> PermissionResourceState {
    if facet.resource.is_some() || ResourceExtractor::extract(facet.nature, input).is_some() {
        return PermissionResourceState::Present;
    }

    let kind = facet
        .resource_kind
        .map(ResourceKind::from)
        .unwrap_or_else(|| match facet.nature {
            ToolNature::Read | ToolNature::Write => ResourceKind::Path,
            ToolNature::Execute => ResourceKind::Command,
            ToolNature::Network => ResourceKind::Domain,
            ToolNature::Internal => ResourceKind::Remote,
        });

    if matches!(
        facet.nature,
        ToolNature::Write | ToolNature::Execute | ToolNature::Network
    ) || facet.resource_kind.is_some()
        || matches!(kind, ResourceKind::Command | ResourceKind::Domain)
    {
        PermissionResourceState::MissingOrInvalid
    } else {
        PermissionResourceState::NotRequired
    }
}

fn rule_has_concrete_path_scope(rule: &PermissionRule) -> bool {
    let kind = rule.resource_kind.unwrap_or(match rule.nature {
        Some(ToolNature::Read | ToolNature::Write) => ResourceKind::Path,
        Some(ToolNature::Execute) => ResourceKind::Command,
        Some(ToolNature::Network) => ResourceKind::Domain,
        Some(ToolNature::Internal) | None => ResourceKind::Remote,
    });
    kind == ResourceKind::Path && (rule.resource.is_some() || rule.path_pattern.is_some())
}

/// Checks whether `path` is within (or relative to) the workspace `root`.
///
/// Relative paths are resolved against the workspace root. Existing paths are
/// canonicalized through their nearest existing ancestor so missing targets
/// respect workspace aliases while symlink escapes remain outside the boundary.
fn is_path_in_workspace(path_str: &str, root: &Path) -> bool {
    let Ok(root) = std::fs::canonicalize(root) else {
        return false;
    };
    let path = Path::new(path_str);
    let candidate = if path.is_absolute() {
        path.to_owned()
    } else {
        root.join(path)
    };
    let mut ancestor = candidate.as_path();
    loop {
        if let Ok(resolved) = ancestor.canonicalize() {
            return resolved.starts_with(&root);
        }
        // Existing but unresolvable entries (including dangling links) are not
        // missing suffixes. Do not collapse `..` across a symlink or missing
        // component: preserve OS path traversal semantics.
        if ancestor.symlink_metadata().is_ok() || ancestor.file_name().is_none() {
            return false;
        }
        let Some(parent) = ancestor.parent() else {
            return false;
        };
        ancestor = parent;
    }
}

impl Default for PermissionEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
#[path = "permission_tests.rs"]
mod tests;

#[cfg(test)]
mod transitive_effect_tests;

fn ordinary_file_target(root: &Path, resource: &str) -> bool {
    let Ok(path) = talos_core::tool::normalize_authorized_path(root, resource) else {
        return false;
    };
    if path.is_dir() {
        return false;
    }
    !path.components().any(|part| {
        let name = part.as_os_str().to_string_lossy().to_ascii_lowercase();
        matches!(
            name.as_str(),
            ".git"
                | ".ssh"
                | ".aws"
                | ".talos"
                | ".codex"
                | ".agents"
                | ".gnupg"
                | ".env"
                | "credentials"
                | "id_rsa"
                | "id_ed25519"
        ) || name.starts_with(".env.")
            || name.ends_with(".pem")
            || name.ends_with(".key")
    })
}
