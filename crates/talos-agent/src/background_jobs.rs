//! Agent/session-owned live background job supervision (ADR-060).

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use async_trait::async_trait;
use talos_core::background_job::{
    BackgroundCleanupOutcome, BackgroundJobHost, BackgroundJobId, BackgroundJobLauncher,
    BackgroundJobPermit, BackgroundJobRequest, BackgroundJobState, BackgroundJobTerminalSummary,
    BackgroundOutputChunk, BackgroundOutputStream, BackgroundProcessControl,
    BackgroundProcessEvent, MAX_BACKGROUND_OUTPUT_BYTES, MAX_NONTERMINAL_BACKGROUND_JOBS,
    MAX_TERMINAL_BACKGROUND_JOBS,
};
use talos_core::session::SessionEvent;
use talos_core::tool::ToolResult;
use tokio::sync::{Notify, mpsc};
use tokio_util::sync::CancellationToken;

/// Model-visible action for a live session-owned background job.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ProcessAction {
    Read,
    Status,
    List,
    Cancel,
}

#[derive(Clone)]
struct SessionIdentity {
    id: String,
    generation: u64,
}

struct RetainedChunk {
    /// Monotonic byte offset within this job's combined output stream.
    cursor: u64,
    #[allow(dead_code)] // Exposed to TOOL-024-C's explicit process read projection.
    stream: BackgroundOutputStream,
    bytes: Vec<u8>,
    #[allow(dead_code)] // Exposed to TOOL-024-C's explicit process read projection.
    captured_at_unix_ms: u64,
}

struct JobRecord {
    id: BackgroundJobId,
    tool_name: String,
    background_resource: String,
    state: BackgroundJobState,
    chunks: VecDeque<RetainedChunk>,
    retained_bytes: usize,
    next_cursor: u64,
    stdout_bytes: u64,
    stderr_bytes: u64,
    truncated: bool,
    exit_code: Option<i32>,
    started_at_unix_ms: u64,
    finished_at_unix_ms: Option<u64>,
    cleanup_outcome: BackgroundCleanupOutcome,
    cleanup_error: Option<String>,
    control: Option<Arc<dyn BackgroundProcessControl>>,
    cancel_token: Option<CancellationToken>,
}

impl JobRecord {
    fn starting(
        id: BackgroundJobId,
        tool_name: String,
        background_resource: String,
        started_at_unix_ms: u64,
    ) -> Self {
        Self {
            id,
            tool_name,
            background_resource,
            state: BackgroundJobState::Starting,
            chunks: VecDeque::new(),
            retained_bytes: 0,
            next_cursor: 0,
            stdout_bytes: 0,
            stderr_bytes: 0,
            truncated: false,
            exit_code: None,
            started_at_unix_ms,
            finished_at_unix_ms: None,
            cleanup_outcome: BackgroundCleanupOutcome::Natural,
            cleanup_error: None,
            control: None,
            // Cancellation begins at reservation time so a queued launch can be
            // cancelled before the platform launcher is invoked.
            cancel_token: Some(CancellationToken::new()),
        }
    }

    /// Appends one output chunk and advances the byte cursor by its exact size.
    fn push_output(&mut self, chunk: BackgroundOutputChunk) {
        if chunk.bytes.is_empty() {
            return;
        }
        let byte_count = chunk.bytes.len() as u64;
        match chunk.stream {
            BackgroundOutputStream::Stdout => {
                self.stdout_bytes = self.stdout_bytes.saturating_add(byte_count)
            }
            BackgroundOutputStream::Stderr => {
                self.stderr_bytes = self.stderr_bytes.saturating_add(byte_count)
            }
        }
        self.retained_bytes = self.retained_bytes.saturating_add(chunk.bytes.len());
        self.chunks.push_back(RetainedChunk {
            cursor: self.next_cursor,
            stream: chunk.stream,
            bytes: chunk.bytes,
            captured_at_unix_ms: unix_millis(chunk.captured_at),
        });
        self.next_cursor = self.next_cursor.saturating_add(byte_count);
        while self.retained_bytes > MAX_BACKGROUND_OUTPUT_BYTES {
            let Some(chunk) = self.chunks.pop_front() else {
                break;
            };
            self.retained_bytes = self.retained_bytes.saturating_sub(chunk.bytes.len());
            self.truncated = true;
        }
    }

    fn is_terminal(&self) -> bool {
        self.state.is_terminal()
    }

    fn summary(&self) -> BackgroundJobTerminalSummary {
        BackgroundJobTerminalSummary {
            job_id: self.id.clone(),
            tool_name: self.tool_name.clone(),
            state: self.state,
            exit_code: self.exit_code,
            stdout_bytes: self.stdout_bytes,
            stderr_bytes: self.stderr_bytes,
            earliest_cursor: self
                .chunks
                .front()
                .map_or(self.next_cursor, |chunk| chunk.cursor),
            next_cursor: self.next_cursor,
            truncated: self.truncated,
            started_at_unix_ms: self.started_at_unix_ms,
            finished_at_unix_ms: self.finished_at_unix_ms.unwrap_or(self.started_at_unix_ms),
            cleanup_outcome: self.cleanup_outcome,
            cleanup_error: self.cleanup_error.clone(),
        }
    }
}

struct SupervisorState {
    shutdown_requested: bool,
    closing: bool,
    reserved: usize,
    active: usize,
    launching: usize,
    jobs: HashMap<BackgroundJobId, JobRecord>,
    terminal_order: VecDeque<BackgroundJobId>,
    completions: Option<crate::background_completion::CompletionSlots>,
}

struct ShutdownState {
    started: bool,
    result: Option<Result<(), String>>,
}

struct SupervisorInner {
    state: Mutex<SupervisorState>,
    identity: RwLock<SessionIdentity>,
    event_tx: mpsc::UnboundedSender<SessionEvent>,
    shutdown_token: CancellationToken,
    state_changed: Notify,
    completion_changed: Arc<Notify>,
    shutdown_state: Mutex<ShutdownState>,
    shutdown_complete: Notify,
}

/// One live Agent/session background supervisor.
#[derive(Clone)]
pub(crate) struct BackgroundJobSupervisor {
    inner: Arc<SupervisorInner>,
}

async fn wait_for_shutdown_state<T>(changed: &Notify, mut observe: impl FnMut() -> Option<T>) -> T {
    loop {
        let notified = changed.notified();
        if let Some(result) = observe() {
            return result;
        }
        notified.await;
    }
}

impl BackgroundJobSupervisor {
    pub(crate) fn new(
        event_tx: mpsc::UnboundedSender<SessionEvent>,
        session_id: String,
        generation: u64,
    ) -> Self {
        let mut completions = crate::background_completion::CompletionSlots::default();
        completions.set_generation(generation);
        Self {
            inner: Arc::new(SupervisorInner {
                state: Mutex::new(SupervisorState {
                    shutdown_requested: false,
                    closing: false,
                    reserved: 0,
                    active: 0,
                    launching: 0,
                    jobs: HashMap::new(),
                    terminal_order: VecDeque::new(),
                    completions: Some(completions),
                }),
                identity: RwLock::new(SessionIdentity {
                    id: session_id,
                    generation,
                }),
                event_tx,
                shutdown_token: CancellationToken::new(),
                state_changed: Notify::new(),
                completion_changed: Arc::new(Notify::new()),
                shutdown_state: Mutex::new(ShutdownState {
                    started: false,
                    result: None,
                }),
                shutdown_complete: Notify::new(),
            }),
        }
    }

    pub(crate) fn set_identity(&self, session_id: String, generation: u64) {
        if let Ok(mut identity) = self.inner.identity.write() {
            identity.id = session_id;
            identity.generation = generation;
        }
        if let Ok(mut state) = self.inner.state.lock()
            && let Some(slots) = state.completions.as_mut()
        {
            slots.set_generation(generation);
        }
    }

    /// Enables live completion custody before accepting background launches.
    #[cfg(test)]
    pub(crate) fn enable_completions(&self, generation: u64) -> Result<(), String> {
        let mut state = self
            .inner
            .state
            .lock()
            .map_err(|_| "background supervisor state unavailable".to_owned())?;
        if state.shutdown_requested || !state.jobs.is_empty() {
            return Err("completion custody must be enabled before jobs start".into());
        }
        let slots = state.completions.get_or_insert_with(Default::default);
        slots.set_generation(generation);
        Ok(())
    }

    #[cfg(test)]
    pub(crate) fn completion_count_for_test(&self) -> usize {
        self.inner
            .state
            .lock()
            .expect("supervisor lock")
            .completions
            .as_ref()
            .map_or(0, |slots| slots.len_for_test())
    }

    #[cfg(test)]
    pub(crate) fn inject_completion_for_test(&self, id: BackgroundJobId) {
        {
            let mut state = self.inner.state.lock().expect("supervisor lock");
            assert!(
                state
                    .completions
                    .as_mut()
                    .expect("enabled")
                    .reserve(id.clone())
            );
            state.jobs.insert(
                id.clone(),
                JobRecord::starting(id.clone(), "fixture".into(), "fixture".into(), 0),
            );
            state.active += 1;
        }
        self.terminalize(
            &id,
            BackgroundJobState::Completed,
            Some(0),
            BackgroundCleanupOutcome::Natural,
            None,
        );
    }

    pub(crate) fn completion_notify(&self) -> Arc<Notify> {
        self.inner.completion_changed.clone()
    }

    pub(crate) fn pending_completion(
        &self,
    ) -> Option<(BackgroundJobId, crate::background_completion::Terminal)> {
        self.inner
            .state
            .lock()
            .ok()?
            .completions
            .as_ref()?
            .pending()
    }

    pub(crate) fn start_completion(&self, id: &BackgroundJobId) -> bool {
        self.inner
            .state
            .lock()
            .ok()
            .and_then(|mut state| state.completions.as_mut().map(|slots| slots.start(id)))
            .unwrap_or(false)
    }

    /// Called by the Actor only after committing provider-confirmed consumption.
    pub(crate) fn consume_completions(&self, ids: &[BackgroundJobId]) {
        if let Ok(mut state) = self.inner.state.lock()
            && let Some(slots) = state.completions.as_mut()
        {
            for id in ids {
                slots.consumed(id);
            }
        }
    }

    pub(crate) fn retire_completion(&self, id: &BackgroundJobId) {
        if let Ok(mut state) = self.inner.state.lock()
            && let Some(slots) = state.completions.as_mut()
        {
            slots.retire(id);
        }
    }

    pub(crate) fn invalidate_completions(&self) {
        if let Ok(mut state) = self.inner.state.lock()
            && let Some(slots) = state.completions.as_mut()
        {
            slots.invalidate();
        }
    }

    pub(crate) fn finalizer_handle(&self) -> BackgroundJobFinalizerHandle {
        BackgroundJobFinalizerHandle {
            supervisor: self.clone(),
        }
    }

    pub(crate) fn begin_shutdown(&self) {
        let should_start = self
            .inner
            .shutdown_state
            .lock()
            .map(|mut state| {
                if state.started {
                    false
                } else {
                    state.started = true;
                    true
                }
            })
            .unwrap_or(false);
        if !should_start {
            return;
        }

        if let Ok(mut state) = self.inner.state.lock() {
            state.shutdown_requested = true;
            if let Some(slots) = state.completions.as_mut() {
                slots.close();
            }
        }
        self.inner.shutdown_token.cancel();

        let supervisor = self.clone();
        if let Ok(handle) = tokio::runtime::Handle::try_current() {
            handle.spawn(async move {
                supervisor.close_admission_after_launches().await;
                let result = supervisor.wait_for_shutdown_completion().await;
                if let Ok(mut state) = supervisor.inner.shutdown_state.lock() {
                    state.result = Some(result);
                }
                supervisor.inner.shutdown_complete.notify_waiters();
            });
        } else if let Ok(mut state) = self.inner.shutdown_state.lock() {
            state.result = Some(Err(
                "background cleanup could not start without a Tokio runtime".to_owned(),
            ));
            self.inner.shutdown_complete.notify_waiters();
        }
    }

    async fn wait_for_shutdown_completion(&self) -> Result<(), String> {
        wait_for_shutdown_state(&self.inner.state_changed, || {
            let status = {
                match self.inner.state.lock() {
                    Ok(state) => {
                        let pending = state.reserved.saturating_add(state.active);
                        let errors = state
                            .jobs
                            .values()
                            .filter(|job| {
                                job.cleanup_outcome == BackgroundCleanupOutcome::Incomplete
                            })
                            .filter_map(|job| {
                                job.cleanup_error
                                    .as_ref()
                                    .map(|error| format!("{}: {error}", job.id))
                            })
                            .collect::<Vec<_>>();
                        Some((pending, errors))
                    }
                    Err(_) => None,
                }
            };
            match status {
                Some((0, errors)) if errors.is_empty() => Some(Ok(())),
                Some((0, errors)) => Some(Err(errors.join("; "))),
                Some(_) => None,
                None => Some(Err("background supervisor state is unavailable".to_owned())),
            }
        })
        .await
    }

    async fn close_admission_after_launches(&self) {
        loop {
            // Register the notification before observing state so a final launcher completion
            // cannot slip between the check and subscription.
            let notified = self.inner.state_changed.notified();
            let closed = self
                .inner
                .state
                .lock()
                .map(|mut state| {
                    if state.launching == 0 {
                        state.closing = true;
                        true
                    } else {
                        false
                    }
                })
                .unwrap_or(true);
            if closed {
                self.inner.state_changed.notify_waiters();
                return;
            }
            notified.await;
        }
    }

    pub(crate) async fn finalize(&self) -> Result<(), String> {
        self.begin_shutdown();
        wait_for_shutdown_state(&self.inner.shutdown_complete, || {
            self.inner
                .shutdown_state
                .lock()
                .ok()
                .and_then(|state| state.result.clone())
        })
        .await
    }

    fn release_reservation(&self, id: &BackgroundJobId) {
        if let Ok(mut state) = self.inner.state.lock()
            && state.jobs.remove(id).is_some()
        {
            state.reserved = state.reserved.saturating_sub(1);
            if let Some(slots) = state.completions.as_mut() {
                slots.retire(id);
            }
        }
        self.inner.state_changed.notify_waiters();
    }

    async fn commit_launch(
        &self,
        id: BackgroundJobId,
        deadline: Instant,
        timeout_secs: u64,
        launcher: Box<dyn BackgroundJobLauncher>,
    ) -> ToolResult {
        let launch_disposition = {
            match self.inner.state.lock() {
                Ok(mut state) => {
                    state.reserved = state.reserved.saturating_sub(1);
                    if state.closing || state.shutdown_requested {
                        state.jobs.remove(&id);
                        if let Some(slots) = state.completions.as_mut() {
                            slots.retire(&id);
                        }
                        0
                    } else {
                        state.active = state.active.saturating_add(1);
                        let cancelled = state
                            .jobs
                            .get(&id)
                            .and_then(|job| job.cancel_token.as_ref())
                            .is_some_and(CancellationToken::is_cancelled);
                        if cancelled {
                            1
                        } else {
                            state.launching = state.launching.saturating_add(1);
                            2
                        }
                    }
                }
                Err(_) => 0,
            }
        };
        if launch_disposition == 0 {
            self.inner.state_changed.notify_waiters();
            return ToolResult::error("background job admission is closed");
        }
        if launch_disposition == 1 {
            let summary = self.terminalize(
                &id,
                BackgroundJobState::Cancelled,
                None,
                BackgroundCleanupOutcome::Natural,
                None,
            );
            self.emit_summary(summary);
            return ToolResult::success(
                serde_json::json!({"job_id": id.as_str(), "state": "cancelled"}).to_string(),
            );
        }

        let mut launched = match launcher.launch().await {
            Ok(launched) => launched,
            Err(error) => {
                if let Ok(mut state) = self.inner.state.lock() {
                    state.launching = state.launching.saturating_sub(1);
                }
                self.inner.state_changed.notify_waiters();
                let summary = self.terminalize(
                    &id,
                    BackgroundJobState::SpawnFailed,
                    None,
                    BackgroundCleanupOutcome::Natural,
                    Some(error.clone()),
                );
                self.emit_summary(summary);
                return ToolResult::error(format!("background spawn failed ({id}): {error}"));
            }
        };

        if let Ok(mut state) = self.inner.state.lock() {
            state.launching = state.launching.saturating_sub(1);
        }
        self.inner.state_changed.notify_waiters();

        let cancel_token = self
            .inner
            .state
            .lock()
            .ok()
            .and_then(|state| state.jobs.get(&id).and_then(|job| job.cancel_token.clone()))
            .unwrap_or_default();
        if cancel_token.is_cancelled() {
            let (state_value, exit_code, cleanup_outcome, cleanup_error) = self
                .cleanup_after_signal(
                    &id,
                    BackgroundJobState::Cancelled,
                    launched.control.as_ref(),
                    &mut launched.events,
                    None,
                )
                .await;
            let summary =
                self.terminalize(&id, state_value, exit_code, cleanup_outcome, cleanup_error);
            self.emit_summary(summary);
            return ToolResult::success(
                serde_json::json!({"job_id": id.as_str(), "state": "cancelled"}).to_string(),
            );
        }
        if let Ok(mut state) = self.inner.state.lock()
            && let Some(job) = state.jobs.get_mut(&id)
        {
            job.state = BackgroundJobState::Running;
            job.control = Some(launched.control.clone());
            job.cancel_token = Some(cancel_token.clone());
        }

        let supervisor = self.clone();
        let task_id = id.clone();
        tokio::spawn(async move {
            supervisor
                .supervise(
                    task_id,
                    deadline,
                    launched.control,
                    cancel_token,
                    launched.events,
                )
                .await;
        });

        let tool_name = self
            .inner
            .state
            .lock()
            .ok()
            .and_then(|state| state.jobs.get(&id).map(|job| job.tool_name.clone()))
            .unwrap_or_default();
        ToolResult::success(
            serde_json::json!({
                "job_id": id.as_str(),
                "state": "running",
                "tool": tool_name,
                "deadline_secs": timeout_secs,
            })
            .to_string(),
        )
    }

    async fn supervise(
        &self,
        id: BackgroundJobId,
        deadline: Instant,
        control: Arc<dyn BackgroundProcessControl>,
        cancel_token: CancellationToken,
        mut events: mpsc::Receiver<BackgroundProcessEvent>,
    ) {
        let terminal = loop {
            tokio::select! {
                biased;
                _ = self.inner.shutdown_token.cancelled() => {
                    break self.cleanup_after_signal(
                        &id,
                        BackgroundJobState::Cancelled,
                        control.as_ref(),
                        &mut events,
                        None,
                    ).await;
                }
                _ = cancel_token.cancelled() => {
                    break self.cleanup_after_signal(
                        &id,
                        BackgroundJobState::Cancelled,
                        control.as_ref(),
                        &mut events,
                        None,
                    ).await;
                }
                _ = tokio::time::sleep_until(tokio::time::Instant::from_std(deadline)) => {
                    break self.cleanup_after_signal(
                        &id,
                        BackgroundJobState::TimedOut,
                        control.as_ref(),
                        &mut events,
                        None,
                    ).await;
                }
                event = events.recv() => match event {
                    Some(BackgroundProcessEvent::Output(chunk)) => self.push_output(&id, chunk),
                    Some(BackgroundProcessEvent::Exited(exit)) => {
                        let state = if exit.success {
                            BackgroundJobState::Completed
                        } else {
                            BackgroundJobState::Failed
                        };
                        break (state, exit.code, BackgroundCleanupOutcome::Natural, None);
                    }
                    Some(BackgroundProcessEvent::SupervisionFailed(error)) => {
                        break self.cleanup_after_signal(
                            &id,
                            BackgroundJobState::SupervisionFailed,
                            control.as_ref(),
                            &mut events,
                            Some(error),
                        ).await;
                    }
                    None => break (
                        BackgroundJobState::SupervisionFailed,
                        None,
                        BackgroundCleanupOutcome::Incomplete,
                        Some("background process event channel closed before exit".to_owned()),
                    ),
                }
            }
        };

        let summary = self.terminalize(&id, terminal.0, terminal.1, terminal.2, terminal.3);
        self.emit_summary(summary);
    }

    async fn cleanup_after_signal(
        &self,
        id: &BackgroundJobId,
        state: BackgroundJobState,
        control: &dyn BackgroundProcessControl,
        events: &mut mpsc::Receiver<BackgroundProcessEvent>,
        mut error: Option<String>,
    ) -> (
        BackgroundJobState,
        Option<i32>,
        BackgroundCleanupOutcome,
        Option<String>,
    ) {
        if let Err(signal_error) = control.terminate().await {
            append_error(&mut error, signal_error);
        }
        let grace = tokio::time::sleep(Duration::from_secs(2));
        tokio::pin!(grace);
        loop {
            tokio::select! {
                _ = &mut grace => break,
                event = events.recv() => match event {
                    Some(BackgroundProcessEvent::Output(chunk)) => self.push_output(id, chunk),
                    Some(BackgroundProcessEvent::Exited(exit)) => {
                        return (state, exit.code, BackgroundCleanupOutcome::Terminated, error);
                    }
                    Some(BackgroundProcessEvent::SupervisionFailed(event_error)) => {
                        append_error(&mut error, event_error);
                    }
                    None => {
                        append_error(&mut error, "process event channel closed before reap".to_owned());
                        return (state, None, BackgroundCleanupOutcome::Incomplete, error);
                    }
                }
            }
        }

        if let Err(signal_error) = control.force_terminate().await {
            append_error(&mut error, signal_error);
        }
        let force_grace = tokio::time::sleep(Duration::from_secs(2));
        tokio::pin!(force_grace);
        loop {
            tokio::select! {
                _ = &mut force_grace => {
                    append_error(&mut error, "process reap exceeded cleanup bound".to_owned());
                    break (state, None, BackgroundCleanupOutcome::Incomplete, error);
                }
                event = events.recv() => match event {
                    Some(BackgroundProcessEvent::Output(chunk)) => self.push_output(id, chunk),
                    Some(BackgroundProcessEvent::Exited(exit)) => {
                        break (
                            state,
                            exit.code,
                            if error.is_some() { BackgroundCleanupOutcome::Incomplete }
                            else { BackgroundCleanupOutcome::ForceTerminated },
                            error,
                        );
                    }
                    Some(BackgroundProcessEvent::SupervisionFailed(event_error)) => append_error(&mut error, event_error),
                    None => {
                        append_error(&mut error, "process event channel closed before reap".to_owned());
                        break (state, None, BackgroundCleanupOutcome::Incomplete, error);
                    }
                }
            }
        }
    }

    fn push_output(&self, id: &BackgroundJobId, chunk: BackgroundOutputChunk) {
        if let Ok(mut state) = self.inner.state.lock()
            && let Some(job) = state.jobs.get_mut(id)
        {
            job.push_output(chunk);
        }
        self.inner.state_changed.notify_waiters();
    }

    pub(crate) async fn process_action(
        &self,
        action: ProcessAction,
        job_id: Option<&str>,
        cursor: Option<u64>,
        max_bytes: Option<usize>,
        wait_ms: Option<u64>,
    ) -> ToolResult {
        const MAX_READ_BYTES: usize = 32 * 1024;
        const MAX_WAIT_MS: u64 = 5_000;
        let max_bytes = max_bytes.unwrap_or(16 * 1024).clamp(1, MAX_READ_BYTES);
        let wait_ms = wait_ms.unwrap_or(0).min(MAX_WAIT_MS);
        match action {
            ProcessAction::List => self.process_list(max_bytes),
            ProcessAction::Status => job_id.map_or_else(
                || ToolResult::error("process status requires job_id"),
                |id| self.process_status(id),
            ),
            ProcessAction::Read => match job_id {
                Some(id) => {
                    self.process_read(id, cursor.unwrap_or(0), max_bytes, wait_ms)
                        .await
                }
                None => ToolResult::error("process read requires job_id"),
            },
            ProcessAction::Cancel => match job_id {
                Some(id) => self.process_cancel(id, wait_ms.max(5_000)).await,
                None => ToolResult::error("process cancel requires job_id"),
            },
        }
    }

    fn process_list(&self, max_bytes: usize) -> ToolResult {
        let mut jobs = self.inner.state.lock().ok().map_or_else(Vec::new, |state| {
            state.jobs.values().map(job_status_json).collect::<Vec<_>>()
        });
        jobs.sort_by(|a, b| {
            a.get("job_id")
                .and_then(serde_json::Value::as_str)
                .cmp(&b.get("job_id").and_then(serde_json::Value::as_str))
        });
        let mut truncated = false;
        while serde_json::to_vec(&jobs).is_ok_and(|bytes| bytes.len() > max_bytes) {
            truncated = true;
            if jobs.pop().is_none() {
                break;
            }
        }
        ToolResult::success(serde_json::json!({"jobs": jobs, "truncated": truncated}).to_string())
    }

    fn process_status(&self, job_id: &str) -> ToolResult {
        self.process_status_observed(job_id, true)
    }

    fn process_status_observed(&self, job_id: &str, observe: bool) -> ToolResult {
        let state = match self.inner.state.lock() {
            Ok(state) => state,
            Err(_) => return ToolResult::error("background supervisor state is unavailable"),
        };
        let Some(job) = state.jobs.get(&BackgroundJobId::new(job_id)) else {
            return ToolResult::error("unknown background job");
        };
        if observe
            && job.is_terminal()
            && let Err(error) = crate::background_consumption::observe_terminal(&job.id)
        {
            return ToolResult::error(error);
        }
        ToolResult::success(job_status_json(job).to_string())
    }

    async fn process_read(
        &self,
        job_id: &str,
        cursor: u64,
        max_bytes: usize,
        wait_ms: u64,
    ) -> ToolResult {
        let deadline = tokio::time::Instant::now() + Duration::from_millis(wait_ms);
        loop {
            let notified = self.inner.state_changed.notified();
            match self.read_snapshot(job_id, cursor, max_bytes) {
                Ok((value, has_data, terminal)) if has_data || terminal || wait_ms == 0 => {
                    return ToolResult::success(value.to_string());
                }
                Err(error) => return ToolResult::error(error),
                Ok(_) => {}
            }
            if tokio::time::timeout_at(deadline, notified).await.is_err() {
                return self
                    .read_snapshot(job_id, cursor, max_bytes)
                    .map(|(value, _, _)| ToolResult::success(value.to_string()))
                    .unwrap_or_else(ToolResult::error);
            }
        }
    }

    fn read_snapshot(
        &self,
        job_id: &str,
        cursor: u64,
        max_bytes: usize,
    ) -> Result<(serde_json::Value, bool, bool), String> {
        let state = self
            .inner
            .state
            .lock()
            .map_err(|_| "background supervisor state is unavailable".to_owned())?;
        let Some(job) = state.jobs.get(&BackgroundJobId::new(job_id)) else {
            return Err("unknown background job".to_owned());
        };
        let earliest = job
            .chunks
            .front()
            .map_or(job.next_cursor, |chunk| chunk.cursor);
        let dropped_before = (cursor < earliest).then_some(earliest);
        let mut used = 0usize;
        let mut events = Vec::new();
        let mut read_cursor = cursor.max(earliest);
        let mut partial = false;
        for chunk in &job.chunks {
            if chunk.cursor.saturating_add(chunk.bytes.len() as u64) <= read_cursor {
                continue;
            }
            if used >= max_bytes {
                break;
            }
            let remaining = max_bytes - used;
            let offset = read_cursor.saturating_sub(chunk.cursor) as usize;
            let bytes = &chunk.bytes[offset..];
            let bytes = &bytes[..bytes.len().min(remaining)];
            let event_cursor = read_cursor;
            used = used.saturating_add(bytes.len());
            events.push(serde_json::json!({
                "seq": chunk.cursor,
                "cursor": event_cursor,
                "stream": chunk.stream,
                "text": String::from_utf8_lossy(bytes),
                "captured_at_unix_ms": chunk.captured_at_unix_ms,
            }));
            read_cursor = read_cursor.saturating_add(bytes.len() as u64);
            if bytes.len() < chunk.bytes.len() {
                partial = offset.saturating_add(bytes.len()) < chunk.bytes.len();
            }
            if partial {
                break;
            }
        }
        let next_cursor = read_cursor;
        let terminal = job.is_terminal();
        if terminal {
            crate::background_consumption::observe_terminal(&job.id)?;
        }
        let value = serde_json::json!({
            "job_id": job.id,
            "state": job.state,
            "cursor": cursor,
            "next_cursor": next_cursor,
            "events": events,
            "partial": partial,
            "dropped_before": dropped_before,
            "exit_code": job.exit_code,
            "eof": terminal,
            "truncated": job.truncated,
        });
        let has_data = value
            .get("events")
            .and_then(serde_json::Value::as_array)
            .is_some_and(|events| !events.is_empty());
        Ok((value, has_data, terminal))
    }

    async fn process_cancel(&self, job_id: &str, wait_ms: u64) -> ToolResult {
        let (token, starting) = self
            .inner
            .state
            .lock()
            .ok()
            .and_then(|state| {
                state.jobs.get(&BackgroundJobId::new(job_id)).map(|job| {
                    (
                        job.cancel_token.clone(),
                        job.state == BackgroundJobState::Starting,
                    )
                })
            })
            .unwrap_or((None, false));
        let Some(token) = token else {
            return self.process_status_observed(job_id, false);
        };
        token.cancel();
        if starting {
            let mut result = self.process_status_observed(job_id, false);
            if !result.is_error
                && let Ok(mut value) = serde_json::from_str::<serde_json::Value>(&result.content)
            {
                value["cancellation_requested"] = serde_json::Value::Bool(true);
                result.content = value.to_string();
            }
            return result;
        }
        let deadline = tokio::time::Instant::now() + Duration::from_millis(wait_ms.min(5_000));
        loop {
            let notified = self.inner.state_changed.notified();
            if let Some(status) = self.inner.state.lock().ok().and_then(|state| {
                state
                    .jobs
                    .get(&BackgroundJobId::new(job_id))
                    .map(job_status_json)
            }) && status
                .get("state")
                .and_then(serde_json::Value::as_str)
                .is_some_and(|state| state != "running" && state != "starting")
            {
                return ToolResult::success(status.to_string());
            }
            if tokio::time::timeout_at(deadline, notified).await.is_err() {
                return self.process_status_observed(job_id, false);
            }
        }
    }

    fn terminalize(
        &self,
        id: &BackgroundJobId,
        state_value: BackgroundJobState,
        exit_code: Option<i32>,
        cleanup_outcome: BackgroundCleanupOutcome,
        cleanup_error: Option<String>,
    ) -> Option<BackgroundJobTerminalSummary> {
        let summary = self.inner.state.lock().ok().and_then(|mut state| {
            let job = state.jobs.get_mut(id)?;
            if job.state.is_terminal() {
                return None;
            }
            job.state = state_value;
            job.exit_code = exit_code;
            job.finished_at_unix_ms = Some(unix_millis(SystemTime::now()));
            job.cleanup_outcome = cleanup_outcome;
            job.cleanup_error = cleanup_error;
            let summary = job.summary();
            if let Some(slots) = state.completions.as_mut() {
                slots.terminal(
                    id,
                    crate::background_completion::Terminal {
                        state: state_value,
                        exit_code,
                    },
                );
            }
            state.active = state.active.saturating_sub(1);
            state.terminal_order.push_back(id.clone());
            while state.terminal_order.len() > MAX_TERMINAL_BACKGROUND_JOBS {
                if let Some(expired) = state.terminal_order.pop_front() {
                    state.jobs.remove(&expired);
                }
            }
            Some(summary)
        });
        self.inner.state_changed.notify_waiters();
        if summary.is_some() {
            self.inner.completion_changed.notify_one();
        }
        summary
    }

    fn emit_summary(&self, summary: Option<BackgroundJobTerminalSummary>) {
        let Some(summary) = summary else {
            return;
        };
        let identity = self
            .inner
            .identity
            .read()
            .ok()
            .map(|identity| identity.clone());
        if let Some(identity) = identity {
            let _ = self
                .inner
                .event_tx
                .send(SessionEvent::BackgroundJobTerminal {
                    session_id: identity.id,
                    session_generation: identity.generation,
                    summary,
                });
        }
    }
}

#[async_trait]
impl BackgroundJobHost for BackgroundJobSupervisor {
    async fn reserve(
        &self,
        request: BackgroundJobRequest,
    ) -> Result<Box<dyn BackgroundJobPermit>, String> {
        self.reserve_inner(request, None)
    }

    async fn reserve_with_permission_resource(
        &self,
        request: BackgroundJobRequest,
        start_resource: Option<String>,
    ) -> Result<Box<dyn BackgroundJobPermit>, String> {
        self.reserve_inner(request, start_resource)
    }
}

impl BackgroundJobSupervisor {
    fn reserve_inner(
        &self,
        request: BackgroundJobRequest,
        start_resource: Option<String>,
    ) -> Result<Box<dyn BackgroundJobPermit>, String> {
        let id = BackgroundJobId::new(format!("job_{}", uuid::Uuid::new_v4()));
        let deadline = Instant::now() + request.timeout;
        let timeout_secs = request.timeout.as_secs();
        let started_at_unix_ms = unix_millis(SystemTime::now());
        let control_resource = start_resource.map_or_else(
            || format!("background:{}:job:{}", request.tool_name, id.as_str()),
            |resource| format!("{resource}:job:{}", id.as_str()),
        );
        let mut state = self
            .inner
            .state
            .lock()
            .map_err(|_| "background supervisor state is unavailable".to_owned())?;
        if state.closing || state.shutdown_requested {
            return Err("background job admission is closed".to_owned());
        }
        if state.reserved.saturating_add(state.active) >= MAX_NONTERMINAL_BACKGROUND_JOBS {
            return Err("background job capacity exhausted".to_owned());
        }
        if let Some(slots) = state.completions.as_mut()
            && !slots.reserve(id.clone())
        {
            return Err("background completion capacity exhausted".into());
        }
        state.reserved = state.reserved.saturating_add(1);
        state.jobs.insert(
            id.clone(),
            JobRecord::starting(
                id.clone(),
                request.tool_name.clone(),
                control_resource,
                started_at_unix_ms,
            ),
        );
        drop(state);
        Ok(Box::new(BackgroundStartPermit {
            supervisor: self.clone(),
            id: Some(id),
            deadline,
            timeout_secs,
            committed: false,
        }))
    }
}

impl BackgroundJobSupervisor {
    pub(crate) fn permission_resource(&self, job_id: &str) -> Option<String> {
        self.inner.state.lock().ok().and_then(|state| {
            state
                .jobs
                .get(&BackgroundJobId::new(job_id))
                .map(|job| job.background_resource.clone())
        })
    }

    #[cfg(test)]
    pub(crate) fn job_ids(&self) -> Vec<String> {
        self.inner
            .state
            .lock()
            .map(|state| state.jobs.keys().map(ToString::to_string).collect())
            .unwrap_or_default()
    }
}

struct BackgroundStartPermit {
    supervisor: BackgroundJobSupervisor,
    id: Option<BackgroundJobId>,
    deadline: Instant,
    timeout_secs: u64,
    committed: bool,
}

#[async_trait]
impl BackgroundJobPermit for BackgroundStartPermit {
    async fn launch(mut self: Box<Self>, launcher: Box<dyn BackgroundJobLauncher>) -> ToolResult {
        let Some(id) = self.id.take() else {
            return ToolResult::error("background reservation is unavailable");
        };
        self.committed = true;
        self.supervisor
            .commit_launch(id, self.deadline, self.timeout_secs, launcher)
            .await
    }
}

impl Drop for BackgroundStartPermit {
    fn drop(&mut self) {
        if !self.committed
            && let Some(id) = self.id.take()
        {
            self.supervisor.release_reservation(&id);
        }
    }
}

/// Cloneable shutdown handle consumed by the Runtime finalizer registry.
#[doc(hidden)]
#[derive(Clone)]
pub struct BackgroundJobFinalizerHandle {
    supervisor: BackgroundJobSupervisor,
}

impl BackgroundJobFinalizerHandle {
    /// Starts or joins the idempotent background cleanup driver.
    pub async fn finalize(&self) -> Result<(), String> {
        self.supervisor.finalize().await
    }
}

fn append_error(target: &mut Option<String>, error: String) {
    match target {
        Some(existing) => {
            existing.push_str("; ");
            existing.push_str(&error);
        }
        None => *target = Some(error),
    }
}

fn job_status_json(job: &JobRecord) -> serde_json::Value {
    serde_json::json!({
        "job_id": job.id,
        "tool": job.tool_name,
        "state": job.state,
        "exit_code": job.exit_code,
        "stdout_bytes": job.stdout_bytes,
        "stderr_bytes": job.stderr_bytes,
        "earliest_cursor": job.chunks.front().map_or(job.next_cursor, |chunk| chunk.cursor),
        "next_cursor": job.next_cursor,
        "truncated": job.truncated,
        "started_at_unix_ms": job.started_at_unix_ms,
        "finished_at_unix_ms": job.finished_at_unix_ms,
        "cleanup_outcome": job.cleanup_outcome,
    })
}

fn unix_millis(time: SystemTime) -> u64 {
    time.duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
        .try_into()
        .unwrap_or(u64::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex as StdMutex;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use talos_core::background_job::{BACKGROUND_PROCESS_EVENT_CAPACITY, BackgroundProcessExit};

    struct CountingLauncher(Arc<AtomicUsize>);

    #[async_trait]
    impl BackgroundJobLauncher for CountingLauncher {
        async fn launch(
            self: Box<Self>,
        ) -> Result<talos_core::background_job::LaunchedBackgroundJob, String> {
            self.0.fetch_add(1, Ordering::SeqCst);
            Err("launcher must not run".to_owned())
        }
    }

    struct TestControl {
        events: StdMutex<Option<mpsc::Sender<BackgroundProcessEvent>>>,
        terminate_count: AtomicUsize,
    }

    #[async_trait]
    impl BackgroundProcessControl for TestControl {
        async fn terminate(&self) -> Result<(), String> {
            self.terminate_count.fetch_add(1, Ordering::SeqCst);
            if let Some(sender) = self
                .events
                .lock()
                .expect("events lock is not poisoned")
                .take()
            {
                let _ = sender.try_send(BackgroundProcessEvent::Exited(BackgroundProcessExit {
                    code: Some(1),
                    success: false,
                }));
            }
            Ok(())
        }

        async fn force_terminate(&self) -> Result<(), String> {
            self.terminate().await
        }
    }

    struct HangingLauncher;

    #[async_trait]
    impl BackgroundJobLauncher for HangingLauncher {
        async fn launch(
            self: Box<Self>,
        ) -> Result<talos_core::background_job::LaunchedBackgroundJob, String> {
            let (sender, receiver) = mpsc::channel(BACKGROUND_PROCESS_EVENT_CAPACITY);
            let control = Arc::new(TestControl {
                events: StdMutex::new(Some(sender)),
                terminate_count: AtomicUsize::new(0),
            });
            Ok(talos_core::background_job::LaunchedBackgroundJob {
                control,
                events: receiver,
            })
        }
    }

    async fn launch_hanging(
        supervisor: &BackgroundJobSupervisor,
        timeout: Duration,
    ) -> BackgroundJobId {
        let permit = supervisor
            .reserve(BackgroundJobRequest {
                tool_name: "bash".to_owned(),
                timeout,
            })
            .await
            .expect("background job reservation succeeds");
        let id = supervisor
            .inner
            .state
            .lock()
            .expect("supervisor state lock is not poisoned")
            .jobs
            .keys()
            .next()
            .expect("reserved job is present")
            .clone();
        let result = permit.launch(Box::new(HangingLauncher)).await;
        assert!(!result.is_error, "hanging launcher should be admitted");
        id
    }

    #[test]
    fn retained_chunk_fields_remain_available_for_process_tool_follow_up() {
        let chunk = RetainedChunk {
            cursor: 3,
            stream: BackgroundOutputStream::Stderr,
            bytes: b"err".to_vec(),
            captured_at_unix_ms: 7,
        };
        assert_eq!(chunk.cursor, 3);
        assert_eq!(chunk.stream, BackgroundOutputStream::Stderr);
        assert_eq!(chunk.captured_at_unix_ms, 7);
    }

    #[tokio::test]
    async fn process_terminal_observation_requires_model_scope_and_confirmation() {
        use crate::background_consumption::{Consumption, OBSERVATION, ToolObservation};
        let (tx, _rx) = mpsc::unbounded_channel();
        let supervisor = BackgroundJobSupervisor::new(tx, "fixture".into(), 1);
        supervisor.enable_completions(1).expect("enable");
        let id = BackgroundJobId::new("job_observed");
        supervisor.inject_completion_for_test(id.clone());
        let evidence = Consumption::default();
        assert!(!supervisor.process_status(id.as_str()).is_error);
        evidence.confirm_request(&["host".into()]);
        assert!(evidence.confirmed().is_empty());
        OBSERVATION
            .scope(
                ToolObservation {
                    consumption: evidence.clone(),
                    call_id: "model".into(),
                },
                async {
                    assert!(!supervisor.process_status(id.as_str()).is_error);
                },
            )
            .await;
        assert!(evidence.confirmed().is_empty());
        assert!(supervisor.pending_completion().is_some());
        evidence.confirm_request(&["model".into()]);
        assert_eq!(evidence.confirmed(), vec![id]);
        assert!(
            supervisor.pending_completion().is_some(),
            "observation cannot retire before turn commit"
        );
    }

    #[tokio::test]
    async fn terminal_read_and_status_refuse_when_consumption_evidence_is_full() {
        use crate::background_consumption::{
            Consumption, OBSERVATION, ToolObservation, observe_terminal,
        };
        let (tx, _rx) = mpsc::unbounded_channel();
        let supervisor = BackgroundJobSupervisor::new(tx, "fixture".into(), 1);
        supervisor.enable_completions(1).expect("enable");
        let id = BackgroundJobId::new("job_capacity");
        supervisor.inject_completion_for_test(id.clone());
        let evidence = Consumption::default();
        for index in 0..128 {
            let call = format!("consumed-{index}");
            OBSERVATION
                .scope(
                    ToolObservation {
                        consumption: evidence.clone(),
                        call_id: call.clone(),
                    },
                    async {
                        observe_terminal(&BackgroundJobId::new(format!("job-{index}")))
                            .expect("capacity");
                    },
                )
                .await;
            evidence.confirm_request(&[call]);
        }
        for read in [false, true] {
            let result = OBSERVATION
                .scope(
                    ToolObservation {
                        consumption: evidence.clone(),
                        call_id: "overflow".into(),
                    },
                    async {
                        if read {
                            supervisor.process_read(id.as_str(), 0, 4096, 0).await
                        } else {
                            supervisor.process_status(id.as_str())
                        }
                    },
                )
                .await;
            assert!(result.is_error);
            assert!(result.content.contains("capacity reached"));
            assert!(
                !result.content.contains("job_capacity"),
                "terminal payload not disclosed without custody"
            );
        }
        assert_eq!(evidence.confirmed().len(), 128);
        assert_eq!(supervisor.pending_completion().expect("pending").0, id);
        assert!(
            !supervisor.process_status(id.as_str()).is_error,
            "host inspection needs no model-consumption evidence"
        );
    }

    #[tokio::test]
    async fn cancel_status_fallback_does_not_record_consumption() {
        use crate::background_consumption::{Consumption, OBSERVATION, ToolObservation};
        let (tx, _rx) = mpsc::unbounded_channel();
        let supervisor = BackgroundJobSupervisor::new(tx, "fixture".into(), 1);
        supervisor.enable_completions(1).expect("enable");
        let id = BackgroundJobId::new("job_cancel_status");
        supervisor.inject_completion_for_test(id.clone());
        supervisor
            .inner
            .state
            .lock()
            .expect("lock")
            .jobs
            .get_mut(&id)
            .expect("job")
            .cancel_token = None;
        let evidence = Consumption::default();
        OBSERVATION
            .scope(
                ToolObservation {
                    consumption: evidence.clone(),
                    call_id: "cancel-call".into(),
                },
                async {
                    assert!(!supervisor.process_cancel(id.as_str(), 0).await.is_error);
                },
            )
            .await;
        evidence.confirm_request(&["cancel-call".into()]);
        assert!(evidence.confirmed().is_empty());
        assert!(supervisor.pending_completion().is_some());
    }

    #[tokio::test]
    async fn confirmed_consumption_retires_pending_but_not_running() {
        let (tx, _rx) = mpsc::unbounded_channel();
        let supervisor = BackgroundJobSupervisor::new(tx, "fixture".into(), 1);
        supervisor.enable_completions(1).expect("enable");
        let pending = BackgroundJobId::new("job_pending");
        let running = BackgroundJobId::new("job_running");
        supervisor.inject_completion_for_test(pending.clone());
        supervisor.inject_completion_for_test(running.clone());
        assert!(supervisor.start_completion(&running));
        supervisor.consume_completions(&[pending.clone(), running.clone()]);
        assert_eq!(supervisor.completion_count_for_test(), 1);
        assert!(supervisor.pending_completion().is_none());
        supervisor.consume_completions(&[pending, running.clone()]);
        assert_eq!(supervisor.completion_count_for_test(), 1);
        supervisor.retire_completion(&running);
        assert_eq!(supervisor.completion_count_for_test(), 0);
    }

    #[tokio::test]
    async fn session_rebinding_discards_pending_completion() {
        let (tx, _rx) = mpsc::unbounded_channel();
        let supervisor = BackgroundJobSupervisor::new(tx, "original".into(), 1);
        supervisor.enable_completions(1).expect("enable");
        let old = BackgroundJobId::new("job_old");
        supervisor.inject_completion_for_test(old.clone());
        assert!(supervisor.pending_completion().is_some());
        supervisor.set_identity("replacement".into(), 2);
        assert!(supervisor.pending_completion().is_none());
        assert!(!supervisor.start_completion(&old));
        // A delayed duplicate cannot revive the old identity.
        supervisor.terminalize(
            &old,
            BackgroundJobState::Completed,
            Some(0),
            BackgroundCleanupOutcome::Natural,
            None,
        );
        assert!(supervisor.pending_completion().is_none());
        supervisor.inject_completion_for_test(BackgroundJobId::new("job_new"));
        assert_eq!(
            supervisor
                .pending_completion()
                .expect("new pending")
                .0
                .as_str(),
            "job_new"
        );
    }

    #[tokio::test]
    async fn completion_notification_retains_custody_until_actor_retirement() {
        let (tx, _rx) = mpsc::unbounded_channel();
        let supervisor = BackgroundJobSupervisor::new(tx, "fixture".into(), 1);
        supervisor.enable_completions(1).expect("enable");
        let id = BackgroundJobId::new("job_fixture");
        {
            let mut state = supervisor.inner.state.lock().expect("lock");
            assert!(
                state
                    .completions
                    .as_mut()
                    .expect("slots")
                    .reserve(id.clone())
            );
            state.jobs.insert(
                id.clone(),
                JobRecord::starting(id.clone(), "exec".into(), "fixture".into(), 0),
            );
            state.active = 1;
        }
        supervisor.terminalize(
            &id,
            BackgroundJobState::Completed,
            Some(0),
            BackgroundCleanupOutcome::Natural,
            None,
        );
        tokio::time::timeout(
            Duration::from_secs(1),
            supervisor.completion_notify().notified(),
        )
        .await
        .expect("stored wakeup");
        assert_eq!(supervisor.pending_completion().expect("pending").0, id);
        assert!(supervisor.start_completion(&id));
        supervisor.invalidate_completions();
        assert!(supervisor.pending_completion().is_none());
        supervisor.retire_completion(&id);
        supervisor.retire_completion(&id);
        let state = supervisor.inner.state.lock().expect("lock");
        assert!(
            state.jobs.contains_key(&id),
            "output retention is independent"
        );
    }

    #[test]
    fn shutdown_observes_last_broadcast_during_state_check() {
        use std::future::Future;
        use std::task::{Context, Poll, Waker};

        let changed = Notify::new();
        let mut completed = false;
        let mut waiter = std::pin::pin!(wait_for_shutdown_state(&changed, || {
            let observed = completed;
            if !completed {
                completed = true;
                changed.notify_waiters();
            }
            observed.then_some(())
        }));
        assert_eq!(
            waiter
                .as_mut()
                .poll(&mut Context::from_waker(Waker::noop())),
            Poll::Ready(())
        );
    }

    #[tokio::test]
    async fn shutdown_fence_waits_for_in_flight_launch_before_closing_admission() {
        let (event_tx, _event_rx) = mpsc::unbounded_channel();
        let supervisor = BackgroundJobSupervisor::new(event_tx, "session".to_owned(), 1);
        {
            let mut state = supervisor
                .inner
                .state
                .lock()
                .expect("supervisor state lock is not poisoned");
            state.shutdown_requested = true;
            state.launching = 1;
        }

        let waiter = {
            let supervisor = supervisor.clone();
            tokio::spawn(async move { supervisor.close_admission_after_launches().await })
        };
        tokio::task::yield_now().await;
        assert!(
            !supervisor
                .inner
                .state
                .lock()
                .expect("supervisor state lock is not poisoned")
                .closing
        );

        supervisor
            .inner
            .state
            .lock()
            .expect("supervisor state lock is not poisoned")
            .launching = 0;
        supervisor.inner.state_changed.notify_waiters();
        waiter.await.expect("shutdown waiter completes");
        assert!(
            supervisor
                .inner
                .state
                .lock()
                .expect("supervisor state lock is not poisoned")
                .closing
        );
    }

    #[tokio::test]
    async fn process_read_advances_cursor_without_repeating_chunks() {
        let (event_tx, _event_rx) = mpsc::unbounded_channel();
        let supervisor = BackgroundJobSupervisor::new(event_tx, "session".to_owned(), 1);
        let id = BackgroundJobId::new("job_test");
        let mut job = JobRecord::starting(
            id.clone(),
            "bash".to_owned(),
            "background:bash:test".to_owned(),
            1,
        );
        job.state = BackgroundJobState::Running;
        job.push_output(BackgroundOutputChunk {
            stream: BackgroundOutputStream::Stdout,
            bytes: b"one".to_vec(),
            captured_at: SystemTime::UNIX_EPOCH,
        });
        job.push_output(BackgroundOutputChunk {
            stream: BackgroundOutputStream::Stderr,
            bytes: b"two".to_vec(),
            captured_at: SystemTime::UNIX_EPOCH,
        });
        supervisor
            .inner
            .state
            .lock()
            .expect("supervisor state lock is not poisoned")
            .jobs
            .insert(id, job);

        let first = supervisor
            .process_action(
                ProcessAction::Read,
                Some("job_test"),
                Some(0),
                Some(3),
                None,
            )
            .await;
        let first: serde_json::Value =
            serde_json::from_str(&first.content).expect("first read response is JSON");
        assert_eq!(first["events"][0]["text"], "one");
        assert_eq!(first["next_cursor"], 3);

        let second = supervisor
            .process_action(
                ProcessAction::Read,
                Some("job_test"),
                Some(3),
                Some(3),
                None,
            )
            .await;
        let second: serde_json::Value =
            serde_json::from_str(&second.content).expect("second read response is JSON");
        assert_eq!(second["events"][0]["text"], "two");
        assert_eq!(second["next_cursor"], 6);
    }

    #[tokio::test]
    async fn process_read_resumes_inside_a_large_chunk_without_repeating_bytes() {
        let (event_tx, _event_rx) = mpsc::unbounded_channel();
        let supervisor = BackgroundJobSupervisor::new(event_tx, "session".to_owned(), 1);
        let id = BackgroundJobId::new("job_large");
        let mut job = JobRecord::starting(
            id.clone(),
            "bash".to_owned(),
            "background:bash:test".to_owned(),
            1,
        );
        job.state = BackgroundJobState::Running;
        job.push_output(BackgroundOutputChunk {
            stream: BackgroundOutputStream::Stdout,
            bytes: b"abcdef".to_vec(),
            captured_at: SystemTime::UNIX_EPOCH,
        });
        supervisor
            .inner
            .state
            .lock()
            .expect("supervisor state lock is not poisoned")
            .jobs
            .insert(id, job);

        let first = supervisor
            .process_action(
                ProcessAction::Read,
                Some("job_large"),
                Some(0),
                Some(2),
                None,
            )
            .await;
        let first: serde_json::Value =
            serde_json::from_str(&first.content).expect("first read response is JSON");
        assert_eq!(first["events"][0]["text"], "ab");
        assert_eq!(first["next_cursor"], 2);
        assert_eq!(first["partial"], true);

        let second = supervisor
            .process_action(
                ProcessAction::Read,
                Some("job_large"),
                first["next_cursor"].as_u64(),
                Some(2),
                None,
            )
            .await;
        let second: serde_json::Value =
            serde_json::from_str(&second.content).expect("second read response is JSON");
        assert_eq!(second["events"][0]["text"], "cd");
        assert_eq!(second["next_cursor"], 4);
    }

    #[tokio::test]
    async fn process_read_clamps_evicted_cursor_and_single_read_to_32_kib() {
        let (event_tx, _event_rx) = mpsc::unbounded_channel();
        let supervisor = BackgroundJobSupervisor::new(event_tx, "session".to_owned(), 1);
        let id = BackgroundJobId::new("job_evicted");
        let mut job = JobRecord::starting(
            id.clone(),
            "bash".to_owned(),
            "background:bash:test".to_owned(),
            1,
        );
        job.state = BackgroundJobState::Running;
        job.next_cursor = 10;
        job.push_output(BackgroundOutputChunk {
            stream: BackgroundOutputStream::Stdout,
            bytes: vec![b'x'; 40 * 1024],
            captured_at: SystemTime::UNIX_EPOCH,
        });
        supervisor
            .inner
            .state
            .lock()
            .expect("supervisor state lock is not poisoned")
            .jobs
            .insert(id, job);

        let result = supervisor
            .process_action(
                ProcessAction::Read,
                Some("job_evicted"),
                Some(0),
                Some(usize::MAX),
                None,
            )
            .await;
        let value: serde_json::Value =
            serde_json::from_str(&result.content).expect("read response is JSON");
        assert_eq!(value["dropped_before"], 10);
        assert_eq!(value["events"][0]["cursor"], 10);
        assert_eq!(value["next_cursor"], 10 + 32 * 1024);
        assert_eq!(
            value["events"][0]["text"]
                .as_str()
                .expect("output text is a string")
                .len(),
            32 * 1024
        );
    }

    #[tokio::test]
    async fn cancel_before_permit_commit_executes_zero_launchers() {
        let (event_tx, _event_rx) = mpsc::unbounded_channel();
        let supervisor = BackgroundJobSupervisor::new(event_tx, "session".to_owned(), 1);
        let permit = supervisor
            .reserve(BackgroundJobRequest {
                tool_name: "bash".to_owned(),
                timeout: Duration::from_secs(5),
            })
            .await
            .expect("background job reservation succeeds");
        let id = supervisor
            .inner
            .state
            .lock()
            .expect("supervisor state lock is not poisoned")
            .jobs
            .keys()
            .next()
            .expect("reserved job is present")
            .clone();
        supervisor.process_cancel(id.as_str(), 0).await;
        let launches = Arc::new(AtomicUsize::new(0));
        let result = permit
            .launch(Box::new(CountingLauncher(launches.clone())))
            .await;
        assert!(!result.is_error);
        assert_eq!(launches.load(Ordering::SeqCst), 0);
        assert_eq!(
            supervisor
                .inner
                .state
                .lock()
                .expect("supervisor state lock is not poisoned")
                .launching,
            0
        );
    }

    #[tokio::test]
    async fn process_cancel_marks_starting_job_without_launching_it() {
        let (event_tx, _event_rx) = mpsc::unbounded_channel();
        let supervisor = BackgroundJobSupervisor::new(event_tx, "session".to_owned(), 1);
        let id = BackgroundJobId::new("job_starting");
        let job = JobRecord::starting(
            id.clone(),
            "bash".to_owned(),
            "background:bash:test".to_owned(),
            1,
        );
        supervisor
            .inner
            .state
            .lock()
            .expect("supervisor state lock is not poisoned")
            .jobs
            .insert(id, job);

        let result = supervisor
            .process_action(
                ProcessAction::Cancel,
                Some("job_starting"),
                None,
                None,
                None,
            )
            .await;
        let result: serde_json::Value =
            serde_json::from_str(&result.content).expect("cancel response is JSON");
        assert_eq!(result["state"], "starting");
        assert_eq!(result["cancellation_requested"], true);
        assert!(
            supervisor
                .inner
                .state
                .lock()
                .expect("supervisor state lock is not poisoned")
                .jobs
                .get(&BackgroundJobId::new("job_starting"))
                .expect("starting job remains present")
                .cancel_token
                .as_ref()
                .expect("starting job has a cancellation token")
                .is_cancelled()
        );
    }

    #[tokio::test]
    async fn supervisor_timeout_requests_tree_cleanup_and_terminalizes() {
        let (event_tx, _event_rx) = mpsc::unbounded_channel();
        let supervisor = BackgroundJobSupervisor::new(event_tx, "session".to_owned(), 1);
        let id = launch_hanging(&supervisor, Duration::from_millis(20)).await;
        tokio::time::sleep(Duration::from_millis(100)).await;
        let status = supervisor.process_status(id.as_str());
        let status: serde_json::Value =
            serde_json::from_str(&status.content).expect("status response is JSON");
        assert_eq!(status["state"], "timed_out");
        assert_eq!(status["cleanup_outcome"], "terminated");
    }

    #[tokio::test]
    async fn supervisor_cancel_requests_tree_cleanup_and_terminalizes() {
        let (event_tx, _event_rx) = mpsc::unbounded_channel();
        let supervisor = BackgroundJobSupervisor::new(event_tx, "session".to_owned(), 1);
        let id = launch_hanging(&supervisor, Duration::from_secs(5)).await;
        let status = supervisor.process_cancel(id.as_str(), 5_000).await;
        let status: serde_json::Value =
            serde_json::from_str(&status.content).expect("status response is JSON");
        assert_eq!(status["state"], "cancelled");
        assert_eq!(status["cleanup_outcome"], "terminated");
    }

    #[tokio::test]
    async fn supervisor_shutdown_requests_tree_cleanup_before_finalizer_returns() {
        let (event_tx, _event_rx) = mpsc::unbounded_channel();
        let supervisor = BackgroundJobSupervisor::new(event_tx, "session".to_owned(), 1);
        let id = launch_hanging(&supervisor, Duration::from_secs(5)).await;
        supervisor
            .finalize()
            .await
            .expect("supervisor finalization succeeds");
        let status = supervisor.process_status(id.as_str());
        let status: serde_json::Value =
            serde_json::from_str(&status.content).expect("status response is JSON");
        assert_eq!(status["state"], "cancelled");
        assert_eq!(status["cleanup_outcome"], "terminated");
    }

    #[tokio::test]
    async fn process_unknown_job_does_not_reveal_foreign_state() {
        let (event_tx, _event_rx) = mpsc::unbounded_channel();
        let supervisor = BackgroundJobSupervisor::new(event_tx, "session".to_owned(), 1);
        let result = supervisor
            .process_action(ProcessAction::Status, Some("job_foreign"), None, None, None)
            .await;
        assert!(result.is_error);
        assert_eq!(result.content, "unknown background job");
    }
}
