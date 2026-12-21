//! Immutable versions and atomic selection, independent of trust progress.

use super::{
    Action, Error, Guard, Intent, Origin, Repository, Result, digest, download, local,
    profile::canonical,
    target::{Admitted, Target, version},
    trust::Trust,
    valid_hash,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub(super) const RECORD_LIMIT: usize = 128 * 1024;
pub(super) const MAX_VERSIONS: usize = 64;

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

    pub(super) fn validate(&self, trust: &Trust) -> Result<()> {
        let id = &trust.bundle_id;
        self.release.validate(id)?;
        match (self.schema_version, &self.source, &self.https_source) {
            (2, Some(source), None) if self.release.custom.target == "portable" => {
                local::absolute(source)?
            }
            (super::native::SCHEMA, Some(source), None) => {
                local::absolute(source)?;
                self.release.check_native_target()?;
            }
            (3, None, Some(base)) if self.release.custom.target == "portable" => {
                download::validate_base(base).map_err(|_| Error::State)?;
                download::Language::for_id(id).map_err(|_| Error::State)?;
            }
            _ => return Err(Error::State),
        }
        if self.pin != trust.initial
            || !(1..=trust.root.signed.version).contains(&self.root_version)
            || (self.root_version == 1 && self.root_sha256 != trust.initial)
            || !valid_hash(&self.root_sha256)
            || !(1..=8).contains(&self.signers.len())
            || !self.signers.iter().all(|id| valid_hash(id))
            || !self.signers.windows(2).all(|pair| pair[0] < pair[1])
        {
            return Err(Error::State);
        }
        if self.root_version == trust.root.signed.version {
            if self.root_sha256 != digest(&canonical(&trust.root)?) {
                return Err(Error::State);
            }
            trust.root.check_target_signers(&self.signers)?;
        }
        Ok(())
    }

    pub(super) fn version(&self) -> &str {
        &self.release.custom.version
    }

    #[cfg(all(feature = "wasm", feature = "code-intelligence"))]
    pub(super) fn lease(&self, root: &Path) -> Result<local::StoreLock> {
        let file = root
            .join(&self.release.custom.bundle_id)
            .join("versions")
            .join(self.version())
            .join("receipt.json");
        local::shared_lock(&file)
    }

    fn read(&self, base: &Path, trust: &Trust, guard: &Guard<'_>) -> Result<Vec<u8>> {
        self.checked(base, trust, guard).map(|(bytes, _, _)| bytes)
    }

    fn retained(&self, base: &Path, trust: &Trust, guard: &Guard<'_>) -> Result<Self> {
        let path = base.join("versions").join(self.version());
        if !local::dir(&base.join("versions"), true)? || !local::dir(&path, true)? {
            return Err(missing(guard));
        }
        let stored = Self::read_version(
            &path,
            self.version(),
            &self.release.custom.target,
            trust,
            guard,
        )?;
        self.check_retained(&stored)?;
        Ok(stored)
    }

    pub(super) fn read_version(
        path: &Path,
        name: &str,
        target: &str,
        trust: &Trust,
        guard: &Guard<'_>,
    ) -> Result<Self> {
        let stored: Self = local::record(&path.join("receipt.json"), RECORD_LIMIT, guard)?
            .ok_or_else(|| missing(guard))?;
        stored.validate(trust)?;
        if stored.version() != name {
            return Err(Error::Identity);
        }
        if stored.release.custom.target != target {
            return Err(Error::Conflict);
        }
        Ok(stored)
    }

    // A later reinstall may refresh the selection under a newer authority.
    // The original receipt cannot postdate that selection.
    pub(super) fn check_retained(&self, stored: &Self) -> Result<()> {
        if stored.release != self.release
            || stored.root_version > self.root_version
            || (stored.root_version == self.root_version && stored.root_sha256 != self.root_sha256)
        {
            return Err(Error::Conflict);
        }
        Ok(())
    }

    pub(super) fn checked(
        &self,
        base: &Path,
        trust: &Trust,
        guard: &Guard<'_>,
    ) -> Result<(Vec<u8>, Admitted, Self)> {
        let stored = self.retained(base, trust, guard)?;
        let path = base.join("versions").join(self.version());
        let bytes = local::read(&path.join("bundle.tbnd"), self.release.length, guard)?;
        let archive = self.release.admit_stored(&bytes, guard)?;
        if self.https_source.is_some() || stored.https_source.is_some() {
            download::check_language(archive.portable()?)?;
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
    pub(super) previous: Option<Receipt>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) generation: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) saved_choice: Option<String>,
}

// Keep schemas 2 and 3 byte-for-byte compatible. A removal has no executable
// selection or rollback slot. Its last identity still constrains reinstallation.
#[derive(Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub(super) struct Removal {
    schema_version: u8,
    last: Receipt,
}

#[derive(Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(untagged)]
pub(super) enum Record {
    Selected(Box<Selection>),
    Removed(Box<Removal>),
}

impl Record {
    pub(super) fn last(&self) -> &Receipt {
        match self {
            Self::Selected(active) => &active.current,
            Self::Removed(removed) => &removed.last,
        }
    }

    pub(super) fn selected(&self) -> Option<&Selection> {
        match self {
            Self::Selected(active) => Some(active),
            Self::Removed(_) => None,
        }
    }

    pub(super) fn deselected(&self) -> Self {
        Self::Removed(Box::new(Removal {
            schema_version: 4,
            last: self.last().clone(),
        }))
    }

    pub(super) fn load(
        base: &Path,
        trust: Option<&Trust>,
        guard: &Guard<'_>,
    ) -> Result<Option<Self>> {
        let selection = Self::read_record(base, trust, guard)?;
        if let Some(Self::Selected(selected)) = &selection {
            selected
                .current
                .checked(base, trust.ok_or(Error::State)?, guard)?;
        }
        Ok(selection)
    }

    // A crash can publish versions before the first selection. Check this
    // history during preview and again under the writer lock, before recovery
    // or trust progress. A valid withdrawal for the same host can still apply.
    pub(super) fn check_history(
        req: &Intent<'_>,
        prior: Option<&Self>,
        trust: &Trust,
        guard: &Guard<'_>,
    ) -> Result<()> {
        let target = match req.source {
            Origin::Native(_) => super::target::host().ok_or(Error::Ineligible)?,
            _ => "portable",
        };
        if prior.is_some_and(|record| record.last().release.custom.target != target) {
            return Err(Error::Conflict);
        }
        let versions = req.root.join(req.id).join("versions");
        if !local::dir(&versions, true)? {
            return Ok(());
        }
        // An established portable record already binds the target. Only a new
        // directory can consume another slot. Keep rollback and reuse available
        // even for an overfull store written by an older host.
        let check_receipts = prior.is_none() || target != "portable";
        let adding = match req.action {
            Action::Install(v) => !local::dir(&versions.join(v), true)?,
            Action::Rollback => false,
        };
        if !check_receipts && !adding {
            return Ok(());
        }
        let mut previous = prior
            .and_then(Self::selected)
            .and_then(|s| s.previous.as_ref());
        for (i, entry) in fs::read_dir(&versions)?.enumerate() {
            guard.check()?;
            if i >= MAX_VERSIONS - usize::from(adding) {
                return Err(Error::Limit);
            }
            let entry = entry?;
            let path = entry.path();
            if !local::dir(&path, true)? {
                return Err(Error::State);
            }
            if !check_receipts {
                continue;
            }
            let retained = Receipt::read_version(
                &path,
                entry.file_name().to_str().ok_or(Error::Path)?,
                target,
                trust,
                guard,
            )?;
            if let Some(p) = previous
                && p.version() == retained.version()
            {
                p.check_retained(&retained)?;
                previous = None;
            }
        }
        if check_receipts && previous.is_some() {
            return Err(Error::State);
        }
        Ok(())
    }

    pub(super) fn read_record(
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
        match &selection {
            Self::Selected(active) => active.validate(trust)?,
            Self::Removed(removal) => {
                if removal.schema_version != 4 {
                    return Err(Error::State);
                }
                removal.last.validate(trust)?;
                removal.last.retained(base, trust, guard)?;
            }
        }
        Ok(Some(selection))
    }
}

impl Selection {
    fn validate(&self, trust: &Trust) -> Result<()> {
        if self.schema_version == 6 {
            download::Language::for_id(&trust.bundle_id)?;
            if self.current.release.custom.target != "portable"
                || self.generation.is_none_or(|n| n == 0)
                || self.saved_choice.as_deref().is_some_and(|s| !valid_hash(s))
            {
                return Err(Error::State);
            }
        } else if self.generation.is_some()
            || self.saved_choice.is_some()
            || self.schema_version
                != self
                    .current
                    .schema_version
                    .max(self.previous.as_ref().map_or(2, |p| p.schema_version))
        {
            return Err(Error::State);
        }
        let current = &self.current;
        current.validate(trust)?;
        if let Some(prev) = &self.previous {
            prev.validate(trust)?;
            if prev.release.custom.target != current.release.custom.target
                || version(prev.version())? >= version(current.version())?
            {
                return Err(Error::State);
            }
        }
        Ok(())
    }

    pub(super) fn proposal(
        req: &Intent<'_>,
        trust: &Trust,
        prior: Option<&Record>,
    ) -> Result<Self> {
        let index = trust
            .targets
            .as_ref()
            .filter(|_| trust.complete)
            .ok_or(Error::State)?;
        let old = prior.and_then(Record::selected);
        let previous = old.and_then(|s| s.previous.as_ref());
        let requested = match req.action {
            Action::Install(v) => v,
            Action::Rollback => previous.ok_or(Error::Downgrade)?.version(),
        };
        let release = index.select(requested)?;
        if matches!(req.source, Origin::Native(_)) {
            release.check_native_target()?;
        } else if release.custom.target != "portable" {
            return Err(Error::Unsupported);
        }
        if let Some(record) = prior {
            let current = record.last();
            if current.release.custom.target != release.custom.target {
                return Err(Error::Conflict);
            }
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
            Origin::Native(path) => (super::native::SCHEMA, Some(path.to_owned()), None),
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
            generation: None,
            saved_choice: None,
        })
    }

    // Decide after resolving the actual origin, including mirrored cache hits.
    // Keep both proposals bound to the prior generation, never to one another.
    pub(super) fn carry_choice(&mut self, prior: Option<&Record>) -> Result<()> {
        if let Some(previous) = prior.and_then(Record::selected)
            && let Some(generation) = previous.generation
        {
            self.schema_version = 6;
            if self.current == previous.current && self.previous == previous.previous {
                self.generation = Some(generation);
                self.saved_choice.clone_from(&previous.saved_choice);
            } else {
                self.generation = Some(generation.checked_add(1).ok_or(Error::State)?);
                self.saved_choice = None;
            }
            if local::encode(self)?.len() > RECORD_LIMIT {
                return Err(Error::Limit);
            }
        }
        Ok(())
    }

    #[cfg(all(feature = "wasm", feature = "code-intelligence"))]
    pub(super) fn advance(&mut self) -> Result<()> {
        self.schema_version = 6;
        self.generation = Some(
            self.generation
                .unwrap_or(0)
                .checked_add(1)
                .ok_or(Error::State)?,
        );
        self.saved_choice = None;
        Ok(())
    }

    // The preview binds both possible suppliers. A verified cache hit has
    // no new supplier, even when its original receipt was local.
    pub(super) fn mirror_selection(
        &mut self,
        alternate: &str,
        base: &Path,
        trust: &Trust,
        prior: Option<&Record>,
        guard: &Guard<'_>,
    ) -> Result<Option<Self>> {
        let versions = base.join("versions");
        let dir = versions.join(self.current.version());
        if local::dir(&versions, true)?
            && local::dir(&dir, true)?
            && local::file(&dir.join("bundle.tbnd"))?
        {
            let stored = self.current.retained(base, trust, guard)?;
            let origin = prior
                .map(Record::last)
                .filter(|receipt| receipt.release == stored.release)
                .unwrap_or(&stored);
            self.current.source.clone_from(&origin.source);
            self.current.https_source.clone_from(&origin.https_source);
            self.current.schema_version = origin.schema_version;
            self.schema_version = origin
                .schema_version
                .max(self.previous.as_ref().map_or(2, |p| p.schema_version));
            return Ok(None);
        }
        let mut other = self.clone();
        other.current.https_source = Some(alternate.to_owned());
        Ok(Some(other))
    }

    pub(super) fn check(
        &self,
        req: &Intent<'_>,
        repository: &mut Repository<'_>,
        expected_cache: Option<bool>,
        trust: &Trust,
        guard: &Guard<'_>,
        module_sha256: Option<&str>,
    ) -> Result<Vec<u8>> {
        let base = req.root.join(req.id);
        if req.action == Action::Rollback {
            return self.current.read(&base, trust, guard);
        }
        let item = &self.current.release;
        let versions = base.join("versions");
        let dir = versions.join(self.current.version());
        let cached = if local::dir(&versions, true)? && local::dir(&dir, true)? {
            // A receipt survives uninstall. A directory alone is not a cache hit.
            self.current.retained(&base, trust, guard)?;
            local::file(&dir.join("bundle.tbnd"))?
        } else {
            false
        };
        let source = match repository {
            Repository::Https(fetch) => {
                if (module_sha256.is_some() && cached)
                    || expected_cache.is_some_and(|approved| approved != cached)
                {
                    return Err(Error::Consent);
                }
                if cached {
                    let (bytes, archive, _) = self.current.checked(&base, trust, guard)?;
                    if req.mirror.is_some() {
                        download::check_language(archive.portable()?)?;
                    }
                    return Ok(bytes);
                }
                let path = format!("targets/{}", item.filename());
                guard.check()?;
                let bytes = fetch
                    .get(&path, item.length, guard)?
                    .ok_or(Error::Response)?;
                guard.check()?;
                let archive = item.admit(&bytes, guard)?;
                download::check_language(&archive)?;
                if let Some(expected) = module_sha256
                    && super::digest(archive.components().next().ok_or(Error::Identity)?.bytes)
                        != expected
                {
                    return Err(Error::Identity);
                }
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
        item.admit_stored(&bytes, guard)?;
        if cached {
            self.current.read(&base, trust, guard)?;
        }
        guard.check()?;
        Ok(bytes)
    }

    pub(super) fn publish<G>(
        &self,
        base: &Path,
        bytes: &[u8],
        trust: &Trust,
        guard: &Guard<'_>,
        enter: impl FnOnce() -> Result<G>,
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
        } else if !local::file(&version.join("bundle.tbnd"))? {
            self.current.retained(base, trust, guard)?;
            let stage = base.join("stage");
            local::mkdir(&stage)?;
            let staged = stage.join("bundle.tbnd");
            local::write(&staged, bytes, guard)?;
            guard.check()?;
            fs::rename(staged, version.join("bundle.tbnd"))?;
            fs::remove_dir(stage)?;
        }
        self.current.read(base, trust, guard)?;
        local::replace(
            &base.join("selection.json"),
            &local::encode(self)?,
            guard,
            || {
                let permit = enter()?;
                if trust.expiry()? <= jiff::Timestamp::now() {
                    return Err(Error::Expired);
                }
                Ok(permit)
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
