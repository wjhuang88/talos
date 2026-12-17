//! Explicit offline native profile (ADR-137). Only intact, inactive TBND files are stored.

use super::{Intent, Origin, Preview, Repository, Request, ResolutionLimits, Result, guarded};

pub(super) const SCHEMA: u8 = 5;

fn intent<'a>(request: &Request<'a>) -> Intent<'a> {
    Intent {
        source: Origin::Native(request.source),
        ..Intent::from(request)
    }
}

/// Preview signed metadata and the exact host target without opening a new payload.
/// A blocked preview can authorize only the verified trust progress it describes.
pub fn preview<'a>(
    request: &Request<'a>,
    limits: ResolutionLimits,
    cancelled: impl Fn() -> bool,
) -> Result<Preview<'a>> {
    guarded(limits, cancelled, |guard| {
        Ok(super::plan_with(
            &intent(request),
            &mut Repository::Local(request.source),
            guard,
        )?
        .preview)
    })
}

/// Verify the signed native archive and its contents offline without writing or running code.
pub fn verify<'a>(
    request: &Request<'a>,
    limits: ResolutionLimits,
    cancelled: impl Fn() -> bool,
) -> Result<Preview<'a>> {
    super::verify_local(&intent(request), request.source, limits, cancelled)
}

/// Apply the reviewed native preview. Trust can advance even on failure.
/// Neither installation nor rollback enables extraction, launch or device permissions.
pub fn apply(
    request: &Request<'_>,
    approval: &str,
    limits: ResolutionLimits,
    cancelled: impl Fn() -> bool,
) -> Result<()> {
    guarded(limits, cancelled, |guard| {
        super::apply_with(
            &intent(request),
            approval,
            &mut Repository::Local(request.source),
            guard,
        )
    })
}
