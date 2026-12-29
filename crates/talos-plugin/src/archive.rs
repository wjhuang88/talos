//! Static, offline validation of portable and native TBND files (ADR-118, ADR-136).
//! A validated archive carries no publisher trust or execution authority.

use schemars::JsonSchema;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use talos_text::{LanguageId, wasm_provider::validate_abi_version};

mod container;
mod module;
mod native;
mod protocol;
#[cfg(feature = "signed-bundles")]
pub(crate) use native::read_native;
#[cfg(all(test, feature = "signed-bundles"))]
pub(crate) use native::tests::native_fixture;
pub use native::{
    ComputerPackage, ComputerPackageTarget, computer_target, inspect_native, read_browser_package,
    read_computer_package, read_computer_package_for,
};
pub use protocol::live::{BrowserProtocol, BrowserReply, ComputerProtocol, ComputerReply};
pub use protocol::{ProtocolError, check_protocol};
#[cfg(test)]
pub(crate) mod tests;

/// Maximum length of the complete encoded TBND file in bytes.
pub const MAX_ARCHIVE_BYTES: usize = 128 * 1024 * 1024;

// Keep the allowlist tied to build facts. Never infer the ABI from a file
// name or a program found on PATH.
pub(crate) const PLATFORMS: &[(&str, &str, &str, &str)] = &[
    ("linux", "x86_64", "gnu", "x86_64-unknown-linux-gnu"),
    ("linux", "aarch64", "gnu", "aarch64-unknown-linux-gnu"),
    ("linux", "x86_64", "musl", "x86_64-unknown-linux-musl"),
    ("linux", "aarch64", "musl", "aarch64-unknown-linux-musl"),
    ("macos", "x86_64", "", "x86_64-apple-darwin"),
    ("macos", "aarch64", "", "aarch64-apple-darwin"),
    ("windows", "x86_64", "msvc", "x86_64-pc-windows-msvc"),
    ("windows", "aarch64", "msvc", "aarch64-pc-windows-msvc"),
];

/// Failure to validate the container, manifest, or one of its entries.
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct ArchiveError(String, Failure);

#[derive(Debug)]
enum Failure {
    Invalid,
    Unsupported,
    Limit,
    Cancelled,
}

fn reserve_expansion(
    manifest_len: usize,
    mut sizes: impl Iterator<Item = usize>,
    reserve: &dyn Fn(usize) -> bool,
) -> Result<()> {
    let expanded = sizes
        .try_fold(manifest_len, usize::checked_add)
        .ok_or_else(|| ArchiveError::invalid("expanded TBND size overflow".into()))?;
    if !reserve(expanded) {
        return Err(ArchiveError(
            "expanded data budget exhausted".into(),
            Failure::Limit,
        ));
    }
    Ok(())
}

impl ArchiveError {
    fn invalid(message: String) -> Self {
        Self(message, Failure::Invalid)
    }

    fn unsupported(message: String) -> Self {
        Self(message, Failure::Unsupported)
    }

    #[cfg(feature = "signed-bundles")]
    pub(crate) fn signed(self, discovery: bool) -> crate::signed::Error {
        use crate::signed::Error;
        match self.1 {
            Failure::Limit => Error::Limit,
            Failure::Cancelled => Error::Cancelled,
            Failure::Unsupported if discovery => Error::Unsupported,
            _ => Error::Archive,
        }
    }
}

type Result<T> = std::result::Result<T, ArchiveError>;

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
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Asset {
    entry: String,
    size: usize,
    digest: String,
}

/// An intact in-memory language archive. No files are extracted or instantiated.
pub struct PortableArchive {
    bundle: Bundle,
    components: Vec<(Component, Vec<u8>)>,
    assets: BTreeMap<String, Vec<u8>>,
}

/// Read-only view of a checked language component and its exact module bytes.
pub struct LanguageComponent<'a> {
    /// Stable plugin identifier from the archive.
    pub id: &'a str,
    /// Canonical language suffix of the capability.
    pub language: &'a str,
    /// Declared ABI, to be compared with the isolated runtime probe.
    pub abi: u32,
    /// The declared relative path inside the archive.
    pub entry: &'a str,
    /// SHA-256 of the uncompressed module.
    pub digest: &'a str,
    /// The content validated against the declaration.
    pub bytes: &'a [u8],
}

impl PortableArchive {
    /// Inspect an explicit TBND file without running code, installing it or verifying a publisher.
    pub fn read(bytes: &[u8]) -> Result<Self> {
        let start = std::time::Instant::now();
        let timeout = crate::ResolutionLimits::default().timeout;
        Self::read_guarded(bytes, &|| start.elapsed() >= timeout)
    }

    /// Apply the same checks as [`Self::read`], rejecting a different manifest
    /// version before expanding the payload. This does not verify its origin.
    pub fn read_version(bytes: &[u8], expected: &str) -> Result<Self> {
        let start = std::time::Instant::now();
        let timeout = crate::ResolutionLimits::default().timeout;
        Self::read_checked(
            bytes,
            &|| start.elapsed() >= timeout,
            &|_| true,
            Some(expected),
        )
    }

    pub(crate) fn read_guarded(bytes: &[u8], cancelled: &dyn Fn() -> bool) -> Result<Self> {
        Self::read_metered(bytes, cancelled, &|_| true)
    }

    pub(crate) fn read_metered(
        bytes: &[u8],
        cancelled: &dyn Fn() -> bool,
        reserve: &dyn Fn(usize) -> bool,
    ) -> Result<Self> {
        Self::read_checked(bytes, cancelled, reserve, None)
    }

    fn read_checked(
        bytes: &[u8],
        cancelled: &dyn Fn() -> bool,
        reserve: &dyn Fn(usize) -> bool,
        expected: Option<&str>,
    ) -> Result<Self> {
        if bytes.len() > MAX_ARCHIVE_BYTES {
            return Err(ArchiveError::invalid("archive exceeds 128 MiB".into()));
        }
        let check = || {
            if cancelled() {
                return Err(ArchiveError(
                    "TBND validation cancelled or timed out".into(),
                    Failure::Cancelled,
                ));
            }
            Ok(())
        };
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            Self::validate(bytes, &check, reserve, expected)
        }))
        .map_err(|_| ArchiveError::invalid("archive validation dependency panicked".into()))?
    }

    /// Return the Bundle ID shared by all providers.
    pub fn id(&self) -> &str {
        &self.bundle.id
    }

    /// Return the Bundle release version.
    pub fn version(&self) -> &str {
        &self.bundle.version
    }

    /// Iterate without giving earlier declarations selection priority.
    pub fn components(&self) -> impl Iterator<Item = LanguageComponent<'_>> {
        self.components
            .iter()
            .map(|(component, bytes)| LanguageComponent {
                id: &component.id,
                language: &component.capability["language.".len()..],
                abi: component.abi,
                entry: &component.entry,
                digest: &component.digest,
                bytes,
            })
    }

    /// Check the stricter single-guest release profile without running code.
    /// Require one ABI 2 module with a constant version export, no start
    /// function, bounded initial memory and both nonempty legal assets.
    /// The caller must still check the expected ID, language and version.
    pub fn release_guest(&self) -> Result<LanguageComponent<'_>> {
        let mut entries = self.components();
        let guest = entries
            .next()
            .ok_or_else(|| ArchiveError::invalid("missing guest".into()))?;
        if guest.id != self.id()
            || guest.abi != 2
            || entries.next().is_some()
            || !self
                .assets()
                .map(|(name, data)| (name, data.is_empty()))
                .eq([
                    ("assets/license", false),
                    ("assets/third-party-notices.txt", false),
                ])
            || !matches!(
                std::panic::catch_unwind(|| module::release_abi(guest.bytes)),
                Ok(Ok(true))
            )
        {
            return Err(ArchiveError::unsupported(
                "incompatible release guest".into(),
            ));
        }
        Ok(guest)
    }

    /// Iterate over verified, inert assets such as licenses and notices.
    pub fn assets(&self) -> impl Iterator<Item = (&str, &[u8])> {
        self.assets
            .iter()
            .map(|(name, bytes)| (name.as_str(), bytes.as_slice()))
    }

    fn validate(
        bytes: &[u8],
        check: &dyn Fn() -> Result<()>,
        reserve: &dyn Fn(usize) -> bool,
        expected: Option<&str>,
    ) -> Result<Self> {
        check()?;
        let (text, frame) = container::split(bytes)?;
        let manifest = parse(text)?;
        check()?;
        if expected.is_some_and(|version| manifest.bundle.version != version) {
            return Err(ArchiveError::unsupported("unexpected TBND version".into()));
        }
        // Account for the full declaration even if a later entry or frame fails.
        let sizes = manifest
            .components
            .iter()
            .map(|c| c.size)
            .chain(manifest.assets.iter().map(|a| a.size));
        reserve_expansion(text.len(), sizes, reserve)?;
        let mut ids = BTreeSet::new();
        let mut capabilities = BTreeSet::new();
        for c in &manifest.components {
            check()?;
            if !valid_id(&c.id) || !ids.insert(c.id.clone()) {
                return Err(ArchiveError::invalid(
                    "invalid or duplicate plugin ID".into(),
                ));
            }
            let language = c.capability.strip_prefix("language.").unwrap_or_default();
            if !valid_id(language)
                || LanguageId::parse(language).is_none_or(|id| id.as_str() != language)
                || c.capability_version != "1.0.0"
                || !capabilities.insert(c.capability.clone())
            {
                return Err(ArchiveError::invalid(format!(
                    "{}: invalid or duplicate language capability",
                    c.id
                )));
            }
            if c.carrier != "wasm" || c.target != "portable" {
                return Err(ArchiveError::unsupported(format!(
                    "{}: unsupported carrier, target or entry",
                    c.id
                )));
            }
            if c.entry != format!("plugins/{}/provider.wasm", c.id) {
                return Err(ArchiveError::invalid(format!(
                    "{}: unsupported carrier, target or entry",
                    c.id
                )));
            }
            validate_abi_version(c.abi)
                .map_err(|why| ArchiveError::unsupported(format!("{}: {why}", c.id)))?;
        }
        if manifest
            .assets
            .iter()
            .any(|a| !a.entry.starts_with("assets/"))
        {
            return Err(ArchiveError::invalid("invalid asset path".into()));
        }
        let mut assets = container::read(&manifest, text.len(), frame, check)?;
        let mut components = Vec::new();
        for c in manifest.components {
            let data = assets
                .remove(&c.entry)
                .ok_or_else(|| ArchiveError::invalid("missing component".into()))?;
            check()?;
            module::check(&data, c.abi)
                .map_err(|e| ArchiveError(format!("{}: {}", c.id, e.0), e.1))?;
            components.push((c, data));
        }
        check()?;
        Ok(Self {
            bundle: manifest.bundle,
            components,
            assets,
        })
    }
}

fn parse_manifest<T: serde::de::DeserializeOwned + JsonSchema>(bytes: &[u8]) -> Result<T> {
    let text = std::str::from_utf8(bytes)
        .map_err(|_| ArchiveError::invalid("manifest is not UTF-8".into()))?;
    let value: toml::Value = toml::from_str(text)
        .map_err(|_| ArchiveError::invalid("malformed or duplicate manifest declaration".into()))?;
    let schema = serde_json::to_value(schemars::schema_for!(T))
        .map_err(|_| ArchiveError::invalid("failed to encode archive schema".into()))?;
    let json = serde_json::to_value(&value)
        .map_err(|_| ArchiveError::invalid("invalid manifest value".into()))?;
    let validator = jsonschema::validator_for(&schema)
        .map_err(|_| ArchiveError::invalid("invalid archive schema".into()))?;
    if let Err(error) = validator.validate(&json) {
        return Err(ArchiveError::invalid(format!(
            "manifest schema mismatch at {}",
            error.instance_path()
        )));
    }
    value
        .try_into()
        .map_err(|_| ArchiveError::invalid("invalid archive manifest".into()))
}

fn parse(bytes: &[u8]) -> Result<Manifest> {
    let manifest: Manifest = parse_manifest(bytes)?;
    let b = &manifest.bundle;
    if manifest.schema_version != 3 {
        return Err(ArchiveError::unsupported(
            "expected schema 3 with at least one component".into(),
        ));
    }
    if manifest.components.is_empty() {
        return Err(ArchiveError::invalid(
            "expected schema 3 with at least one component".into(),
        ));
    }
    if !valid_id(&b.id) || !valid_version(&b.version) {
        return Err(ArchiveError::invalid("invalid bundle ID or version".into()));
    }
    if b.host_protocol_min != 1 || b.host_protocol_max < 1 {
        return Err(ArchiveError::unsupported(
            "unsupported host protocol range".into(),
        ));
    }
    Ok(manifest)
}

pub(crate) fn valid_id(id: &str) -> bool {
    id.len() <= 64 && !id.contains('.') && container::safe_path(id) && !id.contains('/')
}

pub(crate) fn valid_version(version: &str) -> bool {
    version.split('.').count() == 3
        && version.split('.').all(|p| {
            (p == "0" || !p.starts_with('0'))
                && p.bytes().all(|c| c.is_ascii_digit())
                && p.parse::<u64>().is_ok()
        })
}
