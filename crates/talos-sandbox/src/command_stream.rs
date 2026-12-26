//! Fixed-size diagnostic capture shared by the Unix and Windows supervisors.

/// A byte buffer retaining a prefix and a rolling suffix. No allocation until
/// data arrives. Only constant-size UTF-8 boundary evidence survives eviction.
#[derive(Default)]
pub struct CommandStream {
    bytes: Vec<u8>,
    next: usize,
    prefix_only: bool,
    limit: usize,
    gap: Gap,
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
        if rest.is_empty() {
            return;
        }
        if self.prefix_only || limit < 2 {
            self.gap.push(rest);
            return;
        }
        let tail = &mut self.bytes[limit.div_ceil(2)..limit];
        if rest.len() >= tail.len() {
            self.gap.push(&tail[self.next..]);
            self.gap.push(&tail[..self.next]);
            self.gap.push(&rest[..rest.len() - tail.len()]);
            tail.copy_from_slice(&rest[rest.len() - tail.len()..]);
            self.next = 0;
        } else {
            let first = rest.len().min(tail.len() - self.next);
            self.gap.push(&tail[self.next..self.next + first]);
            self.gap.push(&tail[..rest.len() - first]);
            tail[self.next..self.next + first].copy_from_slice(&rest[..first]);
            tail[..rest.len() - first].copy_from_slice(&rest[first..]);
            self.next = (self.next + rest.len()) % tail.len();
        }
    }

    /// Return the prefix followed by the suffix in arrival order. The split
    /// on overflow is at ceil(limit / 2). Report the omitted byte count to
    /// consumers before rendering these two regions as text.
    pub fn into_bytes(self) -> Vec<u8> {
        self.finish().bytes
    }

    /// Finalize raw capture and identify complete characters for diagnostics.
    pub fn finish(mut self) -> CapturedStream {
        let len = self.bytes.len();
        let mut head_end = len;
        let mut tail_start = len;
        if self.gap.len > 0 {
            let split = if self.prefix_only {
                len
            } else {
                len.div_ceil(2)
            };
            let (head, tail) = self.bytes.split_at_mut(split);
            tail.rotate_left(self.next);
            // For a short gap the same scalar may span both cuts. Include
            // adjacent retained bytes only as evidence, never as joined text.
            let n = self.gap.len.min(3);
            let left = crossing(head.iter(), self.gap.first[..n].iter().chain(tail.iter()));
            let right = crossing(
                head.iter().chain(self.gap.last[3 - n..].iter()),
                tail.iter(),
            );
            head_end = split - left.0;
            tail_start = split + right.1;
        }
        CapturedStream {
            bytes: self.bytes,
            total: len.saturating_add(self.gap.len),
            head_end,
            tail_start,
        }
    }

    #[cfg(any(unix, test))]
    pub(crate) fn len(&self) -> usize {
        self.bytes.len()
    }
}

// A scalar can have at most three bytes on either side of a cut. Never
// guess from a lead or continuation byte alone: malformed input stays visible.
#[derive(Default)]
struct Gap {
    first: [u8; 3],
    last: [u8; 3],
    len: usize,
}

impl Gap {
    fn push(&mut self, bytes: &[u8]) {
        let offset = self.len.min(3);
        let count = bytes.len().min(3 - offset);
        self.first[offset..offset + count].copy_from_slice(&bytes[..count]);
        let n = bytes.len().min(3);
        self.last.rotate_left(n);
        self.last[3 - n..].copy_from_slice(&bytes[bytes.len() - n..]);
        self.len = self.len.saturating_add(bytes.len());
    }
}

fn crossing<'a>(
    before: impl DoubleEndedIterator<Item = &'a u8>,
    after: impl Iterator<Item = &'a u8>,
) -> (usize, usize) {
    // NUL padding can never be part of a multibyte scalar.
    let mut window = [0; 6];
    for (slot, byte) in window[..3].iter_mut().rev().zip(before.rev()) {
        *slot = *byte;
    }
    for (slot, byte) in window[3..].iter_mut().zip(after) {
        *slot = *byte;
    }
    for left in 1..=3 {
        for right in 1..=4 - left {
            if let Ok(text) = std::str::from_utf8(&window[3 - left..3 + right])
                && text.chars().count() == 1
            {
                return (left, right);
            }
        }
    }
    (0, 0)
}

/// One bounded stream. Raw pipeline input and text diagnostics share storage.
#[derive(Debug)]
pub struct CapturedStream {
    bytes: Vec<u8>,
    total: usize,
    head_end: usize,
    tail_start: usize,
}

impl CapturedStream {
    /// Unmodified retained bytes. Only prefix mode is suitable for piping.
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// Source length before any truncation.
    pub fn total_bytes(&self) -> usize {
        self.total
    }

    /// Return independently decodable regions and omitted source bytes.
    /// Decode each region lossily to preserve evidence of malformed input.
    /// A complete stream is entirely in the first region with zero loss.
    pub fn text_parts(&self) -> (&[u8], &[u8], usize) {
        let head = &self.bytes[..self.head_end];
        let tail = &self.bytes[self.tail_start..];
        (head, tail, self.total - head.len() - tail.len())
    }
}

/// A supervised command with raw bytes and diagnostic boundaries for both pipes.
#[derive(Debug)]
pub struct CapturedCommand {
    /// Exit status observed by the supervisor.
    pub status: std::process::ExitStatus,
    /// Retained standard output.
    pub stdout: CapturedStream,
    /// Retained standard error.
    pub stderr: CapturedStream,
    /// Whether the deadline elapsed. Takes precedence over the exit status.
    pub timed_out: bool,
}

#[cfg(unix)]
impl CapturedCommand {
    pub(crate) fn into_output(self) -> std::process::Output {
        std::process::Output {
            status: self.status,
            stdout: self.stdout.bytes,
            stderr: self.stderr.bytes,
        }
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
    /// Source bytes omitted from text, including cut scalars, stdout then stderr.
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

    fn capture(input: &[u8], limit: usize, prefix: bool, chunk: usize) -> CapturedStream {
        let mut stream = CommandStream::new(limit, prefix);
        for part in input.chunks(chunk) {
            stream.push(part);
            assert!(stream.len() <= limit);
        }
        stream.finish()
    }

    #[test]
    fn every_utf8_cut_preserves_the_exact_raw_bytes_and_only_complete_text() {
        let input = "a中é🍏🚀字\r\n b🍎中";
        for prefix in [true, false] {
            for limit in 0..=input.len() + 1 {
                let kept = limit.min(input.len());
                let split = if prefix || kept == input.len() {
                    kept
                } else {
                    kept.div_ceil(2)
                };
                let suffix = input.len() - (kept - split);
                let raw = [&input.as_bytes()[..split], &input.as_bytes()[suffix..]].concat();
                let head = &input.as_bytes()[..input.floor_char_boundary(split)];
                let tail = &input.as_bytes()[input.ceil_char_boundary(suffix)..];
                for chunk in 1..=input.len() {
                    let result = capture(input.as_bytes(), limit, prefix, chunk);
                    assert_eq!(result.bytes(), raw);
                    assert_eq!(result.total_bytes(), input.len());
                    assert_eq!(
                        result.text_parts(),
                        (head, tail, input.len() - head.len() - tail.len()),
                        "limit={limit}, prefix={prefix}, chunk={chunk}"
                    );
                }
            }
        }
    }

    #[test]
    fn invalid_bytes_are_never_hidden_or_repaired_across_a_gap() {
        for chunk in 1..=8 {
            // Identical retained bytes, but only the first gap splits a real character.
            let valid = capture("🍏".as_bytes(), 3, false, chunk);
            let malformed = capture(b"\xf0\x9f!\x8f", 3, false, chunk);
            assert_eq!(valid.bytes(), malformed.bytes());
            assert_eq!(valid.text_parts(), (&[][..], &[][..], 4));
            assert_eq!(malformed.text_parts(), (&b"\xf0\x9f"[..], &b"\x8f"[..], 1));
            // Joining the two sides here would incorrectly manufacture a valid '中'.
            let separate = capture(b"\xe4\xb8!\xad", 3, false, chunk);
            assert_eq!(separate.text_parts(), (&b"\xe4\xb8"[..], &b"\xad"[..], 1));
            for bad in [
                b"\xe0\x80\x80",
                b"\xed\xa0\x80",
                b"\xff\x80\x80",
                b"\xf0\x90\x80",
            ] {
                for prefix in [true, false] {
                    for limit in 1..=bad.len() {
                        let stream = capture(bad, limit, prefix, chunk);
                        let (head, tail, lost) = stream.text_parts();
                        assert_eq!(lost, bad.len() - limit);
                        assert_eq!([head, tail].concat(), stream.bytes());
                    }
                }
            }
        }
    }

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
