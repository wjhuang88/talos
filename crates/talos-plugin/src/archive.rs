//! Static, offline validation of the portable language ZIP profile (ADR-116).
//! A validated archive carries no publisher trust or execution authority.

use crate::install::verify_artifact_digest;
use schemars::JsonSchema;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use talos_text::{LanguageId, wasm_provider::validate_abi_version};

mod container;
mod module;
#[cfg(test)]
mod tests;

/// Maximum length of the complete encoded ZIP in bytes.
pub const MAX_ARCHIVE_BYTES: usize = 128 * 1024 * 1024;

/// Failure to validate the container, manifest, or one of its entries.
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct ArchiveError(String);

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
    digest: String,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Asset {
    entry: String,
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
    /// Inspect an explicit ZIP without running code, installing it or verifying a publisher.
    pub fn read(bytes: &[u8]) -> Result<Self> {
        if bytes.len() > MAX_ARCHIVE_BYTES {
            return Err(ArchiveError("archive exceeds 128 MiB".into()));
        }
        std::panic::catch_unwind(|| Self::validate(bytes))
            .map_err(|_| ArchiveError("archive validation dependency panicked".into()))?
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

    /// Iterate over verified, inert assets such as licenses and notices.
    pub fn assets(&self) -> impl Iterator<Item = (&str, &[u8])> {
        self.assets
            .iter()
            .map(|(name, bytes)| (name.as_str(), bytes.as_slice()))
    }

    fn validate(bytes: &[u8]) -> Result<Self> {
        let mut files = container::read(bytes)?;
        let text = files
            .remove("manifest.toml")
            .ok_or_else(|| ArchiveError("missing root manifest.toml".into()))?;
        let manifest = parse(&text)?;
        let mut ids = BTreeSet::new();
        let mut capabilities = BTreeSet::new();
        let mut components = Vec::new();
        for c in manifest.components {
            if !valid_id(&c.id) || !ids.insert(c.id.clone()) {
                return Err(ArchiveError("invalid or duplicate plugin ID".into()));
            }
            let language = c.capability.strip_prefix("language.").unwrap_or_default();
            if !valid_id(language)
                || LanguageId::parse(language).is_none_or(|id| id.as_str() != language)
                || c.capability_version != "1.0.0"
                || !capabilities.insert(c.capability.clone())
            {
                return Err(ArchiveError(format!(
                    "{}: invalid or duplicate language capability",
                    c.id
                )));
            }
            if c.carrier != "wasm"
                || c.target != "portable"
                || c.entry != format!("plugins/{}/provider.wasm", c.id)
            {
                return Err(ArchiveError(format!(
                    "{}: unsupported carrier, target or entry",
                    c.id
                )));
            }
            validate_abi_version(c.abi).map_err(|why| ArchiveError(format!("{}: {why}", c.id)))?;
            let data = take_verified(&mut files, &c.entry, &c.digest)?;
            components.push((c, data));
        }
        let mut assets = BTreeMap::new();
        for asset in manifest.assets {
            if !asset.entry.starts_with("assets/") || !container::safe_path(&asset.entry) {
                return Err(ArchiveError("invalid asset path".into()));
            }
            let data = take_verified(&mut files, &asset.entry, &asset.digest)?;
            assets.insert(asset.entry, data);
        }
        if let Some(name) = files.keys().next() {
            return Err(ArchiveError(format!("undeclared archive entry: {name}")));
        }
        for (c, data) in &components {
            module::check(data, c.abi).map_err(|why| ArchiveError(format!("{}: {why}", c.id)))?;
        }
        Ok(Self {
            bundle: manifest.bundle,
            components,
            assets,
        })
    }
}

fn parse(bytes: &[u8]) -> Result<Manifest> {
    let text =
        std::str::from_utf8(bytes).map_err(|_| ArchiveError("manifest is not UTF-8".into()))?;
    let value: toml::Value = toml::from_str(text)
        .map_err(|_| ArchiveError("malformed or duplicate manifest declaration".into()))?;
    let schema = serde_json::to_value(schemars::schema_for!(Manifest))
        .map_err(|_| ArchiveError("failed to encode archive schema".into()))?;
    let json =
        serde_json::to_value(&value).map_err(|_| ArchiveError("invalid manifest value".into()))?;
    let validator = jsonschema::validator_for(&schema)
        .map_err(|_| ArchiveError("invalid archive schema".into()))?;
    if let Err(error) = validator.validate(&json) {
        return Err(ArchiveError(format!(
            "manifest schema mismatch at {}",
            error.instance_path()
        )));
    }
    let manifest: Manifest = value
        .try_into()
        .map_err(|_| ArchiveError("invalid archive manifest".into()))?;
    let b = &manifest.bundle;
    if manifest.schema_version != 2 || manifest.components.is_empty() {
        return Err(ArchiveError(
            "expected schema 2 with at least one component".into(),
        ));
    }
    if !valid_id(&b.id) || !valid_version(&b.version) {
        return Err(ArchiveError("invalid bundle ID or version".into()));
    }
    if b.host_protocol_min != 1 || b.host_protocol_max < 1 {
        return Err(ArchiveError("unsupported host protocol range".into()));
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

fn take_verified(
    files: &mut BTreeMap<String, Vec<u8>>,
    path: &str,
    digest: &str,
) -> Result<Vec<u8>> {
    let bytes = files
        .remove(path)
        .ok_or_else(|| ArchiveError(format!("missing or duplicate entry: {path}")))?;
    verify_artifact_digest(Sha256::new_with_prefix(&bytes), digest)
        .map_err(|_| ArchiveError(format!("{path}: digest mismatch")))?;
    Ok(bytes)
}
