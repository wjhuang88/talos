//! Same-user Darwin process snapshots and passive login-session checks.
//! No AX access or permission prompts. See ADR-158.
use super::LocalApplication;
use objc2_core_foundation::{CFBoolean, CFDictionary, CFNumber, CFRetained, CFString, CFType};
use std::{
    ffi::OsString,
    mem::size_of,
    os::unix::{ffi::OsStringExt, fs::MetadataExt},
    path::PathBuf,
};

#[derive(PartialEq)]
pub(super) struct Identity {
    uid: u32,
    started: (u64, u64),
}

pub(super) fn pids() -> Option<Vec<u32>> {
    let mut ids = vec![0u32; super::MAX_PIDS];
    // SAFETY: aligned, initialized pid slots, byte length within c_int.
    // Unlike proc_listpids the return value counts PIDs, not bytes.
    let count = unsafe {
        libc::proc_listallpids(ids.as_mut_ptr().cast(), size_of_val(ids.as_slice()) as i32)
    };
    if count <= 0 || count as usize > ids.len() {
        return None;
    }
    ids.truncate(count as usize);
    Some(ids)
}

fn identity(pid: u32) -> Option<Identity> {
    // SAFETY: proc_bsdinfo consists of integer fields and fixed byte arrays.
    // libproc writes at most the supplied size. Reject a short record.
    let mut info: libc::proc_bsdinfo = unsafe { std::mem::zeroed() };
    let size = size_of::<libc::proc_bsdinfo>() as i32;
    // SAFETY: the exclusive output and exact documented flavor match.
    let n = unsafe {
        libc::proc_pidinfo(
            pid as i32,
            libc::PROC_PIDTBSDINFO,
            0,
            std::ptr::from_mut(&mut info).cast(),
            size,
        )
    };
    let uid = rustix::process::geteuid().as_raw();
    if n != size
        || info.pbi_pid != pid
        || !matches!(info.pbi_status, libc::SRUN | libc::SSLEEP | libc::SSTOP)
        || uid == 0
        || info.pbi_uid != uid
        || info.pbi_ruid != uid
        || info.pbi_svuid != uid
        || info.pbi_start_tvsec == 0
        || info.pbi_start_tvusec >= 1_000_000
    {
        return None;
    }
    Some(Identity {
        uid,
        started: (info.pbi_start_tvsec, info.pbi_start_tvusec),
    })
}

fn executable(pid: u32) -> Option<PathBuf> {
    let mut path = vec![0; libc::PROC_PIDPATHINFO_MAXSIZE as usize];
    // SAFETY: the output is a live, exclusively borrowed buffer of the documented size.
    let n = unsafe { libc::proc_pidpath(pid as i32, path.as_mut_ptr().cast(), path.len() as u32) };
    if n <= 0 || n as usize >= path.len() || path[n as usize] != 0 {
        return None;
    }
    path.truncate(n as usize);
    let path = PathBuf::from(OsString::from_vec(path));
    path.is_absolute().then_some(path)
}

type Session = CFDictionary<CFString, CFType>;

fn unlocked(session: &Session, uid: u32) -> bool {
    // CGSession.h spells the first two constant values with a double S.
    let get = |key: &str| session.get(&CFString::from_str(key));
    let flag = |key| {
        get(key)?
            .downcast_ref::<CFBoolean>()
            .map(CFBoolean::as_bool)
    };
    get("kCGSSessionUserIDKey")
        .and_then(|value| value.downcast_ref::<CFNumber>()?.as_i64()) == Some(i64::from(uid))
        && flag("kCGSSessionOnConsoleKey") == Some(true)
        && flag("kCGSessionLoginDoneKey") == Some(true)
        // Supplemental OS signal. The key can be absent when unlocked.
        && get("CGSSessionScreenIsLocked").is_none_or(|value| {
            value.downcast_ref::<CFBoolean>().is_some_and(|locked| !locked.as_bool())
        })
}

fn active(uid: u32) -> bool {
    if !std::fs::metadata("/dev/console").is_ok_and(|dev| dev.uid() == uid) {
        return false;
    }
    let Some(properties) = objc2_core_graphics::CGSessionCopyCurrentDictionary() else {
        return false;
    };
    // SAFETY: CGSession returns an immutable dictionary with CFString keys
    // and CF objects. Only give the opaque collection those generics. Keep
    // ownership in CFRetained and check each value's type before use.
    let session: CFRetained<Session> = unsafe { CFRetained::cast_unchecked(properties) };
    unlocked(&session, uid)
}

pub(super) fn inspect(pid: u32) -> Option<LocalApplication> {
    Some(LocalApplication {
        pid,
        identity: identity(pid)?,
        executable: executable(pid)?,
    })
}

pub(super) fn live(app: &LocalApplication) -> bool {
    active(app.identity.uid)
        && executable(app.pid).as_ref() == Some(&app.executable)
        && identity(app.pid).as_ref() == Some(&app.identity)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn console_login_user_and_lock_must_agree() {
        let keys = [
            "kCGSSessionUserIDKey",
            "kCGSSessionOnConsoleKey",
            "kCGSessionLoginDoneKey",
            "CGSSessionScreenIsLocked",
        ]
        .map(CFString::from_str);
        let keys = keys.each_ref().map(|s| &**s);
        let uid = CFNumber::new_i32(501);
        let yes = CFBoolean::new(true);
        let no = CFBoolean::new(false);
        let values: [&CFType; 4] = [&uid, yes, yes, no];
        let valid = Session::from_slices(&keys, &values);
        assert!(unlocked(&valid, 501));
        assert!(!unlocked(&valid, 502));
        assert!(unlocked(
            &Session::from_slices(&keys[..3], &values[..3]),
            501
        ));
        assert!(!unlocked(
            &Session::from_slices(&keys[..2], &values[..2]),
            501
        ));
        for (index, value) in [(1, no as &CFType), (2, no), (3, yes), (3, &*uid)] {
            let mut bad = values;
            bad[index] = value;
            assert!(!unlocked(&Session::from_slices(&keys, &bad), 501));
        }
    }
}
