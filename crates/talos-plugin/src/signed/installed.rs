//! Read eligible language selections under shared installation locks.

use super::{
    Error, Guard, Result, Selection, Trust,
    discovery::{Report, Source, inventory},
    download::{self, Language},
    store,
};
use crate::archive::PortableArchive;
use jiff::Timestamp;
use std::path::Path;

pub(super) struct Batch<T> {
    pub(super) views: Vec<inventory::View>,
    pub(super) policy: Option<Vec<u8>>,
    pub(super) candidates: Vec<T>,
    expiry: Timestamp,
}

impl<T> Batch<T> {
    pub(super) fn check(&self, root: &Path, guard: &Guard<'_>) -> Result<()> {
        inventory::recheck(root, &self.views, self.policy.as_deref(), guard)?;
        if self.expiry <= Timestamp::now() {
            return Err(Error::Expired);
        }
        Ok(())
    }
}

pub(super) fn inspect<T>(
    root: &Path,
    languages: &[Language],
    sources: &[Source],
    guard: &Guard<'_>,
    writer: Option<Language>,
    mut capture: impl FnMut(
        Language,
        &Trust,
        &Selection,
        &store::Receipt,
        &PortableArchive,
    ) -> Result<T>,
) -> Result<Batch<T>> {
    let mut expiry = Timestamp::MAX;
    let mut candidates = Vec::new();
    let mut report = Report {
        managed_only: sources.is_empty(),
        issues: Default::default(),
        rows: vec![],
    };
    let (views, policy) = inventory::collect_for(
        root,
        sources,
        guard,
        &mut report,
        writer,
        |trust, selection, stored, archive| {
            if let Some(&language) = languages.iter().find(|lang| lang.id() == archive.id()) {
                // Offline installations may contain more than the download profile allows.
                download::check_language(archive)?;
                expiry = expiry.min(trust.expiry()?);
                candidates.push(capture(language, trust, selection, stored, archive)?);
            }
            Ok(())
        },
    )?;
    guard.check()?;
    report.finish();
    if !report.issues.is_empty()
        || candidates.len() != languages.len()
        || !languages.iter().all(|lang| {
            report.rows.iter().any(|row| {
                row.bundle_id.as_deref() == Some(lang.id()) && row.eligible == Some(true)
            })
        })
    {
        return Err(Error::Session);
    }
    // Call check after preparing the result, while all locks are still held.
    Ok(Batch {
        views,
        policy,
        candidates,
        expiry,
    })
}
