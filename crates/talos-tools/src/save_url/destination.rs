//! Hold the admitted parent and target identity while a remote server or
//! user can delay a save. A write-only grant does not permit reading bytes.
use super::*;
use cap_fs_ext::{MetadataExt, OpenOptionsFollowExt};
use cap_std::fs::{Dir, Metadata, OpenOptions};
use std::io::{self, Write};
use std::path::Path;
use talos_core::tool::{ToolExecutionAuthorization, ToolHttpRedirect, ToolHttpRedirectGate};

const CHANGED: &str = "save destination or permission changed";

struct Identity {
    device: u64,
    inode: u64,
    length: u64,
    modified: cap_std::time::SystemTime,
}

impl Identity {
    fn capture(meta: &Metadata) -> io::Result<Self> {
        if !meta.is_file() {
            return Err(io::Error::other(CHANGED));
        }
        Ok(Self {
            device: meta.dev(),
            inode: meta.ino(),
            length: meta.len(),
            modified: meta.modified()?,
        })
    }

    fn matches(&self, meta: &Metadata) -> bool {
        meta.is_file()
            && (self.device, self.inode, self.length) == (meta.dev(), meta.ino(), meta.len())
            && meta.modified().is_ok_and(|t| t == self.modified)
    }
}

pub(super) struct Destination {
    dir: Dir,
    parent: PathBuf,
    relative: PathBuf,
    original: Option<Identity>,
}

impl Destination {
    pub(super) fn capture(path: &Path) -> Result<Self, String> {
        std::panic::catch_unwind(|| -> io::Result<Self> {
            let parent = path
                .ancestors()
                .skip(1)
                .find(|p| p.exists())
                .ok_or_else(|| io::Error::other(CHANGED))?;
            let dir = Dir::open_ambient_dir(parent, cap_std::ambient_authority())?;
            let relative = path
                .strip_prefix(parent)
                .map_err(io::Error::other)?
                .to_path_buf();
            let original = match dir.symlink_metadata(&relative) {
                Ok(meta) => Some(Identity::capture(&meta)?),
                Err(e) if e.kind() == io::ErrorKind::NotFound => None,
                Err(e) => return Err(e),
            };
            Ok(Self {
                dir,
                parent: parent.to_owned(),
                relative,
                original,
            })
        })
        .ok()
        .and_then(Result::ok)
        .ok_or_else(|| CHANGED.into())
    }

    pub(super) fn current(&self) -> bool {
        std::panic::catch_unwind(|| -> io::Result<bool> {
            let parent = Dir::open_ambient_dir(&self.parent, cap_std::ambient_authority())?;
            let a = self.dir.dir_metadata()?;
            let b = parent.dir_metadata()?;
            if (a.dev(), a.ino()) != (b.dev(), b.ino()) {
                return Ok(false);
            }
            Ok(
                match (&self.original, self.dir.symlink_metadata(&self.relative)) {
                    (None, Err(error)) => error.kind() == io::ErrorKind::NotFound,
                    (Some(identity), Ok(meta)) => identity.matches(&meta),
                    _ => false,
                },
            )
        })
        .is_ok_and(|res| res.unwrap_or(false))
    }

    pub(super) fn write(&self, content: &[u8], check: impl Fn() -> bool) -> io::Result<()> {
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            if !self.current() || !check() {
                return Err(io::Error::other(CHANGED));
            }
            let mut options = OpenOptions::new();
            options.write(true).follow(cap_fs_ext::FollowSymlinks::No);
            if let Some(identity) = &self.original {
                // Open without truncation, then compare the actual handle.
                let mut file = self.dir.open_with(&self.relative, &options)?;
                if !identity.matches(&file.metadata()?) || !self.current() || !check() {
                    return Err(io::Error::other(CHANGED));
                }
                file.set_len(0)?;
                file.write_all(content)
            } else {
                options.create_new(true);
                if let Some(parent) = self.relative.parent().filter(|p| !p.as_os_str().is_empty()) {
                    self.dir.create_dir_all(parent)?;
                }
                if !self.current() || !check() {
                    return Err(io::Error::other(CHANGED));
                }
                self.dir
                    .open_with(&self.relative, &options)?
                    .write_all(content)
            }
        }))
        .map_err(|_| io::Error::other(CHANGED))?
    }
}

pub(super) struct Guard<'a> {
    pub(super) gate: &'a dyn ToolHttpRedirectGate,
    pub(super) grants: &'a [ToolExecutionAuthorization],
    pub(super) nature: ToolNature,
    pub(super) destination: &'a Destination,
}

impl Guard<'_> {
    pub(super) fn valid(&self) -> bool {
        self.destination.current()
            && self.grants.iter().any(|grant| {
                grant.normalized_path() == self.destination.parent.join(&self.destination.relative)
                    && self.gate.permits_save(grant, self.nature)
            })
    }
}

#[async_trait]
impl ToolHttpRedirectGate for Guard<'_> {
    async fn allow(&self, hop: ToolHttpRedirect<'_>) -> bool {
        self.valid() && self.gate.allow(hop).await && self.valid()
    }
}
