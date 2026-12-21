//! Unix integration fixture. The child retains the same open file description
//! on stdin. A separate socket reports readiness without touching the file.
use super::*;
use std::os::fd::{AsFd, OwnedFd};
use std::os::unix::{fs::MetadataExt, net::UnixStream};
use std::process::{Child, Command, Stdio};
use std::time::Duration;

const PARENT: &str = "TALOS_I404_PARENT";

fn identity(meta: Metadata) -> String {
    format!("{}:{}\n", meta.dev(), meta.ino())
}

#[test]
fn passive_child() {
    let Ok(pid) = std::env::var(PARENT) else {
        return;
    };
    let parent = pid.parse::<u32>().expect("parent PID");
    assert_ne!(parent, std::process::id());
    let stdin = || {
        File::from(
            std::io::stdin()
                .as_fd()
                .try_clone_to_owned()
                .expect("stdin"),
        )
    };
    let copy = stdin();
    let ready = identity(copy.metadata().expect("inherited file"));
    // Model a guard copied before exec. Its drop must leave the parent locked.
    let mut inherited = StoreLock::held(copy);
    inherited.owner = parent;
    drop(inherited);
    let mut control = child_control();
    control.write_all(ready.as_bytes()).expect("ready");
    // Check identity again after the parent's independent acquisition.
    if matches!(control.read(&mut [0]), Ok(1)) {
        let retained = identity(stdin().metadata().expect("still inherited"));
        control.write_all(retained.as_bytes()).expect("still held");
    }
}

struct Holder(Child);

impl Drop for Holder {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn in_child(test: &str, input: Stdio) -> (Holder, UnixStream) {
    let (control, peer) = UnixStream::pair().expect("control");
    control
        .set_read_timeout(Some(Duration::from_secs(10)))
        .expect("watchdog");
    let child = Holder(
        Command::new(std::env::current_exe().expect("test executable"))
            .args(["--exact", test])
            .env_clear()
            .env(PARENT, std::process::id().to_string())
            .stdin(input)
            .stdout(Stdio::null())
            .stderr(OwnedFd::from(peer))
            .spawn()
            .expect("child"),
    );
    (child, control)
}

fn child_control() -> UnixStream {
    let control = UnixStream::from(
        std::io::stderr()
            .as_fd()
            .try_clone_to_owned()
            .expect("socket"),
    );
    control
        .set_read_timeout(Some(Duration::from_secs(60)))
        .expect("watchdog");
    control
}

pub(in crate::signed) fn with_passive_copy<T>(
    path: &Path,
    owner: StoreLock,
    check: impl FnOnce() -> T,
) -> T {
    let expected = identity(path.metadata().expect("anchor"));
    let (mut child, mut control) = in_child(
        "signed::local::lock_tests::passive_child",
        Stdio::from(owner._file.try_clone().expect("passive copy")),
    );
    let mut actual = vec![0; expected.len()];
    control.read_exact(&mut actual).expect("child readiness");
    assert_eq!(actual, expected.as_bytes());
    assert!(matches!(exclusive_lock(path), Err(Error::Busy)));
    drop(owner);
    let result = check();
    assert!(child.0.try_wait().expect("child status").is_none());
    control.write_all(&[1]).expect("child still live");
    control.read_exact(&mut actual).expect("child response");
    assert_eq!(actual, expected.as_bytes());
    assert_eq!(
        identity(path.metadata().expect("permanent anchor")),
        expected
    );
    result
}

#[test]
fn independent_owners_keep_excluding_competitors() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().join("store");
    let path = root.join("id/install.lock");
    let first = first_lock(&root, "id")?;
    assert!(matches!(shared_lock(&path), Err(Error::Busy)));
    assert!(matches!(lock(&root, "id"), Err(Error::Busy)));
    let writer = with_passive_copy(&path, first, || lock(&root, "id"))?;
    assert!(matches!(shared_lock(&path), Err(Error::Busy)));
    let reader = with_passive_copy(&path, writer, || shared_lock(&path))?;
    let other = shared_lock(&path)?;
    drop(reader);
    assert!(matches!(exclusive_lock(&path), Err(Error::Busy)));
    drop(other);
    drop(exclusive_lock(&path)?);
    Ok(())
}

#[test]
fn failed_unlock_is_attempted_once_and_cannot_undo_a_commit() -> Result<()> {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static CALLS: AtomicUsize = AtomicUsize::new(0);

    // Run this last-close check in a fresh process so parallel tests cannot
    // fork and accidentally retain a descriptor during the injected failure.
    if std::env::var_os(PARENT).is_none() {
        let (_child, mut control) = in_child(
            "signed::local::lock_tests::failed_unlock_is_attempted_once_and_cannot_undo_a_commit",
            Stdio::null(),
        );
        let mut done = [0; 2];
        control.read_exact(&mut done)?;
        assert_eq!(&done, b"ok");
        return Ok(());
    }
    for panic in [false, true] {
        let tmp = tempfile::tempdir()?;
        let root = tmp.path().join("store");
        let path = root.join("id/install.lock");
        let mut writer = lock(&root, "id")?;
        let copy = writer._file.try_clone()?;
        let committed = root.join("id/committed");
        CALLS.store(0, Ordering::SeqCst);
        writer.unlock = if panic {
            |_| {
                CALLS.fetch_add(1, Ordering::SeqCst);
                panic!("injected unlock failure")
            }
        } else {
            |_| {
                CALLS.fetch_add(1, Ordering::SeqCst);
                Err(std::io::Error::other("injected unlock failure"))
            }
        };
        fs::write(&committed, b"done")?;
        drop(writer);
        assert_eq!(CALLS.load(Ordering::SeqCst), 1);
        assert_eq!(fs::read(&committed)?, b"done");
        // No implicit retry. Only closing the final descriptor frees the lock.
        assert!(matches!(exclusive_lock(&path), Err(Error::Busy)));
        drop(copy);
        drop(exclusive_lock(&path)?);
    }
    child_control().write_all(b"ok")?;
    Ok(())
}
