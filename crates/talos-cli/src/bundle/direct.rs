//! One versioned GitHub Release asset per language (ADR-153).
//! A TBND is self-contained. Its structural checks cannot identify a publisher.

#[cfg(all(test, feature = "plugin-acceptance"))]
mod acceptance;
mod provider;
#[cfg(test)]
mod tests;

use super::{Language, ResolutionLimits, requests, transport::Client};
use anyhow::{Context, Result, ensure};
use std::{
    fs::{self, File},
    io::{ErrorKind, Read, Write},
    path::{Path, PathBuf},
};
use talos_plugin::{archive::PortableArchive, signed::policy};
use tokio_util::sync::CancellationToken;

pub(crate) use provider::Binding;
pub(super) const VERSION: &str = "0.3.0";
pub(super) const NOTICE: &str = "GitHub Releases, no publisher verification. The isolated WASM guest can process matching source code in future CLI and TUI sessions.";

// These prefixes are literal parts of the existing public filenames.
// Neither a release API request nor a metadata repository is needed.
fn asset(language: Language) -> (&'static str, usize) {
    match language {
        Language::Rust => (
            "c1c3d33fd89709ded2a67e18caf2bff66b175f92565afb18e58c6dac91e28210.talos-language-rust-0.3.0-portable.tbnd",
            535_922,
        ),
        Language::Python => (
            "fb58f4a4f41b1cdb7b45379abe00cfcd1ad79979577e21f7a0a074a67d9ef645.talos-language-python-0.3.0-portable.tbnd",
            430_942,
        ),
    }
}

pub(super) fn directory() -> Result<PathBuf> {
    Ok(super::store_path(&None)?.with_file_name("release-languages"))
}

// Exclusions belong to the operator. A direct download cannot override them.
// Never consult a publisher or require a signed installation.
pub(crate) fn enabled(dir: &Path, language: Language) -> Result<()> {
    let root = dir.with_file_name("bundles");
    ensure!(
        policy::language_exclusion(&root, language, || false)
            .context("cannot read local language exclusions")?
            .is_none(),
        "language excluded by local policy, review talos bundle policy"
    );
    Ok(())
}

fn path(dir: &Path, language: Language) -> PathBuf {
    dir.join(format!("{}.tbnd", language.name()))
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
    let file = options
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(lock)?;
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
    let archive =
        PortableArchive::read(bytes).map_err(|_| anyhow::anyhow!("invalid portable TBND"))?;
    let guest = archive.release_guest()?;
    ensure!(
        archive.id() == language.id() && guest.language == language.name(),
        "unexpected language package"
    );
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
    ensure!(
        info.is_file() && info.len() <= asset(language).1 as u64,
        "invalid language file"
    );
    let mut bytes = Vec::new();
    File::open(target)?
        .take(asset(language).1 as u64 + 1)
        .read_to_end(&mut bytes)?;
    ensure!(bytes.len() <= asset(language).1, "oversized language file");
    let package = decode(language, &bytes)?;
    ensure!(package.version == version, "unexpected installed version");
    Ok(Some(package))
}

pub(crate) fn inventory(dir: &Path) -> impl Iterator<Item = (Language, Result<Package>)> + '_ {
    [Language::Rust, Language::Python]
        .into_iter()
        .filter_map(|language| {
            read(dir, language, VERSION)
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
    let base = language.github_base(VERSION)?;
    client.configure((&base, None), language, VERSION)?;
    let (name, size) = asset(language);
    let deadline = tokio::time::Instant::now() + ResolutionLimits::default().timeout;
    let mut fetch = requests(&mut client, &base, false, cancel, deadline);
    install(
        dir,
        language,
        VERSION,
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
