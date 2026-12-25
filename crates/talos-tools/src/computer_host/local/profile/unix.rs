use std::{
    fs::{self, File, OpenOptions},
    io,
    os::unix::fs::{DirBuilderExt, FileExt, MetadataExt, OpenOptionsExt},
    path::Path,
};

pub(super) fn check_home(home: &Path) -> io::Result<()> {
    let canonical = home.canonicalize()?;
    // Darwin exposes /var and /tmp through fixed aliases under /private.
    // Accept only those exact expansions, never an arbitrary nested link.
    #[cfg(target_os = "macos")]
    if (home.starts_with("/var") || home.starts_with("/tmp"))
        && canonical
            == Path::new("/private").join(
                home.strip_prefix("/")
                    .map_err(|_| io::ErrorKind::InvalidInput)?,
            )
    {
        return Ok(());
    }
    if canonical != home {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    Ok(())
}

pub(super) fn owned_dir(path: &Path, private: bool) -> io::Result<()> {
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

pub(super) fn create_dir(parent: &Path, path: &Path, _: bool) -> io::Result<()> {
    fs::DirBuilder::new().mode(0o700).create(path)?;
    File::open(parent)?.sync_all()
}

pub(super) fn open_record(path: &Path, create: bool) -> io::Result<File> {
    let file = OpenOptions::new()
        .create(create)
        .read(true)
        .write(create)
        .truncate(false)
        .mode(0o600)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)?;
    let meta = file.metadata()?;
    if !meta.is_file()
        || meta.nlink() != 1
        || meta.uid() != rustix::process::geteuid().as_raw()
        || meta.mode() & 0o077 != 0
    {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    Ok(file)
}

pub(super) fn read_flag(record: &File, byte: &mut [u8; 1]) -> io::Result<()> {
    record.read_exact_at(byte, 0)
}
