//! Immutable versions and atomic selection, independent of trust progress.

use super::{
    Action, Error, Guard, Intent, Origin, Repository, Result, digest, download, local,
    profile::canonical,
    target::{Target, version},
    trust::Trust,
    valid_hash,
};
use crate::archive::PortableArchive;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub(super) const RECORD_LIMIT: usize = 128 * 1024;

#[derive(Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub(super) struct Receipt {
    schema_version: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    source: Option<PathBuf>,
    #[serde(skip_serializing_if = "Option::is_none")]
    https_source: Option<String>,
    pin: String,
    root_sha256: String,
    root_version: u64,
    signers: Vec<String>,
    pub(super) release: Target,
}

impl Receipt {
    #[cfg(all(feature = "wasm", feature = "code-intelligence"))]
    pub(super) fn origin(&self) -> Result<&str> {
        self.https_source
            .as_deref()
            .or_else(|| self.source.as_deref()?.to_str())
            .ok_or(Error::State)
    }

    fn validate(&self, id: &str, pin: &str) -> Result<()> {
        self.release.validate(id)?;
        match (self.schema_version, &self.source, &self.https_source) {
            (2, Some(source), None) => local::absolute(source)?,
            (3, None, Some(base)) => {
                download::validate_base(base).map_err(|_| Error::State)?;
                download::Language::for_id(id).map_err(|_| Error::State)?;
            }
            _ => return Err(Error::State),
        }
        if self.pin != pin
            || self.root_version == 0
            || !valid_hash(&self.root_sha256)
            || self.release.custom.target != "portable"
            || !(1..=8).contains(&self.signers.len())
            || !self.signers.iter().all(|id| valid_hash(id))
            || !self.signers.windows(2).all(|pair| pair[0] < pair[1])
        {
            return Err(Error::State);
        }
        Ok(())
    }

    fn version(&self) -> &str {
        &self.release.custom.version
    }

    fn read(&self, base: &Path, guard: &Guard<'_>) -> Result<Vec<u8>> {
        self.checked(base, guard).map(|(bytes, _, _)| bytes)
    }

    pub(super) fn checked(
        &self,
        base: &Path,
        guard: &Guard<'_>,
    ) -> Result<(Vec<u8>, PortableArchive, Self)> {
        let path = base.join("versions").join(self.version());
        if !local::dir(&base.join("versions"), true)? || !local::dir(&path, true)? {
            return Err(missing(guard));
        }
        let stored: Self = local::record(&path.join("receipt.json"), RECORD_LIMIT, guard)?
            .ok_or_else(|| missing(guard))?;
        stored.validate(&self.release.custom.bundle_id, &self.pin)?;
        if stored.release != self.release {
            return Err(Error::Conflict);
        }
        let bytes = local::read(&path.join("bundle.tbnd"), self.release.length, guard)?;
        let archive = self.release.admit(&bytes, guard)?;
        if self.https_source.is_some() || stored.https_source.is_some() {
            download::check_language(&archive)?;
        }
        Ok((bytes, archive, stored))
    }
}

fn missing(guard: &Guard<'_>) -> Error {
    if guard.budget.is_some() {
        std::io::Error::from(std::io::ErrorKind::NotFound).into()
    } else {
        Error::State
    }
}

#[derive(Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub(super) struct Selection {
    schema_version: u8,
    pub(super) current: Receipt,
    previous: Option<Receipt>,
}

impl Selection {
    pub(super) fn load(
        base: &Path,
        trust: Option<&Trust>,
        guard: &Guard<'_>,
    ) -> Result<Option<Self>> {
        let selection = Self::record(base, trust, guard)?;
        if let Some(selected) = &selection {
            selected.current.checked(base, guard)?;
        }
        Ok(selection)
    }

    pub(super) fn record(
        base: &Path,
        trust: Option<&Trust>,
        guard: &Guard<'_>,
    ) -> Result<Option<Self>> {
        let Some(selection): Option<Self> =
            local::record(&base.join("selection.json"), RECORD_LIMIT, guard)?
        else {
            return Ok(None);
        };
        let trust = trust.ok_or(Error::State)?;
        if selection.schema_version
            != selection
                .current
                .schema_version
                .max(selection.previous.as_ref().map_or(2, |p| p.schema_version))
        {
            return Err(Error::State);
        }
        let current = &selection.current;
        current.validate(&trust.bundle_id, &trust.initial)?;
        if let Some(prev) = &selection.previous {
            prev.validate(&trust.bundle_id, &trust.initial)?;
            if version(prev.version())? >= version(current.version())? {
                return Err(Error::State);
            }
        }
        Ok(Some(selection))
    }

    pub(super) fn proposal(req: &Intent<'_>, trust: &Trust, old: Option<&Self>) -> Result<Self> {
        let index = trust
            .targets
            .as_ref()
            .filter(|_| trust.complete)
            .ok_or(Error::State)?;
        let previous = old.and_then(|s| s.previous.as_ref());
        let requested = match req.action {
            Action::Install(v) => v,
            Action::Rollback => previous.ok_or(Error::Downgrade)?.version(),
        };
        let release = index.select(requested)?;
        if release.custom.target != "portable" {
            return Err(Error::Unsupported);
        }
        if let Some(selection) = old {
            let current = &selection.current;
            match req.action {
                Action::Rollback => {
                    if previous.is_none_or(|p| &p.release != release) {
                        return Err(Error::Conflict);
                    }
                }
                Action::Install(_) => {
                    if version(requested)? < version(current.version())? {
                        return Err(Error::Downgrade);
                    }
                    if requested == current.version() && release != &current.release {
                        return Err(Error::Conflict);
                    }
                }
            }
        }
        let (schema_version, source, https_source) = match req.source {
            Origin::Local(path) => (2, Some(path.to_owned()), None),
            Origin::Https(base) => (3, None, Some(base.to_owned())),
        };
        let current = Receipt {
            schema_version,
            source,
            https_source,
            pin: req.pin.to_owned(),
            root_sha256: digest(&canonical(&trust.root)?),
            root_version: trust.root.signed.version,
            signers: index.signatures.iter().map(|s| s.keyid.clone()).collect(),
            release: release.clone(),
        };
        let previous = match (req.action, old) {
            (Action::Rollback, _) | (_, None) => None,
            (_, Some(state)) if current.version() == state.current.version() => {
                state.previous.clone()
            }
            (_, Some(state)) => Some(state.current.clone()),
        };
        Ok(Self {
            schema_version: current
                .schema_version
                .max(previous.as_ref().map_or(2, |p| p.schema_version)),
            current,
            previous,
        })
    }

    pub(super) fn check(
        &self,
        req: &Intent<'_>,
        repository: &mut Repository<'_>,
        guard: &Guard<'_>,
    ) -> Result<Vec<u8>> {
        let base = req.root.join(req.id);
        if req.action == Action::Rollback {
            return self.current.read(&base, guard);
        }
        let item = &self.current.release;
        let versions = base.join("versions");
        let cached = local::dir(&versions, true)?
            && local::dir(&versions.join(self.current.version()), true)?;
        let source = match repository {
            Repository::Https(fetch) => {
                if cached {
                    return self.current.read(&base, guard);
                }
                let path = format!("targets/{}", item.filename());
                guard.check()?;
                let bytes = fetch(&path, item.length)?.ok_or(Error::Response)?;
                guard.check()?;
                download::check_language(&item.admit(&bytes, guard)?)?;
                return Ok(bytes);
            }
            Repository::Local(source) => *source,
        };
        let targets = source.join("targets");
        if !local::dir(&targets, false)? {
            return Err(Error::Path);
        }
        let name = item.filename();
        let bytes = local::read(&targets.join(name), item.length, guard)?;
        item.admit(&bytes, guard)?;
        if cached {
            self.current.read(&base, guard)?;
        }
        guard.check()?;
        Ok(bytes)
    }

    pub(super) fn publish(
        &self,
        base: &Path,
        bytes: &[u8],
        trust: &Trust,
        guard: &Guard<'_>,
    ) -> Result<()> {
        let versions = base.join("versions");
        local::mkdir(&versions)?;
        let version = versions.join(self.current.version());
        if !local::dir(&version, true)? {
            let stage = base.join("stage");
            local::mkdir(&stage)?;
            local::write(&stage.join("bundle.tbnd"), bytes, guard)?;
            local::write(
                &stage.join("receipt.json"),
                &local::encode(&self.current)?,
                guard,
            )?;
            guard.check()?;
            fs::rename(stage, &version)?;
        }
        self.current.read(base, guard)?;
        local::replace(
            &base.join("selection.json"),
            &local::encode(self)?,
            guard,
            || {
                if trust.expiry()? <= jiff::Timestamp::now() {
                    return Err(Error::Expired);
                }
                Ok(())
            },
        )
    }
}

pub(super) fn recover(base: &Path) -> Result<()> {
    let stage = base.join("stage");
    if local::dir(&stage, true)? {
        local::remove_file(&stage.join("bundle.tbnd"))?;
        local::remove_file(&stage.join("receipt.json"))?;
        fs::remove_dir(stage)?;
    }
    for name in ["selection.pending", "trust.pending"] {
        local::remove_file(&base.join(name))?;
    }
    Ok(())
}
