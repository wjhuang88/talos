//! One latest revision per attempt. Retention also applies on recovery.

use super::*;

pub(super) const MAX_BYTES: usize = 1024 * 1024;

pub(super) fn settings(scope: Scope, limits: Retention) -> Result<(), TraceError> {
    if scope.account.is_nil()
        || scope.run.is_nil()
        || !(1..=1024).contains(&limits.max_attempts)
        || !(2048..=MAX_BYTES).contains(&(limits.max_bytes as usize))
        || !(1..=2_592_000_000).contains(&limits.max_age_ms)
    {
        return Err(TraceError::Invalid);
    }
    Ok(())
}

pub(super) fn fresh(event: &TraceEvent, now: u64, limits: Retention) -> bool {
    now.checked_sub(event.updated_ms)
        .is_some_and(|age| age < limits.max_age_ms)
}

pub(super) fn size(event: &TraceEvent) -> usize {
    serde_json::to_vec(event).map_or(MAX_BYTES + 1, |bytes| bytes.len())
}

pub(super) fn trim(report: &mut TraceReport, now: u64) -> usize {
    let bytes = report.events.iter().map(size).sum();
    trim_window(report, now, bytes)
}

// Count the envelope and commas exactly. A live run updates the encoded
// event total incrementally so the failure barrier does not re-encode
// hundreds of previous attempts on the host executor.
pub(super) fn trim_window(report: &mut TraceReport, now: u64, mut bytes: usize) -> usize {
    let limits = report.retention;
    let mut events = std::mem::take(&mut report.events);
    // Recount the smaller side on mass expiry. An open operation has
    // separate live state and may report a later result for the same attempt.
    let kept = events.iter().filter(|e| fresh(e, now, limits)).count();
    let recount = kept < events.len() - kept;
    events.retain(|e| {
        if fresh(e, now, limits) {
            return true;
        }
        if !recount {
            bytes -= size(e);
        }
        if report.state != RunState::Recording || !running(e) {
            report.evicted += 1;
        }
        false
    });
    if recount {
        bytes = events.iter().map(size).sum();
    }

    // Keep the newest update and prefer the last failure and its lead-in
    // over subsequent routine successes. No pinned data bypasses a limit.
    while events.len() > 1 {
        let envelope = serde_json::to_vec(&*report).map_or(MAX_BYTES, |json| json.len());
        if events.len() <= usize::from(limits.max_attempts)
            && envelope + bytes + events.len() - 1 <= limits.max_bytes as usize
        {
            break;
        }
        let older = &events[..events.len() - 1];
        let victim = if events.last().is_some_and(|e| e.cause.is_none())
            && let Some(failed) = older.iter().rposition(|e| e.cause.is_some())
            && failed + 1 < older.len()
        {
            failed + 1
        } else {
            older.iter().position(|e| e.cause.is_none()).unwrap_or(0)
        };
        bytes -= size(&events.remove(victim));
        report.evicted += 1;
    }
    report.events = events;
    bytes
}

pub(super) fn interrupt(report: &mut TraceReport, source: Interruption) -> Option<TraceEvent> {
    report.state = RunState::Interrupted;
    let last = report.events.last_mut()?;
    if matches!(last.capture, CaptureState::Pending(_)) {
        last.capture = CaptureState::Missing(Missing::Interrupted);
    } else if running(last) {
        if last.delivery == Delivery::Unsent {
            last.delivery = Delivery::Unrecorded;
        }
    } else {
        return None;
    }
    // Recording always reserves one revision. A projection never renews age.
    report.sequence += 1;
    last.sequence = report.sequence;
    last.interruption = Some(source);
    Some(*last)
}

fn valid_event(e: &TraceEvent, state: RunState, last: bool) -> bool {
    if e.step == 0
        || e.attempt == 0
        || e.parent.is_some_and(|p| p == 0 || p >= e.step)
        || e.link.is_some_and(|link| link.session.is_nil())
    {
        return false;
    }
    let interrupted = e.interruption.is_some();
    if interrupted && (!last || state != RunState::Interrupted) {
        return false;
    }
    if e.cause.is_none() {
        return e.capture == CaptureState::Disabled
            && match e.delivery {
                Delivery::Confirmed => !interrupted,
                Delivery::Rejected => false,
                Delivery::Unsent => last && state == RunState::Recording,
                Delivery::Unrecorded => interrupted,
                Delivery::DispatchedUnknown => {
                    last && (state == RunState::Recording || interrupted)
                }
            };
    }
    if interrupted && e.capture != CaptureState::Missing(Missing::Interrupted) {
        return false;
    }
    matches!(
        e.delivery,
        Delivery::Rejected | Delivery::Unsent | Delivery::DispatchedUnknown
    ) && match e.capture {
        CaptureState::Pending(_) => last && state == RunState::Recording,
        CaptureState::Collected(item) => worker::safe_kind(item).is_some(),
        _ => true,
    }
}

// A revision is required for begin, each observed hook, dispatch, the
// terminal update and any completed collection. Denial can be immediate
// or returned by an authorized collector after a pending update.
fn revisions(e: &TraceEvent) -> (u64, u64) {
    let hooks = match e.hook {
        None => 0,
        Some(HookFact::Proposed) => 1,
        _ => 2,
    };
    let sent = !matches!(e.delivery, Delivery::Unsent | Delivery::Unrecorded);
    let ended = e.cause.is_some() || e.delivery == Delivery::Confirmed || e.interruption.is_some();
    let captured = match e.capture {
        CaptureState::Disabled
        | CaptureState::Pending(_)
        | CaptureState::Missing(Missing::Denied) => 0,
        _ => 1,
    };
    let min = 1 + hooks + u64::from(sent) + u64::from(ended) + captured;
    (
        min,
        min + u64::from(e.capture == CaptureState::Missing(Missing::Denied)),
    )
}

// Maximum possible attempts after the retained predecessor through the
// given step. Only a failure permits retries of the predecessor itself.
fn remaining_attempts(previous: Option<&TraceEvent>, through: u64) -> u64 {
    let steps = through - previous.map_or(0, |p| p.step);
    let retries = previous
        .filter(|p| p.cause.is_some())
        .map_or(0, |p| u32::MAX - p.attempt);
    steps
        .saturating_mul(u64::from(u32::MAX))
        .saturating_add(u64::from(retries))
}

pub(super) fn decode(scope: Scope, bytes: &[u8]) -> Result<TraceReport, TraceError> {
    let bad = TraceError::Corrupt;
    let report: TraceReport = serde_json::from_slice(bytes).map_err(|_| bad)?;
    settings(scope, report.retention).map_err(|_| bad)?;
    // Require the exact v1 encoding, including nullable fields. Reject
    // duplicate, unknown, omitted and non-canonical representations.
    if report.scope != scope
        || (report.state == RunState::Recording && report.sequence == u64::MAX)
        || report.dropped_updates > report.sequence
        || report.events.len() > usize::from(report.retention.max_attempts)
        || bytes.len() > report.retention.max_bytes as usize
        || serde_json::to_vec(&report).map_err(|_| bad)? != bytes
    {
        return Err(bad);
    }
    let mut previous: Option<&TraceEvent> = None;
    let mut fewest = 0;
    let mut most = 0;
    for (index, event) in report.events.iter().enumerate() {
        if event.scope != scope
            || event.sequence > report.sequence
            || !valid_event(event, report.state, index + 1 == report.events.len())
            || previous.is_some_and(|p| {
                p.sequence >= event.sequence
                    || p.link != event.link
                    || p.updated_ms > event.updated_ms
                    || p.step > event.step
                    || (p.step == event.step
                        && (p.parent != event.parent
                            || p.attempt >= event.attempt
                            || p.cause.is_none()))
            })
        {
            return Err(bad);
        }
        let prior = previous.filter(|p| p.step == event.step);
        let skipped = u64::from(event.attempt - prior.map_or(0, |p| p.attempt) - 1);
        let delta = event.sequence - previous.map_or(0, |p| p.sequence);
        let (min, max) = revisions(event);
        // Every evicted predecessor cost at least begin + failure and at
        // most six revisions. Within one step we know exactly how many.
        let lower = delta.saturating_sub(max).div_ceil(6).max(skipped);
        let available = if prior.is_some() {
            skipped
        } else {
            remaining_attempts(previous, event.step - 1).saturating_add(skipped)
        };
        let upper = (delta.checked_sub(min).ok_or(bad)? / 2).min(available);
        if lower > upper {
            return Err(bad);
        }
        fewest += lower;
        most += upper;
        previous = Some(event);
    }
    // A clock rollback can remove a suffix. A still-open attempt can
    // contribute up to four updates without evicting a completed attempt.
    let tail = report.sequence - previous.map_or(0, |p| p.sequence);
    if tail != 0
        && previous.is_some_and(|e| {
            running(e) || e.interruption.is_some() || matches!(e.capture, CaptureState::Pending(_))
        })
    {
        return Err(bad);
    }
    let open = if report.state == RunState::Finished {
        0
    } else {
        4
    };
    let available = remaining_attempts(previous, u64::MAX);
    if tail > available.saturating_mul(6) {
        return Err(bad);
    }
    fewest += tail.saturating_sub(open).div_ceil(6);
    most += (tail / 2).min(available);
    if !(fewest..=most).contains(&report.evicted) {
        return Err(bad);
    }
    Ok(report)
}
