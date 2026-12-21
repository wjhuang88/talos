//! Read-only local Bundle diagnostics (ADR-120). No activation or install authority.

pub(super) mod inventory;
pub(super) use inventory::policy_input;

use super::{Error, Guard, Result, download::Language, local, policy, valid_store_id};
use crate::ResolutionLimits;
use jiff::Timestamp;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::{
    cell::Cell,
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

const MAX_CANDIDATES: usize = 64;
const MAX_SOURCES: usize = 64;
const MAX_ROWS: usize = 256;
pub(super) const MAX_READ: usize = 256 * 1024 * 1024;
pub(super) const MAX_EXPANDED: usize = 512 * 1024 * 1024;
pub(super) const DEADLINE: Duration = Duration::from_secs(30);

pub(super) struct Budget {
    read: Cell<usize>,
    expanded: Cell<usize>,
    #[cfg(test)]
    pub(super) after_sources: Option<Box<dyn Fn()>>,
}

impl Budget {
    pub(super) fn new(read: usize, expanded: usize) -> Self {
        Self {
            read: Cell::new(read),
            expanded: Cell::new(expanded),
            #[cfg(test)]
            after_sources: None,
        }
    }

    pub(super) fn reserve_read(&self, size: usize) -> Result<()> {
        self.read
            .set(self.read.get().checked_sub(size).ok_or(Error::Limit)?);
        Ok(())
    }

    pub(super) fn reserve_expanded(&self, size: usize) -> bool {
        let Some(left) = self.expanded.get().checked_sub(size) else {
            return false;
        };
        self.expanded.set(left);
        true
    }
}

/// Host observations. The caller supplies actual identities, without loading anything here.
#[derive(Clone)]
pub enum Source {
    /// A legacy WASM package with the original, absolute package directory.
    Explicit {
        /// Used only for canonical deduplication. Never copied into the report.
        directory: PathBuf,
        /// Exact package name supplied by the host.
        component: String,
        /// Package version supplied by the host.
        version: String,
        /// The host observed this exact source loaded in this session.
        loaded: bool,
    },
    /// An actual built-in registration with this component ID.
    BuiltIn(String),
}

/// How this row was discovered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// Private signed store.
    Managed,
    /// Explicit legacy directory.
    Explicit,
    /// Registered by the application.
    BuiltIn,
}

/// Operator intent. This never changes a session or deletes files.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Exclusion {
    /// Suppress consideration until the operator clears this entry.
    Disabled,
    /// Remember removal even if files remain or are reinstalled.
    Removed,
}

/// Local evidence about a selection, independent of operator policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Evidence {
    /// The cached signed index matches the statically checked selection.
    Verified,
    /// Absent from a complete inventory.
    Missing,
    /// A durable removal record, regardless of remaining bytes or policy.
    Removed,
    /// Lock, selection, record or trust progress incomplete.
    Incomplete,
    /// Contention or evidence changed during inspection.
    Busy,
    /// Failed identity, integrity, signature or path checks.
    Invalid,
    /// Signed bytes require a different static profile or ABI.
    Unsupported,
    /// Cached trust expired.
    Expired,
    /// The authenticated index no longer contains the selection.
    Withdrawn,
    /// A host observation outside the managed store.
    Reported,
    /// Cannot establish the local state.
    Unknown,
}

/// A reason why the report cannot support positive inferences.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Issue {
    /// An unsafe or unreadable root or entry.
    Inventory,
    /// Policy invalid or unreadable.
    Policy,
    /// A supplied source could not be identified.
    Source,
    /// A package could not be inspected.
    Package,
    /// The inventory or local evidence changed.
    Changed,
    /// Too many candidate entries.
    Candidates,
    /// Too many host sources.
    Sources,
    /// More component rows than the report can hold.
    Rows,
    /// The aggregate read or expansion limit was exceeded.
    Budget,
    /// Cooperative cancellation or deadline.
    Cancelled,
    /// A dependency failed.
    Dependency,
}

/// Bounded, path-free facts about one component or an unresolved Bundle.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Row {
    /// Managed ID, including an absent expected ID.
    pub bundle_id: Option<String>,
    /// Validated component ID or host-provided exact name.
    pub component_id: Option<String>,
    /// Checked selection or declared explicit version.
    pub version: Option<String>,
    /// Where this observation came from.
    pub source: Kind,
    /// Static carrier, when known.
    pub carrier: Option<&'static str>,
    /// What the inspector could establish.
    pub evidence: Evidence,
    /// Operator exclusion, if known. Consult the report for policy errors.
    pub exclusion: Option<Exclusion>,
    /// True for a known collision, unknown on incomplete scans without a known collision.
    pub conflict: Option<bool>,
    /// Local managed eligibility only. Never grants permission.
    pub eligible: Option<bool>,
    /// Observed session use. Unknown without a session.
    pub loaded: Option<bool>,
}

/// Local snapshot, without private paths, origins or raw dependency errors.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Report {
    /// True when the caller did not supply session sources.
    pub managed_only: bool,
    /// Empty only if the whole requested scope was checked.
    pub issues: BTreeSet<Issue>,
    /// Sorted observations. No enumeration order implies preference.
    pub rows: Vec<Row>,
}

/// Perform one blocking inspection. Pass None for managed-only inspection or
/// Some for the caller's current session registrations. Discard late results.
pub fn inspect(root: &Path, session: Option<&[Source]>, cancelled: impl Fn() -> bool) -> Report {
    inspect_with_choices(root, session, cancelled).0
}

/// Return the inventory and names with a saved record in that same snapshot.
/// None means the inventory was inconclusive. A saved record can be stale,
/// excluded or expired and never grants session use on its own.
pub fn inspect_with_choices(
    root: &Path,
    session: Option<&[Source]>,
    cancelled: impl Fn() -> bool,
) -> (Report, Option<Vec<Language>>) {
    scan_choices(
        root,
        session,
        &cancelled,
        Budget::new(MAX_READ, MAX_EXPANDED),
        DEADLINE,
    )
}

#[cfg(test)]
pub(super) fn scan(
    root: &Path,
    session: Option<&[Source]>,
    cancelled: &dyn Fn() -> bool,
    budget: Budget,
    timeout: Duration,
) -> Report {
    scan_choices(root, session, cancelled, budget, timeout).0
}

fn scan_choices(
    root: &Path,
    session: Option<&[Source]>,
    cancelled: &dyn Fn() -> bool,
    budget: Budget,
    timeout: Duration,
) -> (Report, Option<Vec<Language>>) {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let guard = Guard {
            start: Instant::now(),
            now: Timestamp::now(),
            limits: ResolutionLimits {
                timeout: timeout.min(DEADLINE),
            },
            cancelled,
            budget: Some(budget),
        };
        let mut report = Report {
            managed_only: session.is_none(),
            issues: BTreeSet::new(),
            rows: Vec::new(),
        };
        let mut saved = Vec::new();
        if let Err(error) = inventory::collect(
            root,
            session.unwrap_or_default(),
            &guard,
            &mut report,
            |_, _, _, _| Ok(()),
        )
        .and_then(|(views, _)| {
            saved.extend(views.iter().filter_map(|v| v.saved));
            guard.check()
        }) {
            report.issue(&error, Issue::Inventory);
        }
        report.finish();
        if guard.check().is_err() {
            report.issues.insert(Issue::Cancelled);
            report.finish();
        }
        let choices = report.issues.is_empty().then_some(saved);
        (report, choices)
    }))
    .unwrap_or_else(|_| {
        (
            Report {
                managed_only: session.is_none(),
                issues: BTreeSet::from([Issue::Dependency]),
                rows: vec![],
            },
            None,
        )
    })
}

impl Report {
    fn issue(&mut self, error: &Error, fallback: Issue) {
        self.issues.insert(match error {
            Error::Cancelled => Issue::Cancelled,
            Error::Limit => Issue::Budget,
            Error::Busy => Issue::Changed,
            Error::Dependency => Issue::Dependency,
            _ => fallback,
        });
    }

    fn push(&mut self, row: Row) {
        if self.rows.len() == MAX_ROWS {
            self.issues.insert(Issue::Rows);
        } else {
            self.rows.push(row);
        }
    }

    fn add_sources(&mut self, sources: &[Source], guard: &Guard<'_>) -> Result<()> {
        if sources.len() > MAX_SOURCES {
            self.issues.insert(Issue::Sources);
            return Ok(());
        }
        let mut unique = BTreeMap::new();
        for source in sources {
            guard.check()?;
            let (kind, path, component, version, loaded) = match source {
                Source::BuiltIn(name) => (Kind::BuiltIn, None, name, None, true),
                Source::Explicit {
                    directory,
                    component,
                    version,
                    loaded,
                } => {
                    let Ok(path) = local::canonical_directory(directory).and_then(|path| {
                        local::dir(directory, false)?
                            .then_some(path)
                            .ok_or(Error::Path)
                    }) else {
                        self.issues.insert(Issue::Source);
                        continue;
                    };
                    if !is_display_label(version) {
                        self.issues.insert(Issue::Source);
                        continue;
                    }
                    (
                        Kind::Explicit,
                        Some(path),
                        component,
                        Some(version),
                        *loaded,
                    )
                }
            };
            if !is_display_label(component) {
                self.issues.insert(Issue::Source);
                continue;
            }
            let slot = unique
                .entry((kind, component, path))
                .or_insert((version, loaded));
            if slot.0 != version {
                self.issues.insert(Issue::Source);
                slot.0 = None;
            }
            slot.1 |= loaded;
        }
        #[cfg(test)]
        if let Some(hook) = guard.budget.as_ref().and_then(|b| b.after_sources.as_ref()) {
            hook();
        }
        for ((source, name, _), (version, loaded)) in unique {
            self.push(Row {
                bundle_id: None,
                component_id: Some(name.clone()),
                version: version.cloned(),
                source,
                carrier: Some(if source == Kind::Explicit {
                    "wasm"
                } else {
                    "builtin"
                }),
                evidence: Evidence::Reported,
                exclusion: None,
                conflict: None,
                eligible: None,
                loaded: Some(loaded),
            });
        }
        Ok(())
    }

    pub(super) fn finish(&mut self) {
        let complete = self.issues.is_empty();
        let mut counts = BTreeMap::new();
        for row in &self.rows {
            if let Some(component) = &row.component_id {
                *counts.entry(component.clone()).or_insert(0) += 1;
            }
        }
        for row in &mut self.rows {
            if !complete && row.evidence == Evidence::Missing {
                row.evidence = Evidence::Unknown;
            }
            row.conflict = row.component_id.as_ref().and_then(|id| {
                let collision = counts.get(id).is_some_and(|n| *n > 1);
                (complete || collision).then_some(collision)
            });
            row.eligible = (complete && row.source == Kind::Managed).then_some(
                row.evidence == Evidence::Verified
                    && row.carrier == Some("wasm")
                    && row.exclusion.is_none()
                    && row.conflict == Some(false),
            );
        }
        self.rows.sort_by(|a, b| {
            (
                a.source,
                &a.bundle_id,
                &a.component_id,
                &a.version,
                a.loaded,
            )
                .cmp(&(
                    b.source,
                    &b.bundle_id,
                    &b.component_id,
                    &b.version,
                    b.loaded,
                ))
        });
    }
}

/// Whether a host-supplied name or version fits the bounded diagnostic label
/// syntax. This check grants no trust and does not validate a Bundle ID.
pub fn is_display_label(s: &str) -> bool {
    (1..=128).contains(&s.len())
        && s.as_bytes()[0].is_ascii_alphanumeric()
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"._-+".contains(&c))
}

#[cfg(test)]
mod limits {
    use super::*;

    #[test]
    fn production_limits_and_row_truncation_are_explicit() {
        assert_eq!((MAX_CANDIDATES, MAX_SOURCES, MAX_ROWS), (64, 64, 256));
        assert_eq!((MAX_READ, MAX_EXPANDED), (268_435_456, 536_870_912));
        assert_eq!(DEADLINE, Duration::from_secs(30));
        let budget = Budget::new(MAX_READ, MAX_EXPANDED);
        assert!(budget.reserve_read(MAX_READ).is_ok());
        assert!(budget.reserve_read(1).is_err());
        assert!(budget.reserve_expanded(MAX_EXPANDED));
        assert!(!budget.reserve_expanded(1));
        let mut report = Report {
            managed_only: true,
            issues: BTreeSet::new(),
            rows: vec![],
        };
        let row = Row {
            bundle_id: Some("test".into()),
            component_id: None,
            version: None,
            source: Kind::Managed,
            carrier: None,
            evidence: Evidence::Missing,
            exclusion: None,
            conflict: None,
            eligible: None,
            loaded: None,
        };
        for _ in 0..MAX_ROWS {
            report.push(row.clone());
        }
        assert!(report.issues.is_empty());
        report.push(row);
        report.finish();
        assert_eq!(report.rows.len(), 256);
        assert!(report.issues.contains(&Issue::Rows));
        assert!(
            report
                .rows
                .iter()
                .all(|r| r.evidence == Evidence::Unknown && r.eligible.is_none())
        );
    }
}
