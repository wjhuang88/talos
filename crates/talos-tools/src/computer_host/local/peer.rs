//! One private protocol with a Unix process group or a Windows Job.
use super::{Approval, Profile, Target};
#[cfg(windows)]
use crate::process_boundary::computer::Child;
#[cfg(unix)]
use crate::process_boundary::{
    apply_process_hardening, isolate_terminal_input, signal_process_group,
};
#[cfg(any(target_os = "macos", all(test, target_os = "linux")))]
use std::io;
#[cfg(unix)]
use std::{
    fs,
    os::unix::fs::{OpenOptionsExt, PermissionsExt},
    process::Stdio,
};
use std::{fs::OpenOptions, io::Write, sync::Arc, time::Duration};
use talos_plugin::archive::{ComputerProtocol, ComputerReply};
#[cfg(unix)]
use tokio::process::{Child, Command};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    sync::watch,
    time::{Instant, timeout},
};

const CLEANUP: Duration = Duration::from_secs(1);
type Result<T> = std::result::Result<T, ()>;

#[cfg(target_os = "macos")]
fn protect_descriptors(command: &mut Command) -> io::Result<()> {
    // Refuse a truncated snapshot. As on Linux the embedding host must not
    // introduce inheritable descriptors concurrently with launch.
    let mut fds = vec![
        libc::proc_fdinfo {
            proc_fd: -1,
            proc_fdtype: 0
        };
        16_384
    ];
    let capacity = size_of_val(fds.as_slice());
    // SAFETY: the array is aligned for proc_fdinfo and sized in bytes.
    let bytes = unsafe {
        libc::proc_pidinfo(
            std::process::id() as i32,
            libc::PROC_PIDLISTFDS,
            0,
            fds.as_mut_ptr().cast(),
            capacity as i32,
        )
    };
    if bytes <= 0
        || bytes as usize >= capacity
        || !(bytes as usize).is_multiple_of(size_of::<libc::proc_fdinfo>())
    {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    fds.truncate(bytes as usize / size_of::<libc::proc_fdinfo>());
    if fds.iter().any(|entry| entry.proc_fd < 0) {
        return Err(io::ErrorKind::InvalidData.into());
    }
    close_on_exec(
        command,
        fds.into_iter().map(|entry| entry.proc_fd).collect(),
    );
    Ok(())
}

#[cfg(any(target_os = "macos", all(test, target_os = "linux")))]
fn close_on_exec(command: &mut Command, fds: Vec<i32>) {
    // SAFETY: ADR-007 and ADR-158. Only fcntl and errno inspection occur
    // after fork. The list is already allocated. The parent is untouched.
    // XNU can drop descriptors at fork even without FD_CLOEXEC.
    unsafe {
        command.pre_exec(move || {
            for &fd in &fds {
                if fd <= 2 {
                    continue;
                }
                let flags = libc::fcntl(fd, libc::F_GETFD);
                if flags == -1 {
                    let error = io::Error::last_os_error();
                    if error.raw_os_error() == Some(libc::EBADF) {
                        continue;
                    }
                    return Err(error);
                }
                if flags & libc::FD_CLOEXEC == 0
                    && libc::fcntl(fd, libc::F_SETFD, flags | libc::FD_CLOEXEC) == -1
                {
                    return Err(io::Error::last_os_error());
                }
            }
            Ok(())
        });
    }
}

pub(super) struct Peer {
    child: Option<Child>,
    wire: ComputerProtocol,
    directory: Option<tempfile::TempDir>,
    profile: Arc<Profile>,
    reaped: watch::Sender<Option<bool>>,
}

impl Peer {
    // Selection provides verified bytes, never a path to an installed program.
    pub(super) fn launch(
        image: Vec<u8>,
        target: &Target,
        profile: Arc<Profile>,
        reaped: watch::Sender<Option<bool>>,
        approval: &Approval<'_>,
    ) -> std::result::Result<Self, &'static str> {
        const STAGING: &str = "Computer could not stage the private helper.";
        const SPAWN: &str = "Computer could not start the isolated helper.";
        let mut builder = tempfile::Builder::new();
        builder.prefix("run-");
        #[cfg(unix)]
        builder.permissions(fs::Permissions::from_mode(0o700));
        let directory = builder.tempdir_in(&profile.root).map_err(|_| STAGING)?;
        let program = directory.path().join(if cfg!(windows) {
            "helper.exe"
        } else {
            "helper"
        });
        {
            let mut options = OpenOptions::new();
            #[cfg(unix)]
            options.mode(0o700);
            #[cfg(windows)]
            options.read(true);
            let mut file = options
                .create_new(true)
                .write(true)
                .open(&program)
                .map_err(|_| STAGING)?;
            #[cfg(windows)]
            super::profile::check_staging(directory.path(), &file).map_err(|_| STAGING)?;
            file.write_all(&image)
                .and_then(|()| file.sync_all())
                .map_err(|_| STAGING)?;
        }
        let wire = ComputerProtocol::new(uuid::Uuid::new_v4().simple().to_string())
            .map_err(|_| STAGING)?;
        #[cfg(unix)]
        let child = {
            let mut command = Command::new(&program);
            command
                .env_clear()
                .current_dir(directory.path())
                .arg(if target.actions.is_some() {
                    "--actions"
                } else {
                    "--session"
                })
                .arg(target.app.pid.to_string())
                .kill_on_drop(true)
                .stdout(Stdio::piped())
                .stderr(Stdio::null());
            #[cfg(target_os = "linux")]
            command.env("DBUS_SESSION_BUS_ADDRESS", &target.address);
            #[cfg(target_os = "linux")]
            if let Some(actions) = &target.actions
                && actions.target.requires_visual()
            {
                let desktop = super::desktop::Desktop::current(actions.target)
                    .filter(|d| Some(d) == target.desktop.as_ref())
                    .ok_or("Computer visual session changed before launch.")?;
                command.envs(desktop.env);
            }
            isolate_terminal_input(&mut command, true);
            apply_process_hardening(&mut command);
            #[cfg(target_os = "linux")]
            crate::process_boundary::private_descriptors()
                .map_err(|_| "Computer requires private file descriptors.")?;
            if !target.app.live() {
                return Err("The selected application or session changed before startup.");
            }
            #[cfg(target_os = "macos")]
            protect_descriptors(&mut command)
                .map_err(|_| "Computer could not check descriptor inheritance.")?;
            if !approval.live() {
                return Err("Computer approval expired or was revoked before startup.");
            }
            command.spawn().map_err(|_| SPAWN)?
        };
        #[cfg(windows)]
        let child = {
            // Even a panic after process creation must not report success.
            reaped.send_replace(Some(false));
            let mut exited = true;
            match Child::launch(
                &program,
                directory.path(),
                target.app.pid,
                target.actions.is_some(),
                &mut exited,
                || target.app.live() && approval.live(),
            ) {
                Ok(child) => child,
                Err(_) => {
                    let clean = directory.close().is_ok();
                    reaped.send_replace(Some(exited && clean));
                    return Err(SPAWN);
                }
            }
        };
        let peer = Self {
            child: Some(child),
            wire,
            directory: Some(directory),
            profile,
            reaped,
        };
        peer.reaped.send_replace(None);
        // Keep the private image through process exit on macOS and Windows.
        #[cfg(all(unix, not(target_os = "macos")))]
        fs::remove_file(&program).map_err(|_| "Computer could not unlink the staged helper.")?;
        Ok(peer)
    }

    async fn exchange(&mut self, frame: &[u8]) -> Result<Vec<u8>> {
        let child = self.child.as_mut().ok_or(())?;
        let output = child.stdout.as_mut().ok_or(())?;
        let input = child.stdin.as_mut().ok_or(())?;
        input.write_all(frame).await.map_err(|_| ())?;
        input.flush().await.map_err(|_| ())?;
        let size = output.read_u32().await.map_err(|_| ())? as usize;
        if !(1..=self.wire.limit()).contains(&size) {
            return Err(());
        }
        let mut data = vec![0; size + 4];
        data[..4].copy_from_slice(&(size as u32).to_be_bytes());
        output.read_exact(&mut data[4..]).await.map_err(|_| ())?;
        Ok(data)
    }

    pub(super) async fn start(&mut self, approval: &Approval<'_>) -> Result<()> {
        let hello = self.wire.hello().map_err(|_| ())?;
        let bytes = tokio::select! {
            biased;
            ()=approval.expired()=>return Err(()),
            result=timeout(Duration::from_secs(3),self.exchange(&hello))=>result.map_err(|_|())??,
        };
        self.wire.ready(&bytes).map_err(|_| ())
    }

    pub(super) fn prepare(
        &mut self,
        payload: &str,
        approval: &Approval<'_>,
    ) -> Result<(Instant, Vec<u8>)> {
        let limit = approval
            .deadline
            .min(Instant::now() + Duration::from_secs(10));
        let millis = limit.saturating_duration_since(Instant::now()).as_millis() as u32;
        let frame = self.wire.request(payload, millis).map_err(|_| ())?;
        Ok((limit, frame))
    }

    pub(super) async fn request(
        &mut self,
        (limit, frame): (Instant, Vec<u8>),
        approval: &Approval<'_>,
    ) -> Result<ComputerReply> {
        let reply = tokio::select! {
            biased;
            ()=approval.expired()=>None,
            result=tokio::time::timeout_at(limit,self.exchange(&frame))=>result.ok(),
        };
        if let Some(Ok(data)) = reply
            && approval.live()
            && Instant::now() < limit
        {
            return self.wire.reply(&data).map_err(|_| ());
        }
        if let Ok(cancel) = self.wire.cancel(Instant::now() >= limit)
            && let Some(input) = self.child.as_mut().and_then(|child| child.stdin.as_mut())
        {
            let _ = timeout(Duration::from_millis(30), async {
                input.write_all(&cancel).await?;
                input.flush().await
            })
            .await;
        }
        Err(())
    }

    // The action profile appends exactly the validated byte count to an
    // observe result. Reuse the original exchange deadline, including I/O.
    pub(super) async fn read_png(
        &mut self,
        length: usize,
        limit: Instant,
        approval: &Approval<'_>,
    ) -> Result<Vec<u8>> {
        if !(33..=2 * 1024 * 1024).contains(&length) {
            return Err(());
        }
        let output = self
            .child
            .as_mut()
            .and_then(|child| child.stdout.as_mut())
            .ok_or(())?;
        let mut data = vec![0; length];
        tokio::select! {
            biased;
            ()=approval.expired()=>return Err(()),
            result=tokio::time::timeout_at(limit, output.read_exact(&mut data))=>result.map_err(|_|())?.map_err(|_|())?,
        };
        if !approval.live() || Instant::now() >= limit {
            return Err(());
        }
        Ok(data)
    }

    // A clean EOF alone is not a process receipt. No waits race a group signal.
    pub(super) async fn finish(mut self) -> Result<()> {
        timeout(CLEANUP, async {
            let stop = self.wire.stop().map_err(|_| ())?;
            let bytes = self.exchange(&stop).await?;
            self.wire.stopped(&bytes).map_err(|_| ())?;
            let child = self.child.as_mut().ok_or(())?;
            child.stdin.take();
            if child
                .stdout
                .as_mut()
                .ok_or(())?
                .read(&mut [0])
                .await
                .map_err(|_| ())?
                != 0
            {
                return Err(());
            }
            let status = child.wait().await.map_err(|_| ())?;
            self.child.take();
            let clean = self.directory.take().is_some_and(|dir| dir.close().is_ok());
            self.reaped.send_replace(Some(clean));
            if !clean {
                return Err(());
            }
            if status.success() { Ok(()) } else { Err(()) }
        })
        .await
        .map_err(|_| ())?
    }
}

impl Drop for Peer {
    fn drop(&mut self) {
        let Some(mut child) = self.child.take() else {
            return;
        };
        #[cfg(unix)]
        if let Some(id) = child.id().and_then(|id| i32::try_from(id).ok()) {
            let _ = signal_process_group(id, libc::SIGKILL);
        }
        let _ = child.start_kill();
        let Ok(runtime) = tokio::runtime::Handle::try_current() else {
            self.reaped.send_replace(Some(false));
            return;
        };
        let reaped = self.reaped.clone();
        let profile = self.profile.clone();
        let directory = self.directory.take();
        runtime.spawn(async move {
            let ok = matches!(timeout(CLEANUP, child.wait()).await, Ok(Ok(_)));
            drop(child);
            let clean = directory.is_some_and(|dir| dir.close().is_ok());
            reaped.send_replace(Some(ok && clean));
            drop(profile);
        });
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use tokio_util::sync::CancellationToken;

    // Child isolated by the same setsid boundary. The test harness deliberately
    // does not speak ADR-146. Suppress its banner for silent-peer tests.
    #[test]
    fn child_stalls_only_inside_the_fixture() {
        if std::env::var_os("TALOS_I411_CHILD_ONLY").is_some() {
            std::thread::sleep(Duration::from_secs(15));
        }
    }

    #[tokio::test]
    async fn helper_cannot_keep_an_extra_descriptor_open_after_exec() {
        use std::{
            io::Read,
            os::{fd::AsRawFd, unix::net::UnixStream},
        };

        let (mut reader, mut writer) = UnixStream::pair().expect("test stream");
        reader
            .set_read_timeout(Some(Duration::from_secs(2)))
            .expect("read bound");
        let fd = writer.as_raw_fd();
        assert!(fd > 2);
        let before = rustix::io::fcntl_getfd(&writer).expect("parent flags");
        let mut cmd = Command::new(std::env::current_exe().expect("test binary"));
        cmd.env_clear()
            .env("TALOS_I411_CHILD_ONLY", "1")
            .arg("child_stalls_only_inside_the_fixture")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .kill_on_drop(true);
        isolate_terminal_input(&mut cmd, true);
        apply_process_hardening(&mut cmd);
        // SAFETY: ADR-007 and ADR-158. Make only the child's copy inheritable
        // before the real hook runs. No other test can inherit the stream.
        unsafe {
            cmd.pre_exec(move || {
                if libc::fcntl(fd, libc::F_SETFD, 0) == -1 {
                    return Err(io::Error::last_os_error());
                }
                Ok(())
            });
        }
        #[cfg(target_os = "macos")]
        protect_descriptors(&mut cmd).expect("snapshot");
        #[cfg(target_os = "linux")]
        close_on_exec(&mut cmd, vec![0, 1, 2, fd, i32::MAX]);
        let mut child = cmd.spawn().expect("spawn");
        assert_eq!(rustix::io::fcntl_getfd(&writer).expect("flags"), before);
        writer
            .write_all(b"x")
            .expect("parent still owns the stream");
        drop(writer);
        let mut byte = [0];
        reader.read_exact(&mut byte).expect("parent byte");
        assert_eq!(byte, [b'x']);
        assert_eq!(reader.read(&mut byte).expect("no writer in child"), 0);
        assert!(child.try_wait().expect("check child").is_none());
        timeout(Duration::from_secs(3), child.kill())
            .await
            .expect("bounded")
            .expect("reap");
    }

    fn child(profile: Arc<Profile>) -> Peer {
        let mut cmd = Command::new(std::env::current_exe().expect("test binary"));
        cmd.env_clear()
            .env("TALOS_I411_CHILD_ONLY", "1")
            .arg("child_stalls_only_inside_the_fixture")
            .stderr(Stdio::null())
            .stdout(Stdio::piped())
            .kill_on_drop(true);
        isolate_terminal_input(&mut cmd, true);
        let child = cmd.spawn().expect("child");
        Peer {
            child: Some(child),
            wire: ComputerProtocol::new(uuid::Uuid::new_v4().simple().to_string()).expect("wire"),
            directory: Some(tempfile::tempdir().expect("temporary directory")),
            profile,
            reaped: watch::channel(None).0,
        }
    }

    #[cfg(target_os = "macos")]
    #[tokio::test]
    async fn staged_image_survives_launch_and_is_removed_after_reaping() {
        for actions in [false, true] {
            check_staged_image(actions).await;
        }
    }

    #[cfg(target_os = "macos")]
    async fn check_staged_image(actions: bool) {
        let home = tempfile::tempdir().expect("home");
        let profile = Arc::new(Profile::lock(home.path()).expect("profile"));
        let app = super::super::LocalApplication::inspect(std::process::id()).expect("self");
        let mut target = Target::select(Arc::new(app)).expect("target");
        if actions {
            use super::super::{Actions, ComputerActionScope, ComputerPackageTarget};
            target.actions = Some(Arc::new(Actions::new(
                ComputerActionScope::Act,
                ComputerPackageTarget::UnixActions,
            )));
        }
        let stop = CancellationToken::new();
        let approval = Approval {
            stop: &stop,
            cancelled: CancellationToken::new(),
            revoked: CancellationToken::new(),
            deadline: Instant::now() + Duration::from_secs(15),
        };
        let image = fs::read(std::env::current_exe().expect("test executable")).expect("image");
        let (tx, mut rx) = watch::channel(None);
        let peer = Peer::launch(image, &target, profile, tx, &approval).expect("launch");
        let run = peer.directory.as_ref().expect("staging").path().to_owned();
        assert!(run.join("helper").is_file());
        drop(peer);
        let result = timeout(Duration::from_secs(3), rx.wait_for(Option::is_some))
            .await
            .expect("bounded")
            .expect("cleanup");
        assert_eq!(*result, Some(true));
        assert!(!run.exists());
    }

    #[tokio::test]
    async fn malformed_peer_and_interrupted_handshake_are_reaped() {
        for mode in ["malformed", "revoked", "timeout", "drop", "panic"] {
            let dir = tempfile::tempdir().expect("home");
            let profile = Arc::new(Profile::lock(dir.path()).expect("lock"));
            let mut peer = child(profile.clone());
            let id = peer.child.as_ref().and_then(Child::id).expect("child PID");
            let mut reaped = peer.reaped.subscribe();
            let stop = CancellationToken::new();
            let approval = Approval {
                stop: &stop,
                cancelled: CancellationToken::new(),
                revoked: CancellationToken::new(),
                deadline: Instant::now() + Duration::from_secs(1),
            };
            let (reader, writer) = std::io::pipe().expect("pipe");
            let _original_output = if mode != "malformed" {
                let stdout = std::process::ChildStdout::from(std::os::fd::OwnedFd::from(reader));
                peer.child
                    .as_mut()
                    .expect("child")
                    .stdout
                    .replace(tokio::process::ChildStdout::from_std(stdout).expect("async pipe"))
            } else {
                None
            };
            if mode == "panic" {
                profile.begin().expect("pending before dispatch");
                let unwound = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
                    let _owner = peer;
                    panic!("fixture failure while holding the child");
                }));
                assert!(unwound.is_err());
            } else {
                match mode {
                    "revoked" => {
                        let revoke = approval.revoked.clone();
                        tokio::spawn(async move {
                            tokio::task::yield_now().await;
                            revoke.cancel();
                        });
                        assert!(peer.start(&approval).await.is_err());
                        assert!(approval.revoked.is_cancelled());
                    }
                    "drop" => {
                        assert!(
                            timeout(Duration::from_millis(20), peer.start(&approval))
                                .await
                                .is_err()
                        );
                    }
                    _ => {
                        assert!(peer.start(&approval).await.is_err());
                        if mode == "timeout" {
                            assert!(Instant::now() >= approval.deadline);
                        }
                    }
                }
                drop(peer);
            }
            let observed = timeout(Duration::from_secs(2), reaped.wait_for(Option::is_some))
                .await
                .expect("bounded")
                .expect("cleanup");
            assert_eq!(*observed, Some(true));
            #[cfg(target_os = "linux")]
            assert!(!std::path::Path::new(&format!("/proc/{id}")).exists());
            #[cfg(target_os = "macos")]
            {
                // SAFETY: signal zero only checks existence of our former child.
                assert_eq!(unsafe { libc::kill(id as i32, 0) }, -1);
                assert_eq!(io::Error::last_os_error().raw_os_error(), Some(libc::ESRCH));
            }
            assert_eq!(profile.pending().expect("check pending"), mode == "panic");
            drop(writer);
        }
    }
}
