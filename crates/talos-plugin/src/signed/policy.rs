//! Operator-owned Bundle exclusions and local revocation history (ADR-127).

mod edit;
pub use edit::{Preview, Request, apply, preview};
pub(super) use edit::{plan, publish, publish_with, reserve};

use super::{
    Error, Guard, Result,
    discovery::Exclusion,
    download::{DirectLanguage, Language},
    local, valid_store_id,
};
use schemars::JsonSchema;
use serde::de::{Error as _, MapAccess, Visitor};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, path::Path};

const LIMIT: usize = 16 * 1024;
const MAX_EXCLUSIONS: usize = 64;
pub(super) const NAME: &str = "discovery.json";
pub(super) const PENDING: &str = "discovery.pending";

#[derive(Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct Policy {
    schema_version: u8,
    #[serde(deserialize_with = "exclusions")]
    #[schemars(with = "BTreeMap<String, Exclusion>")]
    pub(super) exclusions: BTreeMap<String, Exclusion>,
    #[serde(
        default,
        deserialize_with = "revisions",
        skip_serializing_if = "Option::is_none"
    )]
    revisions: Option<Revisions>,
}

// Both exact IDs are required in schema 2. A struct also rejects duplicate keys.
#[derive(Clone, Copy, Default, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Revisions {
    #[serde(rename = "talos-language-python")]
    python: u32,
    #[serde(rename = "talos-language-rust")]
    rust: u32,
}

fn revisions<'de, D: serde::Deserializer<'de>>(
    de: D,
) -> std::result::Result<Option<Revisions>, D::Error> {
    // Missing in schema 1 is valid. Explicit null is invalid in every schema.
    Revisions::deserialize(de).map(Some)
}

impl Revisions {
    fn counter(&mut self, language: Language) -> &mut u32 {
        match language {
            Language::Rust => &mut self.rust,
            Language::Python => &mut self.python,
        }
    }
}

impl Policy {
    pub(super) fn revision(&self, language: Language) -> u32 {
        *self.revisions.unwrap_or_default().counter(language)
    }
}

fn exclusions<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> std::result::Result<BTreeMap<String, Exclusion>, D::Error> {
    struct Unique;
    impl<'de> Visitor<'de> for Unique {
        type Value = BTreeMap<String, Exclusion>;
        fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            formatter.write_str("up to 64 distinct Bundle exclusions")
        }
        fn visit_map<M: MapAccess<'de>>(
            self,
            mut map: M,
        ) -> std::result::Result<Self::Value, M::Error> {
            let mut result = BTreeMap::new();
            while let Some((id, exclusion)) = map.next_entry::<String, Exclusion>()? {
                if result.len() >= MAX_EXCLUSIONS
                    || !valid_store_id(&id)
                    || result.insert(id, exclusion).is_some()
                {
                    return Err(M::Error::custom("invalid Bundle exclusions"));
                }
            }
            Ok(result)
        }
    }
    deserializer.deserialize_map(Unique)
}

/// Read just the operator's exclusion for a language, including when no managed
/// package is installed. Never inspect publisher records or change the store.
/// An unreadable, invalid or pending policy cannot establish that use is allowed.
pub fn language_exclusion(
    root: &Path,
    language: Language,
    cancelled: impl Fn() -> bool,
) -> Result<Option<Exclusion>> {
    direct_exclusion(root, language.into(), cancelled)
}

/// Read the same operator exclusions for a direct release, without adding
/// a signed language or changing the revision counters in the policy.
pub fn direct_exclusion(
    root: &Path,
    language: DirectLanguage,
    cancelled: impl Fn() -> bool,
) -> Result<Option<Exclusion>> {
    super::guarded(Default::default(), cancelled, |guard| {
        let bytes = super::discovery::policy_input(root, guard)?;
        let policy = parse(bytes.as_deref())?;
        guard.check()?;
        Ok(policy.exclusions.get(language.id()).copied())
    })
}

pub(super) fn read(root: &Path, guard: &Guard<'_>) -> Result<Option<Vec<u8>>> {
    let path = root.join(NAME);
    if local::file(&path)? {
        return local::read(&path, LIMIT, guard).map(Some);
    }
    Ok(None)
}

pub(super) fn parse(bytes: Option<&[u8]>) -> Result<Policy> {
    let Some(bytes) = bytes else {
        return Ok(Policy {
            schema_version: 1,
            exclusions: BTreeMap::new(),
            revisions: None,
        });
    };
    // Deserialize directly first. Value conversion alone would drop duplicate fields.
    let policy: Policy = serde_json::from_slice(bytes).map_err(|_| Error::Profile)?;
    if !matches!(
        (policy.schema_version, policy.revisions),
        (1, None) | (2, Some(_))
    ) {
        return Err(Error::Profile);
    }
    super::decode::<Policy>(bytes)?;
    Ok(policy)
}
