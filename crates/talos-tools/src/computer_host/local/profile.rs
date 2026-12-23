//! One lock for the entire lifetime of the selected desktop and any pending
//! write. Never store the PID, target, value or a replayable command.
use super::SelectionError;
use std::{
    fs::{self, File, OpenOptions},
    io,
    os::unix::fs::{DirBuilderExt, FileExt, MetadataExt, OpenOptionsExt},
    path::{Path, PathBuf},
};

pub(in crate::computer_host) struct Profile {
    pub(super) root: PathBuf,
    record: File,
}

fn owned_dir(path: &Path, private: bool) -> io::Result<()> {
    let meta = path.symlink_metadata()?;
    let forbidden = if private { 0o077 } else { 0o022 };
    if !meta.is_dir()
        || meta.uid() != rustix::process::geteuid().as_raw()
        || meta.mode() & forbidden != 0
    {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    Ok(())
}

fn directory(parent: &Path, name: &str, private: bool) -> io::Result<PathBuf> {
    let path = parent.join(name);
    match fs::DirBuilder::new().mode(0o700).create(&path) {
        Ok(()) => File::open(parent)?.sync_all()?,
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
        Err(error) => return Err(error),
    }
    owned_dir(&path, private)?;
    Ok(path)
}

impl Profile {
    pub(super) fn lock(home: &Path) -> Result<Self, SelectionError> {
        if !home.is_absolute() || home.canonicalize()? != home {
            return Err(SelectionError::Profile);
        }
        owned_dir(home, false)?;
        let root = directory(&directory(home, ".talos", false)?, "computer", true)?;
        let record = OpenOptions::new()
            .create(true)
            .read(true)
            .write(true)
            .truncate(false)
            .mode(0o600)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
            .open(root.join("pending"))?;
        let meta = record.metadata()?;
        if !meta.is_file()
            || meta.nlink() != 1
            || meta.uid() != rustix::process::geteuid().as_raw()
            || meta.mode() & 0o077 != 0
            || meta.len() > 1
        {
            return Err(SelectionError::Profile);
        }
        record.try_lock().map_err(|_| SelectionError::Busy)?;
        File::open(&root)?.sync_all()?;
        Ok(Self { root, record })
    }
    pub(super) fn pending(&self) -> io::Result<bool> {
        match self.record.metadata()?.len() {
            0 => Ok(false),
            1 => {
                let mut byte = [0];
                self.record.read_exact_at(&mut byte, 0)?;
                if byte == [0] {
                    return Ok(true);
                }
                Err(io::ErrorKind::InvalidData.into())
            }
            _ => Err(io::ErrorKind::InvalidData.into()),
        }
    }
    pub(super) fn begin(&self) -> io::Result<()> {
        if self.pending()? {
            return Err(io::ErrorKind::AlreadyExists.into());
        }
        self.record.set_len(1)?;
        self.record.sync_all()
    }
    pub(in crate::computer_host) fn settle(&self) -> io::Result<()> {
        self.record.set_len(0)?;
        if let Err(error) = self.record.sync_all() {
            // Preserve the conservative state even if the filesystem went away.
            let _ = self.record.set_len(1).and_then(|()| self.record.sync_all());
            return Err(error);
        }
        Ok(())
    }
}

/// Exclusive access to an earlier uncertain outcome. Dropping without
/// confirmation preserves the pending record.
pub struct Reconciliation(Profile);
impl Reconciliation {
    /// Check the same trusted home as the original host, without launching
    /// a helper. Keep the lock across independent operator confirmation.
    pub fn pending(home: &Path) -> Result<Option<Self>, SelectionError> {
        let profile = Profile::lock(home)?;
        Ok(profile.pending()?.then_some(Self(profile)))
    }

    /// Clear the pending bit only after independent operator inspection of
    /// the actual application. This never submits a request or resumes a peer.
    pub fn confirm(self) -> Result<(), SelectionError> {
        self.0.settle()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn interrupted_writes_survive_reopen_and_require_exclusive_reconciliation() {
        let dir = tempfile::tempdir().expect("test fixture");
        let home = dir.path();
        let profile = Profile::lock(home).expect("test fixture");
        assert!(!profile.pending().expect("test fixture"));
        profile.begin().expect("test fixture");
        assert!(profile.begin().is_err());
        assert!(matches!(
            Reconciliation::pending(home),
            Err(SelectionError::Busy)
        ));
        assert_eq!(
            fs::read(profile.root.join("pending")).expect("test fixture"),
            [0]
        );
        drop(profile);
        let check = Reconciliation::pending(home)
            .expect("test fixture")
            .expect("test fixture");
        assert!(Profile::lock(home).is_err());
        drop(check);
        Reconciliation::pending(home)
            .expect("test fixture")
            .expect("test fixture")
            .confirm()
            .expect("test fixture");
        assert!(
            Reconciliation::pending(home)
                .expect("test fixture")
                .is_none()
        );
    }
    #[test]
    fn malformed_records_cannot_be_ignored_or_cleared() {
        let dir = tempfile::tempdir().expect("home");
        let path = Profile::lock(dir.path())
            .expect("lock")
            .root
            .join("pending");
        for invalid in [b"?".as_slice(), &[0, 0]] {
            fs::write(&path, invalid).expect("write");
            assert!(matches!(
                Reconciliation::pending(dir.path()),
                Err(SelectionError::Profile)
            ));
            assert_eq!(fs::read(&path).expect("record"), invalid);
        }
    }

    #[test]
    fn reject_aliases_and_non_private_state() {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let dir = tempfile::tempdir().expect("test fixture");
        let home = dir.path();
        let root = Profile::lock(home).expect("test fixture").root;
        fs::set_permissions(&root, fs::Permissions::from_mode(0o755)).expect("test fixture");
        assert!(Profile::lock(home).is_err());
        fs::set_permissions(&root, fs::Permissions::from_mode(0o700)).expect("test fixture");
        fs::hard_link(root.join("pending"), root.join("link")).expect("test fixture");
        assert!(Profile::lock(home).is_err());
        fs::remove_file(root.join("pending")).expect("test fixture");
        symlink(root.join("link"), root.join("pending")).expect("test fixture");
        assert!(Profile::lock(home).is_err());
        symlink(home, root.join("alias")).expect("test fixture");
        assert!(Profile::lock(&root.join("alias")).is_err());
    }
}
