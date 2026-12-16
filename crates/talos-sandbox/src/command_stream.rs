//! Fixed-size diagnostic capture shared by the Unix and Windows supervisors.

/// A byte buffer retaining a prefix and a rolling suffix. No allocation until
/// data arrives. Each incoming byte is copied at most once during collection.
#[derive(Default)]
pub struct CommandStream {
    bytes: Vec<u8>,
    next: usize,
    prefix_only: bool,
    limit: usize,
}

impl CommandStream {
    /// Retain up to `limit` bytes. Prefix mode preserves pipeline input.
    pub fn new(limit: usize, prefix_only: bool) -> Self {
        Self {
            limit,
            prefix_only,
            ..Self::default()
        }
    }

    /// Append a chunk, overwriting only the suffix on overflow.
    pub fn push(&mut self, chunk: &[u8]) {
        let limit = self.limit;
        let take = chunk.len().min(limit.saturating_sub(self.bytes.len()));
        self.bytes.extend_from_slice(&chunk[..take]);
        let rest = &chunk[take..];
        if self.prefix_only || rest.is_empty() || limit < 2 {
            return;
        }
        let tail = &mut self.bytes[limit.div_ceil(2)..limit];
        if rest.len() >= tail.len() {
            tail.copy_from_slice(&rest[rest.len() - tail.len()..]);
            self.next = 0;
        } else {
            let first = rest.len().min(tail.len() - self.next);
            tail[self.next..self.next + first].copy_from_slice(&rest[..first]);
            tail[..rest.len() - first].copy_from_slice(&rest[first..]);
            self.next = (self.next + rest.len()) % tail.len();
        }
    }

    /// Return the prefix followed by the suffix in arrival order. The split
    /// on overflow is at ceil(limit / 2). Report the omitted byte count to
    /// consumers before rendering these two regions as text.
    pub fn into_bytes(mut self) -> Vec<u8> {
        if self.next > 0 {
            let head = self.bytes.len().div_ceil(2);
            self.bytes[head..].rotate_left(self.next);
        }
        self.bytes
    }

    #[cfg(any(unix, test))]
    pub(crate) fn len(&self) -> usize {
        self.bytes.len()
    }
}

/// Byte ranges in a rendered exec, Bash or PowerShell result, recorded before
/// passing the result to hooks. These ranges never describe pipeline input.
#[derive(Debug, Clone)]
pub struct CommandStep {
    /// Zero-based pipe index, when the step is part of a pipeline.
    pub pipe: Option<usize>,
    /// Zero-based step index in this command or pipe.
    pub index: usize,
    /// Exit code when available. Termination by signal can also leave it absent.
    pub exit_code: Option<i32>,
    /// True only when the supervisor observed a timeout.
    pub timed_out: bool,
    /// Byte range of rendered standard output.
    pub stdout: std::ops::Range<usize>,
    /// Byte range of rendered standard error.
    pub stderr: std::ops::Range<usize>,
    /// Source bytes discarded during capture, stdout then stderr.
    pub lost: [usize; 2],
}

tokio::task_local! {
    static STEPS: std::cell::RefCell<Vec<CommandStep>>;
}

/// Observe only this invocation's step boundaries. Nested calls, cancellation
/// and spawned processes cannot share this scope. Consumers must verify the
/// built-in producer and unchanged result before using the offsets.
pub async fn observe_command_steps<F: std::future::Future>(
    call: F,
) -> (F::Output, Vec<CommandStep>) {
    STEPS
        .scope(Default::default(), async {
            let result = call.await;
            (result, STEPS.with(std::cell::RefCell::take))
        })
        .await
}

/// Publish the ordered steps after the entire command report is assembled.
/// Standalone executions without an observer retain only their normal text.
pub fn record_command_steps(steps: Vec<CommandStep>) {
    let _ = STEPS.try_with(|out| out.replace(steps));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diagnostics_are_independent_of_read_boundaries_and_pipe_data_is_unchanged() {
        let input: Vec<u8> = (0..251).collect();
        for limit in [0, 1, 2, 3, 8, 17, 250, 251, 252] {
            for chunk in [1, 2, 3, 4, 7, 25, 251] {
                let mut stream = CommandStream::new(limit, false);
                let mut pipe = CommandStream::new(limit, true);
                for bytes in input.chunks(chunk) {
                    stream.push(bytes);
                    pipe.push(bytes);
                    assert!(stream.len() <= limit);
                }
                let kept = limit.min(input.len());
                let expected =
                    [&input[..kept.div_ceil(2)], &input[input.len() - kept / 2..]].concat();
                assert_eq!(stream.into_bytes(), expected);
                assert_eq!(pipe.into_bytes(), input[..kept]);
            }
        }
    }
}
