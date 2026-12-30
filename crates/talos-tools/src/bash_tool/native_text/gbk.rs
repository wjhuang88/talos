//! Boundary evidence only for declared Python GBK bytes passed directly
//! to a standard handle. PowerShell's own writers still emit UTF-8.

use talos_sandbox::CapturedStream;

// A trail byte can also start the next character. Track the actual alignment
// before eviction instead of scanning backwards from a truncated suffix.
// One bit per suffix byte, at most 64 KiB per 1 MiB stream.
pub(crate) struct GbkCuts {
    head: usize,
    tail: usize,
    trail: Vec<u8>,
    seen: usize,
    lead: bool,
    head_cut: bool,
}

impl GbkCuts {
    pub(crate) fn new(limit: usize) -> Self {
        let tail = limit / 2;
        Self {
            head: limit - tail,
            tail,
            trail: vec![0; tail.div_ceil(8)],
            seen: 0,
            lead: false,
            head_cut: false,
        }
    }

    pub(crate) fn push(&mut self, chunk: &[u8]) {
        for &byte in chunk {
            let second = self.lead && matches!(byte, 0x40..=0x7e | 0x80..=0xfe);
            if self.seen == self.head {
                self.head_cut = second;
            }
            if self.tail != 0 {
                let i = self.seen % self.tail;
                let bit = 1 << (i % 8);
                let slot = &mut self.trail[i / 8];
                *slot = (*slot & !bit) | if second { bit } else { 0 };
            }
            self.lead = !second && matches!(byte, 0x81..=0xfe);
            self.seen = self.seen.saturating_add(1);
        }
    }

    pub(crate) fn finish(&self) -> Trim {
        let tail_cut = self.tail != 0 && {
            let i = self.seen % self.tail;
            self.trail[i / 8] & (1 << (i % 8)) != 0
        };
        Trim {
            head: usize::from(self.head_cut),
            tail: usize::from(tail_cut),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Trim {
    head: usize,
    tail: usize,
}

impl Trim {
    pub(in crate::bash_tool) fn append(
        self,
        output: &mut String,
        name: &str,
        stream: &CapturedStream,
    ) -> usize {
        if name == "stderr" {
            diagnostic_view(output, stream);
        }
        super::super::append_parts(
            output,
            name,
            stream.bytes().len(),
            self.parts(stream),
            |text, bytes| {
                for line in decode(bytes).lines() {
                    text.push_str(line);
                    text.push('\n');
                }
            },
        )
    }

    fn parts(self, stream: &CapturedStream) -> (&[u8], &[u8], usize) {
        let raw = stream.bytes();
        let omitted = stream.total_bytes() - raw.len();
        if omitted == 0 {
            return (raw, &[], 0);
        }
        let mid = raw.len().div_ceil(2);
        (
            &raw[..mid - self.head],
            &raw[mid + self.tail..],
            omitted + self.head + self.tail,
        )
    }
}

// A PowerShell launch error can reach the same handle without launching
// Python at all. Byte validity cannot establish who wrote it. Show bounded
// UTF-8 excerpts next to the declared rendering, never replace it or charge
// the capture gap twice. Keep the primary tail available in agent previews.
fn diagnostic_view(output: &mut String, stream: &CapturedStream) {
    let (head, tail, _) = stream.text_parts();
    let mut spans = [head, tail]
        .into_iter()
        .flat_map(|part| part.utf8_chunks())
        .map(|chunk| chunk.valid())
        .filter(|text| !text.is_ascii());
    let Some(first) = spans.next() else { return };
    const SIDE: usize = 320;
    let last = spans.last();
    output.push_str("[Same stderr, possible PowerShell UTF-8 diagnostics]\n");
    if last.is_none() && first.len() <= SIDE * 2 {
        output.push_str(first);
    } else {
        let last = last.unwrap_or(first);
        let start = first
            .find(|ch: char| !ch.is_ascii())
            .unwrap_or(0)
            .saturating_sub(SIDE / 2);
        let end = last.rfind(|ch: char| !ch.is_ascii()).unwrap_or(last.len()) + SIDE / 2;
        output.push_str(
            &first[first.ceil_char_boundary(start)..first.floor_char_boundary(start + SIDE)],
        );
        output.push_str("\n[...]\n");
        output.push_str(
            &last[last.ceil_char_boundary(end.saturating_sub(SIDE))..last.floor_char_boundary(end)],
        );
    }
    if !output.ends_with('\n') {
        output.push('\n');
    }
    output.push_str("[Same stderr, declared GBK]\n");
}

fn decode(bytes: &[u8]) -> std::borrow::Cow<'_, str> {
    // Nothing from a failed codec invocation is authoritative.
    std::panic::catch_unwind(|| encoding_rs::GBK.decode_without_bom_handling(bytes).0)
        .unwrap_or_else(|_| String::from_utf8_lossy(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;
    use talos_sandbox::CommandStream;

    #[test]
    fn tracks_every_cut_without_changing_capture_or_joining_the_gap() {
        let text = "a中文A漏丂文x中文\r\n中";
        let (source, _, errors) = encoding_rs::GBK.encode(text);
        assert!(!errors);
        let mut offsets = vec![0];
        for ch in text.chars() {
            offsets.push(offsets.last().copied().unwrap_or(0) + if ch.is_ascii() { 1 } else { 2 });
        }
        for limit in 0..=source.len() + 1 {
            for read in 1..=source.len() {
                let mut capture = CommandStream::new(limit, false);
                let mut cuts = GbkCuts::new(limit);
                for chunk in source.chunks(read) {
                    capture.push(chunk);
                    cuts.push(chunk);
                }
                let stream = capture.finish();
                let (head, tail, lost) = cuts.finish().parts(&stream);
                let (left, right) = if source.len() <= limit {
                    (source.len(), source.len())
                } else {
                    let left = offsets
                        .iter()
                        .copied()
                        .filter(|&n| n <= limit.div_ceil(2))
                        .max()
                        .expect("head");
                    let right = offsets
                        .iter()
                        .copied()
                        .find(|&n| n >= source.len() - limit / 2)
                        .expect("tail");
                    (left, right)
                };
                assert_eq!(head, &source[..left]);
                assert_eq!(tail, &source[right..]);
                assert_eq!(lost, right - left);
                assert_eq!(stream.bytes().len(), limit.min(source.len()));
                assert!(!decode(head).contains('�') && !decode(tail).contains('�'));
            }
        }
    }

    fn render(bytes: &[u8], limit: usize) -> (String, usize) {
        let mut capture = CommandStream::new(limit, false);
        let mut cuts = GbkCuts::new(limit);
        for chunk in bytes.chunks(7) {
            cuts.push(chunk);
            capture.push(chunk);
        }
        let mut text = String::new();
        let lost = cuts.finish().append(&mut text, "stderr", &capture.finish());
        (text, lost)
    }

    #[test]
    fn diagnostic_candidates_never_replace_or_recount_declared_stderr() {
        assert_eq!(render(b"\xd6\xd0\xce\xc4\r\n", 128), ("中文\n".into(), 0));
        assert_eq!(render(b"message\n", 128), ("message\n".into(), 0));
        let (both, lost) = render(b"\xc2\xa9", 128);
        assert!(both.contains("\n©\n") && both.ends_with("\n漏\n"));
        assert_eq!(lost, 0);
        let mixed = [
            b"\xd6\xd0\xce\xc4\r\n".as_slice(),
            "路径不存在\n".as_bytes(),
        ]
        .concat();
        let (text, _) = render(&mixed, 128);
        assert!(text.contains("路径不存在") && text.contains("中文"));
        let diagnostic = format!("缺失{}结尾", "错误".repeat(200000));
        for limit in [8192, diagnostic.len()] {
            let (text, lost) = render(diagnostic.as_bytes(), limit);
            let (view, _) = text
                .split_once("[Same stderr, declared GBK]")
                .expect("both views");
            assert!(view.len() < 800 && view.contains("缺失") && view.contains("结尾"));
            assert!(!view.contains('�'));
            assert_eq!(
                text.matches("bytes lost during capture").count(),
                usize::from(lost > 0)
            );
            assert_eq!(lost, diagnostic.len() - limit);
        }
    }

    #[test]
    fn honors_declared_text_even_when_also_valid_utf8() {
        assert_eq!(decode(b"\xc2\xa9"), "漏");
        assert_eq!(decode(b"\xd6\xd0\xce\xc4"), "中文");
        assert!(decode(b"\xd6").contains('�'));
    }
}
