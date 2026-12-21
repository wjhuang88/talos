//! Signed Bundles (ADR-117 through ADR-120, ADR-124 through ADR-127, ADR-129, ADR-131 and ADR-137). The application owns
//! transport. Only explicitly approved operations can change the private store.

pub mod demand;
pub mod discovery;
pub mod download;
mod installed;
mod local;
pub mod native;
pub mod policy;
mod profile;
pub mod publisher;
#[cfg(any(test, feature = "publisher-review"))]
pub mod publisher_review;
pub mod refresh;
#[cfg(all(feature = "wasm", feature = "code-intelligence"))]
pub mod session;
mod store;
mod target;
#[cfg(test)]
mod tests;
mod trust;
pub mod uninstall;

use crate::ResolutionLimits;
use jiff::Timestamp;
use schemars::JsonSchema;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{path::Path, time::Instant};

type Result<T> = std::result::Result<T, Error>;

/// Bounded diagnostics for signed Bundle operations.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// The repository address is not a canonical permitted HTTPS base.
    #[error("expected a canonical public HTTPS repository base")]
    Endpoint,
    /// DNS failed or returned a disallowed address.
    #[error("bundle repository resolution failed or returned a non-public address")]
    Resolution,
    /// The application could not complete the approved HTTPS request.
    #[error("bundle HTTPS request failed, check connectivity and the server certificate")]
    Transport,
    /// Confirmed temporary unavailability of one approved HTTPS source (ADR-129).
    #[error("bundle repository temporarily unavailable")]
    Unavailable,
    /// The server did not supply a complete, unencoded response.
    #[error("missing or invalid bundle HTTPS response, use a direct repository endpoint")]
    Response,
    /// A network, local inspection or archive budget was exhausted.
    #[error("bundle operation exceeded its resource limits")]
    Limit,
    /// Consent was denied or inputs changed.
    #[error("explicit approval of this exact preview is required")]
    Consent,
    /// The complete inventory or a selected language cannot support session use.
    #[error("language unavailable, check bundle list, policy and the signed installation")]
    Session,
    /// The installed language has no persistent generation counter yet.
    #[error(
        "first preview and approve bundle prepare-choice for this language, then request a separate remember preview"
    )]
    PrepareChoice,
    /// A schema 6 record cannot be prepared twice.
    #[error("already prepared for saved language choices")]
    AlreadyPrepared,
    /// The isolated language probe failed before registration.
    #[error("installed language failed WASM admission")]
    Guest,
    /// The policy, Bundle ID or bounded root inventory is invalid.
    #[error(
        "check the Bundle ID, private store entries and discovery.json (schema 1 or 2, up to 64 exclusions and 16 KiB). Preserve both revision counters"
    )]
    Policy,
    /// Another policy writer or an interrupted attempt owns the pending name.
    #[error("discovery.pending already exists, wait for writers to stop and inspect the store")]
    PolicyPending,
    /// Cancellation or deadline elapsed.
    #[error("bundle operation cancelled or timed out")]
    Cancelled,
    /// The approved cleanup stopped after the exclusion decision.
    #[error(
        "uninstall interrupted after {removed} payloads removed. Inspect status and preview again"
    )]
    Interrupted {
        /// Number of files already unlinked by this attempt.
        removed: usize,
        /// Cause of the interruption.
        #[source]
        source: Box<Error>,
    },
    /// Another writer or a live version lease holds the lock.
    #[error("bundle is busy, close users of the version or wait for the writer")]
    Busy,
    /// A library panicked.
    #[error("bundle verification dependency failed")]
    Dependency,
    /// Unsafe or overlapping paths, aliases or non-regular files.
    #[error(
        "expected separate absolute local paths without links and a private installation directory"
    )]
    Path,
    /// Failure accessing a local file.
    #[error("offline bundle I/O failed ({0})")]
    Io(#[from] std::io::Error),
    /// Invalid or missing local records.
    #[error("invalid or inconsistent local bundle records")]
    State,
    /// A first install encountered unrelated files in its per-Bundle directory.
    #[error("unrecognized contents in bundle directory, preserve and inspect it before retrying")]
    Unmanaged,
    /// Missing or conflicting initial pin.
    #[error("initial root fingerprint does not match this bundle")]
    Pin,
    /// Invalid or unsupported metadata encoding.
    #[error("invalid or unsupported ADR-117 metadata")]
    Profile,
    /// Weak, reused or unsupported key.
    #[error("invalid Ed25519 root authority")]
    Key,
    /// Role authentication failure.
    #[error("bundle role or threshold verification failed")]
    Signature,
    /// Expired role.
    #[error("signed bundle metadata has expired")]
    Expired,
    /// Lower version or changed bytes.
    #[error("metadata rollback or conflicting bytes at the same version")]
    Replay,
    /// Root history is incomplete or too long for a single request.
    #[error("root history gap or more than 32 new roots, check persisted progress before retrying")]
    Rotation,
    /// Invalid identity or manifest binding.
    #[error("bundle identity does not match the signed release")]
    Identity,
    /// Invalid mapping for one or more versions.
    #[error("ambiguous target mapping")]
    Ambiguous,
    /// No matching version or platform.
    #[error("release is not eligible for this host")]
    Ineligible,
    /// Unsupported carrier.
    #[error("unsupported TBND profile for this operation")]
    Unsupported,
    /// Failed digest or length validation.
    #[error("length or SHA-256 mismatch")]
    Integrity,
    /// Archive validation failed.
    #[error("TBND archive validation failed")]
    Archive,
    /// Existing version differs.
    #[error("installed release identity is immutable")]
    Conflict,
    /// Invalid upgrade or rollback.
    #[error("downgrade requires an eligible retained previous selection and explicit rollback")]
    Downgrade,
}

fn digest(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn valid_hash(hash: &str) -> bool {
    hash.len() == 64
        && hash
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn decode<T: JsonSchema + serde::de::DeserializeOwned>(bytes: &[u8]) -> Result<T> {
    let value: serde_json::Value = serde_json::from_slice(bytes).map_err(|_| Error::Profile)?;
    let schema = serde_json::to_value(schemars::schema_for!(T)).map_err(|_| Error::Profile)?;
    let validator = jsonschema::validator_for(&schema).map_err(|_| Error::Profile)?;
    if !validator.is_valid(&value) {
        return Err(Error::Profile);
    }
    serde_json::from_value(value).map_err(|_| Error::Profile)
}

struct Guard<'a> {
    start: Instant,
    now: Timestamp,
    limits: ResolutionLimits,
    cancelled: &'a dyn Fn() -> bool,
    budget: Option<discovery::Budget>,
}

impl Guard<'_> {
    fn check(&self) -> Result<()> {
        if (self.cancelled)() || self.start.elapsed() >= self.limits.timeout {
            return Err(Error::Cancelled);
        }
        Ok(())
    }
}

fn guarded<T>(
    limits: ResolutionLimits,
    cancelled: impl Fn() -> bool,
    f: impl FnOnce(&Guard<'_>) -> Result<T>,
) -> Result<T> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let guard = Guard {
            start: Instant::now(),
            now: Timestamp::now(),
            limits,
            cancelled: &cancelled,
            budget: None,
        };
        guard.check()?;
        f(&guard)
    }))
    .map_err(|_| Error::Dependency)?
}

fn with_budget<T>(
    limits: ResolutionLimits,
    cancelled: impl Fn() -> bool,
    f: impl FnOnce(&Guard<'_>) -> Result<T>,
) -> Result<T> {
    let limits = ResolutionLimits {
        timeout: limits.timeout.min(discovery::DEADLINE),
    };
    guarded(limits, cancelled, |guard| {
        let guard = Guard {
            budget: Some(discovery::Budget::new(
                discovery::MAX_READ,
                discovery::MAX_EXPANDED,
            )),
            ..*guard
        };
        f(&guard)
    })
}

use store::{Record, Selection};
use trust::{Progress, Proof, Trust};

/// Requested change to a managed, inactive selection.
#[derive(Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Action<'a> {
    /// Install the given exact version. Implicit downgrades are rejected.
    Install(&'a str),
    /// Select and consume the retained, eligible previous version.
    Rollback,
}

/// All paths must be absolute. The initial root pin must be authenticated independently.
pub struct Request<'a> {
    /// Private installation directory.
    pub root: &'a Path,
    /// Local repository containing metadata and targets subdirectories.
    pub source: &'a Path,
    /// Expected Bundle ID.
    pub id: &'a str,
    /// SHA-256 of the initial root file, in lowercase hexadecimal.
    pub pin: &'a str,
    /// Exact operation.
    pub action: Action<'a>,
}

#[derive(Clone, Copy, Serialize)]
#[serde(untagged)]
enum Origin<'a> {
    Local(&'a Path),
    Native(&'a Path),
    Https(&'a str),
}

struct Intent<'a> {
    root: &'a Path,
    source: Origin<'a>,
    mirror: Option<&'a str>,
    id: &'a str,
    pin: &'a str,
    action: Action<'a>,
}

impl<'a> From<&Request<'a>> for Intent<'a> {
    fn from(req: &Request<'a>) -> Self {
        Self {
            root: req.root,
            source: Origin::Local(req.source),
            mirror: None,
            id: req.id,
            pin: req.pin,
            action: req.action,
        }
    }
}

enum Repository<'a> {
    Local(&'a Path),
    Https(&'a mut dyn download::Fetch),
}

/// Verifiable input to one consent decision. Inspect the full serialized value.
#[derive(Serialize)]
pub struct Preview<'a> {
    schema_version: u8,
    operation: Action<'a>,
    source: Origin<'a>,
    #[serde(skip_serializing_if = "Option::is_none")]
    download: Option<download::Binding>,
    #[serde(skip_serializing_if = "Option::is_none")]
    mirror: Option<download::mirror::Offer<'a>>,
    destination: &'a Path,
    bundle_id: &'a str,
    initial_root_sha256: &'a str,
    prior_trust_sha256: Option<String>,
    verified_chain: Vec<Proof>,
    final_root: Proof,
    earliest_expiry: String,
    prior_selection: Option<Record>,
    proposed_selection: Option<Selection>,
    blocked: Option<String>,
    warning: &'static str,
}

impl Preview<'_> {
    /// SHA-256 binding the complete consent preview, including verified metadata
    /// and the previous installation state. A digest alone is not user consent.
    pub fn approval_digest(&self) -> Result<String> {
        approval_digest(self)
    }
}

fn approval_digest(preview: &impl Serialize) -> Result<String> {
    let mut value = serde_json::to_value(preview).map_err(|_| Error::State)?;
    value.sort_all_objects();
    Ok(digest(&local::encode(&value)?))
}

struct Plan<'a> {
    preview: Preview<'a>,
    progress: Progress,
    blocked: Option<Error>,
}

fn valid_store_id(id: &str) -> bool {
    crate::archive::valid_id(id) && !matches!(id, "com0" | "lpt0")
}

fn validate_store(root: &Path, id: &str) -> Result<()> {
    if !valid_store_id(id) {
        return Err(Error::Identity);
    }
    local::directory(root)?;
    local::dir(root, true)?;
    local::dir(&root.join(id), true)?;
    Ok(())
}

fn plan<'a>(req: &Request<'a>, guard: &Guard<'_>) -> Result<Plan<'a>> {
    plan_with(
        &Intent::from(req),
        &mut Repository::Local(req.source),
        guard,
    )
}

fn plan_with<'a>(
    req: &Intent<'a>,
    repository: &mut Repository<'_>,
    guard: &Guard<'_>,
) -> Result<Plan<'a>> {
    validate_store(req.root, req.id)?;
    if matches!(req.source, Origin::Native(_)) && download::Language::for_id(req.id).is_ok() {
        return Err(Error::Identity);
    }
    if let Origin::Local(path) | Origin::Native(path) = req.source {
        local::paths(path, req.root)?;
    }
    if !valid_hash(req.pin) {
        return Err(Error::Pin);
    }
    if let Action::Install(release) = req.action {
        target::version(release)?;
    }
    let base = req.root.join(req.id);
    let existing = Trust::load(&base, req.id, guard)?;
    let prior_selection = Record::load(&base, existing.as_ref(), guard)?;
    if let Some(trust) = &existing {
        Record::check_history(req, prior_selection.as_ref(), trust, guard)?;
    }
    let prior_trust_sha256 = trust_digest(existing.as_ref())?;
    let progress = Progress::inspect(repository, req.id, req.pin, existing, guard)?;
    if prior_trust_sha256.is_none() {
        progress.start.check_initial(&base, guard)?;
    }
    let mut mirror = req.mirror.map(download::mirror::Offer::new);
    let (proposed_selection, blocked) = if progress.failure.is_none() {
        // A conflicting retained version can prevent installation without
        // invalidating a signed withdrawal in the same verified index.
        let proposal = Selection::proposal(req, &progress.end, prior_selection.as_ref()).and_then(
            |mut next| {
                if let Some(offer) = &mut mirror {
                    offer.bind(
                        &mut next,
                        &base,
                        &progress.end,
                        prior_selection.as_ref(),
                        guard,
                    )?;
                    if let Some(alternate) = &mut offer.selection {
                        alternate.carry_choice(prior_selection.as_ref())?;
                    }
                }
                next.carry_choice(prior_selection.as_ref())?;
                Ok(next)
            },
        );
        match proposal {
            Ok(next) => (Some(next), None),
            Err(e) => (None, Some(e)),
        }
    } else {
        (None, None)
    };
    let verified_chain = std::iter::once(&progress.start.root)
        .chain(&progress.updates)
        .map(Proof::of)
        .collect::<Result<Vec<_>>>()?;
    let mut expiry = progress.end.root.expiry()?;
    for role in &progress.updates {
        if role.name() != "root" {
            expiry = expiry.min(role.expiry()?)
        }
    }
    let download = match req.source {
        Origin::Local(_) | Origin::Native(_) => None,
        Origin::Https(_) => Some(download::Binding::new(
            req.id,
            proposed_selection.as_ref(),
            mirror.is_some(),
        )?),
    };
    let preview = Preview {
        // Even a blocked native preview must never approve portable trust progress.
        schema_version: match req.source {
            Origin::Native(_) => native::SCHEMA,
            Origin::Local(_) => 2,
            Origin::Https(_) => 3,
        },
        download,
        mirror,
        operation: req.action,
        source: req.source,
        destination: req.root,
        bundle_id: req.id,
        initial_root_sha256: req.pin,
        prior_trust_sha256,
        verified_chain,
        final_root: Proof::of(&progress.end.root)?,
        earliest_expiry: expiry.to_string(),
        prior_selection,
        proposed_selection,
        blocked: progress
            .failure
            .as_ref()
            .or(blocked.as_ref())
            .map(|error| match error {
                // This text is part of existing portable consent digests.
                Error::Unsupported if !matches!(req.source, Origin::Native(_)) => {
                    "only portable language TBND files can be installed".to_owned()
                }
                _ => error.to_string(),
            }),
        warning: if matches!(req.source, Origin::Native(_)) {
            "Native archive only, stored inactive. No extraction, execution or grants. Approval can advance trust and persist revocations even if installation fails."
        } else {
            "Approval can advance trust and persist revocations even if installation fails. No activation or grants."
        },
    };
    guard.check()?;
    Ok(Plan {
        preview,
        progress,
        blocked,
    })
}

/// Preview verified metadata without opening the candidate TBND file or writing.
/// A blocked preview can authorize only its verified trust progress.
pub fn preview<'a>(
    req: &Request<'a>,
    limits: ResolutionLimits,
    cancelled: impl Fn() -> bool,
) -> Result<Preview<'a>> {
    guarded(limits, cancelled, |guard| Ok(plan(req, guard)?.preview))
}

/// Read-only verification including the TBND file, all components and the prior selection.
/// This never records a new revocation.
pub fn verify<'a>(
    req: &Request<'a>,
    limits: ResolutionLimits,
    cancelled: impl Fn() -> bool,
) -> Result<Preview<'a>> {
    verify_local(&Intent::from(req), req.source, limits, cancelled)
}

fn verify_local<'a>(
    req: &Intent<'a>,
    source: &Path,
    limits: ResolutionLimits,
    cancelled: impl Fn() -> bool,
) -> Result<Preview<'a>> {
    guarded(limits, cancelled, |guard| {
        let mut repo = Repository::Local(source);
        let plan = plan_with(req, &mut repo, guard)?;
        if let Some(error) = plan.progress.failure.or(plan.blocked) {
            return Err(error);
        }
        plan.preview
            .proposed_selection
            .as_ref()
            .ok_or(Error::Ineligible)?
            .check(req, &mut repo, None, &plan.progress.end, guard, None)?;
        guard.check()?;
        if plan.progress.end.expiry()? <= Timestamp::now() {
            return Err(Error::Expired);
        }
        Ok(plan.preview)
    })
}

/// Apply one explicitly approved operation. Changed previews require new consent.
/// Authenticated trust progress is durable even if archive admission fails.
pub fn apply(
    req: &Request<'_>,
    approval: &str,
    limits: ResolutionLimits,
    cancelled: impl Fn() -> bool,
) -> Result<()> {
    guarded(limits, cancelled, |guard| {
        apply_with(
            &Intent::from(req),
            approval,
            &mut Repository::Local(req.source),
            guard,
        )
    })
}

fn trust_digest(trust: Option<&Trust>) -> Result<Option<String>> {
    trust
        .map(local::encode)
        .transpose()
        .map(|bytes| bytes.map(|b| digest(&b)))
}

fn apply_with(
    req: &Intent<'_>,
    approval: &str,
    repository: &mut Repository<'_>,
    guard: &Guard<'_>,
) -> Result<()> {
    let (_lock, plan) = approved_plan(req, approval, repository, guard, false)?;
    let base = req.root.join(req.id);
    let result = commit_plan(req, repository, guard, plan, &base, None, || Ok(()));
    recover_after(req, &base, result)
}

fn approved_plan<'a>(
    req: &Intent<'a>,
    approval: &str,
    repository: &mut Repository<'_>,
    guard: &Guard<'_>,
    first_only: bool,
) -> Result<(local::StoreLock, Plan<'a>)> {
    if !valid_hash(approval)
        || plan_with(req, repository, guard)?
            .preview
            .approval_digest()?
            != approval
    {
        return Err(Error::Consent);
    }
    guard.check()?;
    let base = req.root.join(req.id);
    // A new lock would change a clean store even if the second HTTPS offer
    // differs. Never unlink a lock that another writer could already hold.
    let lock = if first_only
        || matches!(req.source, Origin::Https(_)) && !local::file(&base.join("install.lock"))?
    {
        None
    } else {
        Some(local::lock(req.root, req.id)?)
    };
    let plan = plan_with(req, repository, guard)?;
    if plan.preview.approval_digest()? != approval {
        return Err(Error::Consent);
    }
    let held = if let Some(lock) = lock {
        lock
    } else {
        guard.check()?;
        let lock = if first_only {
            local::first_lock(req.root, req.id)?
        } else {
            local::lock(req.root, req.id)?
        };
        // Bind the authenticated offer to the live local state while locked.
        // A competing first writer may have committed during the second fetch.
        validate_store(req.root, req.id)?;
        let trust = Trust::load(&base, req.id, guard)?;
        if trust_digest(trust.as_ref())? != plan.preview.prior_trust_sha256
            || Record::load(&base, trust.as_ref(), guard)? != plan.preview.prior_selection
        {
            return Err(Error::Consent);
        }
        if let Some(trust) = &trust {
            Record::check_history(req, plan.preview.prior_selection.as_ref(), trust, guard)?;
        } else {
            plan.progress.start.check_initial(&base, guard)?;
        }
        lock
    };
    if plan.preview.prior_trust_sha256.is_some() {
        // Only a validated trust record establishes ownership of staging files.
        store::recover(&base)?;
    }
    Ok((held, plan))
}

fn recover_after(req: &Intent<'_>, base: &Path, result: Result<()>) -> Result<()> {
    // Recover only reserved names after the verified initial trust record
    // establishes ownership. Do this while the per-ID lock is still held.
    if result.is_err()
        && matches!(req.source, Origin::Https(_))
        && local::file(&base.join("trust.json"))?
    {
        store::recover(base)?;
    }
    result
}

fn commit_plan<G>(
    req: &Intent<'_>,
    repository: &mut Repository<'_>,
    guard: &Guard<'_>,
    plan: Plan<'_>,
    base: &Path,
    module_sha256: Option<&str>,
    enter: impl FnOnce() -> Result<G>,
) -> Result<()> {
    let state = plan
        .progress
        .commit(base, plan.preview.prior_trust_sha256.is_none(), guard)?;
    if let Some(error) = plan.blocked {
        return Err(error);
    }
    let mut next = plan.preview.proposed_selection.ok_or(Error::Ineligible)?;
    guard.check()?;
    if state.expiry()? <= Timestamp::now() {
        return Err(Error::Expired);
    }
    let expected_cache = plan.preview.mirror.as_ref().map(|offer| offer.cached);
    let bytes = next.check(
        req,
        repository,
        expected_cache,
        &state,
        guard,
        module_sha256,
    )?;
    guard.check()?;
    if let Repository::Https(fetch) = repository
        && fetch.switched()
        && let Some(mirror) = plan.preview.mirror
        && !mirror.cached
    {
        next = mirror.selection.ok_or(Error::State)?;
    }
    next.publish(base, &bytes, &state, guard, enter)
}

fn eligibility(index: &profile::Envelope, selection: &Selection) -> &'static str {
    let release = &selection.current.release;
    if index
        .select(&release.custom.version)
        .is_ok_and(|target| target == release)
    {
        "eligible"
    } else {
        "withdrawn"
    }
}

/// Local evidence only. An eligible selection is still inactive.
#[derive(Serialize)]
pub struct Status {
    bundle_id: String,
    as_of_utc: String,
    initial_root_sha256: Option<String>,
    trusted_root: Option<Proof>,
    selection: Option<Selection>,
    eligibility: &'static str,
}

/// Verify the selected TBND file and check its eligibility under persisted offline evidence.
pub fn status(
    root: &Path,
    id: &str,
    limits: ResolutionLimits,
    cancelled: impl Fn() -> bool,
) -> Result<Status> {
    guarded(limits, cancelled, |guard| {
        validate_store(root, id)?;
        let base = root.join(id);
        let state = Trust::load(&base, id, guard)?;
        let record = Record::load(&base, state.as_ref(), guard)?;
        let selection = record.as_ref().and_then(Record::selected);
        let now = Timestamp::now();
        let eligibility = match (&state, &selection) {
            (_, None) if record.is_some() => "removed",
            (_, None) => "unselected",
            (Some(trust), Some(s)) => match trust.cached_index(now) {
                Err(Error::Expired) => "expired",
                Err(_) => "incomplete",
                Ok(index) => eligibility(index, s),
            },
            _ => return Err(Error::State),
        };
        guard.check()?;
        Ok(Status {
            bundle_id: id.to_owned(),
            as_of_utc: now.to_string(),
            initial_root_sha256: state.as_ref().map(|s| s.initial.clone()),
            trusted_root: state.as_ref().map(|s| Proof::of(&s.root)).transpose()?,
            selection: selection.cloned(),
            eligibility,
        })
    })
}
