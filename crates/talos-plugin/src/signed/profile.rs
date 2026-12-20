//! Closed ADR-117 envelope profile. TUF handles role verification and rotation.
//! Further restrict the wire format before passing any document to the backend.

use ed25519_dalek::{Signature, VerifyingKey};
use jiff::Timestamp;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use tuffet::pouf::{Json, Pouf};

use super::target::Target;
use super::{Error, Result, digest, valid_hash};

pub(super) const LIMIT: usize = 1024 * 1024;
pub(super) const ROLES: [&str; 4] = ["root", "timestamp", "snapshot", "targets"];

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct Envelope {
    pub(super) signed: Signed,
    pub(super) signatures: Vec<SignatureEntry>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct SignatureEntry {
    pub(super) keyid: String,
    pub(super) sig: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub(super) struct Signed {
    pub(super) version: u64,
    expires: String,
    spec_version: String,
    #[serde(flatten)]
    pub(super) role: Role,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "_type", rename_all = "lowercase", deny_unknown_fields)]
pub(super) enum Role {
    Root {
        consistent_snapshot: bool,
        keys: BTreeMap<String, Key>,
        roles: BTreeMap<String, Authority>,
    },
    Timestamp {
        meta: BTreeMap<String, Link>,
    },
    Snapshot {
        meta: BTreeMap<String, Link>,
    },
    Targets {
        targets: BTreeMap<String, Target>,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct Key {
    keytype: String,
    scheme: String,
    keyval: Public,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Public {
    public: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct Authority {
    pub(super) keyids: Vec<String>,
    pub(super) threshold: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub(super) struct Link {
    pub(super) version: u64,
    pub(super) length: usize,
    pub(super) hashes: Hashes,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub(super) struct Hashes {
    pub(super) sha256: String,
}

pub(super) fn canonical<T: Serialize>(data: &T) -> Result<Vec<u8>> {
    Json::canonicalize(data).map_err(|_| Error::Profile)
}

pub(super) fn fixed<const N: usize>(text: &str) -> Result<[u8; N]> {
    let mut out = [0; N];
    hex::decode_to_slice(text, &mut out).map_err(|_| Error::Profile)?;
    if hex::encode(out) != text {
        return Err(Error::Profile);
    }
    Ok(out)
}

impl Key {
    pub(super) fn verifier(&self, id: &str) -> Result<VerifyingKey> {
        if self.keytype != "ed25519" || self.scheme != "ed25519" || digest(&canonical(self)?) != id
        {
            return Err(Error::Key);
        }
        let bytes = fixed(&self.keyval.public)?;
        let key = VerifyingKey::from_bytes(&bytes).map_err(|_| Error::Key)?;
        let point = key.to_edwards();
        if key.is_weak() || point.compress().to_bytes() != bytes || !point.is_torsion_free() {
            return Err(Error::Key);
        }
        Ok(key)
    }
}

impl Link {
    pub(super) fn check_floor(&self, previous: &Self) -> Result<()> {
        if self.version < previous.version || (self.version == previous.version && self != previous)
        {
            return Err(Error::Replay);
        }
        Ok(())
    }

    pub(super) fn matches(&self, bytes: &[u8], version: u64) -> bool {
        self.version == version && self.length == bytes.len() && self.hashes.sha256 == digest(bytes)
    }
}

impl Envelope {
    pub(super) fn parse(bytes: &[u8], name: &str) -> Result<Self> {
        if bytes.len() > LIMIT || !bytes.iter().all(|b| (32..=126).contains(b)) {
            return Err(Error::Profile);
        }
        let envelope: Self = super::decode(bytes)?;
        // Re-encoding the typed document also rejects duplicates in maps,
        // alternate escapes, arrays in place of objects and trailing whitespace.
        if canonical(&envelope)? != bytes || envelope.name() != name {
            return Err(Error::Profile);
        }
        envelope.validate()?;
        Ok(envelope)
    }

    pub(super) fn name(&self) -> &'static str {
        match self.signed.role {
            Role::Root { .. } => "root",
            Role::Timestamp { .. } => "timestamp",
            Role::Snapshot { .. } => "snapshot",
            Role::Targets { .. } => "targets",
        }
    }

    pub(super) fn expiry(&self) -> Result<Timestamp> {
        let text = &self.signed.expires;
        let expires = text.parse::<Timestamp>().map_err(|_| Error::Profile)?;
        if text.len() != 20 || expires.to_string() != *text {
            return Err(Error::Profile);
        }
        Ok(expires)
    }

    pub(super) fn link(&self) -> Result<&Link> {
        let (meta, child) = match &self.signed.role {
            Role::Timestamp { meta } => (meta, "snapshot.json"),
            Role::Snapshot { meta } => (meta, "targets.json"),
            _ => return Err(Error::Profile),
        };
        let link = meta.get(child).ok_or(Error::Profile)?;
        if meta.len() != 1
            || link.version == 0
            || !(1..=LIMIT).contains(&link.length)
            || !valid_hash(&link.hashes.sha256)
        {
            return Err(Error::Profile);
        }
        Ok(link)
    }

    fn validate(&self) -> Result<()> {
        let patch = self
            .signed
            .spec_version
            .strip_prefix("1.0.")
            .ok_or(Error::Profile)?;
        if self.signed.version == 0
            || patch
                .parse::<u64>()
                .map_err(|_| Error::Profile)?
                .to_string()
                != patch
            || !(1..=16).contains(&self.signatures.len())
            || !self.signatures.windows(2).all(|s| s[0].keyid < s[1].keyid)
        {
            return Err(Error::Profile);
        }
        self.expiry()?;
        for sig in &self.signatures {
            fixed::<32>(&sig.keyid)?;
            fixed::<64>(&sig.sig)?;
        }
        match &self.signed.role {
            Role::Root {
                consistent_snapshot,
                keys,
                roles,
            } => {
                if !consistent_snapshot || roles.len() != 4 || keys.len() > 32 {
                    return Err(Error::Key);
                }
                let mut seen = BTreeSet::new();
                for role in ROLES {
                    let auth = roles.get(role).ok_or(Error::Key)?;
                    if !(1..=auth.keyids.len()).contains(&auth.threshold) || auth.keyids.len() > 8 {
                        return Err(Error::Key);
                    }
                    for id in &auth.keyids {
                        if !seen.insert(id) {
                            return Err(Error::Key);
                        }
                        keys.get(id).ok_or(Error::Key)?.verifier(id)?;
                    }
                }
                if seen.len() != keys.len() {
                    return Err(Error::Key);
                }
            }
            Role::Timestamp { .. } | Role::Snapshot { .. } => {
                self.link()?;
            }
            Role::Targets { targets } => {
                if targets.len() > 256 {
                    return Err(Error::Profile);
                }
            }
        }
        Ok(())
    }

    fn authority(&self, name: &str) -> Result<&Authority> {
        let Role::Root { roles, .. } = &self.signed.role else {
            return Err(Error::Key);
        };
        roles.get(name).ok_or(Error::Key)
    }

    // Only the latest root is retained. Check recorded target signer IDs when
    // that root issued the receipt. This cannot replace signature validation.
    pub(super) fn check_target_signers(&self, signers: &[String]) -> Result<()> {
        let role = self.authority("targets")?;
        if signers.len() < role.threshold || signers.iter().any(|id| !role.keyids.contains(id)) {
            return Err(Error::State);
        }
        Ok(())
    }

    pub(super) fn online_rotation(&self, next: &Self) -> Result<bool> {
        for name in ["timestamp", "snapshot"] {
            let old = self.authority(name)?;
            let new = next.authority(name)?;
            if old.keyids.len() != new.keyids.len()
                || old.keyids.iter().any(|id| !new.keyids.contains(id))
            {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn authorized(&self, name: &str, id: &str) -> Result<Option<VerifyingKey>> {
        let Role::Root { keys, .. } = &self.signed.role else {
            return Err(Error::Key);
        };
        if !self.authority(name)?.keyids.iter().any(|k| k == id) {
            return Ok(None);
        }
        Ok(Some(keys.get(id).ok_or(Error::Key)?.verifier(id)?))
    }

    // Check every signature, including both authorities during root rotation.
    // TrustedMetadata separately enforces old and new thresholds. A persisted
    // root can retain signatures of retired keys, checked on its first admission.
    pub(super) fn strict(&self, root: &Self, old: Option<&Self>, stored_root: bool) -> Result<()> {
        let signed = canonical(&self.signed)?;
        let mut count = 0;
        for entry in &self.signatures {
            let id = &entry.keyid;
            let verifier = if let Some(key) = root.authorized(self.name(), id)? {
                count += 1;
                key
            } else if let Some(previous) = old {
                previous.authorized("root", id)?.ok_or(Error::Signature)?
            } else if stored_root && self.name() == "root" {
                continue;
            } else {
                return Err(Error::Signature);
            };
            let signature = Signature::from_bytes(&fixed(&entry.sig)?);
            verifier
                .verify_strict(&signed, &signature)
                .map_err(|_| Error::Signature)?;
        }
        if count < root.authority(self.name())?.threshold {
            return Err(Error::Signature);
        }
        Ok(())
    }
}
