use super::*;
use talos_session::SessionRuntimeLease;

struct CustodyProbe(std::path::PathBuf);

impl RuntimeFinalizer for CustodyProbe {
    fn identifier(&self) -> ShutdownFinalizerId {
        ShutdownFinalizerId::new("test.custody")
    }

    fn order(&self) -> u16 {
        u16::MAX
    }

    fn cap(&self) -> Duration {
        Duration::from_secs(3)
    }

    fn finalize(&self) -> shutdown::RuntimeFinalizerFuture {
        let path = self.0.clone();
        Box::pin(async move {
            let anchor = path
                .parent()
                .expect("root")
                .join(".runtime-locks")
                .join(path.file_stem().expect("stem"));
            match std::fs::File::open(anchor).expect("anchor").try_lock() {
                Err(std::fs::TryLockError::WouldBlock) => Ok(()),
                _ => Err(shutdown::RuntimeFinalizerError),
            }
        })
    }
}

#[tokio::test]
async fn custody_spans_ordered_cleanup() {
    for explicit in [false, true] {
        let root = tempfile::tempdir().expect("temp");
        let profile = crate::local_storage::LocalStorageProfile::under_home_dir(root.path());
        let session = profile
            .custom_session_manager()
            .create_or_open_session("cleanup")
            .expect("session");
        let builder = RuntimeBuilder::new()
            .workspace_root(root.path())
            .provider(Arc::new(MockProvider::new().with_response("done")))
            .runtime_finalizer(Arc::new(CustodyProbe(session.file_path().to_owned())));
        let builder = if explicit {
            builder
                .durable_session_from_custom_local_profile(&profile, "cleanup")
                .expect("binding")
        } else {
            builder.durable_session(session.clone())
        };
        let runtime = builder.build_async().await.expect("build");
        let options = ShutdownOptions::interrupt(Duration::from_secs(10)).expect("options");
        let report = runtime.shutdown_with(options).await.expect("shutdown");
        let first = SessionRuntimeLease::acquire(session.file_path());
        assert!(report.is_complete(), "explicit={explicit} {report:?}");
        let successor = first.expect("first acquisition after cleanup");
        assert_eq!(
            runtime.shutdown_with(options).await.expect("cached"),
            report
        );
        assert!(SessionRuntimeLease::acquire(session.file_path()).is_err());
        drop(successor);
    }
}

#[tokio::test]
async fn live_worker_prevents_success_and_early_unlock() {
    let temp = tempfile::tempdir().expect("root");
    let path = temp.path().join("worker.tlog");
    let lease = Arc::new(SessionRuntimeLease::acquire(&path).expect("lease"));
    let guard = lease.clone();
    let (finish, stopped) = tokio::sync::oneshot::channel();
    let worker = tokio::spawn(async move {
        let _ = stopped.await;
        drop(guard);
    });
    let admission = talos_agent::session::RuntimeAdmissionControl::new();
    let actor_admission = admission.clone();
    let (command_tx, mut commands) = mpsc::channel(1);
    let (_events, event_rx) = mpsc::unbounded_channel();
    let task = tokio::spawn(async move {
        assert!(matches!(commands.recv().await, Some(SessionOp::Shutdown)));
        actor_admission.record_reconciliation(0, true);
        Some(lease)
    });
    let coordinator = ShutdownCoordinator::new(
        admission,
        command_tx.clone(),
        task,
        tokio::runtime::Handle::current(),
        RuntimeFinalizerRegistry::freeze(Vec::new()).expect("registry"),
        None,
    );
    let runtime = RuntimeHandle {
        session_generation: 0,
        command_tx,
        event_rx,
        coordinator,
        #[cfg(feature = "managed-languages")]
        languages: None,
        primary_drop_armed: true,
    };
    let options = ShutdownOptions::interrupt(Duration::from_secs(5)).expect("options");
    let controller = runtime.shutdown_controller();
    let report = controller.shutdown(options).await.expect("shutdown");
    assert_eq!(report.actor(), ShutdownActorOutcome::LeaseReleaseFailed);
    assert!(!report.is_complete());
    assert!(!report.deadline_exhausted());
    assert!(!format!("{report:?}").contains("worker.tlog"));
    assert!(
        matches!(runtime.shutdown().await, Err(RuntimeError::ShutdownIncomplete { report: cached }) if cached == report)
    );
    assert!(SessionRuntimeLease::acquire(&path).is_err());
    finish.send(()).expect("finish worker");
    worker.await.expect("worker joined");
    let _successor = SessionRuntimeLease::acquire(&path).expect("worker released");
    assert_eq!(controller.shutdown(options).await.expect("cached"), report);
}
