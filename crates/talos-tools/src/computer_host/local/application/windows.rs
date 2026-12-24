//! Hold the selected process throughout review. A process name or PID by
//! itself cannot identify a particular application instance.
use super::{super::token::User, LocalApplication};
use std::{
    ffi::OsString,
    os::windows::{
        ffi::OsStringExt,
        io::{AsRawHandle, FromRawHandle, OwnedHandle},
    },
    path::PathBuf,
    ptr,
};
use windows_sys::Win32::{
    Foundation::{FILETIME, WAIT_TIMEOUT},
    System::{
        ProcessStatus::K32EnumProcesses,
        RemoteDesktop::{
            WTS_CURRENT_SERVER_HANDLE, WTS_SESSIONSTATE_UNLOCK, WTSActive, WTSFreeMemory,
            WTSINFOEX_LEVEL1_W, WTSINFOEXW, WTSQuerySessionInformationW, WTSSessionInfoEx,
        },
        Threading::{
            GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE,
            QueryFullProcessImageNameW, WaitForSingleObject,
        },
    },
};

pub(super) struct Identity {
    process: OwnedHandle,
    started: u64,
    user: User,
}

pub(super) fn pids() -> Option<Vec<u32>> {
    let mut ids = vec![0u32; super::MAX_PIDS];
    let capacity = size_of_val(ids.as_slice()) as u32;
    let mut bytes = 0;
    // SAFETY: aligned DWORD array with a byte count and exclusive length output.
    if unsafe { K32EnumProcesses(ids.as_mut_ptr(), capacity, &mut bytes) } == 0
        || bytes > capacity
        || !bytes.is_multiple_of(4)
    {
        return None;
    }
    ids.truncate(bytes as usize / 4);
    Some(ids)
}

fn started(process: &OwnedHandle) -> Option<u64> {
    let [mut creation, mut exit, mut kernel, mut user] = [FILETIME::default(); 4];
    // SAFETY: query-only process handle, distinct writable FILETIME outputs.
    if unsafe {
        GetProcessTimes(
            process.as_raw_handle(),
            &mut creation,
            &mut exit,
            &mut kernel,
            &mut user,
        )
    } == 0
    {
        return None;
    }
    Some((u64::from(creation.dwHighDateTime) << 32) | u64::from(creation.dwLowDateTime))
}

fn executable(process: &OwnedHandle) -> Option<PathBuf> {
    let mut path = vec![0u16; 32_768];
    let mut length = path.len() as u32;
    // SAFETY: process is borrowed, the exclusive buffer length is in wide
    // characters. The returned length excludes the terminator.
    if unsafe {
        QueryFullProcessImageNameW(process.as_raw_handle(), 0, path.as_mut_ptr(), &mut length)
    } == 0
        || length as usize >= path.len()
    {
        return None;
    }
    let path = PathBuf::from(OsString::from_wide(&path[..length as usize]));
    path.is_absolute().then_some(path)
}

fn unlocked(info: &WTSINFOEX_LEVEL1_W, session: u32) -> bool {
    session != 0
        && info.SessionId == session
        && info.SessionState == WTSActive
        && info.SessionFlags == WTS_SESSIONSTATE_UNLOCK as i32
}

fn active(session: u32) -> bool {
    let mut buffer = ptr::null_mut();
    let mut bytes = 0;
    // SAFETY: WTS allocates the typed output. Check length and level before
    // reading the union and release the allocation on every successful query.
    unsafe {
        if WTSQuerySessionInformationW(
            WTS_CURRENT_SERVER_HANDLE,
            session,
            WTSSessionInfoEx,
            &mut buffer,
            &mut bytes,
        ) == 0
            || buffer.is_null()
        {
            return false;
        }
        let info = buffer.cast::<WTSINFOEXW>();
        let ok = bytes as usize >= size_of::<WTSINFOEXW>()
            && info.is_aligned()
            && (*info).Level == 1
            && unlocked(&(*info).Data.WTSInfoExLevel1, session);
        WTSFreeMemory(buffer.cast());
        ok
    }
}

pub(super) fn inspect(pid: u32) -> Option<LocalApplication> {
    // SAFETY: the non-inheritable handle is either null or transferred once.
    let process = unsafe {
        let raw = OpenProcess(
            PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE,
            0,
            pid,
        );
        if raw.is_null() {
            return None;
        }
        OwnedHandle::from_raw_handle(raw)
    };
    let user = User::process(&process)?;
    if user != User::current()? {
        return None;
    }
    Some(LocalApplication {
        pid,
        executable: executable(&process)?,
        identity: Identity {
            started: started(&process)?,
            process,
            user,
        },
    })
}

pub(super) fn live(app: &LocalApplication) -> bool {
    let Identity {
        process,
        started: created,
        user,
    } = &app.identity;
    // SAFETY: nonblocking wait on the retained, synchronizable process handle.
    let running = || unsafe { WaitForSingleObject(process.as_raw_handle(), 0) == WAIT_TIMEOUT };
    running()
        && User::current().as_ref() == Some(user)
        && User::process(process).as_ref() == Some(user)
        && started(process) == Some(*created)
        && executable(process).as_ref() == Some(&app.executable)
        && active(user.session)
        && running()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn service_locked_disconnected_and_foreign_sessions_are_unavailable() {
        let mut info = WTSINFOEX_LEVEL1_W {
            SessionId: 5,
            SessionState: WTSActive,
            SessionFlags: WTS_SESSIONSTATE_UNLOCK as i32,
            ..Default::default()
        };
        assert!(unlocked(&info, 5));
        assert!(!unlocked(&info, 4));
        info.SessionFlags = 0;
        assert!(!unlocked(&info, 5));
        info.SessionFlags = -1;
        assert!(!unlocked(&info, 5));
        info.SessionFlags = WTS_SESSIONSTATE_UNLOCK as i32;
        info.SessionState = windows_sys::Win32::System::RemoteDesktop::WTSDisconnected;
        assert!(!unlocked(&info, 5));
        info.SessionState = WTSActive;
        info.SessionId = 0;
        assert!(!unlocked(&info, 0));
    }
}
