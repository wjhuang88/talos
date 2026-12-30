//! Resolve raw Arborium captures before the query priorities are lost.

use super::{HighlightResult, HighlightSpan};
use arborium_highlight::{Span, spans_to_flat_tokens};

pub(super) fn resolve(source: &str, mut spans: Vec<Span>) -> Option<HighlightResult> {
    let mut ordered = true;
    let mut previous_end = 0;
    for span in &spans {
        source.get(span.start as usize..span.end as usize)?;
        ordered &= span.start >= previous_end;
        previous_end = span.end;
    }
    if ordered {
        // Preserve specific names and even empty ranges on already valid results.
        return Some(HighlightResult::Spans(
            spans
                .into_iter()
                .map(|s| HighlightSpan {
                    start: s.start as usize,
                    end: s.end as usize,
                    capture: s.capture,
                })
                .collect(),
        ));
    }

    // The flat renderer processes ends before starts at a shared offset.
    // A zero-width capture would stay active over the following gap.
    spans.retain(|s| s.start != s.end);
    // Arborium trims final newlines. Preserve the original endpoints for
    // priority comparisons when a capture extends into those newlines.
    let visible_end = source.trim_end_matches('\n').len();
    let padded;
    let input = if spans.iter().any(|s| s.end as usize > visible_end) {
        padded = format!("{source} ");
        &padded
    } else {
        source
    };
    let result = HighlightResult::Spans(
        spans_to_flat_tokens(input, spans)
            .into_iter()
            .map(|t| HighlightSpan {
                start: t.start as usize,
                end: t.end as usize,
                capture: arborium_theme::tag_to_name(t.tag).unwrap_or(t.tag).into(),
            })
            .collect(),
    );
    result.validated_spans(source)?;
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn span(start: u32, end: u32, capture: &str, pattern_index: u32) -> Span {
        Span {
            start,
            end,
            capture: capture.into(),
            pattern_index,
        }
    }

    fn check(source: &str, raw: Vec<Span>, expected: &[(usize, usize, &str)]) {
        let result = resolve(source, raw).expect("valid captures");
        let spans = result.validated_spans(source).expect("ordered UTF-8");
        let rows: Vec<_> = spans
            .iter()
            .map(|s| (s.start, s.end, s.capture.as_str()))
            .collect();
        assert_eq!(rows, expected);
    }

    #[test]
    fn valid_captures_keep_names_empty_ranges_and_line_breaks() {
        check("", vec![], &[]);
        check(
            "界\n",
            vec![span(0, 0, "spell", 0), span(0, 4, "string.special", 1)],
            &[(0, 0, "spell"), (0, 4, "string.special")],
        );
    }

    #[test]
    fn nested_priority_survives_unicode_and_trailing_newlines() {
        let mut raw = vec![
            span(0, 7, "string", 10),
            span(1, 4, "function", 8),
            span(1, 4, "variable", 0),
        ];
        let expected = [(0, 1, "string"), (1, 4, "function"), (4, 7, "string")];
        check("a界z\n\n", raw.clone(), &expected);
        raw.reverse();
        check("a界z\n\n", raw, &expected);
    }

    #[test]
    fn crossing_captures_and_zero_width_events_leave_gaps_plain() {
        check(
            "abc  x",
            vec![
                span(0, 2, "keyword", 0),
                span(1, 3, "function", 1),
                span(3, 3, "string", 2),
                span(5, 6, "number", 3),
            ],
            &[(0, 1, "keyword"), (1, 3, "function"), (5, 6, "number")],
        );
    }

    #[test]
    fn invalid_raw_boundaries_reject_the_whole_result_before_resolution() {
        for (start, end) in [(1, 3), (2, 4), (4, 1), (4, 6), (6, 6)] {
            let raw = vec![
                span(0, 1, "keyword", 0),
                span(0, 1, "variable", 1),
                span(start, end, "spell", 2),
            ];
            assert_eq!(resolve("a界z", raw), None);
        }
    }

    #[cfg(feature = "wasm-provider")]
    #[test]
    fn guest_duplicates_are_rejected_even_when_native_captures_can_resolve() {
        use crate::wasm_provider::{ProviderResponse, decode_highlight};
        let response = ProviderResponse::Spans(vec![
            (0, 3, "keyword".into()),
            (4, 14, "function".into()),
            (4, 14, "variable".into()),
        ]);
        let wire = serde_json::to_vec(&response).expect("guest response");
        assert_eq!(
            decode_highlight(&wire, wire.len(), 26),
            HighlightResult::PlainText
        );
    }
}
