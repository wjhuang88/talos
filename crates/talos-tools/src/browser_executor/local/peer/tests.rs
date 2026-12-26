use super::super::{Executor, Fixture, LocalBrowser};
use super::*;
use crate::browser_executor::{
    BROWSER_EXECUTOR_V2, BrowserFailureCode, BrowserHost, BrowserHostError,
    BrowserPermissionEvaluator, DenyBrowserPermissionEvaluator, ExactBrowserPermissionEvaluator,
};
use serde_json::{Value, json};
use std::{io, path::PathBuf};

const LIST: &str = r#"{"protocolVersion":2,"operation":"tab-list"}"#;
const CHILD_MODE: &str = "TALOS_I420_TEST_CHILD";
const NONCE: &str = "10000000000000000000000000000000";

fn receive() -> Value {
    let mut input = io::stdin().lock();
    let mut size = [0; 4];
    input.read_exact(&mut size).expect("header");
    let mut body = vec![0; u32::from_be_bytes(size) as usize];
    input.read_exact(&mut body).expect("body");
    serde_json::from_slice(&body).expect("message")
}

fn frame(message: Value) -> Vec<u8> {
    let body = serde_json::to_vec(&message).expect("body");
    let mut bytes = (body.len() as u32).to_be_bytes().to_vec();
    bytes.extend(body);
    bytes
}

// This process is the test executable. Stderr supplies an unbuffered
// protocol stream separate from libtest's own stdout banners.
#[test]
fn helper_process() {
    let Ok(mode) = std::env::var(CHILD_MODE) else {
        return;
    };
    let mut out = io::stderr().lock();
    let mut ready = receive();
    assert_eq!(ready["type"], "hello");
    assert_eq!(ready["session"], NONCE);
    ready["type"] = json!("ready");
    if mode == "silent" {
        std::thread::sleep(Duration::from_secs(15));
        return;
    }
    out.write_all(&frame(ready)).expect("ready");
    let mut count = 0;
    loop {
        let request = receive();
        if request["type"] == "stop" {
            assert_eq!(count, if mode == "limit" { 32 } else { 0 });
            let mut stop = frame(json!({"type":"stopped","session":NONCE}));
            if mode == "trailing" {
                stop.push(1);
            }
            if mode != "eof" {
                out.write_all(&stop).expect("stopped");
            }
            if mode == "exit" {
                std::process::exit(1);
            }
            return;
        }
        count += 1;
        assert_eq!(request["id"], count);
        assert!((1..=30_000).contains(&request["timeout_ms"].as_u64().expect("timeout")));
        let payload: Value =
            serde_json::from_str(request["payload"].as_str().expect("payload")).expect("command");
        assert_eq!(
            payload,
            json!({"domain":BROWSER_EXECUTOR_V2,"command":{"operation":"tab-list"}})
        );
        let tabs = json!({"domain":BROWSER_EXECUTOR_V2,"output":{"kind":"Tabs","entries":[
            {"tabRef":"abcd0123456789abcdef0123456789ab","origin":"http://127.0.0.1:18080"}],"truncated":false}});
        let mut reply = frame(json!({"type":"result","session":NONCE,
            "id":if mode=="wrong" {count+1} else {count},"payload": tabs.to_string()}));
        match mode.as_str() {
            "oversize" => reply = 16385u32.to_be_bytes().to_vec(),
            "extra" => reply.extend_from_within(..),
            "stall" => std::thread::sleep(Duration::from_secs(15)),
            "eof-reply" => return,
            "short" => {
                out.write_all(&reply[..5]).expect("partial");
                return;
            }
            _ => (),
        }
        out.write_all(&reply).expect("reply");
    }
}

struct Witness {
    pid: u32,
    path: PathBuf,
}
impl Witness {
    fn cleaned(&self) {
        assert!(!self.path.exists());
        assert!(!Path::new(&format!("/proc/{}", self.pid)).exists());
    }
}

fn child(mode: &str) -> (Peer, Witness) {
    let directory = tempfile::tempdir().expect("private staging");
    let mut cmd = Command::new(std::env::current_exe().expect("test binary"));
    cmd.env_clear()
        .env(CHILD_MODE, mode)
        .arg("--exact")
        .arg("browser_executor::local::peer::tests::helper_process")
        .arg("--nocapture")
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    isolate_terminal_input(&mut cmd, true);
    apply_browser_hardening(&mut cmd);
    let mut owner = Owner::new(watch::channel(None).0).expect("cleanup worker");
    let mut child = cmd.as_std_mut().spawn().expect("child");
    let stdout = std::os::fd::OwnedFd::from(child.stderr.take().expect("pipe"));
    child.stdout = Some(stdout.into());
    let witness = Witness {
        pid: child.id(),
        path: directory.path().to_owned(),
    };
    owner.child = Some(child);
    owner.directory = Some(directory);
    let peer = owner
        .register(BrowserProtocol::new(NONCE.into()).expect("protocol"))
        .expect("async pipes");
    (peer, witness)
}

async fn session(mode: &str) -> (LocalBrowser, Witness) {
    let (mut peer, witness) = child(mode);
    peer.start(Instant::now() + PHASE).await.expect("ready");
    let reaped = peer.owner.reaped.subscribe();
    let host = BrowserHost::new(Executor {
        fixture: Fixture::new().expect("schema"),
        peer: Some(peer),
        requests: 0,
        deadline: Instant::now(),
        approval_deadline: std::time::Instant::now(),
    });
    (
        LocalBrowser {
            host,
            pending: None,
            reaped,
            cancel: CancellationToken::new(),
        },
        witness,
    )
}

#[tokio::test]
async fn no_authority_from_setup_denial_wrong_resource_or_lost_ingress() {
    let (mut session, witness) = session("empty").await;
    for raw in [
        r#"{"protocolVersion":2,"operation":"tab-new"}"#,
        r#"{"protocolVersion":2,"operation":"wait-milliseconds","milliseconds":1}"#,
        r#"{"protocolVersion":1,"operation":"tab-list"}"#,
        r#"{"protocolVersion":2.0000000000000001,"operation":"tab-list"}"#,
        r#"{"protocolVersion":2,"operation":"tab-list","oper\u0061tion":"tab-list"}"#,
        r#"{"protocolVersion":2,"operation":"frame-tree","tabRef":"stale"}"#,
    ] {
        assert!(session.prepare(raw).is_err());
    }
    let (a, resource) = session.prepare(LIST).expect("challenge");
    assert!(DenyBrowserPermissionEvaluator.evaluate(&resource).is_err());
    let evaluator = ExactBrowserPermissionEvaluator::for_resource(resource.clone());
    let grant = evaluator.evaluate(&resource).expect("grant");
    assert!(evaluator.evaluate(&resource).is_err());
    assert!(session.prepare(LIST).is_err(), "another live challenge");
    session.discard(a).expect("denied");
    let (b, _) = session.prepare(LIST).expect("another invocation");
    assert!(matches!(
        session.execute_prepared(b, grant).await,
        Err(BrowserHostError::Denied)
    ));
    session.shutdown().await.expect("zero requests");
    witness.cleaned();
}

#[tokio::test]
async fn limit_precedes_approval_and_private_references_never_escape() {
    let (mut session, witness) = session("limit").await;
    let mut public = None;
    for _ in 0..32 {
        let (invocation, resource) = session.prepare(LIST).expect("list");
        assert!(
            session.prepare(LIST).is_err(),
            "cannot overbook remaining capacity"
        );
        let grant = ExactBrowserPermissionEvaluator::for_resource(resource.clone())
            .evaluate(&resource)
            .expect("grant");
        let output = session
            .execute_prepared(invocation, grant)
            .await
            .expect("response");
        assert!(!output.model_json().contains("abcd0123"));
        assert_eq!(
            public.get_or_insert_with(|| output.model_json().to_owned()),
            output.model_json()
        );
    }
    assert!(matches!(
        session.prepare(LIST),
        Err(BrowserHostError::Rejected {
            code: BrowserFailureCode::ResourceLimit,
            ..
        })
    ));
    session.shutdown().await.expect("stop");
    witness.cleaned();
}

#[tokio::test]
async fn shutdown_requires_stopped_eof_and_success() {
    for mode in ["eof", "exit", "trailing"] {
        let (session, witness) = session(mode).await;
        assert_eq!(session.shutdown().await, Err(SessionError::Stop));
        witness.cleaned();
    }
}

#[tokio::test]
async fn interrupted_start_and_failed_requests_kill_the_peer_without_replay() {
    let (mut peer, witness) = child("silent");
    let rx = peer.owner.reaped.subscribe();
    assert!(
        peer.start(Instant::now() + Duration::from_millis(50))
            .await
            .is_none()
    );
    drop(peer);
    cleanup(rx).await.expect("reap");
    witness.cleaned();

    for mode in [
        "oversize",
        "extra",
        "wrong",
        "short",
        "eof-reply",
        "stall",
        "cancel",
    ] {
        let (mut session, witness) = session(if mode == "cancel" { "stall" } else { mode }).await;
        let (invocation, resource) = session.prepare(LIST).expect("admit");
        let grant = ExactBrowserPermissionEvaluator::for_resource(resource.clone())
            .evaluate(&resource)
            .expect("grant");
        let cancel = session.cancel.clone();
        let call = session.execute_prepared(invocation, grant);
        if mode == "stall" {
            assert!(timeout(Duration::from_millis(50), call).await.is_err());
        } else {
            if mode == "cancel" {
                tokio::spawn(async move {
                    tokio::task::yield_now().await;
                    cancel.cancel();
                });
            }
            assert!(
                matches!(call.await, Err(BrowserHostError::Indeterminate)),
                "{mode}"
            );
        }
        assert!(session.prepare(LIST).is_err());
        session.shutdown().await.expect("confirmed abort");
        witness.cleaned();
    }
}

#[tokio::test]
async fn disconnected_approval_is_revoked_before_dispatch() {
    let (mut session, witness) = session("empty").await;
    let (invocation, resource) = session.prepare(LIST).expect("admit");
    let evaluator = ExactBrowserPermissionEvaluator::for_resource(resource.clone());
    signal_process_group(witness.pid as i32, libc::SIGKILL).expect("end helper");
    timeout(PHASE, session.disconnected())
        .await
        .expect("disconnect");
    assert!(evaluator.evaluate(&resource).is_err());
    assert!(session.discard(invocation).is_err());
    session.shutdown().await.expect("reaped");
    witness.cleaned();
}

#[tokio::test]
async fn renderer_keeps_address_space_and_gets_an_isolated_session_and_resource_limits() {
    let (session, witness) = session("empty").await;
    let pid = witness.pid;
    let child = fs::read_to_string(format!("/proc/{pid}/limits")).expect("child limits");
    let parent = fs::read_to_string("/proc/self/limits").expect("parent limits");
    let limits = |data: &str, prefix: &str| {
        let text = data
            .lines()
            .find_map(|line| line.strip_prefix(prefix))
            .expect("rlimit");
        text.split_whitespace()
            .take(2)
            .collect::<Vec<_>>()
            .join(" ")
    };
    assert_eq!(
        limits(&child, "Max address space"),
        limits(&parent, "Max address space")
    );
    assert_eq!(limits(&child, "Max core file size"), "0 0");
    assert_eq!(limits(&child, "Max cpu time"), "300 300");
    let stat = fs::read_to_string(format!("/proc/{pid}/stat")).expect("child stat");
    let (_, fields) = stat.rsplit_once(')').expect("child process name");
    let ids: Vec<_> = fields.split_whitespace().skip(2).take(3).collect();
    assert_eq!(ids, [pid.to_string(), pid.to_string(), "0".to_owned()]);
    session.shutdown().await.expect("shutdown");
    witness.cleaned();
}

#[tokio::test]
async fn a_single_request_deadline_covers_receipt_and_missing_cleanup_is_reported() {
    let (mut peer, witness) = child("stall");
    peer.start(Instant::now() + PHASE).await.expect("ready");
    let rx = peer.owner.reaped.subscribe();
    let deadline = Instant::now() + Duration::from_millis(75);
    assert!(
        peer.request(
            &json!({"domain":BROWSER_EXECUTOR_V2,"command":{"operation":"tab-list"}}).to_string(),
            deadline,
            deadline.into_std()
        )
        .await
        .is_err()
    );
    assert!(Instant::now() >= deadline);
    drop(peer);
    cleanup(rx).await.expect("cleanup");
    witness.cleaned();
    for state in [None, Some(false)] {
        let (tx, rx) = watch::channel(state);
        drop(tx);
        assert_eq!(cleanup(rx).await, Err(SessionError::Cleanup));
    }
}

#[test]
fn installation_rejects_wrappers_user_paths_and_aliases() {
    for name in [
        "/usr/bin/chromium",
        "/opt/google/chrome/./chrome",
        "/usr/lib/chromium/chromium/",
        "./chrome",
        "/tmp/chrome",
    ] {
        assert!(installation(Path::new(name)).is_none());
    }
}

#[tokio::test]
async fn input_only_disconnect_revokes_the_outstanding_approval() {
    let (mut session, witness) = session("empty").await;
    let (_invocation, resource) = session.prepare(LIST).expect("admit");
    let (reader, writer) = io::pipe().expect("test pipe");
    let writer = std::process::ChildStdin::from(std::os::fd::OwnedFd::from(writer));
    let peer = session.host.executor.peer.as_mut().expect("live");
    let _original = peer
        .input
        .replace(ChildStdin::from_std(writer).expect("async input"));
    let disconnect = async {
        tokio::task::yield_now().await;
        drop(reader);
    };
    let (result, ()) = tokio::join!(timeout(PHASE, session.disconnected()), disconnect);
    result.expect("lost input detected with open stdout");
    assert!(
        ExactBrowserPermissionEvaluator::for_resource(resource.clone())
            .evaluate(&resource)
            .is_err()
    );
    session.shutdown().await.expect("reaped");
    witness.cleaned();
}

#[tokio::test]
async fn unavailable_cleanup_worker_never_reports_success_or_panics_in_drop() {
    let (reaped, rx) = watch::channel(None);
    let mut owner = Owner::new(reaped).expect("cleanup worker");
    let directory = tempfile::tempdir().expect("private staging");
    let path = directory.path().to_owned();
    owner.directory = Some(directory);
    // Simulate losing the receiver before the single handoff.
    owner.worker = std::sync::mpsc::sync_channel(1).0;
    drop(owner);
    assert_eq!(cleanup(rx).await, Err(SessionError::Cleanup));
    fs::remove_dir(path).expect("manual reconciliation");
}

#[tokio::test]
async fn staging_and_registration_failures_keep_a_cleanup_owner() {
    for after_spawn in [false, true] {
        let (reaped, rx) = watch::channel(None);
        let mut owner = Owner::new(reaped).expect("cleanup worker");
        let path = owner
            .directory
            .insert(tempfile::tempdir().expect("private temp"))
            .path()
            .to_owned();
        fs::write(path.join("helper"), b"temporary image").expect("stage");
        let mut pid = None;
        if after_spawn {
            let mut command = Command::new(std::env::current_exe().expect("test"));
            command
                .env_clear()
                .env(CHILD_MODE, "silent")
                .arg("--exact")
                .arg("browser_executor::local::peer::tests::helper_process")
                .stdout(Stdio::null())
                .stderr(Stdio::null());
            isolate_terminal_input(&mut command, true);
            let child = command.as_std_mut().spawn().expect("spawn");
            pid = Some(child.id());
            owner.child = Some(child);
            assert!(
                owner
                    .register(BrowserProtocol::new(NONCE.into()).expect("wire"))
                    .is_err()
            );
        } else {
            drop(owner);
        }
        cleanup(rx).await.expect("cleanup");
        assert!(!path.exists());
        if let Some(pid) = pid {
            assert!(!Path::new(&format!("/proc/{pid}")).exists());
        }
    }
}

#[tokio::test]
async fn dropping_at_the_cooperative_yield_before_delegation_ends_the_session() {
    let (mut session, witness) = session("empty").await;
    let (invocation, resource) = session.prepare(LIST).expect("admit");
    let grant = ExactBrowserPermissionEvaluator::for_resource(resource.clone())
        .evaluate(&resource)
        .expect("grant");
    let mut call = Box::pin(session.execute_prepared(invocation, grant));
    while tokio::task::coop::has_budget_remaining() {
        tokio::task::consume_budget().await;
    }
    std::future::poll_fn(|cx| {
        assert!(call.as_mut().poll(cx).is_pending());
        std::task::Poll::Ready(())
    })
    .await;
    drop(call);
    assert!(
        session.host.executor.peer.is_none(),
        "retained a live helper"
    );
    assert_eq!(session.host.executor.requests, 0);
    cleanup(session.reaped.clone())
        .await
        .expect("reaped before shutdown");
    witness.cleaned();
    assert!(session.prepare(LIST).is_err());
    session.shutdown().await.expect("confirmed abort");
}

#[tokio::test]
async fn expiry_during_a_delayed_first_poll_ends_the_peer_before_shutdown() {
    let (mut session, witness) = session("empty").await;
    let (invocation, resource) = session.prepare(LIST).expect("admit");
    let grant = ExactBrowserPermissionEvaluator::for_resource(resource.clone())
        .evaluate(&resource)
        .expect("grant");
    tokio::time::pause();
    // The ticket has 20s left when the 30s operation budget starts.
    tokio::time::advance(Duration::from_secs(100)).await;
    let mut call = Box::pin(session.execute_prepared(invocation, grant));
    while tokio::task::coop::has_budget_remaining() {
        tokio::task::consume_budget().await;
    }
    std::future::poll_fn(|cx| {
        assert!(call.as_mut().poll(cx).is_pending());
        std::task::Poll::Ready(())
    })
    .await;
    tokio::time::advance(Duration::from_secs(31)).await;
    let result = call.await;
    tokio::time::resume();
    assert!(matches!(
        result,
        Err(BrowserHostError::Rejected {
            code: BrowserFailureCode::AdmissionExpired,
            ..
        })
    ));
    assert_eq!(session.host.executor.requests, 0);
    assert!(
        session.host.executor.peer.is_none(),
        "retained a live helper"
    );
    cleanup(session.reaped.clone())
        .await
        .expect("reaped before shutdown");
    witness.cleaned();
    assert!(session.prepare(LIST).is_err());
    session.shutdown().await.expect("confirmed abort");
}

#[test]
fn ignored_or_unknown_sigchld_is_not_a_safe_launch_environment() {
    assert!(retains_children("SigIgn:\t0000000000001000\n"));
    assert!(!retains_children("SigIgn:\t0000000000011000\n"));
    assert!(!retains_children("SigIgn: invalid"));
    assert!(!retains_children("SigCgt: 0000000000000000"));
}

#[tokio::test]
async fn prior_reap_permanently_disarms_signals_and_reports_cleanup_loss() {
    for observe_first in [true, false] {
        let (mut peer, witness) = child("empty");
        let rx = peer.owner.reaped.subscribe();
        peer.input.take();
        // Simulate a competing waiter with a child from this test alone.
        let child = peer.owner.child.as_mut().expect("child");
        timeout(PHASE, async {
            while child.try_wait().expect("prior wait").is_none() {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        })
        .await
        .expect("child exit");
        if observe_first {
            assert!(matches!(
                peer.owner.observe(),
                Err(rustix::io::Errno::CHILD)
            ));
        }
        assert!(
            !peer
                .owner
                .terminate_with(|_| panic!("signalled a reaped group"))
        );
        assert!(peer.owner.child.is_none());
        drop(peer);
        assert_eq!(cleanup(rx).await, Err(SessionError::Cleanup));
        witness.cleaned();
    }
}

#[tokio::test]
async fn expired_approval_and_oversized_writes_send_no_bytes() {
    let (mut peer, witness) = child("empty");
    let deadline = Instant::now() + PHASE;
    peer.start(deadline).await.expect("ready");
    let rx = peer.owner.reaped.subscribe();
    assert!(matches!(
        peer.send(b"no", deadline, Some(std::time::Instant::now())),
        Err(RequestError::Expired)
    ));
    assert!(matches!(
        peer.send(
            &[0; libc::PIPE_BUF + 1],
            deadline,
            Some(deadline.into_std())
        ),
        Err(RequestError::Exchange)
    ));
    peer.finish()
        .await
        .expect("only the stop frame was received");
    cleanup(rx).await.expect("reap");
    witness.cleaned();
}
