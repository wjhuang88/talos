//! Pin the selected local endpoints across operator review. The verified
//! helper checks live peers, login1 and window ownership at delivery.
use super::ComputerPackageTarget as Route;
use std::{
    fs,
    os::unix::fs::{FileTypeExt, MetadataExt},
    path::Path,
};

#[derive(PartialEq, Eq)]
pub(super) struct Desktop {
    pub(super) env: Vec<(&'static str, String)>,
    sockets: Vec<(u64, u64)>,
}

impl Desktop {
    pub(super) fn current(route: Route) -> Option<Self> {
        Self::read(route, |key| std::env::var_os(key))
    }

    fn read(route: Route, get: impl Fn(&str) -> Option<std::ffi::OsString>) -> Option<Self> {
        let value = |key: &str| get(key)?.into_string().ok();
        let kind = value("XDG_SESSION_TYPE")?;
        let mut env = vec![("XDG_SESSION_TYPE", kind.clone())];
        let mut sockets = Vec::new();
        match route {
            Route::X11Visual
                if kind == "x11"
                    && get("WAYLAND_DISPLAY").is_none()
                    && get("WAYLAND_SOCKET").is_none()
                    && get("SWAYSOCK").is_none() =>
            {
                let display = value("DISPLAY")?;
                let number = display.strip_prefix(':')?.parse::<u16>().ok()?;
                if display != format!(":{number}") {
                    return None;
                }
                env.push(("DISPLAY", display));
            }
            Route::WaylandVisual if kind == "wayland" && get("WAYLAND_SOCKET").is_none() => {
                let runtime = value("XDG_RUNTIME_DIR")?;
                let display = value("WAYLAND_DISPLAY")?;
                let sway = value("SWAYSOCK")?;
                let root = Path::new(&runtime);
                let uid = rustix::process::geteuid().as_raw();
                let dir = fs::symlink_metadata(root).ok()?;
                if !root.is_absolute()
                    || !dir.is_dir()
                    || dir.uid() != uid
                    || dir.mode() & 0o077 != 0
                    || fs::canonicalize(root).ok()?.as_os_str() != root.as_os_str()
                    || Path::new(&display).file_name()? != display.as_str()
                    || Path::new(&sway).parent()? != root
                    || root.join(Path::new(&sway).file_name()?).as_os_str() != sway.as_str()
                    || [&runtime, &display, &sway]
                        .iter()
                        .any(|s| s.chars().any(char::is_control))
                {
                    return None;
                }
                for path in [root.join(&display), sway.clone().into()] {
                    let meta = fs::symlink_metadata(path).ok()?;
                    let id = (meta.dev(), meta.ino());
                    if !meta.file_type().is_socket() || meta.uid() != uid || sockets.contains(&id) {
                        return None;
                    }
                    sockets.push(id);
                }
                env.extend([
                    ("XDG_RUNTIME_DIR", runtime),
                    ("WAYLAND_DISPLAY", display),
                    ("SWAYSOCK", sway),
                ]);
            }
            _ => return None,
        }
        Some(Self { env, sockets })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::{fs::PermissionsExt, net::UnixListener};

    #[test]
    fn x11_requires_local_unambiguous_display() {
        for display in [":0", ":17", ":01", ":1.0", "host:1", ":65536"] {
            let selected = Desktop::read(Route::X11Visual, |key| match key {
                "DISPLAY" => Some(display.into()),
                "XDG_SESSION_TYPE" => Some("x11".into()),
                _ => None,
            });
            assert_eq!(selected.is_some(), matches!(display, ":0" | ":17"));
        }
        for key in ["WAYLAND_DISPLAY", "WAYLAND_SOCKET", "SWAYSOCK"] {
            assert!(
                Desktop::read(Route::X11Visual, |k| match k {
                    "DISPLAY" => Some(":1".into()),
                    "XDG_SESSION_TYPE" => Some("x11".into()),
                    k if k == key => Some("x".into()),
                    _ => None,
                })
                .is_none()
            );
        }
    }

    #[test]
    fn wayland_pins_private_sockets_and_excludes_xwayland() {
        let dir = tempfile::tempdir().expect("runtime");
        let root = dir.path();
        fs::set_permissions(root, fs::Permissions::from_mode(0o700)).expect("private");
        let sway = root.join("sway.sock");
        let _ipc = UnixListener::bind(&sway).expect("ipc");
        let _display = UnixListener::bind(root.join("wayland-1")).expect("display");
        let select = |display: &str| {
            Desktop::read(Route::WaylandVisual, |k| match k {
                "XDG_RUNTIME_DIR" => Some(root.into()),
                "WAYLAND_DISPLAY" => Some(display.into()),
                "SWAYSOCK" => Some(sway.clone().into()),
                "XDG_SESSION_TYPE" => Some("wayland".into()),
                "DISPLAY" => Some(":0".into()),
                _ => None,
            })
        };
        let first = select("wayland-1").expect("pair");
        assert_eq!(
            first.env.iter().map(|(k, _)| *k).collect::<Vec<_>>(),
            [
                "XDG_SESSION_TYPE",
                "XDG_RUNTIME_DIR",
                "WAYLAND_DISPLAY",
                "SWAYSOCK"
            ]
        );
        assert!(select("../wayland-1").is_none());
        assert!(select("sway.sock").is_none());
        fs::rename(&sway, root.join("old")).expect("move");
        assert!(select("wayland-1").is_none());
        let _other = UnixListener::bind(&sway).expect("replacement");
        assert!(select("wayland-1").as_ref() != Some(&first));
        fs::set_permissions(root, fs::Permissions::from_mode(0o755)).expect("public");
        assert!(select("wayland-1").is_none());
    }
}
