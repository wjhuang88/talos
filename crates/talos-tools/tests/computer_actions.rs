//! Passive I445 acceptance. Use only fresh builds from talos-plugins f2025b79
//! on disposable native runners. No inventory, desktop action or model turn.
#![cfg(any(target_os = "linux", target_os = "macos"))]

use std::{fs, io::Read, os::unix::fs::PermissionsExt, path::Path, process::Stdio, time::Duration};
use talos_core::{
    computer::{ComputerOperation, ComputerRequest, ComputerSuccess},
    tool::AgentTool,
};
use talos_tools::computer_host::local::{
    ComputerActionScope, ComputerEvent, ComputerTasks, Reconciliation, SelectionError,
};
use tokio::{process::Command, time::timeout};

// Whole-package pins independently checked against the PR and main builds.
// These are fixture inputs only. Never download or discover a helper here.
fn digest(target: &str) -> &'static str {
    match target {
        "aarch64-apple-darwin" => {
            "78e97f621fbf7678964627b4692639ac1a81008733639713c601157664d96e99"
        }
        "x86_64-apple-darwin" => "54489c56670523016f22ca6ac62de87f5b38027b8458f85cc240ecdba813a39e",
        "aarch64-unknown-linux-musl" => {
            "ddf6288f92cc3d1069a92f712cf19663072eba40f0147064745fbda429b76ada"
        }
        "x86_64-unknown-linux-musl" => {
            "f9020b4816ee2b42c85356d1d1ce25f1d53e532bf74370232b92ecb2dc7c36ea"
        }
        _ => panic!("unsupported test platform"),
    }
}

#[tokio::test]
async fn passive_task_uses_only_its_own_child() {
    if std::env::var_os("TALOS_I445_CHILD").is_some() {
        assert!(std::env::var_os("TALOS_I445_PACKAGE").is_none());
        assert_eq!(std::io::stdin().read(&mut [0]).expect("parent pipe"), 0);
        return;
    }
    timeout(Duration::from_secs(45), passive())
        .await
        .expect("bounded task");
}

async fn passive() {
    let platform = talos_plugin::archive::computer_target().expect("supported host");
    let target = platform.replace("-linux-gnu", "-linux-musl");
    let hash = digest(&target);
    let package = std::path::PathBuf::from(
        std::env::var_os("TALOS_I445_PACKAGE").expect("local 0.2.0 build"),
    );
    let dir = tempfile::Builder::new()
        .permissions(fs::Permissions::from_mode(0o700))
        .tempdir()
        .expect("private profile");
    let home = dir.path().canonicalize().expect("canonical home");
    assert!(matches!(
        ComputerTasks::setup(&home, package.clone(), hash.into()).await,
        Err(SelectionError::Package)
    ));
    let (host, mut events) = ComputerTasks::setup_actions(&home, package, hash.into())
        .await
        .expect("explicit setup");
    assert_eq!(host.package_target(), target);
    assert!(events.try_recv().is_err());

    // The test binary itself is excluded from application discovery.
    let name = format!("I445Pad-{}", std::process::id());
    let path = home.join(&name);
    fs::copy(std::env::current_exe().expect("this test"), &path).expect("test application");
    let mut child = Command::new(&path)
        .env_clear()
        .env("TALOS_I445_CHILD", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .expect("launch test application");
    let task = host
        .begin_computer_task(uuid::Uuid::new_v4())
        .expect("task");
    let request = serde_json::json!({"application":name, "intent":"act"});
    let call = task
        .clone()
        .prepare(request.to_string().as_bytes())
        .expect("access");
    let (ready, ()) = tokio::join!(call.authorize(), async {
        let Some(ComputerEvent::ActionAccess {
            target,
            scope,
            approve,
        }) = events.recv().await
        else {
            panic!("expected private access review");
        };
        assert_eq!(Some(target.pid), child.id());
        assert_eq!(target.executable, path);
        assert_eq!(scope, ComputerActionScope::Act);
        assert_clean(&home);
        approve.send(()).expect("one approval");
    });
    let result = ready.expect("authorized").execute().await.result;
    assert!(!result.is_error, "{}", result.content);
    let ComputerSuccess::SessionOpened(session) =
        serde_json::from_str(&result.content).expect("receipt")
    else {
        panic!("expected open after capabilities");
    };
    let schema = task.parameters_for_model(true).expect("active operations");
    assert!(!schema.to_string().contains("with_vision"));
    let close = ComputerRequest::new(ComputerOperation::CloseSession { session }).expect("close");
    let call = task
        .clone()
        .prepare(&serde_json::to_vec(&close).expect("request"))
        .expect("bound session");
    let result = call
        .authorize()
        .await
        .expect("close authority")
        .execute()
        .await
        .result;
    assert!(!result.is_error, "{}", result.content);
    assert!(matches!(
        serde_json::from_str(&result.content),
        Ok(ComputerSuccess::Completed {})
    ));
    host.shutdown().await.expect("confirmed cleanup");
    assert!(!Reconciliation::needs_recovery(&home).expect("profile released"));
    assert_clean(&home);
    assert!(child.wait().await.expect("reap target").success());
    println!("PASS {platform} approved {target} {hash} capabilities, open, close and cleanup");
}

fn assert_clean(home: &Path) {
    let root = home.join(".talos/computer");
    assert!(fs::read(root.join("pending")).expect("journal").is_empty());
    assert!(fs::read_dir(root).expect("profile").all(|p| {
        !p.expect("file")
            .file_name()
            .as_encoded_bytes()
            .starts_with(b"run-")
    }));
}
