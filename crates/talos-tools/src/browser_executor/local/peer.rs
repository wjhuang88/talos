//! One Linux process group, private pipes and a disposable helper image (ADR-160).
use super::SessionError;
use crate::process_boundary::{
    apply_browser_hardening, isolate_terminal_input, private_descriptors, signal_process_group,
};
use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::process::{Pid, WaitId, WaitIdOptions, waitid};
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
    io::{AsyncReadExt, AsyncWriteExt},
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

// Own staging before the first write and the child before any pipe registration.
// Tokio 1.53.1 Command::spawn builds its async handles after the OS spawn.
struct Owner {
    child: Option<Child>,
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
            directory: None,
            reaped,
            worker,
        })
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

    async fn exchange(&mut self, frame: &[u8], deadline: Instant) -> Option<Vec<u8>> {
        if !self.idle() || Instant::now() >= deadline {
            return None;
        }
        let input = self.input.as_mut()?;
        let output = &mut self.output;
        let limit = self.wire.limit();
        timeout_at(deadline, async {
            input.write_all(frame).await.ok()?;
            input.flush().await.ok()?;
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
        let data = self.exchange(&hello, deadline).await?;
        self.wire.ready(&data).ok()?;
        (self.idle() && Instant::now() < deadline).then_some(())
    }

    pub(super) async fn request(
        &mut self,
        payload: &str,
        deadline: Instant,
    ) -> Option<BrowserReply> {
        let remaining = deadline
            .saturating_duration_since(Instant::now())
            .as_millis();
        let frame = self
            .wire
            .request(payload, u32::try_from(remaining).ok()?)
            .ok()?;
        let data = self.exchange(&frame, deadline).await?;
        let reply = self.wire.reply(&data).ok()?;
        // Terminal errors may coincide with EOF. Never accept an extra frame.
        let out = &self.output;
        let mut pipe = [PollFd::new(out, PollFlags::IN)];
        poll(&mut pipe, Some(&Timespec::default())).ok()?;
        let events = pipe[0].revents();
        (events.is_empty() || (events == PollFlags::HUP && matches!(reply, BrowserReply::Error(_))))
            .then_some(reply)
    }

    pub(super) async fn finish(mut self) -> Option<()> {
        let deadline = Instant::now() + PHASE;
        timeout_at(deadline, async {
            let stop = self.wire.stop().ok()?;
            let data = self.exchange(&stop, deadline).await?;
            self.wire.stopped(&data).ok()?;
            self.input.take();
            if self.output.read(&mut [0]).await.ok()? != 0 {
                return None;
            }
            // Observe exit without reaping. Any failure must still be able to
            // terminate the owned group while the leader pins its numeric PID.
            let child = self.owner.child.as_mut()?;
            let pid = Pid::from_child(child);
            loop {
                let flags = WaitIdOptions::EXITED | WaitIdOptions::NOWAIT | WaitIdOptions::NOHANG;
                if let Some(status) = waitid(WaitId::Pid(pid), flags).ok()? {
                    if status.exit_status() != Some(0) || Instant::now() >= deadline {
                        return None;
                    }
                    break;
                }
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
            let status = child.try_wait().ok()??;
            self.owner.child.take();
            status.success().then_some(())
        })
        .await
        .ok()?
    }
}

impl Drop for Owner {
    fn drop(&mut self) {
        let mut child = self.child.take();
        let mut signalled = true;
        if let Some(leader) = &mut child {
            let id = Pid::from_child(leader);
            signalled = signal_process_group(id.as_raw_pid(), libc::SIGKILL).is_ok();
            let _ = leader.kill();
        }
        // Exactly one send to a reserved slot, including on registration errors.
        // No task allocation, blocking wait or directory traversal during Drop.
        let job = Cleanup {
            child,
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
