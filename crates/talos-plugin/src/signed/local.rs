//! Bounded local I/O on an operator-controlled filesystem (ADR-117).

use super::{Error, Guard, Result, decode};
use schemars::JsonSchema;
use serde::{Serialize, de::DeserializeOwned};
use std::fs::{self, File, Metadata, OpenOptions};
use std::io::{ErrorKind, Read, Write};
use std::path::{Component, Path, PathBuf};

#[cfg(all(unix, test))]
pub(super) mod lock_tests;

fn metadata(path: &Path) -> Result<Option<Metadata>> {
    let info = match fs::symlink_metadata(path) {
        Ok(info) => info,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.into()),
    };
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const REPARSE_POINT: u32 = 0x400;
        if info.file_attributes() & REPARSE_POINT != 0 {
            return Err(Error::Path);
        }
    }
    if !info.is_dir() && !info.is_file() {
        return Err(Error::Path);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if info.is_file() && info.nlink() != 1 {
            return Err(Error::Path);
        }
    }
    Ok(Some(info))
}

pub(super) fn file(path: &Path) -> Result<bool> {
    match metadata(path)? {
        None => Ok(false),
        Some(info) if info.is_file() => Ok(true),
        _ => Err(Error::Path),
    }
}

pub(super) fn dir(path: &Path, private: bool) -> Result<bool> {
    let Some(info) = metadata(path)? else {
        return Ok(false);
    };
    if !info.is_dir() {
        return Err(Error::Path);
    }
    #[cfg(unix)]
    if private {
        use std::os::unix::fs::MetadataExt;
        if info.mode() & 0o077 != 0 {
            return Err(Error::Path);
        }
    }
    #[cfg(not(unix))]
    let _ = private;
    Ok(true)
}

pub(super) fn absolute(path: &Path) -> Result<()> {
    if !path.is_absolute()
        || path
            .to_str()
            .is_none_or(|p| p.len() > 4096 || p.chars().any(char::is_control))
    {
        return Err(Error::Path);
    }
    for part in path.components() {
        match part {
            Component::ParentDir | Component::CurDir => return Err(Error::Path),
            #[cfg(windows)]
            Component::Prefix(prefix)
                if !matches!(
                    prefix.kind(),
                    std::path::Prefix::Disk(_) | std::path::Prefix::VerbatimDisk(_)
                ) =>
            {
                return Err(Error::Path);
            }
            #[cfg(windows)]
            Component::Normal(name) => {
                let name = name.to_str().ok_or(Error::Path)?;
                if name.contains(':') || name.ends_with([' ', '.']) {
                    return Err(Error::Path);
                }
            }
            _ => {}
        }
    }
    Ok(())
}

// Resolve existing ancestors for alias/overlap checks. Never use a project
// config or let canonicalization silently follow a link on the supplied path.
pub(super) fn canonical_directory(path: &Path) -> Result<PathBuf> {
    absolute(path)?;
    // A trailing separator or "/." can make symlink_metadata follow the last
    // link. Check bare components while keeping the caller's path for consent.
    let checked: PathBuf = path.components().collect();
    let mut last = None;
    for parent in checked.ancestors() {
        if dir(parent, false)? && last.is_none() {
            last = Some(parent)
        }
    }
    let ancestor = last.ok_or(Error::Path)?;
    Ok(ancestor
        .canonicalize()?
        .join(path.strip_prefix(ancestor).map_err(|_| Error::Path)?))
}

// A conservative overlap check may reject distinct names on case-sensitive
// volumes. Never use this folded path as evidence that two sources are equal.
pub(super) fn directory(path: &Path) -> Result<PathBuf> {
    let resolved = canonical_directory(path)?;
    #[cfg(any(windows, target_os = "macos"))]
    let resolved = PathBuf::from(resolved.to_str().ok_or(Error::Path)?.to_lowercase());
    Ok(resolved)
}

pub(super) fn paths(source: &Path, root: &Path) -> Result<()> {
    let from = directory(source)?;
    let to = directory(root)?;
    if from.starts_with(&to) || to.starts_with(&from) || !dir(source, false)? {
        return Err(Error::Path);
    }
    Ok(())
}

pub(super) fn mkdir(path: &Path) -> Result<()> {
    if !dir(path, true)? {
        let mut builder = fs::DirBuilder::new();
        builder.recursive(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        builder.create(path)?;
        if !dir(path, true)? {
            return Err(Error::Path);
        }
    }
    Ok(())
}

pub(super) fn private_options() -> OpenOptions {
    let mut opts = OpenOptions::new();
    opts.write(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    opts
}

// ADR-152. One guard per successful independent open and acquisition.
// Never hand out the descriptor or unlock a parent's inherited copy.
pub(super) struct StoreLock {
    _file: File,
    #[cfg(unix)]
    owner: u32,
    #[cfg(all(unix, test))]
    unlock: fn(&File) -> std::io::Result<()>,
}

impl StoreLock {
    fn held(file: File) -> Self {
        Self {
            _file: file,
            #[cfg(unix)]
            owner: std::process::id(),
            #[cfg(all(unix, test))]
            unlock: File::unlock,
        }
    }
}

#[cfg(unix)]
impl Drop for StoreLock {
    fn drop(&mut self) {
        if self.owner != std::process::id() {
            return;
        }
        // A passive duplicate can outlive close. On failure still close our
        // descriptor, preserving the result of any already committed change.
        #[cfg(not(test))]
        let unlock = File::unlock;
        #[cfg(test)]
        let unlock = self.unlock;
        let _ = std::panic::catch_unwind(|| unlock(&self._file));
    }
}

pub(super) fn lock(root: &Path, id: &str) -> Result<StoreLock> {
    mkdir(root)?;
    let base = root.join(id);
    mkdir(&base)?;
    let path = base.join("install.lock");
    file(&path)?;
    let writer = private_options()
        .read(true)
        .create(true)
        .truncate(false)
        .open(path)?;
    writer.try_lock().map_err(lock_error)?;
    Ok(StoreLock::held(writer))
}

// Interactive consent covered a clean absence. A directory created by
// another installer (even an empty or abandoned one) invalidates the choice.
pub(super) fn first_lock(root: &Path, id: &str) -> Result<StoreLock> {
    mkdir(root)?;
    let base = root.join(id);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        fs::DirBuilder::new().mode(0o700).create(&base)?;
    }
    #[cfg(not(unix))]
    fs::create_dir(&base)?;
    let writer = private_options()
        .read(true)
        .create_new(true)
        .open(base.join("install.lock"))?;
    writer.try_lock().map_err(lock_error)?;
    Ok(StoreLock::held(writer))
}

fn lock_error(error: std::fs::TryLockError) -> Error {
    match error {
        std::fs::TryLockError::WouldBlock => Error::Busy,
        std::fs::TryLockError::Error(e) => Error::Io(e),
    }
}

pub(super) fn shared_lock(path: &Path) -> Result<StoreLock> {
    if !file(path)? {
        return Err(std::io::Error::from(ErrorKind::NotFound).into());
    }
    let lock = File::open(path)?;
    if !lock.metadata()?.is_file() {
        return Err(Error::Path);
    }
    lock.try_lock_shared().map_err(lock_error)?;
    Ok(StoreLock::held(lock))
}

// Uninstall cannot create a missing lock or wait for a user to close a session.
pub(super) fn exclusive_lock(path: &Path) -> Result<StoreLock> {
    if !file(path)? {
        return Err(Error::State);
    }
    let lock = OpenOptions::new().read(true).write(true).open(path)?;
    if !lock.metadata()?.is_file() {
        return Err(Error::Path);
    }
    lock.try_lock().map_err(lock_error)?;
    Ok(StoreLock::held(lock))
}

pub(super) fn read(path: &Path, limit: usize, guard: &Guard<'_>) -> Result<Vec<u8>> {
    guard.check()?;
    if !file(path)? {
        return Err(std::io::Error::from(ErrorKind::NotFound).into());
    }
    let input = File::open(path)?;
    let info = input.metadata()?;
    if !info.is_file() || info.len() > limit as u64 {
        return Err(Error::Integrity);
    }
    if let Some(budget) = &guard.budget {
        budget.reserve_read(info.len() as usize)?;
    }
    let mut bytes = Vec::with_capacity(info.len() as usize);
    let mut limited = input.take(info.len());
    let mut buffer = [0; 64 * 1024];
    loop {
        guard.check()?;
        let n = limited.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        bytes.extend_from_slice(&buffer[..n]);
    }
    if bytes.len() != info.len() as usize || limited.get_ref().metadata()?.len() != info.len() {
        return Err(Error::Integrity);
    }
    Ok(bytes)
}

pub(super) fn encode<T: Serialize>(data: &T) -> Result<Vec<u8>> {
    serde_json::to_vec(data).map_err(|_| Error::State)
}

pub(super) fn record<T: Serialize + DeserializeOwned + JsonSchema>(
    path: &Path,
    limit: usize,
    guard: &Guard<'_>,
) -> Result<Option<T>> {
    if !file(path)? {
        return Ok(None);
    }
    let bytes = read(path, limit, guard)?;
    let value = decode(&bytes).map_err(|_| Error::State)?;
    if encode(&value)? != bytes {
        return Err(Error::State);
    }
    Ok(Some(value))
}

pub(super) fn write(path: &Path, bytes: &[u8], guard: &Guard<'_>) -> Result<()> {
    write_chunks(private_options().create_new(true).open(path)?, bytes, guard)
}

// A crash may leave a prefix of the first record. Never truncate or
// remove a file in a directory without an established trust record.
pub(super) fn resume_initial(path: &Path, bytes: &[u8], guard: &Guard<'_>) -> Result<()> {
    if !file(path)? {
        return write(path, bytes, guard);
    }
    let prefix = read(path, bytes.len(), guard)?;
    let rest = bytes
        .strip_prefix(prefix.as_slice())
        .ok_or(Error::Unmanaged)?;
    write_chunks(private_options().append(true).open(path)?, rest, guard)
}

pub(super) fn write_chunks(mut out: File, bytes: &[u8], guard: &Guard<'_>) -> Result<()> {
    for chunk in bytes.chunks(64 * 1024) {
        guard.check()?;
        out.write_all(chunk)?;
    }
    out.sync_all()?;
    Ok(())
}

pub(super) fn remove_file(path: &Path) -> Result<()> {
    if file(path)? {
        fs::remove_file(path)?
    }
    Ok(())
}

// Only the lock holder may reuse these reserved staging names.
pub(super) fn replace<G>(
    path: &Path,
    bytes: &[u8],
    guard: &Guard<'_>,
    before_commit: impl FnOnce() -> Result<G>,
) -> Result<()> {
    let temp = path.with_extension("pending");
    remove_file(&temp)?;
    file(path)?;
    write(&temp, bytes, guard)?;
    guard.check()?;
    // Keep any publication reservation through the atomic selection change.
    let _permit = before_commit()?;
    fs::rename(&temp, path)?;
    Ok(())
}
