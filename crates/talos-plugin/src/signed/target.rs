//! Whole-index checks and host-specific lookup. Native execution is out of scope.

use super::{
    Error, Guard, Result,
    profile::{Envelope, Hashes, Role},
    valid_hash,
};
use crate::archive::{MAX_ARCHIVE_BYTES, PLATFORMS, PortableArchive, valid_version};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub(super) struct Target {
    pub(super) length: usize,
    pub(super) hashes: Hashes,
    pub(super) custom: Identity,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub(super) struct Identity {
    schema_version: u8,
    pub(super) bundle_id: String,
    pub(super) version: String,
    pub(super) target: String,
}

fn platform(os: &str, arch: &str, abi: &str) -> Option<&'static str> {
    PLATFORMS
        .iter()
        .find(|p| (p.0, p.1, p.2) == (os, arch, abi))
        .map(|p| p.3)
}

pub(super) fn host() -> Option<&'static str> {
    let abi = if cfg!(target_env = "gnu") {
        "gnu"
    } else if cfg!(target_env = "musl") {
        "musl"
    } else if cfg!(target_env = "msvc") {
        "msvc"
    } else {
        ""
    };
    platform(std::env::consts::OS, std::env::consts::ARCH, abi)
}

pub(super) fn version(text: &str) -> Result<[u64; 3]> {
    if !valid_version(text) {
        return Err(Error::Identity);
    }
    let mut values = [0; 3];
    for (field, num) in values.iter_mut().zip(text.split('.')) {
        *field = num.parse().map_err(|_| Error::Identity)?;
    }
    Ok(values)
}

pub(super) enum Admitted {
    Portable(PortableArchive),
    Native(Vec<String>),
}

impl Admitted {
    pub(super) fn portable(&self) -> Result<&PortableArchive> {
        match self {
            Self::Portable(archive) => Ok(archive),
            Self::Native(_) => Err(Error::Unsupported),
        }
    }
}

impl Target {
    pub(super) fn name(&self) -> String {
        let id = &self.custom;
        format!("{}-{}-{}.tbnd", id.bundle_id, id.version, id.target)
    }

    pub(super) fn filename(&self) -> String {
        format!("{}.{}", self.hashes.sha256, self.name())
    }

    pub(super) fn validate(&self, bundle: &str) -> Result<()> {
        let id = &self.custom;
        if id.schema_version != 2
            || id.bundle_id != bundle
            || !valid_version(&id.version)
            || (id.target != "portable" && !PLATFORMS.iter().any(|p| p.3 == id.target))
            || !(1..=MAX_ARCHIVE_BYTES).contains(&self.length)
            || !valid_hash(&self.hashes.sha256)
        {
            return Err(Error::Identity);
        }
        Ok(())
    }

    pub(super) fn verify_bytes(&self, bytes: &[u8], guard: &Guard<'_>) -> Result<()> {
        if self.custom.target != "portable" {
            return Err(Error::Unsupported);
        }
        self.verify_digest(bytes, guard)
    }

    fn verify_digest(&self, bytes: &[u8], guard: &Guard<'_>) -> Result<()> {
        use sha2::{Digest, Sha256};
        let mut hash = Sha256::new();
        for chunk in bytes.chunks(64 * 1024) {
            guard.check()?;
            hash.update(chunk);
        }
        if self.length != bytes.len() || self.hashes.sha256 != hex::encode(hash.finalize()) {
            return Err(Error::Integrity);
        }
        Ok(())
    }

    pub(super) fn check_native_target(&self) -> Result<()> {
        if host() != Some(self.custom.target.as_str())
            || super::download::Language::for_id(&self.custom.bundle_id).is_ok()
        {
            return Err(Error::Ineligible);
        }
        Ok(())
    }

    // Only offline admission and receipt-validated local operations can use this.
    // Language and network callers retain the portable-only entry point.
    pub(super) fn admit_stored(&self, bytes: &[u8], guard: &Guard<'_>) -> Result<Admitted> {
        if self.custom.target == "portable" {
            return self.admit(bytes, guard).map(Admitted::Portable);
        }
        self.check_native_target()?;
        self.verify_digest(bytes, guard)?;
        crate::archive::read_native(
            bytes,
            &self.custom.target,
            &self.custom.bundle_id,
            &self.custom.version,
            &|| guard.check().is_err(),
            &|size| {
                guard
                    .budget
                    .as_ref()
                    .is_none_or(|b| b.reserve_expanded(size))
            },
        )
        .map(Admitted::Native)
        .map_err(|e| e.signed(guard.budget.is_some()))
    }

    pub(super) fn admit(&self, bytes: &[u8], guard: &Guard<'_>) -> Result<PortableArchive> {
        self.verify_bytes(bytes, guard)?;
        let archive = PortableArchive::read_metered(bytes, &|| guard.check().is_err(), &|bytes| {
            guard
                .budget
                .as_ref()
                .is_none_or(|b| b.reserve_expanded(bytes))
        })
        .map_err(|e| e.signed(guard.budget.is_some()))?;
        if archive.id() != self.custom.bundle_id || archive.version() != self.custom.version {
            return Err(Error::Identity);
        }
        Ok(archive)
    }
}

impl Envelope {
    pub(super) fn validate_index(&self, bundle: &str) -> Result<()> {
        let Role::Targets { targets } = &self.signed.role else {
            return Err(Error::Profile);
        };
        let mut releases = BTreeMap::new();
        for (name, item) in targets {
            item.validate(bundle)?;
            if *name != item.name() {
                return Err(Error::Identity);
            }
            let portable = item.custom.target == "portable";
            if releases
                .insert(&item.custom.version, portable)
                .is_some_and(|p| p != portable)
            {
                return Err(Error::Ambiguous);
            }
        }
        Ok(())
    }

    pub(super) fn select(&self, release: &str) -> Result<&Target> {
        self.select_for(release, host())
    }

    fn select_for(&self, release: &str, triple: Option<&str>) -> Result<&Target> {
        let Role::Targets { targets } = &self.signed.role else {
            return Err(Error::Profile);
        };
        let mut matches = targets.values().filter(|t| {
            let id = &t.custom;
            id.version == release && (id.target == "portable" || Some(&*id.target) == triple)
        });
        let selected = matches.next().ok_or(Error::Ineligible)?;
        if matches.next().is_some() {
            return Err(Error::Ambiguous);
        }
        Ok(selected)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::signed::profile::canonical;
    use serde_json::json;

    #[test]
    fn explicit_os_cpu_abi_mappings_and_portable_exclusivity() -> Result<()> {
        let mut body = json!({"_type":"targets","spec_version":"1.0.36","version":1,"expires":"2099-01-01T00:00:00Z"});
        let id = "languages";
        let release = "1.0.0";
        let add = |body: &mut serde_json::Value, target: &str| {
            body["targets"][format!("{id}-{release}-{target}.tbnd")] = json!({
                "length":1,"hashes":{"sha256":"0".repeat(64)},
                "custom":{"schema_version":2,"bundle_id":id,"version":release,"target":target}
            });
        };
        let parse = |body: &serde_json::Value| -> Result<Envelope> {
            let bytes = canonical(
                &json!({"signed":body,"signatures":[{"keyid":"0".repeat(64),"sig":"0".repeat(128)}]}),
            )?;
            Envelope::parse(&bytes, "targets")
        };
        for &(_, _, _, triple) in PLATFORMS {
            add(&mut body, triple)
        }
        let index = parse(&body)?;
        index.validate_index(id)?;
        for &(os, cpu, abi, triple) in PLATFORMS {
            let target = index.select_for(release, platform(os, cpu, abi))?;
            assert_eq!(target.custom.target, triple);
            let outcome = crate::signed::guarded(
                crate::ResolutionLimits::default(),
                || false,
                |guard| target.admit(&[0], guard),
            );
            assert!(matches!(outcome, Err(Error::Unsupported)));
        }
        assert_eq!(platform("windows", "x86_64", "gnu"), None);
        assert_eq!(platform("linux", "riscv64", "gnu"), None);
        assert_ne!(
            platform("linux", "aarch64", "gnu"),
            platform("linux", "aarch64", "musl")
        );
        assert!(matches!(
            index.select_for(release, None),
            Err(Error::Ineligible)
        ));
        assert!(matches!(
            index.select_for("1.0.1", host()),
            Err(Error::Ineligible)
        ));
        add(&mut body, "portable");
        assert!(matches!(
            parse(&body)?.validate_index(id),
            Err(Error::Ambiguous)
        ));
        body["targets"] = json!({});
        add(&mut body, "portable");
        let index = parse(&body)?;
        index.validate_index(id)?;
        assert_eq!(index.select_for(release, None)?.custom.target, "portable");
        add(&mut body, "unknown-target");
        assert!(parse(&body)?.validate_index(id).is_err());
        Ok(())
    }
}
