//! Inspect only the selected version and authenticated local records, under shared locks.

use super::super::{Selection, Trust, digest, store, trust};
use super::*;
use std::fs::{self, File, TryLockError};

#[derive(Default, PartialEq)]
struct Inventory {
    present: bool,
    policy: bool,
    ids: BTreeSet<String>,
    malformed: bool,
}

fn enumerate(root: &Path, guard: &Guard<'_>, editing: bool) -> Result<Inventory> {
    guard.check()?;
    local::directory(root)?;
    let mut inventory = Inventory {
        present: local::dir(root, true)?,
        ..Inventory::default()
    };
    if inventory.present {
        // Check the writer name before counting candidates. At capacity, a
        // reader still reports overflow, but an editor can explain recovery.
        if editing && local::file(&root.join(policy::PENDING))? {
            return Err(Error::PolicyPending);
        }
        let mut candidates = 0;
        for entry in fs::read_dir(root)? {
            guard.check()?;
            let name = entry?.file_name();
            if name == policy::NAME && !inventory.policy {
                inventory.policy = true;
                continue;
            }
            candidates += 1;
            if candidates > MAX_CANDIDATES {
                return Err(Error::Limit);
            }
            if let Some(id) = name.to_str().filter(|s| valid_store_id(s)) {
                if editing && !local::dir(&root.join(id), true)? {
                    return Err(Error::Path);
                }
                if !inventory.ids.insert(id.to_owned()) {
                    inventory.malformed = true;
                }
            } else {
                inventory.malformed = true;
            }
        }
    }
    Ok(inventory)
}

// The editor needs the same name and capacity checks as discovery, without
// reading packages or requiring a selection to be present or healthy.
pub(in crate::signed) fn policy_input(root: &Path, guard: &Guard<'_>) -> Result<Option<Vec<u8>>> {
    let inventory = enumerate(root, guard, true).map_err(|e| match e {
        Error::Limit => Error::Policy,
        _ => e,
    })?;
    if inventory.malformed {
        return Err(Error::Policy);
    }
    let bytes = policy::read(root, guard)?;
    if bytes.is_some() != inventory.policy {
        return Err(Error::Consent);
    }
    Ok(bytes)
}

pub(super) fn collect(
    root: &Path,
    sources: &[Source],
    guard: &Guard<'_>,
    report: &mut Report,
) -> Result<()> {
    let inventory = match enumerate(root, guard, false) {
        Ok(inventory) => inventory,
        Err(error) => {
            if matches!(error, Error::Limit) {
                report.issues.insert(Issue::Candidates);
            } else {
                report.issue(&error, Issue::Inventory);
            }
            return report.add_sources(sources, guard);
        }
    };
    if inventory.malformed {
        report.issues.insert(Issue::Inventory);
    }
    let raw = policy::read(root, guard);
    let exclusions = match &raw {
        Ok(bytes) if bytes.is_some() == inventory.policy => policy::parse(bytes.as_deref())
            .unwrap_or_else(|_| {
                report.issues.insert(Issue::Policy);
                BTreeMap::new()
            }),
        Ok(_) => {
            report.issues.insert(Issue::Changed);
            BTreeMap::new()
        }
        Err(error) => {
            report.issue(error, Issue::Policy);
            BTreeMap::new()
        }
    };
    let mut expected = inventory.ids.clone();
    expected.extend(exclusions.keys().cloned());
    expected.extend([Language::Rust, Language::Python].map(|language| language.id().to_owned()));
    let mut selected = Vec::new();
    for id in expected {
        guard.check()?;
        let mut row = Row {
            exclusion: exclusions.get(&id).copied(),
            bundle_id: Some(id.clone()),
            component_id: None,
            version: None,
            source: Kind::Managed,
            carrier: None,
            evidence: Evidence::Missing,
            conflict: None,
            eligible: None,
            loaded: (!report.managed_only).then_some(false),
        };
        if !inventory.ids.contains(&id) {
            report.push(row);
            continue;
        }
        match inspect_one(root, &id, guard) {
            Ok(view) => {
                row.version = Some(view.version.clone());
                row.carrier = Some("wasm");
                row.evidence = view.evidence;
                if row.evidence == Evidence::Incomplete {
                    report.issues.insert(Issue::Package);
                }
                for component in &view.components {
                    row.component_id = Some(component.clone());
                    report.push(row.clone());
                }
                selected.push(view);
            }
            Err(error) => {
                report.issue(&error, Issue::Package);
                row.evidence = diagnosis(&error);
                report.push(row);
                if matches!(error, Error::Limit | Error::Cancelled) {
                    return Err(error);
                }
            }
        }
    }
    // Keep all shared locks while resolving host directories. Recheck the
    // selection, policy and expiry after the last source lookup.
    report.add_sources(sources, guard)?;
    for view in &selected {
        guard.check()?;
        if let Err(error) = view.recheck(guard) {
            report.issue(&error, Issue::Changed);
            for row in &mut report.rows {
                if row.bundle_id.as_ref() == Some(&view.id) {
                    row.evidence = match error {
                        Error::Limit | Error::Cancelled => Evidence::Unknown,
                        _ => Evidence::Busy,
                    };
                    row.component_id = None;
                    row.version = None;
                    row.carrier = None;
                }
            }
        }
    }
    if enumerate(root, guard, false)? != inventory {
        report.issues.insert(Issue::Changed);
    }
    if let Ok(before) = raw {
        match policy::read(root, guard) {
            Ok(after) if before == after => {}
            changed => {
                if let Err(error) = changed {
                    report.issue(&error, Issue::Policy);
                }
                report.issues.insert(Issue::Changed);
                for row in &mut report.rows {
                    row.exclusion = None;
                }
            }
        }
    }
    let now = Timestamp::now();
    for view in &selected {
        if view.expiry <= now {
            for row in &mut report.rows {
                if row.bundle_id.as_ref() == Some(&view.id)
                    && matches!(row.evidence, Evidence::Verified | Evidence::Withdrawn)
                {
                    row.evidence = Evidence::Expired;
                }
            }
        }
    }
    Ok(())
}

fn diagnosis(error: &Error) -> Evidence {
    match error {
        Error::Busy => Evidence::Busy,
        Error::Unsupported => Evidence::Unsupported,
        Error::Expired => Evidence::Expired,
        Error::Io(e) if e.kind() == std::io::ErrorKind::NotFound => Evidence::Incomplete,
        Error::Io(_) | Error::Dependency | Error::Limit | Error::Cancelled => Evidence::Unknown,
        _ => Evidence::Invalid,
    }
}

fn missing() -> Error {
    std::io::Error::from(std::io::ErrorKind::NotFound).into()
}

struct View {
    _lock: File,
    base: PathBuf,
    id: String,
    version: String,
    evidence: Evidence,
    expiry: Timestamp,
    components: Vec<String>,
    trust: String,
    selection: String,
}

impl View {
    fn recheck(&self, guard: &Guard<'_>) -> Result<()> {
        if !local::dir(&self.base, true)?
            || !local::file(&self.base.join("install.lock"))?
            || interrupted(&self.base)?
            || digest(&local::read(
                &self.base.join("selection.json"),
                store::RECORD_LIMIT,
                guard,
            )?) != self.selection
            || digest(&local::read(
                &self.base.join("trust.json"),
                trust::RECORD_LIMIT,
                guard,
            )?) != self.trust
        {
            return Err(Error::Busy);
        }
        Ok(())
    }
}

fn interrupted(base: &Path) -> Result<bool> {
    Ok(local::file(&base.join("selection.pending"))?
        || local::file(&base.join("trust.pending"))?
        || local::dir(&base.join("stage"), true)?)
}

fn inspect_one(root: &Path, id: &str, guard: &Guard<'_>) -> Result<View> {
    let base = root.join(id);
    let path = base.join("install.lock");
    if !local::dir(&base, true)? || !local::file(&path)? {
        return Err(missing());
    }
    let lock = File::open(path)?;
    if !lock.metadata()?.is_file() {
        return Err(Error::Path);
    }
    lock.try_lock_shared().map_err(|error| match error {
        TryLockError::WouldBlock => Error::Busy,
        TryLockError::Error(e) => Error::Io(e),
    })?;
    if interrupted(&base)? {
        return Err(missing());
    }
    let trust = Trust::load(&base, id, guard)?.ok_or_else(missing)?;
    guard.check()?;
    let expiry = trust.expiry()?;
    // Verify signatures even on expired evidence. This historical instant
    // is for diagnostics only. Eligibility always uses the real clock.
    let index = if trust.complete {
        let at = if expiry <= guard.now {
            expiry
                .checked_sub(jiff::SignedDuration::from_secs(1))
                .map_err(|_| Error::State)?
        } else {
            guard.now
        };
        Some(trust.cached_index(at)?)
    } else {
        None
    };
    guard.check()?;
    let selection = Selection::record(&base, Some(&trust), guard)?.ok_or_else(missing)?;
    let release = &selection.current.release;
    let authenticated = match index.map(|i| i.select(&release.custom.version)) {
        Some(Ok(target)) if target == release => true,
        // A different digest for an immutable ID/version/target is a conflict.
        Some(Ok(target)) if target.custom == release.custom => return Err(Error::Conflict),
        Some(Err(Error::Ineligible)) | Some(Ok(_)) | None => false,
        Some(Err(error)) => return Err(error),
    };
    // Matching local receipts alone cannot establish an unsupported signed profile.
    let (_, archive) = match selection.current.checked(&base, guard) {
        Err(Error::Unsupported) if !authenticated => return Err(Error::Archive),
        other => other?,
    };
    let evidence = match index {
        None => Evidence::Incomplete,
        Some(_) if expiry <= guard.now => Evidence::Expired,
        Some(_) if authenticated => Evidence::Verified,
        Some(_) => Evidence::Withdrawn,
    };
    guard.check()?;
    Ok(View {
        _lock: lock,
        base,
        id: id.to_owned(),
        version: archive.version().to_owned(),
        evidence,
        expiry,
        components: archive.components().map(|c| c.id.to_owned()).collect(),
        trust: digest(&local::encode(&trust)?),
        selection: digest(&local::encode(&selection)?),
    })
}
