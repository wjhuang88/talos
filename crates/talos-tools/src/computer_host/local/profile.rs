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

impl Drop for Profile {
    fn drop(&mut self) {
        // A concurrent fork can briefly retain the file description before
        // exec. Release explicitly at the last owner, just as for runtime leases.
        let _ = self.record.unlock();
    }
}

impl Profile {
    pub(super) fn lock(home: &Path) -> Result<Self, SelectionError> {
        Self::open(home, true)?.ok_or(SelectionError::Profile)
    }

    fn open(home: &Path, create: bool) -> Result<Option<Self>, SelectionError> {
        if !home.is_absolute() || home.canonicalize()? != home {
            return Err(SelectionError::Profile);
        }
        owned_dir(home, false)?;
        let mut root = home.to_owned();
        for (name, private) in [(".talos", false), ("computer", true)] {
            if create {
                root = directory(&root, name, private)?;
            } else {
                root.push(name);
                match owned_dir(&root, private) {
                    Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
                    result => result?,
                }
            }
        }
        let record = match OpenOptions::new()
            .create(create)
            .read(true)
            .write(create)
            .truncate(false)
            .mode(0o600)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
            .open(root.join("pending"))
        {
            Err(e) if !create && e.kind() == io::ErrorKind::NotFound => return Ok(None),
            result => result?,
        };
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
        let profile = Self { root, record };
        if create {
            File::open(&profile.root)?.sync_all()?;
        }
        Ok(Some(profile))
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
    /// Read the pending flag under the profile lock without creating or
    /// changing any files. This snapshot is informational, never admission.
    pub fn needs_recovery(home: &Path) -> Result<bool, SelectionError> {
        let Some(profile) = Profile::open(home, false)? else {
            return Ok(false);
        };
        Ok(profile.pending()?)
    }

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
    fn status_never_creates_or_changes_profile_and_respects_the_lock() {
        let dir = tempfile::tempdir().expect("home");
        let home = dir.path();
        assert!(!Reconciliation::needs_recovery(home).expect("no state"));
        assert!(!home.join(".talos").exists());
        let profile = Profile::lock(home).expect("session");
        assert!(matches!(
            Reconciliation::needs_recovery(home),
            Err(SelectionError::Busy)
        ));
        profile.begin().expect("pending");
        drop(profile);
        assert!(Reconciliation::needs_recovery(home).expect("after exit"));
        let path = home.join(".talos/computer/pending");
        assert_eq!(fs::read(&path).expect("still pending"), [0]);
        fs::remove_file(&path).expect("remove test record");
        assert!(!Reconciliation::needs_recovery(home).expect("no record"));
        assert!(!path.exists());
        std::os::unix::fs::symlink("absent", &path).expect("invalid link");
        assert!(matches!(
            Reconciliation::needs_recovery(home),
            Err(SelectionError::Profile)
        ));
    }

    #[tokio::test]
    async fn positive_receipt_ends_session_if_final_authority_or_settlement_fails() {
        use crate::computer_host::*;
        use talos_core::computer::{ComputerOutput, ElementRef, WindowRef};

        struct Writer {
            dispatch: DesktopDispatch,
            revoke: CancellationToken,
            revoke_on_reply: bool,
        }
        impl ComputerPermissionResolver for Writer {
            fn take_grant(&self, request: &ComputerRequest) -> Option<ComputerGrant> {
                Some(ComputerGrant::new(
                    request.clone(),
                    Instant::now() + std::time::Duration::from_secs(20),
                    self.revoke.clone(),
                ))
            }
        }
        #[async_trait::async_trait]
        impl ComputerExecutor for Writer {
            async fn execute(&self, _: ComputerRequest) -> Result<ComputerOutput, ComputerFailure> {
                if self.revoke_on_reply {
                    self.revoke.cancel();
                }
                Ok(ComputerOutput {
                    result: ComputerSuccess::Completed {},
                    image: None,
                })
            }
        }
        #[async_trait::async_trait]
        impl ManagedComputerExecutor for Writer {
            fn desktop_dispatch(&self) -> &DesktopDispatch {
                &self.dispatch
            }
            async fn execute_managed(
                &self,
                request: ComputerRequest,
                _: CancellationToken,
            ) -> Result<ComputerOutput, ComputerFailure> {
                self.execute(request).await
            }
        }

        for (writable, revoked) in [(true, false), (false, false), (true, true)] {
            let dir = tempfile::tempdir().expect("home");
            Profile::lock(dir.path())
                .expect("session")
                .begin()
                .expect("durable pending");
            // Use a real read-only descriptor to make the final truncate fail.
            let profile = Profile::open(dir.path(), writable)
                .expect("lock")
                .expect("record");
            let ended = CancellationToken::new();
            let writer = Arc::new(Writer {
                dispatch: DesktopDispatch {
                    journal: Some((Arc::new(profile), ended.clone())),
                    ..Default::default()
                },
                revoke: CancellationToken::new(),
                revoke_on_reply: revoked,
            });
            let host = ComputerHost::new(writer.clone(), writer);
            let request = ComputerRequest::new(ComputerOperation::SetValue {
                target: ElementRef {
                    observation: ObservationRef {
                        window: WindowRef {
                            session: uuid::Uuid::new_v4(),
                            window: uuid::Uuid::new_v4(),
                        },
                        observation: uuid::Uuid::new_v4(),
                    },
                    element: uuid::Uuid::new_v4(),
                },
                value: "value".into(),
            })
            .expect("valid");
            let result = host
                .prepare(
                    &serde_json::to_vec(&request).expect("encode"),
                    Instant::now() + std::time::Duration::from_secs(20),
                    CancellationToken::new(),
                )
                .expect("prepare")
                .execute()
                .await;
            let unresolved = !writable || revoked;
            if unresolved {
                assert!(matches!(
                    result,
                    Err(ComputerHostError::Execution(ComputerFailure::Indeterminate))
                ));
            } else {
                assert!(result.is_ok());
            }
            assert_eq!(ended.is_cancelled(), unresolved);
            drop(host);
            assert_eq!(
                Reconciliation::needs_recovery(dir.path()).expect("check"),
                unresolved
            );
        }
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
        let root = Profile::lock(home).expect("test fixture").root.clone();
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

    #[test]
    fn last_owner_releases_even_with_a_descriptor_waiting_for_exec() {
        let dir = tempfile::tempdir().expect("home");
        let profile = Profile::lock(dir.path()).expect("lock");
        let descriptor = profile.record.try_clone().expect("duplicate");
        // A child created by another thread may have duplicated the open file
        // description but not reached exec's close-on-exec boundary yet.
        assert!(matches!(
            Profile::lock(dir.path()),
            Err(SelectionError::Busy)
        ));
        drop(profile);
        let new = Profile::lock(dir.path()).expect("last owner released its lock");
        drop(descriptor);
        assert!(matches!(
            Profile::lock(dir.path()),
            Err(SelectionError::Busy)
        ));
        drop(new);
    }
}
