//! Static native inspection (ADR-136) and explicit local Computer selection (ADR-155).

use super::{
    ArchiveError, Asset, Failure, MAX_ARCHIVE_BYTES, PLATFORMS, Result, container, parse_manifest,
    valid_id, valid_version,
};
use schemars::JsonSchema;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, fs, io::Read, path::Path, time::Instant};

mod executable;

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Manifest {
    schema_version: u32,
    bundle: Bundle,
    components: Vec<Component>,
    #[serde(default)]
    assets: Vec<Asset>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Bundle {
    id: String,
    version: String,
    host_protocol_min: u32,
    host_protocol_max: u32,
    target: String,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Component {
    id: String,
    capability: String,
    capability_version: String,
    carrier: String,
    abi: u32,
    target: String,
    entry: String,
    size: usize,
    digest: String,
    #[serde(default)]
    resources: Vec<Resource>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Resource {
    id: String,
    role: String,
    lifetime: String,
    target: String,
    entry: String,
    size: usize,
    digest: String,
}

/// Return the complete static report for one local schema 4 file (ADR-136).
///
/// The expected triple is an assertion about this file only. A successful
/// inspection does not authenticate a publisher or grant execution authority.
/// Use an operator-controlled local directory and a regular file, free of
/// concurrent changes. A final symlink is rejected.
pub fn inspect_native(path: &Path, target: &str, cancelled: impl Fn() -> bool) -> Result<String> {
    let start = Instant::now();
    let limit = crate::ResolutionLimits::default().timeout;
    let check = || {
        if cancelled() || start.elapsed() >= limit {
            return Err(ArchiveError(
                "TBND validation cancelled or timed out".into(),
                Failure::Cancelled,
            ));
        }
        Ok(())
    };
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        check()?;
        let &platform = PLATFORMS
            .iter()
            .find(|p| p.3 == target)
            .ok_or_else(|| ArchiveError::unsupported("unsupported native target".into()))?;
        if path.extension().is_none_or(|s| s != "tbnd") {
            return Err(invalid_file());
        }
        let bytes = read_local(path, MAX_ARCHIVE_BYTES, invalid_file, &check)?;
        check()?;
        inspect(&bytes, platform, &check)
    }))
    .map_err(|_| ArchiveError::invalid("archive validation dependency panicked".into()))?
}

fn invalid_file() -> ArchiveError {
    ArchiveError::invalid("expected a regular local .tbnd file".into())
}

pub(super) fn valid_capability(name: &str) -> bool {
    name.len() <= 128 && name.split('.').all(valid_id) && name.split('.').next() != Some("language")
}

pub(super) fn read_local<E>(
    path: &Path,
    limit: usize,
    invalid: impl Fn() -> E,
    check: &dyn Fn() -> std::result::Result<(), E>,
) -> std::result::Result<Vec<u8>, E> {
    #[cfg(windows)]
    {
        use std::path::{Component, Prefix};
        for part in path.components() {
            match part {
                Component::Prefix(p)
                    if !matches!(p.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_)) =>
                {
                    return Err(invalid());
                }
                Component::Normal(name) if name.as_encoded_bytes().contains(&b':') => {
                    return Err(invalid());
                }
                _ => {}
            }
        }
    }
    let info = fs::symlink_metadata(path).map_err(|_| invalid())?;
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const REPARSE_POINT: u32 = 0x400;
        if info.file_attributes() & REPARSE_POINT != 0 {
            return Err(invalid());
        }
    }
    if !info.is_file() || info.len() > limit as u64 {
        return Err(invalid());
    }
    let mut input = fs::File::open(path).map_err(|_| invalid())?;
    let opened = input.metadata().map_err(|_| invalid())?;
    if !opened.is_file() || opened.len() != info.len() {
        return Err(invalid());
    }
    let mut bytes = vec![0; opened.len() as usize];
    for chunk in bytes.chunks_mut(64 * 1024) {
        check()?;
        input.read_exact(chunk).map_err(|_| invalid())?;
    }
    check()?;
    if input.read(&mut [0]).map_err(|_| invalid())? != 0 {
        return Err(invalid());
    }
    Ok(bytes)
}

type Platform = (&'static str, &'static str, &'static str, &'static str);

fn inspect(bytes: &[u8], platform: Platform, check: &dyn Fn() -> Result<()>) -> Result<String> {
    let manifest = validate(bytes, platform, check, &|_| true, executable::matches)?.manifest;
    let mut hash = Sha256::new();
    for chunk in bytes.chunks(64 * 1024) {
        check()?;
        hash.update(chunk);
    }
    let report = manifest.report(hash);
    check()?;
    Ok(report)
}

// Called under the signed operation's dependency and deadline boundary.
// Discard the executable contents before returning component identities.
#[cfg(feature = "signed-bundles")]
pub(crate) fn read_native(
    bytes: &[u8],
    target: &str,
    id: &str,
    version: &str,
    cancelled: &dyn Fn() -> bool,
    reserve: &dyn Fn(usize) -> bool,
) -> Result<Vec<String>> {
    let check = || {
        if cancelled() {
            return Err(ArchiveError(
                "TBND validation cancelled or timed out".into(),
                Failure::Cancelled,
            ));
        }
        Ok(())
    };
    check()?;
    let &platform = PLATFORMS
        .iter()
        .find(|p| p.3 == target)
        .ok_or_else(|| ArchiveError::unsupported("unsupported native target".into()))?;
    let manifest = validate(bytes, platform, &check, reserve, executable::matches)?.manifest;
    if manifest.bundle.id != id || manifest.bundle.version != version {
        return Err(ArchiveError::invalid(
            "native release identity mismatch".into(),
        ));
    }
    Ok(manifest.components.into_iter().map(|c| c.id).collect())
}

struct Verified {
    manifest: Manifest,
    files: std::collections::BTreeMap<String, Vec<u8>>,
}

fn computer_platform(os: &str, arch: &str, abi: &str) -> Option<Platform> {
    // Static inspection also supports Windows arm64. No session build is
    // qualified for that build target.
    if os == "windows" && arch != "x86_64" {
        return None;
    }
    PLATFORMS
        .iter()
        .copied()
        .find(|p| (p.0, p.1, p.2) == (os, arch, abi))
}

fn build_platform() -> Option<Platform> {
    let abi = if cfg!(target_env = "gnu") {
        "gnu"
    } else if cfg!(target_env = "musl") {
        "musl"
    } else if cfg!(target_env = "msvc") {
        "msvc"
    } else if cfg!(all(target_os = "macos", target_env = "")) {
        ""
    } else {
        return None;
    };
    computer_platform(std::env::consts::OS, std::env::consts::ARCH, abi)
}

/// Exact local Computer target for this Talos build, independent of downloads,
/// OS permissions or device availability. Never infer it from the input file.
pub fn computer_target() -> Option<&'static str> {
    build_platform().map(|p| p.3)
}

/// Expected package for one explicit local Computer selection (ADR-159).
/// Never derive this choice from a package, model or workspace.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[non_exhaustive]
pub enum ComputerPackageTarget {
    /// Require the exact build target, including its ABI.
    #[default]
    Host,
    /// Require a same-CPU static musl helper on 64-bit little-endian Linux GNU.
    /// This selects a separate executable only. There is no fallback to GNU.
    StaticMusl,
    /// Explicit 0.2.0 action profile for local Windows x64 MSVC tasks (ADR-169).
    /// This build cannot be substituted for the legacy session package.
    WindowsActions,
    /// Explicit semantic-only 0.2.0 task package (ADR-176). Linux GNU and
    /// musl hosts both require static musl. macOS requires a native build.
    /// Always require the same CPU. There is no fallback or download.
    UnixActions,
    /// Full v1 actions on Windows x64 MSVC.
    WindowsVisual,
    /// Full v1 actions on native macOS.
    MacVisual,
    /// Full v1 actions on local X11 with a same-CPU static musl helper.
    X11Visual,
    /// Full v1 actions on native Sway Wayland with a same-CPU static musl helper.
    WaylandVisual,
}

impl ComputerPackageTarget {
    /// Whether this selector requires the task-only 0.2.0 action profile.
    pub fn is_actions(self) -> bool {
        self.requires_visual() || matches!(self, Self::WindowsActions | Self::UnixActions)
    }

    /// Require the complete ordered twelve-operation receipt (ADR-178).
    pub fn requires_visual(self) -> bool {
        matches!(
            self,
            Self::WindowsVisual | Self::MacVisual | Self::X11Visual | Self::WaylandVisual
        )
    }

    /// Whether this route may negotiate window images after consent.
    pub fn supports_vision(self) -> bool {
        self.requires_visual() || self == Self::WindowsActions
    }

    fn resolve(self, host: Platform) -> Option<Platform> {
        match (self, host) {
            (Self::Host, _) => Some(host),
            (Self::WindowsActions | Self::WindowsVisual, ("windows", "x86_64", "msvc", _)) => {
                Some(host)
            }
            (Self::UnixActions | Self::MacVisual, ("macos", "x86_64" | "aarch64", "", _))
                if cfg!(all(target_pointer_width = "64", target_endian = "little")) =>
            {
                Some(host)
            }
            (
                Self::UnixActions | Self::X11Visual | Self::WaylandVisual,
                ("linux", arch @ ("x86_64" | "aarch64"), "gnu" | "musl", _),
            )
            | (Self::StaticMusl, ("linux", arch @ ("x86_64" | "aarch64"), "gnu", _))
                if cfg!(all(target_pointer_width = "64", target_endian = "little")) =>
            {
                computer_platform("linux", arch, "musl")
            }
            _ => None,
        }
    }
}

/// Checked local Computer image. The target check grants no execution rights.
#[non_exhaustive]
pub struct ComputerPackage {
    /// Actual host build, independent of the file.
    pub host_target: &'static str,
    /// Target checked against the bundle, component and executable.
    pub package_target: &'static str,
    /// Exact executable bytes covered by validation.
    pub executable: Vec<u8>,
}

/// Return only the checked executable from an operator-selected local Computer
/// TBND. The caller must independently trust the build, stable local directory
/// and lowercase SHA-256 of the entire file. This grants no execution rights.
/// Never use this API for discovery, automatic activation or publisher trust.
pub fn read_computer_package(
    path: &Path,
    sha256: &str,
    cancelled: impl Fn() -> bool,
) -> Result<Vec<u8>> {
    read_computer_package_for(path, sha256, ComputerPackageTarget::Host, cancelled)
        .map(|package| package.executable)
}

/// Check one trusted local Computer package for an explicit host-selected target.
///
/// The caller must apply the same path, build trust and whole-file digest
/// requirements as [read_computer_package]. Static ELF checks cannot establish
/// publisher identity or prove which libc was used to build the program.
pub fn read_computer_package_for(
    path: &Path,
    sha256: &str,
    target: ComputerPackageTarget,
    cancelled: impl Fn() -> bool,
) -> Result<ComputerPackage> {
    let (host, platform, executable) =
        read_selected(path, sha256, LocalHelper::Computer(target), cancelled)?;
    Ok(ComputerPackage {
        host_target: host.3,
        package_target: platform.3,
        executable,
    })
}

/// Verify the operator-selected Browser fixture and return only the checked image.
/// The caller must trust the local build and directory, and supply an independently
/// checked whole-file digest. This grants no permission to run the helper.
pub fn read_browser_package(
    path: &Path,
    sha256: &str,
    cancelled: impl Fn() -> bool,
) -> Result<Vec<u8>> {
    read_selected(path, sha256, LocalHelper::Browser, cancelled).map(|(_, _, image)| image)
}

#[derive(Clone, Copy)]
enum LocalHelper {
    Computer(ComputerPackageTarget),
    Browser,
}

fn read_selected(
    path: &Path,
    sha256: &str,
    helper: LocalHelper,
    cancelled: impl Fn() -> bool,
) -> Result<(Platform, Platform, Vec<u8>)> {
    let (name, id, capability, version) = match helper {
        LocalHelper::Computer(_) => ("Computer", "talos-computer", "computer", "1.0.0"),
        LocalHelper::Browser => ("Browser", "talos-browser", "browser", "2.0.0"),
    };
    let start = Instant::now();
    let limit = crate::ResolutionLimits::default().timeout;
    let check = || {
        if cancelled() || start.elapsed() >= limit {
            return Err(ArchiveError(
                format!("{name} package validation interrupted"),
                Failure::Cancelled,
            ));
        }
        Ok(())
    };
    let invalid = || ArchiveError::invalid(format!("expected the selected local {name} package"));
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        check()?;
        let host = build_platform()
            .ok_or_else(|| ArchiveError::unsupported(format!("unsupported {name} platform")))?;
        let platform = match helper {
            LocalHelper::Computer(target) => target.resolve(host),
            LocalHelper::Browser
                if matches!(host, ("linux", "x86_64", "gnu" | "musl", _))
                    && cfg!(all(target_pointer_width = "64", target_endian = "little")) =>
            {
                computer_platform("linux", "x86_64", "musl")
            }
            LocalHelper::Browser => None,
        }
        .ok_or_else(|| ArchiveError::unsupported(format!("unsupported {name} package target")))?;
        let check_image = match helper {
            LocalHelper::Computer(ComputerPackageTarget::UnixActions) if platform.0 == "linux" => {
                executable::static_musl
            }
            LocalHelper::Computer(
                ComputerPackageTarget::Host
                | ComputerPackageTarget::WindowsVisual
                | ComputerPackageTarget::MacVisual
                | ComputerPackageTarget::WindowsActions
                | ComputerPackageTarget::UnixActions,
            ) => executable::matches,
            LocalHelper::Computer(
                ComputerPackageTarget::StaticMusl
                | ComputerPackageTarget::X11Visual
                | ComputerPackageTarget::WaylandVisual,
            )
            | LocalHelper::Browser => executable::static_musl,
        };
        if !path.is_absolute()
            || path.extension().is_none_or(|s| s != "tbnd")
            || sha256.len() != 64
            || !sha256.bytes().all(|b| matches!(b,b'0'..=b'9'|b'a'..=b'f'))
        {
            return Err(invalid());
        }
        let bytes = read_local(path, MAX_ARCHIVE_BYTES, invalid_file, &check)?;
        let mut hash = Sha256::new();
        for chunk in bytes.chunks(64 * 1024) {
            check()?;
            hash.update(chunk);
        }
        if format!("{:x}", hash.finalize()) != sha256 {
            return Err(invalid());
        }
        let Verified {
            manifest,
            mut files,
        } = validate(&bytes, platform, &check, &|_| true, check_image)?;
        let [component] = manifest.components.as_slice() else {
            return Err(invalid());
        };
        let bundle_version = match helper {
            LocalHelper::Computer(target) if target.is_actions() => "0.2.0",
            _ => "0.1.0",
        };
        if manifest.bundle.id != id
            || manifest.bundle.version != bundle_version
            || manifest.bundle.host_protocol_max != 1
            || component.id != manifest.bundle.id
            || component.capability != capability
            || component.capability_version != version
            || component.abi != 1
            || !component.resources.is_empty()
            || files.len() != 3
            || ["assets/license", "assets/third-party-notices.txt"]
                .iter()
                .any(|name| files.get(*name).is_none_or(Vec::is_empty))
        {
            return Err(invalid());
        }
        check()?;
        Ok((
            host,
            platform,
            files.remove(&component.entry).ok_or_else(invalid)?,
        ))
    }))
    .map_err(|_| invalid())?
}

fn validate(
    bytes: &[u8],
    platform: Platform,
    check: &dyn Fn() -> Result<()>,
    reserve: &dyn Fn(usize) -> bool,
    check_image: fn(&[u8], Platform) -> bool,
) -> Result<Verified> {
    let (text, frame) = container::split(bytes)?;
    let manifest: Manifest = parse_manifest(text)?;
    check()?;
    manifest.check(platform)?;
    let entries = manifest
        .components
        .iter()
        .flat_map(|c| {
            std::iter::once((&c.entry, c.size, &c.digest))
                .chain(c.resources.iter().map(|r| (&r.entry, r.size, &r.digest)))
        })
        .chain(
            manifest
                .assets
                .iter()
                .map(|a| (&a.entry, a.size, &a.digest)),
        );
    super::reserve_expansion(
        text.len(),
        entries.clone().map(|(_, size, _)| size),
        reserve,
    )?;
    let files = container::read_entries(entries, text.len(), frame, check)?;
    for (name, data) in &files {
        check()?;
        if name.starts_with("plugins/") && !check_image(data, platform) {
            return Err(ArchiveError::invalid(format!(
                "{name}: invalid executable or target mismatch"
            )));
        }
    }
    check()?;
    Ok(Verified { manifest, files })
}

impl Manifest {
    fn check(&self, (os, _, _, target): Platform) -> Result<()> {
        let b = &self.bundle;
        if self.schema_version != 4 || self.components.is_empty() {
            return Err(ArchiveError::unsupported(
                "expected native schema 4 with at least one component".into(),
            ));
        }
        if b.target != target
            || !valid_id(&b.id)
            || !valid_version(&b.version)
            || b.host_protocol_min != 1
            || b.host_protocol_max < 1
        {
            return Err(ArchiveError::invalid(
                "invalid native bundle identity, protocol or target".into(),
            ));
        }
        let suffix = if os == "windows" { ".exe" } else { "" };
        let mut ids = BTreeSet::new();
        let mut capabilities = BTreeSet::new();
        for c in &self.components {
            if !valid_id(&c.id)
                || !ids.insert(&c.id)
                || !valid_capability(&c.capability)
                || !capabilities.insert(&c.capability)
                || !valid_version(&c.capability_version)
                || c.carrier != "helper"
                || c.abi == 0
                || c.target != target
                || c.size == 0
                || c.entry != format!("plugins/{}/helper{suffix}", c.id)
            {
                return Err(ArchiveError::invalid(
                    "invalid or duplicate native component".into(),
                ));
            }
            let mut resources = BTreeSet::new();
            for r in &c.resources {
                if !valid_id(&r.id)
                    || !resources.insert(&r.id)
                    || !matches!(
                        (r.role.as_str(), r.lifetime.as_str()),
                        ("cli", "request") | ("service", "session")
                    )
                    || r.target != target
                    || r.size == 0
                    || r.entry != format!("plugins/{}/bin/{}{suffix}", c.id, r.id)
                {
                    return Err(ArchiveError::invalid(
                        "invalid or duplicate native resource".into(),
                    ));
                }
            }
        }
        if self.assets.iter().any(|a| !a.entry.starts_with("assets/")) {
            return Err(ArchiveError::invalid("invalid asset path".into()));
        }
        Ok(())
    }

    fn report(self, hash: Sha256) -> String {
        let b = self.bundle;
        let mut report = format!(
            "static-only publisher=unverified {} {} {} sha256:{:x}\n",
            b.id,
            b.version,
            b.target,
            hash.finalize()
        );
        for c in self.components {
            report.push_str(&format!(
                "component {} {} {} ABI {} {} {} {}\n",
                c.id, c.capability, c.capability_version, c.abi, c.entry, c.size, c.digest
            ));
            for r in c.resources {
                report.push_str(&format!(
                    "resource {} {} {} {} {} {} {}\n",
                    c.id, r.id, r.role, r.lifetime, r.entry, r.size, r.digest
                ));
            }
        }
        for a in self.assets {
            report.push_str(&format!("asset {} {} {}\n", a.entry, a.size, a.digest));
        }
        report
    }
}

#[cfg(test)]
pub(crate) mod tests;
