//! Structured transactional Session submissions (ADR-056 / TUI-044).

use serde::{Deserialize, Serialize};

use crate::message::ContentPart;

/// Maximum UTF-8 bytes accepted for one structured submission item.
pub const MAX_SUBMISSION_ITEM_BYTES: usize = 64 * 1024;
/// Maximum items retained in one interactive steering queue.
pub const MAX_STEERING_QUEUE_ITEMS: usize = 128;
/// Maximum UTF-8 text bytes retained in one interactive steering queue.
pub const MAX_STEERING_QUEUE_BYTES: usize = 1024 * 1024;
/// Maximum image attachments owned across running and pending work.
pub const MAX_STEERING_QUEUE_IMAGES: usize = 16;
/// Maximum declared image bytes owned across running and pending work.
pub const MAX_STEERING_QUEUE_IMAGE_BYTES: u64 = 100 * 1024 * 1024;
/// Maximum compatible items projected into one Actor Turn.
pub const MAX_SUBMISSION_BATCH_ITEMS: usize = 32;
/// Maximum UTF-8 text bytes projected into one Actor Turn.
pub const MAX_SUBMISSION_BATCH_BYTES: usize = 256 * 1024;
/// Maximum metadata bytes retained for one attachment.
pub const MAX_SUBMISSION_ATTACHMENT_METADATA_BYTES: usize = 16 * 1024;
/// Maximum metadata bytes retained across one structured submission.
pub const MAX_SUBMISSION_TOTAL_ATTACHMENT_METADATA_BYTES: usize = 64 * 1024;
/// Maximum image attachments accepted in one structured submission.
pub const MAX_SUBMISSION_IMAGE_COUNT: usize = 4;
/// Maximum declared bytes for one image attachment.
pub const MAX_SUBMISSION_IMAGE_BYTES: u64 = 20 * 1024 * 1024;
/// Maximum declared image bytes across one structured submission.
pub const MAX_SUBMISSION_TOTAL_IMAGE_BYTES: u64 = 50 * 1024 * 1024;
/// Maximum durable pending submissions retained for one Session.
pub const MAX_PENDING_SUBMISSIONS: usize = 128;
/// Maximum durable pending text bytes retained for one Session.
pub const MAX_PENDING_SUBMISSION_BYTES: usize = 1024 * 1024;

/// Origin of a structured Session submission.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SubmissionSource {
    /// Interactive user input accepted by a product bridge.
    User,
    /// A scheduled follow-up produced by the Session scheduler.
    Scheduler,
    /// A legacy or external caller using a compatibility operation.
    Compatibility,
}

/// Dispatch semantics fixed before an item enters the authoritative queue.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SubmissionKind {
    /// A normal model-visible user Turn.
    UserTurn,
    /// A request-preview diagnostic that must not call the Provider.
    PreviewRequest,
    /// Inject only at a boundary of the turn identified by its initial admission receipt.
    SelectedTurn(uuid::Uuid),
}

/// One recoverable input item inside a structured submission.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SubmissionItem {
    /// Opaque producer-assigned item identity.
    pub id: String,
    /// Monotonic producer-side FIFO order.
    pub enqueue_sequence: u64,
    /// Dispatch kind fixed before queue admission.
    pub kind: SubmissionKind,
    /// Original text up to the first image, or the entire text without images.
    pub text: String,
    /// Ordered images, each optionally followed by one nonempty text run.
    /// An image-only list retains the original append-after-text behavior.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attachments: Vec<ContentPart>,
}

impl SubmissionItem {
    /// Returns all user text in source order without any image labels.
    pub fn text_runs(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.text.as_str()).chain(self.attachments.iter().filter_map(|part| {
            match part {
                ContentPart::Text { text } => Some(text.as_str()),
                ContentPart::Image { .. } => None,
            }
        }))
    }

    /// Returns the original UTF-8 text size, including all continuations.
    #[must_use]
    pub fn text_bytes(&self) -> usize {
        self.text_runs()
            .fold(0usize, |total, text| total.saturating_add(text.len()))
    }
}

/// An immutable compatible queue prefix prepared for one Actor Turn.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StructuredSubmission {
    /// Stable identity shared by preparation, retries, receipt, and reconciliation.
    pub id: String,
    /// Source used by Actor arbitration.
    pub source: SubmissionSource,
    /// Runtime generation of the addressed logical Session.
    #[serde(default)]
    pub sender_generation: u64,
    /// Ordered, homogeneous, individually recoverable items.
    pub items: Vec<SubmissionItem>,
}

impl StructuredSubmission {
    /// Creates a new interactive turn bound to the receiving session generation.
    pub fn user_turn(sender_generation: u64, text: String, attachments: Vec<ContentPart>) -> Self {
        let id = uuid::Uuid::new_v4().to_string();
        Self {
            items: vec![SubmissionItem {
                id: format!("{id}-0"),
                enqueue_sequence: 0,
                kind: SubmissionKind::UserTurn,
                text,
                attachments,
            }],
            id,
            source: SubmissionSource::User,
            sender_generation,
        }
    }

    /// Returns aggregate UTF-8 text bytes using saturating accounting.
    #[must_use]
    pub fn total_text_bytes(&self) -> usize {
        self.items.iter().fold(0usize, |total, item| {
            total.saturating_add(item.text_bytes())
        })
    }

    /// Returns attachment count and declared bytes using saturating accounting.
    #[must_use]
    pub fn image_totals(&self) -> (usize, u64) {
        self.items.iter().flat_map(|item| &item.attachments).fold(
            (0usize, 0u64),
            |(count, bytes), part| match part {
                ContentPart::Image { byte_count, .. } => {
                    (count.saturating_add(1), bytes.saturating_add(*byte_count))
                }
                ContentPart::Text { .. } => (count, bytes),
            },
        )
    }

    /// Returns image metadata bytes or `None` for overflow or malformed continuations.
    #[must_use]
    pub fn attachment_metadata_bytes(&self) -> Option<usize> {
        self.items.iter().try_fold(0usize, |total, item| {
            item.attachments
                .iter()
                .enumerate()
                .try_fold(total, |total, (index, part)| match part {
                    ContentPart::Image { path, mime, .. } => total
                        .checked_add(path.as_os_str().to_string_lossy().len())?
                        .checked_add(mime.len())?
                        .checked_add(std::mem::size_of::<u64>())?
                        .checked_add(32),
                    ContentPart::Text { text }
                        if !text.is_empty()
                            && index > 0
                            && matches!(item.attachments[index - 1], ContentPart::Image { .. }) =>
                    {
                        Some(total)
                    }
                    ContentPart::Text { .. } => None,
                })
        })
    }

    /// Returns the common dispatch kind for a non-empty homogeneous batch.
    #[must_use]
    pub fn common_kind(&self) -> Option<SubmissionKind> {
        let first = self.items.first()?.kind;
        self.items
            .iter()
            .all(|item| item.kind == first)
            .then_some(first)
    }

    /// Target receipt shared by all items of a turn-scoped steering batch.
    pub fn selected_turn(&self) -> Option<uuid::Uuid> {
        match self.common_kind() {
            Some(SubmissionKind::SelectedTurn(id)) => Some(id),
            _ => None,
        }
    }

    /// Validates immutable identity, ordering, compatibility, and hard bounds.
    pub fn validate(&self) -> Result<(), SubmissionRejectionReason> {
        if self.id.is_empty()
            || self.items.is_empty()
            || self.items.len() > MAX_SUBMISSION_BATCH_ITEMS
            || self.common_kind().is_none()
        {
            return Err(SubmissionRejectionReason::InvalidStructure);
        }

        if self.selected_turn().is_some() && self.source != SubmissionSource::User {
            return Err(SubmissionRejectionReason::InvalidStructure);
        }
        let mut previous_sequence = None;
        let mut item_ids = std::collections::HashSet::with_capacity(self.items.len());
        for item in &self.items {
            if item.id.is_empty() {
                return Err(SubmissionRejectionReason::InvalidStructure);
            }
            if !item_ids.insert(item.id.as_str()) {
                return Err(SubmissionRejectionReason::Duplicate);
            }
            if item.text_bytes() > MAX_SUBMISSION_ITEM_BYTES {
                return Err(SubmissionRejectionReason::LimitExceeded);
            }
            if previous_sequence.is_some_and(|previous| item.enqueue_sequence <= previous) {
                return Err(SubmissionRejectionReason::InvalidStructure);
            }
            previous_sequence = Some(item.enqueue_sequence);
        }

        if self.total_text_bytes() > MAX_SUBMISSION_BATCH_BYTES {
            return Err(SubmissionRejectionReason::LimitExceeded);
        }
        if self.common_kind() == Some(SubmissionKind::PreviewRequest)
            && (self.items.len() != 1 || !self.items[0].attachments.is_empty())
        {
            return Err(SubmissionRejectionReason::InvalidStructure);
        }

        let (image_count, image_bytes) = self.image_totals();
        let metadata_bytes = self
            .attachment_metadata_bytes()
            .ok_or(SubmissionRejectionReason::InvalidStructure)?;
        let oversized_attachment =
            self.items
                .iter()
                .flat_map(|item| &item.attachments)
                .any(|part| match part {
                    ContentPart::Image {
                        path,
                        mime,
                        byte_count,
                        ..
                    } => {
                        let metadata = path
                            .as_os_str()
                            .to_string_lossy()
                            .len()
                            .saturating_add(mime.len())
                            .saturating_add(std::mem::size_of::<u64>())
                            .saturating_add(32);
                        *byte_count > MAX_SUBMISSION_IMAGE_BYTES
                            || metadata > MAX_SUBMISSION_ATTACHMENT_METADATA_BYTES
                    }
                    ContentPart::Text { .. } => false,
                });
        if image_count > MAX_SUBMISSION_IMAGE_COUNT
            || image_bytes > MAX_SUBMISSION_TOTAL_IMAGE_BYTES
            || metadata_bytes > MAX_SUBMISSION_TOTAL_ATTACHMENT_METADATA_BYTES
            || oversized_attachment
        {
            return Err(SubmissionRejectionReason::LimitExceeded);
        }

        Ok(())
    }
}

/// Durable state of an Actor-owned pending submission.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PendingSubmissionState {
    /// Accepted durably but not started.
    AcceptedPending,
    /// Correlated to an active model Turn.
    Running,
    /// Retained but automatic advancement is paused.
    PausedPending,
    /// The started Turn ended by explicit cancellation.
    TerminalCancelled,
    /// The started Turn ended with an error.
    TerminalError,
    /// Successful transcript commit completed.
    Committed,
}

/// Content-free reason a structured submission was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SubmissionRejectionReason {
    /// Durable pending storage is unavailable for this runtime.
    DurabilityUnavailable,
    /// The addressed Session is not current.
    WrongSession,
    /// The addressed Session generation is stale or unknown.
    WrongGeneration,
    /// The selected turn is not active on this runtime.
    TargetTurnUnavailable,
    /// The identity already exists with different immutable content.
    IdentityConflict,
    /// The exact identity was accepted already.
    Duplicate,
    /// The pending submission was explicitly cancelled before start.
    Cancelled,
    /// The submission is empty or mixes incompatible kinds.
    InvalidStructure,
    /// An item, batch, attachment, queue, or journal bound was exceeded.
    LimitExceeded,
    /// The complete Provider request would exceed its context budget.
    ContextBudgetExceeded,
    /// The Actor is shutting down or no longer accepts work.
    SessionClosed,
    /// Temporary host maintenance prevents admission; retry after it completes.
    SessionBusy,
}

/// Result of durable Actor acceptance or reconciliation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum SubmissionReceiptDisposition {
    /// The journal accepted this exact submission for the first time.
    AcceptedPending,
    /// The same immutable submission was accepted previously.
    AlreadyAccepted {
        /// Current durable state.
        state: PendingSubmissionState,
        /// Turn identity when the submission has started.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        turn_id: Option<String>,
    },
    /// The authoritative generation confirms no matching submission exists.
    NotAccepted,
    /// Admission failed before ownership transferred.
    Rejected {
        /// Bounded, content-free reason.
        reason: SubmissionRejectionReason,
    },
}

impl SubmissionReceiptDisposition {
    /// Returns true once the Actor has durably accepted this exact identity.
    #[must_use]
    pub fn has_durable_custody(&self) -> bool {
        matches!(self, Self::AcceptedPending | Self::AlreadyAccepted { .. })
    }
}

/// Canonical durable result delivered to a tracked structured submitter.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubmissionReceipt {
    /// Logical Session that produced the receipt.
    pub session_id: String,
    /// Runtime generation echoed from the submitted batch.
    pub session_generation: u64,
    /// Stable batch identity.
    pub submission_id: String,
    /// Exact frozen-prefix identity. Currently identical to `submission_id`.
    pub reservation_id: String,
    /// Durable receipt identity, empty only for rejection or `NotAccepted`.
    pub receipt_id: String,
    /// Source used by Actor arbitration.
    pub source: SubmissionSource,
    /// Number of original recoverable items.
    pub item_count: usize,
    /// Aggregate original UTF-8 text bytes.
    pub total_text_bytes: usize,
    /// Durable, content-free disposition.
    pub disposition: SubmissionReceiptDisposition,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn submission() -> StructuredSubmission {
        StructuredSubmission {
            id: "batch-1".into(),
            source: SubmissionSource::User,
            sender_generation: 1,
            items: vec![SubmissionItem {
                id: "item-1".into(),
                enqueue_sequence: 1,
                kind: SubmissionKind::UserTurn,
                text: "hello".into(),
                attachments: Vec::new(),
            }],
        }
    }

    #[test]
    fn valid_submission_preserves_item_boundaries() {
        let mut value = submission();
        value.items.push(SubmissionItem {
            id: "item-2".into(),
            enqueue_sequence: 2,
            kind: SubmissionKind::UserTurn,
            text: "world".into(),
            attachments: Vec::new(),
        });
        assert_eq!(value.validate(), Ok(()));
        let encoded = serde_json::to_string(&value).expect("operation should succeed");
        let decoded: StructuredSubmission =
            serde_json::from_str(&encoded).expect("operation should succeed");
        assert_eq!(decoded.items.len(), 2);
        assert_eq!(decoded.items[0].text, "hello");
        assert_eq!(decoded.items[1].text, "world");
    }

    #[test]
    fn duplicate_item_identity_fails_closed() {
        let mut value = submission();
        value.items.push(SubmissionItem {
            id: "item-1".into(),
            enqueue_sequence: 2,
            kind: SubmissionKind::UserTurn,
            text: "again".into(),
            attachments: Vec::new(),
        });
        assert_eq!(value.validate(), Err(SubmissionRejectionReason::Duplicate));
    }

    #[test]
    fn incompatible_kinds_and_regressive_sequence_fail_closed() {
        let mut value = submission();
        value.items.push(SubmissionItem {
            id: "item-2".into(),
            enqueue_sequence: 1,
            kind: SubmissionKind::PreviewRequest,
            text: "preview".into(),
            attachments: Vec::new(),
        });
        assert_eq!(
            value.validate(),
            Err(SubmissionRejectionReason::InvalidStructure)
        );
    }

    #[test]
    fn durable_custody_excludes_rejection_and_not_accepted() {
        assert!(SubmissionReceiptDisposition::AcceptedPending.has_durable_custody());
        assert!(
            SubmissionReceiptDisposition::AlreadyAccepted {
                state: PendingSubmissionState::Committed,
                turn_id: Some("turn-1".into()),
            }
            .has_durable_custody()
        );
        assert!(!SubmissionReceiptDisposition::NotAccepted.has_durable_custody());
        assert!(
            !SubmissionReceiptDisposition::Rejected {
                reason: SubmissionRejectionReason::LimitExceeded,
            }
            .has_durable_custody()
        );
    }

    fn image() -> ContentPart {
        ContentPart::Image {
            path: "shot.png".into(),
            mime: "image/png".into(),
            byte_count: 17,
            content_digest: crate::message::ContentDigest::default(),
        }
    }

    #[test]
    fn inline_images_count_all_text_and_reject_noncanonical_continuations() {
        let text = |s: &str| ContentPart::Text { text: s.into() };
        let mut batch = StructuredSubmission::user_turn(
            1,
            "看".into(),
            vec![image(), text("和"), image(), image(), text("。")],
        );
        assert_eq!(batch.validate(), Ok(()));
        assert_eq!(batch.total_text_bytes(), "看和。".len());
        assert_eq!(batch.image_totals(), (3, 51));
        batch.items[0].text = "a".repeat(MAX_SUBMISSION_ITEM_BYTES - "和。".len());
        assert!(batch.validate().is_ok());
        batch.items[0].text.push('!');
        assert_eq!(
            batch.validate(),
            Err(SubmissionRejectionReason::LimitExceeded)
        );
        for parts in [
            vec![text("alone")],
            vec![text("first"), image()],
            vec![image(), text("")],
            vec![image(), text("x"), text("y")],
        ] {
            let invalid = StructuredSubmission::user_turn(1, String::new(), parts);
            assert_eq!(
                invalid.validate(),
                Err(SubmissionRejectionReason::InvalidStructure)
            );
        }
    }
}
