//! Standalone, offline consumer. Run with --automation-trace.

use anyhow::{Result, bail, ensure};
use async_trait::async_trait;
use std::fs;
use std::process::Command;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::time::{Duration, Instant};
use talos_runtime::automation::*;
use talos_runtime::{ToolCall, ToolResult};

const PRIVATE: &str = "fixture-sensitive-marker";
const TIMEOUT: Cause = Cause {
    kind: FailureKind::Timeout,
    code: Some(408),
};
const WAIT: Duration = Duration::from_secs(2);

fn scope() -> Scope {
    Scope {
        account: Uuid::new_v4(),
        run: Uuid::new_v4(),
    }
}

enum Scene {
    Lookup(Arc<AtomicBool>),
    Stalled,
    Broken,
    Interrupt,
}

#[async_trait]
impl Collector for Scene {
    async fn collect(&self, event: TraceEvent) -> Result<Evidence, Missing> {
        assert_eq!(event.capture, CaptureState::Pending(EvidenceKind::Matches));
        match self {
            Self::Lookup(cleaned) => {
                assert_eq!(event.cause.map(|e| e.kind), Some(FailureKind::NotFound));
                tokio::task::yield_now().await;
                assert!(!cleaned.load(Ordering::SeqCst));
                Ok(Evidence::Matches(0))
            }
            Self::Broken => Err(Missing::Failed),
            Self::Stalled => std::future::pending().await,
            Self::Interrupt => {
                assert_eq!(event.cause, Some(TIMEOUT));
                fs::write("ready", []).map_err(|_| Missing::Failed)?;
                std::future::pending().await
            }
        }
    }
}

fn authorized(scene: Scene) -> Capture {
    Capture::Authorized {
        kind: EvidenceKind::Matches,
        collector: Arc::new(scene),
    }
}

async fn retry_lookup() -> Result<()> {
    let mut trace = Trace::new(scope(), Retention::default())?;
    let (send, mut receive) = tokio::sync::mpsc::channel(8);
    trace.set_sink(send);
    let cleaned = Arc::new(AtomicBool::new(false));
    trace.begin(12, Some(11)).await?;
    let failure = Cause {
        kind: FailureKind::NotFound,
        code: None,
    };
    let first = trace
        .fail(
            Failure::Unconfirmed(failure),
            authorized(Scene::Lookup(cleaned.clone())),
            WAIT,
        )
        .await?;
    cleaned.store(true, Ordering::SeqCst);
    assert_eq!(first.capture, CaptureState::Collected(Evidence::Matches(0)));
    assert_eq!(first.delivery, Delivery::Unsent);
    // Only the host chooses to retry.
    trace.begin(12, Some(11)).await?;
    trace.dispatch().await?;
    let second = trace.succeed().await?;
    assert_eq!((first.attempt, second.attempt), (1, 2));
    assert_eq!(second.delivery, Delivery::Confirmed);
    let report = trace.finish().await;
    assert_eq!(report.events, [first, second]);
    let mut updates = vec![];
    while let Some(update) = receive.recv().await {
        updates.push(update);
    }
    assert_eq!(updates[1].cause, Some(failure));
    assert!(matches!(updates[1].capture, CaptureState::Pending(_)));
    assert_eq!(updates[2], first);
    assert_eq!(updates.last(), Some(&second));
    assert!(
        updates
            .windows(2)
            .all(|pair| pair[0].sequence < pair[1].sequence)
    );
    Ok(())
}

fn proposal() -> ToolCall {
    ToolCall {
        id: format!("{PRIVATE}-id"),
        name: format!("{PRIVATE}-name"),
        input: serde_json::json!({"credential": PRIVATE, "request": PRIVATE}),
    }
}

async fn observe_error(trace: &mut Trace, call: ToolCall) -> Result<()> {
    let observation = ToolObservation {
        call,
        result: ToolResult::error(PRIVATE),
    };
    let update = trace
        .observe(&HookEvent::OnToolResultObserved {
            observation: &observation,
        })
        .await?;
    assert_eq!(update.hook, Some(HookFact::Error));
    Ok(())
}

async fn lost_response(scene: Scene, gap: Missing) -> Result<()> {
    let mut trace = Trace::new(scope(), Retention::default())?;
    trace.begin(1, None).await?;
    let call = proposal();
    trace
        .observe(&HookEvent::BeforeToolCall { call: &call })
        .await?;
    observe_error(&mut trace, call).await?;
    let denied = Cause {
        kind: FailureKind::Denied,
        code: None,
    };
    let refusal = trace
        .fail(Failure::Unconfirmed(denied), Capture::Denied, WAIT)
        .await?;
    assert_eq!(refusal.delivery, Delivery::Unsent);
    assert_eq!(refusal.capture, CaptureState::Missing(Missing::Denied));

    trace.begin(2, None).await?;
    let call = proposal();
    trace
        .observe(&HookEvent::BeforeToolCall { call: &call })
        .await?;
    trace.dispatch().await?;
    let mut submissions = 0;
    let received = async {
        submissions += 1;
        std::future::pending::<()>().await
    };
    let original = tokio::time::timeout(Duration::from_millis(10), received)
        .await
        .expect_err("lost response");
    observe_error(&mut trace, call).await?;
    let start = Instant::now();
    let failure = trace
        .fail(
            Failure::Unconfirmed(TIMEOUT),
            authorized(scene),
            Duration::from_millis(250),
        )
        .await?;
    let report = trace.finish().await;
    assert!(start.elapsed() < WAIT);
    assert_eq!(failure.cause, Some(TIMEOUT));
    assert_eq!(failure.capture, CaptureState::Missing(gap));
    assert_eq!(failure.delivery, Delivery::DispatchedUnknown);
    assert_eq!(report.events, [refusal, failure]);
    assert!(!serde_json::to_string(&report)?.contains(PRIVATE));
    assert_eq!(submissions, 1);
    assert_eq!(
        std::io::Error::from(original).kind(),
        std::io::ErrorKind::TimedOut
    );
    Ok(())
}

async fn writer(id: Scope) -> Result<()> {
    let root = std::env::current_dir()?.canonicalize()?;
    ensure!(root.read_dir()?.next().is_none());
    let mut memory = Trace::new(id, Retention::default())?;
    memory.begin(1, None).await?;
    memory
        .fail(Failure::Unconfirmed(TIMEOUT), Capture::default(), WAIT)
        .await?;
    let done = memory.finish().await;
    assert_eq!(done.events[0].capture, CaptureState::Disabled);
    assert!(root.read_dir()?.next().is_none());

    let limits = Retention {
        max_attempts: 3,
        max_bytes: 2048,
        ..Default::default()
    };
    let mut trace = Trace::persistent(&root, id, limits).await?;
    for step in 1..=4 {
        trace.begin(step, None).await?;
        trace.dispatch().await?;
        trace.succeed().await?;
    }
    trace.begin(12, Some(4)).await?;
    let call = proposal();
    trace
        .observe(&HookEvent::BeforeToolCall { call: &call })
        .await?;
    trace.dispatch().await?;
    observe_error(&mut trace, call).await?;
    trace
        .fail(
            Failure::Unconfirmed(TIMEOUT),
            authorized(Scene::Interrupt),
            Duration::from_secs(5),
        )
        .await?;
    bail!("writer should have been stopped during collection")
}

async fn reader(id: Scope) -> Result<()> {
    let root = std::env::current_dir()?.canonicalize()?;
    let other = Scope {
        account: Uuid::new_v4(),
        run: id.run,
    };
    assert_eq!(
        Trace::recover(&root, other).await,
        Err(TraceError::NotFound)
    );
    let report = Trace::recover(&root, id).await?;
    assert_eq!(report.state, RunState::Interrupted);
    assert_eq!(report.evicted, 2);
    assert_eq!(report.storage_gap, None);
    assert_eq!(
        report.events.iter().map(|e| e.step).collect::<Vec<_>>(),
        [3, 4, 12]
    );
    assert_eq!(report.events[1].delivery, Delivery::Confirmed);
    let last = report.events[2];
    assert_eq!(last.cause, Some(TIMEOUT));
    assert_eq!(last.interruption, Some(Interruption::Recovered));
    // Four successful steps, then begin, proposal, handoff, observation,
    // pending failure and its single recovery projection.
    assert_eq!(last.sequence, 4 * 3 + 6);
    assert_eq!(last.delivery, Delivery::DispatchedUnknown);
    assert_eq!(last.capture, CaptureState::Missing(Missing::Interrupted));
    assert_eq!(last.hook, Some(HookFact::Error));
    assert_eq!(Trace::recover(&root, id).await?, report);
    Ok(())
}

async fn restart() -> Result<()> {
    let dir = tempfile::tempdir()?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o700))?;
    }
    let id = scope();
    let executable = std::env::current_exe()?;
    let command = |mode: &str| {
        let mut cmd = Command::new(&executable);
        cmd.current_dir(dir.path())
            .arg(mode)
            .arg(id.account.to_string())
            .arg(id.run.to_string());
        cmd
    };
    let mut child = command("--trace-writer").spawn()?;
    let start = Instant::now();
    while !dir.path().join("ready").exists() {
        if let Some(status) = child.try_wait()? {
            bail!("writer exited before collection: {status}");
        }
        if start.elapsed() >= Duration::from_secs(10) {
            let _ = child.kill();
            let _ = child.wait();
            bail!("no collection signal");
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    child.kill()?;
    ensure!(!child.wait()?.success());
    for entry in dir.path().read_dir()? {
        let bytes = fs::read(entry?.path())?;
        assert!(bytes.len() <= 2048);
        assert!(!String::from_utf8_lossy(&bytes).contains(PRIVATE));
    }
    let mut reader = command("--trace-reader").spawn()?;
    let start = Instant::now();
    loop {
        if let Some(status) = reader.try_wait()? {
            ensure!(status.success(), "reader exited with {status}");
            return Ok(());
        }
        if start.elapsed() >= Duration::from_secs(10) {
            let _ = reader.kill();
            let _ = reader.wait();
            bail!("reader exceeded its deadline");
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

/// Isolated process used for the crash and restart scenario.
pub async fn child(writer_mode: bool) -> Result<()> {
    let mut args = std::env::args().skip(2);
    let id = Scope {
        account: args.next().unwrap_or_default().parse()?,
        run: args.next().unwrap_or_default().parse()?,
    };
    if writer_mode {
        writer(id).await
    } else {
        reader(id).await
    }
}

/// Exercise the standalone trace entry without constructing an agent.
pub async fn verify() -> Result<()> {
    retry_lookup().await?;
    lost_response(Scene::Broken, Missing::Failed).await?;
    lost_response(Scene::Stalled, Missing::Timeout).await?;
    restart().await?;
    println!("automation trace passed (retry, lost response, process recovery)");
    Ok(())
}
