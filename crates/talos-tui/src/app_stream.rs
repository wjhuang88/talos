use crossterm::style::Color as CColor;
use std::sync::Arc;
use talos_conversation::MessageSource;
use talos_text::{LanguageId, SharedLanguageProvider};
use tokio::sync::mpsc;

use crate::highlight::HighlightEngine;
use crate::inline_terminal::{HistoryAttrs, HistorySegment};
use crate::stream_markdown::{
    BlockDecision, FallbackReason, HoldStatus, MarkdownBlockKind, StreamBlockClassifier,
};

pub(crate) const SPINNER_FRAMES: [char; 10] = ['⠋', '⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧', '⠇', '⠏'];

#[derive(Clone, Debug, Eq)]
pub(crate) struct ScrollbackLine {
    pub(crate) text: String,
    // Only the first row of an asynchronous code block carries this marker.
    pub(crate) highlight_marker: Option<Arc<()>>,
    pub(crate) segments: Vec<HistorySegment>,
    pub(crate) bg: Option<CColor>,
    pub(crate) fill: Option<HistorySegment>,
    pub(crate) continuation_indent: usize,
    pub(crate) table: Option<std::sync::Arc<crate::scrollback_markdown::TableRow>>,
}

impl PartialEq for ScrollbackLine {
    fn eq(&self, other: &Self) -> bool {
        self.text == other.text
            && self.bg == other.bg
            && self.fill == other.fill
            && self.continuation_indent == other.continuation_indent
    }
}

impl ScrollbackLine {
    pub(crate) fn plain(text: impl Into<String>, bg: Option<CColor>) -> Self {
        let text = text.into();
        Self {
            segments: vec![HistorySegment::raw(text.clone())],
            text,
            bg,
            fill: None,
            highlight_marker: None,
            continuation_indent: 0,
            table: None,
        }
    }

    pub(crate) fn styled(segments: Vec<HistorySegment>, bg: Option<CColor>) -> Self {
        Self::styled_with_fill(segments, bg, None)
    }

    pub(crate) fn styled_with_fill(
        segments: Vec<HistorySegment>,
        bg: Option<CColor>,
        fill: Option<HistorySegment>,
    ) -> Self {
        let text = segments
            .iter()
            .map(|segment| segment.text.as_str())
            .collect::<String>();
        Self {
            text,
            segments,
            bg,
            fill,
            highlight_marker: None,
            continuation_indent: 0,
            table: None,
        }
    }
}

type Routes = Vec<(LanguageId, SharedLanguageProvider)>;

pub(crate) struct HighlightUpdate {
    pub(crate) marker: Arc<()>,
    pub(crate) rows: Vec<ScrollbackLine>,
    pub(crate) provider: SharedLanguageProvider,
}

struct Background {
    snapshot: Box<dyn Fn() -> Routes + Send>,
    routes: Routes,
    sender: mpsc::Sender<HighlightUpdate>,
    receiver: mpsc::Receiver<HighlightUpdate>,
}

#[derive(Default)]
pub(crate) struct StreamRenderState {
    background: Option<Background>,
    pub(crate) replaying: bool,
    source: Option<MessageSource>,
    line_count: usize,
    buffer: String,
    preview: String,
    hold_complete_lines: bool,
    held_lines: Vec<(usize, String)>,
    block_classifier: StreamBlockClassifier,
    hold_status: Option<HoldStatus>,
    highlight_engine: HighlightEngine,
}

impl StreamRenderState {
    pub(crate) fn background_highlights(&mut self, snapshot: impl Fn() -> Routes + Send + 'static) {
        // One slot covers the worker and its result. A full queue leaves the
        // source plain, bounding both jobs and retained source during bursts.
        let (sender, receiver) = mpsc::channel(4);
        self.background = Some(Background {
            snapshot: Box::new(snapshot),
            routes: Vec::new(),
            sender,
            receiver,
        });
    }

    pub(crate) fn use_background(&self) -> bool {
        !self.replaying && self.background.is_some()
    }

    pub(crate) async fn next_highlight(&mut self) -> Option<HighlightUpdate> {
        match &mut self.background {
            Some(state) => state.receiver.recv().await,
            None => std::future::pending().await,
        }
    }

    pub(crate) fn with_highlight_provider(
        provider: Box<dyn talos_text::HighlightProvider>,
    ) -> Self {
        Self {
            highlight_engine: HighlightEngine::with_provider(provider),
            ..Self::default()
        }
    }
    pub(crate) fn start(&mut self, source: MessageSource) -> Vec<ScrollbackLine> {
        self.start_with_hold(source, false)
    }

    pub(crate) fn start_with_hold(
        &mut self,
        source: MessageSource,
        hold_complete_lines: bool,
    ) -> Vec<ScrollbackLine> {
        let bg = crate::scrollback::stream_bg_for(Some(&source));
        if let Some(state) = &mut self.background {
            // Never redirect a partial block across a session transition.
            state.routes = (state.snapshot)();
        }
        self.source = Some(source);
        self.line_count = 0;
        self.buffer.clear();
        self.preview.clear();
        self.hold_complete_lines = hold_complete_lines;
        self.held_lines.clear();
        self.block_classifier.reset();
        self.hold_status = None;

        if bg.is_some() {
            vec![self.styled_line(Vec::new())]
        } else {
            Vec::new()
        }
    }

    pub(crate) fn source(&self) -> Option<&MessageSource> {
        self.source.as_ref()
    }

    pub(crate) fn preview(&self) -> &str {
        &self.preview
    }

    pub(crate) fn hold_status(&self) -> Option<&HoldStatus> {
        self.hold_status.as_ref()
    }

    pub(crate) fn push_chunk(&mut self, chunk: &str) -> Vec<ScrollbackLine> {
        self.buffer.push_str(chunk);
        let mut lines = Vec::new();

        while let Some(pos) = self.buffer.find('\n') {
            // CR belongs to the CRLF delimiter, even when the provider split the pair.
            let line = self.buffer[..pos]
                .strip_suffix('\r')
                .unwrap_or(&self.buffer[..pos])
                .to_string();
            self.buffer = self.buffer[pos + 1..].to_string();
            if self.hold_complete_lines {
                self.held_lines.push((self.line_count, line));
            } else {
                lines.extend(self.push_complete_line(line));
            }
        }

        if self.hold_status.is_none() {
            self.preview = self.buffer.clone();
        }
        lines
    }

    pub(crate) fn finish(&mut self) -> Vec<ScrollbackLine> {
        let mut lines = Vec::new();

        let held_lines = std::mem::take(&mut self.held_lines);
        for (_, line) in held_lines {
            if self.should_skip_leading_empty_line(&line) {
                continue;
            }
            lines.push(self.render_next_line(&line));
        }

        // Preview may be a progress label, not source. Deliver the actual trailing
        // source through the same classifier before flushing its held state.
        if !self.buffer.is_empty() {
            let tail = std::mem::take(&mut self.buffer);
            if self.hold_complete_lines {
                if !self.should_skip_leading_empty_line(&tail) {
                    lines.push(self.render_next_line(&tail));
                }
            } else {
                lines.extend(self.push_complete_line(tail));
            }
        }
        self.preview.clear();
        let decisions = self.block_classifier.finish();
        lines.extend(self.apply_block_decisions(decisions));

        if self.bg().is_some() {
            lines.push(self.styled_line(Vec::new()));
        }

        self.reset();
        lines
    }

    fn render_line(
        &self,
        line_index: usize,
        line: &str,
        block: Option<(&MarkdownBlockKind, usize)>,
    ) -> ScrollbackLine {
        let padding = crate::scrollback::stream_padding_for(self.source(), line_index);
        let mut segments = vec![HistorySegment::styled(
            padding,
            crate::scrollback::prefix_color_for(self.source(), line_index),
            HistoryAttrs {
                bold: line_index == 0 && self.source().is_some(),
                ..HistoryAttrs::default()
            },
        )];
        if block.is_none() && crate::scrollback::is_horizontal_rule(line) {
            let fill = crate::scrollback::horizontal_rule_segment("─");
            segments.push(fill.clone());
            return ScrollbackLine::styled_with_fill(segments, self.bg(), Some(fill));
        }
        segments.extend(crate::scrollback::render_markdown_segments(line, block));
        self.styled_line(segments)
    }

    pub(crate) fn user_images(
        stream_count: &mut usize,
        text: &str,
        markers: &[std::ops::Range<usize>],
    ) -> Vec<ScrollbackLine> {
        let mut renderer = Self::default();
        let mut lines = crate::scrollback::stream_opening_lines(
            *stream_count,
            renderer.start(MessageSource::User),
        );
        let mut offset = 0;
        for (i, row) in text.split_inclusive('\n').enumerate() {
            let line = row.trim_end_matches('\n');
            let line = line.strip_suffix('\r').unwrap_or(line);
            let segments = crate::inline_images::runs(line, offset, markers.iter().cloned())
                .into_iter()
                .map(|(piece, marked)| {
                    if marked {
                        HistorySegment::styled(
                            piece,
                            crate::theme::to_crossterm_color(crate::theme::semantic::PREFIX_USER),
                            HistoryAttrs {
                                bold: true,
                                ..Default::default()
                            },
                        )
                    } else {
                        HistorySegment::raw(piece)
                    }
                })
                .collect();
            lines.push(renderer.render_segments_line(i, segments));
            offset += row.len();
        }
        lines.extend(renderer.finish());
        *stream_count += 1;
        lines
    }

    fn render_segments_line(
        &self,
        line_index: usize,
        content_segments: Vec<HistorySegment>,
    ) -> ScrollbackLine {
        let padding = crate::scrollback::stream_padding_for(self.source(), line_index);
        let mut segments = vec![HistorySegment::styled(
            padding,
            crate::scrollback::prefix_color_for(self.source(), line_index),
            HistoryAttrs {
                bold: line_index == 0 && self.source().is_some(),
                ..HistoryAttrs::default()
            },
        )];
        segments.extend(content_segments);
        self.styled_line(segments)
    }

    fn render_plain_line(&self, line_index: usize, line: &str) -> ScrollbackLine {
        let padding = crate::scrollback::stream_padding_for(self.source(), line_index);
        let segments = vec![
            HistorySegment::styled(
                padding,
                crate::scrollback::prefix_color_for(self.source(), line_index),
                HistoryAttrs {
                    bold: line_index == 0 && self.source().is_some(),
                    ..HistoryAttrs::default()
                },
            ),
            HistorySegment::raw(line),
        ];
        self.styled_line(segments)
    }

    fn render_block_line(
        &mut self,
        line: &str,
        kind: &MarkdownBlockKind,
        block_line_index: usize,
    ) -> ScrollbackLine {
        let rendered = self.render_line(self.line_count, line, Some((kind, block_line_index)));
        self.line_count += 1;
        rendered
    }

    fn render_next_line(&mut self, line: &str) -> ScrollbackLine {
        let rendered = if matches!(self.source(), Some(MessageSource::Reasoning)) {
            self.render_reasoning_line(self.line_count, line)
        } else if self.markdown_enabled() {
            self.render_line(self.line_count, line, None)
        } else {
            self.render_plain_line(self.line_count, line)
        };
        self.line_count += 1;
        rendered
    }

    fn render_reasoning_line(&self, line_index: usize, line: &str) -> ScrollbackLine {
        let padding = crate::scrollback::stream_padding_for(self.source(), line_index);
        self.styled_line(vec![
            HistorySegment::styled(
                padding,
                crate::scrollback::prefix_color_for(self.source(), line_index),
                HistoryAttrs {
                    bold: line_index == 0,
                    ..HistoryAttrs::default()
                },
            ),
            HistorySegment::styled(
                line,
                crate::tool_display::secondary_result_color(),
                HistoryAttrs::default(),
            ),
        ])
    }

    fn render_block_lines(
        &mut self,
        kind: &MarkdownBlockKind,
        block_lines: Vec<String>,
    ) -> Vec<ScrollbackLine> {
        if kind == &MarkdownBlockKind::Table {
            return self.render_table_lines(block_lines);
        }
        if kind == &MarkdownBlockKind::CodeFence {
            let bg_source = self.source().cloned();
            let bg = crate::scrollback::stream_bg_for(bg_source.as_ref());

            if block_lines.len() >= 3 {
                let opening = &block_lines[0];
                let lang = opening.trim_start().trim_start_matches(['`', '~']).trim();
                if lang == "mermaid" {
                    let code_lines = &block_lines[1..block_lines.len() - 1];
                    let mermaid_src = code_lines.join("\n");
                    return crate::scrollback::render_mermaid_block(&mermaid_src, bg);
                }
            }

            if block_lines.len() >= 3
                && let Some(state) = &self.background
            {
                let lang = block_lines[0]
                    .trim_start()
                    .trim_start_matches(['`', '~'])
                    .trim();
                if let Some((_, provider)) = state.routes.iter().find(|(id, _)| id.as_str() == lang)
                {
                    let mut plain = crate::scrollback::render_code_block(&block_lines, bg);
                    if !self.replaying
                        && provider.is_active()
                        && let Ok(runtime) = tokio::runtime::Handle::try_current()
                        && let Ok(slot) = state.sender.clone().try_reserve_owned()
                        && let Some(first) = plain.first_mut()
                    {
                        let marker = Arc::new(());
                        first.highlight_marker = Some(marker.clone());
                        let provider = provider.clone();
                        runtime.spawn_blocking(move || {
                            let mut engine =
                                HighlightEngine::with_provider(Box::new(provider.clone()));
                            if let Some(rows) =
                                Self::try_highlight_code_block(&mut engine, &block_lines, bg_source)
                                && provider.is_active()
                            {
                                slot.send(HighlightUpdate {
                                    marker,
                                    rows,
                                    provider,
                                });
                            }
                        });
                    }
                    return plain;
                }
            }
            if let Some(rendered) =
                Self::try_highlight_code_block(&mut self.highlight_engine, &block_lines, bg_source)
            {
                return rendered;
            }
            return crate::scrollback::render_code_block(&block_lines, bg);
        }

        let mut rendered = Vec::with_capacity(block_lines.len());
        for (block_line_index, line) in block_lines.into_iter().enumerate() {
            rendered.push(self.render_block_line(&line, kind, block_line_index));
        }
        rendered
    }

    fn try_highlight_code_block(
        engine: &mut HighlightEngine,
        block_lines: &[String],
        source: Option<MessageSource>,
    ) -> Option<Vec<ScrollbackLine>> {
        if block_lines.len() < 3 {
            return None;
        }

        let opening = &block_lines[0];
        let lang = opening.trim_start().trim_start_matches(['`', '~']).trim();

        if lang.is_empty() || !engine.supports(lang) {
            return None;
        }

        let code_lines = &block_lines[1..block_lines.len() - 1];
        let code = code_lines.join("\n");
        let highlighted_lines = engine.highlight(lang, &code)?;

        Some(crate::scrollback::build_code_block(
            &highlighted_lines,
            lang,
            crate::scrollback::stream_bg_for(source.as_ref()),
        ))
    }

    fn render_table_lines(&mut self, block_lines: Vec<String>) -> Vec<ScrollbackLine> {
        let mut rendered = Vec::new();
        if let Some(rows) = crate::scrollback::render_table_block(&block_lines) {
            for row in rows {
                let mut line = self.render_segments_line(self.line_count, row.natural_line());
                line.table = Some(std::sync::Arc::new(row));
                rendered.push(line);
                self.line_count += 1;
            }
        } else {
            for (index, text) in block_lines.iter().enumerate() {
                let cells = crate::scrollback::render_table_history_line(text, index);
                rendered.push(self.render_segments_line(self.line_count, cells));
                self.line_count += 1;
            }
        }
        rendered
    }

    fn push_complete_line(&mut self, line: String) -> Vec<ScrollbackLine> {
        if self.should_skip_leading_empty_line(&line) {
            return Vec::new();
        }
        if !self.markdown_enabled() {
            return vec![self.render_next_line(&line)];
        }
        let decisions = self.block_classifier.push_line(line);
        self.apply_block_decisions(decisions)
    }

    fn markdown_enabled(&self) -> bool {
        !matches!(self.source(), Some(MessageSource::User))
    }

    fn apply_block_decisions(&mut self, decisions: Vec<BlockDecision>) -> Vec<ScrollbackLine> {
        let mut lines = Vec::new();
        for decision in decisions {
            match decision {
                BlockDecision::ImmediateLine(line) => {
                    self.hold_status = None;
                    if self.buffer.is_empty() {
                        self.preview.clear();
                    }
                    lines.push(self.render_next_line(&line));
                }
                BlockDecision::StartHold { status } | BlockDecision::ContinueHold { status } => {
                    self.preview = crate::stream_markdown::preview_text(&status).to_string();
                    self.hold_status = Some(status);
                }
                BlockDecision::FinishHold {
                    status: _,
                    kind,
                    lines: rendered,
                } => {
                    self.hold_status = None;
                    self.preview = self.buffer.clone();
                    lines.extend(self.render_block_lines(&kind, rendered));
                }
                BlockDecision::FallbackImmediate {
                    status: _,
                    kind,
                    reason,
                    lines: rendered,
                } => {
                    self.hold_status = None;
                    self.preview = self.buffer.clone();
                    if reason == FallbackReason::HeldBlockTooLarge {
                        for line in rendered {
                            lines.push(self.render_plain_line(self.line_count, &line));
                            self.line_count += 1;
                        }
                    } else if kind == MarkdownBlockKind::CodeFence
                        && reason == FallbackReason::UnterminatedCodeFence
                    {
                        lines.extend(self.render_inline_fallback_lines(rendered));
                    } else {
                        lines.extend(self.render_block_lines(&kind, rendered));
                    }
                }
            }
        }
        lines
    }

    fn render_inline_fallback_lines(&mut self, block_lines: Vec<String>) -> Vec<ScrollbackLine> {
        block_lines
            .into_iter()
            .map(|line| {
                let trimmed = line.trim_start();
                let rendered = if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
                    self.render_plain_line(self.line_count, &line)
                } else {
                    self.render_line(self.line_count, &line, None)
                };
                self.line_count += 1;
                rendered
            })
            .collect()
    }

    fn bg(&self) -> Option<CColor> {
        crate::scrollback::stream_bg_for(self.source())
    }

    fn styled_line(&self, segments: Vec<HistorySegment>) -> ScrollbackLine {
        let bg = self.bg();
        let fill = bg.map(|_| HistorySegment::raw(" "));
        let mut line = ScrollbackLine::styled_with_fill(segments, bg, fill);
        line.continuation_indent = 3;
        line
    }

    fn should_skip_leading_empty_line(&self, line: &str) -> bool {
        line.is_empty()
            && self.line_count == 0
            && !matches!(self.source(), Some(MessageSource::User))
    }

    pub(crate) fn reset(&mut self) {
        if let Some(state) = &mut self.background {
            state.routes.clear();
        }
        self.source = None;
        self.line_count = 0;
        self.buffer.clear();
        self.preview.clear();
        self.hold_complete_lines = false;
        self.held_lines.clear();
        self.block_classifier.reset();
        self.hold_status = None;
    }
}

#[cfg(test)]
mod i256_tests {
    use super::*;

    fn render(chunks: &[&str]) -> Vec<ScrollbackLine> {
        let mut state = StreamRenderState::default();
        let mut lines = state.start(MessageSource::Assistant);
        for chunk in chunks {
            lines.extend(state.push_chunk(chunk));
        }
        lines.extend(state.finish());
        assert!(state.preview().is_empty());
        assert!(state.hold_status().is_none());
        lines
    }

    #[test]
    fn final_partial_line_is_source_not_hold_preview() {
        for input in [
            "```text\n界 tail",
            "- first\n- last",
            "> first\n> last",
            "| a | b |\nlast",
        ] {
            let output = render(&[input]);
            let text = output
                .iter()
                .map(|line| line.text.as_str())
                .collect::<Vec<_>>()
                .join("\n");
            assert!(text.contains("tail") || text.contains("last"), "{text}");
            for placeholder in [
                "receiving code block",
                "formatting list",
                "formatting quote",
                "rendering table",
            ] {
                assert!(!text.contains(placeholder), "{text}");
            }
        }
    }

    #[test]
    fn every_utf8_chunk_split_preserves_final_rendering() {
        let input = "Intro 界\n```text\nλ界\n```\n| a | b |\n| --- | --- |\n| 一 | 二 |\n- one\n- two\n> quote\ntrailing λ";
        let expected = render(&[input]);
        for split in (0..=input.len()).filter(|&offset| input.is_char_boundary(offset)) {
            let actual = render(&[&input[..split], &input[split..]]);
            assert_eq!(actual, expected, "split={split}");
            assert_eq!(
                format!("{actual:?}"),
                format!("{expected:?}"),
                "styled split={split}"
            );
        }
    }

    #[test]
    fn crlf_split_between_chunks_matches_lf_lines() {
        assert_eq!(
            render(&["plain\r", "\nnext\r", "\ntail"]),
            render(&["plain\nnext\ntail"])
        );
    }
}
