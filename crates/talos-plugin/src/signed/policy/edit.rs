//! Explicit, compare-before-publish policy changes (ADR-124 and ADR-127).

use super::{Exclusion, LIMIT, Language, MAX_EXCLUSIONS, NAME, PENDING, parse, read};
use crate::ResolutionLimits;
use crate::signed::{
    Error, Guard, Result, approval_digest, digest, discovery, guarded, local, valid_hash,
    valid_store_id,
};
use serde::Serialize;
use std::{fs, io::ErrorKind, path::Path};

/// Change one managed Bundle exclusion. The operator supplies the private root.
#[derive(Clone, Copy)]
pub struct Request<'a> {
    /// Absolute managed store, independent of project configuration.
    pub root: &'a Path,
    /// Exact Bundle ID, including for an absent package.
    pub id: &'a str,
    /// Set a choice or use `None` to clear it. This never authorizes execution.
    pub exclusion: Option<Exclusion>,
}

/// Reviewable local edit. A missing digest denotes an absent policy file.
#[derive(Serialize)]
pub struct Preview<'a> {
    operation: &'static str,
    destination: &'a Path,
    bundle_id: &'a str,
    prior_exclusion: Option<Exclusion>,
    requested_exclusion: Option<Exclusion>,
    prior_sha256: Option<String>,
    proposed_sha256: Option<String>,
    pub(in crate::signed) will_write: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    revision: Option<RevisionChange>,
}

#[derive(Serialize)]
struct RevisionChange {
    before: u32,
    after: u32,
    schema_version: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    migration_warning: Option<&'static str>,
}

impl Preview<'_> {
    /// Bind approval to this exact preview. The caller must obtain consent separately.
    pub fn approval_digest(&self) -> Result<String> {
        approval_digest(self)
    }
}

pub(in crate::signed) struct Plan<'a> {
    pub(in crate::signed) preview: Preview<'a>,
    replacement: Option<Vec<u8>>,
}

pub(in crate::signed) fn plan<'a>(req: &Request<'a>, guard: &Guard<'_>) -> Result<Plan<'a>> {
    if !valid_store_id(req.id) {
        return Err(Error::Policy);
    }
    let input = discovery::policy_input(req.root, guard)?;
    let mut policy = parse(input.as_deref()).map_err(|_| Error::Policy)?;
    let prior = policy.exclusions.get(req.id).copied();
    let mut revision = None;
    let replacement = if prior == req.exclusion {
        None
    } else {
        match req.exclusion {
            Some(choice) => {
                policy.exclusions.insert(req.id.to_owned(), choice);
            }
            None => {
                policy.exclusions.remove(req.id);
            }
        }
        if policy.exclusions.len() > MAX_EXCLUSIONS {
            return Err(Error::Policy);
        }
        if let Ok(language) = Language::for_id(req.id) {
            let migration_warning = (policy.schema_version == 1).then_some(
                "Upgrade all clients before approval. Older clients reject the entire schema 2 discovery policy, including other languages. Keep the latest policy and its revisions.",
            );
            let counter = policy.revisions.get_or_insert_default().counter(language);
            let before = *counter;
            *counter = before.checked_add(1).ok_or(Error::Policy)?;
            policy.schema_version = 2;
            revision = Some(RevisionChange {
                before,
                after: *counter,
                schema_version: policy.schema_version,
                migration_warning,
            });
        }
        let bytes = local::encode(&policy)?;
        if bytes.len() > LIMIT {
            return Err(Error::Policy);
        }
        Some(bytes)
    };
    guard.check()?;
    let preview = Preview {
        operation: if revision.is_some() {
            "talos.bundle.policy.v2"
        } else {
            "talos.bundle.policy.v1"
        },
        revision,
        destination: req.root,
        bundle_id: req.id,
        prior_exclusion: prior,
        requested_exclusion: req.exclusion,
        prior_sha256: input.as_deref().map(digest),
        proposed_sha256: replacement.as_deref().or(input.as_deref()).map(digest),
        will_write: replacement.is_some(),
    };
    Ok(Plan {
        preview,
        replacement,
    })
}

/// Inspect the effect of a single policy change without modifying the store.
pub fn preview<'a>(
    req: &Request<'a>,
    limits: ResolutionLimits,
    cancelled: impl Fn() -> bool,
) -> Result<Preview<'a>> {
    guarded(limits, cancelled, |guard| Ok(plan(req, guard)?.preview))
}

/// Apply an operator-approved preview. A changed language revision prevents further admission under earlier consent.
/// Use an operator-controlled filesystem with atomic same-directory replacement. Coordinate
/// manual edits separately and inspect interrupted staging before retrying.
pub fn apply(
    req: &Request<'_>,
    approval: &str,
    limits: ResolutionLimits,
    cancelled: impl Fn() -> bool,
) -> Result<()> {
    guarded(limits, cancelled, |guard| {
        let plan = plan(req, guard)?;
        if !valid_hash(approval) || plan.preview.approval_digest()? != approval {
            return Err(Error::Consent);
        }
        guard.check()?;
        if plan.replacement.is_none() {
            return Ok(());
        }
        local::mkdir(req.root)?;
        publish(&plan, guard)
    })
}

// Uninstall must own the writer name even when the prior choice was removed.
// The decision is final at rename (or the locked no-change comparison).
pub(in crate::signed) fn publish(plan: &Plan<'_>, guard: &Guard<'_>) -> Result<()> {
    publish_with(plan, guard, || Ok(()))
}

pub(in crate::signed) fn publish_with<G>(
    plan: &Plan<'_>,
    guard: &Guard<'_>,
    enter: impl FnOnce() -> Result<G>,
) -> Result<()> {
    guard.check()?;
    let root = plan.preview.destination;
    let path = root.join(PENDING);
    let (file, mut pending) = reserve(&path)?;
    let recheck = || {
        guard.check()?;
        if read(root, guard)?.as_deref().map(digest) != plan.preview.prior_sha256 {
            return Err(Error::Consent);
        }
        guard.check()
    };
    recheck()?;
    let Some(bytes) = plan.replacement.as_deref() else {
        drop(file);
        // An abandoned pending file would block discovery of other IDs.
        // Propagate failure before any selection or payload change.
        fs::remove_file(&path)?;
        pending.0 = None;
        return Ok(());
    };
    local::write_chunks(file, bytes, guard)?;
    if local::read(&path, LIMIT, guard)? != bytes {
        return Err(Error::Integrity);
    }
    recheck()?;
    let _permit = enter()?;
    fs::rename(&path, root.join(NAME))?;
    // The pending name is free for the next writer immediately after rename.
    pending.0 = None;
    Ok(())
}

// The installer reserves the same writer name only at selection publication.
// Dropping its reservation never replaces the committed policy.
pub(in crate::signed) fn reserve(path: &Path) -> Result<(fs::File, Pending<'_>)> {
    let file = local::private_options()
        .create_new(true)
        .open(path)
        .map_err(|error| {
            if error.kind() == ErrorKind::AlreadyExists {
                Error::PolicyPending
            } else {
                error.into()
            }
        })?;
    Ok((file, Pending(Some(path))))
}

// Only constructed after successful exclusive creation. Preserve pre-existing files.
pub(in crate::signed) struct Pending<'a>(Option<&'a Path>);

impl Drop for Pending<'_> {
    fn drop(&mut self) {
        if let Some(path) = self.0 {
            let _ = local::remove_file(path);
        }
    }
}
