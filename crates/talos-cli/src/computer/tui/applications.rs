//! Local labels for the explicit Computer picker. No window enumeration.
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
    let apps = Application::candidates()?;
    ensure!(
        !apps.is_empty(),
        "No selectable applications found for this user."
    );
    Ok(apps)
}
