use super::*;
use crate::{
    GrantError, GrantScope, GrantSource, PermissionContext, PermissionInvocation,
    PermissionOutcome, PermissionRequest, PermissionRule, PermissionSessionState,
};
use talos_core::tool::PreparedPlanIdentity;

fn profile(root: &std::path::Path) -> Vec<ToolPermissionFacet> {
    vec![
        ToolPermissionFacet::with_resource(
            ToolNature::Read,
            root.to_string_lossy(),
            ToolResourceKind::Path,
        ),
        ToolPermissionFacet::with_resource(
            ToolNature::Execute,
            root.join("git").to_string_lossy(),
            ToolResourceKind::Command,
        ),
        ToolPermissionFacet::with_resource(
            ToolNature::Execute,
            CAPABILITY,
            ToolResourceKind::Remote,
        ),
    ]
}

#[test]
fn undiscovered_transitive_deny_wins_over_allow_and_workspace_trust() {
    let root = std::env::current_dir().expect("workspace");
    let input = serde_json::json!({"remote": "origin"});
    let facets = profile(&root);
    for nature in [
        ToolNature::Read,
        ToolNature::Write,
        ToolNature::Execute,
        ToolNature::Network,
    ] {
        let mut engine = PermissionEngine::with_workspace_root(root.clone());
        engine.set_trusted_workspace(true);
        engine.add_rule(PermissionRule::new_nature(
            ToolNature::Execute,
            None,
            None,
            PermissionDecision::Allow,
        ));
        engine.add_rule(PermissionRule::new_nature(
            nature,
            Some("not-a-known-resource/**".into()),
            None,
            PermissionDecision::Deny("sensitive restriction text".into()),
        ));
        // The ordinary explicit profile cannot see the undiscovered effect.
        assert!(!matches!(
            engine.evaluate_profile("git_pull", &facets[..2], &input),
            PermissionDecision::Deny(_)
        ));
        let report = engine.evaluate_request(
            &PermissionRequest::native("git_pull", &facets, &input),
            &PermissionContext::compatibility(),
        );
        assert_eq!(report.outcome(), PermissionOutcome::Deny, "{nature:?}");
        assert!(
            !serde_json::to_string(&report)
                .expect("report")
                .contains("sensitive")
        );
    }
}

#[test]
fn legacy_path_restriction_cannot_be_assumed_disjoint_from_helpers() {
    let root = std::env::current_dir().expect("workspace");
    let mut engine = PermissionEngine::with_workspace_root(root.clone());
    engine.add_rule(PermissionRule::new(
        "write_file",
        Some("private/**".into()),
        PermissionDecision::Deny("private".into()),
    ));
    assert!(matches!(
        engine.evaluate_profile("git_pull", &profile(&root), &serde_json::json!({})),
        PermissionDecision::Deny(_)
    ));
}

#[test]
fn explicit_ask_on_unknown_effect_retains_human_checkpoint_and_deny_precedence() {
    let root = std::env::current_dir().expect("workspace");
    let facets = profile(&root);
    let input = serde_json::json!({});
    let mut engine = PermissionEngine::with_workspace_root(root.clone());
    engine.add_rule(PermissionRule::new_nature(
        ToolNature::Write,
        Some("private/**".into()),
        None,
        PermissionDecision::Ask,
    ));
    let request = PermissionRequest::native("git_pull", &facets, &input);
    let report = engine.evaluate_request(&request, &PermissionContext::compatibility());
    let command = report.facets().last().expect("command report");
    assert_eq!(command.outcome(), PermissionOutcome::Ask);
    assert!(matches!(
        command.source(),
        PermissionDecisionSource::Rule {
            rule_source: PermissionRuleSource::Explicit,
            ..
        }
    ));
    engine.add_rule(PermissionRule::new_nature(
        ToolNature::Network,
        Some("unknown.example".into()),
        None,
        PermissionDecision::Deny("deny".into()),
    ));
    assert!(matches!(
        engine.evaluate_profile("git_pull", &facets, &input),
        PermissionDecision::Deny(_)
    ));
}

#[test]
fn default_and_configured_ask_do_not_become_explicit_human_only() {
    let root = std::env::current_dir().expect("workspace");
    let mut engine = PermissionEngine::with_workspace_root(root.clone());
    engine.load_from_config(&serde_json::json!({"rules": [{"nature": "Write", "resource": "private/**", "decision": "Ask"}]})).expect("configuration");
    let facets = profile(&root);
    let input = serde_json::json!({});
    let report = engine.evaluate_request(
        &PermissionRequest::native("git_pull", &facets, &input),
        &PermissionContext::compatibility(),
    );
    assert_eq!(report.outcome(), PermissionOutcome::Ask);
    assert!(!matches!(
        report.facets().last().expect("command").source(),
        PermissionDecisionSource::Rule {
            rule_source: PermissionRuleSource::Explicit,
            ..
        }
    ));
}

#[test]
fn internal_restrictions_do_not_describe_process_effects() {
    let root = std::env::current_dir().expect("workspace");
    let mut engine = PermissionEngine::with_workspace_root(root.clone());
    engine.add_rule(PermissionRule::new_nature(
        ToolNature::Internal,
        None,
        None,
        PermissionDecision::Deny("internal".into()),
    ));
    assert_eq!(
        engine.evaluate_profile("git_pull", &profile(&root), &serde_json::json!({})),
        PermissionDecision::Ask
    );
}

#[test]
fn capability_is_closed_to_pull_execute_remote_with_bound_root_and_program() {
    let root = std::env::current_dir().expect("workspace");
    let input = serde_json::json!({});
    let base = profile(&root);
    let valid = |tool, facets: &[ToolPermissionFacet]| {
        crate::grant::compiled_identity(
            &PermissionRequest::native(tool, facets, &input),
            Some(&root),
        )
        .is_ok()
    };
    assert!(valid("git_pull", &base));
    assert!(!valid("git_push", &base));
    assert!(!valid("bash", &base));
    for missing in [0, 1] {
        let mut facets = base.clone();
        facets.remove(missing);
        assert!(!valid("git_pull", &facets));
    }
    for nature in [
        ToolNature::Read,
        ToolNature::Write,
        ToolNature::Network,
        ToolNature::Internal,
    ] {
        let mut facets = base.clone();
        facets[2].nature = nature;
        assert!(!valid("git_pull", &facets));
    }
    for kind in [
        None,
        Some(ToolResourceKind::Path),
        Some(ToolResourceKind::Command),
    ] {
        let mut facets = base.clone();
        facets[2].resource_kind = kind;
        assert!(!valid("git_pull", &facets));
    }
}

#[test]
fn generic_session_approval_is_once_only_and_cannot_use_legacy_proof() {
    let root = std::env::current_dir().expect("workspace");
    let state = PermissionSessionState::new(PermissionEngine::with_workspace_root(root.clone()));
    let mut facets = profile(&root);
    facets[2].description = Some("frozen native Pull and transitive configured helpers".into());
    let input = serde_json::json!({"remote": "origin"});
    let request = PermissionRequest::native("git_pull", &facets, &input);
    let context = PermissionContext::compatibility();
    let PermissionInvocation::Ask { session, .. } =
        state.begin_invocation(&request, &context).expect("begin")
    else {
        panic!("approval required")
    };
    assert_eq!(session.preview().scope(), GrantScope::Once);
    assert_eq!(
        session.preview().notes(),
        &["frozen native Pull and transitive configured helpers"]
    );
    let pending = state
        .approve_session(*session, &request, &context, GrantSource::SdkHostApproval)
        .expect("one invocation");
    assert_eq!(state.grant_count().expect("store"), 0);
    let proof = state
        .try_admit_invocation(pending, &request, &context)
        .expect("proof");
    assert!(matches!(
        proof.consume_for(&request),
        Err(GrantError::AdmissionInvalidated)
    ));
    assert!(matches!(
        state
            .begin_invocation(&request, &context)
            .expect("next call"),
        PermissionInvocation::Ask { .. }
    ));
}

#[test]
fn prepared_command_proof_binds_plan_input_and_policy_generation() {
    let root = std::env::current_dir().expect("workspace");
    let facets = profile(&root);
    let input = serde_json::json!({"remote": "origin"});
    let changed = serde_json::json!({"remote": "other"});
    let request = PermissionRequest::native("git_pull", &facets, &input);
    let context = PermissionContext::compatibility();
    for mutation in 0..4 {
        let state =
            PermissionSessionState::new(PermissionEngine::with_workspace_root(root.clone()));
        let proposal = state
            .propose(&request, &context, GrantScope::Once)
            .expect("proposal");
        let pending = state
            .approve_once(proposal, &request, &context)
            .expect("approve");
        let plan = PreparedPlanIdentity::new();
        let proof = state
            .try_admit_prepared_invocation(pending, &request, &context, &plan)
            .expect("admit");
        match mutation {
            0 => {
                proof
                    .consume_for_prepared(&request, &plan)
                    .expect("exact command proof");
            }
            1 => assert!(matches!(
                proof.consume_for_prepared(&request, &PreparedPlanIdentity::new()),
                Err(GrantError::AdmissionInvalidated)
            )),
            2 => assert!(matches!(
                proof.consume_for_prepared(
                    &PermissionRequest::native("git_pull", &facets, &changed),
                    &plan
                ),
                Err(GrantError::AdmissionInvalidated)
            )),
            _ => {
                let mut engine = PermissionEngine::with_workspace_root(root.clone());
                engine.add_rule(PermissionRule::new_nature(
                    ToolNature::Write,
                    Some("private/**".into()),
                    None,
                    PermissionDecision::Deny("new policy".into()),
                ));
                state.replace_policy(engine).expect("publish restriction");
                assert!(matches!(
                    proof.consume_for_prepared(&request, &plan),
                    Err(GrantError::AdmissionInvalidated)
                ));
            }
        }
    }
}

#[test]
fn git_operation_authority_preserves_unknown_effect_restrictions_before_allow() {
    let root = std::env::current_dir().expect("root");
    let input = serde_json::json!({});
    for (tool, capability) in [
        ("git_add", "git:add-command"),
        ("git_commit", "git:commit-command"),
        ("git_checkout", "git:checkout-command"),
        ("git_push", "git:push-command"),
    ] {
        let mut facets = profile(&root);
        facets.last_mut().expect("capability").resource = Some(capability.into());
        for decision in [
            PermissionDecision::Ask,
            PermissionDecision::Deny("private".into()),
        ] {
            let mut engine = PermissionEngine::with_workspace_root(root.clone());
            engine.set_trusted_workspace(true);
            engine.add_rule(PermissionRule::new_nature(
                ToolNature::Execute,
                None,
                None,
                PermissionDecision::Allow,
            ));
            engine.add_rule(PermissionRule::new_nature(
                ToolNature::Write,
                Some("undiscovered/**".into()),
                None,
                decision,
            ));
            let request = PermissionRequest::native(tool, &facets, &input);
            let report = engine.evaluate_request(&request, &PermissionContext::compatibility());
            assert_eq!(
                report.outcome(),
                PermissionOutcome::Deny,
                "{tool}: unconfined scoped restriction must be terminal"
            );
        }
        let state =
            PermissionSessionState::new(PermissionEngine::with_workspace_root(root.clone()));
        let request = PermissionRequest::native(tool, &facets, &input);
        let context = PermissionContext::compatibility();
        let proposal = state
            .propose(&request, &context, GrantScope::Session)
            .expect("proposal");
        assert_eq!(proposal.preview().scope(), GrantScope::Once);
        let wrong = PermissionRequest::native("git_pull", &facets, &input);
        assert!(
            state.propose(&wrong, &context, GrantScope::Once).is_err(),
            "{tool}: capability cannot impersonate Pull"
        );
    }
}

#[test]
fn checkout_and_commit_command_proofs_reject_cross_stage_and_policy_drift() {
    let root = std::env::current_dir().expect("workspace");
    let input = serde_json::json!({});
    let context = PermissionContext::compatibility();
    for (tool, capability) in [
        ("git_checkout", "git:checkout-command"),
        ("git_commit", "git:commit-command"),
    ] {
        let mut facets = profile(&root);
        facets.last_mut().expect("capability").resource = Some(capability.into());
        let request = PermissionRequest::native(tool, &facets, &input);
        for drift in [false, true] {
            let state =
                PermissionSessionState::new(PermissionEngine::with_workspace_root(root.clone()));
            let proposal = state
                .propose(&request, &context, GrantScope::Once)
                .expect("proposal");
            let pending = state
                .approve_once(proposal, &request, &context)
                .expect("approve");
            let plan = PreparedPlanIdentity::new();
            let proof = state
                .try_admit_prepared_invocation(pending, &request, &context, &plan)
                .expect("admit");
            if drift {
                let mut engine = PermissionEngine::with_workspace_root(root.clone());
                engine.add_rule(PermissionRule::new_nature(
                    ToolNature::Write,
                    Some("undiscovered/**".into()),
                    None,
                    PermissionDecision::Deny("new restriction".into()),
                ));
                state.replace_policy(engine).expect("publish restriction");
                assert!(matches!(
                    proof.consume_for_prepared(&request, &plan),
                    Err(GrantError::AdmissionInvalidated)
                ));
            } else {
                assert!(matches!(
                    proof.consume_for_prepared(&request, &PreparedPlanIdentity::new()),
                    Err(GrantError::AdmissionInvalidated)
                ));
            }
            assert_eq!(state.grant_count().expect("store"), 0);
        }
    }
}

#[test]
fn i363_checkout_and_commit_replies_are_not_interchangeable() {
    let root = std::env::current_dir().expect("workspace");
    let state = PermissionSessionState::new(PermissionEngine::with_workspace_root(root.clone()));
    let context = PermissionContext::new(
        crate::PermissionMode::Interactive,
        crate::InteractionCapability::Available,
    );
    let input = serde_json::json!({});
    let mut checkout = profile(&root);
    checkout.last_mut().expect("capability").resource = Some("git:checkout-command".into());
    let mut commit = profile(&root);
    commit.last_mut().expect("capability").resource = Some("git:commit-command".into());
    let checkout = PermissionRequest::native("git_checkout", &checkout, &input);
    let commit = PermissionRequest::native("git_commit", &commit, &input);
    for (request, other) in [(&checkout, &commit), (&commit, &checkout)] {
        let plan = PreparedPlanIdentity::new_human_once();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
        let issue = || {
            crate::HumanOnceChallenge::begin(&state, request, &context, &plan, deadline)
                .expect("challenge")
        };
        let challenge = issue();
        let id = challenge.request_id();
        assert!(
            challenge
                .check_reply(id, &state, other, &context, &plan)
                .is_err()
        );
        let challenge = issue();
        let id = challenge.request_id();
        challenge
            .check_reply(id, &state, request, &context, &plan)
            .expect("matching reply");
    }
    assert_eq!(state.grant_count().expect("store"), 0);
}
