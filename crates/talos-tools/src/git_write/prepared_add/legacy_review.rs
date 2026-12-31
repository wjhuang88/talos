//! Offline contract test. Only the trusted prompt sees the exact arguments.
//! No production route from Unsupported to execution exists.
use super::super::tests::fixture;
use super::*;
use std::time::{Duration, Instant};
use talos_core::tool::{
    PreparedPlanIdentity, ToolNature, ToolPermissionFacet, ToolProvenance, ToolResourceKind,
};
use talos_permission::{
    HumanOnceChallenge, InteractionCapability, PermissionContext, PermissionEngine, PermissionMode,
    PermissionRequest, PermissionSessionState,
};

fn review(plan: &AddPlan, failure: DiscoveryFailure) -> Option<String> {
    let DiscoveryFailure::Unsupported(query) = failure else {
        return None;
    };
    if plan.phase != Phase::SenderConfiguration {
        return None;
    }
    let retained = match &plan.operation {
        Operation::Checkout(_) => plan.native_checkout_command.as_ref()?,
        Operation::Commit(_) => plan.native_commit_command.as_ref()?,
        _ => return None,
    };
    let command = retained.command();
    let cmd = command.as_std();
    if cmd.get_program() != plan.program || cmd.get_current_dir()? != plan.repository.workdir {
        return None;
    }
    // Rust-style ASCII escaping keeps control characters, bidi and argument
    // separators unambiguous. Refuse values that would require lossy display.
    let quote = |s: &std::ffi::OsStr| Some(format!("\"{}\"", s.to_str()?.escape_default()));
    let argv = cmd.get_args().map(quote).collect::<Option<Vec<_>>>()?;
    let text = format!(
        "Unsupported Git discovery: {}\nExecutable: {}\nCwd: {}\nArguments: [{}]\nConfigured helpers may modify files, access networks and start other programs. Effects are not confined. No rollback guarantee.\nApprove once / Deny",
        query.variable(),
        quote(cmd.get_program())?,
        quote(cmd.get_current_dir()?.as_os_str())?,
        argv.join(", ")
    );
    Some(text)
}

#[test]
fn i363_frozen_command_review_to_single_response_without_dispatch() {
    for (input, checkout) in [
        (serde_json::json!({"branch":"-"}), true),
        (
            serde_json::json!({"message":"line one\n\u{1b}[2J\u{202e}end","all":true}),
            false,
        ),
    ] {
        let root = fixture();
        let mut plan = if checkout {
            AddPlan::prepare_checkout(root.path(), &input, ToolProvenance::Native)
        } else {
            AddPlan::prepare_commit(root.path(), &input, ToolProvenance::Native)
        }
        .expect("prepared");
        let query = RootQuery::AttrGlobal;
        let classify = |code| {
            query.classify_failure(
                &plan.operation,
                plan.phase,
                Some(code),
                b"",
                b"usage: git var (-l | <variable>)\n",
            )
        };
        assert!(review(&plan, classify(1)).is_none());
        let text = review(&plan, classify(129)).expect("review");
        assert!(text.is_ascii() && !text.contains('\u{1b}'));
        assert_eq!(text.lines().count(), 6);
        let expected = if checkout {
            r#"Arguments: ["--no-pager", "--literal-pathspecs", "checkout", "@{-1}", "--"]"#
        } else {
            r#"Arguments: ["--no-pager", "--literal-pathspecs", "-c", "maintenance.autoDetach=false", "-c", "gc.autoDetach=false", "commit", "-m", "line one\n\u{1b}[2J\u{202e}end", "--all"]"#
        };
        assert_eq!(text.lines().nth(3), Some(expected));
        let facets = [
            ToolPermissionFacet::with_resource(
                ToolNature::Read,
                plan.repository.workdir.to_str().expect("fixture path"),
                ToolResourceKind::Path,
            ),
            ToolPermissionFacet::with_resource(
                ToolNature::Execute,
                plan.program.to_str().expect("fixture path"),
                ToolResourceKind::Command,
            ),
            ToolPermissionFacet::with_resource(
                ToolNature::Execute,
                plan.operation.command_capability().expect("command"),
                ToolResourceKind::Remote,
            ),
        ];
        let request = PermissionRequest::native(plan.operation.name(), &facets, &input);
        let state = PermissionSessionState::new(PermissionEngine::with_workspace_root(
            plan.repository.workdir.clone(),
        ));
        let ctx = PermissionContext::new(
            PermissionMode::Interactive,
            InteractionCapability::Available,
        );
        for (same_plan, stale_policy, changed_env) in [
            (false, false, false),
            (true, true, false),
            (true, false, false),
            (true, false, true),
        ] {
            let identity = PreparedPlanIdentity::new_human_once();
            let challenge = HumanOnceChallenge::begin(
                &state,
                &request,
                &ctx,
                &identity,
                Instant::now() + Duration::from_secs(30),
            )
            .expect("challenge");
            let id = challenge.request_id();
            let (pending, endpoint) = challenge.into_response_pair();
            let decision = endpoint.allow_once(id).expect("simulated input");
            if stale_policy {
                state.invalidate_pending().expect("invalidate");
            }
            if changed_env {
                plan.environment.insert("I363_TEST".into(), "secret".into());
            }
            let other = PreparedPlanIdentity::new_human_once();
            let result = pending.check_decision(
                decision,
                &state,
                &request,
                &ctx,
                if same_plan { &identity } else { &other },
            );
            assert_eq!(result.is_ok(), same_plan && !stale_policy);
            // Matching an answer cannot establish that the writer still matches.
            if result.is_ok() {
                let check = plan.revalidate();
                if changed_env {
                    assert!(
                        check
                            .expect_err("environment drift")
                            .to_string()
                            .contains("command changed")
                    );
                } else {
                    check.expect("unchanged plan");
                }
            }
        }
        assert_eq!(state.grant_count().expect("store"), 0);
    }
}
