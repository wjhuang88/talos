//! One versioned GitHub Release asset per language (ADR-153).
//! A TBND is self-contained. Its structural checks cannot identify a publisher.

#[cfg(all(test, feature = "plugin-acceptance"))]
mod acceptance;
mod provider;
#[cfg(test)]
mod tests;

use super::{ResolutionLimits, requests, transport::Client};
use anyhow::{Context, Result, ensure};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{ErrorKind, Read, Write},
    path::{Path, PathBuf},
};
use talos_plugin::signed::download::DirectLanguage as Language;
use talos_plugin::{archive::PortableArchive, signed::policy};
use tokio_util::sync::CancellationToken;

pub(crate) use provider::Binding;
#[cfg(test)]
const VERSION: &str = Language::Rust.version();
pub(super) const NOTICE: &str = "GitHub Releases, no publisher verification. The isolated WASM guest can process matching source code in future CLI and TUI sessions.";

pub(super) fn directory() -> Result<PathBuf> {
    Ok(super::store_path(&None)?.with_file_name("release-languages"))
}

// Exclusions belong to the operator. A direct download cannot override them.
// Never consult a publisher or require a signed installation.
pub(crate) fn enabled(dir: &Path, language: Language) -> Result<()> {
    let root = dir.with_file_name("bundles");
    ensure!(
        policy::direct_exclusion(&root, language, || false)
            .context("cannot read local language exclusions")?
            .is_none(),
        "language excluded by local policy, review talos bundle policy"
    );
    Ok(())
}

fn path(dir: &Path, language: Language) -> PathBuf {
    dir.join(format!("{}.tbnd", language.name()))
}

#[cfg(windows)]
const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;

// Stable std on Windows exposes reparse attributes but not the link count.
// The cap-std metadata must come from an open file for nlink to be available.
#[cfg(windows)]
fn check_windows_file(file: &File) -> Result<()> {
    use cap_fs_ext::MetadataExt;
    use std::os::windows::fs::MetadataExt as _;
    let info = file.metadata()?;
    ensure!(
        info.is_file() && info.file_attributes() & 0x400 == 0,
        "unexpected language file"
    );
    let links = std::panic::catch_unwind(|| {
        cap_std::fs::Metadata::from_file(file).map(|meta| meta.nlink())
    })
    .map_err(|_| anyhow::anyhow!("language file link count unavailable"))??;
    ensure!(links == 1, "unexpected linked file");
    Ok(())
}

fn metadata(path: &Path) -> Result<Option<fs::Metadata>> {
    let info = match fs::symlink_metadata(path) {
        Ok(info) => info,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.into()),
    };
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        ensure!(
            info.file_attributes() & 0x400 == 0,
            "unexpected reparse point"
        );
        if info.is_file() {
            use std::os::windows::fs::OpenOptionsExt;
            const FILE_READ_ATTRIBUTES: u32 = 0x80;
            let file = File::options()
                .access_mode(FILE_READ_ATTRIBUTES)
                .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
                .open(path)?;
            check_windows_file(&file)?;
        }
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        ensure!(
            !info.is_file() || info.nlink() == 1,
            "unexpected linked file"
        );
        ensure!(
            info.mode() & 0o022 == 0,
            "language storage is writable by others"
        );
    }
    ensure!(
        info.is_file() || info.is_dir(),
        "unexpected link or special file"
    );
    Ok(Some(info))
}

// The user's home is the boundary. Never follow project configuration or
// archive paths. Only create the two fixed directories on an explicit add.
fn check_dir(dir: &Path, create: bool) -> Result<bool> {
    ensure!(dir.is_absolute(), "expected an absolute language directory");
    if !create && fs::symlink_metadata(dir).is_err_and(|e| e.kind() == ErrorKind::NotFound) {
        return Ok(false);
    }
    for part in [dir.parent().context("missing profile")?, dir] {
        if create {
            let mut builder = fs::DirBuilder::new();
            builder.recursive(false);
            #[cfg(unix)]
            {
                use std::os::unix::fs::DirBuilderExt;
                builder.mode(0o700);
            }
            if let Err(e) = builder.create(part)
                && e.kind() != ErrorKind::AlreadyExists
            {
                return Err(e.into());
            }
        }
        let Some(info) = metadata(part)? else {
            return Ok(false);
        };
        ensure!(info.is_dir(), "expected a language directory");
    }
    Ok(true)
}

fn writer(dir: &Path, language: Language) -> Result<File> {
    let lock = dir.join(format!("{}.lock", language.name()));
    ensure!(
        metadata(&lock)?.is_none_or(|m| m.is_file()),
        "invalid language lock"
    );
    let mut options = File::options();
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.custom_flags(FILE_FLAG_OPEN_REPARSE_POINT);
    }
    let file = options
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(lock)?;
    #[cfg(windows)]
    check_windows_file(&file)?;
    file.try_lock()
        .context("another language update is in progress")?;
    Ok(file)
}

pub(super) fn remove(dir: &Path, language: Language) -> Result<()> {
    if !check_dir(dir, false)? {
        return Ok(());
    }
    let _lock = writer(dir, language)?;
    let target = path(dir, language);
    if let Some(info) = metadata(&target)? {
        ensure!(info.is_file(), "expected a regular TBND file");
        fs::remove_file(target)?;
    }
    Ok(())
}

pub(crate) struct Package {
    pub(crate) version: String,
    wasm: Vec<u8>,
}

fn decode(language: Language, bytes: &[u8]) -> Result<Package> {
    // Check the exact public releases before decompressing, including on
    // restart. Keep the previews' existing version and admission rules.
    let module = language.module_pin();
    if module.is_some() {
        let (file, size) = language.asset();
        let (digest, _) = file.split_once('.').context("missing archive pin")?;
        ensure!(
            bytes.len() == size && hex::encode(Sha256::digest(bytes)) == digest,
            "expected the pinned {} {} archive",
            language.name(),
            language.version()
        );
    }
    let archive =
        PortableArchive::read(bytes).map_err(|_| anyhow::anyhow!("invalid portable TBND"))?;
    let guest = archive.release_guest()?;
    ensure!(
        archive.id() == language.id() && guest.language == language.name(),
        "unexpected language package"
    );
    if let Some((digest, size)) = module {
        ensure!(
            guest.bytes.len() == size && guest.digest == digest,
            "unexpected {} module",
            language.name()
        );
    }
    Ok(Package {
        version: archive.version().to_owned(),
        wasm: guest.bytes.to_vec(),
    })
}

fn read(dir: &Path, language: Language, version: &str) -> Result<Option<Package>> {
    if !check_dir(dir, false)? {
        return Ok(None);
    }
    let target = path(dir, language);
    let Some(info) = metadata(&target)? else {
        return Ok(None);
    };
    let bytes = read_bytes(&target, info, language.asset().1)?;
    let package = decode(language, &bytes)?;
    ensure!(package.version == version, "unexpected installed version");
    Ok(Some(package))
}

fn read_bytes(path: &Path, info: fs::Metadata, limit: usize) -> Result<Vec<u8>> {
    ensure!(
        info.is_file() && info.len() <= limit as u64,
        "invalid language file"
    );
    let mut options = File::options();
    options.read(true);
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.custom_flags(FILE_FLAG_OPEN_REPARSE_POINT);
    }
    let input = options.open(path)?;
    let opened = input.metadata()?;
    ensure!(
        opened.is_file() && opened.len() == info.len(),
        "language file changed"
    );
    #[cfg(windows)]
    check_windows_file(&input)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        ensure!(
            opened.dev() == info.dev() && opened.ino() == info.ino() && opened.nlink() == 1,
            "language file changed"
        );
    }
    let mut bytes = Vec::new();
    input.take(limit as u64 + 1).read_to_end(&mut bytes)?;
    ensure!(bytes.len() as u64 == info.len(), "language file changed");
    Ok(bytes)
}

pub(super) fn restore(
    dir: &Path,
    language: Language,
    from: &Path,
    cancel: &CancellationToken,
) -> Result<()> {
    ensure!(
        language.module_pin().is_some(),
        "--from-file requires a pinned language release"
    );
    // Reject remote Windows device paths and alternate streams before I/O.
    #[cfg(windows)]
    for part in from.components() {
        use std::path::{Component, Prefix};
        match part {
            Component::Prefix(p)
                if !matches!(p.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_)) =>
            {
                anyhow::bail!("expected a local language archive");
            }
            Component::Normal(name) if name.as_encoded_bytes().contains(&b':') => {
                anyhow::bail!("expected a regular language archive");
            }
            _ => {}
        }
    }
    let check = || {
        ensure!(!cancel.is_cancelled(), "language install cancelled");
        Ok(())
    };
    check()?;
    install(
        dir,
        language,
        language.version(),
        || {
            let info = metadata(from)?.context("missing local language archive")?;
            read_bytes(from, info, language.asset().1)
        },
        check,
    )
}

pub(crate) fn inventory(dir: &Path) -> impl Iterator<Item = (Language, Result<Package>)> + '_ {
    Language::ALL.iter().copied().filter_map(|language| {
        read(dir, language, language.version())
            .transpose()
            .map(|package| (language, package))
    })
}

pub(super) fn add<G>(
    dir: &Path,
    language: Language,
    mut client: Client,
    cancel: &CancellationToken,
    permit: impl FnOnce() -> Result<G>,
) -> Result<()> {
    let version = language.version();
    let base = language.github_base(version)?;
    client.configure((&base, None), language, version)?;
    let (name, size) = language.asset();
    let deadline = tokio::time::Instant::now() + ResolutionLimits::default().timeout;
    let mut fetch = requests(&mut client, &base, false, cancel, deadline);
    install(
        dir,
        language,
        version,
        || {
            let bytes =
                fetch(&base, &format!("targets/{name}"), size)?.context("missing release asset")?;
            ensure!(bytes.len() == size, "incomplete release asset");
            Ok(bytes)
        },
        || {
            let guard = permit()?;
            ensure!(
                !cancel.is_cancelled() && tokio::time::Instant::now() < deadline,
                "language install cancelled"
            );
            Ok(guard)
        },
    )
}

// Readers see either complete file and hold their own checked bytes for
// the session. Serialize only writers of the same language, including removal.
fn install<G>(
    dir: &Path,
    language: Language,
    version: &str,
    fetch: impl FnOnce() -> Result<Vec<u8>>,
    permit: impl FnOnce() -> Result<G>,
) -> Result<()> {
    ensure!(check_dir(dir, true)?, "language directory unavailable");
    let _lock = writer(dir, language)?;
    let target = path(dir, language);
    ensure!(
        metadata(&target)?.is_none_or(|m| m.is_file()),
        "invalid language destination"
    );
    enabled(dir, language)?;
    let bytes = fetch()?;
    ensure!(
        decode(language, &bytes)?.version == version,
        "wrong release version"
    );
    let mut temp = tempfile::NamedTempFile::new_in(dir)?;
    temp.write_all(&bytes)?;
    temp.as_file().sync_all()?;
    enabled(dir, language)?;
    let _guard = permit()?;
    temp.persist(target).map_err(|e| e.error)?;
    Ok(())
}
