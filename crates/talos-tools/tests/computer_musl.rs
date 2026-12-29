//! Native Linux GNU acceptance with a pinned, locally rebuilt musl helper.
//! Use a private session bus and test-owned processes. Never request desktop data.
#![cfg(all(
    target_os = "linux",
    target_env = "gnu",
    any(target_arch = "x86_64", target_arch = "aarch64"),
    target_pointer_width = "64",
    target_endian = "little"
))]

use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Stdio,
    sync::{Arc, Mutex},
    time::Duration,
};
use talos_core::computer::{ComputerOperation as Op, ComputerRequest, ComputerSuccess as Success};
use talos_core::tool::{AgentTool, PreparedInvocationError};
use talos_plugin::archive::{computer_target, read_computer_package, read_computer_package_for};
use talos_tools::computer_host::{
    ComputerGrant, ComputerHost, ComputerHostError, ComputerPermissionResolver,
    local::{
        ComputerEvent, ComputerPackageTarget::StaticMusl, ComputerTasks, LocalApplication,
        LocalComputer, Reconciliation, SelectionError,
    },
};
use tokio::process::{Child, Command};
use tokio::time::{Instant, timeout};
use tokio_util::sync::CancellationToken;

// Independent pins from the Linux 0.1.0 release. Only feed this test the
// local build from ae68a51c. Downloaded artifacts are for inspection only.
#[cfg(target_arch = "x86_64")]
const DIGEST: &str = "e4d28c5166ae1f2d69b3524f372c0b010b2e53fe54726f654a4d8ca56fe59a10";
#[cfg(target_arch = "aarch64")]
const DIGEST: &str = "df370273d25a224475efe922c54a0c6be764c829284e871ee2a38a5d4f01a943";

#[derive(Default)]
struct OneGrant(Mutex<Option<ComputerGrant>>);

impl ComputerPermissionResolver for OneGrant {
    fn take_grant(&self, _: &ComputerRequest) -> Option<ComputerGrant> {
        self.0.lock().expect("grant").take()
    }
}

async fn invoke(
    host: &ComputerHost,
    approval: Option<&OneGrant>,
    op: Op,
) -> Result<Success, ComputerHostError> {
    let request = ComputerRequest::new(op)?;
    let bytes = serde_json::to_vec(&request).expect("request");
    let deadline = Instant::now() + Duration::from_secs(10);
    if let Some(grant) = approval {
        *grant.0.lock().expect("grant") = Some(ComputerGrant::new(
            request,
            deadline,
            CancellationToken::new(),
        ));
    }
    let reply = host
        .prepare(&bytes, deadline, CancellationToken::new())?
        .execute()
        .await?;
    Ok(serde_json::from_str(&reply).expect("v1 receipt"))
}

#[tokio::test]
async fn gnu_host_runs_only_the_selected_static_musl_helper() {
    timeout(Duration::from_secs(60), exercise())
        .await
        .expect("bounded session");
}

fn fixture() -> (tempfile::TempDir, PathBuf, PathBuf) {
    let input = PathBuf::from(
        std::env::var_os("TALOS_TEST_LOCAL_COMPUTER_TBND").expect("locally built musl TBND"),
    );
    let dir = tempfile::Builder::new()
        .permissions(fs::Permissions::from_mode(0o700))
        .tempdir()
        .expect("private profile");
    let home = dir.path().canonicalize().expect("canonical home");
    let file = home.join("selected.tbnd");
    fs::copy(input, &file).expect("fixture");
    (dir, home, file)
}

async fn exercise() {
    let (_dir, home, file) = fixture();
    let app = Arc::new(LocalApplication::inspect(std::process::id()).expect("test PID"));
    let cpu = std::env::consts::ARCH;
    let host_target = format!("{cpu}-unknown-linux-gnu");
    let package_target = format!("{cpu}-unknown-linux-musl");
    assert_eq!(computer_target(), Some(host_target.as_str()));
    assert!(read_computer_package(&file, DIGEST, || false).is_err());
    assert!(matches!(
        LocalComputer::select_application(&home, file.clone(), DIGEST.into(), app.clone()).await,
        Err(SelectionError::Package)
    ));
    assert!(matches!(
        LocalComputer::select_application_for(
            &home,
            file.clone(),
            "0".repeat(64),
            app.clone(),
            StaticMusl
        )
        .await,
        Err(SelectionError::Package)
    ));
    // A prior uncertain write must still block a different package choice.
    let pending = home.join(".talos/computer/pending");
    fs::write(&pending, [0]).expect("simulate pending write");
    assert!(matches!(
        LocalComputer::select_application_for(
            &home,
            file.clone(),
            DIGEST.into(),
            app.clone(),
            StaticMusl
        )
        .await,
        Err(SelectionError::Pending)
    ));
    assert!(matches!(
        ComputerTasks::setup_for(&home, file.clone(), DIGEST.into(), StaticMusl).await,
        Err(SelectionError::Pending)
    ));
    assert_eq!(fs::read(&pending).expect("preserve pending"), [0]);
    Reconciliation::pending(&home)
        .expect("profile unlocked")
        .expect("pending fixture")
        .confirm()
        .expect("clear simulated record");

    let checked =
        read_computer_package_for(&file, DIGEST, StaticMusl, || false).expect("explicit target");
    assert_eq!(checked.host_target, host_target);
    assert_eq!(checked.package_target, package_target);
    let selection =
        LocalComputer::select_application_for(&home, file.clone(), DIGEST.into(), app, StaticMusl)
            .await
            .expect("explicit selection");
    assert_eq!(selection.host_target(), checked.host_target);
    assert_eq!(selection.package_target(), checked.package_target);
    fs::write(&file, b"no second read").expect("replace selected file");
    let grants = Arc::new(OneGrant::default());
    let host = selection.host(grants.clone());
    let staged = || {
        fs::read_dir(home.join(".talos/computer"))
            .expect("private directory")
            .filter(|item| {
                item.as_ref()
                    .expect("entry")
                    .file_name()
                    .as_encoded_bytes()
                    .starts_with(b"run-")
            })
            .count()
    };
    // The current-thread runtime owns this test's only child, including any
    // zombie until wait completes. Check it independently of the run directory.
    let children = || fs::read_to_string("/proc/thread-self/children").expect("child list");
    assert!(children().trim().is_empty());
    assert_eq!(staged(), 0);
    assert!(matches!(
        invoke(&host, None, Op::Capabilities {}).await,
        Err(ComputerHostError::Denied)
    ));
    assert_eq!(staged(), 0);
    assert!(children().trim().is_empty());

    let allow = Some(grants.as_ref());
    let caps = invoke(&host, allow, Op::Capabilities {}).await;
    assert!(
        matches!(caps, Ok(Success::Capabilities(_))),
        "startup: {:?}",
        selection.startup_error()
    );
    assert_eq!(staged(), 1);
    assert_eq!(children().split_whitespace().count(), 1);
    assert!(matches!(
        invoke(&host, None, Op::OpenSession {}).await,
        Err(ComputerHostError::Denied)
    ));
    let Success::SessionOpened(session) = invoke(&host, allow, Op::OpenSession {})
        .await
        .expect("open")
    else {
        panic!("expected session");
    };
    assert!(matches!(
        invoke(&host, allow, Op::CloseSession { session }).await,
        Ok(Success::Completed {})
    ));
    drop(host);
    selection.shutdown().await.expect("child reaped");
    assert!(children().trim().is_empty());
    assert_eq!(staged(), 0);
    assert!(!Reconciliation::needs_recovery(&home).expect("profile released"));
    println!(
        "PASS {host_target} selected {package_target} {DIGEST} denial, capabilities, open, close, cleanup"
    );
}

// Discovery excludes the host. Run two copies of this test under distinct
// names and keep them alive until the parent closes the pipes.
fn application(home: &Path, label: &str) -> (Child, Vec<u8>) {
    let name = format!("{label}-{}", std::process::id());
    let path = home.join(&name);
    fs::copy(std::env::current_exe().expect("test executable"), &path).expect("copy");
    let child = Command::new(path)
        .arg("task_access_rechecks")
        .env_clear()
        .env("TALOS_TEST_COMPUTER_TARGET_CHILD", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .expect("test target");
    let request = serde_json::json!({"application": name, "intent": "inspect"});
    (child, serde_json::to_vec(&request).expect("access request"))
}

#[tokio::test]
async fn task_access_rechecks_the_static_musl_package_for_each_application() {
    if std::env::var_os("TALOS_TEST_COMPUTER_TARGET_CHILD").is_some() {
        assert!(std::env::var_os("TALOS_TEST_LOCAL_COMPUTER_TBND").is_none());
        std::io::stdin()
            .read_line(&mut String::new())
            .expect("parent pipe");
        return;
    }
    timeout(Duration::from_secs(60), task_access())
        .await
        .expect("bounded task");
}

async fn task_access() {
    let (_dir, home, file) = fixture();
    assert!(matches!(
        ComputerTasks::setup(&home, file.clone(), DIGEST.into()).await,
        Err(SelectionError::Package)
    ));
    assert!(matches!(
        ComputerTasks::setup_for(&home, file.clone(), "0".repeat(64), StaticMusl).await,
        Err(SelectionError::Package)
    ));
    let (tasks, mut events) =
        ComputerTasks::setup_for(&home, file.clone(), DIGEST.into(), StaticMusl)
            .await
            .expect("host opt-in");
    assert!(events.try_recv().is_err());

    let (mut first, first_request) = application(&home, "FirstPad");
    let (mut second, second_request) = application(&home, "SecondPad");
    let task = tasks
        .begin_computer_task(uuid::Uuid::new_v4())
        .expect("one task");
    let mut previous = None;
    for (child, request) in [(&first, &first_request), (&second, &second_request)] {
        let call = task.clone().prepare(request).expect("access");
        let (authorized, ()) = tokio::join!(call.authorize(), async {
            if previous.is_some() {
                assert!(matches!(events.recv().await, Some(ComputerEvent::Idle)));
            }
            let Some(ComputerEvent::Access {
                target, approve, ..
            }) = events.recv().await
            else {
                panic!("each binding needs its own approval");
            };
            assert_eq!(Some(target.pid), child.id());
            approve.send(()).expect("approve");
        });
        let result = authorized.expect("authorized").execute().await.result;
        assert!(!result.is_error, "{}", result.content);
        let Success::SessionOpened(id) = serde_json::from_str(&result.content).expect("receipt")
        else {
            panic!("expected open")
        };
        assert_ne!(previous, Some(id));
        previous = Some(id);
        assert!(
            matches!(events.try_recv(), Ok(ComputerEvent::Activity { target, .. })
            if Some(target.pid) == child.id())
        );
    }

    // The original turn can use the second receipt without another access prompt.
    let close = ComputerRequest::new(Op::CloseSession {
        session: previous.expect("second"),
    })
    .expect("close");
    let call = task
        .clone()
        .prepare(&serde_json::to_vec(&close).expect("request"))
        .expect("continue");
    let authorized = call.authorize().await.expect("current binding");
    let result = authorized.execute().await.result;
    assert!(!result.is_error, "{}", result.content);
    assert!(matches!(
        serde_json::from_str(&result.content),
        Ok(Success::Completed {})
    ));
    assert!(
        matches!(events.recv().await, Some(ComputerEvent::Activity { target, .. })
        if Some(target.pid) == second.id())
    );
    assert!(matches!(events.recv().await, Some(ComputerEvent::Idle)));

    // Replacing the file must fail the next binding before it asks for consent.
    fs::write(&file, b"replaced").expect("replace after setup");
    let switch = task.clone().prepare(&first_request).expect("switch");
    tokio::select! {
        biased;
        outcome = switch.authorize() => assert!(matches!(outcome, Err(PreparedInvocationError::Denied))),
        _ = events.recv() => panic!("a replaced file must fail before another approval"),
    }
    assert!(task.revoked());
    assert!(
        matches!(events.try_recv(), Ok(ComputerEvent::Notice(text)) if text.contains("package"))
    );
    assert!(events.try_recv().is_err());
    tasks.shutdown().await.expect("shutdown");
    for child in [&mut first, &mut second] {
        assert!(child.wait().await.expect("reap target").success());
    }
    assert!(
        fs::read_to_string("/proc/thread-self/children")
            .expect("children")
            .trim()
            .is_empty()
    );
    assert!(!Reconciliation::needs_recovery(&home).expect("profile released"));
}
