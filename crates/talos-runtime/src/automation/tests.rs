use super::*;
use crate::{ToolCall, ToolResult};
use async_trait::async_trait;
use std::{fs, sync::Arc};

const WAIT: Duration = Duration::from_secs(2);
const CAUSE: Cause = Cause {
    kind: FailureKind::Timeout,
    code: Some(-42),
};

fn scope() -> Scope {
    Scope {
        account: Uuid::new_v4(),
        run: Uuid::new_v4(),
    }
}

fn private_root() -> tempfile::TempDir {
    let root = tempfile::tempdir().expect("create temporary root");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(root.path(), fs::Permissions::from_mode(0o700)).expect("make private");
    }
    root
}

fn path(root: &Path, scope: Scope, extension: &str) -> std::path::PathBuf {
    root.join(format!(
        "talos-trace-{}-{}.{extension}",
        scope.account.simple(),
        scope.run.simple()
    ))
}

async fn success(trace: &mut Trace, step: u64) -> Result<(), TraceError> {
    trace.begin(step, None).await?;
    trace.dispatch().await?;
    trace.succeed().await?;
    Ok(())
}

#[tokio::test]
async fn host_decides_delivery_and_cancellation_even_with_a_blocked_sink() -> Result<(), TraceError>
{
    let id = scope();
    let mut trace = Trace::new(id, Retention::default())?;
    let link = DiagnosticLink {
        session: Uuid::new_v4(),
        turn: 7,
    };
    trace.link(link)?;
    let (send, receive) = mpsc::channel(1);
    trace.set_sink(send);
    assert_eq!(trace.dispatch().await, Err(TraceError::Transition));
    assert_eq!(trace.begin(4, Some(4)).await, Err(TraceError::Transition));
    trace.begin(4, Some(2)).await?;
    assert_eq!(trace.link(link), Err(TraceError::Invalid));
    assert_eq!(trace.begin(5, None).await, Err(TraceError::Transition));
    assert_eq!(trace.succeed().await, Err(TraceError::Transition));
    assert_eq!(
        trace
            .fail(Failure::Rejected(CAUSE), Capture::Disabled, WAIT)
            .await,
        Err(TraceError::Transition)
    );
    let cancel = Cause {
        kind: FailureKind::Cancelled,
        code: None,
    };
    let first = trace
        .fail(Failure::Unconfirmed(cancel), Capture::Denied, WAIT)
        .await?;
    assert_eq!(first.delivery, Delivery::Unsent);
    assert_eq!(first.cause, Some(cancel));
    drop(receive);
    assert_eq!(trace.begin(4, None).await, Err(TraceError::Transition));
    assert_eq!(trace.begin(4, Some(2)).await?.attempt, 2);
    trace.dispatch().await?;
    assert_eq!(trace.dispatch().await, Err(TraceError::Transition));
    tokio::time::sleep(Duration::from_millis(3)).await;
    let rejected = trace
        .fail(Failure::Rejected(CAUSE), Capture::Disabled, WAIT)
        .await?;
    assert_eq!(rejected.delivery, Delivery::Rejected);
    assert!(rejected.elapsed_ms > 0);
    success(&mut trace, 5).await?;
    assert_eq!(trace.begin(5, None).await, Err(TraceError::Transition));
    let report = trace.finish().await;
    assert!(
        report
            .events
            .iter()
            .all(|e| e.scope == id && e.link == Some(link))
    );
    assert_eq!(report.events.len(), 3);
    assert_eq!(report.dropped_updates, 7);
    Ok(())
}

#[tokio::test]
async fn hooks_require_same_call_and_never_decide_delivery() -> Result<(), TraceError> {
    let mut trace = Trace::new(scope(), Retention::default())?;
    trace.begin(1, None).await?;
    let call = ToolCall {
        id: "ab".into(),
        name: "c".into(),
        input: serde_json::Value::Null,
    };
    let mut observation = ToolObservation {
        call: ToolCall {
            id: "a".into(),
            name: "bc".into(),
            input: serde_json::Value::Null,
        },
        result: ToolResult::success("private result"),
    };
    trace
        .observe(&HookEvent::BeforeToolCall { call: &call })
        .await?;
    assert_eq!(
        trace
            .observe(&HookEvent::OnToolResultObserved {
                observation: &observation
            })
            .await,
        Err(TraceError::Transition)
    );
    observation.call = call;
    let hook = HookEvent::OnToolResultObserved {
        observation: &observation,
    };
    let event = trace.observe(&hook).await?;
    assert_eq!(event.hook, Some(HookFact::Result));
    assert_eq!(event.delivery, Delivery::Unsent);
    assert_eq!(trace.observe(&hook).await, Err(TraceError::Transition));
    assert_eq!(trace.succeed().await, Err(TraceError::Transition));
    let report = trace.finish().await;
    assert_eq!(report.state, RunState::Interrupted);
    assert_eq!(report.events[0].delivery, Delivery::Unrecorded);
    Ok(())
}

struct Fixed(Evidence);

#[async_trait]
impl Collector for Fixed {
    async fn collect(&self, _event: TraceEvent) -> Result<Evidence, Missing> {
        Ok(self.0)
    }
}

#[tokio::test]
async fn only_the_authorized_safe_projection_survives() -> Result<(), TraceError> {
    let kind = ArtifactKind::Screenshot;
    let allowed = EvidenceKind::Artifact(kind);
    let image = Evidence::Artifact {
        kind,
        id: Uuid::new_v4(),
    };
    let mut trace = Trace::new(scope(), Retention::default())?;
    for (kind, evidence, accepted) in [
        (allowed, image, true),
        (
            allowed,
            Evidence::Artifact {
                kind,
                id: Uuid::nil(),
            },
            false,
        ),
        (
            EvidenceKind::Artifact(ArtifactKind::DocumentFragment),
            image,
            false,
        ),
        (EvidenceKind::HttpStatus, Evidence::HttpStatus(700), false),
        (EvidenceKind::HttpStatus, Evidence::HttpStatus(404), true),
        (EvidenceKind::Matches, image, false),
    ] {
        trace.begin(1, None).await?;
        let capture = Capture::Authorized {
            kind,
            collector: Arc::new(Fixed(evidence)),
        };
        let result = trace
            .fail(Failure::Unconfirmed(CAUSE), capture, WAIT)
            .await?;
        assert_eq!(result.cause, Some(CAUSE));
        assert_eq!(
            result.capture,
            if accepted {
                CaptureState::Collected(evidence)
            } else {
                CaptureState::Missing(Missing::Unsafe)
            }
        );
    }
    Ok(())
}

struct Blocking {
    started: Arc<std::sync::atomic::AtomicBool>,
    release: std::sync::Mutex<std::sync::mpsc::Receiver<()>>,
}

#[async_trait]
impl Collector for Blocking {
    async fn collect(&self, _: TraceEvent) -> Result<Evidence, Missing> {
        self.started
            .store(true, std::sync::atomic::Ordering::SeqCst);
        let _ = self
            .release
            .lock()
            .expect("receiver")
            .recv_timeout(Duration::from_secs(6));
        Ok(Evidence::Matches(9))
    }
}

#[tokio::test]
async fn blocking_poll_cannot_hold_host_or_publish_late_evidence() -> Result<(), TraceError> {
    let mut trace = Trace::new(scope(), Retention::default())?;
    trace.begin(1, None).await?;
    trace.dispatch().await?;
    let started = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let (send, release) = std::sync::mpsc::channel();
    let collector = Arc::new(Blocking {
        started: started.clone(),
        release: std::sync::Mutex::new(release),
    });
    let before = Instant::now();
    let event = trace
        .fail(
            Failure::Unconfirmed(CAUSE),
            Capture::Authorized {
                kind: EvidenceKind::Matches,
                collector,
            },
            Duration::from_millis(400),
        )
        .await?;
    assert!(started.load(std::sync::atomic::Ordering::SeqCst));
    assert!(before.elapsed() < WAIT);
    assert_eq!(event.delivery, Delivery::DispatchedUnknown);
    assert_eq!(event.capture, CaptureState::Missing(Missing::Timeout));
    let _ = send.send(());
    success(&mut trace, 2).await?;
    assert_eq!(trace.finish().await.events[0], event);
    Ok(())
}

struct Crash;

#[async_trait]
impl Collector for Crash {
    async fn collect(&self, _: TraceEvent) -> Result<Evidence, Missing> {
        panic!("simulated collector failure")
    }
}

#[tokio::test]
async fn unwinding_collector_loses_only_evidence() -> Result<(), TraceError> {
    let mut trace = Trace::new(scope(), Retention::default())?;
    for (budget, reason) in [(WAIT, Missing::Failed), (Duration::ZERO, Missing::Timeout)] {
        trace.begin(1, None).await?;
        let capture = Capture::Authorized {
            kind: EvidenceKind::Matches,
            collector: Arc::new(Crash),
        };
        let event = trace
            .fail(Failure::Unconfirmed(CAUSE), capture, budget)
            .await?;
        assert_eq!(event.cause, Some(CAUSE));
        assert_eq!(event.capture, CaptureState::Missing(reason));
    }
    Ok(())
}

struct Waiting;

#[async_trait]
impl Collector for Waiting {
    async fn collect(&self, _: TraceEvent) -> Result<Evidence, Missing> {
        std::future::pending().await
    }
}

#[tokio::test]
async fn dropping_the_barrier_keeps_the_original_failure() -> Result<(), TraceError> {
    let mut trace = Trace::new(scope(), Retention::default())?;
    let (send, mut receive) = mpsc::channel(2);
    trace.begin(1, None).await?;
    trace.set_sink(send);
    let capture = Capture::Authorized {
        kind: EvidenceKind::Matches,
        collector: Arc::new(Waiting),
    };
    let pending = {
        tokio::select! {
            _ = trace.fail(Failure::Unconfirmed(CAUSE),capture,WAIT) => panic!("expected pending capture"),
            event = receive.recv() => event.expect("failure first"),
        }
    };
    assert_eq!(pending.cause, Some(CAUSE));
    let report = trace.finish().await;
    assert_eq!(report.events[0].cause, Some(CAUSE));
    assert_eq!(
        report.events[0].capture,
        CaptureState::Missing(Missing::Interrupted)
    );
    Ok(())
}

#[tokio::test]
async fn rolling_limits_prefer_failure_and_lead_in_then_expire_both() -> Result<(), TraceError> {
    let id = scope();
    let limits = Retention {
        max_attempts: 3,
        ..Default::default()
    };
    let mut trace = Trace::new(id, limits)?;
    success(&mut trace, 1).await?;
    trace.begin(2, None).await?;
    trace
        .fail(Failure::Unconfirmed(CAUSE), Capture::Denied, WAIT)
        .await?;
    for step in 3..=10 {
        success(&mut trace, step).await?;
    }
    let mut report = trace.snapshot().await;
    assert_eq!(
        report.events.iter().map(|e| e.step).collect::<Vec<_>>(),
        [1, 2, 10]
    );
    assert_eq!(report.evicted, 7);
    let now = report.events[2].updated_ms;
    history::trim(&mut report, now + limits.max_age_ms);
    assert!(report.events.is_empty());
    assert_eq!(report.evicted, 10);

    let mut trace = Trace::new(
        id,
        Retention {
            max_bytes: 2048,
            ..Default::default()
        },
    )?;
    for step in 1..=15 {
        trace.begin(step, None).await?;
        trace
            .fail(Failure::Unconfirmed(CAUSE), Capture::Denied, WAIT)
            .await?;
        let bytes = serde_json::to_vec(&trace.snapshot().await).expect("encode");
        assert!(bytes.len() <= 2048);
        assert_eq!(
            history::decode(id, &bytes)?
                .events
                .last()
                .expect("retained")
                .step,
            step
        );
    }
    assert!(trace.finish().await.evicted > 0);
    Ok(())
}

#[tokio::test]
async fn unknown_versions_ambiguous_shapes_and_cross_scope_records_are_declined()
-> Result<(), TraceError> {
    let id = scope();
    assert!(
        Trace::new(
            id,
            Retention {
                max_bytes: 128,
                ..Default::default()
            }
        )
        .is_err()
    );
    assert!(
        Trace::new(
            id,
            Retention {
                max_attempts: 0,
                ..Default::default()
            }
        )
        .is_err()
    );
    assert!(
        Trace::new(
            id,
            Retention {
                max_age_ms: 0,
                ..Default::default()
            }
        )
        .is_err()
    );
    assert!(
        Trace::new(
            Scope {
                account: Uuid::nil(),
                ..id
            },
            Retention::default()
        )
        .is_err()
    );
    let mut trace = Trace::new(id, Retention::default())?;
    success(&mut trace, 1).await?;
    success(&mut trace, 2).await?;
    let mut report = trace.finish().await;
    let encoded = serde_json::to_string(&report).expect("encode");
    assert_eq!(
        history::decode(scope(), encoded.as_bytes()),
        Err(TraceError::Corrupt)
    );
    for bad in [
        encoded.replace("automation/v1", "automation/v2"),
        encoded.replacen('{', r#"{"payload":"unsafe","#, 1),
        encoded.replacen('{', r#"{"evicted":0,"#, 1),
        encoded.replacen(r#""parent":null,"#, "", 1),
        encoded.replace("confirmed", "dispatched_unknown"),
    ] {
        assert_ne!(bad, encoded);
        assert_eq!(
            history::decode(id, bad.as_bytes()),
            Err(TraceError::Corrupt)
        );
    }
    report.events.swap(0, 1);
    assert_eq!(
        history::decode(id, &serde_json::to_vec(&report).expect("order")),
        Err(TraceError::Corrupt)
    );
    report.events.swap(0, 1);
    report.events[0].scope = scope();
    assert_eq!(
        history::decode(id, &serde_json::to_vec(&report).expect("scope")),
        Err(TraceError::Corrupt)
    );
    Ok(())
}

#[tokio::test]
async fn separate_accounts_and_runs_never_share_a_writer_or_checkpoint() -> Result<(), TraceError> {
    let temp = private_root();
    let root = &temp.path().canonicalize()?;
    let a = scope();
    let b = Scope {
        account: Uuid::new_v4(),
        ..a
    };
    let c = Scope {
        run: Uuid::new_v4(),
        ..a
    };
    let open = |id| Trace::persistent(root, id, Retention::default());
    let (mut first, mut second, mut third) = tokio::try_join!(open(a), open(b), open(c))?;
    assert!(matches!(open(a).await, Err(TraceError::Busy)));
    assert_eq!(Trace::recover(root, a).await, Err(TraceError::Busy));
    tokio::try_join!(
        success(&mut first, 1),
        success(&mut second, 2),
        success(&mut third, 3)
    )?;
    drop(first);
    drop(second);
    drop(third);
    assert!(matches!(open(a).await, Err(TraceError::Exists)));
    for (id, step) in [(a, 1), (b, 2), (c, 3)] {
        let report = Trace::recover(root, id).await?;
        assert_eq!(report.state, RunState::Interrupted);
        assert_eq!(report.events.len(), 1);
        assert_eq!((report.events[0].scope, report.events[0].step), (id, step));
        assert_eq!(report.storage_gap, None);
    }
    fs::copy(path(root, b, "json"), path(root, a, "json"))?;
    assert_eq!(Trace::recover(root, a).await, Err(TraceError::Corrupt));
    Ok(())
}

#[tokio::test]
async fn clean_success_removes_data_and_failure_survives_a_successful_retry()
-> Result<(), TraceError> {
    let temp = private_root();
    let root = &temp.path().canonicalize()?;
    let id = scope();
    let mut trace = Trace::persistent(root, id, Retention::default()).await?;
    success(&mut trace, 1).await?;
    assert_eq!(trace.finish().await.storage_gap, None);
    assert!(root.read_dir()?.next().is_none());
    assert_eq!(Trace::recover(root, id).await, Err(TraceError::NotFound));
    let id = scope();
    let mut trace = Trace::persistent(root, id, Retention::default()).await?;
    trace.begin(1, None).await?;
    trace
        .fail(Failure::Unconfirmed(CAUSE), Capture::Denied, WAIT)
        .await?;
    success(&mut trace, 1).await?;
    let mut report = trace.finish().await;
    assert_eq!(report.state, RunState::Finished);
    assert_eq!(Trace::recover(root, id).await?, report);
    for event in &mut report.events {
        event.updated_ms = 1;
    }
    fs::write(
        path(root, id, "json"),
        serde_json::to_vec(&report).expect("expired"),
    )?;
    let expired = Trace::recover(root, id).await?;
    assert_eq!(expired.evicted, 2);
    assert!(expired.events.is_empty());
    assert!(root.read_dir()?.next().is_none());
    Ok(())
}

#[tokio::test]
async fn failed_commit_keeps_original_cause_and_previous_checkpoint() -> Result<(), TraceError> {
    let temp = private_root();
    let root = &temp.path().canonicalize()?;
    let id = scope();
    let mut trace = Trace::persistent(root, id, Retention::default()).await?;
    trace.begin(12, None).await?;
    trace.dispatch().await?;
    // Refuse the exclusive staging create. Only the last commit is usable.
    let pending = path(root, id, "pending");
    fs::copy(path(root, id, "json"), &pending)?;
    let event = trace
        .fail(
            Failure::Unconfirmed(CAUSE),
            Capture::Authorized {
                kind: EvidenceKind::Matches,
                collector: Arc::new(Fixed(Evidence::Matches(1))),
            },
            WAIT,
        )
        .await?;
    assert_eq!(event.cause, Some(CAUSE));
    assert_eq!(event.capture, CaptureState::Collected(Evidence::Matches(1)));
    assert_eq!(
        trace.finish().await.storage_gap,
        Some(StorageGap::Unavailable)
    );
    let recovered = Trace::recover(root, id).await?;
    assert_eq!(recovered.state, RunState::Interrupted);
    assert_eq!(recovered.events[0].delivery, Delivery::DispatchedUnknown);
    assert_eq!(recovered.events[0].cause, None);
    assert!(!pending.exists());
    Ok(())
}

#[cfg(unix)]
#[tokio::test]
async fn private_root_links_and_retargeted_names_fail_closed() -> Result<(), TraceError> {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let temp = private_root();
    let base = temp.path().canonicalize()?;
    let root = base.join("private");
    fs::create_dir(&root)?;
    fs::set_permissions(&root, fs::Permissions::from_mode(0o755))?;
    let id = scope();
    let open = |root| Trace::persistent(root, id, Retention::default());
    assert!(matches!(open(&root).await, Err(TraceError::Unavailable)));
    fs::set_permissions(&root, fs::Permissions::from_mode(0o700))?;
    let alias = base.join("alias");
    symlink(&root, &alias)?;
    assert!(open(&alias).await.is_err());
    let mut trace = open(&root).await?;
    let moved = base.join("moved");
    fs::rename(&root, &moved)?;
    fs::create_dir(&root)?;
    fs::set_permissions(&root, fs::Permissions::from_mode(0o700))?;
    trace.begin(1, None).await?;
    let saved = path(&moved, id, "json");
    let outside = root.join("outside");
    fs::write(&outside, "untouched")?;
    symlink(&outside, path(&moved, id, "pending"))?;
    trace.dispatch().await?;
    assert_eq!(
        trace.snapshot().await.storage_gap,
        Some(StorageGap::Unavailable)
    );
    assert!(!path(&root, id, "json").exists());
    assert_eq!(fs::read_to_string(&outside)?, "untouched");
    let copy = root.join("hardlink");
    fs::hard_link(&saved, &copy)?;
    assert!(Trace::recover(&moved, id).await.is_err());
    fs::remove_file(&saved)?;
    symlink(&copy, &saved)?;
    assert!(Trace::recover(&moved, id).await.is_err());
    Ok(())
}

#[tokio::test]
async fn interrupted_commit_with_unusable_staging_keeps_the_last_valid_snapshot()
-> Result<(), TraceError> {
    let temp = private_root();
    let root = &temp.path().canonicalize()?;
    let id = scope();
    let mut trace = Trace::persistent(root, id, Retention::default()).await?;
    success(&mut trace, 1).await?;
    fs::create_dir(path(root, id, "pending"))?;
    trace.begin(2, None).await?;
    assert_eq!(
        trace.snapshot().await.storage_gap,
        Some(StorageGap::Unavailable)
    );
    drop(trace);
    let recovered = Trace::recover(root, id).await?;
    assert_eq!(recovered.state, RunState::Interrupted);
    assert_eq!(recovered.events.len(), 1);
    assert_eq!(recovered.events[0].delivery, Delivery::Confirmed);
    assert_eq!(recovered.storage_gap, Some(StorageGap::Unavailable));
    assert!(path(root, id, "pending").is_dir());
    Ok(())
}

#[tokio::test]
async fn v1_rejects_attempts_without_predecessors_or_an_eviction_gap() -> Result<(), TraceError> {
    let id = scope();
    let mut trace = Trace::new(id, Retention::default())?;
    success(&mut trace, 1).await?;
    let mut report = trace.finish().await;
    report.events[0].attempt = 2;
    let bytes = serde_json::to_vec(&report).expect("invalid history");
    assert_eq!(history::decode(id, &bytes), Err(TraceError::Corrupt));
    Ok(())
}

#[tokio::test]
async fn live_byte_accounting_matches_v1_across_growth_and_eviction() -> Result<(), TraceError> {
    let id = scope();
    let mut trace = Trace::new(
        id,
        Retention {
            max_bytes: 2048,
            ..Default::default()
        },
    )?;
    trace.link(DiagnosticLink {
        session: Uuid::new_v4(),
        turn: u64::MAX,
    })?;
    for step in 2..=48 {
        trace.begin(step, Some(step - 1)).await?;
        trace.dispatch().await?;
        if step % 2 == 0 {
            trace.succeed().await?;
        } else {
            trace
                .fail(Failure::Unconfirmed(CAUSE), Capture::Denied, WAIT)
                .await?;
        }
        let live = &trace.report;
        assert_eq!(
            trace.event_bytes,
            live.events.iter().map(history::size).sum::<usize>()
        );
        let bytes = serde_json::to_vec(live).expect("serialize in-flight snapshot");
        assert!(bytes.len() <= 2048);
        assert_eq!(history::decode(id, &bytes)?, *live);
    }
    assert!(trace.finish().await.evicted > 0);
    Ok(())
}

#[tokio::test]
async fn finishing_an_open_attempt_publishes_the_interruption() -> Result<(), TraceError> {
    let mut trace = Trace::new(scope(), Retention::default())?;
    let (send, mut receive) = mpsc::channel(2);
    trace.set_sink(send);
    let first = trace.begin(1, None).await?;
    let report = trace.finish().await;
    let final_event = report.events[0];
    assert_eq!(final_event.sequence, first.sequence + 1);
    assert_eq!(final_event.interruption, Some(Interruption::Finalized));
    assert_eq!(final_event.delivery, Delivery::Unrecorded);
    assert_eq!(final_event.updated_ms, first.updated_ms);
    assert_eq!(receive.recv().await, Some(first));
    assert_eq!(receive.recv().await, Some(final_event));
    assert_eq!(report.dropped_updates, 0);
    Ok(())
}

#[tokio::test]
async fn pending_checkpoint_advances_only_once_and_preserves_expiry() -> Result<(), TraceError> {
    let temp = private_root();
    let root = &temp.path().canonicalize()?;
    let id = scope();
    let mut trace = Trace::persistent(root, id, Retention::default()).await?;
    trace.begin(1, None).await?;
    trace.dispatch().await?;
    let mut pending = trace.current()?;
    pending.cause = Some(CAUSE);
    pending.capture = CaptureState::Pending(EvidenceKind::Matches);
    let committed = trace.record(pending).await?;
    drop(trace);
    let recovered = Trace::recover(root, id).await?;
    let event = recovered.events[0];
    assert_eq!(event.sequence, committed.sequence + 1);
    assert_eq!(event.interruption, Some(Interruption::Recovered));
    assert_eq!(event.updated_ms, committed.updated_ms);
    assert_eq!(event.capture, CaptureState::Missing(Missing::Interrupted));
    assert_eq!(Trace::recover(root, id).await?, recovered);
    Ok(())
}

#[tokio::test]
async fn inspection_irreversibly_prunes_expired_and_future_evidence() -> Result<(), TraceError> {
    for future in [false, true] {
        let mut trace = Trace::new(scope(), Retention::default())?;
        trace.begin(1, None).await?;
        let failed = trace
            .fail(Failure::Unconfirmed(CAUSE), Capture::Denied, WAIT)
            .await?;
        let shifted = if future {
            failed.updated_ms - 1
        } else {
            failed.updated_ms + trace.report.retention.max_age_ms
        };
        let reaped = trace.snapshot_at(shifted).await;
        assert_eq!(reaped.evicted, 1);
        assert_eq!(trace.snapshot_at(failed.updated_ms).await, reaped);
        assert!(trace.report.events.is_empty());
        let retry = trace.begin(1, None).await?;
        assert_eq!(retry.attempt, 2);
        assert_eq!(retry.sequence, failed.sequence + 1);
        assert_eq!(trace.snapshot().await.evicted, 1);
    }
    Ok(())
}

#[tokio::test]
async fn recovery_enforces_minimum_per_attempt_revision_deltas() -> Result<(), TraceError> {
    let id = scope();
    let mut trace = Trace::new(id, Retention::default())?;
    success(&mut trace, 1).await?;
    let first = trace.snapshot().await;
    for (seq, attempt, evicted) in [(1, 1, 0), (2, 1, 0), (3, 2, 1), (4, 2, 1)] {
        let mut invalid = first.clone();
        invalid.sequence = seq;
        invalid.events[0].sequence = seq;
        invalid.events[0].attempt = attempt;
        invalid.evicted = evicted;
        let bytes = serde_json::to_vec(&invalid).expect("fixture");
        assert_eq!(history::decode(id, &bytes), Err(TraceError::Corrupt));
    }
    success(&mut trace, 2).await?;
    let mut report = trace.finish().await;
    report.events[1].sequence = 5;
    report.sequence = 5;
    let bytes = serde_json::to_vec(&report).expect("short delta");
    assert_eq!(history::decode(id, &bytes), Err(TraceError::Corrupt));
    Ok(())
}

#[tokio::test]
async fn initial_staging_orphan_is_never_promoted_and_does_not_block_reuse()
-> Result<(), TraceError> {
    let temp = private_root();
    let root = &temp.path().canonicalize()?;
    let id = scope();
    let mut trace = Trace::persistent(root, id, Retention::default()).await?;
    success(&mut trace, 1).await?;
    drop(trace);
    fs::rename(path(root, id, "json"), path(root, id, "pending"))?;
    assert_eq!(Trace::recover(root, id).await, Err(TraceError::NotFound));
    let reopened = Trace::persistent(root, id, Retention::default()).await?;
    assert!(reopened.finish().await.events.is_empty());
    assert!(root.read_dir()?.next().is_none());
    Ok(())
}

#[tokio::test]
async fn expiry_survives_reopen_without_losing_a_live_handoff() -> Result<(), TraceError> {
    let temp = private_root();
    let root = &temp.path().canonicalize()?;
    let id = scope();
    let limits = Retention::default();
    let mut trace = Trace::persistent(root, id, limits).await?;
    trace.begin(12, None).await?;
    let handoff = trace.dispatch().await?;
    let expired = trace
        .snapshot_at(handoff.updated_ms + limits.max_age_ms)
        .await;
    assert!(expired.events.is_empty());
    assert!(
        trace
            .snapshot_at(handoff.updated_ms)
            .await
            .events
            .is_empty()
    );
    let timeout = trace
        .fail(Failure::Unconfirmed(CAUSE), Capture::Denied, WAIT)
        .await?;
    assert_eq!(timeout.delivery, Delivery::DispatchedUnknown);
    assert_eq!(timeout.sequence, handoff.sequence + 1);
    let reaped = trace
        .snapshot_at(timeout.updated_ms + limits.max_age_ms)
        .await;
    assert_eq!(reaped.evicted, 1);
    assert_eq!(reaped.storage_gap, None);
    drop(trace);
    let read = Trace::recover(root, id).await?;
    assert_eq!(read.state, RunState::Interrupted);
    assert_eq!(read.sequence, timeout.sequence);
    assert_eq!(read.evicted, 1);
    assert!(read.events.is_empty());
    assert!(root.read_dir()?.next().is_none());
    Ok(())
}

#[tokio::test]
async fn full_window_expires_without_resetting_the_cursor() -> Result<(), TraceError> {
    let limits = Retention {
        max_attempts: 1024,
        max_bytes: 1048576,
        ..Default::default()
    };
    let mut trace = Trace::new(scope(), limits)?;
    for step in 1..=limits.max_attempts {
        success(&mut trace, u64::from(step)).await?;
    }
    let last = *trace.report.events.last().expect("full window");
    assert_eq!(trace.report.events.len(), 1024);
    let reaped = trace.snapshot_at(last.updated_ms + limits.max_age_ms).await;
    assert!(reaped.events.is_empty());
    assert_eq!(reaped.evicted, 1024);
    assert_eq!(trace.event_bytes, 0);
    assert_eq!(trace.begin(1024, None).await, Err(TraceError::Transition));
    assert_eq!(trace.begin(1025, None).await?.sequence, last.sequence + 1);
    let (sender, _receiver) = mpsc::channel(1);
    trace.set_sink(sender);
    trace.dispatch().await?;
    let report = trace.finish().await;
    assert_eq!(report.dropped_updates, 1);
    assert_eq!(report.events[0].interruption, Some(Interruption::Finalized));
    assert_eq!(report.events[0].delivery, Delivery::DispatchedUnknown);
    let bytes = serde_json::to_vec(&report).expect("encode");
    assert_eq!(history::decode(report.scope, &bytes)?, report);
    Ok(())
}

#[tokio::test]
async fn both_observations_and_authorized_capture_cost_a_revision() -> Result<(), TraceError> {
    let id = scope();
    let mut trace = Trace::new(id, Retention::default())?;
    let call = ToolCall {
        id: "id".into(),
        name: "submit".into(),
        input: serde_json::Value::Null,
    };
    trace.begin(1, None).await?;
    trace
        .observe(&HookEvent::BeforeToolCall { call: &call })
        .await?;
    trace.dispatch().await?;
    let observation = ToolObservation {
        call,
        result: ToolResult::error("local"),
    };
    trace
        .observe(&HookEvent::OnToolResultObserved {
            observation: &observation,
        })
        .await?;
    let capture = Capture::Authorized {
        kind: EvidenceKind::Matches,
        collector: Arc::new(Fixed(Evidence::Matches(0))),
    };
    trace
        .fail(Failure::Unconfirmed(CAUSE), capture, WAIT)
        .await?;
    let mut report = trace.finish().await;
    let encode = |r: &TraceReport| serde_json::to_vec(r).expect("encode");
    assert_eq!(report.sequence, 6);
    assert_eq!(history::decode(id, &encode(&report))?, report);
    report.events[0].sequence = 5;
    report.sequence = 5;
    assert_eq!(
        history::decode(id, &encode(&report)),
        Err(TraceError::Corrupt)
    );
    Ok(())
}

fn decode_report(report: &TraceReport) -> Result<TraceReport, TraceError> {
    history::decode(report.scope, &serde_json::to_vec(report).expect("fixture"))
}

#[tokio::test]
async fn first_step_cannot_hide_an_evicted_retry() -> Result<(), TraceError> {
    let mut trace = Trace::new(
        scope(),
        Retention {
            max_attempts: 1,
            ..Default::default()
        },
    )?;
    trace.begin(1, None).await?;
    trace
        .fail(Failure::Unconfirmed(CAUSE), Capture::Disabled, WAIT)
        .await?;
    success(&mut trace, 1).await?;
    let mut report = trace.snapshot().await;
    assert_eq!(report.evicted, 1);
    assert_eq!(report.events[0].attempt, 2);
    assert_eq!(decode_report(&report)?, report);
    report.events[0].attempt = 1;
    assert_eq!(decode_report(&report), Err(TraceError::Corrupt));
    Ok(())
}

#[tokio::test]
async fn consecutive_steps_allow_no_gap_after_confirmation() -> Result<(), TraceError> {
    let mut trace = Trace::new(scope(), Retention::default())?;
    success(&mut trace, 1).await?;
    trace.begin(2, None).await?;
    trace
        .fail(Failure::Unconfirmed(CAUSE), Capture::Disabled, WAIT)
        .await?;
    success(&mut trace, 2).await?;
    let mut report = trace.snapshot().await;
    // Simulate expiry of the first attempt of step 2 on a clock rollback.
    report.events.remove(1);
    report.evicted = 1;
    assert_eq!(decode_report(&report)?, report);
    report.events[1].attempt = 1;
    assert_eq!(decode_report(&report), Err(TraceError::Corrupt));
    // A gap is possible between steps 1 and 3.
    report.events[1].step = 3;
    assert_eq!(decode_report(&report)?, report);
    Ok(())
}

#[tokio::test]
async fn a_failed_step_allows_an_evicted_retry_before_the_next_step() -> Result<(), TraceError> {
    let mut trace = Trace::new(
        scope(),
        Retention {
            max_attempts: 2,
            ..Default::default()
        },
    )?;
    trace.begin(1, None).await?;
    trace
        .fail(Failure::Unconfirmed(CAUSE), Capture::Denied, WAIT)
        .await?;
    success(&mut trace, 1).await?;
    success(&mut trace, 2).await?;
    let report = trace.snapshot().await;
    assert_eq!(report.evicted, 1);
    assert!(report.events[0].cause.is_some());
    assert_eq!(report.events[1].step, 2);
    assert_eq!(decode_report(&report)?, report);
    Ok(())
}

#[tokio::test]
async fn no_unseen_update_can_follow_the_last_possible_success() -> Result<(), TraceError> {
    let mut trace = Trace::new(scope(), Retention::default())?;
    success(&mut trace, u64::MAX).await?;
    let mut report = trace.snapshot().await;
    assert_eq!(decode_report(&report)?, report);
    report.sequence += 1;
    assert_eq!(decode_report(&report), Err(TraceError::Corrupt));
    Ok(())
}

proptest::proptest! {
    #[test]
    fn generated_histories_round_trip_within_the_window(
        attempts in proptest::collection::vec((0u64..4, 0u8..4), 1..40),
        max_attempts in 1u16..=12,
        max_bytes in 2048u32..=4096,
    ) {
        let attempts_len = attempts.len() as u64;
        let runtime = tokio::runtime::Builder::new_current_thread().build().expect("runtime");
        let report = runtime.block_on(async {
            let mut trace = Trace::new(scope(), Retention {
                max_attempts,
                max_bytes,
                ..Default::default()
            }).expect("valid window");
            let mut step = 0;
            let mut retryable = false;
            for (advance, outcome) in attempts {
                step += if retryable { advance } else { advance.max(1) };
                trace.begin(step, None).await.expect("step");
                if outcome != 0 {
                    trace.dispatch().await.expect("handoff");
                }
                retryable = outcome != 3;
                if retryable {
                    let failure = if outcome == 2 {
                        Failure::Rejected(CAUSE)
                    } else {
                        Failure::Unconfirmed(CAUSE)
                    };
                    trace.fail(failure, Capture::Denied, WAIT).await.expect("failure");
                } else {
                    trace.succeed().await.expect("confirmation");
                }
            }
            trace.finish().await
        });
        let bytes = serde_json::to_vec(&report).expect("encode");
        proptest::prop_assert!(bytes.len() <= max_bytes as usize);
        proptest::prop_assert_eq!(report.events.len() as u64 + report.evicted, attempts_len);
        let decoded = history::decode(report.scope, &bytes);
        proptest::prop_assert_eq!(decoded.as_ref(), Ok(&report));
        proptest::prop_assert_eq!(
            history::decode(report.scope, &bytes[..bytes.len() - 1]),
            Err(TraceError::Corrupt)
        );
    }
}
