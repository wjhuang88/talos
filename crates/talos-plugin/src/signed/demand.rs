//! Private, one-shot TUI choices for a missing language (ADR-133).
//! The caller owns session identity, live user consent and HTTPS transport.
//! Run these operations on a blocking worker. Never log or persist previews.

use super::{
    Error, Guard, Repository, Result, approved_plan, commit_plan,
    discovery::{Evidence, Exclusion, Report, Source, inventory},
    download::{self, Language, mirror::Pair},
    local, plan_with, policy, publisher, recover_after, target, valid_hash, with_budget,
};
use crate::ResolutionLimits;
use std::{
    cell::Cell,
    path::{Path, PathBuf},
};

/// Local facts and an optional host-approved source. No network or writes.
pub struct Inspection {
    /// Bounded local evidence, separate from the host's live language route.
    pub report: Report,
    /// Suppress this option when bound, offline or missing session context.
    pub offer: Option<Offer>,
}

/// A clean local absence. The host cannot supply its own root of trust or URLs.
pub struct Offer {
    root: PathBuf,
    record: publisher::Record,
    revision: u32,
    views: Vec<inventory::View>,
    directories: Vec<PathBuf>,
    primary: &'static str,
    alternate: Option<&'static str>,
}

/// A verified metadata preview. Install requires a separate human choice.
pub struct Review {
    offer: Offer,
    approval: String,
    details: String,
}

/// An exact local policy preview for disabling one language.
pub struct Disable {
    offer: Offer,
    approval: String,
    details: String,
}

/// Resolve the immutable publisher record against one local snapshot. Never
/// infer the absence of a language from a failed guest operation.
pub fn inspect(
    root: &Path,
    language: Language,
    sources: &[Source],
    limits: ResolutionLimits,
    cancelled: impl Fn() -> bool,
) -> Result<Inspection> {
    with_budget(limits, cancelled, |guard| {
        inspect_with(root, language, sources, publisher::REVIEWED, guard)
    })
}

pub(super) fn inspect_with(
    root: &Path,
    language: Language,
    sources: &[Source],
    records: &[publisher::Record],
    guard: &Guard<'_>,
) -> Result<Inspection> {
    let mut report = Report {
        managed_only: false,
        issues: Default::default(),
        rows: Vec::new(),
    };
    let id = language.id();
    let (mut views, raw) =
        inventory::collect(root, sources, guard, &mut report, |_, _, _, archive| {
            if archive.id() == id {
                download::check_language(archive)?;
            }
            Ok(())
        })?;
    report.finish();
    guard.check()?;
    publisher::validate(records)?;
    let record = records
        .iter()
        .find(|item| item.release.language == language);
    let absent = report.issues.is_empty()
        && report.rows.iter().any(|row| {
            row.bundle_id.as_deref() == Some(id)
                && row.evidence == Evidence::Missing
                && row.exclusion.is_none()
        })
        && !report
            .rows
            .iter()
            .any(|row| row.component_id.as_deref() == Some(id));
    let offer = if let Some(record) = record.filter(|_| absent && target::host().is_some()) {
        let (primary, alternate) = match record.sites {
            [first] => (*first, None),
            [first, second] if first != second => (*first, Some(*second)),
            _ => return Err(Error::Endpoint),
        };
        for site in record.sites {
            download::validate_base(site)?;
        }
        let release = &record.release;
        target::version(&release.version)?;
        if release.component_id != id
            || release.capability != format!("language.{}", language.name())
            || release.capability_version != "1.0.0"
            || release.carrier != "wasm"
            || release.abi != 2
            || release.target != "portable"
            || !valid_hash(&record.initial_root_sha256)
            || !valid_hash(&release.archive_sha256)
            || !valid_hash(&release.module_sha256)
            || !(1..=crate::archive::MAX_ARCHIVE_BYTES).contains(&release.archive_bytes)
        {
            return Err(Error::Identity);
        }
        for view in &mut views {
            view.release_lock();
        }
        let offer = Offer {
            root: root.to_owned(),
            record: record.clone(),
            revision: policy::parse(raw.as_deref())?.revision(language),
            views,
            directories: sources
                .iter()
                .filter_map(|source| match source {
                    Source::Explicit { directory, .. } => Some(directory.clone()),
                    Source::BuiltIn(_) => None,
                })
                .collect(),
            primary,
            alternate,
        };
        offer.check(false, false, guard)?;
        Some(offer)
    } else {
        None
    };
    Ok(Inspection { report, offer })
}

impl Offer {
    /// Exact version selected by the reviewed host record for this offer.
    pub fn version(&self) -> &str {
        &self.record.release.version
    }

    /// Publisher label from the host distribution.
    pub fn publisher(&self) -> &'static str {
        self.record.publisher
    }

    /// Ordered canonical sites. Show both before asking to connect.
    pub fn sites(&self) -> (&'static str, Option<&'static str>) {
        (self.primary, self.alternate)
    }

    /// Choose the other approved site first, before requesting a preview.
    pub fn swap_sites(&mut self) {
        if let Some(other) = &mut self.alternate {
            std::mem::swap(&mut self.primary, other);
        }
    }

    fn request(&self) -> download::Request<'_> {
        download::Request {
            root: &self.root,
            base: self.primary,
            language: self.record.release.language,
            version: &self.record.release.version,
            pin: &self.record.initial_root_sha256,
        }
    }

    fn check(
        &self,
        owned: bool,
        reserved: bool,
        guard: &Guard<'_>,
    ) -> Result<Vec<local::StoreLock>> {
        // Session identities are immutable, but their directories can disappear
        // or become invalid after the initial discovery.
        for path in &self.directories {
            guard.check()?;
            local::canonical_directory(path)?;
            if !local::dir(path, false)? {
                return Err(Error::Consent);
            }
        }
        inventory::recheck_absence(
            &self.root,
            self.record.release.language,
            self.revision,
            &self.views,
            owned,
            reserved,
            guard,
        )
    }

    /// Retrieve only authenticated metadata after a live choice. The callback
    /// must enforce the transport and time limits of download::mirror::preview.
    pub fn review(
        self,
        limits: ResolutionLimits,
        cancelled: impl Fn() -> bool,
        mut fetch: impl FnMut(&str, &str, usize) -> Result<Option<Vec<u8>>>,
    ) -> Result<Review> {
        let (approval, details) = with_budget(limits, cancelled, |guard| {
            self.check(false, false, guard)?;
            let (intent, mut pair) = Pair::ordered(
                &self.request(),
                self.alternate,
                |site: &str, path: &str, limit| {
                    self.check(false, false, guard)?;
                    fetch(site, path, limit)
                },
            )?;
            let preview = plan_with(&intent, &mut Repository::Https(&mut pair), guard)?.preview;
            let release = &self.record.release;
            let item = &preview
                .proposed_selection
                .as_ref()
                .ok_or(Error::Ineligible)?
                .current
                .release;
            if preview.blocked.is_some()
                || preview.prior_selection.is_some()
                || preview.prior_trust_sha256.is_some()
                || preview.mirror.as_ref().is_some_and(|m| m.cached)
                || item.custom.target != release.target
                || item.custom.version != release.version
                || item.custom.bundle_id != release.bundle_id
                || item.length != release.archive_bytes
                || item.hashes.sha256 != release.archive_sha256
            {
                return Err(Error::Ineligible);
            }
            self.check(false, false, guard)?;
            let details = format!(
                "Install {} {} inactive\nPublisher {}\nLanguage {} / WASM ABI 2 / portable\nFirst {}\nAlternate {}\nMetadata from {}\nDestination {:?}\nNew trust root SHA-256 {}\nExpires {}\nNo cached file / {} bytes\nTBND SHA-256 {}\nModule SHA-256 {}\n{}\n",
                release.bundle_id,
                release.version,
                self.publisher(),
                release.language.name(),
                self.primary,
                self.alternate.unwrap_or("none"),
                pair.source,
                self.root,
                self.record.initial_root_sha256,
                preview.earliest_expiry,
                item.length,
                item.hashes.sha256,
                release.module_sha256,
                preview.warning
            );
            Ok((preview.approval_digest()?, details))
        })?;
        Ok(Review {
            offer: self,
            approval,
            details,
        })
    }

    fn disable_request(&self) -> policy::Request<'_> {
        policy::Request {
            root: &self.root,
            id: self.record.release.bundle_id,
            exclusion: Some(Exclusion::Disabled),
        }
    }

    /// Preview a durable exclusion independently of network consent.
    pub fn preview_disable(
        self,
        limits: ResolutionLimits,
        cancelled: impl Fn() -> bool,
    ) -> Result<Disable> {
        let (approval, details) = with_budget(limits, cancelled, |guard| {
            self.check(false, false, guard)?;
            let preview = policy::plan(&self.disable_request(), guard)?.preview;
            self.check(false, false, guard)?;
            let details = serde_json::to_string_pretty(&preview).map_err(|_| Error::State)?;
            Ok((preview.approval_digest()?, details))
        })?;
        Ok(Disable {
            offer: self,
            approval,
            details,
        })
    }
}

impl Review {
    /// Private text for the current user only. No transcript or logs.
    pub fn details(&self) -> &str {
        &self.details
    }

    /// The exact ordered sites covered by this preview.
    pub fn sites(&self) -> (&'static str, Option<&'static str>) {
        self.offer.sites()
    }

    /// Consume the one-shot choice only after explicit install confirmation.
    /// Check session identity and cancellation in both callbacks. The guard
    /// returned by enter must exclude replacement and cancellation through
    /// rename. Use the same transport rules as review. Returns the supplying site.
    pub fn install<G>(
        self,
        limits: ResolutionLimits,
        cancelled: impl Fn() -> bool,
        mut fetch: impl FnMut(&str, &str, usize) -> Result<Option<Vec<u8>>>,
        enter: impl FnOnce() -> Result<G>,
    ) -> Result<&'static str> {
        let offer = &self.offer;
        with_budget(limits, cancelled, |guard| {
            let owned = Cell::new(false);
            let (intent, mut pair) = Pair::ordered(
                &offer.request(),
                offer.alternate,
                |site: &str, path: &str, limit| {
                    // Includes alternate replay after the initial trust write.
                    offer.check(owned.get(), false, guard)?;
                    fetch(site, path, limit)
                },
            )?;
            offer.check(false, false, guard)?;
            let mut repo = Repository::Https(&mut pair);
            let (_lock, plan) = approved_plan(&intent, &self.approval, &mut repo, guard, true)?;
            owned.set(true);
            offer.check(true, false, guard)?;
            let base = offer.root.join(intent.id);
            let path = offer.root.join(policy::PENDING);
            let result = commit_plan(
                &intent,
                &mut repo,
                guard,
                plan,
                &base,
                Some(&offer.record.release.module_sha256),
                || {
                    let (file, pending) = policy::reserve(&path)?;
                    drop(file);
                    let locks = offer.check(true, true, guard)?;
                    Ok((pending, locks, enter()?))
                },
            );
            recover_after(&intent, &base, result)?;
            Ok(if pair.source == offer.primary {
                offer.primary
            } else {
                offer.alternate.ok_or(Error::Endpoint)?
            })
        })
    }
}

impl Disable {
    /// Private policy preview including any compatibility warning.
    pub fn details(&self) -> &str {
        &self.details
    }

    /// Confirm this exclusion once. As for Review::install, keep the session
    /// and cancellation guard returned by enter through the local rename.
    pub fn confirm<G>(
        self,
        limits: ResolutionLimits,
        cancelled: impl Fn() -> bool,
        enter: impl FnOnce() -> Result<G>,
    ) -> Result<()> {
        let offer = &self.offer;
        with_budget(limits, cancelled, |guard| {
            offer.check(false, false, guard)?;
            let plan = policy::plan(&offer.disable_request(), guard)?;
            if !plan.preview.will_write || plan.preview.approval_digest()? != self.approval {
                return Err(Error::Consent);
            }
            local::mkdir(&offer.root)?;
            policy::publish_with(&plan, guard, || {
                let locks = offer.check(false, true, guard)?;
                Ok((locks, enter()?))
            })
        })
    }
}
