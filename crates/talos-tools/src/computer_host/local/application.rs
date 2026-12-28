//! Process names are advisory. Retain native identity across the operator
//! review and repeat checks at dispatch. No window or command-line access.
use super::SelectionError;
use std::path::{Path, PathBuf};

#[cfg_attr(target_os = "linux", path = "application/linux.rs")]
#[cfg_attr(target_os = "macos", path = "application/macos.rs")]
#[cfg_attr(windows, path = "application/windows.rs")]
mod platform;

const MAX_PIDS: usize = 16_384;

/// A same-user process snapshot for local operator review. The producer must
/// still bind an accessible owner before touching a desktop control.
pub struct LocalApplication {
    pub(super) pid: u32,
    executable: PathBuf,
    identity: platform::Identity,
}

impl LocalApplication {
    /// Inspect a process without reading arguments, environment or desktop data.
    pub fn inspect(pid: u32) -> Result<Self, SelectionError> {
        if pid == 0 || pid > i32::MAX as u32 {
            return Err(SelectionError::Target);
        }
        std::panic::catch_unwind(|| platform::inspect(pid).filter(Self::live))
            .ok()
            .flatten()
            .ok_or(SelectionError::Target)
    }

    /// Take a bounded local snapshot for an explicit application picker.
    /// Exclude Talos itself. Never send the names or identities to a model.
    pub fn candidates() -> Result<Vec<Self>, SelectionError> {
        Self::filtered(None)
    }

    pub(super) fn matching(name: &str) -> Result<Vec<Self>, SelectionError> {
        Self::filtered(Some(name))
    }

    fn filtered(name: Option<&str>) -> Result<Vec<Self>, SelectionError> {
        let mut ids = std::panic::catch_unwind(platform::pids)
            .ok()
            .flatten()
            .ok_or(SelectionError::Target)?;
        if name.is_some() && ids.len() >= MAX_PIDS {
            return Err(SelectionError::Target);
        }
        ids.sort_unstable();
        ids.dedup();
        let matches = ids
            .into_iter()
            .rev()
            .filter(|pid| *pid != std::process::id())
            .filter_map(|pid| Self::inspect(pid).ok())
            .filter(|app| name.is_none_or(|hint| named(&app.executable, hint)))
            .take(if name.is_some() { 257 } else { 256 })
            .collect::<Vec<_>>();
        if matches.len() > 256 {
            return Err(SelectionError::Target);
        }
        Ok(matches)
    }

    /// The numeric PID to show alongside the advisory application name.
    pub fn pid(&self) -> u32 {
        self.pid
    }

    /// Local path for operator review. Escape it before terminal display.
    pub fn executable(&self) -> &Path {
        &self.executable
    }

    /// Recheck process identity, owner and applicable session constraints now.
    pub fn live(&self) -> bool {
        std::panic::catch_unwind(|| platform::live(self)).unwrap_or(false)
    }
}

fn named(path: &Path, hint: &str) -> bool {
    let Some(file) = path.file_name().and_then(|n| n.to_str()) else {
        return false;
    };
    file.eq_ignore_ascii_case(hint)
        || (cfg!(windows)
            && path
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("exe"))
            && path
                .file_stem()
                .is_some_and(|stem| stem.eq_ignore_ascii_case(hint)))
}

#[test]
fn match_only_whole_application_names() {
    let path = Path::new("private/NotePad");
    assert!(named(path, "notepad"));
    assert!(!named(path, "Note"));
    assert!(!named(path, "private"));
    assert!(!named(Path::new("NotePad-helper"), "NotePad"));
    assert_eq!(named(Path::new("Notepad.EXE"), "notepad"), cfg!(windows));
}

#[test]
fn application_snapshot_rejects_changed_process_and_executable() {
    assert!(LocalApplication::inspect(0).is_err());
    let mut app = LocalApplication::inspect(std::process::id()).expect("same user");
    assert!(app.live());
    app.executable.push("changed");
    assert!(!app.live());
}
