//! Strict finite SSE framing for the inactive hosted-search profile.

/// Invocation-wide event allowance and per-event joined data limit.
pub(super) struct SseLimits {
    pub(super) max_events: usize,
    pub(super) max_event_data_bytes: usize,
}

/// Content-free framing failures; no upstream event data is retained.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SseError {
    /// Invalid or unsupported framing.
    Malformed,
    /// An event was not terminated by a blank line.
    Truncated,
    /// The event allowance was exhausted.
    EventLimit,
    /// The joined event data would exceed its allowance.
    DataLimit,
    /// The consumer rejected an event.
    VisitorRejected,
}

struct Frame<'a> {
    event: Option<&'a str>,
    data: String,
    has_data: bool,
    touched: bool,
}

impl<'a> Frame<'a> {
    fn new() -> Self {
        Self {
            event: None,
            data: String::new(),
            has_data: false,
            touched: false,
        }
    }

    fn field(&mut self, line: &'a str, limit: usize) -> Result<(), SseError> {
        if line.contains('\r') || line.contains('\0') {
            return Err(SseError::Malformed);
        }
        if line.starts_with(':') {
            return Ok(());
        }
        if let Some(value) = line.strip_prefix("event:") {
            if self.event.is_some() {
                return Err(SseError::Malformed);
            }
            self.event = Some(value.strip_prefix(' ').unwrap_or(value));
            self.touched = true;
        } else if let Some(value) = line.strip_prefix("data:") {
            let value = value.strip_prefix(' ').unwrap_or(value);
            self.append_data(value, limit)?;
        } else if line == "data" {
            self.append_data("", limit)?;
        } else if line == "event" {
            if self.event.is_some() {
                return Err(SseError::Malformed);
            }
            self.event = Some("");
            self.touched = true;
        } else if !line.is_empty() {
            // This restricted profile has no resumption or retry fields. Unknown
            // fields are unsupported rather than silently accepted.
            return Err(SseError::Malformed);
        }
        Ok(())
    }

    fn append_data(&mut self, value: &str, limit: usize) -> Result<(), SseError> {
        let separator = if self.has_data { 1 } else { 0 };
        let next = self
            .data
            .len()
            .checked_add(separator)
            .and_then(|size| size.checked_add(value.len()))
            .ok_or(SseError::DataLimit)?;
        if next > limit {
            return Err(SseError::DataLimit);
        }
        if self.has_data {
            self.data.push('\n');
        }
        self.data.push_str(value);
        self.has_data = true;
        self.touched = true;
        Ok(())
    }

    fn dispatch<F>(&self, remaining: &mut usize, visit: &mut F) -> Result<(), SseError>
    where
        F: FnMut(Option<&str>, &str) -> Result<(), SseError>,
    {
        if self.has_data {
            *remaining = remaining.checked_sub(1).ok_or(SseError::EventLimit)?;
            visit(self.event, &self.data)?;
        }
        Ok(())
    }
}

/// Visit all data-bearing events in order, never stopping early on success.
/// The caller bounds input bytes and validates message type and correlation.
pub(super) fn visit_sse<F>(input: &str, limits: SseLimits, mut visit: F) -> Result<(), SseError>
where
    F: FnMut(Option<&str>, &str) -> Result<(), SseError>,
{
    let mut remaining = limits.max_events;
    let mut frame = Frame::new();
    // split_inclusive retains the distinction between a terminated blank
    // line and an unterminated last line. Bare CR is not a separator.
    for raw in input.split_inclusive('\n') {
        let Some(line) = raw.strip_suffix('\n') else {
            return Err(SseError::Truncated);
        };
        let line = line.strip_suffix('\r').unwrap_or(line);
        if line.is_empty() {
            if frame.touched && !frame.has_data {
                return Err(SseError::Malformed);
            }
            frame.dispatch(&mut remaining, &mut visit)?;
            frame = Frame::new();
        } else {
            // Reject a new data event before growing its buffer when no
            // event allowance remains. Comments are not data events.
            if remaining == 0 && (line.starts_with("data:") || line == "data") {
                return Err(SseError::EventLimit);
            }
            frame.field(line, limits.max_event_data_bytes)?;
        }
    }
    if frame.touched {
        return Err(SseError::Truncated);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    type Events = Vec<(Option<String>, String)>;

    fn collect(input: &str, limits: SseLimits) -> Result<Events, SseError> {
        let mut events = Vec::new();
        visit_sse(input, limits, |name, data| {
            events.push((name.map(str::to_owned), data.to_owned()));
            Ok(())
        })?;
        Ok(events)
    }

    fn strict(events: usize, bytes: usize) -> SseLimits {
        SseLimits {
            max_events: events,
            max_event_data_bytes: bytes,
        }
    }

    #[test]
    fn strict_crlf_lf_multiline_and_exact_limits() {
        let input = ":ping\r\n\r\nevent: message\r\ndata: é\r\ndata: b\r\n\r\ndata:  c\n\n";
        assert_eq!(
            collect(input, strict(2, 4)).expect("collect bounded events"),
            vec![(Some("message".into()), "é\nb".into()), (None, " c".into())]
        );
        assert_eq!(collect(input, strict(2, 3)), Err(SseError::DataLimit));
        assert_eq!(collect(input, strict(1, 4)), Err(SseError::EventLimit));
        assert_eq!(
            collect("data:\n\n", strict(1, 0)).expect("collect empty data event"),
            vec![(None, String::new())]
        );
        assert!(
            collect(":ping\n\n", strict(0, 0))
                .expect("parse heartbeat")
                .is_empty()
        );
    }

    #[test]
    fn strict_rejects_truncation_and_unsupported_fields() {
        for input in ["data:x", "data:x\n", "event: message\n"] {
            assert_eq!(collect(input, strict(4, 32)), Err(SseError::Truncated));
        }
        for input in [
            "id:1\ndata:x\n\n",
            "retry:1\n\n",
            "event:x\nevent:y\ndata:z\n\n",
            "event:x\n\n",
            "data:x\ry\n\n",
            "data:x\0\n\n",
        ] {
            assert_eq!(collect(input, strict(4, 32)), Err(SseError::Malformed));
        }
    }

    #[test]
    fn strict_visits_all_events_and_propagates_visitor_error() {
        let mut seen = 0;
        let result = visit_sse("data:x\n\ndata:y\n\ndata:z\n\n", strict(3, 1), |_, _| {
            seen += 1;
            if seen == 2 {
                Err(SseError::VisitorRejected)
            } else {
                Ok(())
            }
        });
        assert_eq!(seen, 2);
        assert_eq!(result, Err(SseError::VisitorRejected));
        let mut seen = 0;
        let result = visit_sse("data:x\n\ndata:y\n\n", strict(2, 1), |_, _| {
            seen += 1;
            Ok(())
        });
        assert_eq!(result, Ok(()));
        assert_eq!(seen, 2);
    }
}
