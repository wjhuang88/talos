//! Window-bound UI Automation operations for an explicitly provisioned application.
use uiautomation::{UIAutomation, UIElement, patterns::UIValuePattern};

use crate::WriteOutcome;

/// Replace an editable direct child's value after checking both retained identities.
pub fn replace_value(
    api: &UIAutomation,
    pid: u32,
    binding: &mut crate::semantic_binding::SemanticBinding<(UIElement, UIElement)>,
    target: crate::ElementRef,
    text: &str,
    authorized: impl Fn() -> bool,
) -> WriteOutcome {
    let Some((window, element)) = binding.take(target) else {
        return WriteOutcome::Refused;
    };
    let authorized = || binding.is_live() && authorized();
    let mut dispatched = false;
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(
        || -> uiautomation::Result<bool> {
            if !authorized() || text.len() > 16 * 1024 || text.contains('\0') {
                return Ok(false);
            }
            let walker = api.get_control_view_walker()?;
            if window.get_process_id()? != pid
                || element.get_process_id()? != pid
                || !api.compare_elements(&walker.get_parent(&element)?, &window)?
            {
                return Ok(false);
            }
            let value = element.get_pattern::<UIValuePattern>()?;
            if value.is_readonly()?
                || !api.compare_elements(&walker.get_parent(&element)?, &window)?
                || !authorized()
            {
                return Ok(false);
            }
            dispatched = true;
            value.set_value(text)?;
            Ok(authorized())
        },
    ));
    match result {
        Ok(Ok(true)) => WriteOutcome::Completed,
        _ if dispatched => WriteOutcome::Indeterminate,
        _ => WriteOutcome::Refused,
    }
}

/// Observe writable ValuePattern children of the authorized window.
/// A successful empty UIA query yields an empty observation; provider errors refuse it.
pub fn observe(
    api: &UIAutomation,
    pid: u32,
    window: &UIElement,
    reference: crate::WindowRef,
    expires: std::time::Instant,
    authorized: impl Fn() -> bool,
) -> Option<crate::semantic_binding::SemanticBinding<(UIElement, UIElement)>> {
    use uiautomation::types::{TreeScope, UIProperty};
    let live = || std::time::Instant::now() < expires && authorized();
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        if !live() || window.get_process_id().ok()? != pid {
            return None;
        }
        let condition = api
            .create_property_condition(UIProperty::IsValuePatternAvailable, true.into(), None)
            .ok()?;
        let children = window.find_all(TreeScope::Children, &condition).ok()?;
        if children.len() > 256 || !live() {
            return None;
        }
        let walker = api.get_control_view_walker().ok()?;
        let mut controls = Vec::new();
        for child in children {
            if !live() {
                return None;
            }
            if child.get_process_id().ok()? != pid {
                continue;
            }
            let parent = walker.get_parent(&child).ok()?;
            if api.compare_elements(&parent, window).ok()?
                && !child
                    .get_pattern::<UIValuePattern>()
                    .ok()?
                    .is_readonly()
                    .ok()?
            {
                controls.push((window.clone(), child));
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
