//! Separate administrative consent for cross-workspace startup use (ADR-140).
//! The CLI supplies the private user store. No project or session can override it.
use super::*;
use crate::signed::{Record, validate_store};
use std::fs;

/// One local operation, authorized independently of installation and session use.
#[derive(Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Operation {
    /// Migrate without selecting any future use.
    #[serde(rename = "prepare_language_choice_v1")]
    Prepare,
    /// Authorize this exact identity for future matching operations.
    #[serde(rename = "remember_language_v1")]
    Remember,
    /// Remove future use even if payload verification is no longer possible.
    #[serde(rename = "forget_language_v1")]
    Forget,
}

/// Private operator evidence. Never record it in history or pass it to tools.
#[derive(Serialize)]
pub struct Preview {
    operation: Operation,
    store: PathBuf,
    language: Language,
    bundle_id: &'static str,
    prior_generation: Option<u64>,
    proposed_generation: Option<u64>,
    prior_selection_sha256: String,
    proposed_selection_sha256: String,
    identity: Option<super::Preview>,
    compatibility: &'static str,
    effect: &'static str,
}

impl Preview {
    /// Review the entire preview before approving this digest.
    pub fn approval_digest(&self) -> Result<String> {
        approval_digest(self)
    }
}

// Exclude the choice itself, the session consent digest and presentation text.
// Both receipt slots and the generation are part of the identity even before
// the first choice. A retained version cannot restore a superseded decision.
pub(super) fn fingerprint(identity: &super::Preview, selection: &Selection) -> Result<String> {
    let mut facts = serde_json::to_value(identity).map_err(|_| Error::State)?;
    let map = facts.as_object_mut().ok_or(Error::State)?;
    for field in ["operation", "warning", "selection_sha256"] {
        map.remove(field);
    }
    approval_digest(&(
        "talos.saved-language.v1",
        facts,
        selection.generation.ok_or(Error::PrepareChoice)?,
        &selection.current,
        &selection.previous,
    ))
}

fn change(
    root: &Path,
    language: Language,
    operation: Operation,
    before: &Selection,
    mut identity: Option<super::Preview>,
) -> Result<(Preview, Vec<u8>)> {
    let mut next = before.clone();
    let effect = match operation {
        Operation::Prepare => {
            if before.generation.is_some() {
                return Err(Error::AlreadyPrepared);
            }
            next.advance()?;
            "Migrate the installed record only. No saved use. Request a separate remember preview to enable it."
        }
        Operation::Remember => {
            let verified = identity.as_ref().ok_or(Error::Session)?;
            let current = fingerprint(verified, before)?;
            if before.saved_choice.as_deref() != Some(&current) {
                next.advance()?;
                next.saved_choice = Some(fingerprint(verified, &next)?);
            }
            "Future CLI and TUI sessions across workspaces, including noninteractive sessions, can send matching highlight and symbol inputs to this exact WASM guest until expiry, withdrawal or revocation. Operation permissions still apply."
        }
        Operation::Forget => {
            if before.saved_choice.is_some() {
                next.advance()?;
            }
            "Remove future use only. Keep installed files and history. Existing sessions stay pinned. Disable this language to stop their next calls."
        }
    };
    if let Some(verified) = &mut identity {
        verified.operation = "inspect_installed_language";
        verified.warning =
            "Check the publisher and initial root fingerprint independently before approval.";
    }
    let bytes = local::encode(&next)?;
    if bytes.len() > store::RECORD_LIMIT {
        return Err(Error::Limit);
    }
    Ok((
        Preview {
            operation,
            store: root.to_owned(),
            language,
            bundle_id: language.id(),
            prior_generation: before.generation,
            proposed_generation: next.generation,
            prior_selection_sha256: digest(&local::encode(before)?),
            proposed_selection_sha256: digest(&bytes),
            identity,
            compatibility: "Upgrade all clients before migration. Older clients reject schema 6 for this package and may reject the inventory. Forget and rollback retain schema 6.",
            effect,
        },
        bytes,
    ))
}

/// Preview a change in the default private store without writes, network or WASM.
pub fn preview(
    root: &Path,
    language: Language,
    operation: Operation,
    limits: ResolutionLimits,
    cancelled: impl Fn() -> bool,
) -> Result<Preview> {
    bounded(limits, cancelled, |guard| {
        run(root, language, operation, None, guard)
    })
}

/// Apply a freshly approved operation on a blocking worker. Requires reliable
/// file locks, private storage and atomic same-directory replacement.
pub fn apply(
    root: &Path,
    language: Language,
    operation: Operation,
    approval: &str,
    limits: ResolutionLimits,
    cancelled: impl Fn() -> bool,
) -> Result<()> {
    if !valid_hash(approval) {
        return Err(Error::Consent);
    }
    with_budget(limits, cancelled, |guard| {
        run(root, language, operation, Some(approval), guard).map(drop)
    })
}

fn run(
    root: &Path,
    language: Language,
    op: Operation,
    approval: Option<&str>,
    guard: &Guard<'_>,
) -> Result<Preview> {
    let base = root.join(language.id());
    let writing = approval.is_some();
    validate_store(root, language.id())?;
    if op == Operation::Forget {
        // No guest or complete inventory needed to withdraw a choice.
        let _lock = inventory::selection_lock(&base, writing)?;
        let trust = Trust::load(&base, language.id(), guard)?.ok_or(Error::State)?;
        let record = Record::read_record(&base, Some(&trust), guard)?.ok_or(Error::State)?;
        let before = record.selected().ok_or(Error::Session)?;
        let (preview, bytes) = change(root, language, op, before, None)?;
        publish(&preview, &bytes, approval, guard, || Ok(()))?;
        return Ok(preview);
    }
    let mut batch = inspect(root, &[language], &[], guard, writing.then_some(language))?;
    let candidate = batch.candidates.pop().ok_or(Error::Session)?;
    let (preview, bytes) = change(
        root,
        language,
        op,
        &candidate.selection,
        Some(candidate.preview),
    )?;
    batch.check(root, guard)?;
    publish(&preview, &bytes, approval, guard, || {
        let (_, _, receipt) =
            candidate
                .selection
                .current
                .checked(&base, &candidate.trust, guard)?;
        if receipt != candidate.receipt {
            return Err(Error::Consent);
        }
        inventory::recheck_publication(
            root,
            &batch.views,
            batch.policy.as_deref(),
            Some(language),
            guard,
        )?;
        if candidate.trust.expiry()? <= Timestamp::now() {
            return Err(Error::Expired);
        }
        Ok(())
    })?;
    Ok(preview)
}

fn publish(
    review: &Preview,
    bytes: &[u8],
    approval: Option<&str>,
    guard: &Guard<'_>,
    recheck: impl FnOnce() -> Result<()>,
) -> Result<()> {
    let Some(approval) = approval else {
        return Ok(());
    };
    if review.approval_digest()? != approval {
        return Err(Error::Consent);
    }
    guard.check()?;
    if review.prior_selection_sha256 == review.proposed_selection_sha256 {
        return Ok(());
    }
    let base = review.store.join(review.bundle_id);
    let path = base.join("selection.json");
    let staged = base.join("selection.pending");
    let pending = review.store.join(policy::PENDING);
    // The reservation prevents a concurrent policy edit across the final check
    // and the rename. Never remove a pre-existing staging file.
    let (file, _reservation) = policy::reserve(&pending)?;
    drop(file);
    let file = local::private_options().create_new(true).open(&staged)?;
    let result = (|| {
        local::write_chunks(file, bytes, guard)?;
        if local::read(&staged, store::RECORD_LIMIT, guard)? != bytes
            || digest(&local::read(&path, store::RECORD_LIMIT, guard)?)
                != review.prior_selection_sha256
        {
            return Err(Error::Consent);
        }
        recheck()?;
        guard.check()?;
        fs::rename(&staged, &path)?;
        Ok(())
    })();
    if result.is_err() {
        local::remove_file(&staged)?;
    }
    result
}
