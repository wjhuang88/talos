//! Count in model request order, independent of parallel completion order.
use crate::prepared_execution::OriginalArguments;
use sha2::{Digest, Sha256};
use talos_core::message::ToolCall;

const LIMIT: usize = 20;

#[derive(Clone, PartialEq, Eq)]
pub(super) struct Key {
    name: String,
    input: [u8; 32],
    discovery: bool,
}

impl Key {
    pub(super) fn new(call: &ToolCall, original: Option<&OriginalArguments>) -> Self {
        // Public placeholders cannot distinguish private actions. Keep only a
        // turn-local digest and never include it in events or the pause reason.
        let input = match original {
            Some(OriginalArguments::Browser(args)) => {
                let mut digest = Sha256::new();
                for (name, value) in args.fields() {
                    digest.update(name.len().to_le_bytes());
                    digest.update(name);
                    let value = value.to_string();
                    digest.update(value.len().to_le_bytes());
                    digest.update(value);
                }
                digest.finalize().into()
            }
            Some(OriginalArguments::Computer(bytes)) => {
                // Compare valid typed requests independently of wire formatting.
                // Admission still receives the original, unmodified bytes.
                let normalized = talos_core::computer::ComputerToolRequest::parse(bytes)
                    .ok()
                    .and_then(|request| serde_json::to_vec(&request).ok())
                    .or_else(|| {
                        let access =
                            talos_core::computer::ComputerActionAccess::parse(bytes).ok()?;
                        serde_json::to_vec(&access).ok()
                    });
                Sha256::digest(normalized.as_deref().unwrap_or(bytes)).into()
            }
            None => crate::tool_failures::input_digest(call),
        };
        Self {
            name: call.name.clone(),
            input,
            discovery: call.name == "history_search" && call.input["mode"] == "discover",
        }
    }
}

#[derive(Clone, Default)]
pub(super) struct Repetition {
    last: Option<Key>,
    id: String,
    count: usize,
    replayed: bool,
}

impl Repetition {
    /// Model the entire proposed batch before allowing any side effects.
    pub(super) fn preview(&mut self, key: &Key, id: &str) -> Option<String> {
        if self.last.as_ref() == Some(key) {
            if self.count >= LIMIT {
                return Some(format!(
                    "tool '{}' would exceed {LIMIT} consecutive calls with identical arguments",
                    key.name
                ));
            }
            if self.replayed && self.id == id {
                return Some(format!(
                    "tool '{}' repeated an already completed call ID",
                    key.name
                ));
            }
        }
        self.record(key.clone(), id, false);
        None
    }

    pub(super) fn record(&mut self, key: Key, id: &str, error: bool) {
        let same = self.last.as_ref() == Some(&key);
        if error {
            // The ledger refused a replay. Preserve the successful run without
            // counting the refusal as another execution.
            if same && self.id == id {
                self.replayed = true;
            } else {
                *self = Self::default();
            }
            return;
        }
        self.count = if same { self.count + 1 } else { 1 };
        self.last = Some(key);
        id.clone_into(&mut self.id);
        self.replayed = false;
    }

    pub(super) fn checkpoint_applied(&mut self) {
        if self.last.as_ref().is_some_and(|key| key.discovery) {
            *self = Self::default();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn private_actions_compare_original_inputs_without_disclosing_them() {
        for name in ["browser", "computer"] {
            let call = ToolCall {
                name: name.into(),
                id: "private-id".into(),
                input: json!({}),
            };
            let private_key = |text: &str| {
                let raw = json!({"text": text}).to_string();
                let original = if name == "browser" {
                    OriginalArguments::Browser(
                        talos_core::tool::BrowserRawArguments::parse_original(&raw).expect("valid"),
                    )
                } else {
                    OriginalArguments::Computer(raw.into_bytes().into_boxed_slice())
                };
                Key::new(&call, Some(&original))
            };
            let mut proposed = Repetition::default();
            for i in 0..20 {
                assert!(
                    proposed
                        .preview(&private_key("private-value"), &i.to_string())
                        .is_none()
                );
            }
            let reason = proposed
                .preview(&private_key("private-value"), "private-id")
                .expect("limit");
            assert!(reason.contains("20 consecutive"));
            assert!(!reason.contains("private"));
            assert!(proposed.preview(&private_key("changed"), "next").is_none());
        }
    }

    #[test]
    fn formatting_does_not_restart_the_same_request() {
        let call = ToolCall {
            name: "computer".into(),
            id: "unused".into(),
            input: json!({}),
        };
        let key = |raw: &[u8]| {
            let original = OriginalArguments::Computer(raw.into());
            Key::new(&call, Some(&original))
        };
        let first =
            key(br#"{"version":"talos.computer.executor/v1","operation":{"capabilities":{}}}"#);
        let second = key(
            br#"{ "operation": { "capabilities": {} }, "version": "talos.computer.executor/v1" }"#,
        );
        let other =
            key(br#"{"version":"talos.computer.executor/v1","operation":{"open_session":{}}}"#);
        assert!(first == second);
        assert!(first != other);
        let action = key(br#"{"application":"Todo","intent":"act"}"#);
        assert!(action == key(br#"{ "intent": "act", "application": "Todo" }"#));
        assert!(action != key(br#"{"application":"Todo","intent":"act_with_vision"}"#));
    }

    #[test]
    fn an_applied_checkpoint_only_resets_discovery() {
        for mode in ["discover", "search"] {
            let call = ToolCall {
                name: "history_search".into(),
                id: "call".into(),
                input: json!({"mode":mode}),
            };
            let key = Key::new(&call, None);
            let mut repeats = Repetition::default();
            for i in 0..20 {
                repeats.record(key.clone(), &i.to_string(), false);
            }
            repeats.checkpoint_applied();
            assert_eq!(repeats.preview(&key, "next").is_none(), mode == "discover");
        }
    }
}
