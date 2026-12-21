//! Ordered, operator-approved fallback for an explicit download (ADR-129).
use super::{Fetch, Request, validate_base};
use crate::{
    ResolutionLimits,
    signed::{
        Error, Guard, Intent, Preview, Record, Repository, Result, Selection, Trust, apply_with,
        digest, guarded, plan_with, profile::LIMIT,
    },
};
use serde::Serialize;
use std::path::Path;

/// The source used for the final inspection and, if fetched, the package.
#[derive(Debug, Serialize)]
pub struct Delivery<'a> {
    /// Site that supplied the signed metadata, including any required replay.
    pub metadata_source: &'a str,
    /// Site that supplied the package. None means verified local reuse.
    pub target_source: Option<&'a str>,
}

#[derive(Serialize)]
pub(in crate::signed) struct Offer<'a> {
    source: &'a str,
    pub(in crate::signed) cached: bool,
    pub(in crate::signed) selection: Option<Selection>,
}

impl<'a> Offer<'a> {
    pub(in crate::signed) fn new(source: &'a str) -> Self {
        Self {
            source,
            cached: false,
            selection: None,
        }
    }

    pub(in crate::signed) fn bind(
        &mut self,
        primary: &mut Selection,
        base: &Path,
        trust: &Trust,
        prior: Option<&Record>,
        guard: &Guard<'_>,
    ) -> Result<()> {
        self.selection = primary.mirror_selection(self.source, base, trust, prior, guard)?;
        self.cached = self.selection.is_none();
        Ok(())
    }
}

pub(in crate::signed) struct Pair<'a, F> {
    pub(in crate::signed) source: &'a str,
    alternate: Option<&'a str>,
    switched: bool,
    target: bool,
    // Only a fingerprint per completed role. None records a missing root.
    prefix: Vec<(String, Option<String>)>,
    fetch: F,
}

impl<'a, F> Pair<'a, F> {
    pub(in crate::signed) fn new(
        request: &Request<'a>,
        alternate: &'a str,
        fetch: F,
    ) -> Result<(Intent<'a>, Self)> {
        Self::ordered(request, Some(alternate), fetch)
    }

    pub(in crate::signed) fn ordered(
        request: &Request<'a>,
        alternate: Option<&'a str>,
        fetch: F,
    ) -> Result<(Intent<'a>, Self)> {
        let mut intent = request.intent()?;
        if let Some(site) = alternate {
            validate_base(site)?;
            if request.base == site {
                return Err(Error::Endpoint);
            }
        }
        intent.mirror = alternate;
        Ok((
            intent,
            Self {
                source: request.base,
                alternate,
                switched: false,
                target: false,
                prefix: Vec::new(),
                fetch,
            },
        ))
    }
}

impl<F: FnMut(&str, &str, usize) -> Result<Option<Vec<u8>>>> Fetch for Pair<'_, F> {
    fn switched(&self) -> bool {
        self.switched
    }

    fn get(&mut self, path: &str, limit: usize, guard: &Guard<'_>) -> Result<Option<Vec<u8>>> {
        // Each inspection starts at the pinned initial root. During a target
        // transfer the prefix still describes the complete second inspection.
        if path == "metadata/1.root.json" {
            self.prefix.clear();
        }
        let value = match (self.fetch)(self.source, path, limit) {
            Err(Error::Unavailable) if !self.switched && self.alternate.is_some() => {
                self.switched = true;
                self.source = self.alternate.ok_or(Error::Endpoint)?;
                for (name, expected) in &self.prefix {
                    guard.check()?;
                    let copy = (self.fetch)(self.source, name, LIMIT)?;
                    if copy.as_ref().is_some_and(|bytes| bytes.len() > LIMIT) {
                        return Err(Error::Limit);
                    }
                    if copy.as_deref().map(digest) != *expected {
                        return Err(Error::Replay);
                    }
                }
                guard.check()?;
                (self.fetch)(self.source, path, limit)?
            }
            other => other?,
        };
        if value.as_ref().is_some_and(|v| v.len() > limit) {
            return Err(Error::Limit);
        }
        if path.starts_with("targets/") {
            self.target = true;
        } else if !self.switched {
            self.prefix
                .push((path.to_owned(), value.as_deref().map(digest)));
        }
        Ok(value)
    }
}

/// Preview the ordered pair and both possible receipt outcomes. The second
/// result identifies the responding site and is outside the approval digest.
/// The callback receives a canonical base, relative path and byte limit.
/// Enforce ADR-119 transport restrictions, a shared deadline, request count
/// and byte budget (including incomplete reads). Only report [Error::Unavailable]
/// on a confirmed temporary outage. Never convert a trust error to an outage.
/// Return None only for a complete 404 on a root probe. Run on a blocking worker.
pub fn preview<'a>(
    request: &Request<'a>,
    alternate: &'a str,
    limits: ResolutionLimits,
    cancelled: impl Fn() -> bool,
    fetch: impl FnMut(&str, &str, usize) -> Result<Option<Vec<u8>>>,
) -> Result<(Preview<'a>, &'a str)> {
    guarded(limits, cancelled, |guard| {
        let (intent, mut pair) = Pair::new(request, alternate, fetch)?;
        let plan = plan_with(&intent, &mut Repository::Https(&mut pair), guard)?;
        Ok((plan.preview, pair.source))
    })
}

/// Apply the decision from [preview]. The same callback contract applies
/// across both inspections and the target, with at most one switch in total.
pub fn apply<'a>(
    request: &Request<'a>,
    alternate: &'a str,
    approval: &str,
    limits: ResolutionLimits,
    cancelled: impl Fn() -> bool,
    fetch: impl FnMut(&str, &str, usize) -> Result<Option<Vec<u8>>>,
) -> Result<Delivery<'a>> {
    guarded(limits, cancelled, |guard| {
        let (intent, mut pair) = Pair::new(request, alternate, fetch)?;
        apply_with(&intent, approval, &mut Repository::Https(&mut pair), guard)?;
        Ok(Delivery {
            metadata_source: pair.source,
            target_source: pair.target.then_some(pair.source),
        })
    })
}
