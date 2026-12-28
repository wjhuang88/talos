//! Select authenticated source positions on the raw observed request. Only
//! automatic and manual folds can extend past the discovery prefix.
use talos_core::message::Message;
use tokio::time::Instant;

use crate::Agent;
use crate::checkpoint_request::{CHECKPOINT_HEADER, eligible_prefix_end};
use crate::compaction::{CompactionError, HistorySource};
use crate::request_plan::{ProviderRequestPlan, removable_tool_exchanges};
use crate::token::TokenEstimator;

pub(super) struct Coverage {
    pub indices: Vec<usize>,
    /// The remaining indices are complete tool batches inside the recent window.
    pub prefix_len: usize,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Skip {
    SourceUnavailable,
    NoEligibleRange,
    RequiredContentTooLarge,
    RetrySuppressed,
}

impl From<Skip> for CompactionError {
    fn from(reason: Skip) -> Self {
        Self::CompactionFailed(
            match reason {
                Skip::SourceUnavailable => "checkpoint source binding changed",
                Skip::RetrySuppressed => "checkpoint retry suppressed",
                Skip::NoEligibleRange => "no eligible checkpoint range",
                Skip::RequiredContentTooLarge => {
                    "fixed request overhead or required content exceeds capacity"
                }
            }
            .into(),
        )
    }
}

impl Coverage {
    pub fn extends(&self, previous: &[usize]) -> bool {
        self.indices.len() > previous.len()
            && previous
                .iter()
                .all(|i| self.indices.binary_search(i).is_ok())
    }
}

impl Agent {
    pub(super) async fn prepare_checkpoint_attempt(
        &self,
        plan: &ProviderRequestPlan,
        source: Option<&HistorySource>,
        limit: u32,
        previous: &[usize],
        deadline: Instant,
    ) -> Result<(Coverage, crate::checkpoint_attempts::AttemptGuard<'_>), Skip> {
        let source = source.ok_or(Skip::SourceUnavailable)?;
        let coverage = self
            .checkpoint_coverage(plan, Some(source), limit, previous, None, deadline)
            .await?;
        if !coverage.extends(previous) {
            return Err(Skip::NoEligibleRange);
        }
        let attempt = self
            .begin_checkpoint_attempt(plan, limit, Some(source), deadline)
            .await?;
        Ok((coverage, attempt))
    }

    pub(super) async fn checkpoint_coverage(
        &self,
        plan: &ProviderRequestPlan,
        source: Option<&HistorySource>,
        limit: u32,
        previous: &[usize],
        submitted_end: Option<usize>,
        deadline: Instant,
    ) -> Result<Coverage, Skip> {
        let messages = &plan.messages;
        let mut split = source.map_or_else(
            || eligible_prefix_end(messages).unwrap_or(0),
            |source| source.checkpoint_prefix_end(messages),
        );
        if let Some(end) = submitted_end {
            split = split.min(end);
        }
        let mut indices = Vec::new();
        let mut remaining = Self::request_input_tokens(messages, &plan.tool_definitions);
        let estimate = |tokens| {
            self.with_request_reserves(tokens)
                .saturating_add(plan.ephemeral_image_tokens)
        };
        let estimator = TokenEstimator::new();
        for (index, message) in messages[..split].iter().enumerate() {
            tokio::task::consume_budget().await;
            if Instant::now() >= deadline {
                return Err(Skip::SourceUnavailable);
            }
            if matches!(message, Message::System { .. }) {
                continue;
            }
            if let Some(source) = source
                && source
                    .resolve(source.generation(), source.revision(), index, message)
                    .is_none()
            {
                if matches!(message, Message::Context { .. }) && !source.has_entry(index) {
                    continue;
                }
                return Err(Skip::SourceUnavailable);
            }
            remaining = remaining.saturating_sub(estimator.estimate(std::slice::from_ref(message)));
            indices.push(index);
        }
        let prefix_len = indices.len();
        // Keep the ten-turn window when its prefix already gives sufficient
        // headroom. Otherwise fold oldest eligible batches first, aiming for
        // the advisory threshold even with a full-sized rendered checkpoint.
        let target = limit / 5 * 4;
        let reserve = 4096.min(limit / 10) + TokenEstimator::estimate_text(CHECKPOINT_HEADER);
        if submitted_end.is_none()
            && let Some(source) = source
            && let Some(task) = messages[split..]
                .iter()
                .position(|m| matches!(m, Message::User { .. } | Message::Multimodal { .. }))
                .map(|i| i + split)
        {
            // The verified view may span disjoint parts of several turns.
            // Charge its savings exactly once, before applying a stop threshold.
            let retained = &previous[previous.partition_point(|&i| i < split)..];
            for &index in retained {
                tokio::task::consume_budget().await;
                if Instant::now() >= deadline {
                    return Err(Skip::SourceUnavailable);
                }
                remaining = remaining
                    .saturating_sub(estimator.estimate(std::slice::from_ref(&messages[index])));
                indices.push(index);
            }
            // Extend the current loop first. Keep earlier short turns intact
            // when the historical prefix leaves enough room for dispatch.
            let after_reply = messages
                .iter()
                .rposition(
                    |m| matches!(m, Message::Assistant { tool_calls, .. } if tool_calls.is_empty()),
                )
                .map_or(0, |i| i + 1);
            let start = if prefix_len == 0 {
                task + 1
            } else {
                after_reply.max(task + 1)
            };
            let batches = removable_tool_exchanges(messages)
                .filter(|r| r.start >= start)
                .chain(
                    removable_tool_exchanges(messages)
                        .filter(|r| r.start > task && r.start < start),
                );
            for range in batches {
                tokio::task::consume_budget().await;
                if Instant::now() >= deadline {
                    return Err(Skip::SourceUnavailable);
                }
                let threshold = if range.start < start { limit } else { target };
                if estimate(remaining.saturating_add(reserve)) <= threshold {
                    break;
                }
                if retained.binary_search(&range.start).is_ok() {
                    continue;
                }
                if range.clone().any(|index| {
                    source
                        .resolve(
                            source.generation(),
                            source.revision(),
                            index,
                            &messages[index],
                        )
                        .is_none()
                }) {
                    return Err(Skip::SourceUnavailable);
                }
                remaining = remaining.saturating_sub(estimator.estimate(&messages[range.clone()]));
                indices.extend(range);
            }
            indices[prefix_len..].sort_unstable();
        }
        if Instant::now() >= deadline {
            return Err(Skip::SourceUnavailable);
        }
        if estimate(remaining) > limit {
            return Err(Skip::RequiredContentTooLarge);
        }
        if indices.is_empty() {
            return Err(Skip::NoEligibleRange);
        }
        Ok(Coverage {
            indices,
            prefix_len,
        })
    }
}
