use super::*;
use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, mpsc};
use std::time::Duration;

struct Holder(Child);

impl Holder {
    fn await_marker(&mut self, marker: &'static str) {
        let output = self.0.stdout.take().expect("pipe");
        let (tx, rx) = mpsc::channel();
        let reader = std::thread::spawn(move || {
            let mut stream = BufReader::new(output);
            for line in (&mut stream).lines().map_while(Result::ok) {
                if line.ends_with(marker) {
                    let _ = tx.send(());
                    break;
                }
            }
            stream.into_inner()
        });
        rx.recv_timeout(Duration::from_secs(10))
            .expect("child handshake");
        // Keep the pipe open for the child test harness's final summary.
        self.0.stdout = Some(reader.join().expect("reader"));
    }
}

impl Drop for Holder {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn child_reference() {
    let Some(path) = std::env::var_os("TALOS_I377_CHILD_TRANSCRIPT") else {
        return;
    };
    let transcript = Path::new(&path);
    let anchor = transcript
        .parent()
        .expect("root")
        .join(".runtime-locks/held");
    #[cfg(unix)]
    {
        use std::os::fd::AsFd;
        use std::os::unix::fs::MetadataExt;

        let fd = std::io::stdin()
            .as_fd()
            .try_clone_to_owned()
            .expect("stdin");
        let copy = File::from(fd);
        let inherited = copy.metadata().expect("inherited file");
        let expected = anchor.metadata().expect("anchor");
        assert_eq!(
            (inherited.dev(), inherited.ino()),
            (expected.dev(), expected.ino())
        );
        // Model the inherited Rust guard as well as its open file description.
        // Its Drop must never unlock the live parent's file.
        let parent = std::env::var("TALOS_I377_PARENT")
            .expect("pid")
            .parse()
            .expect("u32");
        assert_ne!(parent, std::process::id());
        let inherited_guard = || SessionRuntimeLease {
            file: copy.try_clone().expect("copy"),
            acquiring_pid: Some(parent),
            identity: anchor.clone(),
            transcript: transcript.to_owned(),
        };
        let stale = inherited_guard();
        assert!(matches!(
            stale.check_transcript(transcript),
            Err(SessionError::DurableTurn(reason)) if reason == "Session lease owner mismatch"
        ));
        assert!(matches!(
            stale.validate_transcript(),
            Err(SessionError::DurableTurn(reason)) if reason == "Session lease owner mismatch"
        ));
        drop(stale);
        assert!(inherited_guard().release().is_err());
    }
    assert!(matches!(
        File::open(anchor).expect("independent open").try_lock(),
        Err(std::fs::TryLockError::WouldBlock)
    ));
    println!("i377 ready");
    let (_tx, rx) = mpsc::channel::<()>();
    let _ = rx.recv_timeout(Duration::from_secs(30));
}

fn holder(transcript: &Path, lease: &SessionRuntimeLease) -> Holder {
    let mut child = Holder(
        Command::new(std::env::current_exe().expect("test executable"))
            .args([
                "--exact",
                "runtime_lease::release_tests::child_reference",
                "--nocapture",
            ])
            .env("TALOS_I377_CHILD_TRANSCRIPT", transcript)
            .env("TALOS_I377_PARENT", std::process::id().to_string())
            .stdin(Stdio::from(lease.file.try_clone().expect("duplicate")))
            .stdout(Stdio::piped())
            .spawn()
            .expect("child"),
    );
    child.await_marker("i377 ready");
    child
}

fn transfer(child_stays: bool) {
    let root = tempfile::tempdir().expect("temp");
    let path = root.path().join("held.tlog");
    let actor = Arc::new(SessionRuntimeLease::acquire(&path).expect("initial lease"));
    let worker = actor.clone();
    let mut child = Some(holder(&path, &actor));
    drop(actor);
    assert!(SessionRuntimeLease::acquire(&path).is_err());
    if !child_stays {
        drop(child.take());
    }
    assert!(SessionRuntimeLease::acquire(&path).is_err());
    drop(worker);
    let first = SessionRuntimeLease::acquire(&path);
    if let Some(child) = &mut child {
        assert!(child.0.try_wait().expect("status").is_none());
    }
    let successor = first.expect("final owner releases even with inherited descriptor");
    drop(child);
    assert!(SessionRuntimeLease::acquire(&path).is_err());
    drop(successor);
    SessionRuntimeLease::acquire(&path).expect("successor released");
}

#[test]
fn final_owner_releases_with_live_child_descriptor() {
    transfer(true);
}

#[test]
fn child_close_does_not_release_worker_custody() {
    transfer(false);
}

#[test]
fn failed_unlock_is_redacted_and_never_repeated_by_drop() {
    // The injected error deliberately leaves the OS lock on the open description.
    // Isolate this last-close assertion from unrelated libtest threads forking.
    const CHILD: &str = "TALOS_I377_FAULT_CHILD";
    if std::env::var_os(CHILD).is_none() {
        let mut child = Holder(
            Command::new(std::env::current_exe().expect("test executable"))
                .args([
                    "--exact",
                    "runtime_lease::release_tests::failed_unlock_is_redacted_and_never_repeated_by_drop",
                    "--format",
                    "pretty",
                    "--color",
                    "never",
                ])
                .env(CHILD, "1")
                .stdout(Stdio::piped())
                .spawn()
                .expect("isolated fault test"),
        );
        child.await_marker("failed_unlock_is_redacted_and_never_repeated_by_drop ... ok");
        assert!(child.0.wait().expect("fault child").success());
        return;
    }
    for panic in [false, true] {
        let root = tempfile::tempdir().expect("temp");
        let path = root.path().join("fault.tlog");
        let mut lease = SessionRuntimeLease::acquire(&path).expect("lease");
        let duplicate = lease.file.try_clone().expect("duplicate");
        let failure = lease.unlock_with(|_| {
            if panic {
                panic!("injected unlock panic");
            }
            Err(std::io::Error::other("private detail"))
        });
        assert!(
            matches!(failure, Err(SessionError::DurableTurn(reason)) if reason == "Session lease unlock failed")
        );
        drop(lease);
        #[cfg(unix)]
        assert!(
            SessionRuntimeLease::acquire(&path).is_err(),
            "Drop retried unlock"
        );
        drop(duplicate);
        SessionRuntimeLease::acquire(&path).expect("OS last-close recovery");
    }
}

#[test]
fn checked_release_preserves_successor_after_stale_close() {
    let root = tempfile::tempdir().expect("temp");
    let path = root.path().join("checked.tlog");
    let lease = SessionRuntimeLease::acquire(&path).expect("initial");
    let duplicate = lease.file.try_clone().expect("duplicate");
    lease.release().expect("checked release");
    let successor = SessionRuntimeLease::acquire(&path).expect("first acquisition");
    drop(duplicate);
    assert!(SessionRuntimeLease::acquire(&path).is_err());
    drop(successor);
}
