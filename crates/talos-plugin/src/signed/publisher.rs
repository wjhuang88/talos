//! Offline publisher comparison for a single installed language (ADR-131).
//! A local match never authorizes fetching, installing or running code.

use super::{
    Error, Result, digest, discovery, download::Language, installed, local, store, with_budget,
};
use crate::ResolutionLimits;
use serde::Serialize;
use std::path::Path;

// No production publisher has been admitted. Only a reviewed change to the
// host distribution can add a record. No repository or store supplies one.
pub(super) const REVIEWED: &[Record] = &[];

#[derive(Clone)]
pub(super) struct Record {
    pub(super) sites: &'static [&'static str],
    pub(super) publisher: &'static str,
    pub(super) initial_root_sha256: String,
    pub(super) release: Release,
}

#[derive(Clone, PartialEq, Serialize)]
pub(super) struct Release {
    pub(super) language: Language,
    pub(super) bundle_id: &'static str,
    pub(super) component_id: String,
    pub(super) version: String,
    pub(super) capability: String,
    pub(super) capability_version: &'static str,
    pub(super) carrier: &'static str,
    pub(super) abi: u32,
    pub(super) target: String,
    pub(super) archive_bytes: usize,
    pub(super) archive_sha256: String,
    pub(super) module_sha256: String,
}

#[derive(Serialize)]
#[serde(tag = "comparison", rename_all = "snake_case")]
enum Comparison {
    NoRecord,
    DifferentRoot,
    DifferentRelease,
    ExactMatch { publisher: &'static str },
}

/// Path-free local evidence. Only an exact match names a publisher.
/// The cached chain cannot reveal a later remote withdrawal.
#[derive(Serialize)]
pub struct Report {
    #[serde(flatten)]
    release: Release,
    initial_root_sha256: String,
    earliest_expiry: String,
    #[serde(flatten)]
    comparison: Comparison,
}

pub(super) fn validate(records: &[Record]) -> Result<()> {
    for (i, record) in records.iter().enumerate() {
        let id = record.release.bundle_id;
        if !discovery::is_display_label(record.publisher)
            || record.release.language.id() != id
            || records[..i].iter().any(|other| {
                other.release.bundle_id == id
                    || other.initial_root_sha256 == record.initial_root_sha256
            })
        {
            return Err(Error::Ambiguous);
        }
    }
    Ok(())
}

fn compare(records: &[Record], initial: &str, release: &Release) -> Result<Comparison> {
    validate(records)?;
    let mut result = Comparison::NoRecord;
    for record in records {
        if record.release.bundle_id == release.bundle_id {
            result = if record.initial_root_sha256 != initial {
                Comparison::DifferentRoot
            } else if record.release != *release {
                Comparison::DifferentRelease
            } else {
                Comparison::ExactMatch {
                    publisher: record.publisher,
                }
            };
        }
    }
    Ok(result)
}

/// Inspect one canonical language ID against this host's fixed records.
/// Use a blocking worker, a trusted clock and an operator-controlled private
/// store. Success includes an absent record or a mismatch. No guest is run.
pub fn inspect(
    root: &Path,
    id: &str,
    limits: ResolutionLimits,
    cancelled: impl Fn() -> bool,
) -> Result<Report> {
    with_budget(limits, cancelled, |guard| {
        inspect_locked(root, Language::for_id(id)?, REVIEWED, guard)
    })
    .map_err(|error| match error {
        Error::Io(_) => Error::State,
        other => other,
    })
}

// Only unit tests can populate a table from disposable, independently verified fixtures.
#[cfg(test)]
pub(super) fn with_test_records(
    root: &Path,
    language: Language,
    records: &[(&str, &Report)],
    guard: &super::Guard<'_>,
) -> Result<Report> {
    let records: Vec<_> = records
        .iter()
        .map(|&(pin, report)| Record {
            publisher: "test-author",
            sites: &[],
            initial_root_sha256: pin.to_owned(),
            release: report.release.clone(),
        })
        .collect();
    inspect_locked(root, language, &records, guard)
}

fn inspect_locked(
    root: &Path,
    language: Language,
    records: &[Record],
    guard: &super::Guard<'_>,
) -> Result<Report> {
    let mut batch = installed::inspect(
        root,
        &[language],
        &[],
        guard,
        None,
        |lang, trust, _, stored, archive| {
            let guest = archive.components().next().ok_or(Error::Identity)?;
            let target = &stored.release;
            let release = Release {
                language: lang,
                bundle_id: lang.id(),
                component_id: guest.id.to_owned(),
                version: archive.version().to_owned(),
                capability: format!("language.{}", guest.language),
                capability_version: "1.0.0",
                carrier: "wasm",
                abi: guest.abi,
                target: target.custom.target.clone(),
                archive_bytes: target.length,
                archive_sha256: target.hashes.sha256.clone(),
                module_sha256: digest(guest.bytes),
            };
            let report = Report {
                comparison: compare(records, &trust.initial, &release)?,
                release,
                initial_root_sha256: trust.initial.clone(),
                earliest_expiry: trust.expiry()?.to_string(),
            };
            Ok((report, stored.clone()))
        },
    )?;
    let (report, receipt) = batch.candidates.pop().ok_or(Error::Session)?;
    // Recheck the immutable payload and receipt as well as the mutable
    // inventory. Charge both reads to the same budget as the first scan.
    let versions = root.join(language.id()).join("versions");
    let dir = versions.join(receipt.version());
    if !local::dir(&versions, true)?
        || !local::dir(&dir, true)?
        || local::read(&dir.join("receipt.json"), store::RECORD_LIMIT, guard)?
            != local::encode(&receipt)?
    {
        return Err(Error::State);
    }
    let target = &receipt.release;
    target.verify_bytes(
        &local::read(&dir.join("bundle.tbnd"), target.length, guard)?,
        guard,
    )?;
    batch.check(root, guard)?;
    guard.check()?;
    Ok(report)
}
