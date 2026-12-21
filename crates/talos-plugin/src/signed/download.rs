//! Explicit one-language retrieval (ADR-119 and ADR-129). This module does no networking.
//! The application must enforce the approved HTTPS origin, public address
//! policy, deadline and response limits on every call, including root probes.

use super::{
    Error, Intent, Origin, Preview, Repository, Result, Selection, apply_with, guarded, plan_with,
};
use crate::{ResolutionLimits, archive::PortableArchive};
use serde::Serialize;
use std::path::Path;

pub(super) const MAX_HISTORY: u64 = 64;
pub mod mirror;

pub(super) trait Fetch {
    fn get(
        &mut self,
        path: &str,
        limit: usize,
        guard: &super::Guard<'_>,
    ) -> Result<Option<Vec<u8>>>;

    fn switched(&self) -> bool {
        false
    }
}

impl<F: FnMut(&str, usize) -> Result<Option<Vec<u8>>>> Fetch for F {
    fn get(&mut self, path: &str, limit: usize, _: &super::Guard<'_>) -> Result<Option<Vec<u8>>> {
        self(path, limit)
    }
}

/// Independent package identities supported by this operator command.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    /// The portable Rust guest.
    Rust,
    /// The portable Python guest.
    Python,
}

impl Language {
    const SUPPORTED: [Self; 2] = [Self::Rust, Self::Python];

    /// Match an exact canonical download name without expanding aliases or verifying trust.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::SUPPORTED.into_iter().find(|lang| lang.name() == name)
    }

    /// Stable Bundle ID and expected sole component ID.
    pub fn id(self) -> &'static str {
        match self {
            Self::Rust => "talos-language-rust",
            Self::Python => "talos-language-python",
        }
    }

    /// Stable GitHub Releases asset base for an exact numeric tag (ADR-138).
    /// This identifies a location only. Authenticate the publisher separately.
    pub fn github_base(self, version: &str) -> Result<String> {
        super::target::version(version)?;
        Ok(format!(
            "https://github.com/wjhuang88/talos-plugins/releases/download/bundle-{}-v{version}/",
            self.id()
        ))
    }

    pub(super) fn for_id(id: &str) -> Result<Self> {
        Self::SUPPORTED
            .into_iter()
            .find(|lang| lang.id() == id)
            .ok_or(Error::Identity)
    }

    /// Canonical language name accepted by the download and session commands.
    pub fn name(self) -> &'static str {
        match self {
            Self::Rust => "rust",
            Self::Python => "python",
        }
    }
}

/// An operator-selected repository and an independently authenticated initial pin.
pub struct Request<'a> {
    /// Absolute private installation root.
    pub root: &'a Path,
    /// Canonical HTTPS repository base with a trailing slash.
    pub base: &'a str,
    /// Exactly one supported language.
    pub language: Language,
    /// Exact numeric three-part version.
    pub version: &'a str,
    /// Lowercase SHA-256 of the independently trusted first root file.
    pub pin: &'a str,
}

impl<'a> Request<'a> {
    fn intent(&self) -> Result<Intent<'a>> {
        validate_base(self.base)?;
        Ok(Intent {
            root: self.root,
            source: Origin::Https(self.base),
            mirror: None,
            id: self.language.id(),
            pin: self.pin,
            action: super::Action::Install(self.version),
        })
    }
}

// A strict subset of canonical URL syntax is also required when reading
// persisted provenance. Never normalize userinfo, escapes or dot segments.
pub(super) fn validate_base(base: &str) -> Result<()> {
    let (host, path) = base
        .strip_prefix("https://")
        .and_then(|s| s.split_once('/'))
        .ok_or(Error::Endpoint)?;
    if base.len() > 2048
        || host.len() > 253
        || !host.contains('.')
        || host == "home.arpa"
        || !host
            .rsplit('.')
            .next()
            .is_some_and(|tld| tld.len() >= 2 && tld.bytes().all(|b| b.is_ascii_lowercase()))
        || host.split('.').any(|label| {
            label.is_empty()
                || label.len() > 63
                || label.starts_with('-')
                || label.ends_with('-')
                || !label
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        })
        || [
            ".localhost",
            ".local",
            ".internal",
            ".home.arpa",
            ".onion",
            ".invalid",
            ".example",
            ".test",
        ]
        .iter()
        .any(|suffix| host.ends_with(suffix))
        || (!path.is_empty()
            && (!path.ends_with('/')
                || path.split_terminator('/').any(|part| {
                    matches!(part, "" | "." | "..")
                        || !part
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
                })))
    {
        return Err(Error::Endpoint);
    }
    Ok(())
}

#[derive(Serialize)]
pub(super) struct Binding {
    domain: &'static str,
    language: Language,
    component_id: &'static str,
    capability: String,
    carrier: &'static str,
    abi: u32,
    target: &'static str,
    file: Option<String>,
}

impl Binding {
    pub(super) fn new(id: &str, selection: Option<&Selection>, paired: bool) -> Result<Self> {
        let language = Language::for_id(id)?;
        Ok(Self {
            domain: if paired {
                "talos.language-download.mirror.v1"
            } else {
                "talos.language-download.v1"
            },
            language,
            component_id: language.id(),
            capability: format!("language.{}", language.name()),
            carrier: "wasm",
            abi: 2,
            target: "portable",
            file: selection.map(|s| format!("targets/{}", s.current.release.filename())),
        })
    }
}

pub(super) fn check_language(archive: &PortableArchive) -> Result<()> {
    let lang = Language::for_id(archive.id())?;
    // PortableArchive already requires WASM, capability 1.0.0, portable
    // target, canonical entry, verified module structure and every digest.
    let mut components = archive.components();
    let guest = components.next().ok_or(Error::Identity)?;
    if components.next().is_some()
        || guest.id != archive.id()
        || guest.language != lang.name()
        || guest.abi != 2
        || !archive
            .assets()
            .map(|(name, data)| (name, data.is_empty()))
            .eq([
                ("assets/license", false),
                ("assets/third-party-notices.txt", false),
            ])
    {
        return Err(Error::Identity);
    }
    Ok(())
}

/// Authenticate metadata only. The fetch callback receives a repository-relative
/// name and byte ceiling. Return None only for a confirmed HTTP 404. Run on a
/// blocking worker. Never convert this result into approval without human review.
pub fn preview<'a>(
    request: &Request<'a>,
    limits: ResolutionLimits,
    cancelled: impl Fn() -> bool,
    mut fetch: impl FnMut(&str, usize) -> Result<Option<Vec<u8>>>,
) -> Result<Preview<'a>> {
    guarded(limits, cancelled, |guard| {
        Ok(plan_with(
            &request.intent()?,
            &mut Repository::Https(&mut fetch),
            guard,
        )?
        .preview)
    })
}

/// Verify fresh evidence, compare explicit consent before and under the lock,
/// then reuse or fetch the selected file and install it inactive. The same
/// callback contract as [preview] applies for the entire operation.
pub fn apply(
    request: &Request<'_>,
    approval: &str,
    limits: ResolutionLimits,
    cancelled: impl Fn() -> bool,
    mut fetch: impl FnMut(&str, usize) -> Result<Option<Vec<u8>>>,
) -> Result<()> {
    guarded(limits, cancelled, |guard| {
        apply_with(
            &request.intent()?,
            approval,
            &mut Repository::Https(&mut fetch),
            guard,
        )
    })
}
