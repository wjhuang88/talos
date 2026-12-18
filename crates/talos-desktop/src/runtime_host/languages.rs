//! One private decision per SDK preview, on the live host's Tokio executor.
use super::{DurableBinding, RuntimeOutput};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};
use talos_runtime::managed_languages::{
    ApprovedLanguage, CancellationToken, Language, LanguageStatus, preview,
};
use tokio::sync::{mpsc, oneshot};
use uuid::Uuid;

const REVIEW_TIMEOUT: Duration = Duration::from_secs(300);

/// Only the local UI receives this event. Never project it into the transcript.
#[derive(Clone, PartialEq, Eq)]
pub(crate) enum Update {
    Review(Arc<Review>),
    Selected(Vec<LanguageStatus>),
    Rejected,
}

impl std::fmt::Debug for Update {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("[private]")
    }
}

pub(crate) struct Review {
    pub id: Uuid,
    pub language: Language,
    pub evidence: Evidence,
    reply: oneshot::Sender<()>,
}

/// Localized labels and the original evidence always use the same SDK preview.
pub(crate) struct Evidence {
    pub version: String,
    pub expiry: String,
    pub fingerprint: String,
    pub details: String,
}

fn display_json(value: &serde_json::Value) -> Option<String> {
    use std::fmt::Write;
    let raw = serde_json::to_string_pretty(value).ok()?;
    let mut text = String::new();
    for ch in raw.chars() {
        // Escape invisible controls in paths, IDs or publisher-provided text.
        if ch != '\n' && (ch.is_control() || ch.escape_debug().len() > 1 && !ch.is_ascii()) {
            for unit in ch.encode_utf16(&mut [0; 2]) {
                write!(&mut text, "\\u{unit:04x}").ok()?;
            }
        } else {
            text.push(ch);
        }
    }
    (text.len() <= 64 * 1024).then_some(text)
}

impl PartialEq for Review {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}
impl Eq for Review {}

impl Review {
    pub(crate) fn channel(language: Language, evidence: Evidence) -> (Self, oneshot::Receiver<()>) {
        let (reply, decision) = oneshot::channel();
        (
            Self {
                id: Uuid::new_v4(),
                language,
                evidence,
                reply,
            },
            decision,
        )
    }

    /// The channel belongs to this exact preview. Dropping it declines.
    pub fn approve(self) -> bool {
        self.reply.send(()).is_ok()
    }
}

pub(super) struct Batch {
    pub store: PathBuf,
    pub approvals: Vec<ApprovedLanguage>,
}

pub(crate) fn store() -> Option<PathBuf> {
    dirs::home_dir()
        .filter(|dir| dir.is_absolute())
        .map(|dir| dir.join(".talos").join("bundles"))
}

async fn request(
    outputs: &mpsc::Sender<RuntimeOutput>,
    language: Language,
    evidence: Evidence,
) -> Option<()> {
    let (review, decision) = Review::channel(language, evidence);
    let deadline = tokio::time::Instant::now() + REVIEW_TIMEOUT;
    tokio::time::timeout_at(deadline, async {
        outputs
            .send(RuntimeOutput::Language(Update::Review(Arc::new(review))))
            .await
            .ok()?;
        decision.await.ok()?;
        (tokio::time::Instant::now() < deadline).then_some(())
    })
    .await
    .ok()?
}

pub(super) async fn review(
    choices: Vec<Language>,
    workspace: &Path,
    identity: Option<&DurableBinding>,
    outputs: &mpsc::Sender<RuntimeOutput>,
) -> Option<Batch> {
    let store = store()?;
    let task = &identity?.external_id;
    if !workspace.is_absolute()
        || !matches!(choices.as_slice(), [_] | [_, _])
        || choices.len() == 2 && choices[0] == choices[1]
    {
        return None;
    }
    let mut approvals = Vec::new();
    for language in choices {
        let pending = preview(store.clone(), language, CancellationToken::new())
            .await
            .ok()?;
        let details = display_json(&serde_json::json!({
            "application": "Talos Desktop",
            "workspace": workspace.to_str()?,
            "task": task,
            "approval_sha256": pending.digest(),
            "preview": pending.details(),
        }))?;
        let fields = pending.details();
        let evidence = Evidence {
            version: fields["version"].as_str()?.to_owned(),
            expiry: fields["earliest_expiry"].as_str()?.to_owned(),
            fingerprint: fields["initial_root_sha256"].as_str()?.to_owned(),
            details,
        };
        request(outputs, language, evidence).await?;
        approvals.push(pending.approve());
    }
    Some(Batch { store, approvals })
}

pub(super) fn reject(outputs: &mpsc::Sender<RuntimeOutput>) -> RuntimeOutput {
    // The task has not started. This is a recoverable admission failure,
    // distinct from an unconfirmed shutdown of a running task.
    let _ = outputs.try_send(RuntimeOutput::Language(Update::Rejected));
    RuntimeOutput::Stopped
}

#[cfg(test)]
mod tests {
    use super::*;

    fn evidence() -> Evidence {
        Evidence {
            version: "0.3.0".into(),
            expiry: "private-expiry".into(),
            fingerprint: "private-initial-pin".into(),
            details: "private-preview".into(),
        }
    }

    #[test]
    fn control_characters_are_visible_and_the_original_evidence_round_trips() {
        let data =
            serde_json::json!({"workspace": "src/中文\u{202e}\n\u{007f}test", "task": "\"\\✓"});
        let text = display_json(&data).expect("bounded");
        assert!(!text.contains('\u{202e}') && text.contains("\\u202e"));
        assert!(text.contains("中文"));
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&text).expect("JSON"),
            data
        );
        assert!(display_json(&serde_json::Value::String("x".repeat(65536))).is_none());
    }

    #[tokio::test(start_paused = true)]
    async fn timed_out_review_cannot_approve_a_later_package() {
        let (tx, mut rx) = mpsc::channel(1);
        let start = |lang| {
            let tx = tx.clone();
            tokio::spawn(async move { request(&tx, lang, evidence()).await })
        };
        let first = start(Language::Rust);
        let event = rx.recv().await.expect("review");
        assert_eq!(format!("{event:?}"), "Language([private])");
        let RuntimeOutput::Language(Update::Review(old)) = event else {
            panic!("missing first review");
        };
        tokio::time::advance(REVIEW_TIMEOUT).await;
        assert!(first.await.expect("no panic").is_none());
        let second = start(Language::Python);
        let Some(RuntimeOutput::Language(Update::Review(current))) = rx.recv().await else {
            panic!("missing second review");
        };
        assert_ne!(old.id, current.id);
        assert!(!Arc::into_inner(old).expect("one recipient").approve());
        assert!(!second.is_finished());
        assert!(Arc::into_inner(current).expect("one recipient").approve());
        assert_eq!(second.await.expect("no panic"), Some(()));
    }

    #[tokio::test]
    async fn closed_surface_and_lost_request_both_decline() {
        let (tx, mut rx) = mpsc::channel(1);
        let (result, ()) = tokio::join!(request(&tx, Language::Rust, evidence()), async {
            drop(rx.recv().await.expect("review"));
        });
        assert!(result.is_none());
        drop(rx);
        assert!(request(&tx, Language::Python, evidence()).await.is_none());
    }
}
