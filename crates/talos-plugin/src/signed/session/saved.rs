//! Re-evaluate a saved decision against one complete offline inventory.
use super::*;
use crate::signed::{discovery::Report, download};

/// Startup results for local diagnostics. No paths or consent material.
#[derive(Default)]
pub struct SavedLanguages {
    /// Owners of the admitted, still uninitialized versions.
    pub bindings: Vec<Binding>,
    /// Saved packages whose use could not be admitted. Inspect the
    /// local inventory for exclusions, conflicts and expired evidence.
    pub unavailable: Vec<Language>,
}

/// Check future-use choices on a cancellable worker. The host supplies its
/// actual inventory and default private store. Explicit choices bypass this
/// operation entirely. A global error rules out all saved assignments.
pub fn bind_saved(
    root: &Path,
    sources: &[Source],
    registry: CapabilityRegistry,
    limits: ResolutionLimits,
    cancelled: impl Fn() -> bool,
) -> Result<SavedLanguages> {
    bounded(limits, cancelled, |guard| {
        let mut report = Report {
            managed_only: false,
            issues: Default::default(),
            rows: vec![],
        };
        let mut result = SavedLanguages::default();
        let mut candidates = Vec::new();
        let (views, policy) = inventory::collect(
            root,
            sources,
            guard,
            &mut report,
            |trust, selection, stored, archive| {
                if selection.saved_choice.is_none() {
                    return Ok(());
                }
                let language = Language::for_id(archive.id())?;
                if download::check_language(archive).is_err() {
                    result.unavailable.push(language);
                } else {
                    candidates.push(Candidate::checked(
                        root, language, trust, selection, stored, archive,
                    )?);
                }
                Ok(())
            },
        )?;
        guard.check()?;
        report.finish();
        if !report.issues.is_empty() {
            return Err(Error::Session);
        }
        // The inventory can identify an expired or withdrawn selection
        // without offering its bytes for execution.
        for language in views.iter().filter_map(|view| view.saved) {
            if !candidates
                .iter()
                .any(|entry| entry.preview.language == language)
                && !result.unavailable.contains(&language)
            {
                result.unavailable.push(language);
            }
        }
        if candidates.is_empty() {
            return Ok(result);
        }
        let checked = policy::parse(policy.as_deref())?;
        let registry = Arc::new(Mutex::new(registry));
        let mut expiry = Timestamp::MAX;
        for mut candidate in candidates {
            guard.check()?;
            let preview = &mut candidate.preview;
            let language = preview.language;
            preview.set_revision(checked.revision(language));
            let request = CapabilityRequest {
                capability_id: preview.capability.clone(),
                version: preview.capability_version.into(),
            };
            let conflict = !matches!(
                registry.lock().map_err(|_| Error::State)?.resolve(&request),
                ResolutionResult::Unavailable
            );
            if conflict
                || !report.rows.iter().any(|row| {
                    row.bundle_id.as_deref() == Some(language.id()) && row.eligible == Some(true)
                })
                || candidate.selection.saved_choice.as_deref()
                    != Some(choice::fingerprint(preview, &candidate.selection)?.as_str())
            {
                result.unavailable.push(language);
                continue;
            }
            // Acquire the version lease before releasing the inventory locks.
            let until = candidate.trust.expiry()?;
            match Binding::admit(registry.clone(), candidate, None, true) {
                Ok(binding) => {
                    expiry = expiry.min(until);
                    result.bindings.push(binding);
                }
                Err(_) => result.unavailable.push(language),
            }
        }
        inventory::recheck(root, &views, policy.as_deref(), guard)?;
        if expiry <= Timestamp::now() {
            return Err(Error::Expired);
        }
        Ok(result)
    })
}
