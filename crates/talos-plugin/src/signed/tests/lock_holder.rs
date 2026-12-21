//! Verify that a genuine binding in another process protects the retained version.
use super::*;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

// Reap the test process on early errors too, including failed handshakes.
struct Holder(Child);

impl Drop for Holder {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn uninstall_waits_for_no_one_and_process_exit_releases_the_old_version() -> Test {
    const ROOT: &str = "TALOS_I375_LEASE_STORE";
    const TIMEOUT: Duration = Duration::from_secs(90);
    let limits = ResolutionLimits::default();
    if let Some(path) = std::env::var_os(ROOT) {
        // Release the lease even if the implementation regresses to a blocking lock.
        std::thread::spawn(|| {
            std::thread::sleep(TIMEOUT);
            std::process::exit(28);
        });
        let root = PathBuf::from(path);
        let choice =
            session::preview(&root, Language::Rust, limits, || false)?.approval_digest()?;
        let owners = session::bind(
            &root,
            &[(Language::Rust, &choice)],
            &[],
            Default::default(),
            limits,
            || false,
        )?;
        assert_eq!(dispatch(&owners[0].context()).as_deref(), Some(V1));
        fs::write(root.with_file_name("lease-ready"), b"")?;
        let mut input = String::new();
        std::io::stdin().read_line(&mut input)?;
        assert_eq!(dispatch(&owners[0].context()).as_deref(), Some(V1));
        // No Rust destructors. The OS closes the child's lease.
        std::process::exit(26);
    }

    let repo = installed()?;
    let mut child = Holder(Command::new(std::env::current_exe()?)
        .args(["--exact", "signed::tests::download_tests::session_tests::lock_holder::uninstall_waits_for_no_one_and_process_exit_releases_the_old_version", "--nocapture"])
        .env(ROOT, &repo.root)
        .stdin(Stdio::piped()).spawn()?);
    let deadline = Instant::now() + TIMEOUT;
    while !repo.root.with_file_name("lease-ready").exists() {
        assert!(child.0.try_wait()?.is_none(), "lease holder exited early");
        assert!(Instant::now() < deadline, "lease holder never became ready");
        std::thread::sleep(Duration::from_millis(10));
    }
    repo.install_online(V2)?;
    let token = uninstall::preview(&repo.root, RUST_ID, limits, || false)?.approval_digest()?;
    let apply = || uninstall::apply(&repo.root, RUST_ID, &token, limits, || false);
    let busy = apply();
    drop(child.0.stdin.take());
    let status = loop {
        if let Some(status) = child.0.try_wait()? {
            break status;
        }
        assert!(Instant::now() < deadline, "lease holder failed to exit");
        std::thread::sleep(Duration::from_millis(10));
    };
    assert_eq!(status.code(), Some(26));
    assert!(matches!(busy, Err(Error::Busy)), "{busy:?}");
    assert!(!repo.root.join("discovery.json").exists());
    // A retained clone of a retired provider still protects the current version.
    let binding = bind(&repo, &review(&repo)?)?;
    let retained = binding.context();
    drop(binding);
    assert!(dispatch(&retained).is_none());
    assert!(matches!(apply(), Err(Error::Busy)));
    drop(retained);
    apply()?;
    assert!(review(&repo).is_err());
    Ok(())
}
