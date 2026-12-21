//! A private one-hop decision for an already admitted native HTTP request.
use super::*;
use talos_core::message::ToolCall;
use talos_core::tool::{ToolHttpRedirect, ToolHttpRedirectGate, ToolNature, ToolResourceKind};
use talos_permission::PermissionStateSnapshot;
use talos_plugin::{HookContext, HookEvent, HookOutcome, HookRegistry};

pub(crate) struct HttpRedirectGate<'a> {
    pub(crate) pipeline: &'a PermissionPipeline,
    pub(crate) snapshot: PermissionStateSnapshot,
    pub(crate) call: &'a ToolCall,
    pub(crate) workspace: &'a std::path::Path,
    pub(crate) hooks: &'a HookRegistry,
    pub(crate) context: &'a HookContext,
    pub(crate) budget: Duration,
}

#[async_trait]
impl ToolHttpRedirectGate for HttpRedirectGate<'_> {
    fn permits_save(
        &self,
        grant: &talos_core::tool::ToolExecutionAuthorization,
        nature: ToolNature,
    ) -> bool {
        self.call.name == "save_url"
            && self
                .call
                .input
                .get("destination")
                .and_then(serde_json::Value::as_str)
                .is_some_and(|path| grant.authorizes_path("save_url", nature, self.workspace, path))
            && self.current()
    }

    async fn allow(&self, hop: ToolHttpRedirect<'_>) -> bool {
        let deadline = Instant::now() + self.budget;
        matches!(
            timeout_at(
                deadline,
                std::panic::AssertUnwindSafe(self.review(hop, deadline)).catch_unwind()
            )
            .await,
            Ok(Ok(Some(())))
        )
    }
}

impl HttpRedirectGate<'_> {
    fn current(&self) -> bool {
        self.pipeline
            .state
            .with_current_snapshot(self.snapshot, || ())
            .ok()
            .flatten()
            .is_some()
    }

    async fn review(&self, hop: ToolHttpRedirect<'_>, deadline: Instant) -> Option<()> {
        if !self.current() {
            return None;
        }
        let pipeline = self.pipeline;
        let state = &pipeline.state;
        let context = &pipeline.context;
        let origin = if hop.from_origin == hop.to_origin {
            "same origin"
        } else {
            "new origin, caller headers removed"
        };
        let body = if hop.dropped_body {
            "body discarded"
        } else {
            "no body"
        };
        let file = if self.call.name == "save_url" {
            "Download for the original destination. Write permission is separate."
        } else {
            "No file write."
        };
        let summary = format!(
            "HTTP {}. {} {} to {} {} ({origin}, {body}). Path and query hidden. {file} Approve only this hop.",
            hop.status, hop.previous_method, hop.from_origin, hop.method, hop.to_origin,
        );
        let profile = [ToolPermissionFacet::with_resource(
            ToolNature::Network,
            hop.host,
            ToolResourceKind::Domain,
        )
        .with_description(&summary)];
        // A nonce separates even identical consecutive Locations. The tool
        // holds the sole pending Request on this future's stack. Neither
        // hooks nor an approval display can provide or replace its bytes.
        let identity = serde_json::json!({
            "invocation": self.call.id, "hop": uuid::Uuid::new_v4().to_string()
        });
        let request = PermissionRequest::native(&self.call.name, &profile, &identity)
            .with_transitive_effects();
        let display = ToolCall {
            id: self.call.id.clone(),
            name: self.call.name.clone(),
            input: serde_json::json!({"redirect": summary}),
        };
        for event in [
            HookEvent::OnToolCallProposed { call: &display },
            HookEvent::BeforePermissionCheck { call: &display },
        ] {
            if !matches!(
                self.hooks
                    .dispatch_permission_gate(self.context, event)
                    .await,
                HookOutcome::Continue(_)
            ) {
                return None;
            }
        }
        let (initial, report) = state
            .try_begin_invocation_with_report(&request, context)
            .ok()?;
        if matches!(initial, PermissionInvocation::Deny(_)) || !self.current() {
            return None;
        }
        let explicit_ask = report.facets().iter().any(|facet| {
            facet.outcome() == PermissionOutcome::Ask
                && matches!(
                    facet.source(),
                    PermissionDecisionSource::Rule {
                        rule_source: PermissionRuleSource::Explicit,
                        ..
                    }
                )
        });
        if hop.status == 302 || explicit_ask {
            if context.interaction() != InteractionCapability::Available {
                return None;
            }
            let resolver = pipeline.resolver.as_ref()?;
            let preview = match &initial {
                PermissionInvocation::Ask { once, .. } => once.preview().clone(),
                _ => state.try_preview_once(&request, context).ok()?,
            };
            let session_id = self.snapshot.session_id.stable_id();
            let approval = PermissionApprovalRequest {
                tool_name: self.call.name.clone(),
                provenance: ToolProvenance::Native,
                arguments: display.input.clone(),
                summary_fields: vec!["redirect".to_owned()],
                preview,
                binding: PermissionBinding {
                    session_id: session_id.clone(),
                    revisions: self.snapshot.revisions.as_array(),
                    mode: context.mode(),
                    interaction: context.interaction(),
                },
            };
            let remaining = deadline.checked_duration_since(Instant::now())?;
            let answer = REVIEW_SESSION_ID
                .scope(
                    session_id,
                    resolver.resolve_http_redirect(approval, remaining),
                )
                .await
                .ok()?;
            if answer.attribution() != ApprovalAttribution::ObservedHuman
                || answer.choice() == &ApprovalChoice::Deny
            {
                return None;
            }
        }
        if !self.current() {
            return None;
        }
        // For other codes the initial transitive approval covers normal
        // configuration-level Ask. Never install a session grant here.
        let pending = match initial {
            PermissionInvocation::Allow(pending) => *pending,
            PermissionInvocation::Ask { once, .. } => {
                state.try_approve_once(*once, &request, context).ok()?
            }
            PermissionInvocation::Deny(_) => return None,
        };
        let event = HookEvent::AfterPermissionCheck {
            call: &display,
            decision: PermissionDecision::Allow,
        };
        if !matches!(
            self.hooks
                .dispatch_permission_gate(self.context, event)
                .await,
            HookOutcome::Continue(_)
        ) || !self.current()
            || Instant::now() >= deadline
        {
            return None;
        }
        state.try_admit(pending, &request, context).ok()?;
        (self.current() && Instant::now() < deadline).then_some(())
    }
}
