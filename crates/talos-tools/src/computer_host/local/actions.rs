//! Task action profiles negotiated after application consent (ADR-169, ADR-176).
//! Payloads never extend the legacy v1 result parser (ADR-169).
use super::{
    ComputerOutput, ComputerPackageTarget, Failure, Op, Success, project_metadata, validate_receipt,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    sync::{Mutex, OnceLock},
    time::Duration,
};
use talos_core::computer::{ComputerCapability as Cap, InputTarget, ObservationRef, WindowRef};
use tokio::time::Instant;
use uuid::Uuid;

const STALE: Failure = Failure::StaleTarget;
const INVALID: Failure = Failure::Indeterminate;

/// Maximum effect scope proposed to the local operator. Even an approved
/// scope requires independent confirmation of each exact effect.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[non_exhaustive]
pub enum ComputerActionScope {
    /// Inspect the eligible controls and their labels only.
    Inspect,
    /// Also ask to overwrite a single unambiguous editable value.
    Replace,
    /// Also ask for individual button invocations. Only the Windows
    /// action profile can additionally offer observation-bound input.
    Act,
}
use ComputerActionScope as Scope;

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Control {
    element: Uuid,
    role: String,
    name: String,
    state: String,
    actions: Vec<Cap>,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
enum Observation {
    SemanticObserved {
        observation: ObservationRef,
        elements: Vec<Control>,
    },
    Observed {
        observation: ObservationRef,
        width: u32,
        height: u32,
        elements: Vec<Uuid>,
        scale_milli: u32,
        png_bytes: usize,
    },
}

fn valid_name(name: &str) -> bool {
    let significant = |c: char| {
        c.is_ascii_alphanumeric() || matches!(c, '\u{3400}'..='\u{4dbf}' | '\u{4e00}'..='\u{9fff}')
    };
    name.len() <= 128
        && name.trim() == name
        && name.chars().any(significant)
        && name
            .chars()
            .all(|c| significant(c) || " ._-+()".contains(c))
}

fn valid_insertion(text: &str) -> bool {
    (1..=4096).contains(&text.len())
        && !text.chars().any(|c| {
            c.is_control()
                || matches!(c, '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
        })
}

fn valid_controls(controls: &[Control]) -> bool {
    let mut ids = HashSet::new();
    let mut names = HashSet::new();
    controls.len() <= 32
        && controls.iter().all(|c| {
            !c.element.is_nil()
                && ids.insert(c.element)
                && c.state == "enabled"
                && names.insert(c.name.to_ascii_lowercase())
                && match (c.role.as_str(), c.actions.as_slice()) {
                    ("button", [Cap::InvokeElement]) => valid_name(&c.name),
                    ("edit", [Cap::SetValue]) => c.name.is_empty(),
                    _ => false,
                }
        })
}

fn valid_capabilities(caps: &[Cap], target: ComputerPackageTarget) -> bool {
    use Cap::*;
    let required = [
        Capabilities,
        OpenSession,
        ListWindows,
        ObserveSemantic,
        InvokeElement,
        SetValue,
        CloseSession,
    ];
    (target.is_actions() && caps == required)
        || (target == ComputerPackageTarget::WindowsActions
            && caps.starts_with(&required)
            && caps[required.len()..] == [Observe, Click, Scroll, TypeText, PressKey])
}

struct Snapshot {
    value: Observation,
    expires: Instant,
}

#[derive(Default)]
struct State {
    capabilities: Vec<Cap>,
    session: Option<Uuid>,
    window: Option<(WindowRef, Instant)>,
    snapshot: Option<Snapshot>,
    seen: HashSet<Uuid>,
    vision: bool,
}

impl State {
    fn current(&self) -> Option<&Observation> {
        self.snapshot
            .as_ref()
            .filter(|s| Instant::now() < s.expires)
            .map(|s| &s.value)
    }

    fn window(&self) -> Option<&WindowRef> {
        self.window
            .as_ref()
            .filter(|(_, until)| Instant::now() < *until)
            .map(|(w, _)| w)
    }

    fn permits(&self, op: &Op) -> bool {
        let has = |cap| self.capabilities.contains(&cap);
        match op {
            Op::Capabilities {} => self.capabilities.is_empty(),
            Op::OpenSession {} => has(Cap::OpenSession) && self.session.is_none(),
            Op::ListWindows { session } | Op::CloseSession { session } => {
                self.session == Some(*session)
            }
            Op::ObserveSemantic(window) => self.window() == Some(window),
            Op::Observe(window) => {
                self.vision && has(Cap::Observe) && self.window() == Some(window)
            }
            _ => self.effect(op).is_some(),
        }
    }

    // All decisions use the same filtered observation as the model. No
    // action can inherit a different operation's control or pixel basis.
    fn effect(&self, op: &Op) -> Option<String> {
        match self.current()? {
            Observation::SemanticObserved {
                observation,
                elements,
            } => {
                let (target, action) = match op {
                    Op::InvokeElement(target) => (target, Cap::InvokeElement),
                    Op::SetValue { target, value }
                        if !value.is_empty() && !value.contains('\0') =>
                    {
                        (target, Cap::SetValue)
                    }
                    _ => return None,
                };
                let control = elements
                    .iter()
                    .find(|c| c.element == target.element && c.actions.contains(&action))?;
                (target.observation == *observation).then(|| match action {
                    Cap::InvokeElement => format!(
                        "Invoke button {:?}. This may submit, send or delete data.",
                        control.name
                    ),
                    _ => "Replace the entire value of the only eligible edit control.".into(),
                })
            }
            Observation::Observed {
                observation,
                width,
                height,
                scale_milli,
                ..
            } if self.vision => {
                let pixels = |target: &InputTarget| {
                    matches!(target, InputTarget::Pixel { observation: id, x, y }
                        if id == observation && x < width && y < height)
                };
                let (cap, effect) = match op {
                    Op::Click { target } if pixels(target) => (
                        Cap::Click,
                        "Click once. This may submit, send or delete data.",
                    ),
                    Op::Scroll {
                        target,
                        horizontal,
                        vertical,
                    } if pixels(target)
                        && ((*horizontal == 0) != (*vertical == 0))
                        && horizontal.unsigned_abs() <= 3
                        && vertical.unsigned_abs() <= 3 =>
                    {
                        (Cap::Scroll, "Scroll the observed window.")
                    }
                    Op::PressKey {
                        observation: id, ..
                    } if id == observation => (
                        Cap::PressKey,
                        "Press one key. This can change focus, delete text or submit data.",
                    ),
                    Op::TypeText {
                        observation: id,
                        text,
                    } if id == observation && valid_insertion(text) => (
                        Cap::TypeText,
                        "Insert text at the observed focus. Check the caret and any selection.",
                    ),
                    _ => return None,
                };
                self.capabilities.contains(&cap).then(|| {
                    format!(
                        "{effect} Image {width}x{height}, scale {scale_milli}/1000. Verify the exact target independently."
                    )
                })
            }
            _ => None,
        }
    }
}

pub(super) struct Actions {
    pub(super) scope: Scope,
    pub(super) target: ComputerPackageTarget,
    state: Mutex<State>,
}

impl Actions {
    pub(super) fn new(scope: Scope, target: ComputerPackageTarget) -> Self {
        Self {
            scope,
            target,
            state: Mutex::default(),
        }
    }

    pub(super) fn can_capture(&self) -> bool {
        self.state
            .lock()
            .is_ok_and(|s| s.capabilities.contains(&Cap::Observe))
    }

    pub(super) fn withdraw_vision(&self) {
        if let Ok(mut state) = self.state.lock() {
            state.vision = false;
            if matches!(state.current(), Some(Observation::Observed { .. })) {
                state.snapshot = None;
            }
        }
    }

    pub(super) fn current_image(&self, id: &ObservationRef) -> bool {
        self.state.lock().is_ok_and(|s| {
            s.vision
                && matches!(s.current(), Some(Observation::Observed { observation, .. }) if observation == id)
        })
    }

    pub(super) fn allow_vision(&self) {
        if let Ok(mut s) = self.state.lock() {
            s.vision = s.capabilities.contains(&Cap::Observe);
        }
    }

    pub(super) fn permits(&self, op: &Op) -> bool {
        if matches!(
            op,
            Op::Click { .. } | Op::Scroll { .. } | Op::TypeText { .. } | Op::PressKey { .. }
        ) && self.scope != Scope::Act
        {
            return false;
        }
        self.state.lock().is_ok_and(|s| s.permits(op))
    }

    pub(super) fn review(&self, op: &Op) -> Option<(String, Instant)> {
        if !self.permits(op) {
            return None;
        }
        let state = self.state.lock().ok()?;
        Some((state.effect(op)?, state.snapshot.as_ref()?.expires))
    }

    pub(super) fn consume(&self, op: &Op) -> Option<Instant> {
        if !self.permits(op) {
            return None;
        }
        let mut state = self.state.lock().ok()?;
        state.effect(op)?;
        Some(state.snapshot.take()?.expires)
    }

    // The same operation allowlist drives the live schema and content.
    pub(super) fn available(&self) -> Vec<Cap> {
        let Ok(s) = self.state.lock() else {
            return vec![];
        };
        if s.session.is_none() {
            return vec![];
        }
        let mut list = vec![Cap::ListWindows, Cap::CloseSession];
        if s.window().is_none() {
            return list;
        }
        list.push(Cap::ObserveSemantic);
        if s.vision {
            list.push(Cap::Observe);
        }
        match s.current() {
            Some(Observation::SemanticObserved { elements, .. }) => {
                for c in elements {
                    for &action in &c.actions {
                        if !list.contains(&action) {
                            list.push(action);
                        }
                    }
                }
            }
            Some(Observation::Observed { .. }) if self.scope == Scope::Act && s.vision => {
                list.extend(s.capabilities.iter().copied().filter(|c| {
                    matches!(c, Cap::Click | Cap::Scroll | Cap::TypeText | Cap::PressKey)
                }));
            }
            _ => {}
        }
        list
    }

    pub(super) fn accept(
        &self,
        op: &Op,
        text: &str,
        sent: Instant,
    ) -> Result<(ComputerOutput, Option<usize>), Failure> {
        if text.len() > talos_core::computer::MAX_REQUEST_BYTES {
            return Err(INVALID);
        }
        let mut s = self.state.lock().map_err(|_| INVALID)?;
        let (result, length) = match op {
            Op::ObserveSemantic(_) | Op::Observe(_) => {
                if !s.permits(op) {
                    return Err(STALE);
                }
                static SCHEMA: Schema = OnceLock::new();
                let mut observation: Observation = decode(text, &SCHEMA)?;
                let (result, length) = match &mut observation {
                    Observation::SemanticObserved {
                        observation,
                        elements,
                    } => {
                        if !valid_controls(elements) {
                            return Err(INVALID);
                        }
                        for control in &mut *elements {
                            control.actions.retain(|action| match action {
                                Cap::InvokeElement => self.scope == Scope::Act,
                                Cap::SetValue => self.scope == Scope::Replace,
                                _ => false,
                            });
                        }
                        (
                            Success::SemanticObserved {
                                observation: observation.clone(),
                                elements: elements.iter().map(|c| c.element).collect(),
                            },
                            None,
                        )
                    }
                    Observation::Observed {
                        observation,
                        width,
                        height,
                        elements,
                        scale_milli,
                        png_bytes,
                    } => {
                        if !elements.is_empty()
                            || !(1..=2048).contains(width)
                            || !(1..=2048).contains(height)
                            || *width * *height > 4_000_000
                            || !(1000..=5000).contains(scale_milli)
                            || !(33..=2 * 1024 * 1024).contains(png_bytes)
                        {
                            return Err(INVALID);
                        }
                        (
                            Success::Observed {
                                observation: observation.clone(),
                                width: *width,
                                height: *height,
                                elements: vec![],
                            },
                            Some(*png_bytes),
                        )
                    }
                };
                validate_receipt(op, &result).map_err(|_| INVALID)?;
                let id = match &observation {
                    Observation::SemanticObserved { observation, .. }
                    | Observation::Observed { observation, .. } => observation.observation,
                };
                if id.is_nil() || !s.seen.insert(id) {
                    return Err(INVALID);
                }
                let expires =
                    (sent + Duration::from_secs(30)).min(s.window.as_ref().ok_or(STALE)?.1);
                if Instant::now() >= expires {
                    return Err(STALE);
                }
                s.snapshot = Some(Snapshot {
                    value: observation,
                    expires,
                });
                (result, length)
            }
            _ => {
                static SCHEMA: Schema = OnceLock::new();
                let result: Success = decode(text, &SCHEMA)?;
                validate_receipt(op, &result).map_err(|_| INVALID)?;
                match &result {
                    Success::Capabilities(caps)
                        if s.permits(op) && valid_capabilities(caps, self.target) =>
                    {
                        s.capabilities = caps.clone()
                    }
                    Success::SessionOpened(id) if s.permits(op) && !id.is_nil() => {
                        s.session = Some(*id)
                    }
                    Success::Windows(windows)
                        if s.permits(op)
                            && windows.len() <= 1
                            && windows.iter().all(|w| !w.window.is_nil()) =>
                    {
                        s.snapshot = None;
                        // A new inventory has no inherited pixel grant.
                        s.vision = false;
                        s.window = windows
                            .first()
                            .map(|w| (w.clone(), sent + Duration::from_secs(180)));
                    }
                    Success::Completed {} => s.snapshot = None,
                    _ => return Err(INVALID),
                }
                (result, None)
            }
        };
        Ok((
            ComputerOutput {
                result,
                image: None,
            },
            length,
        ))
    }

    pub(super) fn expiry(&self) -> Option<Instant> {
        Some(self.state.lock().ok()?.snapshot.as_ref()?.expires)
    }

    pub(super) fn project(&self, result: &Success) -> Result<String, Failure> {
        let s = self.state.lock().map_err(|_| INVALID)?;
        let text = match result {
            Success::SemanticObserved { observation, .. }
            | Success::Observed { observation, .. } => {
                let value = match s.current().ok_or(STALE)? {
                    Observation::SemanticObserved {
                        observation: id,
                        elements,
                    } if id == observation => {
                        serde_json::json!({"semantic_observed":{"observation":id,"elements":elements}})
                    }
                    Observation::Observed {
                        observation: id,
                        width,
                        height,
                        scale_milli,
                        ..
                    } if id == observation => {
                        serde_json::json!({"observed":{"observation":id,"width":width,"height":height,"scale_milli":scale_milli}})
                    }
                    _ => return Err(STALE),
                };
                serde_json::to_string(&value).map_err(|_| INVALID)?
            }
            _ => project_metadata(result).map_err(|_| INVALID)?,
        };
        (text.len() <= super::super::MAX_DESKTOP_METADATA_BYTES)
            .then_some(text)
            .ok_or(INVALID)
    }
}

type Schema = OnceLock<Option<jsonschema::Validator>>;

// Typed decode first keeps duplicate fields observable. Exact shape then
// rules out positional structs, object-shaped unit tokens and UUID aliases.
fn decode<T: serde::de::DeserializeOwned + Serialize + JsonSchema>(
    text: &str,
    schema: &Schema,
) -> Result<T, Failure> {
    let result = serde_json::from_str::<T>(text).map_err(|_| INVALID)?;
    let original = serde_json::from_str::<serde_json::Value>(text).map_err(|_| INVALID)?;
    let valid = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        schema
            .get_or_init(|| jsonschema::validator_for(&schemars::schema_for!(T).to_value()).ok())
            .as_ref()
            .is_some_and(|validator| validator.is_valid(&original))
    }))
    .unwrap_or(false);
    if !valid || serde_json::to_value(&result).map_err(|_| INVALID)? != original {
        return Err(INVALID);
    }
    Ok(result)
}

pub(super) fn effect(op: &Op) -> bool {
    matches!(
        op,
        Op::SetValue { .. }
            | Op::InvokeElement(_)
            | Op::Click { .. }
            | Op::Scroll { .. }
            | Op::PressKey { .. }
            | Op::TypeText { .. }
    )
}

#[cfg(test)]
mod tests;
