//! Only an explicit selection lists processes. Bound the directory scan and
//! the number of open procfs handles, preferring recently started applications.
use super::Application;
use anyhow::{Result, ensure};

pub(super) fn label(app: &Application) -> String {
    format!(
        "PID {}  {}",
        app.pid(),
        app.executable()
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
    )
}

pub(super) fn details(app: &Application) -> String {
    format!("PID {}  {:?}", app.pid(), app.executable())
}

pub(super) fn list() -> Result<Vec<Application>> {
    let mut ids = std::fs::read_dir("/proc")?
        .take(16_384)
        .flatten()
        .filter_map(|e| e.file_name().to_str()?.parse::<u32>().ok())
        .filter(|pid| *pid != std::process::id())
        .collect::<Vec<_>>();
    ids.sort_unstable();
    let apps = ids
        .into_iter()
        .rev()
        .filter_map(|pid| Application::inspect(pid).ok())
        .take(256)
        .collect::<Vec<_>>();
    ensure!(
        !apps.is_empty(),
        "No selectable applications found for this user."
    );
    Ok(apps)
}
