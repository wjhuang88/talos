//! Application-scoped macOS accessibility inventory.
use accessibility::{AXAttribute, AXUIElement};

/// Passively check the responsible process's AX grant without requesting a prompt.
pub fn trusted() -> bool {
    std::panic::catch_unwind(macos_accessibility_client::accessibility::application_is_trusted)
        .unwrap_or(false)
}

/// Read retained windows from a previously bound application while its grant is live.
pub fn windows(
    application: &AXUIElement,
    authorized: impl Fn() -> bool,
) -> Option<Vec<AXUIElement>> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        if !authorized() || !trusted() {
            return None;
        }
        application.set_messaging_timeout(2.0).ok()?;
        let windows = application.attribute(&AXAttribute::windows()).ok()?;
        if windows.len() > 165 || !authorized() {
            return None;
        }
        Some(windows.iter().map(|window| (*window).clone()).collect())
    }))
    .ok()
    .flatten()
}

/// Replace a retained AX text field's value while it belongs to the original live window.
pub fn replace_value(
    application: &AXUIElement,
    binding: &mut crate::semantic_binding::SemanticBinding<(AXUIElement, AXUIElement)>,
    target: crate::ElementRef,
    text: &str,
    authorized: impl Fn() -> bool,
) -> crate::WriteOutcome {
    use crate::WriteOutcome;
    use core_foundation::{base::TCFType, string::CFString};
    let Some((window, field)) = binding.take(target) else {
        return WriteOutcome::Refused;
    };
    let authorized = || binding.is_live() && authorized() && trusted();
    let mut dispatched = false;
    let confirmed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Option<bool> {
        if text.len() > 16 * 1024 || text.contains('\0') || !authorized() {
            return None;
        }
        let live = windows(application, &authorized)?;
        if !live.contains(&window)
            || field.attribute(&AXAttribute::role()).ok()?.to_string() != "AXTextField"
            || !field.is_settable(&AXAttribute::value()).ok()?
        {
            return None;
        }
        let replacement = CFString::new(text).as_CFType();
        if field.attribute(&AXAttribute::window()).ok()?.ne(&window) || !authorized() {
            return None;
        }
        dispatched = true;
        field
            .set_attribute(&AXAttribute::value(), replacement)
            .ok()?;
        Some(authorized())
    }));
    match confirmed {
        Ok(Some(true)) => WriteOutcome::Completed,
        _ if dispatched => WriteOutcome::Indeterminate,
        _ => WriteOutcome::Refused,
    }
}

/// Observe writable direct text fields in a retained window of the authorized application.
pub fn observe(
    application: &AXUIElement,
    window: &AXUIElement,
    reference: crate::WindowRef,
    expires: std::time::Instant,
    authorized: impl Fn() -> bool,
) -> Option<crate::semantic_binding::SemanticBinding<(AXUIElement, AXUIElement)>> {
    let live = || std::time::Instant::now() < expires && authorized() && trusted();
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        if !windows(application, &live)?.contains(window) {
            return None;
        }
        let children = window.attribute(&AXAttribute::children()).ok()?;
        if children.len() > 256 {
            return None;
        }
        let mut controls = Vec::new();
        for child in children.iter() {
            if !live() {
                return None;
            }
            if child.attribute(&AXAttribute::role()).ok()?.to_string() == "AXTextField"
                && child.attribute(&AXAttribute::window()).ok()?.eq(window)
                && child.is_settable(&AXAttribute::value()).ok()?
            {
                controls.push((window.clone(), (*child).clone()));
            }
        }
        if !live() {
            return None;
        }
        crate::semantic_binding::SemanticBinding::issue(reference, expires, controls)
    }))
    .ok()
    .flatten()
}
