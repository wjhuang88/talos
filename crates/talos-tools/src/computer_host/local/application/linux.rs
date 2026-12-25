use super::LocalApplication;
use std::{
    fs::{self, File},
    os::unix::fs::MetadataExt,
    path::PathBuf,
};

pub(super) struct Identity {
    process: File,
    executable: (u64, u64),
}

pub(super) fn pids() -> Option<Vec<u32>> {
    Some(
        fs::read_dir("/proc")
            .ok()?
            .take(super::MAX_PIDS)
            .flatten()
            .filter_map(|e| e.file_name().to_str()?.parse().ok())
            .collect(),
    )
}

pub(super) fn inspect(pid: u32) -> Option<LocalApplication> {
    let path = PathBuf::from(format!("/proc/{pid}"));
    let process = File::open(&path).ok()?;
    if process.metadata().ok()?.uid() != rustix::process::geteuid().as_raw() {
        return None;
    }
    let exe = path.join("exe");
    let executable = fs::read_link(&exe).ok()?;
    let info = exe.metadata().ok()?;
    Some(LocalApplication {
        pid,
        executable,
        identity: Identity {
            process,
            executable: (info.dev(), info.ino()),
        },
    })
}

// Retain the procfs directory across review so a recycled PID cannot match.
pub(super) fn live(app: &LocalApplication) -> bool {
    let dir = PathBuf::from(format!("/proc/{}", app.pid));
    let exe = dir.join("exe");
    let (Ok(old), Ok(now), Ok(info)) = (
        app.identity.process.metadata(),
        dir.metadata(),
        exe.metadata(),
    ) else {
        return false;
    };
    now.uid() == rustix::process::geteuid().as_raw()
        && (old.dev(), old.ino()) == (now.dev(), now.ino())
        && app.identity.executable == (info.dev(), info.ino())
        && fs::read_link(exe).is_ok_and(|path| path == app.executable)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reject_changed_procfs_directory_and_image() {
        let mut app = LocalApplication::inspect(std::process::id()).expect("same user");
        app.identity.executable.1 ^= 1;
        assert!(!app.live());
        app.identity.executable.1 ^= 1;
        app.identity.process = File::open("/proc").expect("procfs");
        assert!(!app.live());
    }
}
