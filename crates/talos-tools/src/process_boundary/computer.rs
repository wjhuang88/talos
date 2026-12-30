//! A Computer peer uses the same suspended launch, inherited handle allowlist,
//! Job and cleanup proof as other owned Windows processes (ADR-068, ADR-158).
use super::{
    WindowsJobControl, WindowsLaunchCommand, create_windows_job_tracked, windows_environment,
};
use std::{
    ffi::OsString,
    io,
    os::windows::{
        ffi::OsStringExt,
        io::{AsRawHandle, FromRawHandle, OwnedHandle},
        process::ExitStatusExt,
    },
    path::Path,
    process::ExitStatus,
    time::Duration,
};
use windows_sys::Win32::{
    Foundation::{WAIT_OBJECT_0, WAIT_TIMEOUT},
    System::{
        SystemInformation::GetSystemWindowsDirectoryW,
        Threading::{GetExitCodeProcess, WaitForSingleObject},
    },
};

pub(crate) struct Child {
    job: WindowsJobControl,
    process: OwnedHandle,
    pub(crate) stdin: Option<tokio::fs::File>,
    pub(crate) stdout: Option<tokio::fs::File>,
}

fn environment() -> Result<Vec<u16>, String> {
    // Never inherit a workspace, loader, user profile or ambient variable.
    let mut buffer = vec![0u16; 32_768];
    // SAFETY: exclusive buffer, capacity expressed in UTF-16 code units.
    let size = unsafe { GetSystemWindowsDirectoryW(buffer.as_mut_ptr(), buffer.len() as u32) };
    if size == 0 || size as usize >= buffer.len() {
        return Err("Windows directory unavailable".into());
    }
    let root = OsString::from_wide(&buffer[..size as usize]);
    windows_environment::snapshot([("SystemRoot".into(), root.clone()), ("WINDIR".into(), root)])
}

impl Child {
    pub(crate) fn launch(
        program: &Path,
        cwd: &Path,
        pid: u32,
        actions: bool,
        exited: &mut bool,
        allowed: impl Fn() -> bool,
    ) -> Result<Self, String> {
        let command = WindowsLaunchCommand::new(
            program,
            program.as_os_str(),
            &[
                if actions { "--actions" } else { "--session" }.into(),
                pid.to_string().into(),
            ],
            cwd,
            environment()?,
            true,
        )?;
        let handles = create_windows_job_tracked(
            command,
            Some(exited),
            || {
                allowed()
                    .then_some(())
                    .ok_or_else(|| "Computer selection expired".to_string())
            },
            #[cfg(test)]
            super::WindowsLaunchTestHooks::default(),
        )?;
        let job = WindowsJobControl { job: handles.job };
        // SAFETY: successful launch transfers each raw handle exactly once.
        let process = unsafe { OwnedHandle::from_raw_handle(handles.process) };
        // Peer diagnostics are never forwarded to the terminal or model.
        drop(handles.stderr);
        Ok(Self {
            job,
            process,
            stdin: handles.stdin,
            stdout: Some(handles.stdout),
        })
    }

    pub(crate) fn start_kill(&self) -> Result<(), String> {
        self.job.request_termination()
    }

    // The caller bounds this wait. Dropping the last Job owner remains the
    // final kill-on-close fallback, never evidence of successful shutdown.
    pub(crate) async fn wait(&mut self) -> io::Result<ExitStatus> {
        loop {
            // SAFETY: hold the process handle until both the nonblocking wait
            // and the exit-code query complete. No raw pointer crosses an await.
            match unsafe { WaitForSingleObject(self.process.as_raw_handle(), 0) } {
                WAIT_OBJECT_0 => {
                    let mut code = 0;
                    // SAFETY: this unique output receives a DWORD on success.
                    if unsafe { GetExitCodeProcess(self.process.as_raw_handle(), &mut code) } == 0 {
                        return Err(io::Error::last_os_error());
                    }
                    if self.job.active_processes().map_err(io::Error::other)? == 0 {
                        return Ok(ExitStatus::from_raw(code));
                    }
                }
                WAIT_TIMEOUT => {}
                _ => return Err(io::Error::last_os_error()),
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    }
}

#[cfg(test)]
#[test]
fn refusing_a_created_peer_confirms_exit_before_the_image_is_removed() {
    for refuse in [3, 4] {
        let directory = tempfile::tempdir().expect("fixture");
        let image = directory.path().join("helper.exe");
        std::fs::copy(std::env::current_exe().expect("test binary"), &image).expect("stage");
        let calls = std::cell::Cell::new(0);
        let mut exited = false;
        let result = Child::launch(
            &image,
            directory.path(),
            std::process::id(),
            false,
            &mut exited,
            || {
                calls.set(calls.get() + 1);
                calls.get() != refuse
            },
        );
        assert_eq!(calls.get(), refuse);
        assert!(matches!(result, Err(message) if message == "Computer selection expired"));
        assert!(exited, "must wait for the suspended process to exit");
        directory.close().expect("image released");
    }
}
