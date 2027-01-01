//! Host-side waiting for a single HumanOnce response.

use std::time::Instant;

use talos_core::tool::PreparedPlanIdentity;
use talos_permission::{
    GrantError, HumanOnceChallenge, HumanOnceDecision, HumanOnceResponder, PermissionContext,
    PermissionRequest, PermissionSessionState,
};
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

/// Correlate one response under the caller's original deadline and cancellation token.
/// The host must authenticate input, display the complete immutable command and
/// clean up the prompt when its future is dropped. Return None on loss of input.
/// Success only checks correlation. It grants no authority. Recheck cancellation,
/// evidence and the deadline independently before any later admission.
pub async fn check_host_response<F>(
    session: &PermissionSessionState,
    request: &PermissionRequest<'_>,
    context: &PermissionContext,
    plan: &PreparedPlanIdentity,
    deadline: Instant,
    cancel: &CancellationToken,
    prompt: impl FnOnce(Uuid, HumanOnceResponder) -> F,
) -> Result<(), GrantError>
where
    F: Future<Output = Option<HumanOnceDecision>>,
{
    let challenge = HumanOnceChallenge::begin(session, request, context, plan, deadline)?;
    let id = challenge.request_id();
    let (pending, responder) = challenge.into_response_pair();
    let revoke = pending.cancellation_callback();
    let until = tokio::time::Instant::from_std(deadline);
    let response = tokio::select! {
        biased;
        _ = cancel.cancelled() => None,
        _ = tokio::time::sleep_until(until) => None,
        response = async { prompt(id, responder).await } => response,
    };
    let Some(decision) =
        response.filter(|_| !cancel.is_cancelled() && tokio::time::Instant::now() < until)
    else {
        revoke();
        return Err(GrantError::AdmissionInvalidated);
    };
    pending.check_decision(decision, session, request, context, plan)?;
    if cancel.is_cancelled() || tokio::time::Instant::now() >= until {
        return Err(GrantError::AdmissionInvalidated);
    }
    Ok(())
}

/// Deliver a single sensitive Git display and its matching response endpoint
/// together. The host must authenticate input and never forward text to logs,
/// history or the model. This does not verify eligibility or admit a writer.
pub async fn check_git_response<F>(
    session: &PermissionSessionState,
    request: &PermissionRequest<'_>,
    context: &PermissionContext,
    review: talos_core::tool::GitCommandReview,
    deadline: Instant,
    cancel: &CancellationToken,
    prompt: impl FnOnce(Uuid, String, HumanOnceResponder) -> F,
) -> Result<(), GrantError>
where
    F: Future<Output = Option<HumanOnceDecision>>,
{
    if !request.matches_git_review(&review) {
        return Err(GrantError::AdmissionInvalidated);
    }
    check_host_response(
        session,
        request,
        context,
        review.identity(),
        deadline,
        cancel,
        |id, endpoint| prompt(id, review.prompt_text().to_owned(), endpoint),
    )
    .await
}

/// Present one exact review over a dedicated, already authenticated host stream.
/// The caller must provide an exclusive, non-logging, disposable channel and
/// authenticate the operator. Never attach shared stdin or a model transport.
/// The displayed ID prevents stale replies, but is public and proves no identity.
/// Dropping the future drops the stream. Success is correlation only.
pub async fn check_git_terminal_response(
    session: &PermissionSessionState,
    request: &PermissionRequest<'_>,
    context: &PermissionContext,
    review: talos_core::tool::GitCommandReview,
    deadline: Instant,
    cancel: &CancellationToken,
    mut stream: impl tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin,
) -> Result<(), GrantError> {
    use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};

    check_git_response(
        session,
        request,
        context,
        review,
        deadline,
        cancel,
        |id, text, endpoint| async move {
            let expected = format!("approve {id}");
            let display =
                format!("{text}\nType {expected} to approve once. Any other line denies.\n");
            stream.write_all(display.as_bytes()).await.ok()?;
            stream.flush().await.ok()?;
            if cancel.is_cancelled() || Instant::now() >= deadline {
                return None;
            }

            // At most the exact reply plus CRLF. Never trim, retry or forward input.
            let mut line = Vec::new();
            let mut reader = BufReader::new(stream.take((expected.len() + 2) as u64));
            reader.read_until(b'\n', &mut line).await.ok()?;
            let body = line
                .strip_suffix(b"\r\n")
                .or_else(|| line.strip_suffix(b"\n"));
            if body == Some(expected.as_bytes()) {
                endpoint.allow_once(id).ok()
            } else {
                Some(endpoint.deny())
            }
        },
    )
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    use talos_core::tool::{ToolNature, ToolPermissionFacet};
    use talos_permission::{InteractionCapability, PermissionEngine, PermissionMode};

    #[tokio::test(start_paused = true)]
    async fn i363_host_wait_fences_cancellation_timeout_and_delivery() {
        let session = PermissionSessionState::new(PermissionEngine::new());
        let context = PermissionContext::new(
            PermissionMode::Interactive,
            InteractionCapability::Available,
        );
        let plan = PreparedPlanIdentity::new_human_once();
        let facets = [ToolPermissionFacet::new(ToolNature::Read)];
        let input = serde_json::json!({});
        let request = PermissionRequest::native("read", &facets, &input);
        let deadline = Instant::now() + Duration::from_secs(30);
        let cancel = CancellationToken::new();
        macro_rules! check {
            ($token:expr, $prompt:expr) => {
                check_host_response(
                    &session, &request, &context, &plan, deadline, $token, $prompt,
                )
            };
        }

        let stopped = cancel.child_token();
        stopped.cancel();
        assert!(
            check!(&stopped, |_, _| async {
                panic!("cancelled before display")
            })
            .await
            .is_err()
        );

        let during = cancel.child_token();
        let (tx, rx) = tokio::sync::oneshot::channel();
        let wait = check!(&during, |id, endpoint| async move {
            assert!(tx.send((id, endpoint)).is_ok());
            std::future::pending().await
        });
        let teardown = async {
            let shown = rx.await.expect("shown");
            during.cancel();
            shown
        };
        let (result, (id, endpoint)) = tokio::time::timeout(Duration::from_secs(1), async {
            tokio::join!(wait, teardown)
        })
        .await
        .expect("cancellation must wake the waiter before the deadline");
        assert!(result.is_err());
        assert!(endpoint.allow_once(id).is_err());

        let simultaneous = cancel.child_token();
        let trigger = simultaneous.clone();
        assert!(
            check!(&simultaneous, |id, endpoint| async move {
                let answer = endpoint.allow_once(id).ok();
                trigger.cancel();
                answer
            })
            .await
            .is_err()
        );
        assert!(check!(&cancel, |_, _| async { None }).await.is_err());
        assert!(
            check!(&cancel, |_, endpoint| async move { Some(endpoint.deny()) })
                .await
                .is_err()
        );
        check!(&cancel, |id, endpoint| async move {
            endpoint.allow_once(id).ok()
        })
        .await
        .expect("correlated");
        assert!(
            check!(&cancel, |_, _| std::future::pending())
                .await
                .is_err()
        );
        assert!(tokio::time::Instant::now() >= tokio::time::Instant::from_std(deadline));
        assert_eq!(session.grant_count().expect("store"), 0);
    }

    #[tokio::test]
    async fn i363_git_host_matches_display_before_prompting() {
        use talos_core::tool::GitCommandReview;
        let root = std::env::current_dir().expect("cwd");
        let mut cmd = std::process::Command::new(root.join("git"));
        cmd.current_dir(&root)
            .env("PRIVATE", "secret-marker")
            .args([
                "--no-pager",
                "--literal-pathspecs",
                "checkout",
                "main",
                "--",
            ]);
        let input = serde_json::json!({"branch":"main"});
        let make =
            || GitCommandReview::from_command("GIT_ATTR_SYSTEM", &cmd, &input).expect("review");
        let session =
            PermissionSessionState::new(PermissionEngine::with_workspace_root(root.clone()));
        let context = PermissionContext::new(
            PermissionMode::Interactive,
            InteractionCapability::Available,
        );
        let cancel = CancellationToken::new();
        let until = Instant::now() + Duration::from_secs(30);
        let first = make();
        assert!(!first.identity().same_plan(make().identity()));
        let facets = first.required_facets();
        for (name, profile) in [("git_commit", facets), ("git_checkout", &facets[..2])] {
            let bad = PermissionRequest::native(name, profile, &input);
            assert!(
                check_git_response(
                    &session,
                    &bad,
                    &context,
                    make(),
                    until,
                    &cancel,
                    |_, _, _| async { panic!("unexpected prompt") }
                )
                .await
                .is_err()
            );
        }
        let wrong = serde_json::json!({"branch":"other"});
        assert!(
            !PermissionRequest::native(first.tool_name(), facets, &wrong)
                .matches_git_review(&first)
        );
        let request = PermissionRequest::native(first.tool_name(), facets, &input);
        check_git_response(
            &session,
            &request,
            &context,
            make(),
            until,
            &cancel,
            |id, text, endpoint| async move {
                assert!(text.contains("checkout") && !text.contains("secret-marker"));
                endpoint.allow_once(id).ok()
            },
        )
        .await
        .expect("correlated");
        assert_eq!(session.grant_count().expect("store"), 0);
    }

    #[tokio::test(start_paused = true)]
    async fn i363_terminal_uses_one_complete_challenge_and_drops_the_stream() {
        use talos_core::tool::GitCommandReview;
        use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
        let root = std::env::current_dir().expect("cwd");
        let input = serde_json::json!({"branch":"main"});
        let mut cmd = std::process::Command::new(root.join("git"));
        cmd.current_dir(&root).args([
            "--no-pager",
            "--literal-pathspecs",
            "checkout",
            "main",
            "--",
        ]);
        let make =
            || GitCommandReview::from_command("GIT_ATTR_GLOBAL", &cmd, &input).expect("review");
        let template = make();
        let session = PermissionSessionState::new(PermissionEngine::with_workspace_root(root));
        let context = PermissionContext::new(
            PermissionMode::Interactive,
            InteractionCapability::Available,
        );
        let request =
            PermissionRequest::native(template.tool_name(), template.required_facets(), &input);
        let mut stale = String::new();
        for case in [
            "lf", "crlf", "stale", "partial", "extra", "1", "y", "deny", "closed", "cancel",
        ] {
            let (host, peer) = tokio::io::duplex(256);
            let token = CancellationToken::new();
            let wait = check_git_terminal_response(
                &session,
                &request,
                &context,
                make(),
                Instant::now() + Duration::from_secs(5),
                &token,
                host,
            );
            let operator = async {
                let mut peer = BufReader::new(peer);
                let mut line = String::new();
                for expected in template.prompt_text().lines() {
                    line.clear();
                    peer.read_line(&mut line).await.expect("display");
                    assert_eq!(line.strip_suffix('\n'), Some(expected));
                }
                line.clear();
                peer.read_line(&mut line).await.expect("challenge");
                let current = line
                    .strip_prefix("Type ")
                    .and_then(|s| s.split_once(" to approve once."))
                    .expect("instruction")
                    .0;
                assert_ne!(current, stale);
                let reply = match case {
                    "lf" => format!("{current}\n"),
                    "crlf" => format!("{current}\r\n"),
                    "partial" => current.to_owned(),
                    "extra" => format!("{current} trailing\n"),
                    "stale" => format!("{stale}\n"),
                    "closed" => return,
                    "cancel" => {
                        token.cancel();
                        format!("{current}\n")
                    }
                    other => format!("{other}\n{current}\n"),
                };
                stale = current.to_owned();
                peer.get_mut()
                    .write_all(reply.as_bytes())
                    .await
                    .expect("response");
            };
            let (result, ()) = tokio::join!(wait, operator);
            assert_eq!(result.is_ok(), matches!(case, "lf" | "crlf"), "{case}");
        }
        // Stall the writer before even the first display line can finish.
        for interrupt in [true, false] {
            use tokio::io::AsyncReadExt;
            let (host, mut peer) = tokio::io::duplex(1);
            let token = CancellationToken::new();
            let wait = check_git_terminal_response(
                &session,
                &request,
                &context,
                make(),
                Instant::now() + Duration::from_secs(5),
                &token,
                host,
            );
            tokio::pin!(wait);
            assert!(futures_util::poll!(&mut wait).is_pending());
            if interrupt {
                token.cancel();
            }
            assert!(wait.await.is_err());
            let mut fragment = Vec::new();
            peer.read_to_end(&mut fragment).await.expect("closed");
            assert_eq!(fragment.len(), 1);
        }
        assert_eq!(session.grant_count().expect("store"), 0);
    }
}
