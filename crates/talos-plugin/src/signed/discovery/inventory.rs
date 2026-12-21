//! Inspect only the selected version and authenticated local records, under shared locks.

use super::super::{Selection, Trust, digest, store, target::Admitted, trust};
use super::*;
use crate::archive::PortableArchive;
use std::fs;

#[derive(Default, PartialEq)]
struct Inventory {
    present: bool,
    policy: bool,
    ids: BTreeSet<String>,
    malformed: bool,
}

fn enumerate(root: &Path, guard: &Guard<'_>, editing: bool) -> Result<Inventory> {
    enumerate_with_writer(root, guard, editing, false)
}

fn enumerate_with_writer(
    root: &Path,
    guard: &Guard<'_>,
    editing: bool,
    reserved: bool,
) -> Result<Inventory> {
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
            if reserved && name == policy::PENDING {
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

// Keep checked bytes private. Callers using captured candidates must
// retain the returned locks and reject incomplete or conflicting results.
pub(in crate::signed) fn collect(
    root: &Path,
    sources: &[Source],
    guard: &Guard<'_>,
    report: &mut Report,
    capture: impl FnMut(&Trust, &Selection, &store::Receipt, &PortableArchive) -> Result<()>,
) -> Result<(Vec<View>, Option<Vec<u8>>)> {
    collect_for(root, sources, guard, report, None, capture)
}

// Acquire the real writer lock in inventory order for an approved choice.
// Never try to upgrade a shared lock or reopen an exclusively locked file.
pub(in crate::signed) fn collect_for(
    root: &Path,
    sources: &[Source],
    guard: &Guard<'_>,
    report: &mut Report,
    writer: Option<Language>,
    mut capture: impl FnMut(&Trust, &Selection, &store::Receipt, &PortableArchive) -> Result<()>,
) -> Result<(Vec<View>, Option<Vec<u8>>)> {
    let inventory = match enumerate(root, guard, false) {
        Ok(inventory) => inventory,
        Err(error) => {
            if matches!(error, Error::Limit) {
                report.issues.insert(Issue::Candidates);
            } else {
                report.issue(&error, Issue::Inventory);
            }
            report.add_sources(sources, guard)?;
            return Ok((Vec::new(), None));
        }
    };
    if inventory.malformed {
        report.issues.insert(Issue::Inventory);
    }
    let raw = policy::read(root, guard);
    let exclusions = match &raw {
        Ok(bytes) if bytes.is_some() == inventory.policy => policy::parse(bytes.as_deref())
            .map(|policy| policy.exclusions)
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
        match inspect_one(
            root,
            &id,
            guard,
            writer.is_some_and(|lang| lang.id() == id),
            &mut capture,
        ) {
            Ok(view) => {
                row.evidence = view.evidence;
                if row.evidence == Evidence::Removed {
                    report.push(row);
                    selected.push(view);
                    continue;
                }
                row.version = Some(view.version.clone());
                row.carrier = view.carrier;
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
    if let Ok(before) = &raw {
        match policy::read(root, guard) {
            Ok(after) if *before == after => {}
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
    // The caller must reject incomplete reports. Return the exact bytes
    // that determined eligibility, never a second policy snapshot.
    Ok((selected, raw.ok().flatten()))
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

pub(in crate::signed) fn recheck(
    root: &Path,
    views: &[View],
    policy_bytes: Option<&[u8]>,
    guard: &Guard<'_>,
) -> Result<()> {
    recheck_publication(root, views, policy_bytes, None, guard)
}

// Only an editor holding both the per-ID lock and its policy reservation may
// allow its own two staging files during the final comparison.
pub(in crate::signed) fn recheck_publication(
    root: &Path,
    views: &[View],
    policy_bytes: Option<&[u8]>,
    writer: Option<Language>,
    guard: &Guard<'_>,
) -> Result<()> {
    let current = enumerate_with_writer(root, guard, false, writer.is_some())?;
    if !current.present
        || current.malformed
        || current.ids.len() != views.len()
        || current.policy != policy_bytes.is_some()
    {
        return Err(Error::Session);
    }
    for view in views {
        if !current.ids.contains(&view.id) {
            return Err(Error::Session);
        }
        view.recheck_for(guard, writer.is_some_and(|lang| lang.id() == view.id))?;
    }
    if policy::read(root, guard)?.as_deref() != policy_bytes {
        return Err(Error::Session);
    }
    guard.check()
}

// An interactive request never upgrades an existing selection. Between
// checks release other IDs' shared locks. At publication retain them through
// the rename. Only a writer that owns the pending name may omit it.
pub(in crate::signed) fn recheck_absence(
    root: &Path,
    language: Language,
    revision: u32,
    views: &[View],
    owned_install: bool,
    reserved: bool,
    guard: &Guard<'_>,
) -> Result<Vec<local::StoreLock>> {
    let mut current = enumerate_with_writer(root, guard, false, reserved)?;
    let id = language.id();
    let bytes = policy::read(root, guard)?;
    let policy = policy::parse(bytes.as_deref())?;
    if current.malformed
        || current.policy != bytes.is_some()
        || policy.exclusions.contains_key(id)
        || policy.revision(language) != revision
        || current.ids.remove(id) != owned_install
        || current.ids.len() != views.len()
        || current.ids.len() >= MAX_CANDIDATES
    {
        return Err(Error::Consent);
    }
    let mut locks = Vec::new();
    for view in views {
        if !current.ids.contains(&view.id) {
            return Err(Error::Consent);
        }
        locks.push(shared_lock(&view.base)?);
        view.recheck(guard)?;
        if view.expiry <= Timestamp::now() && view.evidence == Evidence::Verified {
            return Err(Error::Expired);
        }
    }
    guard.check()?;
    Ok(locks)
}

fn missing() -> Error {
    std::io::Error::from(std::io::ErrorKind::NotFound).into()
}

pub(in crate::signed) struct View {
    lock: Option<local::StoreLock>,
    base: PathBuf,
    id: String,
    version: String,
    evidence: Evidence,
    pub(in crate::signed) saved: Option<Language>,
    expiry: Timestamp,
    components: Vec<String>,
    carrier: Option<&'static str>,
    trust: String,
    selection: String,
}

impl View {
    pub(in crate::signed) fn release_lock(&mut self) {
        self.lock.take();
    }

    pub(in crate::signed) fn recheck(&self, guard: &Guard<'_>) -> Result<()> {
        self.recheck_for(guard, false)
    }

    fn recheck_for(&self, guard: &Guard<'_>, staged: bool) -> Result<()> {
        if !local::dir(&self.base, true)?
            || !local::file(&self.base.join("install.lock"))?
            || local::file(&self.base.join("selection.pending"))? != staged
            || local::file(&self.base.join("trust.pending"))?
            || local::dir(&self.base.join("stage"), true)?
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

pub(in crate::signed) fn shared_lock(base: &Path) -> Result<local::StoreLock> {
    selection_lock(base, false)
}

pub(in crate::signed) fn selection_lock(base: &Path, writer: bool) -> Result<local::StoreLock> {
    let path = base.join("install.lock");
    if !local::dir(base, true)? || !local::file(&path)? {
        return Err(missing());
    }
    let lock = if writer {
        local::exclusive_lock(&path)?
    } else {
        local::shared_lock(&path)?
    };
    if interrupted(base)? {
        return Err(missing());
    }
    Ok(lock)
}

fn inspect_one(
    root: &Path,
    id: &str,
    guard: &Guard<'_>,
    writer: bool,
    capture: &mut impl FnMut(&Trust, &Selection, &store::Receipt, &PortableArchive) -> Result<()>,
) -> Result<View> {
    let base = root.join(id);
    let lock = selection_lock(&base, writer)?;
    let trust = Trust::load(&base, id, guard)?.ok_or_else(missing)?;
    guard.check()?;
    let expiry = trust.expiry()?;
    // Verify signatures even on expired evidence. This historical instant
    // is for diagnostics only. Eligibility always uses the real clock.
    let index = if trust.complete {
        Some(trust.historical_index(guard.now)?)
    } else {
        None
    };
    guard.check()?;
    let record = store::Record::read_record(&base, Some(&trust), guard)?.ok_or_else(missing)?;
    let Some(selection) = record.selected() else {
        return Ok(View {
            lock: Some(lock),
            base,
            id: id.to_owned(),
            version: String::new(),
            evidence: Evidence::Removed,
            saved: None,
            expiry,
            components: Vec::new(),
            carrier: None,
            trust: digest(&local::encode(&trust)?),
            selection: digest(&local::encode(&record)?),
        });
    };
    let release = &selection.current.release;
    let authenticated = match index.map(|i| i.select(&release.custom.version)) {
        Some(Ok(target)) if target == release => true,
        // A different digest for an immutable ID/version/target is a conflict.
        Some(Ok(target)) if target.custom == release.custom => return Err(Error::Conflict),
        Some(Err(Error::Ineligible)) | Some(Ok(_)) | None => false,
        Some(Err(error)) => return Err(error),
    };
    // Matching local receipts alone cannot establish an unsupported signed profile.
    let (_, archive, stored) = match selection.current.checked(&base, &trust, guard) {
        Err(Error::Unsupported) if !authenticated => return Err(Error::Archive),
        other => other?,
    };
    let evidence = match index {
        None => Evidence::Incomplete,
        Some(_) if expiry <= guard.now => Evidence::Expired,
        Some(_) if authenticated => Evidence::Verified,
        Some(_) => Evidence::Withdrawn,
    };
    let (carrier, components) = match archive {
        Admitted::Portable(archive) => {
            if evidence == Evidence::Verified {
                capture(&trust, selection, &stored, &archive)?;
            }
            (
                "wasm",
                archive.components().map(|c| c.id.to_owned()).collect(),
            )
        }
        Admitted::Native(ids) => ("helper", ids),
    };
    guard.check()?;
    Ok(View {
        lock: Some(lock),
        base,
        id: id.to_owned(),
        version: release.custom.version.clone(),
        evidence,
        saved: selection
            .saved_choice
            .as_ref()
            .map(|_| Language::for_id(id))
            .transpose()?,
        expiry,
        components,
        carrier: Some(carrier),
        trust: digest(&local::encode(&trust)?),
        selection: digest(&local::encode(selection)?),
    })
}
