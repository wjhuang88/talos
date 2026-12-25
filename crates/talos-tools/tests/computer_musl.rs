//! Native Linux GNU acceptance with a pinned, locally rebuilt musl helper.
//! Use a private session bus and the test's own PID. Never request desktop data.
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
    path::PathBuf,
    sync::{Arc, Mutex},
    time::Duration,
};
use talos_core::computer::{ComputerOperation as Op, ComputerRequest, ComputerSuccess as Success};
use talos_plugin::archive::{computer_target, read_computer_package, read_computer_package_for};
use talos_tools::computer_host::{
    ComputerGrant, ComputerHost, ComputerHostError, ComputerPermissionResolver,
    local::{
        ComputerPackageTarget::StaticMusl, LocalApplication, LocalComputer, Reconciliation,
        SelectionError,
    },
};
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

async fn exercise() {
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
