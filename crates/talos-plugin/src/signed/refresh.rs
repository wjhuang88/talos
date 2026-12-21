//! Explicit metadata renewal or withdrawal for an installed language (ADR-144).
//! The caller supplies the bounded GitHub Releases transport. No package is fetched.

use super::{
    Error, Guard, Progress, Proof, Record, Repository, Result, Trust, approval_digest, digest,
    discovery::Exclusion,
    download::{self, Language},
    eligibility, guarded, local, policy, valid_hash, validate_store,
};
use crate::ResolutionLimits;
use jiff::Timestamp;
use serde::Serialize;
use std::path::Path;

/// Refresh a single selection under its existing trust anchor.
pub struct Request<'a> {
    /// Absolute private store containing the installed package.
    pub root: &'a Path,
    /// One installed portable language.
    pub language: Language,
    /// Independently authenticated SHA-256 of the initial root.
    pub pin: &'a str,
    /// Exact GitHub release containing the index. May differ from the installed version.
    pub release: &'a str,
}

/// Inspect this complete report before consenting to the trust change.
#[derive(Serialize)]
pub struct Preview<'a> {
    schema_version: u8,
    operation: &'static str,
    destination: &'a Path,
    bundle_id: &'static str,
    source: String,
    release: &'a str,
    initial_root_sha256: &'a str,
    prior_trust_sha256: String,
    prior_selection: Record,
    prior_eligibility: &'static str,
    exclusion: Option<Exclusion>,
    policy_revision: u32,
    verified_chain: Vec<Proof>,
    earliest_expiry: String,
    eligibility: &'static str,
    warning: &'static str,
}

impl Preview<'_> {
    /// Bind a refresh approval to the exact local state and authenticated offer.
    pub fn approval_digest(&self) -> Result<String> {
        approval_digest(self)
    }
}

fn restriction(req: &Request<'_>, guard: &Guard<'_>) -> Result<(Option<Exclusion>, u32)> {
    let policy = policy::parse(policy::read(req.root, guard)?.as_deref())?;
    let exclusion = policy.exclusions.get(req.language.id()).copied();
    if exclusion == Some(Exclusion::Removed) {
        return Err(Error::Ineligible);
    }
    Ok((exclusion, policy.revision(req.language)))
}

fn plan<'a>(
    req: &Request<'a>,
    fetch: &mut dyn download::Fetch,
    guard: &Guard<'_>,
) -> Result<(Preview<'a>, Progress)> {
    let id = req.language.id();
    let source = req.language.github_base(req.release)?;
    validate_store(req.root, id)?;
    let base = req.root.join(id);
    let trust = Trust::load(&base, id, guard)?.ok_or(Error::State)?;
    if trust.initial != req.pin {
        return Err(Error::Pin);
    }
    let (exclusion, policy_revision) = restriction(req, guard)?;
    let record = Record::read_record(&base, Some(&trust), guard)?.ok_or(Error::State)?;
    let selection = record.selected().ok_or(Error::Ineligible)?;
    // Local installs can use a broader portable profile. Require the single
    // language shape even for a selection that never went through download.
    let (_, archive, _) = selection.current.checked(&base, &trust, guard)?;
    download::check_language(archive.portable()?)?;
    drop(archive);
    let prior_eligibility = if !trust.complete {
        "incomplete"
    } else {
        let index = trust.historical_index(guard.now)?;
        if trust.expiry()? <= guard.now {
            "expired"
        } else {
            eligibility(index, selection)
        }
    };
    let prior_trust_sha256 = digest(&local::encode(&trust)?);
    let mut progress = Progress::inspect(
        &mut Repository::Https(fetch),
        id,
        req.pin,
        Some(trust),
        guard,
    )?;
    if let Some(error) = progress.failure.take() {
        return Err(error);
    }
    let index = progress.end.cached_index(Timestamp::now())?;
    let eligibility = eligibility(index, selection);
    let verified_chain = std::iter::once(&progress.start.root)
        .chain(&progress.updates)
        .map(Proof::of)
        .collect::<Result<Vec<_>>>()?;
    let report = Preview {
        schema_version: 1,
        operation: "refresh",
        destination: req.root,
        bundle_id: id,
        source,
        release: req.release,
        initial_root_sha256: req.pin,
        prior_trust_sha256,
        prior_selection: record,
        prior_eligibility,
        exclusion,
        policy_revision,
        verified_chain,
        earliest_expiry: progress.end.expiry()?.to_string(),
        eligibility,
        warning: "Approval saves signed metadata only. Withdrawal can block the next use. Renewal can restore eligibility for saved choices. Local exclusions still apply.",
    };
    guard.check()?;
    Ok((report, progress))
}

/// Read only. Run on a blocking worker. Resolve each metadata path against
/// [Language::github_base] with the ADR-138 transport, honoring the supplied
/// byte limit. Return None only for a confirmed first-origin HTTP 404.
pub fn preview<'a>(
    request: &Request<'a>,
    limits: ResolutionLimits,
    cancelled: impl Fn() -> bool,
    mut fetch: impl FnMut(&str, usize) -> Result<Option<Vec<u8>>>,
) -> Result<Preview<'a>> {
    guarded(limits, cancelled, |guard| {
        Ok(plan(request, &mut fetch, guard)?.0)
    })
}

/// Recheck the approved preview before and under the installation lock.
/// Only trust progress is written. After an interrupted write inspect status
/// and preview again. The [preview] transport contract applies to both reads.
pub fn apply<'a>(
    request: &Request<'a>,
    approval: &str,
    limits: ResolutionLimits,
    cancelled: impl Fn() -> bool,
    mut fetch: impl FnMut(&str, usize) -> Result<Option<Vec<u8>>>,
) -> Result<Preview<'a>> {
    guarded(limits, cancelled, |guard| {
        if !valid_hash(approval)
            || plan(request, &mut fetch, guard)?.0.approval_digest()? != approval
        {
            return Err(Error::Consent);
        }
        let base = request.root.join(request.language.id());
        let _lock = local::exclusive_lock(&base.join("install.lock"))?;
        let (report, progress) = plan(request, &mut fetch, guard)?;
        if report.approval_digest()? != approval
            || restriction(request, guard)? != (report.exclusion, report.policy_revision)
        {
            return Err(Error::Consent);
        }
        guard.check()?;
        if progress.end.expiry()? <= Timestamp::now() {
            return Err(Error::Expired);
        }
        // Installation recovery also removes staged payloads and selections.
        // Only trust.pending belongs to this writer.
        if let Err(error) = progress.commit(&base, false, guard) {
            local::remove_file(&base.join("trust.pending"))?;
            return Err(error);
        }
        Ok(report)
    })
}
