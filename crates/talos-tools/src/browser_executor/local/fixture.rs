//! The private references never leave this module. Translate only complete
//! fixture outputs and require the same document identity on rediscovery.

use super::super::{
    BROWSER_EXECUTOR_V2, BrowserCommand, BrowserContext, BrowserElementRef, BrowserFailureCode,
    BrowserFrameEntry, BrowserFrameRef, BrowserOperation, BrowserOrigin, BrowserOutcome,
    BrowserOutput, BrowserReadiness, BrowserRole, BrowserSnapshotIdentity, BrowserSnapshotRef,
    BrowserTabEntry, BrowserTabRef,
};
use std::collections::HashSet;
use talos_plugin::archive::BrowserReply;

pub(super) const TOP: &str = "http://127.0.0.1:18080";
const CHILD: &str = "http://127.0.0.1:18081";

#[derive(serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct Response {
    domain: String,
    output: BrowserOutput,
}

struct Button {
    public: BrowserSnapshotIdentity,
    snapshot: BrowserSnapshotRef,
    element: BrowserElementRef,
}

struct Frame {
    public: BrowserFrameRef,
    private: BrowserFrameRef,
    button: Option<Button>,
    clicks: u8,
}

struct Tab {
    public: BrowserTabRef,
    private: BrowserTabRef,
    root: BrowserFrameRef,
    frames: Vec<Frame>,
}

impl Tab {
    fn frame(&self, tab: &BrowserTabRef, frame: &BrowserFrameRef) -> Option<&Frame> {
        if tab != &self.public {
            return None;
        }
        self.frames.iter().find(|f| f.public == *frame)
    }
}

pub(super) struct Fixture {
    schema: jsonschema::Validator,
    tab: Option<Tab>,
    // Retain retired identities too. At most 32 calls can mint references.
    seen: HashSet<String>,
}

impl Fixture {
    pub(super) fn new() -> Option<Self> {
        Some(Self {
            schema: jsonschema::validator_for(&schemars::schema_for!(Response).to_value()).ok()?,
            tab: None,
            seen: HashSet::new(),
        })
    }

    fn reserve(&mut self, value: &str) -> Option<()> {
        (value.len() == 32
            && value.as_bytes() != [b'0'; 32]
            && value
                .bytes()
                .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
            && self.seen.insert(value.to_owned()))
        .then_some(())
    }

    /// Also used before approval. Never forward host refs or select by index or origin.
    pub(super) fn command(&self, command: &BrowserCommand) -> Option<BrowserCommand> {
        use BrowserCommand::*;
        if matches!(command, TabList {}) {
            return Some(TabList {});
        }
        let tab = self.tab.as_ref()?;
        let private = tab.private.clone();
        Some(match command {
            FrameTree { tab_ref } if tab_ref == &tab.public => FrameTree { tab_ref: private },
            Snapshot { tab_ref, frame_ref } => Snapshot {
                tab_ref: private,
                frame_ref: tab.frame(tab_ref, frame_ref)?.private.clone(),
            },
            Read { tab_ref, frame_ref } => Read {
                tab_ref: private,
                frame_ref: tab.frame(tab_ref, frame_ref)?.private.clone(),
            },
            Click {
                tab_ref,
                frame_ref,
                snapshot_ref,
                element_ref,
            } => {
                let frame = tab.frame(tab_ref, frame_ref)?;
                let button = frame.button.as_ref()?;
                if button.public.snapshot != *snapshot_ref
                    || button.public.elements.first()? != element_ref
                {
                    return None;
                }
                Click {
                    tab_ref: private,
                    frame_ref: frame.private.clone(),
                    snapshot_ref: button.snapshot.clone(),
                    element_ref: button.element.clone(),
                }
            }
            _ => return None,
        })
    }

    // Any violation ends the entire session. Nothing partially projected is published.
    pub(super) fn project(
        &mut self,
        command: &BrowserCommand,
        reply: BrowserReply,
        context: &mut BrowserContext,
    ) -> Option<BrowserOutput> {
        self.command(command)?;
        let (raw, error) = match reply {
            BrowserReply::Result(text) => (text, false),
            BrowserReply::Error(text) => (text, true),
        };
        if !(1..=16 * 1024).contains(&raw.len()) {
            return None;
        }
        // Deserialize original bytes first to reject duplicate keys at every level.
        // The schema also rejects sequences accepted by Serde for named structs.
        let Response { domain, mut output } = serde_json::from_str(&raw).ok()?;
        if domain != BROWSER_EXECUTOR_V2 || !self.schema.is_valid(&serde_json::from_str(&raw).ok()?)
        {
            return None;
        }
        if let BrowserOutput::Failure {
            code,
            operation,
            outcome,
        } = &output
        {
            let expected = if *code == BrowserFailureCode::IndeterminateExecution {
                BrowserOutcome::Unknown
            } else {
                BrowserOutcome::NotExecuted
            };
            return (error && *operation == Some(command.operation()) && *outcome == expected)
                .then_some(output);
        }
        if error {
            return None;
        }
        match (command, &mut output) {
            (
                BrowserCommand::TabList {},
                BrowserOutput::Tabs {
                    entries,
                    truncated: false,
                },
            ) => {
                let [tab] = entries.as_mut_slice() else {
                    return None;
                };
                self.tabs(tab, context)?;
            }
            (
                BrowserCommand::FrameTree { .. },
                BrowserOutput::Frames {
                    entries,
                    truncated: false,
                },
            ) => {
                self.frames(entries, context)?;
            }
            (
                BrowserCommand::Snapshot { tab_ref, frame_ref },
                BrowserOutput::Snapshot {
                    snapshot_ref,
                    nodes,
                    truncated: false,
                },
            ) => {
                let [node] = nodes.as_mut_slice() else {
                    return None;
                };
                if node.role != BrowserRole::Button
                    || node.name != "Increment"
                    || node.parent_element_ref.is_some()
                    || !node.states.is_empty()
                {
                    return None;
                }
                self.reserve(&snapshot_ref.0)?;
                self.reserve(&node.element_ref.0)?;
                let public = context.replace_snapshot(tab_ref, frame_ref, 1).ok()?;
                self.selected(frame_ref)?.button = Some(Button {
                    snapshot: std::mem::replace(snapshot_ref, public.snapshot.clone()),
                    element: std::mem::replace(
                        &mut node.element_ref,
                        public.elements.first()?.clone(),
                    ),
                    public,
                });
            }
            (
                BrowserCommand::Click {
                    tab_ref, frame_ref, ..
                },
                BrowserOutput::Ack {
                    operation: BrowserOperation::Click,
                    ..
                },
            ) => {
                let frame = self.selected(frame_ref)?;
                frame.button.take()?;
                frame.clicks = frame.clicks.checked_add(1).filter(|n| *n <= 32)?;
                context.replace_snapshot(tab_ref, frame_ref, 0).ok()?;
            }
            (
                BrowserCommand::Read { frame_ref, .. },
                BrowserOutput::Read {
                    text,
                    truncated: false,
                },
            ) => {
                if *text != format!("Counter: {}", self.selected(frame_ref)?.clicks) {
                    return None;
                }
            }
            _ => return None,
        }
        Some(output)
    }

    fn selected(&mut self, frame: &BrowserFrameRef) -> Option<&mut Frame> {
        self.tab
            .as_mut()?
            .frames
            .iter_mut()
            .find(|f| &f.public == frame)
    }

    fn tabs(&mut self, entry: &mut BrowserTabEntry, context: &mut BrowserContext) -> Option<()> {
        if entry.origin != TOP {
            return None;
        }
        if self.tab.is_none() {
            self.reserve(&entry.tab_ref.0)?;
            let public = context.insert_tab().ok()?;
            // The root is needed to authorize frame discovery but remains private until then.
            let root = context
                .insert_frame(
                    &public,
                    None,
                    Some(BrowserOrigin::from_effective_url(TOP).ok()?),
                    true,
                )
                .ok()?;
            self.tab = Some(Tab {
                public,
                private: entry.tab_ref.clone(),
                root,
                frames: vec![],
            });
        }
        let tab = self.tab.as_ref()?;
        if entry.tab_ref != tab.private {
            return None;
        }
        entry.tab_ref = tab.public.clone();
        Some(())
    }

    fn frames(
        &mut self,
        entries: &mut [BrowserFrameEntry],
        context: &mut BrowserContext,
    ) -> Option<()> {
        let [root, same, other] = &*entries else {
            return None;
        };
        if root.parent_frame_ref.is_some()
            || root.origin != TOP
            || same.origin != TOP
            || other.origin != CHILD
            || [same, other]
                .iter()
                .any(|e| e.parent_frame_ref.as_ref() != Some(&root.frame_ref))
            || entries
                .iter()
                .any(|e| e.readiness != BrowserReadiness::Ready)
        {
            return None;
        }
        if self.tab.as_ref()?.frames.is_empty() {
            for entry in entries.iter() {
                self.reserve(&entry.frame_ref.0)?;
            }
            let tab = self.tab.as_mut()?;
            for entry in entries.iter() {
                let public = if entry.parent_frame_ref.is_none() {
                    tab.root.clone()
                } else {
                    let origin = BrowserOrigin::from_effective_url(&entry.origin).ok()?;
                    context
                        .insert_frame(&tab.public, Some(&tab.root), Some(origin), true)
                        .ok()?
                };
                tab.frames.push(Frame {
                    public,
                    private: entry.frame_ref.clone(),
                    button: None,
                    clicks: 0,
                });
            }
        }
        let tab = self.tab.as_ref()?;
        for (entry, frame) in entries.iter_mut().zip(&tab.frames) {
            if entry.frame_ref != frame.private {
                return None;
            }
            entry.frame_ref = frame.public.clone();
            entry.parent_frame_ref = entry.parent_frame_ref.as_ref().map(|_| tab.root.clone());
        }
        Some(())
    }
}

#[cfg(test)]
mod tests;
