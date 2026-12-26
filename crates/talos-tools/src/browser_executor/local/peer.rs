//! One Linux process group, private pipes and a disposable helper image (ADR-160).
use super::SessionError;
use crate::process_boundary::{
    apply_browser_hardening, isolate_terminal_input, private_descriptors, signal_process_group,
};
use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::process::{Pid, WaitId, WaitIdOptions, WaitIdStatus, waitid};
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt},
    path::Path,
    process::{Child, Stdio},
    time::Duration,
};
use talos_plugin::archive::{BrowserProtocol, BrowserReply};
use tokio::{
    io::AsyncReadExt,
    process::{ChildStdin, ChildStdout, Command},
    sync::watch,
    time::{Instant, timeout, timeout_at},
};
use tokio_util::sync::CancellationToken;

pub(super) const PHASE: Duration = Duration::from_secs(3);
const REAP: Duration = Duration::from_secs(1);

fn system_image(path: &Path) -> Option<()> {
    for component in path.ancestors() {
        let metadata = fs::symlink_metadata(component).ok()?;
        if metadata.uid() != 0
            || metadata.mode() & 0o022 != 0
            || if component == path {
                !metadata.is_file() || metadata.mode() & 0o111 == 0
            } else {
                !metadata.is_dir()
            }
        {
            return None;
        }
    }
    let mut header = [0; 20];
    File::open(path).ok()?.read_exact(&mut header).ok()?;
    (&header[..7] == b"\x7fELF\x02\x01\x01" && matches!(header[16..20], [2 | 3, 0, 62, 0]))
        .then_some(())
}

pub(super) fn installation(chromium: &Path) -> Option<()> {
    if rustix::process::geteuid().is_root()
        || !matches!(
            chromium.as_os_str().to_str()?,
            "/opt/google/chrome/chrome" | "/usr/lib/chromium/chromium"
        )
    {
        return None;
    }
    system_image(chromium)?;
    system_image(Path::new("/usr/bin/bwrap"))
}

// Linux preserves an ignored SIGCHLD across exec. Check it without changing
// the process-wide disposition. Embedders must also exclude SA_NOCLDWAIT
// and competing waiters, neither of which is reported by SigIgn.
fn retains_children(status: &str) -> bool {
    status
        .lines()
        .find_map(|line| line.strip_prefix("SigIgn:"))
        .and_then(|mask| u64::from_str_radix(mask.trim(), 16).ok())
        .is_some_and(|ignored| ignored & (1u64 << (libc::SIGCHLD - 1)) == 0)
}

// Own staging before the first write and the child before any pipe registration.
// Tokio 1.53.1 Command::spawn builds its async handles after the OS spawn.
struct Owner {
    child: Option<Child>,
    ownership_lost: bool,
    directory: Option<tempfile::TempDir>,
    reaped: watch::Sender<Option<bool>>,
    worker: std::sync::mpsc::SyncSender<Cleanup>,
}

impl Owner {
    fn new(reaped: watch::Sender<Option<bool>>) -> Result<Self, SessionError> {
        // Reserve the reaper before acquiring any private files or child. Starting
        // a Tokio blocking task from Drop can panic when no worker can be created.
        let (worker, queue) = std::sync::mpsc::sync_channel::<Cleanup>(1);
        let receipt = reaped.clone();
        std::thread::Builder::new()
            .name("browser-reaper".into())
            .spawn(move || {
                if let Ok(job) = queue.recv() {
                    receipt.send_replace(Some(job.finish()));
                }
            })
            .map_err(|_| {
                // No staging directory or child exists at this point.
                reaped.send_replace(Some(true));
                SessionError::Startup
            })?;
        Ok(Self {
            child: None,
            ownership_lost: false,
            directory: None,
            reaped,
            worker,
        })
    }

    fn observe(&mut self) -> rustix::io::Result<Option<WaitIdStatus>> {
        let child = self.child.as_ref().ok_or(rustix::io::Errno::CHILD)?;
        let id = Pid::from_child(child);
        let flags = WaitIdOptions::EXITED | WaitIdOptions::NOWAIT | WaitIdOptions::NOHANG;
        rustix::io::retry_on_intr(|| waitid(WaitId::Pid(id), flags)).inspect_err(|_| {
            // ECHILD or any unconfirmed identity permanently disarms both
            // signalling and reaping, including the Drop path.
            self.ownership_lost = true;
            self.child.take();
        })
    }

    fn reap_success(&mut self) -> Option<()> {
        // Transfer the leader out before the sole reaping call. Even when
        // the wait fails, Drop must never try a numeric signal afterwards.
        let mut child = self.child.take()?;
        self.ownership_lost = true;
        let status = child.try_wait().ok()??;
        self.ownership_lost = false;
        status.success().then_some(())
    }

    fn terminate_with(&mut self, signal: impl FnOnce(i32) -> bool) -> bool {
        if self.child.is_none() {
            return !self.ownership_lost;
        }
        if self.observe().is_err() {
            return false;
        }
        // The session leader belongs to this group. Keep it unreaped until
        // the final group signal, then pass it only to the cleanup worker.
        self.child
            .as_ref()
            .is_some_and(|leader| signal(Pid::from_child(leader).as_raw_pid()))
    }

    fn register(mut self, wire: BrowserProtocol) -> Result<Peer, SessionError> {
        use SessionError::Startup;
        let child = self.child.as_mut().ok_or(Startup)?;
        let input =
            ChildStdin::from_std(child.stdin.take().ok_or(Startup)?).map_err(|_| Startup)?;
        let output =
            ChildStdout::from_std(child.stdout.take().ok_or(Startup)?).map_err(|_| Startup)?;
        Ok(Peer {
            owner: self,
            wire,
            input: Some(input),
            output,
        })
    }
}

pub(super) enum RequestError {
    Expired,
    Exchange,
}

pub(super) struct Peer {
    owner: Owner,
    input: Option<ChildStdin>,
    output: ChildStdout,
    wire: BrowserProtocol,
}

impl Peer {
    pub(super) async fn launch(
        image: Vec<u8>,
        chromium: std::path::PathBuf,
        reaped: watch::Sender<Option<bool>>,
        cancel: CancellationToken,
        deadline: Instant,
    ) -> Result<Self, SessionError> {
        reaped.send_replace(None);
        tokio::task::spawn_blocking(move || {
            use SessionError::Startup;
            let mut owner = Owner::new(reaped)?;
            if cancel.is_cancelled() || Instant::now() >= deadline {
                return Err(Startup);
            }
            if !fs::read_to_string("/proc/self/status")
                .is_ok_and(|status| retains_children(&status))
            {
                return Err(SessionError::ChildOwnership);
            }
            let wire = BrowserProtocol::new(uuid::Uuid::new_v4().simple().to_string())
                .map_err(|_| Startup)?;
            let root = fs::symlink_metadata("/tmp").map_err(|_| Startup)?;
            if !root.is_dir()
                || root.uid() != 0
                || (root.mode() & 0o022 != 0 && root.mode() & 0o1000 == 0)
            {
                return Err(Startup);
            }
            let directory = owner.directory.insert(
                tempfile::Builder::new()
                    .prefix("talos-browser-")
                    .permissions(fs::Permissions::from_mode(0o700))
                    .tempdir_in("/tmp")
                    .map_err(|_| Startup)?,
            );
            let program = directory.path().join("helper");
            {
                let mut file = OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .mode(0o700)
                    .open(&program)
                    .map_err(|_| Startup)?;
                file.write_all(&image)
                    .and_then(|()| file.sync_all())
                    .map_err(|_| Startup)?;
            }
            let mut command = Command::new(&program);
            command
                .env_clear()
                .env("HOME", directory.path())
                .env("TMPDIR", directory.path())
                .current_dir(directory.path())
                .arg("--fixture")
                .arg("--chromium")
                .arg(chromium)
                .stdout(Stdio::piped())
                .stderr(Stdio::null());
            isolate_terminal_input(&mut command, true);
            apply_browser_hardening(&mut command);
            private_descriptors().map_err(|_| SessionError::Descriptors)?;
            if cancel.is_cancelled() || Instant::now() >= deadline {
                return Err(Startup);
            }
            owner.child = Some(command.as_std_mut().spawn().map_err(|_| Startup)?);
            fs::remove_file(program).map_err(|_| Startup)?;
            owner.register(wire)
        })
        .await
        .map_err(|_| SessionError::Startup)?
    }

    // No unsolicited bytes or EOF while idle. Checking the write end also
    // detects a peer which abandoned only its input during human approval.
    pub(super) fn idle(&self) -> bool {
        let Some(input) = &self.input else {
            return false;
        };
        let output = &self.output;
        let mut pipes = [
            PollFd::new(input, PollFlags::empty()),
            PollFd::new(output, PollFlags::IN),
        ];
        matches!(poll(&mut pipes, Some(&Timespec::default())), Ok(0))
    }

    pub(super) async fn disconnected(&self) {
        // A read on stdout alone misses an input-only disconnect. Poll both
        // directions during approval, then synchronously again at dispatch.
        while self.idle() {
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    }

    fn send(
        &self,
        frame: &[u8],
        deadline: Instant,
        approval: Option<std::time::Instant>,
    ) -> Result<(), RequestError> {
        // All five fixed requests, hello and stop fit one atomic write on a
        // Linux pipe. ChildStdin::from_std sets O_NONBLOCK. Never queue or
        // retry a write after the final identity and approval checks.
        if frame.len() > libc::PIPE_BUF || !self.idle() {
            return Err(RequestError::Exchange);
        }
        let input = self.input.as_ref().ok_or(RequestError::Exchange)?;
        if approval.is_some_and(|expires| std::time::Instant::now() >= expires) {
            return Err(RequestError::Expired);
        }
        if Instant::now() >= deadline || rustix::io::write(input, frame) != Ok(frame.len()) {
            return Err(RequestError::Exchange);
        }
        Ok(())
    }

    async fn receive(&mut self, deadline: Instant) -> Option<Vec<u8>> {
        let output = &mut self.output;
        let limit = self.wire.limit();
        timeout_at(deadline, async {
            let size = output.read_u32().await.ok()? as usize;
            if !(1..=limit).contains(&size) {
                return None;
            }
            let mut bytes = vec![0; 4 + size];
            bytes[..4].copy_from_slice(&(size as u32).to_be_bytes());
            output.read_exact(&mut bytes[4..]).await.ok()?;
            (Instant::now() < deadline).then_some(bytes)
        })
        .await
        .ok()?
    }

    pub(super) async fn start(&mut self, deadline: Instant) -> Option<()> {
        let hello = self.wire.hello().ok()?;
        self.send(&hello, deadline, None).ok()?;
        let data = self.receive(deadline).await?;
        self.wire.ready(&data).ok()?;
        (self.idle() && Instant::now() < deadline).then_some(())
    }

    pub(super) async fn request(
        &mut self,
        payload: &str,
        deadline: Instant,
        approval: std::time::Instant,
    ) -> Result<BrowserReply, RequestError> {
        use RequestError::Exchange;
        let remaining = deadline
            .saturating_duration_since(Instant::now())
            .as_millis();
        let frame = self
            .wire
            .request(payload, u32::try_from(remaining).map_err(|_| Exchange)?)
            .map_err(|_| Exchange)?;
        self.send(&frame, deadline, Some(approval))?;
        let data = self.receive(deadline).await.ok_or(Exchange)?;
        let reply = self.wire.reply(&data).map_err(|_| Exchange)?;
        // Terminal errors may coincide with EOF. Never accept an extra frame.
        let out = &self.output;
        let mut pipe = [PollFd::new(out, PollFlags::IN)];
        poll(&mut pipe, Some(&Timespec::default())).map_err(|_| Exchange)?;
        let events = pipe[0].revents();
        (events.is_empty() || (events == PollFlags::HUP && matches!(reply, BrowserReply::Error(_))))
            .then_some(reply)
            .ok_or(Exchange)
    }

    pub(super) async fn finish(mut self) -> Option<()> {
        let deadline = Instant::now() + PHASE;
        timeout_at(deadline, async {
            let stop = self.wire.stop().ok()?;
            self.send(&stop, deadline, None).ok()?;
            let data = self.receive(deadline).await?;
            self.wire.stopped(&data).ok()?;
            self.input.take();
            if self.output.read(&mut [0]).await.ok()? != 0 {
                return None;
            }
            loop {
                if let Some(status) = self.owner.observe().ok()? {
                    if status.exit_status() != Some(0) || Instant::now() >= deadline {
                        return None;
                    }
                    break;
                }
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
            self.owner.reap_success()
        })
        .await
        .ok()?
    }
}

impl Drop for Owner {
    fn drop(&mut self) {
        let signalled = self.terminate_with(|id| signal_process_group(id, libc::SIGKILL).is_ok());
        // Exactly one send to a reserved slot, including on registration errors.
        // No task allocation, blocking wait or directory traversal during Drop.
        let job = Cleanup {
            child: self.child.take(),
            directory: self.directory.take(),
            signalled,
        };
        use std::sync::mpsc::TrySendError::{Disconnected, Full};
        if let Err(Disconnected(job) | Full(job)) = self.worker.try_send(job) {
            self.reaped.send_replace(Some(false));
            // Leave an unconfirmed directory for operator reconciliation.
            if let Some(dir) = job.directory {
                let _ = dir.keep();
            }
        }
    }
}

struct Cleanup {
    child: Option<Child>,
    directory: Option<tempfile::TempDir>,
    signalled: bool,
}

impl Cleanup {
    fn finish(self) -> bool {
        let exited = self.child.is_none_or(|mut child| {
            let deadline = std::time::Instant::now() + REAP;
            loop {
                match child.try_wait() {
                    Ok(Some(_)) => return true,
                    Ok(None) if std::time::Instant::now() < deadline => {
                        std::thread::sleep(Duration::from_millis(5));
                    }
                    _ => return false,
                }
            }
        });
        let clean = self.directory.is_none_or(|dir| dir.close().is_ok());
        self.signalled && exited && clean
    }
}

pub(super) async fn cleanup(mut reaped: watch::Receiver<Option<bool>>) -> Result<(), SessionError> {
    let waited = super::contained(async {
        matches!(timeout(PHASE, reaped.wait_for(Option::is_some)).await, Ok(Ok(state)) if *state == Some(true))
    });
    if waited.await == Some(true) {
        Ok(())
    } else {
        Err(SessionError::Cleanup)
    }
}

#[cfg(test)]
mod tests;
