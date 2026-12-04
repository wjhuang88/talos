//! Workspace-scoped process milestones for native shell integration tests.
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Arc, Mutex};

static WORKSPACES: Mutex<BTreeMap<PathBuf, Arc<AtomicU8>>> = Mutex::new(BTreeMap::new());

/// Records progress of the foreground command in a single test workspace.
pub struct ShellObserver {
    workspace: PathBuf,
    stage: Arc<AtomicU8>,
}

impl ShellObserver {
    /// Register a unique existing test workspace.
    pub fn register(workspace: &Path) -> std::io::Result<Self> {
        let workspace = workspace.canonicalize()?;
        let stage = Arc::new(AtomicU8::new(0));
        let mut workspaces = WORKSPACES.lock().unwrap_or_else(|e| e.into_inner());
        if workspaces.contains_key(&workspace) {
            return Err(std::io::ErrorKind::AlreadyExists.into());
        }
        workspaces.insert(workspace.clone(), stage.clone());
        Ok(Self { workspace, stage })
    }

    /// Most recent native milestone observed for the test command.
    pub fn stage(&self) -> &'static str {
        match self.stage.load(Ordering::Acquire) {
            0 => "no_process_start_observed",
            1 => "process_started",
            3 => "leader_exit_observed",
            _ => "exit_without_start_observation",
        }
    }
}

impl Drop for ShellObserver {
    fn drop(&mut self) {
        WORKSPACES
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(&self.workspace);
    }
}

pub(crate) fn for_workspace(workspace: &Path) -> Option<Arc<AtomicU8>> {
    let workspace = workspace.canonicalize().ok()?;
    WORKSPACES
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get(&workspace)
        .cloned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stages_are_scoped_and_exit_requires_start_evidence() {
        let dir = tempfile::tempdir().expect("workspace");
        let other = tempfile::tempdir().expect("unrelated workspace");
        let observer = ShellObserver::register(dir.path()).expect("register");
        let progress = for_workspace(dir.path()).expect("registered workspace");
        assert!(for_workspace(other.path()).is_none());
        assert_eq!(observer.stage(), "no_process_start_observed");
        progress.store(2, Ordering::Release);
        assert_eq!(observer.stage(), "exit_without_start_observation");
        progress.store(1, Ordering::Release);
        assert_eq!(observer.stage(), "process_started");
        progress.fetch_or(2, Ordering::Release);
        assert_eq!(observer.stage(), "leader_exit_observed");
        drop(observer);
        assert!(for_workspace(dir.path()).is_none());
    }
}
