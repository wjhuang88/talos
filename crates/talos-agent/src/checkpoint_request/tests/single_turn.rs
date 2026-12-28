//! Regression cases at the observed request boundary. No provider or archive I/O
//! is needed to synthesize a live binding.
use super::*;
use crate::checkpoint_manual::ManualCheckpointResult;
use crate::checkpoint_progress::CheckpointObserver;
use crate::compaction::HistorySource;
use talos_core::message::{AssistantReasoning, MessageToolResult, ReasoningBlock, ToolCall};
use talos_core::session::{
    AutomaticCompactFailure as Failure, AutomaticCompactSkipReason as Reason,
    AutomaticCompactState as State, CompactOutcome, SessionEvent,
};
use tokio::time::Instant;

fn fixture(fail_after: Option<usize>) -> (Agent, Arc<SummaryProvider>) {
    let provider = Arc::new(SummaryProvider {
        requests: Mutex::new(vec![]),
        invalid: false,
        fail_after,
    });
    let mut agent = Agent::new(provider.clone(), ToolRegistry::new());
    agent.set_request_budget_spec(crate::RequestBudgetSpec::new(1));
    (agent, provider)
}

fn batch(id: usize, size: usize) -> Vec<Message> {
    let calls: Vec<_> = (0..2)
        .map(|parallel| ToolCall {
            id: format!("call-{id}-{parallel}"),
            name: "read".into(),
            input: serde_json::json!({"path":"HIDDEN_ARGUMENT"}),
        })
        .collect();
    let mut group = vec![Message::Assistant {
        content: format!("step {id}"),
        tool_calls: calls.clone(),
        reasoning: None,
    }];
    group.extend(calls.into_iter().rev().map(|call| Message::Tool {
        result: MessageToolResult {
            tool_use_id: call.id,
            content: format!("UNVERIFIED_RESULT {}", "x".repeat(size)),
            is_error: false,
        },
    }));
    group
}

fn task(batches: usize) -> Vec<Message> {
    let mut raw = vec![
        Message::System {
            content: "stable instructions".into(),
            cache_markers: vec![],
        },
        Message::User {
            content: "original task".into(),
        },
    ];
    for i in 0..batches {
        raw.extend(batch(i, 2000));
    }
    raw
}

async fn live(messages: &[Message]) -> HistorySource {
    let mut source = HistorySource::bind(7, 0, &[], vec![]).expect("empty history");
    assert!(source.bind_continuation(messages, 1).await);
    source
}

fn plan(agent: &Agent, messages: &[Message]) -> ProviderRequestPlan {
    ProviderRequestPlan {
        messages: messages.to_vec(),
        estimated_tokens: agent.estimate_provider_request_tokens(messages, &[]),
        tool_definitions: vec![],
        ephemeral_image_tokens: 0,
        snapshot_id: uuid::Uuid::new_v4(),
        omitted_origins: Vec::new(),
        origins: Vec::new(),
        checkpoint_covered_messages: 0,
        omitted_messages: 0,
        omitted_tool_exchanges: 0,
        tool_protocol: ToolProtocol::Native,
    }
}

fn observer() -> (
    CheckpointObserver,
    tokio::sync::mpsc::UnboundedReceiver<SessionEvent>,
) {
    let (sender, events) = tokio::sync::mpsc::unbounded_channel();
    (
        CheckpointObserver {
            sender,
            session_id: "fixture".into(),
            generation: 7,
            admission: None,
            post_turn_pressure: Default::default(),
        },
        events,
    )
}

#[tokio::test]
async fn manual_single_turn_reuses_verified_batches_and_rejects_stale_sources() {
    let (agent, provider) = fixture(None);
    let raw = task(25);
    let source = live(&raw).await;
    let mut initial = plan(&agent, &raw);
    let before = initial.estimated_tokens;
    let limit = before * 100 / 96;
    let private = PrivateTokens::default();
    let deadline = Instant::now() + Duration::from_secs(20);
    let ManualCheckpointResult::Candidate {
        projection, after, ..
    } = agent
        .prepare_manual_checkpoint(&mut initial, limit, &private, &source, deadline)
        .await
    else {
        panic!("manual checkpoint")
    };
    assert!(after < before && after < limit * 80 / 100);
    assert_eq!(projection.prefix_len, 0);
    assert!(projection.covered.starts_with(&[2, 3, 4]));
    assert!(!source.is_history_prefix(&projection.covered));
    assert!(initial.messages.starts_with(&raw[..2]));
    assert!(initial.messages.ends_with(&raw[raw.len() - 3..]));
    assert!(
        agent
            .checkpoint_projection_state
            .lock()
            .expect("cache")
            .is_none()
    );
    agent
        .install_checkpoint_projection(*projection, deadline)
        .expect("commit");
    let mut unchanged = plan(&agent, &raw);
    assert!(
        matches!(agent.prepare_manual_checkpoint(&mut unchanged,limit,&private,&source,deadline).await,
        ManualCheckpointResult::Outcome(CompactOutcome::NotEligible {before}) if before == after)
    );
    let saved = agent
        .checkpoint_projection_state
        .lock()
        .expect("cache")
        .clone()
        .expect("projection");
    let mut added = private.clone();
    added.extend(["new unrelated handle".into()]);
    let reused = agent
        .seal_observed_request_plan(unchanged, Some(limit), &added, Some(&source), None)
        .await
        .expect("reuse");
    assert_eq!(reused.messages, initial.messages);
    assert_eq!(provider.requests.lock().expect("captures").len(), 1);
    for case in [
        "source",
        "task",
        "context",
        "orphan",
        "private",
        "newest",
        "generation",
    ] {
        *agent.checkpoint_projection_state.lock().expect("cache") = Some(saved.clone());
        let mut changed = raw.clone();
        let mut tokens = private.clone();
        match case {
            "source" => changed[4] = batch(0, 5000).remove(2),
            "context" => {
                changed[1] = Message::Context {
                    content: "replacement".into(),
                }
            }
            "orphan" => {
                changed.insert(saved.covered.last().expect("batch end") + 1, raw[4].clone())
            }
            "task" => {
                changed[1] = Message::User {
                    content: "different task".into(),
                }
            }
            "private" => tokens.extend(["original goal".into()]),
            "newest" => changed.truncate(saved.covered.last().expect("batch end") + 1),
            _ => {}
        }
        let mut current =
            HistorySource::bind(if case == "generation" { 8 } else { 7 }, 0, &[], vec![])
                .expect("source");
        assert!(current.bind_continuation(&changed, 1).await);
        assert!(
            agent
                .verified_checkpoint_view(&plan(&agent, &changed), &current, limit, &tokens)
                .await
                .is_none(),
            "{case}"
        );
    }
}

#[tokio::test]
async fn image_pressure_keeps_steering_parallel_pairs_protected_replay_and_pending_calls() {
    let (mut agent, provider) = fixture(None);
    agent.set_image_input_supported(true);
    let mut raw = task(1);
    let mut protected = batch(1, 500);
    if let Message::Assistant { reasoning, .. } = &mut protected[0] {
        *reasoning = Some(AssistantReasoning {
            provider: "fixture".into(),
            model: "fixture".into(),
            blocks: vec![ReasoningBlock::Plain {
                text: "PRIVATE_REASONING".into(),
            }],
        });
    }
    raw.extend(protected.clone());
    for i in 2..=25 {
        if i % 2 == 0 {
            raw.push(Message::User {
                content: format!("steering constraint {i}"),
            });
        }
        raw.extend(batch(i, 2000));
    }
    raw.push(batch(26, 10).remove(0));
    let source = live(&raw).await;
    let mut request = plan(&agent, &raw);
    let limit = request.estimated_tokens * 100 / 90;
    let mut image = b"\x89PNG\r\n\x1a\nPRIVATE_IMAGE".to_vec();
    image.resize(40_000, b'x');
    let images = [talos_core::provider::EphemeralImage::png(
        image,
        std::time::Instant::now() + Duration::from_secs(60),
    )
    .expect("carrier")];
    agent
        .reserve_ephemeral_images(&mut request, &images)
        .expect("reserve");
    assert!(request.estimated_tokens > limit);
    let private = PrivateTokens::default();
    let mut sealed = agent
        .seal_observed_request_plan(request, Some(limit), &private, Some(&source), None)
        .await
        .expect("recover");
    assert!(sealed.messages.starts_with(&raw[..2]));
    assert!(sealed.messages.ends_with(&raw[raw.len() - 4..]));
    assert!(sealed.messages.windows(3).any(|group| group == protected));
    for user in raw.iter().filter(|m| matches!(m, Message::User { .. })) {
        assert!(sealed.messages.contains(user));
    }
    let count = crate::request_plan::complete_tool_exchanges(&sealed.messages).count();
    assert_eq!(count * 3 + sealed.checkpoint_covered_messages, 26 * 3);
    assert_eq!(sealed.omitted_tool_exchanges, 0);
    let estimate = sealed.estimated_tokens;
    assert!(estimate <= limit);
    agent
        .admit_ephemeral_images(&mut sealed, &images, Some(limit))
        .expect("final check");
    assert_eq!(estimate, sealed.estimated_tokens);
    assert_eq!(
        images
            .into_iter()
            .next()
            .expect("image")
            .into_live_png()
            .expect("live")
            .0
            .len(),
        40_000
    );
    let captured = provider.requests.lock().expect("requests");
    assert!(!captured.is_empty());
    for call in captured.iter() {
        assert!(agent.estimate_provider_request_tokens(call, &[]) <= limit);
        let Message::User { content } = &call[0] else {
            panic!("summary prompt")
        };
        for excluded in [
            "original task",
            "steering constraint",
            "HIDDEN_ARGUMENT",
            "PRIVATE_IMAGE",
            "PRIVATE_REASONING",
            "UNVERIFIED_RESULT",
            "call-25-",
            "call-26-",
        ] {
            assert!(!content.contains(excluded), "{excluded}");
        }
        let sources: Vec<serde_json::Value> =
            serde_json::from_str(content.split_once("\nSources: ").expect("sources").1)
                .expect("JSON");
        assert!(sources.len().is_multiple_of(3));
        for group in sources.chunks_exact(3) {
            let batch: Vec<Message> = group
                .iter()
                .map(|s| serde_json::from_value(s["message"].clone()).expect("message"))
                .collect();
            assert_eq!(
                crate::request_plan::complete_tool_exchanges(&batch).next(),
                Some(0..3)
            );
        }
    }
}

#[tokio::test]
async fn growing_loop_extends_the_prior_even_when_older_batches_would_fit() {
    let (agent, _) = fixture(None);
    let mut raw = Vec::new();
    for i in 0..12 {
        raw.push(Message::User {
            content: if i < 3 {
                "p".repeat(5_500)
            } else {
                format!("old {i}")
            },
        });
        if i >= 3 {
            raw.extend(batch(i, 2000));
        }
        raw.push(Message::Assistant {
            content: "done".into(),
            tool_calls: vec![],
            reasoning: None,
        });
    }
    let mut source = HistorySource::bind(
        7,
        raw.len() as u64,
        &raw,
        (0..raw.len()).map(|i| i.to_string()).collect(),
    )
    .expect("prefix");
    let start = raw.len();
    raw.push(Message::User {
        content: "current task".into(),
    });
    raw.extend((12..22).flat_map(|i| batch(i, 2000)));
    let limit = plan(&agent, &raw).estimated_tokens * 100 / 96;
    let mut covered = Vec::new();
    for step in 0..2 {
        if step == 1 {
            raw.extend((22..30).flat_map(|i| batch(i, 2000)));
        }
        assert!(source.bind_continuation(&raw, start).await);
        let sealed = agent
            .seal_observed_request_plan(
                plan(&agent, &raw),
                Some(limit),
                &PrivateTokens::default(),
                Some(&source),
                None,
            )
            .await
            .expect("recovered request");
        assert_eq!(sealed.omitted_tool_exchanges, 0);
        let cache = agent.checkpoint_projection_state.lock().expect("cache");
        let projection = cache.as_ref().expect("installed");
        assert_eq!(projection.prefix_len, 6);
        assert!(projection.covered.len() > covered.len());
        assert!(projection.covered[projection.prefix_len] > start);
        assert!(projection.covered.starts_with(&covered));
        covered.clone_from(&projection.covered);
    }
}

#[tokio::test]
async fn sparse_extension_keeps_both_old_and_current_batches_after_a_large_jump() {
    let (agent, _) = fixture(None);
    let limit = 36_500;
    let mut raw = vec![];
    for turn in 0..10 {
        raw.push(Message::User {
            content: if turn == 0 { "start" } else { "old" }.into(),
        });
        if turn > 0 {
            raw.extend(((turn - 1) * 40..turn * 40).flat_map(|i| batch(i, 76)));
        }
        raw.push(Message::Assistant {
            content: "done".into(),
            tool_calls: vec![],
            reasoning: None,
        });
    }
    let start = raw.len();
    let deadline = Instant::now() + Duration::from_secs(30);
    let mut source = HistorySource::bind_content_until(7, start as u64, &raw, deadline)
        .await
        .expect("old history");
    raw.push(Message::User {
        content: "current task".into(),
    });
    raw.extend(batch(360, 1800));
    raw.extend(batch(361, 1800));
    let private = PrivateTokens::default();
    let mut previous = Vec::new();
    for round in 0..2 {
        if round == 1 {
            raw.extend(batch(362, 20_000));
        }
        assert!(source.bind_continuation(&raw, start).await);
        if round == 1 {
            let mut manual = plan(&agent, &raw);
            let ManualCheckpointResult::Candidate {
                projection,
                before,
                after,
                ..
            } = agent
                .prepare_manual_checkpoint(&mut manual, limit, &private, &source, deadline)
                .await
            else {
                panic!("manual extension")
            };
            assert!(before > limit && after <= limit);
            assert!(projection.covered.len() > previous.len());
            assert!(previous.iter().all(|i| projection.covered.contains(i)));
        }
        let sealed = agent
            .seal_observed_request_plan(
                plan(&agent, &raw),
                Some(limit),
                &private,
                Some(&source),
                None,
            )
            .await
            .expect("both folds must fit");
        assert_eq!(sealed.omitted_tool_exchanges, 0);
        assert!(sealed.estimated_tokens <= limit);
        assert!(sealed.messages.ends_with(&raw[raw.len() - 3..]));
        let cache = agent.checkpoint_projection_state.lock().expect("cache");
        let projection = cache.as_ref().expect("installed");
        assert!(projection.covered[projection.prefix_len] < start);
        assert!(projection.covered.contains(&(start + 1)));
        assert!(projection.covered.windows(2).all(|pair| pair[0] < pair[1]));
        assert!(projection.covered.len() > previous.len());
        assert!(previous.iter().all(|i| projection.covered.contains(i)));
        previous.clone_from(&projection.covered);
    }
}

#[tokio::test]
async fn invalid_replacement_preserves_prior_and_limits_retries_and_omissions() {
    let (agent, provider) = fixture(Some(1));
    let private = PrivateTokens::default();
    let mut raw = task(25);
    let source = live(&raw).await;
    let limit = plan(&agent, &raw).estimated_tokens;
    let first = agent
        .seal_observed_request_plan(
            plan(&agent, &raw),
            Some(limit),
            &private,
            Some(&source),
            None,
        )
        .await
        .expect("first");
    assert!(first.checkpoint_covered_messages > 0);
    let (observer, mut events) = observer();
    for i in 25..36 {
        raw.extend(batch(i, 2000));
    }
    for _ in 0..4 {
        let source = live(&raw).await;
        let recovered = agent
            .seal_observed_request_plan(
                plan(&agent, &raw),
                Some(limit),
                &private,
                Some(&source),
                Some(&observer),
            )
            .await
            .expect("fallback");
        assert_eq!(
            recovered.checkpoint_covered_messages,
            first.checkpoint_covered_messages
        );
        assert!(recovered.messages.starts_with(&first.messages[..3]));
        assert!(recovered.estimated_tokens <= limit);
        assert!((1..=64).contains(&recovered.omitted_tool_exchanges));
        assert!(recovered.messages.contains(raw.last().expect("latest")));
    }
    assert_eq!(provider.requests.lock().expect("requests").len(), 2);
    assert!(matches!(
        events.try_recv(),
        Ok(SessionEvent::AutomaticCompactStatus {
            state: State::Started { .. },
            ..
        })
    ));
    assert!(matches!(
        events.try_recv(),
        Ok(SessionEvent::AutomaticCompactStatus {
            state: State::Failed {
                reason: Failure::Preparation,
                ..
            },
            ..
        })
    ));
    assert!(matches!(
        events.try_recv(),
        Ok(SessionEvent::AutomaticCompactSkipped {
            reason: Reason::RetrySuppressed,
            ..
        })
    ));
    assert!(events.try_recv().is_err());
    assert_eq!(
        agent
            .checkpoint_projection_state
            .lock()
            .expect("cache")
            .as_ref()
            .expect("prior")
            .sequence,
        1
    );
}

#[tokio::test]
async fn no_range_unavailable_source_and_required_content_have_distinct_bounded_feedback() {
    let (agent, provider) = fixture(None);
    let (observer, mut events) = observer();
    let private = PrivateTokens::default();
    let mut raw = task(1);
    let limit = plan(&agent, &raw).estimated_tokens;
    let source = live(&raw).await;
    for binding in [Some(&source), Some(&source), None, None] {
        let admitted = agent
            .seal_observed_request_plan(
                plan(&agent, &raw),
                Some(limit),
                &private,
                binding,
                Some(&observer),
            )
            .await
            .expect("fits");
        assert_eq!(admitted.messages, raw);
    }
    assert!(
        matches!(events.try_recv(),Ok(SessionEvent::AutomaticCompactSkipped {
        reason:Reason::NoEligibleRange,before,limit:capacity,..}) if before==limit && capacity==limit)
    );
    assert!(
        matches!(events.try_recv(),Ok(SessionEvent::AutomaticCompactStatus {
        state:State::SkippedSourceUnavailable {before},..}) if before==limit)
    );
    raw = task(0);
    raw.extend(batch(1, 20_000));
    let source = live(&raw).await;
    let error = agent
        .seal_observed_request_plan(
            plan(&agent, &raw),
            Some(limit),
            &private,
            Some(&source),
            Some(&observer),
        )
        .await
        .expect_err("required batch too large");
    assert!(matches!(
        error,
        crate::AgentError::ContextBudgetExceeded { .. }
    ));
    assert!(error.to_string().contains("Reduce input"));
    assert!(
        matches!(events.try_recv(),Ok(SessionEvent::AutomaticCompactSkipped {
        reason:Reason::RequiredContentTooLarge,before,..}) if before>limit)
    );
    assert!(events.try_recv().is_err());
    assert!(provider.requests.lock().expect("requests").is_empty());
}

#[tokio::test]
async fn interior_sources_cannot_be_submitted_or_reused_after_a_hook_change() {
    let (agent, provider) = fixture(None);
    let mut raw = task(25);
    let source = live(&raw).await;
    let mut observed = plan(&agent, &raw);
    let limit = observed.estimated_tokens;
    let private = PrivateTokens::default();
    let mut deferred = None;
    let reference = source.resolve(7, 0, 2, &raw[2]).expect("live reference");
    let payload = wire_payload(serde_json::json!([reference]));
    let rejection = agent
        .checkpoint_submitted_deferred(
            &mut observed,
            limit,
            &private,
            &source,
            Instant::now() + Duration::from_secs(30),
            &payload,
            raw.len() - 3,
            &mut deferred,
        )
        .await;
    assert!(rejection.is_err());
    assert!(deferred.is_none());
    assert_eq!(observed.messages, raw);
    raw[4] = batch(0, 5000).remove(2);
    let changed = plan(&agent, &raw);
    let (observer, mut events) = observer();
    let unchanged = agent
        .seal_observed_request_plan(
            changed.clone(),
            Some(changed.estimated_tokens),
            &private,
            Some(&source),
            Some(&observer),
        )
        .await
        .expect("admit unchanged hook projection");
    assert_eq!(unchanged.messages, raw);
    assert!(matches!(
        events.try_recv(),
        Ok(SessionEvent::AutomaticCompactStatus {
            state: State::SkippedSourceUnavailable { .. },
            ..
        })
    ));
    assert!(provider.requests.lock().expect("requests").is_empty());
}
