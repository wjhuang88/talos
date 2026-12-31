//! Explicit private storage. Only relative, recorder-generated filenames
//! below a pinned directory are ever used after opening it.

use super::*;
use cap_fs_ext::{DirExt, FollowSymlinks, OpenOptionsFollowExt, OpenOptionsSyncExt};
use cap_std::fs::{Dir, Metadata, OpenOptions};
use std::io::{ErrorKind, Read, Write};
use std::path::Component;
use worker::{IO_SLOTS, run_until};

impl From<std::io::Error> for TraceError {
    fn from(_: std::io::Error) -> Self {
        Self::Unavailable
    }
}

pub(super) struct Store {
    directory: Dir,
    _lease: std::fs::File,
    lock: String,
    name: String,
    pending: String,
}

fn private(metadata: &Metadata) -> Result<(), TraceError> {
    use cap_std::fs::MetadataExt;
    #[cfg(unix)]
    if metadata.mode() & 0o077 != 0 || (metadata.is_file() && metadata.nlink() != 1) {
        return Err(TraceError::Unavailable);
    }
    #[cfg(windows)]
    if metadata.file_attributes() & 0x400 != 0 {
        return Err(TraceError::Unavailable);
    }
    Ok(())
}

fn root_dir(path: &Path) -> Result<Dir, TraceError> {
    if !path.is_absolute() || path.file_name().is_none() {
        return Err(TraceError::Invalid);
    }
    #[cfg(windows)]
    if !matches!(path.components().next(), Some(Component::Prefix(p))
        if matches!(p.kind(), std::path::Prefix::Disk(_) | std::path::Prefix::VerbatimDisk(_)))
    {
        return Err(TraceError::Invalid);
    }
    let root = path.ancestors().last().ok_or(TraceError::Invalid)?;
    let mut dir = Dir::open_ambient_dir(root, cap_std::ambient_authority())?;
    for part in path
        .strip_prefix(root)
        .map_err(|_| TraceError::Invalid)?
        .components()
    {
        let Component::Normal(name) = part else {
            return Err(TraceError::Invalid);
        };
        #[cfg(windows)]
        if name
            .to_str()
            .is_none_or(|s| s.contains(':') || s.ends_with([' ', '.']))
        {
            return Err(TraceError::Invalid);
        }
        dir = dir.open_dir_nofollow(name)?;
    }
    private(&dir.dir_metadata()?)?;
    Ok(dir)
}

fn exists(dir: &Dir, name: &str) -> Result<bool, TraceError> {
    match dir.symlink_metadata(name) {
        Ok(metadata) if metadata.is_file() => {
            private(&metadata)?;
            Ok(true)
        }
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(false),
        _ => Err(TraceError::Unavailable),
    }
}

fn options() -> OpenOptions {
    let mut options = OpenOptions::new();
    options.follow(FollowSymlinks::No).nonblock(true);
    #[cfg(unix)]
    {
        use cap_std::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options
}

// Cleanup unlinks the empty lock as its last action under the lease.
// A contender may already have opened that inode. After acquiring it,
// re-open the current name and reject a detached or replaced handle.
fn lock_current(dir: &Dir, name: &str, file: std::fs::File) -> Result<std::fs::File, TraceError> {
    use cap_fs_ext::MetadataExt;
    file.try_lock().map_err(|_| TraceError::Busy)?;
    let held = Metadata::from_file(&file)?;
    let current = dir.open_with(name, options().read(true))?.metadata()?;
    if held.nlink() != 1 || (held.dev(), held.ino()) != (current.dev(), current.ino()) {
        return Err(TraceError::Busy);
    }
    Ok(file)
}

impl Store {
    fn acquire(path: &Path, scope: Scope, create: bool) -> Result<Self, TraceError> {
        let directory = root_dir(path)?;
        let stem = format!(
            "talos-trace-{}-{}",
            scope.account.simple(),
            scope.run.simple()
        );
        let lock = format!("{stem}.lock");
        let name = format!("{stem}.json");
        let had_lock = exists(&directory, &lock)?;
        if !had_lock && !create {
            return Err(TraceError::NotFound);
        }
        let file = directory.open_with(&lock, options().read(true).write(true).create(create))?;
        let metadata = file.metadata()?;
        private(&metadata)?;
        if !metadata.is_file() || metadata.len() != 0 {
            return Err(TraceError::Unavailable);
        }
        let lease = lock_current(&directory, &lock, file.into_std())?;
        let store = Self {
            directory,
            _lease: lease,
            lock,
            name,
            pending: format!("{stem}.pending"),
        };
        if exists(&store.directory, &store.name)? {
            if create {
                return Err(TraceError::Exists);
            }
        } else if had_lock {
            // The initial checkpoint may have been interrupted before its
            // first rename. Reclaim private staging under the matching lease.
            store.clear_staging()?;
            if !create {
                store.directory.remove_file(&store.lock)?;
                return Err(TraceError::NotFound);
            }
        }
        Ok(store)
    }

    fn open_record(&self, name: &str) -> Result<cap_std::fs::File, TraceError> {
        let file = self.directory.open_with(name, options().read(true))?;
        let metadata = file.metadata()?;
        private(&metadata)?;
        if !metadata.is_file()
            || cap_fs_ext::MetadataExt::nlink(&metadata) != 1
            || metadata.len() > history::MAX_BYTES as u64
        {
            return Err(TraceError::Corrupt);
        }
        Ok(file)
    }

    fn clear_staging(&self) -> Result<(), TraceError> {
        if exists(&self.directory, &self.pending)? {
            drop(self.open_record(&self.pending)?);
            self.directory.remove_file(&self.pending)?;
        }
        Ok(())
    }

    fn read(&self, scope: Scope) -> Result<TraceReport, TraceError> {
        let file = self.open_record(&self.name)?;
        let mut bytes = Vec::new();
        file.take(history::MAX_BYTES as u64 + 1)
            .read_to_end(&mut bytes)?;
        if bytes.len() > history::MAX_BYTES {
            return Err(TraceError::Corrupt);
        }
        history::decode(scope, &bytes)
    }

    fn save(&self, report: &TraceReport) -> Result<(), TraceError> {
        private(&self.directory.dir_metadata()?)?;
        if report.state != RunState::Recording
            && (report.events.is_empty()
                || (report.state == RunState::Finished
                    && report.events.iter().all(|event| event.cause.is_none())))
        {
            self.directory.remove_file(&self.name)?;
            self.directory.remove_file(&self.lock)?;
            return Ok(());
        }
        let bytes = serde_json::to_vec(report).map_err(|_| TraceError::Corrupt)?;
        if bytes.len() > report.retention.max_bytes as usize {
            return Err(TraceError::Corrupt);
        }
        let mut file = self
            .directory
            .open_with(&self.pending, options().write(true).create_new(true))?;
        let result = (|| {
            file.write_all(&bytes)?;
            file.sync_all()?;
            drop(file);
            self.directory
                .rename(&self.pending, &self.directory, &self.name)
        })();
        if result.is_err() {
            let _ = self.directory.remove_file(&self.pending);
        }
        result.map_err(Into::into)
    }

    pub(super) async fn commit(
        self,
        report: TraceReport,
        until: Instant,
    ) -> Result<Self, StorageGap> {
        run_until(&IO_SLOTS, until, move |_| {
            self.save(&report).map_err(|_| StorageGap::Unavailable)?;
            Ok(self)
        })
        .await
        .map_err(|reason| match reason {
            Missing::Timeout => StorageGap::Interrupted,
            _ => StorageGap::Unavailable,
        })?
    }
}

pub(super) async fn create(root: &Path, report: TraceReport) -> Result<Store, TraceError> {
    let root = root.to_owned();
    run_until(&IO_SLOTS, Instant::now() + IO_LIMIT, move |_| {
        let store = Store::acquire(&root, report.scope, true)?;
        store.save(&report)?;
        Ok(store)
    })
    .await
    .map_err(|_| TraceError::Unavailable)?
}

pub(super) async fn recover(root: &Path, scope: Scope) -> Result<TraceReport, TraceError> {
    history::settings(scope, Retention::default())?;
    let root = root.to_owned();
    run_until(&IO_SLOTS, Instant::now() + IO_LIMIT, move |_| {
        let store = Store::acquire(&root, scope, false)?;
        let mut report = store.read(scope)?;
        // Never read a partial write as an event, even if it parses.
        let staging_ok = store.clear_staging().is_ok();
        let changed = report.state == RunState::Recording;
        if changed {
            history::interrupt(&mut report, Interruption::Recovered);
        }
        let before = report.events.len();
        history::trim(&mut report, now_ms());
        if !staging_ok
            || ((changed || before != report.events.len()) && store.save(&report).is_err())
        {
            report.storage_gap = Some(StorageGap::Unavailable);
            history::trim(&mut report, now_ms());
        }
        Ok(report)
    })
    .await
    .map_err(|_| TraceError::Unavailable)?
}

#[cfg(all(test, unix))]
#[test]
fn cleanup_cannot_split_writer_ownership_across_lock_generations() -> Result<(), TraceError> {
    let temp = tempfile::tempdir()?;
    let dir = Dir::open_ambient_dir(temp.path(), cap_std::ambient_authority())?;
    let open = || {
        dir.open_with("lease", options().read(true).write(true).create(true))
            .map(|f| f.into_std())
    };
    let first = lock_current(&dir, "lease", open()?)?;
    let contender = open()?;
    dir.remove_file("lease")?;
    drop(first);
    let _next = lock_current(&dir, "lease", open()?)?;
    assert!(matches!(
        lock_current(&dir, "lease", contender),
        Err(TraceError::Busy)
    ));
    assert!(matches!(
        lock_current(&dir, "lease", open()?),
        Err(TraceError::Busy)
    ));
    Ok(())
}
