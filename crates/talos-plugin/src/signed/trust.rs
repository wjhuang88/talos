//! Authenticate a complete chain or return its verified prefix for explicit
//! consent. The prefix is committed in order independently of TBND admission.

use super::{
    Error, Guard, Repository, Result, digest, local,
    profile::{Envelope, LIMIT, canonical},
    valid_hash,
};
use jiff::Timestamp;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, fs, path::Path};
use tuffet::TrustedMetadata;

const MAX_NEW_ROOTS: usize = 32;
pub(super) const RECORD_LIMIT: usize = 5 * LIMIT;

#[derive(Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct Trust {
    schema_version: u8,
    pub(super) bundle_id: String,
    pub(super) initial: String,
    history_sha256: String,
    pub(super) root: Envelope,
    timestamp: Option<Envelope>,
    snapshot: Option<Envelope>,
    pub(super) targets: Option<Envelope>,
    pub(super) complete: bool,
}

#[derive(Serialize)]
pub(super) struct Proof {
    role: &'static str,
    version: u64,
    sha256: String,
    expires: String,
    signers: Vec<String>,
}

impl Proof {
    pub(super) fn of(role: &Envelope) -> Result<Self> {
        Ok(Self {
            role: role.name(),
            version: role.signed.version,
            sha256: digest(&canonical(role)?),
            expires: role.expiry()?.to_string(),
            signers: role.signatures.iter().map(|s| s.keyid.clone()).collect(),
        })
    }
}

impl Trust {
    pub(super) fn load(base: &Path, id: &str, guard: &Guard<'_>) -> Result<Option<Self>> {
        let Some(state): Option<Self> =
            local::record(&base.join("trust.json"), RECORD_LIMIT, guard)?
        else {
            return Ok(None);
        };
        if state.schema_version != 2
            || state.bundle_id != id
            || !valid_hash(&state.initial)
            || !valid_hash(&state.history_sha256)
            || (state.root.signed.version == 1 && state.history_sha256 != state.initial)
            || (state.root.signed.version == 1 && digest(&canonical(&state.root)?) != state.initial)
            || (state.snapshot.is_some() && state.timestamp.is_none())
            || (state.targets.is_some() && state.snapshot.is_none())
            || (state.complete && state.targets.is_none())
        {
            return Err(Error::State);
        }
        for (name, role) in [
            ("root", Some(&state.root)),
            ("timestamp", state.timestamp.as_ref()),
            ("snapshot", state.snapshot.as_ref()),
            ("targets", state.targets.as_ref()),
        ] {
            guard.check()?;
            if let Some(role) = role {
                Envelope::parse(&canonical(role)?, name).map_err(|_| Error::State)?;
            }
        }
        state.root.strict(&state.root, None, true)?;
        Ok(Some(state))
    }

    // Before trust.json exists, no generic staging name belongs to us. A
    // bootstrap file identifies the exact initial state and must be its prefix.
    pub(super) fn check_initial(&self, base: &Path, guard: &Guard<'_>) -> Result<()> {
        if !local::dir(base, true)? {
            return Ok(());
        }
        let bytes = local::encode(self)?;
        let pending = bootstrap_path(base, &bytes);
        for entry in fs::read_dir(base)? {
            guard.check()?;
            let path = entry?.path();
            if path == base.join("install.lock") {
                if !local::file(&path)? || fs::metadata(&path)?.len() != 0 {
                    return Err(Error::Unmanaged);
                }
            } else if path == pending {
                let prefix = local::read(&path, bytes.len(), guard)?;
                if !bytes.starts_with(&prefix) {
                    return Err(Error::Unmanaged);
                }
            } else if local::file(&base.join("trust.json"))? {
                // A concurrent installer publishes trust before selection or versions,
                // but read_dir can return any of those entries first.
                return Err(Error::Busy);
            } else {
                return Err(Error::Unmanaged);
            }
        }
        Ok(())
    }

    fn initialize(&self, base: &Path, guard: &Guard<'_>) -> Result<()> {
        let bytes = local::encode(self)?;
        let pending = bootstrap_path(base, &bytes);
        local::resume_initial(&pending, &bytes, guard)?;
        guard.check()?;
        let record = base.join("trust.json");
        if local::file(&record)? {
            return Err(Error::Busy);
        }
        fs::rename(pending, record)?;
        Ok(())
    }

    fn save(&self, base: &Path, guard: &Guard<'_>) -> Result<()> {
        let bytes = local::encode(self)?;
        if bytes.len() > RECORD_LIMIT {
            return Err(Error::State);
        }
        local::replace(&base.join("trust.json"), &bytes, guard, || Ok(()))
    }

    pub(super) fn expiry(&self) -> Result<Timestamp> {
        let mut expiry = self.root.expiry()?;
        if self.complete {
            for role in [&self.timestamp, &self.snapshot, &self.targets] {
                expiry = expiry.min(role.as_ref().ok_or(Error::State)?.expiry()?);
            }
        }
        Ok(expiry)
    }

    // Authenticate historical evidence for diagnostics and removal only.
    // This never establishes eligibility for a new installation or execution.
    pub(super) fn historical_index(&self, now: Timestamp) -> Result<&Envelope> {
        let expiry = self.expiry()?;
        let at = if expiry <= now {
            expiry
                .checked_sub(jiff::SignedDuration::from_secs(1))
                .map_err(|_| Error::State)?
        } else {
            now
        };
        self.cached_index(at)
    }

    pub(super) fn cached_index(&self, now: Timestamp) -> Result<&Envelope> {
        if self.expiry()? <= now {
            return Err(Error::Expired);
        }
        if !self.complete {
            return Err(Error::State);
        }
        let mut tuf: TrustedMetadata =
            TrustedMetadata::new(&canonical(&self.root)?, now).map_err(|_| Error::Signature)?;
        for role in [&self.timestamp, &self.snapshot, &self.targets] {
            let role = role.as_ref().ok_or(Error::State)?;
            self.verify_child(&mut tuf, role, &canonical(role)?, now)?;
        }
        self.targets.as_ref().ok_or(Error::State)
    }

    // Follow authenticated progress from the last observed chain. The local
    // record only retains one root, so a gap requires fresh session approval.
    #[cfg(all(feature = "wasm", feature = "code-intelligence"))]
    pub(super) fn successor(&self, next: &Self, now: Timestamp) -> Result<()> {
        if next.initial != self.initial || next.bundle_id != self.bundle_id || !next.complete {
            return Err(Error::State);
        }
        let mut prior = self.clone();
        let mut tuf =
            TrustedMetadata::new(&canonical(&self.root)?, now).map_err(|_| Error::Signature)?;
        let root = canonical(&next.root)?;
        if next.root.signed.version != self.root.signed.version {
            next.root.strict(&next.root, Some(&self.root), false)?;
            tuf.update_root(&root).map_err(|_| Error::Rotation)?;
            prior.advance(next.root.clone())?;
        }
        if canonical(&prior.root)? != root || prior.history_sha256 != next.history_sha256 {
            return Err(Error::Replay);
        }
        if next.expiry()? <= now {
            return Err(Error::Expired);
        }
        for role in [&next.timestamp, &next.snapshot, &next.targets] {
            let role = role.as_ref().ok_or(Error::State)?;
            prior.verify_child(&mut tuf, role, &canonical(role)?, now)?;
            prior.advance(role.clone())?;
        }
        Ok(())
    }

    fn verify_child(
        &self,
        tuf: &mut TrustedMetadata,
        role: &Envelope,
        bytes: &[u8],
        now: Timestamp,
    ) -> Result<()> {
        let (previous, parent) = match role.name() {
            "timestamp" => (self.timestamp.as_ref(), None),
            "snapshot" => (self.snapshot.as_ref(), self.timestamp.as_ref()),
            "targets" => (self.targets.as_ref(), self.snapshot.as_ref()),
            _ => return Err(Error::Profile),
        };
        if let Some(parent) = parent
            && !parent.link()?.matches(bytes, role.signed.version)
        {
            return Err(Error::Integrity);
        }
        if let Some(old) = previous {
            if role.signed.version < old.signed.version
                || (role.signed.version == old.signed.version && canonical(old)? != bytes)
            {
                return Err(Error::Replay);
            }
            if role.name() != "targets" {
                role.link()?.check_floor(old.link()?)?
            }
        }
        if role.expiry()? <= now {
            return Err(Error::Expired);
        }
        role.strict(&self.root, None, false)?;
        match role.name() {
            "timestamp" => {
                tuf.update_timestamp(bytes).map_err(|_| Error::Signature)?;
            }
            "snapshot" => tuf.update_snapshot(bytes).map_err(|_| Error::Signature)?,
            "targets" => {
                tuf.update_targets(bytes).map_err(|_| Error::Signature)?;
                role.validate_index(&self.bundle_id)?;
            }
            _ => return Err(Error::Profile),
        }
        Ok(())
    }

    pub(super) fn advance(&mut self, role: Envelope) -> Result<()> {
        match role.name() {
            "root" => {
                if self.root.online_rotation(&role)? {
                    // One atomic record removes all old online constraints.
                    self.timestamp = None;
                    self.snapshot = None;
                    self.targets = None;
                }
                self.history_sha256 = extend_history(&self.history_sha256, &canonical(&role)?);
                self.root = role;
                self.complete = false;
            }
            "timestamp" => {
                self.complete &= self
                    .timestamp
                    .as_ref()
                    .is_some_and(|prev| prev.signed.version == role.signed.version);
                self.timestamp = Some(role);
            }
            "snapshot" => {
                self.complete &= self
                    .snapshot
                    .as_ref()
                    .is_some_and(|prev| prev.signed.version == role.signed.version);
                self.snapshot = Some(role);
            }
            "targets" => {
                self.targets = Some(role);
                self.complete = true;
            }
            _ => return Err(Error::Profile),
        }
        Ok(())
    }
}

fn bootstrap_path(base: &Path, bytes: &[u8]) -> std::path::PathBuf {
    base.join(format!(".talos-init-v1-{}", digest(bytes)))
}

// Retain one commitment to the numbered root files. On a mirror change
// authenticate the prefix bytes without trusting any historical key again.
fn extend_history(previous: &str, bytes: &[u8]) -> String {
    digest(format!("{previous}{}", digest(bytes)).as_bytes())
}

// Directory mirrors can expose gaps after a missing root. An HTTPS mirror
// instead needs a bounded, sequential probe through the first absent successor.
fn local_roots(dir: &Path, current: u64, guard: &Guard<'_>) -> Result<BTreeSet<u64>> {
    let mut roots = BTreeSet::new();
    for entry in fs::read_dir(dir)? {
        guard.check()?;
        let entry = entry?;
        let name = entry.file_name();
        let Some(prefix) = name.to_str().and_then(|s| s.strip_suffix(".root.json")) else {
            continue;
        };
        let version = prefix.parse::<u64>().map_err(|_| Error::Rotation)?;
        if version == 0 || version.to_string() != prefix || !local::file(&entry.path())? {
            return Err(Error::Rotation);
        }
        if version > current {
            roots.insert(version);
            if roots.len() > MAX_NEW_ROOTS + 1 {
                roots.pop_last();
            }
        }
    }
    Ok(roots)
}

impl Repository<'_> {
    fn metadata(&mut self, name: &str, guard: &Guard<'_>) -> Result<Option<Vec<u8>>> {
        guard.check()?;
        let bytes = match self {
            Repository::Local(source) => {
                let path = source.join("metadata").join(name);
                if !local::file(&path)? {
                    return Ok(None);
                }
                Some(local::read(&path, LIMIT, guard)?)
            }
            Repository::Https(fetch) => fetch.get(&format!("metadata/{name}"), LIMIT, guard)?,
        };
        guard.check()?;
        if bytes.as_ref().is_some_and(|b| b.len() > LIMIT) {
            return Err(Error::Limit);
        }
        Ok(bytes)
    }

    fn required(&mut self, name: &str, guard: &Guard<'_>) -> Result<Vec<u8>> {
        self.metadata(name, guard)?.ok_or_else(|| match self {
            Repository::Local(_) => std::io::Error::from(std::io::ErrorKind::NotFound).into(),
            Repository::Https(_) => Error::Response,
        })
    }
}

pub(super) struct Progress {
    pub(super) start: Trust,
    pub(super) updates: Vec<Envelope>,
    pub(super) end: Trust,
    pub(super) failure: Option<Error>,
}

impl Progress {
    pub(super) fn inspect(
        repository: &mut Repository<'_>,
        bundle: &str,
        pin: &str,
        existing: Option<Trust>,
        guard: &Guard<'_>,
    ) -> Result<Self> {
        if let Repository::Local(source) = repository
            && !local::dir(&source.join("metadata"), false)?
        {
            return Err(Error::Path);
        }
        if existing.as_ref().is_some_and(|state| state.initial != pin) {
            return Err(Error::Pin);
        }
        if matches!(repository, Repository::Https(_))
            && existing
                .as_ref()
                .is_some_and(|state| state.root.signed.version > super::download::MAX_HISTORY)
        {
            return Err(Error::Limit);
        }
        let initial = repository.required("1.root.json", guard)?;
        if digest(&initial) != pin {
            return Err(Error::Pin);
        }
        let start = if let Some(state) = existing {
            let mut history = pin.to_owned();
            for v in 2..=state.root.signed.version {
                let bytes = repository
                    .metadata(&format!("{v}.root.json"), guard)?
                    .ok_or(Error::Rotation)?;
                if v == state.root.signed.version && bytes != canonical(&state.root)? {
                    return Err(Error::Replay);
                }
                history = extend_history(&history, &bytes);
            }
            if history != state.history_sha256 {
                return Err(Error::Replay);
            }
            state
        } else {
            let root = Envelope::parse(&initial, "root")?;
            if root.signed.version != 1 {
                return Err(Error::Pin);
            }
            root.strict(&root, None, false)?;
            Trust {
                schema_version: 2,
                bundle_id: bundle.to_owned(),
                initial: pin.to_owned(),
                history_sha256: pin.to_owned(),
                root,
                timestamp: None,
                snapshot: None,
                targets: None,
                complete: false,
            }
        };
        let mut tuf: TrustedMetadata = TrustedMetadata::new(&canonical(&start.root)?, guard.now)
            .map_err(|_| Error::Signature)?;
        let mut progress = Self {
            end: start.clone(),
            start,
            updates: Vec::new(),
            failure: None,
        };
        match progress.update(repository, &mut tuf, guard) {
            Ok(()) => {}
            // Never offer consent for an incomplete network response. A
            // complete verified index can still withdraw the requested release.
            Err(error) if matches!(repository, Repository::Https(_)) => return Err(error),
            Err(Error::Cancelled) => return Err(Error::Cancelled),
            Err(error) => progress.failure = Some(error),
        }
        Ok(progress)
    }

    fn push(&mut self, role: Envelope) -> Result<()> {
        self.end.advance(role.clone())?;
        self.updates.push(role);
        Ok(())
    }

    fn update(
        &mut self,
        repository: &mut Repository<'_>,
        tuf: &mut TrustedMetadata,
        guard: &Guard<'_>,
    ) -> Result<()> {
        let mut roots = match repository {
            Repository::Local(source) => Some(local_roots(
                &source.join("metadata"),
                self.start.root.signed.version,
                guard,
            )?),
            Repository::Https(_) => None,
        };
        loop {
            let version = self
                .end
                .root
                .signed
                .version
                .checked_add(1)
                .ok_or(Error::Rotation)?;
            if let Some(versions) = &mut roots {
                let Some(next) = versions.pop_first() else {
                    break;
                };
                if next != version {
                    return Err(Error::Rotation);
                }
            }
            let Some(bytes) = repository.metadata(&format!("{version}.root.json"), guard)? else {
                if roots.is_some() {
                    return Err(Error::Rotation);
                }
                break;
            };
            if self.updates.len() >= MAX_NEW_ROOTS {
                return Err(Error::Rotation);
            }
            if roots.is_none() && version > super::download::MAX_HISTORY {
                return Err(Error::Limit);
            }
            let new = Envelope::parse(&bytes, "root")?;
            new.strict(&new, Some(&self.end.root), false)?;
            tuf.update_root(&bytes).map_err(|_| Error::Rotation)?;
            self.push(new)?;
        }
        if self.end.root.expiry()? <= guard.now {
            return Err(Error::Expired);
        }
        let mut file = "timestamp.json".to_owned();
        for name in ["timestamp", "snapshot", "targets"] {
            let bytes = repository.required(&file, guard)?;
            let role = Envelope::parse(&bytes, name)?;
            self.end.verify_child(tuf, &role, &bytes, guard.now)?;
            if name != "targets" {
                let child = if name == "timestamp" {
                    "snapshot"
                } else {
                    "targets"
                };
                file = format!("{}.{child}.json", role.link()?.version);
            }
            self.push(role)?;
        }
        Ok(())
    }

    pub(super) fn commit(self, base: &Path, first: bool, guard: &Guard<'_>) -> Result<Trust> {
        let mut state = self.start;
        if first {
            state.initialize(base, guard)?
        }
        for role in self.updates {
            guard.check()?;
            let before = local::encode(&state)?;
            state.advance(role)?;
            if before != local::encode(&state)? {
                state.save(base, guard)?
            }
        }
        if let Some(error) = self.failure {
            return Err(error);
        }
        Ok(state)
    }
}
