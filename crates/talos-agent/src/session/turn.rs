use std::collections::HashMap;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;
use tracing::error;

use talos_core::message::{AgentEvent, Message};
use talos_core::session::{SessionEvent, TurnCompletionStatus, TurnEventPayload};
use talos_session::{TurnTranscriptOutcome, TurnTranscriptOutcomeRecord};

use crate::{Agent, PreparedSessionTurn, SteeringBoundaryAcknowledgement};

#[derive(Clone)]
pub(super) struct TurnPersistence {
    pub(super) session: talos_session::Session,
    pub(super) metadata: talos_session::SessionMetadata,
    pub(super) history_owner: Arc<tokio::sync::Mutex<Option<talos_session::DurableSession>>>,
    pub(super) recovery_preparation:
        Arc<tokio::sync::Mutex<Option<crate::checkpoint_history::Preparation>>>,
}

#[derive(Clone)]
pub(super) struct DurableTurnPersistence {
    pub(super) session: talos_session::DurableSession,
    pub(super) policy: talos_session::PersistencePolicy,
    pub(super) recovery_preparation:
        Arc<tokio::sync::Mutex<Option<crate::checkpoint_history::Preparation>>>,
}

pub(super) struct TurnRecord {
    // None: compatibility path has not attempted binding. Some(None): worker
    // refused or exhausted its budget; never retry synchronously in the Actor.
    // Some(Some(source)): complete worker-owned snapshot for atomic installation.
    pub(super) committed_source: Option<Option<crate::compaction::HistorySource>>,
    pub(super) consumed_background_jobs: Vec<talos_core::background_job::BackgroundJobId>,
    pub(super) completion_events: Vec<SessionEvent>,
    pub(super) new_messages: Vec<Message>,
    pub(super) persisted_entry_ids: Vec<String>,
    pub(super) status: TurnRecordStatus,
    pub(super) completion: TurnCompletionStatus,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum TurnRecordStatus {
    Success,
    Cancelled,
    Error,
}

pub(super) struct TurnForwarding {
    pub(super) runtime_lease: Option<Arc<talos_session::SessionRuntimeLease>>,
    pub(super) agent: Arc<Agent>,
    pub(super) prepared: PreparedSessionTurn,
    pub(super) event_tx: mpsc::UnboundedSender<AgentEvent>,
    pub(super) event_rx: mpsc::UnboundedReceiver<AgentEvent>,
    pub(super) eq_tx: mpsc::UnboundedSender<SessionEvent>,
    pub(super) cancel_token: CancellationToken,
    pub(super) turn_id: String,
    pub(super) session_id: String,
    pub(super) sequence: Arc<AtomicU64>,
    pub(super) persistence: Option<TurnPersistence>,
    pub(super) durable_persistence: Option<DurableTurnPersistence>,
    pub(super) result_tx: tokio::sync::oneshot::Sender<TurnRecord>,
    pub(super) boundary_tx: mpsc::UnboundedSender<crate::AgentActorRequest>,
    pub(super) boundary_ack_tx: mpsc::UnboundedSender<SteeringBoundaryAcknowledgement>,
    #[cfg(test)]
    pub(super) boundary_ack_cancel_gate: Option<Arc<tokio::sync::Notify>>,
}

pub(super) async fn run_turn_with_forwarding(turn: TurnForwarding) {
    let TurnForwarding {
        runtime_lease,
        agent,
        prepared,
        event_tx,
        mut event_rx,
        eq_tx,
        cancel_token,
        turn_id,
        session_id,
        sequence,
        persistence,
        durable_persistence,
        result_tx,
        boundary_tx,
        boundary_ack_tx,
        #[cfg(test)]
        boundary_ack_cancel_gate,
    } = turn;

    let eq_tx_clone = eq_tx.clone();
    let cancel_clone = cancel_token.clone();
    let progress_sequence = sequence.clone();
    let progress_turn_id = turn_id.clone();
    let progress_session_id = session_id.clone();
    let raw_tool_outputs = Arc::new(Mutex::new(HashMap::<String, String>::new()));
    let progress_raw_tool_outputs = raw_tool_outputs.clone();
    let diagnostic_persistence = persistence.clone();
    let diagnostic_failures = Arc::new(Mutex::new(Vec::<String>::new()));
    let progress_diagnostic_failures = diagnostic_failures.clone();
    let diagnostic_turn_id = turn_id.clone();
    let (snapshot_tx, mut snapshot_rx) =
        mpsc::unbounded_channel::<crate::persistence_snapshot::PersistenceSnapshot>();
    let (agent_ack_tx, mut agent_ack_rx) =
        mpsc::unbounded_channel::<SteeringBoundaryAcknowledgement>();

    // Host wrappers may have any name. Never archive live display output as
    // raw tool metadata for producers of private command pages.
    let output_tools: std::collections::HashSet<_> = agent
        .tools
        .list()
        .into_iter()
        .filter(|tool| agent.tools.is_command_output_tool(tool.name()))
        .map(|tool| tool.name().to_owned())
        .collect();
    let forwarder_lease = runtime_lease.clone();
    let forwarder = tokio::spawn(async move {
        let _runtime_lease = forwarder_lease;
        let mut response_ordinal = 0_u32;
        let mut transient_commands = std::collections::HashSet::new();
        loop {
            tokio::select! {
                biased;
                _ = cancel_clone.cancelled() => {
                    // The Agent publishes its boundary snapshot and
                    // acknowledgement synchronously before awaiting the
                    // Actor confirmation.  On cancellation, drain any
                    // already-published acknowledgement so the Actor can
                    // resolve the delivered durable identity instead of
                    // leaving the bridge in AcceptedByActor forever.
                    // The parent aborts and joins the Agent; wait for sender
                    // closure rather than racing its final synchronous poll.
                    while let Some(acknowledgement) = agent_ack_rx.recv().await {
                        let _ = boundary_ack_tx.send(acknowledgement);
                    }
                    break;
                }
                event = event_rx.recv() => {
                    match event {
                        Some(event) => {
                            let mut forwarded_event = event.clone();
                            if matches!(event, AgentEvent::TurnEnd { .. } | AgentEvent::Error { .. }) {
                                response_ordinal = response_ordinal.saturating_add(1);
                                if let Some(persistence) = &diagnostic_persistence
                                    && let Some(diagnostic) = talos_session::ProviderTerminalDiagnostic::from_agent_event(
                                        &diagnostic_turn_id,
                                        response_ordinal,
                                        &event,
                                        persistence.metadata.provider.as_deref(),
                                        persistence.metadata.model.as_deref(),
                                    )
                                    && let Err(error) = persistence.session.append_terminal_diagnostic(&diagnostic)
                                {
                                    if let Ok(mut failures) = progress_diagnostic_failures.lock() {
                                        failures.push(error.to_string());
                                    }
                                    forwarded_event = AgentEvent::Error {
                                        message: "failed to persist provider terminal diagnostic".into(),
                                    };
                                }
                            }
                            if let AgentEvent::ToolCall { call, .. } = &event
                                && (crate::command_output::command(&call.name) || output_tools.contains(&call.name) || call.name == crate::command_output::NAME)
                            {
                                transient_commands.insert(call.id.clone());
                            }
                            if let AgentEvent::ToolResult { result, .. } = &event
                                && !transient_commands.contains(&result.tool_use_id)
                                && let Ok(mut outputs) = progress_raw_tool_outputs.lock()
                            {
                                outputs.insert(
                                    result.tool_use_id.clone(),
                                    result.content.clone(),
                                );
                            }
                            let sequence = progress_sequence.fetch_add(1, Ordering::Relaxed);
                            let _ = eq_tx.send(SessionEvent::TurnEvent {
                                session_id: progress_session_id.clone(),
                                turn_id: progress_turn_id.clone(),
                                sequence,
                                payload: TurnEventPayload::Progress {
                                    event: forwarded_event,
                                },
                            });
                        }
                        None => break,
                    }
                }
                Some(acknowledgement) = agent_ack_rx.recv() => {
                    #[cfg(test)]
                    if let Some(reached) = &boundary_ack_cancel_gate {
                        reached.notify_one();
                        cancel_clone.cancelled().await;
                    }
                    // The Agent waits for this acknowledgement. Drain its
                    // earlier progress first so the Actor's injection event
                    // cannot overtake the preceding tool results in EQ.
                    let _ = boundary_ack_tx.send(acknowledgement);
                }
            }
        }
    });

    let cleanup_turn_id = prepared.hook_ctx.turn_id;
    let tool_cleanup = agent.tool_cleanup.clone();
    let cleanup_receipt = agent
        .sandbox
        .as_ref()
        .and_then(|sandbox| sandbox.cleanup_receipt());
    let history_owner = durable_persistence.clone();
    let legacy_history = persistence.clone();
    let history_cancel = cancel_token.clone();
    let agent_lease = runtime_lease.clone();
    let consumption = crate::background_consumption::Consumption::default();
    let agent_consumption = consumption.clone();
    let mut agent_task = tokio::spawn(async move {
        let _runtime_lease = agent_lease;
        let recovery = if agent.tools.is_builtin_instance("history_search") {
            if let Some(owner) = &history_owner {
                crate::checkpoint_history::History::prepare_cached(
                    &owner.session,
                    &history_cancel,
                    &owner.recovery_preparation,
                )
                .await
            } else if let Some(legacy) = legacy_history {
                let mut binding = legacy.history_owner.lock().await;
                if binding.is_none() {
                    let session = legacy.session.clone();
                    match tokio::task::spawn_blocking(move || {
                        talos_session::DurableSession::bind_existing_history(session)
                    })
                    .await
                    {
                        Ok(Ok(owner)) => *binding = Some(owner),
                        _ => tracing::warn!(
                            reason = "selected_session_history_binding_failed",
                            "history preparation unavailable"
                        ),
                    }
                }
                let owner = binding.clone();
                drop(binding);
                if let Some(owner) = owner {
                    crate::checkpoint_history::History::prepare_cached(
                        &owner,
                        &history_cancel,
                        &legacy.recovery_preparation,
                    )
                    .await
                } else {
                    None
                }
            } else {
                tracing::warn!(
                    reason = "durable_history_owner_not_configured",
                    "history preparation unavailable"
                );
                None
            }
        } else {
            None
        };
        crate::checkpoint_history::HISTORY
            .scope(
                recovery,
                crate::background_consumption::TURN_CONSUMPTION.scope(
                    agent_consumption,
                    agent.run_prepared_session_turn(
                        prepared,
                        event_tx,
                        Some(snapshot_tx),
                        Some(boundary_tx),
                        Some(agent_ack_tx),
                    ),
                ),
            )
            .await
    });

    let mut agent_result = tokio::select! {
        result = &mut agent_task => result,
        _ = cancel_token.cancelled() => {
            agent_task.abort();
            // Join before draining snapshots: a concurrently running Agent
            // may still publish its last closed boundary until abort completes.
            let _ = agent_task.await;
            // Dropping execution only requests supervisor cancellation. The
            // receipt establishes cleanup before a terminal event is published.
            let cleanup_deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(5);
            let cleanup_error = if let Some(receipt) = &cleanup_receipt {
                receipt.wait(std::time::Duration::from_secs(5)).await.err()
            } else {
                None
            };
            let tool_cleanup_error = tool_cleanup.wait(cleanup_turn_id, cleanup_deadline.saturating_duration_since(tokio::time::Instant::now())).await.err();
            let _ = forwarder.await;
            let mut stable_prefix = Vec::new();
            let mut recovery = Vec::new();
            while let Ok(snapshot) = snapshot_rx.try_recv() {
                stable_prefix = snapshot.messages;
                recovery = snapshot.recovery;
            }
            if !stable_prefix.is_empty() {
                // Preserve completed effects, but close the cancelled request before
                // the next user message (including after durable session recovery).
                stable_prefix.push(Message::Assistant {
                    content: "[Runtime notice: this turn was interrupted by the user. The prior request is no longer active. Completed tool effects recorded above are not undone. Treat the next user message as a new request, not a continuation of the interrupted task.]".into(),
                    tool_calls: Vec::new(),
                    reasoning: None,
                });
            }
            let mut cancellation_error = cleanup_error.map(|error| {
                format!("sandbox command cleanup was not confirmed after cancellation: {error}")
            });
            if tool_cleanup_error.is_some() {
                cancellation_error = Some("tool command cleanup was not confirmed after cancellation".into());
            }
            if !stable_prefix.is_empty()
                && let Some(persistence) = &persistence
                && let Err(error) = persist_turn_messages(
                    persistence,
                    &turn_id,
                    &stable_prefix,
                    &raw_tool_outputs,
                    true,
                )
            {
                match &mut cancellation_error {
                    Some(message) => message.push_str(&format!("; {error}")),
                    None => cancellation_error = Some(error),
                }
            }
            let mut persisted_entry_ids = Vec::new();
            if let Some(durable) = &durable_persistence {
                match durable.session.finalize_turn_with_recovery(
                    &turn_id, &stable_prefix, &durable.policy,
                    if cancellation_error.is_some() { TurnTranscriptOutcome::Error }
                    else { TurnTranscriptOutcome::Cancelled },
                    &recovery,
                ) {
                    Ok(commit) => persisted_entry_ids = commit.entry_ids,
                    Err(error) => {
                        let error = format!("failed to atomically persist cancelled turn: {error}");
                        match &mut cancellation_error {
                            Some(message) => message.push_str(&format!("; {error}")),
                            None => cancellation_error = Some(error),
                        }
                    }
                }
            }
            if cancellation_error.is_none()
                && durable_persistence.is_none()
                && let Err(error) = persist_terminal_outcome(
                    persistence.as_ref(),
                    None,
                    &turn_id,
                    TurnTranscriptOutcome::Cancelled,
                )
            {
                cancellation_error = Some(error);
            }
            if let Some(mut message) = cancellation_error {
                if durable_persistence.is_none()
                    && let Err(error) = persist_terminal_outcome(
                    persistence.as_ref(),
                    durable_persistence.as_ref(),
                    &turn_id,
                    TurnTranscriptOutcome::Error,
                ) {
                    message.push_str(&format!("; terminal outcome persistence failed: {error}"));
                }
                let completion = TurnCompletionStatus::Error { message };
                let sequence = sequence.fetch_add(1, Ordering::Relaxed);
                let _ = eq_tx_clone.send(SessionEvent::TurnEvent {
                    session_id,
                    turn_id,
                    sequence,
                    payload: TurnEventPayload::Completed {
                        status: completion.clone(),
                    },
                });
                let _ = result_tx.send(TurnRecord {
                    committed_source: None,
                    consumed_background_jobs: Vec::new(),
                    completion_events: Vec::new(),
                    persisted_entry_ids: Vec::new(),
                    new_messages: Vec::new(),
                    status: TurnRecordStatus::Error,
                    completion,
                });
                return;
            }
            let completion = TurnCompletionStatus::Cancelled;
            let sequence = sequence.fetch_add(1, Ordering::Relaxed);
            let _ = eq_tx_clone.send(SessionEvent::TurnEvent {
                session_id,
                turn_id,
                sequence,
                payload: TurnEventPayload::Completed {
                    status: completion.clone(),
                },
            });
            let _ = result_tx.send(TurnRecord {
                committed_source: None,
                consumed_background_jobs: Vec::new(),
                completion_events: Vec::new(),
                persisted_entry_ids,
                new_messages: stable_prefix,
                status: TurnRecordStatus::Cancelled,
                completion,
            });
            return;
        }
    };

    // Panic/error completion can also drop an in-flight execution future.
    // Do not announce even a successful turn until its owned cleanup is known.
    let cleanup_deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(5);
    let tool_cleanup_failed = tool_cleanup
        .wait(cleanup_turn_id, std::time::Duration::from_secs(5))
        .await
        .is_err();
    let sandbox_cleanup_failed = if let Some(receipt) = &cleanup_receipt {
        receipt
            .wait(cleanup_deadline.saturating_duration_since(tokio::time::Instant::now()))
            .await
            .is_err()
    } else {
        false
    };
    if tool_cleanup_failed || sandbox_cleanup_failed {
        let messages = match agent_result {
            Ok((_, messages)) => messages,
            Err(_) => Vec::new(),
        };
        agent_result = Ok((
            Err(crate::AgentError::ToolError(
                "sandbox command cleanup was not confirmed".into(),
            )),
            messages,
        ));
    }
    let _ = forwarder.await;
    let diagnostic_failure = diagnostic_failures
        .lock()
        .ok()
        .and_then(|failures| failures.first().cloned());

    match agent_result {
        Ok((Ok(final_text), new_messages)) => {
            if diagnostic_failure.is_some() {
                let mut message = "failed to persist provider terminal diagnostic".to_string();
                if let Err(outcome_error) = persist_terminal_outcome(
                    persistence.as_ref(),
                    durable_persistence.as_ref(),
                    &turn_id,
                    TurnTranscriptOutcome::Error,
                ) {
                    message.push_str(&format!(
                        "\n[warning: terminal outcome persistence also failed: {outcome_error}]"
                    ));
                }
                let completion = TurnCompletionStatus::Error { message };
                let sequence = sequence.fetch_add(1, Ordering::Relaxed);
                let _ = eq_tx_clone.send(SessionEvent::TurnEvent {
                    session_id,
                    turn_id,
                    sequence,
                    payload: TurnEventPayload::Completed {
                        status: completion.clone(),
                    },
                });
                let _ = result_tx.send(TurnRecord {
                    committed_source: None,
                    consumed_background_jobs: Vec::new(),
                    completion_events: Vec::new(),
                    persisted_entry_ids: Vec::new(),
                    new_messages: Vec::new(),
                    status: TurnRecordStatus::Error,
                    completion,
                });
                return;
            }
            let cloned_messages = new_messages.clone();
            if let Some(persistence) = &persistence
                && let Err(mut message) = persist_turn_messages(
                    persistence,
                    &turn_id,
                    &new_messages,
                    &raw_tool_outputs,
                    false,
                )
            {
                if let Err(outcome_error) = persist_terminal_outcome(
                    Some(persistence),
                    durable_persistence.as_ref(),
                    &turn_id,
                    TurnTranscriptOutcome::Error,
                ) {
                    message.push_str(&format!(
                        "\n[warning: terminal outcome persistence also failed: {outcome_error}]"
                    ));
                }
                let completion = TurnCompletionStatus::Error { message };
                let sequence = sequence.fetch_add(1, Ordering::Relaxed);
                let _ = eq_tx_clone.send(SessionEvent::TurnEvent {
                    session_id,
                    turn_id,
                    sequence,
                    payload: TurnEventPayload::Completed {
                        status: completion.clone(),
                    },
                });
                let _ = result_tx.send(TurnRecord {
                    committed_source: None,
                    consumed_background_jobs: Vec::new(),
                    completion_events: Vec::new(),
                    persisted_entry_ids: Vec::new(),
                    new_messages: Vec::new(),
                    status: TurnRecordStatus::Error,
                    completion,
                });
                return;
            }
            if let Some(persistence) = &persistence
                && let Err(message) = persist_terminal_outcome(
                    Some(persistence),
                    None,
                    &turn_id,
                    TurnTranscriptOutcome::Success,
                )
            {
                let completion = TurnCompletionStatus::Error { message };
                let sequence = sequence.fetch_add(1, Ordering::Relaxed);
                let _ = eq_tx_clone.send(SessionEvent::TurnEvent {
                    session_id,
                    turn_id,
                    sequence,
                    payload: TurnEventPayload::Completed {
                        status: completion.clone(),
                    },
                });
                let _ = result_tx.send(TurnRecord {
                    committed_source: None,
                    consumed_background_jobs: Vec::new(),
                    completion_events: Vec::new(),
                    persisted_entry_ids: Vec::new(),
                    new_messages: Vec::new(),
                    status: TurnRecordStatus::Error,
                    completion,
                });
                return;
            }
            let mut recovery = Vec::new();
            while let Ok(snapshot) = snapshot_rx.try_recv() {
                // Only the final matching execution snapshot can attest this commit.
                recovery = if snapshot.messages == new_messages {
                    snapshot.recovery
                } else {
                    Vec::new()
                };
            }
            let persisted_entry_ids = if let Some(persistence) = &durable_persistence {
                match persistence.session.finalize_turn_with_recovery(
                    &turn_id,
                    &new_messages,
                    &persistence.policy,
                    TurnTranscriptOutcome::Success,
                    &recovery,
                ) {
                    Ok(commit) => commit.entry_ids,
                    Err(error) => {
                        let mut message = format!("failed to persist completed turn: {error}");
                        if let Err(outcome_error) = persist_terminal_outcome(
                            None,
                            Some(persistence),
                            &turn_id,
                            TurnTranscriptOutcome::Error,
                        ) {
                            message.push_str(&format!(
                                "\n[warning: terminal outcome persistence also failed: {outcome_error}]"
                            ));
                        }
                        let completion = TurnCompletionStatus::Error { message };
                        let sequence = sequence.fetch_add(1, Ordering::Relaxed);
                        let _ = eq_tx_clone.send(SessionEvent::TurnEvent {
                            session_id,
                            turn_id,
                            sequence,
                            payload: TurnEventPayload::Completed {
                                status: completion.clone(),
                            },
                        });
                        let _ = result_tx.send(TurnRecord {
                            committed_source: None,
                            consumed_background_jobs: Vec::new(),
                            completion_events: Vec::new(),
                            persisted_entry_ids: Vec::new(),
                            new_messages: Vec::new(),
                            status: TurnRecordStatus::Error,
                            completion,
                        });
                        return;
                    }
                }
            } else {
                Vec::new()
            };
            if !persisted_entry_ids.is_empty() {
                let _ = eq_tx_clone.send(SessionEvent::EntriesCommitted {
                    session_id: session_id.clone(),
                    turn_id: turn_id.clone(),
                    entry_ids: persisted_entry_ids.clone(),
                });
            }
            let completion = TurnCompletionStatus::Success {
                final_text,
                new_messages: cloned_messages,
            };
            let sequence = sequence.fetch_add(1, Ordering::Relaxed);
            let _ = eq_tx_clone.send(SessionEvent::TurnEvent {
                session_id,
                turn_id,
                sequence,
                payload: TurnEventPayload::Completed {
                    status: completion.clone(),
                },
            });
            let _ = result_tx.send(TurnRecord {
                committed_source: None,
                consumed_background_jobs: consumption.confirmed(),
                completion_events: Vec::new(),
                persisted_entry_ids,
                new_messages,
                status: TurnRecordStatus::Success,
                completion,
            });
        }
        Ok((Err(e), partial_messages)) => {
            let mut recovery = Vec::new();
            while let Ok(snapshot) = snapshot_rx.try_recv() {
                recovery = if snapshot.messages == partial_messages {
                    snapshot.recovery
                } else {
                    Vec::new()
                };
            }
            let mut error_message = e.to_string();
            if diagnostic_failure.is_some() {
                error_message
                    .push_str("\n[warning: failed to persist provider terminal diagnostic]");
            }
            let mut transcript_persisted = true;
            if !partial_messages.is_empty()
                && let Some(persistence) = &persistence
            {
                match persist_turn_messages(
                    persistence,
                    &turn_id,
                    &partial_messages,
                    &raw_tool_outputs,
                    false,
                ) {
                    Ok(()) => {}
                    Err(persist_err) => {
                        transcript_persisted = false;
                        error_message = format!(
                            "{error_message}\n[warning: failed to persist partial turn messages: {persist_err}]"
                        );
                    }
                }
            }
            let mut persisted_entry_ids = Vec::new();
            if transcript_persisted && let Some(durable) = &durable_persistence {
                match durable.session.finalize_turn_with_recovery(
                    &turn_id,
                    &partial_messages,
                    &durable.policy,
                    TurnTranscriptOutcome::Error,
                    &recovery,
                ) {
                    Ok(commit) => persisted_entry_ids = commit.entry_ids,
                    Err(persist_err) => {
                        transcript_persisted = false;
                        error_message = format!(
                            "{error_message}\n[warning: failed to atomically persist durable partial turn: {persist_err}]"
                        );
                    }
                }
            }
            if transcript_persisted
                && let Err(persist_err) = persist_terminal_outcome(
                    persistence.as_ref(),
                    None,
                    &turn_id,
                    TurnTranscriptOutcome::Error,
                )
            {
                transcript_persisted = false;
                error_message = format!(
                    "{error_message}\n[warning: failed to persist terminal transcript outcome: {persist_err}]"
                );
            }
            let completion = TurnCompletionStatus::Error {
                message: error_message,
            };
            let sequence = sequence.fetch_add(1, Ordering::Relaxed);
            let _ = eq_tx_clone.send(SessionEvent::TurnEvent {
                session_id,
                turn_id,
                sequence,
                payload: TurnEventPayload::Completed {
                    status: completion.clone(),
                },
            });
            let _ = result_tx.send(TurnRecord {
                committed_source: None,
                // Earlier successful responses remain consumed even when a later
                // provider call fails, provided the partial turn was committed.
                consumed_background_jobs: if transcript_persisted {
                    consumption.confirmed()
                } else {
                    Vec::new()
                },
                completion_events: Vec::new(),
                persisted_entry_ids,
                new_messages: partial_messages,
                status: TurnRecordStatus::Error,
                completion,
            });
        }
        Err(_join_error) => {
            error!("agent panicked during turn");
            let mut message = "agent panicked".to_string();
            if let Err(persist_err) = persist_terminal_outcome(
                persistence.as_ref(),
                durable_persistence.as_ref(),
                &turn_id,
                TurnTranscriptOutcome::Error,
            ) {
                message = format!(
                    "{message}\n[warning: failed to persist terminal transcript outcome: {persist_err}]"
                );
            }
            let completion = TurnCompletionStatus::Error { message };
            let sequence = sequence.fetch_add(1, Ordering::Relaxed);
            let _ = eq_tx_clone.send(SessionEvent::TurnEvent {
                session_id,
                turn_id,
                sequence,
                payload: TurnEventPayload::Completed {
                    status: completion.clone(),
                },
            });
            let _ = result_tx.send(TurnRecord {
                committed_source: None,
                consumed_background_jobs: Vec::new(),
                completion_events: Vec::new(),
                persisted_entry_ids: Vec::new(),
                new_messages: Vec::new(),
                status: TurnRecordStatus::Error,
                completion,
            });
        }
    }
}

fn persist_turn_messages(
    persistence: &TurnPersistence,
    turn_id: &str,
    messages: &[Message],
    raw_tool_outputs: &Arc<Mutex<HashMap<String, String>>>,
    bind_turn_id: bool,
) -> Result<(), String> {
    for message in messages {
        let mut metadata = persistence.metadata.clone();
        metadata.turn_id = bind_turn_id.then(|| turn_id.to_owned());
        if let Message::Tool { result } = message
            && let Ok(outputs) = raw_tool_outputs.lock()
            && let Some(raw) = outputs.get(&result.tool_use_id)
            && raw != &result.content
        {
            metadata.raw_content = Some(raw.clone());
        }
        persistence
            .session
            .append_with_metadata(message, metadata)
            .map_err(|error| format!("failed to persist completed turn: {error}"))?;
    }
    Ok(())
}

fn persist_terminal_outcome(
    persistence: Option<&TurnPersistence>,
    durable_persistence: Option<&DurableTurnPersistence>,
    turn_id: &str,
    outcome: TurnTranscriptOutcome,
) -> Result<(), String> {
    if let Some(durable) = durable_persistence {
        return durable
            .session
            .finalize_turn(turn_id, &[], &durable.policy, outcome)
            .map(|_| ())
            .map_err(|error| format!("failed to persist terminal transcript outcome: {error}"));
    }
    let session = if let Some(persistence) = persistence {
        &persistence.session
    } else {
        return Ok(());
    };
    session
        .append_turn_transcript_outcome(&TurnTranscriptOutcomeRecord::new(turn_id, outcome))
        .map_err(|error| format!("failed to persist terminal transcript outcome: {error}"))
}
