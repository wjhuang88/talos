//! Explicit removal of verified payloads from one private signed store (ADR-126).
//! Requires reliable local file locks. Stop older hosts before using this API.

use super::{
    Error, Guard, Record, Result, Trust, approval_digest, digest,
    discovery::{Exclusion, inventory},
    local, policy, store, target, valid_hash, validate_store, with_budget,
};
use crate::ResolutionLimits;
use serde::Serialize;
use std::{collections::BTreeMap, fs, path::Path};

/// One retained release. Missing payloads contribute no bytes to this operation.
#[derive(Serialize)]
pub struct Version {
    /// Canonical three-part release version.
    pub version: String,
    /// SHA-256 of the immutable local receipt.
    pub receipt_sha256: String,
    /// Whether this exact payload is present and will be removed.
    pub present: bool,
    /// Original file size from the receipt.
    pub bytes: u64,
    /// SHA-256 of the original TBND file.
    pub sha256: String,
}

/// Exact offline operation, including the prior local selection and proposed exclusion.
/// Review the complete serialized value before approving it.
#[derive(Serialize)]
pub struct Preview<'a> {
    operation: &'static str,
    destination: &'a Path,
    bundle_id: &'a str,
    initial_root_sha256: String,
    trust_sha256: String,
    selection_sha256: String,
    prior_selection: Record,
    policy: policy::Preview<'a>,
    /// Verified releases in numeric version order.
    pub versions: Vec<Version>,
    /// Sum of the file lengths to unlink. This does not estimate physical free space.
    pub bytes_to_remove: u64,
    warning: &'static str,
}

impl Preview<'_> {
    /// Bind this operation to the store, retained history, policy and exact payloads.
    pub fn approval_digest(&self) -> Result<String> {
        approval_digest(self)
    }
}

/// Inspect without creating locks, fetching data, running code or changing the store.
pub fn preview<'a>(
    root: &'a Path,
    id: &'a str,
    limits: ResolutionLimits,
    cancelled: impl Fn() -> bool,
) -> Result<Preview<'a>> {
    with_budget(limits, cancelled, |guard| {
        validate_store(root, id)?;
        let _lock = inventory::shared_lock(&root.join(id))?;
        let plan = inspect(root, id, guard)?;
        guard.check()?;
        Ok(plan)
    })
}

/// Remove only the files in an explicitly approved preview. No rollback or execution
/// remains selected. Check status and obtain fresh consent after an interruption.
pub fn apply(
    root: &Path,
    id: &str,
    approval: &str,
    limits: ResolutionLimits,
    cancelled: impl Fn() -> bool,
) -> Result<()> {
    with_budget(limits, cancelled, |guard| {
        if !valid_hash(approval) {
            return Err(Error::Consent);
        }
        validate_store(root, id)?;
        let base = root.join(id);
        let _writer = local::exclusive_lock(&base.join("install.lock"))?;
        let plan = inspect(root, id, guard)?;
        if plan.approval_digest()? != approval {
            return Err(Error::Consent);
        }

        if plan.bytes_to_remove == 0
            && !plan.policy.will_write
            && plan.prior_selection.selected().is_none()
        {
            return guard.check();
        }

        // Finish all ordinary reads first. On Windows exclusive receipt locks
        // also block reads from separate handles, including our own.
        let mut leases = Vec::new();
        let versions = base.join("versions");
        for version in &plan.versions {
            guard.check()?;
            leases.push(local::exclusive_lock(
                &versions.join(&version.version).join("receipt.json"),
            )?);
        }
        let edit = policy::plan(&choice(root, id), guard)?;
        if edit.preview.approval_digest()? != plan.policy.approval_digest()? {
            return Err(Error::Consent);
        }
        policy::publish(&edit, guard)?;
        let mut removed = 0;
        cleanup(&base, &plan, &mut removed, guard).map_err(|source| Error::Interrupted {
            removed,
            source: Box::new(source),
        })
    })
}

fn choice<'a>(root: &'a Path, id: &'a str) -> policy::Request<'a> {
    policy::Request {
        root,
        id,
        exclusion: Some(Exclusion::Removed),
    }
}

fn inspect<'a>(root: &'a Path, id: &'a str, guard: &Guard<'_>) -> Result<Preview<'a>> {
    let policy = policy::plan(&choice(root, id), guard)?.preview;
    let base = root.join(id);
    let mut expected = vec!["install.lock", "trust.json", "selection.json", "versions"];
    for entry in fs::read_dir(&base)? {
        guard.check()?;
        let name = entry?.file_name();
        let i = expected
            .iter()
            .position(|n| name == *n)
            .ok_or(Error::Unmanaged)?;
        expected.swap_remove(i);
    }
    if !expected.is_empty() || fs::metadata(base.join("install.lock"))?.len() != 0 {
        return Err(Error::Unmanaged);
    }
    let trust = Trust::load(&base, id, guard)?.ok_or(Error::State)?;
    let index = trust.historical_index(guard.now)?;
    let record = Record::read_record(&base, Some(&trust), guard)?.ok_or(Error::State)?;
    let dir = base.join("versions");
    if !local::dir(&dir, true)? {
        return Err(Error::State);
    }
    let mut names = BTreeMap::new();
    for entry in fs::read_dir(&dir)? {
        guard.check()?;
        if names.len() >= 64 {
            return Err(Error::Limit);
        }
        let name = entry?.file_name().into_string().map_err(|_| Error::Path)?;
        if names.insert(target::version(&name)?, name).is_some() {
            return Err(Error::Ambiguous);
        }
    }
    let mut required = BTreeMap::new();
    if let Some(selected) = record.selected() {
        for receipt in std::iter::once(&selected.current).chain(&selected.previous) {
            required.insert(receipt.version(), receipt);
        }
    }
    let mut versions = Vec::new();
    let mut bytes_to_remove = 0;
    for name in names.into_values() {
        guard.check()?;
        let path = dir.join(&name);
        let item = inspect_version(
            &path,
            &name,
            required.remove(name.as_str()),
            &trust,
            index,
            guard,
        )?;
        if item.present {
            bytes_to_remove += item.bytes;
        }
        versions.push(item);
    }
    if !required.is_empty() {
        return Err(Error::State);
    }
    Ok(Preview {
        operation: "talos.bundle.uninstall.v1",
        destination: root,
        bundle_id: id,
        trust_sha256: digest(&local::encode(&trust)?),
        initial_root_sha256: trust.initial,
        selection_sha256: digest(&local::encode(&record)?),
        prior_selection: record,
        policy,
        versions,
        bytes_to_remove,
        warning: "Stop older Talos processes first. Removes all listed present TBND files and rollback. Keeps trust, receipts and the removed exclusion. Reinstall requires fresh approval and does not clear policy.",
    })
}

fn inspect_version(
    path: &Path,
    name: &str,
    selected: Option<&store::Receipt>,
    trust: &Trust,
    index: &super::profile::Envelope,
    guard: &Guard<'_>,
) -> Result<Version> {
    if !local::dir(path, true)? {
        return Err(Error::Path);
    }
    let (mut receipt, mut present) = (false, false);
    for entry in fs::read_dir(path)? {
        guard.check()?;
        match entry?.file_name().to_str() {
            Some("receipt.json") if !receipt => receipt = true,
            Some("bundle.tbnd") if !present => present = true,
            _ => return Err(Error::Unmanaged),
        }
    }
    if !receipt {
        return Err(Error::State);
    }
    let stored: store::Receipt =
        local::record(&path.join("receipt.json"), store::RECORD_LIMIT, guard)?
            .ok_or(Error::State)?;
    stored.validate(trust)?;
    if stored.version() != name {
        return Err(Error::Identity);
    }
    if let Some(selected) = selected {
        selected.check_retained(&stored)?;
        if !present {
            return Err(Error::Conflict);
        }
    }
    let target = &stored.release;
    match index.select(name) {
        Ok(t) if t != target => return Err(Error::Conflict),
        Ok(_) | Err(Error::Ineligible) => {}
        Err(e) => return Err(e),
    }
    if present {
        let bytes = local::read(&path.join("bundle.tbnd"), target.length, guard)?;
        target.admit(&bytes, guard)?;
    }
    Ok(Version {
        version: name.to_owned(),
        receipt_sha256: digest(&local::encode(&stored)?),
        present,
        bytes: target.length as u64,
        sha256: target.hashes.sha256.clone(),
    })
}

fn cleanup(base: &Path, plan: &Preview<'_>, removed: &mut usize, guard: &Guard<'_>) -> Result<()> {
    if plan.prior_selection.selected().is_some() {
        let bytes = local::encode(&plan.prior_selection.deselected())?;
        let pending = base.join("selection.pending");
        guard.check()?;
        let file = local::private_options().create_new(true).open(&pending)?;
        let result: Result<()> = (|| {
            local::write_chunks(file, &bytes, guard)?;
            guard.check()?;
            fs::rename(&pending, base.join("selection.json"))?;
            Ok(())
        })();
        if result.is_err() {
            let _ = local::remove_file(&pending);
        }
        result?;
    }
    for item in plan.versions.iter().filter(|v| v.present) {
        guard.check()?;
        let path = base
            .join("versions")
            .join(&item.version)
            .join("bundle.tbnd");
        if !local::file(&path)? {
            return Err(Error::State);
        }
        fs::remove_file(path)?;
        *removed += 1;
    }
    Ok(())
}
