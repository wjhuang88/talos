//! One lock for the entire lifetime of the selected desktop and any pending
//! write. Never store the PID, target, value or a replayable command.
use super::SelectionError;
use std::{
    fs::File,
    io,
    path::{Path, PathBuf},
};

pub(in crate::computer_host) struct Profile {
    pub(super) root: PathBuf,
    record: File,
}

#[cfg_attr(unix, path = "profile/unix.rs")]
#[cfg_attr(windows, path = "profile/windows.rs")]
mod platform;

impl Drop for Profile {
    fn drop(&mut self) {
        // A concurrent fork can briefly retain the file description before
        // exec. Release explicitly at the last owner, just as for runtime leases.
        let _ = self.record.unlock();
    }
}

#[cfg(windows)]
pub(super) fn check_package_location(path: &Path) -> io::Result<()> {
    // The package must be on a local volume, with no junctions or streams.
    platform::check_home(path)
}

#[cfg(windows)]
pub(super) fn check_staging(path: &Path, file: &File) -> io::Result<()> {
    platform::owned_dir(path, true)?;
    platform::check_private_file(file)
}

impl Profile {
    pub(super) fn lock(home: &Path) -> Result<Self, SelectionError> {
        Self::open(home, true)?.ok_or(SelectionError::Profile)
    }

    fn open(home: &Path, create: bool) -> Result<Option<Self>, SelectionError> {
        if !home.is_absolute() {
            return Err(SelectionError::Profile);
        }
        platform::check_home(home)?;
        platform::owned_dir(home, false)?;
        let mut root = home.to_owned();
        for (name, private) in [(".talos", false), ("computer", true)] {
            let path = root.join(name);
            if create {
                match platform::create_dir(&root, &path, private) {
                    Ok(()) => {}
                    Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                    Err(error) => return Err(error.into()),
                }
            }
            match platform::owned_dir(&path, private) {
                Err(e) if !create && e.kind() == io::ErrorKind::NotFound => return Ok(None),
                result => result?,
            }
            root = path;
        }
        let record = match platform::open_record(&root.join("pending"), create) {
            Err(e) if !create && e.kind() == io::ErrorKind::NotFound => return Ok(None),
            result => result?,
        };
        if record.metadata()?.len() > 1 {
            return Err(SelectionError::Profile);
        }
        record.try_lock().map_err(|_| SelectionError::Busy)?;
        let profile = Self { root, record };
        #[cfg(unix)]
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
                platform::read_flag(&self.record, &mut byte)?;
                if byte == [0] {
                    return Ok(true);
                }
                Err(io::ErrorKind::InvalidData.into())
            }
            _ => Err(io::ErrorKind::InvalidData.into()),
        }
    }
    fn write_flag(&self) -> io::Result<()> {
        // On Windows extending a file does not specify the new bytes.
        #[cfg(windows)]
        {
            use std::os::windows::fs::FileExt;
            if self.record.seek_write(&[0], 0)? != 1 {
                return Err(io::ErrorKind::WriteZero.into());
            }
        }
        #[cfg(unix)]
        self.record.set_len(1)?;
        self.record.sync_all()
    }
    pub(super) fn begin(&self) -> io::Result<()> {
        if self.pending()? {
            return Err(io::ErrorKind::AlreadyExists.into());
        }
        self.write_flag()
    }
    pub(in crate::computer_host) fn settle(&self) -> io::Result<()> {
        self.record.set_len(0)?;
        if let Err(error) = self.record.sync_all() {
            // Preserve the conservative state even if the filesystem went away.
            let _ = self.write_flag();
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
pub(super) fn test_home() -> (tempfile::TempDir, PathBuf) {
    let root = tempfile::tempdir().expect("fixture");
    let home = root.path().join("home");
    // A CI scratch volume may grant other users write access by default.
    platform::create_dir(root.path(), &home, true).expect("private home");
    (root, home)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    #[test]
    fn interrupted_writes_survive_reopen_and_require_exclusive_reconciliation() {
        let (_root, dir) = test_home();
        let home = dir.as_path();
        let profile = Profile::lock(home).expect("test fixture");
        assert!(!profile.pending().expect("test fixture"));
        profile.begin().expect("test fixture");
        assert!(profile.begin().is_err());
        assert!(matches!(
            Reconciliation::pending(home),
            Err(SelectionError::Busy)
        ));
        // Windows file locks also exclude reads through a second handle.
        #[cfg(unix)]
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
        let (_root, dir) = test_home();
        let home = dir.as_path();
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
        #[cfg(unix)]
        std::os::unix::fs::symlink("absent", &path).expect("invalid link");
        #[cfg(windows)]
        fs::create_dir(&path).expect("invalid record");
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

        let target = ElementRef {
            observation: ObservationRef {
                window: WindowRef {
                    session: uuid::Uuid::new_v4(),
                    window: uuid::Uuid::new_v4(),
                },
                observation: uuid::Uuid::new_v4(),
            },
            element: uuid::Uuid::new_v4(),
        };
        for op in [
            ComputerOperation::SetValue {
                target: target.clone(),
                value: "value".into(),
            },
            ComputerOperation::TypeText {
                observation: target.observation.clone(),
                text: "x".into(),
            },
            ComputerOperation::InvokeElement(target),
        ] {
            let request = ComputerRequest::new(op).expect("valid");
            for (writable, revoked) in [(true, false), (false, false), (true, true)] {
                let (_root, dir) = test_home();
                Profile::lock(dir.as_path())
                    .expect("session")
                    .begin()
                    .expect("durable pending");
                // Use a real read-only descriptor to make the final truncate fail.
                let profile = Profile::open(dir.as_path(), writable)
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
                    Reconciliation::needs_recovery(dir.as_path()).expect("check"),
                    unresolved
                );
            }
        }
    }

    #[test]
    fn malformed_records_cannot_be_ignored_or_cleared() {
        let (_root, dir) = test_home();
        let path = Profile::lock(dir.as_path())
            .expect("lock")
            .root
            .join("pending");
        for invalid in [b"?".as_slice(), &[0, 0]] {
            fs::write(&path, invalid).expect("write");
            assert!(matches!(
                Reconciliation::pending(dir.as_path()),
                Err(SelectionError::Profile)
            ));
            assert_eq!(fs::read(&path).expect("record"), invalid);
        }
    }

    #[test]
    fn reject_a_second_link_to_the_record() {
        let (_root, dir) = test_home();
        let root = Profile::lock(dir.as_path()).expect("lock").root.clone();
        fs::hard_link(root.join("pending"), root.join("link")).expect("test fixture");
        assert!(Profile::lock(dir.as_path()).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn reject_aliases_and_non_private_state() {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let (_root, dir) = test_home();
        let home = dir.as_path();
        let root = Profile::lock(home).expect("test fixture").root.clone();
        fs::set_permissions(&root, fs::Permissions::from_mode(0o755)).expect("test fixture");
        assert!(Profile::lock(home).is_err());
        fs::set_permissions(&root, fs::Permissions::from_mode(0o700)).expect("test fixture");
        fs::remove_file(root.join("pending")).expect("test fixture");
        symlink(root.join("link"), root.join("pending")).expect("test fixture");
        assert!(Profile::lock(home).is_err());
        symlink(home, root.join("alias")).expect("test fixture");
        assert!(Profile::lock(&root.join("alias")).is_err());
    }

    #[test]
    fn last_owner_releases_even_with_a_descriptor_waiting_for_exec() {
        let (_root, dir) = test_home();
        let profile = Profile::lock(dir.as_path()).expect("lock");
        let descriptor = profile.record.try_clone().expect("duplicate");
        // A child created by another thread may have duplicated the open file
        // description but not reached exec's close-on-exec boundary yet.
        assert!(matches!(
            Profile::lock(dir.as_path()),
            Err(SelectionError::Busy)
        ));
        drop(profile);
        let new = Profile::lock(dir.as_path()).expect("last owner released its lock");
        drop(descriptor);
        assert!(matches!(
            Profile::lock(dir.as_path()),
            Err(SelectionError::Busy)
        ));
        drop(new);
    }
}
