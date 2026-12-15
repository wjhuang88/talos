//! Operator-owned Bundle exclusions. Editing policy never changes an installation or session.

mod edit;
pub use edit::{Preview, Request, apply, preview};
pub(super) use edit::{plan, publish};

use super::{Error, Guard, Result, discovery::Exclusion, local, valid_store_id};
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
struct Policy {
    schema_version: u8,
    #[serde(deserialize_with = "exclusions")]
    #[schemars(with = "BTreeMap<String, Exclusion>")]
    exclusions: BTreeMap<String, Exclusion>,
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

pub(super) fn read(root: &Path, guard: &Guard<'_>) -> Result<Option<Vec<u8>>> {
    let path = root.join(NAME);
    if local::file(&path)? {
        return local::read(&path, LIMIT, guard).map(Some);
    }
    Ok(None)
}

pub(super) fn parse(bytes: Option<&[u8]>) -> Result<BTreeMap<String, Exclusion>> {
    let Some(bytes) = bytes else {
        return Ok(BTreeMap::new());
    };
    // Deserialize directly first. Value conversion alone would drop duplicate fields.
    let policy: Policy = serde_json::from_slice(bytes).map_err(|_| Error::Profile)?;
    if policy.schema_version != 1 {
        return Err(Error::Profile);
    }
    super::decode::<Policy>(bytes)?;
    Ok(policy.exclusions)
}
