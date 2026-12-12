//! Offline, explicit Bundle installation with atomic staging.

use sha2::{Digest, Sha256};
use std::path::Path;

use crate::{BundleManifest, CompatibleManifest, ManifestError, parse_compatible_manifest};

#[derive(Debug, thiserror::Error)]
pub enum InstallError {
    #[error("bundle manifest: {0}")]
    Manifest(#[from] ManifestError),
    #[error("filesystem: {0}")]
    Io(#[from] std::io::Error),
    #[error("bundle source must be a directory")]
    NotDirectory,
    #[error("legacy Plugin manifests require explicit migration before installation")]
    LegacyManifest,
    #[error("bundle artifact is missing: {0}")]
    MissingArtifact(String),
    #[error("bundle artifact digest mismatch")]
    DigestMismatch,
    #[error("bundle installation cancelled or timed out")]
    Cancelled,
}

/// Finalize the SHA-256 of an artifact and compare it with its manifest digest.
pub fn verify_artifact_digest(hasher: Sha256, expected: &str) -> Result<(), InstallError> {
    if format!("sha256:{:x}", hasher.finalize()) != expected {
        return Err(InstallError::DigestMismatch);
    }
    Ok(())
}

/// Validate and atomically install a manually supplied Bundle directory.
///
/// The source must contain a versioned `manifest.toml` and its declared artifact.
/// When the manifest contains a SHA-256 digest, the artifact bytes are checked
/// before staging. Existing installations are left untouched on validation
/// failure. Installation copies files only; it never loads, activates,
/// registers, resolves, or grants permissions to a Plugin.
pub fn install_bundle(source: &Path, destination: &Path) -> Result<BundleManifest, InstallError> {
    install_bundle_with_guard(source, destination, || false)
}

/// Install a Bundle while checking a caller-owned cancellation/deadline guard at I/O boundaries.
pub fn install_bundle_with_guard(
    source: &Path,
    destination: &Path,
    mut guard: impl FnMut() -> bool,
) -> Result<BundleManifest, InstallError> {
    if !source.is_dir() {
        return Err(InstallError::NotDirectory);
    }
    let source_abs = source.canonicalize()?;
    if destination.exists() && destination.canonicalize()? == source_abs {
        return Err(InstallError::NotDirectory);
    }
    let text = std::fs::read_to_string(source.join("manifest.toml"))?;
    let manifest = match parse_compatible_manifest(&text)? {
        CompatibleManifest::Bundle(bundle) => bundle,
        CompatibleManifest::Legacy(_) => return Err(InstallError::LegacyManifest),
    };
    let artifact = source.join(&manifest.bundle.artifact);
    if !artifact.is_file() {
        return Err(InstallError::MissingArtifact(manifest.bundle.artifact));
    }
    if let Some(expected) = manifest.bundle.digest.as_deref() {
        if guard() {
            return Err(InstallError::Cancelled);
        }
        let mut file = std::fs::File::open(&artifact)?;
        let mut hasher = Sha256::new();
        let mut chunk = [0u8; 64 * 1024];
        loop {
            let count = std::io::Read::read(&mut file, &mut chunk)?;
            if count == 0 {
                break;
            }
            hasher.update(&chunk[..count]);
            if guard() {
                return Err(InstallError::Cancelled);
            }
        }
        verify_artifact_digest(hasher, expected)?;
    }
    let stage = destination.with_extension("staging");
    if let Some(parent) = destination.parent() {
        std::fs::create_dir_all(parent)?;
    }
    if stage.exists() {
        std::fs::remove_dir_all(&stage)?;
    }
    copy_tree(source, &stage, &mut guard)?;
    let backup = destination.with_extension("backup");
    if backup.exists() {
        std::fs::remove_dir_all(&backup)?;
    }
    if destination.exists() {
        std::fs::rename(destination, &backup)?;
    }
    if let Err(error) = std::fs::rename(&stage, destination) {
        // Best-effort restoration keeps a previously working installation
        // available when the final replacement cannot be committed.
        if backup.exists() && !destination.exists() {
            let _ = std::fs::rename(&backup, destination);
        }
        let _ = std::fs::remove_dir_all(&stage);
        return Err(error.into());
    }
    if backup.exists() {
        std::fs::remove_dir_all(backup)?;
    }
    Ok(manifest)
}

fn copy_tree(
    source: &Path,
    destination: &Path,
    guard: &mut impl FnMut() -> bool,
) -> Result<(), std::io::Error> {
    if guard() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::Interrupted,
            "cancelled",
        ));
    }
    std::fs::create_dir_all(destination)?;
    for entry in std::fs::read_dir(source)? {
        let entry = entry?;
        let target = destination.join(entry.file_name());
        let file_type = entry.file_type()?;
        if file_type.is_symlink() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "bundle symlinks are not permitted",
            ));
        }
        if file_type.is_dir() {
            copy_tree(&entry.path(), &target, guard)?;
        } else {
            let mut input = std::fs::File::open(entry.path())?;
            let mut output = std::fs::File::create(target)?;
            let mut buffer = [0u8; 64 * 1024];
            loop {
                let count = std::io::Read::read(&mut input, &mut buffer)?;
                if count == 0 {
                    break;
                }
                std::io::Write::write_all(&mut output, &buffer[..count])?;
                if guard() {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::Interrupted,
                        "cancelled",
                    ));
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn digest_failure_preserves_existing_destination() {
        let root = std::env::temp_dir().join(format!("talos-i260-{}", std::process::id()));
        let source = root.join("source");
        let destination = root.join("installed");
        fs::create_dir_all(&source).expect("test fixture operation");
        fs::create_dir_all(&destination).expect("test fixture operation");
        fs::write(destination.join("sentinel"), "old").expect("test fixture operation");
        fs::write(source.join("bundle.wasm"), "actual").expect("test fixture operation");
        fs::write(source.join("manifest.toml"), "schema_version=1\n[bundle]\nname=\"b\"\nversion=\"1.0.0\"\ncarrier=\"wasm\"\nartifact=\"bundle.wasm\"\ndigest=\"sha256:0000000000000000000000000000000000000000000000000000000000000000\"").expect("test fixture operation");
        assert!(matches!(
            install_bundle(&source, &destination),
            Err(InstallError::DigestMismatch)
        ));
        assert_eq!(
            fs::read_to_string(destination.join("sentinel")).expect("test fixture operation"),
            "old"
        );
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn bundle_install_preserves_language_provider_declaration_without_activation() {
        let root =
            std::env::temp_dir().join(format!("talos-provider-install-{}", std::process::id()));
        let source = root.join("source");
        let destination = root.join("installed");
        fs::create_dir_all(&source).expect("test fixture operation");
        fs::write(source.join("provider.wasm"), b"wasm").expect("test fixture operation");
        fs::write(source.join("manifest.toml"), "schema_version=1\n[bundle]\nname=\"b\"\nversion=\"1.0.0\"\ncarrier=\"wasm\"\nartifact=\"provider.wasm\"\n[language_provider]\nlanguage=\"rust\"\nartifact=\"provider.wasm\"").expect("test fixture operation");
        let installed = install_bundle(&source, &destination).expect("test fixture operation");
        assert_eq!(
            installed
                .language_provider
                .expect("test fixture operation")
                .language,
            "rust"
        );
        assert!(destination.join("manifest.toml").is_file());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn valid_bundle_installs_and_repeats_deterministically() {
        let root = std::env::temp_dir().join(format!("talos-i260-ok-{}", std::process::id()));
        let source = root.join("source");
        let destination = root.join("installed");
        fs::create_dir_all(source.join("artifacts")).expect("test fixture operation");
        fs::write(source.join("artifacts/main.wasm"), b"wasm").expect("test fixture operation");
        fs::write(source.join("manifest.toml"), "schema_version=1\n[bundle]\nname=\"b\"\nversion=\"1.0.0\"\ncarrier=\"wasm\"\nartifact=\"artifacts/main.wasm\"").expect("test fixture operation");
        let first = install_bundle(&source, &destination).expect("test fixture operation");
        assert_eq!(first.bundle.name, "b");
        assert_eq!(
            fs::read(destination.join("artifacts/main.wasm")).expect("test fixture operation"),
            b"wasm"
        );
        let second = install_bundle(&source, &destination).expect("test fixture operation");
        assert_eq!(second.bundle.version, first.bundle.version);
        let _ = fs::remove_dir_all(root);
    }

    #[cfg(unix)]
    #[test]
    fn symlink_in_bundle_is_rejected_before_replacement() {
        let root = std::env::temp_dir().join(format!("talos-i260-link-{}", std::process::id()));
        let source = root.join("source");
        let destination = root.join("installed");
        fs::create_dir_all(&source).expect("test fixture operation");
        fs::create_dir_all(&destination).expect("test fixture operation");
        fs::write(destination.join("sentinel"), "old").expect("test fixture operation");
        fs::write(source.join("bundle.wasm"), b"wasm").expect("test fixture operation");
        fs::write(source.join("manifest.toml"), "schema_version=1\n[bundle]\nname=\"b\"\nversion=\"1.0.0\"\ncarrier=\"wasm\"\nartifact=\"bundle.wasm\"").expect("test fixture operation");
        std::os::unix::fs::symlink(destination.join("sentinel"), source.join("escape"))
            .expect("test fixture operation");
        assert!(matches!(
            install_bundle(&source, &destination),
            Err(InstallError::Io(_))
        ));
        assert_eq!(
            fs::read_to_string(destination.join("sentinel")).expect("test fixture operation"),
            "old"
        );
        let _ = fs::remove_dir_all(root);
    }
}
