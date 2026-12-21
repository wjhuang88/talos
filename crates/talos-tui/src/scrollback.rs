use crossterm::style::Color as CColor;
use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Padding, Paragraph},
};
use talos_conversation::MessageSource;
use talos_core::message::Message;

use crate::app::{SPINNER_FRAMES, ScrollbackLine, StreamRenderState};
use crate::inline_terminal::{InlineFrame, ViewportComponent};
use crate::stream_markdown::HoldStatus;
use crate::theme::{semantic, to_crossterm_color};

#[cfg(test)]
pub(crate) use crate::scrollback_input::build_input_text;
#[cfg(test)]
pub(crate) use crate::scrollback_input::cursor_line_col;
#[cfg(test)]
pub(crate) use crate::scrollback_input::input_line_count;
pub(crate) use crate::scrollback_input::{
    COMPOSER_LEFT_PAD, COMPOSER_RIGHT_PAD, composer_content_width, composer_scroll_offset,
    credential_cursor_col, credential_display_text, cursor_line_col_with_width,
    input_line_count_with_width,
};
#[cfg(test)]
pub(crate) use crate::scrollback_markdown::append_fill_segment;
#[cfg(test)]
pub(crate) use crate::scrollback_markdown::history_segments_width;
pub(crate) use crate::scrollback_markdown::{
    build_code_block, horizontal_rule_segment, is_horizontal_rule, render_code_block,
    render_markdown_segments, render_mermaid_block, render_table_block, render_table_history_line,
};
pub(crate) use crate::scrollback_status::build_status_text;
#[cfg(test)]
pub(crate) use crate::scrollback_status::truncate_str;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LocalCursorPosition {
    pub(crate) col: u16,
    pub(crate) row: u16,
}

// BottomPanelComponent renders modal title, instruction, and primary field in
// this fixed order. Keep cursor targets on these semantic rows rather than
// deriving them from surrounding layout components.
const PANEL_PRIMARY_INPUT_ROW: u16 = 2;
const PANEL_SECONDARY_INPUT_ROW: u16 = 3;

pub(crate) fn credential_cursor_position(
    menu: &crate::state::BottomPanelState,
) -> Option<LocalCursorPosition> {
    if !menu.is_credential_input() {
        return None;
    }
    let (row, buffer) = match menu.credential_field {
        crate::state::CredentialField::ApiKey => (PANEL_PRIMARY_INPUT_ROW, &menu.credential_buffer),
        crate::state::CredentialField::BaseUrl => {
            (PANEL_SECONDARY_INPUT_ROW, &menu.base_url_buffer)
        }
    };
    Some(LocalCursorPosition {
        col: credential_cursor_col(buffer),
        row,
    })
}

/// Returns the cursor position within a custom-provider wizard panel.
///
/// Entry steps place the cursor after the editable value and protocol places it
/// on the selected option. Confirmation has no editable field, so it exposes
/// no terminal text cursor.
pub(crate) fn provider_wizard_cursor_position(
    menu: &crate::state::BottomPanelState,
) -> Option<(u16, u16)> {
    let crate::state::PanelKind::ProviderWizard {
        step,
        name,
        protocol,
        base_url,
        api_key,
        ..
    } = menu.kind.as_ref()?
    else {
        return None;
    };

    let (row, col) = match step {
        crate::state::WizardStep::Name => (PANEL_PRIMARY_INPUT_ROW, credential_cursor_col(name)),
        crate::state::WizardStep::Protocol => {
            let row = match protocol.as_str() {
                "anthropic-messages" => PANEL_SECONDARY_INPUT_ROW,
                "openai-responses" => PANEL_SECONDARY_INPUT_ROW + 1,
                _ => PANEL_PRIMARY_INPUT_ROW,
            };
            (row, 1)
        }
        crate::state::WizardStep::BaseUrl => {
            (PANEL_PRIMARY_INPUT_ROW, credential_cursor_col(base_url))
        }
        crate::state::WizardStep::ApiKey => {
            (PANEL_PRIMARY_INPUT_ROW, credential_cursor_col(api_key))
        }
        crate::state::WizardStep::Confirm => return None,
    };
    Some((row, col))
}

pub(crate) fn provider_wizard_local_cursor_position(
    menu: &crate::state::BottomPanelState,
) -> Option<LocalCursorPosition> {
    provider_wizard_cursor_position(menu).map(|(row, col)| LocalCursorPosition { col, row })
}

pub(crate) struct PreviewComponent<'a> {
    pub(crate) padding: &'a str,
    pub(crate) text: &'a str,
    pub(crate) spinner_color: Option<Color>,
    pub(crate) text_color: Option<Color>,
    pub(crate) thinking_label_frame: Option<usize>,
    pub(crate) max_height: u16,
}

pub(crate) const MAX_PREVIEW_LINES: u16 = 10;
pub(crate) const MAX_ACTIVITY_HEIGHT: u16 = MAX_PREVIEW_LINES + 1;

#[derive(Default)]
pub(crate) struct ToolActivityLayoutCache {
    plan: std::cell::RefCell<Option<(u16, PreviewLayoutPlan)>>,
    #[cfg(test)]
    builds: std::cell::Cell<usize>,
}

impl ToolActivityLayoutCache {
    #[cfg(test)]
    pub(crate) fn builds(&self) -> usize {
        self.builds.get()
    }

    fn plan(&self, width: u16, prefix: &str, title: &str, body: &str) -> PreviewLayoutPlan {
        let mut cached = self.plan.borrow_mut();
        if cached
            .as_ref()
            .is_none_or(|(cached_width, _)| *cached_width != width)
        {
            let plan = activity_preview_plan(
                prefix,
                prefix,
                title,
                body,
                usize::from(width).saturating_sub(prefix.len()),
                usize::from(MAX_ACTIVITY_HEIGHT),
            );
            *cached = Some((width, plan));
            #[cfg(test)]
            self.builds.set(self.builds.get() + 1);
        }
        cached
            .as_ref()
            .map(|(_, plan)| plan.clone())
            .unwrap_or_default()
    }
}

pub(crate) struct ToolActivityComponent<'a> {
    pub(crate) entries: Vec<(String, &'a str, &'a ToolActivityLayoutCache, bool, bool)>,
    pub(crate) animation_frame: Option<usize>,
    pub(crate) max_height: u16,
}

impl ToolActivityComponent<'_> {
    pub(crate) fn plan(&self, width: u16) -> PreviewLayoutPlan {
        // Titles are outside the shared ten-row body allowance. Terminal
        // compression may reduce either, retaining the newest calls first.
        let capacity = usize::from(self.max_height).min(
            self.entries
                .len()
                .saturating_add(usize::from(MAX_PREVIEW_LINES)),
        );
        if width == 0 || capacity == 0 {
            return PreviewLayoutPlan::default();
        }
        let prefix = " ".repeat(usize::from(width.min(3)));
        let content_width = usize::from(width).saturating_sub(prefix.len());
        let start = self.entries.len().saturating_sub(capacity);
        let entries = &self.entries[start..];
        let mut remaining_body = capacity.saturating_sub(entries.len());
        let mut plans = Vec::new();
        for (title, body, cache, collapsed, pending) in entries.iter().rev() {
            let mut plan = if content_width == 0 {
                PreviewLayoutPlan {
                    rows: vec![PreviewLayoutRow {
                        prefix: prefix.clone(),
                        content: String::new(),
                        semantic_first: true,
                        clipped_marker: false,
                    }],
                    natural_height: 1,
                    clipped_before: !body.is_empty(),
                }
            } else {
                let mut plan = cache.plan(width, &prefix, title, body);
                // Results live in history; pending arguments live in the approval
                // panel while it is open. Keep correlated titles in either case.
                if *collapsed {
                    plan.rows.truncate(1);
                    plan.natural_height = 1;
                    plan.clipped_before = false;
                }
                let body_rows = plan.rows.len().saturating_sub(1);
                if body_rows > remaining_body {
                    plan.rows.drain(1..1 + body_rows - remaining_body);
                    plan.clipped_before = true;
                    if let Some(row) = plan.rows.get_mut(1) {
                        row.content = clipped_tail(&row.content, content_width);
                        row.clipped_marker = true;
                    }
                }
                plan
            };
            if *pending
                && let Some(animation_frame) = self.animation_frame
                && let Some(title_row) = plan.rows.first_mut()
            {
                let (padding, _) = preview_spinner_padding(animation_frame);
                title_row.prefix = take_display_prefix(&padding, usize::from(width.min(3)));
            }
            remaining_body = remaining_body.saturating_sub(plan.rows.len().saturating_sub(1));
            plans.push(plan);
        }
        let mut combined = PreviewLayoutPlan {
            clipped_before: start > 0,
            ..Default::default()
        };
        for plan in plans.into_iter().rev() {
            combined.natural_height = combined.natural_height.saturating_add(plan.natural_height);
            combined.clipped_before |= plan.clipped_before;
            combined.rows.extend(plan.rows);
        }
        combined
    }
}

impl ViewportComponent for ToolActivityComponent<'_> {
    fn height_hint(&self, width: u16) -> u16 {
        self.plan(width).rows.len() as u16
    }

    fn render(&self, frame: &mut InlineFrame, area: Rect) {
        self.render_plan(frame, area, self.plan(area.width));
    }
}

impl ToolActivityComponent<'_> {
    pub(crate) fn render_plan(&self, frame: &mut InlineFrame, area: Rect, plan: PreviewLayoutPlan) {
        let lines: Vec<_> = plan
            .rows
            .into_iter()
            .map(|row| {
                let style = Style::default().fg(semantic::PREVIEW_FG);
                if row.clipped_marker {
                    let mut spans = clipped_marker_prefix_spans(&row.prefix, semantic::PREVIEW_FG);
                    spans.push(Span::styled(
                        row.content
                            .strip_prefix('…')
                            .unwrap_or(&row.content)
                            .to_owned(),
                        style,
                    ));
                    Line::from(spans)
                } else {
                    Line::from(vec![
                        Span::raw(row.prefix),
                        Span::styled(
                            row.content,
                            if row.semantic_first {
                                style.add_modifier(Modifier::BOLD)
                            } else {
                                style
                            },
                        ),
                    ])
                }
            })
            .collect();
        frame.render_widget(Paragraph::new(lines), area);
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PreviewLayoutRow {
    pub(crate) prefix: String,
    pub(crate) content: String,
    pub(crate) semantic_first: bool,
    pub(crate) clipped_marker: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct PreviewLayoutPlan {
    pub(crate) rows: Vec<PreviewLayoutRow>,
    pub(crate) natural_height: u16,
    pub(crate) clipped_before: bool,
}

/// Bounded geometry cache: animated prefix glyphs/colors do not affect wrapping.
#[derive(Default)]
pub(crate) struct PreviewLayoutCache {
    entry: Option<PreviewCacheEntry>,
    #[cfg(test)]
    builds: usize,
}

struct PreviewCacheEntry {
    width: u16,
    padding_width: usize,
    text: String,
    max_height: u16,
    active_spinner: bool,
    thinking: bool,
    plan: PreviewLayoutPlan,
}

impl PreviewLayoutCache {
    pub(crate) fn plan(
        &mut self,
        component: &PreviewComponent<'_>,
        width: u16,
    ) -> PreviewLayoutPlan {
        use unicode_width::UnicodeWidthStr;
        let padding_width = component.padding.width().min(usize::from(width));
        let active_spinner = component.spinner_color.is_some();
        let thinking = component.thinking_label_frame.is_some();
        if self.entry.as_ref().is_none_or(|entry| {
            entry.width != width
                || entry.padding_width != padding_width
                || entry.text != component.text
                || entry.max_height != component.max_height
                || entry.active_spinner != active_spinner
                || entry.thinking != thinking
        }) {
            let padding = " ".repeat(padding_width);
            let neutral = PreviewComponent {
                padding: &padding,
                ..*component
            };
            self.entry = Some(PreviewCacheEntry {
                width,
                padding_width,
                text: component.text.to_owned(),
                max_height: component.max_height,
                active_spinner,
                thinking,
                plan: neutral.plan(width),
            });
            #[cfg(test)]
            {
                self.builds += 1;
            }
        }
        let mut plan = self
            .entry
            .as_ref()
            .map(|entry| entry.plan.clone())
            .unwrap_or_default();
        if let Some(first) = plan.rows.first_mut() {
            first.prefix = take_display_prefix(component.padding, padding_width);
        }
        plan
    }
}

#[cfg(test)]
mod preview_cache_tests {
    use super::*;

    #[test]
    fn animated_geometry_matches_full_plan_and_only_real_dependencies_rebuild() {
        let mut cache = PreviewLayoutCache::default();
        for text in [
            "",
            "中文🦀e\u{301}\nexplicit",
            "thinking: first\nsecond\nthird",
            "long ".repeat(100).as_str(),
        ] {
            for width in [0, 1, 2, 3, 7, 80] {
                for cap in [0, 1, 4, 10, 11] {
                    for thinking in [false, true] {
                        for active in [false, true] {
                            for frame in 0..8 {
                                let (padding, color) = preview_spinner_padding(frame);
                                let component = PreviewComponent {
                                    padding: &padding,
                                    text,
                                    spinner_color: active
                                        .then_some(semantic::PROCESSING_SPINNER[color]),
                                    text_color: None,
                                    thinking_label_frame: thinking.then_some(frame),
                                    max_height: cap,
                                };
                                let before = cache.builds;
                                assert_eq!(cache.plan(&component, width), component.plan(width));
                                if frame > 0 {
                                    assert_eq!(cache.builds, before, "animation must not rewrap");
                                }
                            }
                        }
                    }
                }
            }
        }
        // Prefix width and contents are separate dependencies, including clipped wide glyphs.
        for padding in ["", "界", "界界", " x ", "   "] {
            let component = PreviewComponent {
                padding,
                text: "body",
                spinner_color: None,
                text_color: None,
                thinking_label_frame: None,
                max_height: 10,
            };
            for width in [1, 2, 3, 80] {
                assert_eq!(cache.plan(&component, width), component.plan(width));
            }
        }
    }
}

impl PreviewComponent<'_> {
    pub(crate) fn plan(&self, width: u16) -> PreviewLayoutPlan {
        use unicode_width::UnicodeWidthStr;

        let thinking_content = self
            .thinking_label_frame
            .and_then(|_| self.text.strip_prefix("thinking: "));
        let max_height = self.max_height.min(if thinking_content.is_some() {
            MAX_ACTIVITY_HEIGHT
        } else {
            MAX_PREVIEW_LINES
        });
        let active = !self.text.is_empty() || self.spinner_color.is_some();
        if !active || width == 0 || max_height == 0 {
            return PreviewLayoutPlan::default();
        }

        let width = width as usize;
        let padding_width = self.padding.width().min(width);
        let prefix = take_display_prefix(self.padding, padding_width);
        let continuation_prefix = " ".repeat(padding_width);
        let content_width = width.saturating_sub(padding_width);

        // At widths narrower than the semantic prefix there is no safe content
        // column. Keep the prefix bounded and avoid allowing a wide glyph to
        // spill into a neighboring component.
        if content_width == 0 {
            return PreviewLayoutPlan {
                rows: vec![PreviewLayoutRow {
                    prefix,
                    content: String::new(),
                    semantic_first: true,
                    clipped_marker: false,
                }],
                natural_height: 1,
                clipped_before: false,
            };
        }

        if let Some(thinking_content) = thinking_content {
            return thinking_preview_plan(
                &prefix,
                &continuation_prefix,
                thinking_content,
                content_width,
                max_height as usize,
            );
        }

        let visual_rows = preview_visual_rows(self.text, content_width);
        let natural_height = visual_rows.len().min(u16::MAX as usize) as u16;
        let visible = capped_preview_rows(&visual_rows, content_width, max_height as usize);
        let clipped_before =
            visual_rows.len() > visible.len() || visible.iter().any(|(_, clipped)| *clipped);
        let rows = visible
            .into_iter()
            .enumerate()
            .map(|(index, (content, clipped_marker))| PreviewLayoutRow {
                prefix: if index == 0 {
                    prefix.clone()
                } else {
                    continuation_prefix.clone()
                },
                content,
                semantic_first: index == 0 && !clipped_marker,
                clipped_marker,
            })
            .collect();

        PreviewLayoutPlan {
            rows,
            natural_height,
            clipped_before,
        }
    }
}

fn thinking_preview_plan(
    prefix: &str,
    continuation_prefix: &str,
    content: &str,
    content_width: usize,
    max_rows: usize,
) -> PreviewLayoutPlan {
    activity_preview_plan(
        prefix,
        continuation_prefix,
        "thinking",
        content,
        content_width,
        max_rows,
    )
}

/// Shared title/body layout; counts come from the exact body wrap used below.
pub(crate) fn activity_preview_plan(
    prefix: &str,
    continuation_prefix: &str,
    title: &str,
    content: &str,
    content_width: usize,
    max_rows: usize,
) -> PreviewLayoutPlan {
    if content_width == 0 || max_rows == 0 {
        return PreviewLayoutPlan::default();
    }
    let content_rows = if content.is_empty() {
        Vec::new()
    } else {
        preview_visual_rows(content, content_width)
    };
    let total_body_rows = content_rows.len();
    let natural_rows = 1usize.saturating_add(total_body_rows);
    let visible_content_capacity = max_rows.saturating_sub(1);
    let clipped_before = content_rows.len() > visible_content_capacity;
    let visible_content = if clipped_before {
        let start = content_rows.len() - visible_content_capacity;
        content_rows[start..]
            .iter()
            .enumerate()
            .map(|(index, row)| {
                if index == 0 {
                    (clipped_tail(row, content_width), true)
                } else {
                    (row.clone(), false)
                }
            })
            .collect::<Vec<_>>()
    } else {
        content_rows.into_iter().map(|row| (row, false)).collect()
    };

    let mut rows = Vec::with_capacity(1 + visible_content.len());
    rows.push(PreviewLayoutRow {
        prefix: prefix.to_string(),
        content: take_display_prefix(&format!("{title} · {total_body_rows} lines"), content_width),
        semantic_first: true,
        clipped_marker: false,
    });
    rows.extend(
        visible_content
            .into_iter()
            .map(|(content, clipped_marker)| PreviewLayoutRow {
                prefix: continuation_prefix.to_string(),
                content,
                semantic_first: false,
                clipped_marker,
            }),
    );

    PreviewLayoutPlan {
        rows,
        natural_height: natural_rows.min(u16::MAX as usize) as u16,
        clipped_before,
    }
}

impl ViewportComponent for PreviewComponent<'_> {
    fn height_hint(&self, width: u16) -> u16 {
        self.plan(width).rows.len().min(u16::MAX as usize) as u16
    }

    fn render(&self, frame: &mut InlineFrame, area: Rect) {
        self.render_plan(frame, area, self.plan(area.width));
    }
}

impl PreviewComponent<'_> {
    pub(crate) fn render_plan(&self, frame: &mut InlineFrame, area: Rect, plan: PreviewLayoutPlan) {
        if plan.rows.is_empty() {
            return;
        }

        let text_color = self.text_color.unwrap_or(semantic::PREVIEW_FG);
        let lines = plan
            .rows
            .iter()
            .enumerate()
            .map(|(index, row)| {
                let padding_color = (index == 0).then_some(self.spinner_color).flatten();
                if row.clipped_marker {
                    let content = row.content.strip_prefix('…').unwrap_or(&row.content);
                    let mut spans = clipped_marker_prefix_spans(&row.prefix, text_color);
                    spans.push(Span::styled(
                        content.to_string(),
                        Style::default().fg(text_color),
                    ));
                    return Line::from(spans);
                }
                Line::from(preview_line_spans(
                    &row.prefix,
                    &row.content,
                    padding_color,
                    text_color,
                    row.semantic_first
                        .then_some(self.thinking_label_frame)
                        .flatten(),
                ))
            })
            .collect::<Vec<_>>();
        frame.render_widget(Paragraph::new(lines), area);
    }
}

fn clipped_marker_prefix_spans(prefix: &str, text_color: Color) -> Vec<Span<'static>> {
    use unicode_width::UnicodeWidthStr;

    let width = prefix.width();
    if width == 0 {
        return vec![Span::styled("…", Style::default().fg(semantic::DIM_TEXT))];
    }

    let marker_col = usize::from(width > 1);
    vec![
        Span::styled(" ".repeat(marker_col), Style::default().fg(text_color)),
        Span::styled("…", Style::default().fg(semantic::DIM_TEXT)),
        Span::styled(
            " ".repeat(width - marker_col - 1),
            Style::default().fg(text_color),
        ),
    ]
}

fn preview_visual_rows(text: &str, width: usize) -> Vec<String> {
    let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
    normalized
        .split('\n')
        .flat_map(|line| wrap_preview_line(line, width))
        .collect()
}

fn wrap_preview_line(text: &str, width: usize) -> Vec<String> {
    use unicode_width::UnicodeWidthChar;

    debug_assert!(width > 0);
    if text.is_empty() {
        return vec![String::new()];
    }

    let mut rows = Vec::new();
    let mut current = String::new();
    let mut current_width = 0usize;
    for ch in text.chars() {
        let char_width = UnicodeWidthChar::width(ch).unwrap_or(0);
        if char_width > width {
            if current_width > 0 {
                rows.push(std::mem::take(&mut current));
                current_width = 0;
            } else {
                current.clear();
            }
            rows.push("…".to_string());
            continue;
        }
        if current_width + char_width > width && !current.is_empty() {
            rows.push(std::mem::take(&mut current));
            current_width = 0;
        }
        current.push(ch);
        current_width += char_width;
    }
    if !current.is_empty() || rows.is_empty() {
        rows.push(current);
    }
    rows
}

fn capped_preview_rows(
    rows: &[String],
    content_width: usize,
    max_rows: usize,
) -> Vec<(String, bool)> {
    if rows.len() <= max_rows {
        return rows.iter().cloned().map(|row| (row, false)).collect();
    }

    let tail = rows.last().cloned().unwrap_or_default();
    match max_rows {
        0 => Vec::new(),
        1 => vec![(clipped_tail(&tail, content_width), true)],
        2 => vec![
            (rows[0].clone(), false),
            (clipped_tail(&tail, content_width), true),
        ],
        _ => {
            let tail_count = max_rows - 1;
            let tail_start = rows.len() - tail_count;
            let mut visible = Vec::with_capacity(max_rows);
            visible.push((rows[0].clone(), false));
            visible.extend(rows[tail_start..].iter().enumerate().map(|(index, row)| {
                if index == 0 {
                    (clipped_tail(row, content_width), true)
                } else {
                    (row.clone(), false)
                }
            }));
            visible
        }
    }
}

fn clipped_tail(tail: &str, width: usize) -> String {
    if width <= 1 {
        return "…".to_string();
    }
    format!("…{}", truncate_end_to_width(tail, (width - 1) as u16))
}

fn take_display_prefix(text: &str, max_width: usize) -> String {
    use unicode_width::UnicodeWidthChar;

    let mut result = String::new();
    let mut width = 0usize;
    for ch in text.chars() {
        let char_width = UnicodeWidthChar::width(ch).unwrap_or(0);
        if width + char_width > max_width {
            break;
        }
        result.push(ch);
        width += char_width;
    }
    result
}

pub(crate) fn preview_line_spans<'a>(
    pad_part: &'a str,
    text_part: &'a str,
    padding_color: Option<Color>,
    text_color: Color,
    thinking_label_frame: Option<usize>,
) -> Vec<Span<'a>> {
    let mut spans = Vec::new();
    if !pad_part.is_empty() {
        spans.push(Span::styled(
            pad_part.to_string(),
            Style::default().fg(padding_color.unwrap_or(text_color)),
        ));
    }

    if let Some(frame) = thinking_label_frame
        && let Some(rest) = text_part.strip_prefix("thinking")
    {
        spans.extend(thinking_ripple_spans(frame));
        if !rest.is_empty() {
            spans.push(Span::styled(
                rest.to_string(),
                Style::default().fg(text_color),
            ));
        }
        return spans;
    }

    spans.push(Span::styled(
        text_part.to_string(),
        Style::default().fg(text_color),
    ));
    spans
}

pub(crate) fn animated_hold_preview_text(status: &HoldStatus, frame: usize) -> String {
    let base = crate::stream_markdown::preview_text(status).trim_end_matches('.');
    let dots = match (frame / 2) % 4 {
        0 => "",
        1 => ".",
        2 => "..",
        _ => "...",
    };
    format!("{base}{dots}")
}

pub(crate) fn idle_processing_preview_text(frame: usize) -> &'static str {
    match (frame / 2) % 4 {
        0 => "",
        1 => ".",
        2 => "..",
        _ => "...",
    }
}

pub(crate) fn hold_preview_color(frame: usize) -> Color {
    semantic::HOLD_PREVIEW[(frame / 2) % semantic::HOLD_PREVIEW.len()]
}

pub(crate) fn preview_spinner_padding(processing_frame: usize) -> (String, usize) {
    let n = SPINNER_FRAMES.len();
    let frame_idx = processing_frame % n;
    (format!(" {} ", SPINNER_FRAMES[frame_idx]), frame_idx)
}

fn thinking_ripple_spans(frame: usize) -> Vec<Span<'static>> {
    const LABEL: &str = "thinking";
    // 24 processing ticks at 150 ms: a gentle 3.6-second wave. Modulo before
    // conversion keeps the phase stable even in long-running sessions.
    const PERIOD: usize = 24;
    LABEL
        .chars()
        .enumerate()
        .map(|(index, ch)| {
            // Each symmetric pair pulses once, center first. All letters are
            // back at the base color before the next outward wave starts.
            let distance = index.abs_diff(LABEL.len() - 1 - index) / 2;
            let local_tick = (frame % PERIOD) as f64 - distance as f64 * 4.0;
            let blend = if (0.0..=10.0).contains(&local_tick) {
                (1.0 - (local_tick / 10.0 * std::f64::consts::TAU).cos()) / 2.0
            } else {
                0.0
            };
            let color = match (
                semantic::THINKING_RIPPLE_SECONDARY,
                semantic::THINKING_RIPPLE_PRIMARY,
            ) {
                (Color::Rgb(r0, g0, b0), Color::Rgb(r1, g1, b1)) => {
                    let mix = |a: u8, b: u8| {
                        (f64::from(a) + (f64::from(b) - f64::from(a)) * blend).round() as u8
                    };
                    Color::Rgb(mix(r0, r1), mix(g0, g1), mix(b0, b1))
                }
                (secondary, _) => secondary,
            };
            Span::styled(
                ch.to_string(),
                Style::default().fg(color).add_modifier(Modifier::BOLD),
            )
        })
        .collect()
}

pub(crate) struct QueuePreviewComponent<'a> {
    pub(crate) snapshot: Option<&'a talos_conversation::SteeringQueueSnapshot>,
    pub(crate) followup_count: usize,
    pub(crate) max_rows: u16,
}

pub(crate) struct QueuePlan {
    pub(crate) total_rows: u16,
    pub(crate) entries_to_show: usize,
    pub(crate) hidden_count: usize,
    pub(crate) show_summary: bool,
    pub(crate) show_followup: bool,
    pub(crate) entry_rows: Vec<Vec<String>>,
    pub(crate) entry_clipped: Vec<bool>,
}

/// Compressed layout budget for constrained terminal heights.
/// Returned by `compress_layout` to guide component construction.
pub(crate) struct CompressedLayout {
    pub(crate) panel_max_height: u16,
    pub(crate) preview_max_height: u16,
    pub(crate) queue_max_rows: u16,
    pub(crate) input_max_height: u16,
}

/// Allocate the height remaining after fixed viewport components.
///
/// Priority: modal panels (approval/credential/slash) > natural composer >
/// queue header/body minimum > bounded live preview > remaining queue preview.
/// The returned allocations always sum to no more than `content_budget`.
pub(crate) fn compress_layout(
    content_budget: u16,
    panel_natural: u16,
    composer_natural: u16,
    preview_natural: u16,
    queue_natural: u16,
) -> CompressedLayout {
    let composer_floor = u16::from(composer_natural > 0 && content_budget > 0);
    let panel_max_height = panel_natural.min(content_budget.saturating_sub(composer_floor));
    let after_panel = content_budget.saturating_sub(panel_max_height);
    let input_max_height = composer_natural.min(after_panel);
    let after_input = after_panel.saturating_sub(input_max_height);
    let queue_minimum = queue_natural.min(2).min(after_input);
    let preview_max_height = preview_natural.min(after_input.saturating_sub(queue_minimum));
    let queue_max_rows = queue_natural.min(after_input.saturating_sub(preview_max_height));

    CompressedLayout {
        panel_max_height,
        preview_max_height,
        queue_max_rows,
        input_max_height,
    }
}

impl QueuePreviewComponent<'_> {
    pub(crate) fn plan_with_width(&self, width: usize) -> QueuePlan {
        let steering_total = self.snapshot.map(|s| s.total_count).unwrap_or(0);
        let total = steering_total + self.followup_count;
        if total == 0 || self.max_rows == 0 {
            return QueuePlan {
                total_rows: 0,
                entries_to_show: 0,
                hidden_count: 0,
                show_summary: false,
                show_followup: false,
                entry_rows: Vec::new(),
                entry_clipped: Vec::new(),
            };
        }

        let max_rows = self.max_rows.min(6);
        let content_budget = ((max_rows - 1) as usize).min(5);
        let available = self.snapshot.map(|s| s.entries.len()).unwrap_or(0);
        let entry_rows_all = self
            .snapshot
            .map(|snapshot| {
                snapshot
                    .entries
                    .iter()
                    .map(|entry| queue_entry_rows(entry, width.saturating_sub(4).max(1)))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();

        let entries_if_full = available.min(content_budget);
        let would_hide = steering_total.saturating_sub(entries_if_full);
        let reserve_summary = would_hide > 0 && content_budget > 1;
        let entry_budget = if reserve_summary {
            content_budget.saturating_sub(1)
        } else {
            content_budget
        };

        let mut entries_to_show = 0usize;
        let mut used_rows = 0usize;
        let mut visible_entry_rows = Vec::new();
        let mut visible_entry_clipped = Vec::new();
        for (entry_index, rows) in entry_rows_all.iter().take(entry_budget).enumerate() {
            let row_count = rows
                .len()
                .max(1)
                .min(entry_budget.saturating_sub(used_rows));
            if row_count == 0 {
                break;
            }
            entries_to_show += 1;
            used_rows += row_count;
            let clipped = row_count < rows.len();
            let mut visible_rows = rows.iter().take(row_count).cloned().collect::<Vec<_>>();
            if clipped && let Some(last) = visible_rows.last_mut() {
                let storage_marker_width = if self
                    .snapshot
                    .and_then(|snapshot| snapshot.entries.get(entry_index))
                    .is_some_and(|entry| entry.truncated)
                {
                    2
                } else {
                    0
                };
                *last = mark_queue_row_clipped(
                    last,
                    width
                        .saturating_sub(4)
                        .saturating_sub(storage_marker_width)
                        .max(1),
                );
            }
            visible_entry_rows.push(visible_rows);
            visible_entry_clipped.push(clipped);
            if used_rows >= entry_budget {
                break;
            }
        }
        let hidden_count = steering_total.saturating_sub(entries_to_show);
        let show_summary = hidden_count > 0 && used_rows < content_budget;

        let remaining = content_budget
            .saturating_sub(used_rows)
            .saturating_sub(if show_summary { 1 } else { 0 });
        let show_followup = self.followup_count > 0 && remaining > 0;

        let total_rows = 1
            + used_rows as u16
            + if show_summary { 1 } else { 0 }
            + if show_followup { 1 } else { 0 };

        QueuePlan {
            total_rows,
            entries_to_show,
            hidden_count,
            show_summary,
            show_followup,
            entry_rows: visible_entry_rows,
            entry_clipped: visible_entry_clipped,
        }
    }
}

impl ViewportComponent for QueuePreviewComponent<'_> {
    fn height_hint(&self, width: u16) -> u16 {
        self.plan_with_width(width as usize).total_rows
    }

    fn render(&self, frame: &mut InlineFrame, area: Rect) {
        let max_width = (area.width as usize).saturating_sub(4).max(1);
        let plan = self.plan_with_width(area.width as usize);
        debug_assert_eq!(plan.entries_to_show, plan.entry_rows.len());
        debug_assert_eq!(plan.entry_rows.len(), plan.entry_clipped.len());
        if plan.total_rows == 0 {
            return;
        }

        let dim = Style::default().fg(semantic::DIM_TEXT);
        let steering_total = self.snapshot.map(|s| s.total_count).unwrap_or(0);
        let total = steering_total + self.followup_count;

        let mut lines: Vec<Line> = Vec::new();
        lines.push(Line::from(vec![
            Span::styled(" ", dim),
            Span::styled(
                format!(
                    "{} queued input{}",
                    total,
                    if total == 1 { "" } else { "s" }
                ),
                dim,
            ),
            Span::styled(" (will send after current turn)", dim),
        ]));

        for (entry_index, rows) in plan.entry_rows.iter().enumerate() {
            let truncated = self
                .snapshot
                .and_then(|snap| snap.entries.get(entry_index))
                .is_some_and(|entry| entry.truncated);
            for (row_index, display) in rows.iter().enumerate() {
                let suffix = if truncated && row_index + 1 == rows.len() {
                    " ⚠"
                } else {
                    ""
                };
                lines.push(Line::from(vec![
                    Span::styled("  ", dim),
                    Span::styled(
                        if row_index == 0 { "↳ " } else { "  " },
                        dim.add_modifier(Modifier::DIM),
                    ),
                    Span::styled(display.clone(), dim),
                    Span::styled(suffix, dim),
                ]));
            }
        }

        if plan.show_summary {
            lines.push(Line::from(vec![
                Span::styled("  ", dim),
                Span::styled(format!("+{} more…", plan.hidden_count), dim),
            ]));
        }

        if plan.show_followup {
            let label = if self.followup_count == 1 {
                "followup".to_string()
            } else {
                format!("followup ×{}", self.followup_count)
            };
            let display = truncate_to_display_width(&label, max_width);
            lines.push(Line::from(vec![
                Span::styled("  ", dim),
                Span::styled("↳ ", dim.add_modifier(Modifier::DIM)),
                Span::styled(display, dim),
            ]));
        }

        debug_assert_eq!(
            lines.len(),
            plan.total_rows as usize,
            "render line count must match height_hint"
        );
        frame.render_widget(Paragraph::new(lines), area);
    }
}

fn queue_entry_rows(
    entry: &talos_conversation::SteeringQueueEntry,
    max_width: usize,
) -> Vec<String> {
    let suffix_width = if entry.truncated { 2 } else { 0 };
    let text_width = max_width.saturating_sub(suffix_width).max(1);
    let rows = wrap_to_display_width(&normalize_single_line(&entry.text), text_width);
    if rows.is_empty() {
        vec![String::new()]
    } else {
        rows
    }
}

fn mark_queue_row_clipped(row: &str, max_width: usize) -> String {
    use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

    if max_width == 0 {
        return String::new();
    }
    let marker_width = UnicodeWidthChar::width('…').unwrap_or(1);
    let content_budget = max_width.saturating_sub(marker_width);
    let mut clipped = String::new();
    let mut width = 0usize;
    for ch in row.chars() {
        let ch_width = UnicodeWidthChar::width(ch).unwrap_or(0);
        if width + ch_width > content_budget {
            break;
        }
        clipped.push(ch);
        width += ch_width;
    }
    clipped.push('…');
    debug_assert!(clipped.width() <= max_width);
    clipped
}

pub(crate) fn normalize_single_line(text: &str) -> String {
    text.replace('\r', "").replace('\n', " ⏎ ")
}

pub(crate) fn truncate_to_display_width(text: &str, max_width: usize) -> String {
    use unicode_width::UnicodeWidthStr;
    if text.width() <= max_width {
        return text.to_string();
    }
    let mut result = String::new();
    let mut current = 0usize;
    for ch in text.chars() {
        let w = unicode_width::UnicodeWidthChar::width(ch).unwrap_or(0);
        if current + w > max_width.saturating_sub(1) {
            result.push('…');
            break;
        }
        result.push(ch);
        current += w;
    }
    result
}

/// Wraps text to multiple lines based on display width, preserving
/// each character's display width (CJK = 2 cells, etc). Returns a
/// Vec of wrapped lines, each fitting within `max_width` display cells.
/// Unlike `truncate_to_display_width` which appends `…`, this function
/// produces continuation rows that together contain the full text.
pub(crate) fn wrap_to_display_width(text: &str, max_width: usize) -> Vec<String> {
    if max_width == 0 {
        return vec![text.to_string()];
    }
    use unicode_width::UnicodeWidthChar;
    let mut lines: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut current_w = 0usize;

    for ch in text.chars() {
        let w = UnicodeWidthChar::width(ch).unwrap_or(0);
        if current_w + w > max_width && !current.is_empty() {
            lines.push(std::mem::take(&mut current));
            current_w = 0;
        }
        current.push(ch);
        current_w += w;
    }
    if !current.is_empty() || lines.is_empty() {
        lines.push(current);
    }
    lines
}

pub(crate) struct TipsComponent<'a> {
    pub(crate) compaction_pending: bool,
    pub(crate) processing_frame: usize,
    pub(crate) tip: Option<&'a crate::state::Tip>,
    pub(crate) history_scrolled: bool,
}

impl ViewportComponent for TipsComponent<'_> {
    fn height_hint(&self, _w: u16) -> u16 {
        1
    }

    fn render(&self, frame: &mut InlineFrame, area: Rect) {
        use talos_conversation::TipKind;
        let text = if let Some(tip) = self.tip {
            let color = match tip.kind {
                TipKind::ExitHint | TipKind::QueueHint => semantic::TIP_SUCCESS,
                TipKind::ApprovalResult => semantic::TIP_RESULT,
                TipKind::LagWarning | TipKind::Error => semantic::TIP_ERROR,
                TipKind::Info => semantic::TIP_INFO,
            };
            Text::from(Line::from(Span::styled(
                format!(" {}", tip.text),
                Style::default().fg(color),
            )))
        } else if self.compaction_pending {
            Text::from(Line::from(Span::styled(
                format!(
                    "{}Compacting context…",
                    preview_spinner_padding(self.processing_frame).0
                ),
                Style::default().fg(semantic::TIP_INFO),
            )))
        } else if self.history_scrolled {
            Text::from(Line::from(Span::styled(
                " Ctrl+Down to return to bottom",
                Style::default().fg(semantic::DIM_TEXT),
            )))
        } else {
            Text::from(Line::from(Span::styled(
                " Enter to send, Shift+Enter/Ctrl+J newline, Esc to interrupt, /skills to list skills, Ctrl+G evolution",
                Style::default().fg(semantic::DIM_TEXT),
            )))
        };
        frame.render_widget(Paragraph::new(text), area);
    }
}

pub(crate) struct InputPadComponent;

impl ViewportComponent for InputPadComponent {
    fn height_hint(&self, _w: u16) -> u16 {
        1
    }

    fn render(&self, frame: &mut InlineFrame, area: Rect) {
        frame.render_widget(
            Paragraph::new("").style(Style::default().bg(semantic::INPUT_BG)),
            area,
        );
    }
}

pub(crate) struct InputComponent<'a> {
    pub(crate) state: &'a crate::state::TuiState,
    /// Height allocated by the viewport layout after fixed/modal/queue budgeting.
    pub(crate) max_height: u16,
}

pub(crate) const MAX_COMPOSER_LINES: u16 = 10;

impl ViewportComponent for InputComponent<'_> {
    fn height_hint(&self, width: u16) -> u16 {
        let content_width = composer_content_width(width);
        let content_rows = input_line_count_with_width(&self.state.input_buffer, content_width);
        let cursor_byte_pos = self.state.cursor_byte_pos();
        let cursor_row =
            cursor_line_col_with_width(&self.state.input_buffer[..cursor_byte_pos], content_width)
                .0;

        let natural = content_rows
            .max(cursor_row.saturating_add(1))
            .min(MAX_COMPOSER_LINES);
        natural.min(self.max_height)
    }

    fn render(&self, frame: &mut InlineFrame, area: Rect) {
        let input_text = crate::scrollback_input::build_input_text_with_max_height(
            self.state,
            composer_content_width(area.width),
            self.max_height,
        );
        let input_block = Block::default()
            .style(Style::default().bg(semantic::INPUT_BG))
            .padding(Padding::new(0, COMPOSER_RIGHT_PAD, 0, 0));
        frame.render_widget(Paragraph::new(input_text).block(input_block), area);
    }
}

pub(crate) struct StatusComponent<'a> {
    pub(crate) status: &'a talos_conversation::StatusSnapshot,
    pub(crate) git_summary: Option<&'a crate::scrollback_status_git::GitStatusSummary>,
    pub(crate) width: u16,
}

impl ViewportComponent for StatusComponent<'_> {
    fn height_hint(&self, _w: u16) -> u16 {
        1
    }

    fn render(&self, frame: &mut InlineFrame, area: Rect) {
        let text = build_status_text(self.status, self.width, self.git_summary);
        frame.render_widget(Paragraph::new(text), area);
    }
}

pub(crate) struct BottomPanelComponent<'a> {
    pub(crate) menu: &'a crate::state::BottomPanelState,
    pub(crate) query: &'a str,
    pub(crate) max_height: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BottomPanelPlacement {
    AboveInput,
    BelowInput,
}

pub(crate) const fn bottom_panel_placement(
    screen_height: u16,
    base_height: u16,
    menu_height: u16,
) -> BottomPanelPlacement {
    if base_height.saturating_add(menu_height) <= screen_height {
        BottomPanelPlacement::BelowInput
    } else {
        BottomPanelPlacement::AboveInput
    }
}

pub(crate) fn bottom_panel_rows(
    total: usize,
    area_height: u16,
    header_rows: u16,
) -> (usize, bool, bool) {
    let show_separator = area_height > header_rows;
    let row_capacity = area_height.saturating_sub(header_rows + u16::from(show_separator)) as usize;
    let initial_visible = total
        .min(crate::state::SLASH_MENU_MAX_VISIBLE)
        .min(row_capacity);
    let show_indicator = total > initial_visible && row_capacity >= 2;
    let visible = total
        .min(crate::state::SLASH_MENU_MAX_VISIBLE)
        .min(row_capacity.saturating_sub(usize::from(show_indicator)));
    (visible, show_separator, show_indicator)
}

impl ViewportComponent for BottomPanelComponent<'_> {
    fn height_hint(&self, w: u16) -> u16 {
        if !self.menu.is_open {
            return 0;
        }
        if self.menu.is_approval() {
            let Some(crate::state::PanelKind::Approval {
                arguments, preview, ..
            }) = &self.menu.kind
            else {
                return 0;
            };
            if !self.menu.approval_view.expanded
                && let Some(presentation) = &self.menu.approval_view.presentation
            {
                return u16::try_from(presentation.summary.len().saturating_add(7).saturating_add(
                    approval_review_lines(preview.as_deref().unwrap_or_default(), w).len(),
                ))
                .unwrap_or(u16::MAX)
                .min(20)
                .min(self.max_height);
            }
            return approval_natural_height_with_preview(w, arguments, preview.as_deref())
                .min(if self.menu.approval_view.expanded {
                    20
                } else if self.menu.approval_view.presentation.is_some()
                    || !approval_review_lines(preview.as_deref().unwrap_or_default(), w).is_empty()
                {
                    16
                } else {
                    12
                })
                .min(self.max_height);
        }
        if self.menu.is_credential_input() {
            let (is_connect, has_default_endpoint) = match &self.menu.kind {
                Some(crate::state::PanelKind::CredentialInput {
                    connect_mode: true,
                    default_base_url,
                    ..
                }) => (true, default_base_url.is_some()),
                _ => (false, false),
            };
            return (if is_connect && !has_default_endpoint {
                4u16
            } else {
                3u16
            })
            .min(self.max_height);
        }
        if self.menu.is_provider_wizard() {
            let confirm = matches!(
                self.menu.kind,
                Some(crate::state::PanelKind::ProviderWizard {
                    step: crate::state::WizardStep::Confirm,
                    ..
                })
            );
            let natural_height = match self.menu.kind {
                Some(crate::state::PanelKind::ProviderWizard {
                    step: crate::state::WizardStep::Protocol,
                    ..
                }) => 5,
                _ if confirm => 6,
                _ => 3,
            };
            return natural_height.min(self.max_height);
        }
        let filtered = self.menu.filtered_items(self.query).len();
        let extra_header = if self.menu.is_variant_picker() || self.menu.is_model_list() {
            2
        } else {
            0
        };
        let natural_height = if filtered == 0 {
            1 + extra_header
        } else {
            let visible = filtered.min(crate::state::SLASH_MENU_MAX_VISIBLE) as u16;
            let indicator = u16::from(filtered > crate::state::SLASH_MENU_MAX_VISIBLE);
            1 + extra_header + visible + indicator
        };
        natural_height.min(self.max_height)
    }

    fn render(&self, frame: &mut InlineFrame, area: Rect) {
        if !self.menu.is_open || area.height == 0 {
            return;
        }

        if self.menu.is_approval() {
            self.render_approval(frame, area);
            return;
        }

        if self.menu.is_credential_input() {
            let (provider, model_id, connect_mode, has_default_endpoint) = match &self.menu.kind {
                Some(crate::state::PanelKind::CredentialInput {
                    provider,
                    model_id,
                    connect_mode,
                    default_base_url,
                }) => (
                    provider.as_str(),
                    model_id.as_deref(),
                    *connect_mode,
                    default_base_url.is_some(),
                ),
                _ => ("?", None, false, false),
            };
            let style = Style::default().bg(semantic::INPUT_BG);
            let dim = Style::default().fg(semantic::DIM_TEXT);
            let header = match model_id {
                Some(id) => format!(" Provider: {provider}  Model: {id}"),
                None => format!(" Provider: {provider}"),
            };

            let api_key_display = credential_display_text(self.menu.credential_buffer.as_str());
            let api_key_color = if self.menu.credential_buffer.is_empty() {
                dim
            } else {
                Style::default().fg(semantic::TEXT_PRIMARY)
            };

            let mut lines = vec![Line::from(Span::styled(
                header,
                Style::default().fg(crate::nord::NORD8).bold(),
            ))];

            if !connect_mode {
                lines.push(Line::from(Span::styled(
                    " Enter the API key for this provider and press Enter (Esc to cancel).",
                    dim,
                )));
                lines.push(Line::from(Span::styled(
                    format!(" ▸ {api_key_display}"),
                    api_key_color,
                )));
                frame.render_widget(Paragraph::new(lines).style(style), area);
                return;
            }

            if has_default_endpoint {
                lines.push(Line::from(Span::styled(
                    " Enter the API key for this provider and press Enter (Esc to cancel).",
                    dim,
                )));
                lines.push(Line::from(Span::styled(
                    format!(" ▸ {api_key_display}"),
                    api_key_color,
                )));
                frame.render_widget(Paragraph::new(lines).style(style), area);
                return;
            }

            let is_base_url_field =
                self.menu.credential_field == crate::state::CredentialField::BaseUrl;
            let base_url_display = if self.menu.base_url_buffer.is_empty() {
                "(required)".to_string()
            } else {
                self.menu.base_url_buffer.clone()
            };

            if is_base_url_field {
                lines.push(Line::from(Span::styled(
                    " Base URL is required for custom providers. Enter to save (Esc to cancel).",
                    dim,
                )));
                lines.push(Line::from(Span::styled(
                    format!("   API key: {api_key_display}"),
                    dim,
                )));
                lines.push(Line::from(Span::styled(
                    format!(" ▸ {base_url_display}"),
                    Style::default().fg(semantic::TEXT_PRIMARY),
                )));
            } else {
                lines.push(Line::from(Span::styled(
                    " Enter the API key, then Enter to continue to the required base URL (Esc to cancel).",
                    dim,
                )));
                lines.push(Line::from(Span::styled(
                    format!(" ▸ {api_key_display}"),
                    api_key_color,
                )));
                lines.push(Line::from(Span::styled(
                    format!("   Base URL: {base_url_display}"),
                    dim,
                )));
            }

            frame.render_widget(Paragraph::new(lines).style(style), area);
            return;
        }

        if self.menu.is_provider_wizard() {
            let Some(crate::state::PanelKind::ProviderWizard {
                step,
                name,
                protocol,
                base_url,
                api_key,
                is_update,
            }) = &self.menu.kind
            else {
                return;
            };
            let style = Style::default().bg(semantic::INPUT_BG);
            let dim = Style::default().fg(semantic::DIM_TEXT);
            let primary = Style::default().fg(semantic::TEXT_PRIMARY);
            let title = if *is_update {
                " Update custom provider"
            } else {
                " Add custom provider"
            };
            let (step_number, step_label, instruction, value) = match step {
                crate::state::WizardStep::Name => (
                    1,
                    "Name",
                    " Enter a provider slug (Esc to cancel).",
                    if name.is_empty() {
                        "(required)".to_string()
                    } else {
                        name.clone()
                    },
                ),
                crate::state::WizardStep::Protocol => (
                    2,
                    "Protocol",
                    " Up/Down selects a protocol; Enter continues.",
                    String::new(),
                ),
                crate::state::WizardStep::BaseUrl => (
                    3,
                    "Base URL",
                    " Enter the provider base URL (Esc to cancel).",
                    if base_url.is_empty() {
                        "(required)".to_string()
                    } else {
                        base_url.clone()
                    },
                ),
                crate::state::WizardStep::ApiKey => (
                    4,
                    "API key",
                    " Enter the API key; it is masked (Esc to cancel).",
                    credential_display_text(api_key).into_owned(),
                ),
                crate::state::WizardStep::Confirm => (
                    5,
                    "Confirm",
                    " Review the values below, then press Enter to save (Esc to cancel).",
                    String::new(),
                ),
            };
            let mut lines = vec![Line::from(Span::styled(
                format!("{title} — Step {step_number}/5: {step_label}"),
                Style::default().fg(crate::nord::NORD8).bold(),
            ))];
            lines.push(Line::from(Span::styled(instruction, dim)));
            if *step == crate::state::WizardStep::Confirm {
                lines.extend([
                    Line::from(Span::styled(format!(" Name: {name}"), primary)),
                    Line::from(Span::styled(format!(" Protocol: {protocol}"), primary)),
                    Line::from(Span::styled(format!(" Base URL: {base_url}"), primary)),
                    Line::from(Span::styled(
                        format!(" API key: {}", credential_display_text(api_key)),
                        primary,
                    )),
                ]);
            } else if *step == crate::state::WizardStep::Protocol {
                let openai_marker = if protocol == "openai-chat" {
                    "▸"
                } else {
                    " "
                };
                let anthropic_marker = if protocol == "anthropic-messages" {
                    "▸"
                } else {
                    " "
                };
                let responses_marker = if protocol == "openai-responses" {
                    "▸"
                } else {
                    " "
                };
                lines.extend([
                    Line::from(Span::styled(
                        format!(" {openai_marker} openai-chat"),
                        primary,
                    )),
                    Line::from(Span::styled(
                        format!(" {anthropic_marker} anthropic-messages"),
                        primary,
                    )),
                    Line::from(Span::styled(
                        format!(" {responses_marker} openai-responses"),
                        primary,
                    )),
                ]);
            } else {
                lines.push(Line::from(Span::styled(format!(" ▸ {value}"), primary)));
            }
            frame.render_widget(Paragraph::new(lines).style(style), area);
            return;
        }

        let indices = self.menu.filtered_indices(self.query);
        if indices.is_empty() {
            let dim = Style::default().fg(semantic::DIM_TEXT);
            let text = if self.menu.is_slash() {
                Line::from(Span::styled(" No matching commands", dim))
            } else {
                Line::from(Span::styled(" No matches", dim))
            };
            frame.render_widget(
                Paragraph::new(text).style(Style::default().bg(semantic::INPUT_BG)),
                area,
            );
            return;
        }

        let total = indices.len();
        let extra_header = if self.menu.is_variant_picker() || self.menu.is_model_list() {
            2
        } else {
            0
        };
        let (visible, show_separator, show_indicator) =
            bottom_panel_rows(total, area.height, extra_header);

        let selected_pos = indices
            .iter()
            .position(|&i| i == self.menu.selected_index)
            .unwrap_or(0);

        let scroll_offset = if selected_pos >= visible {
            selected_pos - visible + 1
        } else {
            0
        };

        let dim = Style::default().fg(semantic::DIM_TEXT);
        let primary = Style::default().fg(semantic::TEXT_PRIMARY);
        let selected_style = Style::default()
            .fg(semantic::TEXT_ACCENT)
            .bg(semantic::NORD2);
        let header_style = Style::default()
            .fg(semantic::TEXT_WARNING)
            .bg(semantic::NORD2)
            .bold();
        let header_selected = Style::default()
            .fg(semantic::TEXT_WARNING)
            .bg(semantic::NORD2)
            .bold();

        let mut lines: Vec<Line<'static>> = Vec::with_capacity(area.height as usize);

        if let Some(crate::state::PanelKind::VariantPicker {
            provider, model_id, ..
        }) = &self.menu.kind
        {
            lines.push(Line::from(Span::styled(
                format!(" Model: {model_id}   Provider: {provider}"),
                Style::default().fg(crate::nord::NORD8).bold(),
            )));
            lines.push(Line::from(Span::styled(
                " Select a variant (or press Esc to cancel)",
                dim,
            )));
        } else if let Some(crate::state::PanelKind::ModelList { provider }) = &self.menu.kind {
            lines.push(Line::from(Span::styled(
                format!(" Provider: {provider}"),
                Style::default().fg(crate::nord::NORD8).bold(),
            )));
            lines.push(Line::from(Span::styled(
                " Select a model (or press Esc to cancel)",
                dim,
            )));
        }

        if show_separator {
            let separator = format!(" {}", "─".repeat(area.width.saturating_sub(1) as usize));
            lines.push(Line::from(Span::styled(separator, dim)));
        }

        for i in 0..visible {
            let pos = scroll_offset + i;
            if pos >= total {
                break;
            }
            let raw_idx = indices[pos];
            let item = &self.menu.items[raw_idx];
            let is_selected = raw_idx == self.menu.selected_index;

            if item.action == crate::state::PanelItemAction::Header {
                let style = if is_selected {
                    header_selected
                } else {
                    header_style
                };
                lines.push(Line::from(Span::styled(
                    format!("  {} ───", item.label),
                    style,
                )));
                continue;
            }

            let (name, desc) = if self.menu.is_slash() {
                let command_name = item.label.strip_prefix('/').unwrap_or(&item.label);
                let name = if let crate::state::PanelItemAction::SlashCommand {
                    arg_hint: Some(arg_hint),
                    ..
                } = &item.action
                {
                    format!("  /{command_name} {arg_hint}")
                } else {
                    format!("  /{command_name}")
                };
                let mode = if matches!(
                    &item.action,
                    crate::state::PanelItemAction::SlashCommand {
                        execution_mode: talos_conversation::CommandExecutionMode::DirectExecution,
                        ..
                    }
                ) {
                    "  —  Enter to run"
                } else {
                    "  —  Enter to complete"
                };
                let desc = format!("{mode}; {}", item.description);
                (name, desc)
            } else {
                let marker = if self.menu.is_variant_picker() || self.menu.is_model_list() {
                    if is_selected { "▶ " } else { "  " }
                } else if item.is_current {
                    "▶ "
                } else {
                    "  "
                };
                let name = format!("{marker}{}", item.label);
                let desc = if item.description.is_empty() {
                    String::new()
                } else {
                    format!("  —  {}", item.description)
                };
                (name, desc)
            };

            if is_selected {
                let name_span = Span::styled(name, selected_style);
                let desc_span = Span::styled(desc, selected_style);
                lines.push(Line::from(vec![name_span, desc_span]));
            } else {
                let name_span = Span::styled(name, primary);
                let desc_span = Span::styled(desc, dim);
                lines.push(Line::from(vec![name_span, desc_span]));
            }
        }

        if show_indicator {
            let indicator = format!("  … {}/{}", scroll_offset + visible, total);
            lines.push(Line::from(Span::styled(indicator, dim)));
        }

        let text = Text::from(lines);
        frame.render_widget(
            Paragraph::new(text).style(Style::default().bg(semantic::INPUT_BG)),
            area,
        );
    }
}

impl BottomPanelComponent<'_> {
    fn render_approval(&self, frame: &mut InlineFrame, area: Rect) {
        let Some(crate::state::PanelKind::Approval {
            tool_name,
            arguments,
            preview,
        }) = &self.menu.kind
        else {
            return;
        };

        let warn = semantic::TEXT_WARNING;
        let accent = semantic::TEXT_ACCENT;
        let dim = semantic::DIM_TEXT;
        let nord2 = semantic::NORD2;
        let input_bg = semantic::INPUT_BG;
        let selected_style = Style::default().fg(accent).bg(nord2);
        // Approval choices are actionable controls, not secondary metadata. Keep every
        // unselected choice readable against the input background while selection remains
        // distinguishable through the accent/background style above.
        let unselected_style = Style::default().fg(semantic::TEXT_PRIMARY).bg(input_bg);

        let width = area.width;
        let height = area.height as usize;
        let wide = width >= 60;
        let preview_fully_visible = approval_scope_reviewed(self.menu, width, area.height);

        let mut lines: Vec<Line<'static>> = Vec::new();

        let sep = format!(" {}", "─".repeat(width.saturating_sub(1) as usize));
        lines.push(Line::from(Span::styled(sep, Style::default().fg(dim))));

        if wide {
            let prefix = format!("  \u{26a0} {tool_name}: ");
            let arg_w = width
                .saturating_sub(unicode_width::UnicodeWidthStr::width(prefix.as_str()) as u16)
                .max(1) as usize;
            let args_disp = truncate_one_line(arguments, arg_w);
            lines.push(Line::from(Span::styled(
                format!("{prefix}{args_disp}"),
                Style::default().fg(warn).bg(nord2).bold(),
            )));
        } else {
            lines.push(Line::from(Span::styled(
                format!("  \u{26a0} {tool_name}"),
                Style::default().fg(warn).bg(nord2).bold(),
            )));
        }

        let options_count = self.menu.items.len();
        let mandatory = 1 + 1 + options_count;
        let budget = height.saturating_sub(mandatory);

        if let Some(preview) = preview.as_deref().filter(|value| !value.trim().is_empty()) {
            let full = if !self.menu.approval_view.expanded
                && self.menu.approval_view.presentation.is_some()
            {
                Vec::new()
            } else {
                approval_scope_lines(preview, width)
            };
            let capacity = budget.saturating_sub(2);
            let compact = full.len() > capacity;
            let title = if self.menu.approval_view.expanded {
                format!(
                    "  Scope details {}/{} [d] summary",
                    self.menu
                        .approval_view
                        .offset
                        .saturating_add(1)
                        .min(full.len()),
                    full.len()
                )
            } else if self.menu.approval_view.presentation.is_some() {
                "  Operation approval [d] exact evidence".to_string()
            } else if compact {
                "  Permission scope summary [d] details".to_string()
            } else {
                "  Always approve scope:".to_string()
            };
            if budget > 0 {
                lines.push(Line::from(Span::styled(
                    title,
                    Style::default().fg(accent).bold(),
                )));
            }
            let scope_lines = if self.menu.approval_view.expanded {
                full.into_iter()
                    .skip(self.menu.approval_view.offset)
                    .take(capacity)
                    .collect()
            } else if let Some(presentation) = &self.menu.approval_view.presentation {
                presentation
                    .summary
                    .iter()
                    .map(|line| truncate_one_line(line, usize::from(width).saturating_sub(4)))
                    .chain(approval_review_lines(preview, width))
                    .collect()
            } else if compact {
                approval_scope_summary(preview, width)
            } else {
                full
            };
            for line in scope_lines.into_iter().take(capacity) {
                lines.push(Line::from(Span::styled(
                    format!("  {line}"),
                    Style::default().fg(semantic::TEXT_PRIMARY),
                )));
            }
            if lines.len() < height.saturating_sub(options_count) {
                lines.push(Line::from(Span::styled(
                    if self.menu.approval_view.expanded {
                        "  PgUp/PgDn: scope pages; [d]: summary"
                    } else {
                        "  [d] full scope; summary does not widen grants"
                    },
                    Style::default().fg(dim),
                )));
            }
        }

        let remaining_budget = height.saturating_sub(mandatory + lines.len().saturating_sub(2));
        if !wide && !arguments.trim().is_empty() && remaining_budget > 0 {
            let arg_w = (width as usize).saturating_sub(4).max(1);
            let arg_max = remaining_budget.min(2);
            let wrapped = wrap_text_to_lines(arguments, arg_w, arg_max);
            for wl in &wrapped {
                lines.push(Line::from(Span::styled(
                    format!("  {wl}"),
                    Style::default().fg(warn).bg(input_bg),
                )));
            }
        }

        for (i, item) in self.menu.items.iter().enumerate() {
            if lines.len() >= height {
                break;
            }
            let is_selected = i == self.menu.selected_index;
            let style = if is_selected {
                selected_style
            } else {
                unselected_style
            };
            let once_only = self
                .menu
                .approval_view
                .presentation
                .as_ref()
                .is_some_and(|p| p.once_only);
            let label = if i == 1 && once_only {
                "[2] approve once (no reusable grant)"
            } else if i == 1 && !preview_fully_visible {
                "[2] review full scope first"
            } else {
                item.label.as_str()
            };
            lines.push(Line::from(Span::styled(format!("  {label}"), style)));
        }

        if lines.len() < height {
            lines.push(Line::from(Span::styled(
                "  Up/Down to navigate, Enter to confirm",
                Style::default().fg(dim).bg(input_bg),
            )));
        }

        frame.render_widget(
            Paragraph::new(Text::from(lines)).style(Style::default().bg(input_bg)),
            area,
        );
    }
}

fn truncate_one_line(value: &str, max_width: usize) -> String {
    let single = value.replace('\n', " ");
    if unicode_width::UnicodeWidthStr::width(single.as_str()) <= max_width {
        return single;
    }
    if max_width == 0 {
        return String::new();
    }
    let mut width = 0usize;
    let mut result = String::new();
    for ch in single.chars() {
        let cw = unicode_width::UnicodeWidthChar::width(ch).unwrap_or(0);
        if width + cw > max_width.saturating_sub(1) {
            break;
        }
        result.push(ch);
        width += cw;
    }
    result + "…"
}

#[cfg(test)]
pub(crate) fn approval_natural_height(width: u16, arguments: &str) -> u16 {
    approval_natural_height_with_preview(width, arguments, None)
}

fn approval_natural_height_with_preview(width: u16, arguments: &str, preview: Option<&str>) -> u16 {
    const BASE: u16 = 6;
    let argument_rows = if width >= 60 || arguments.trim().is_empty() {
        0
    } else {
        let arg_w = (width as usize).saturating_sub(4).max(1);
        let wrapped = wrap_text_to_lines(arguments, arg_w, 2);
        u16::try_from(wrapped.len()).unwrap_or(u16::MAX)
    };
    let preview_rows = preview
        .filter(|value| !value.trim().is_empty())
        .map(|value| {
            let scope_rows =
                u16::try_from(approval_scope_lines(value, width).len()).unwrap_or(u16::MAX);
            2u16.saturating_add(scope_rows)
        })
        .unwrap_or(0);
    BASE.saturating_add(argument_rows)
        .saturating_add(preview_rows)
}

pub(crate) fn approval_preview_fully_visible(
    width: u16,
    available_height: u16,
    preview: Option<&str>,
) -> bool {
    let Some(preview) = preview.filter(|value| !value.trim().is_empty()) else {
        return true;
    };
    let scope_rows = approval_scope_lines(preview, width).len();

    // Keep the separator, tool header, scope title, and all three decisions visible.
    usize::from(available_height) >= 8usize.saturating_add(scope_rows)
}

// Scope entries retain explicit line boundaries; wrapping must not merge grants.
pub(crate) fn approval_scope_lines(preview: &str, width: u16) -> Vec<String> {
    preview
        .lines()
        .flat_map(|line| {
            if line.is_empty() {
                vec![String::new()]
            } else {
                wrap_text_to_lines(
                    line,
                    usize::from(width).saturating_sub(4).max(1),
                    usize::MAX,
                )
            }
        })
        .collect()
}

// The CLI puts localized review effects and decision points before the exact scope.
// Keep this bounded explanation visible when collapsing large evidence inventories.
fn approval_review_lines(preview: &str, width: u16) -> Vec<String> {
    preview
        .strip_prefix("Auto review:\n")
        .and_then(|text| text.split_once("\n\nPermission scope:\n"))
        .map(|(review, _)| {
            review
                .lines()
                .filter(|line| !line.trim().is_empty())
                .take(5)
                .map(|line| truncate_one_line(line, usize::from(width).saturating_sub(4)))
                .collect()
        })
        .unwrap_or_default()
}

fn approval_scope_summary(preview: &str, width: u16) -> Vec<String> {
    let mut counts = std::collections::BTreeMap::<&str, usize>::new();
    let mut notes = 0;
    for line in preview.lines().filter(|line| !line.trim().is_empty()) {
        if let Some((kind, _)) = line.split_once(": ")
            && let Some(category) =
                ["Read", "Write", "Execute", "Network"]
                    .into_iter()
                    .find(|prefix| {
                        kind.strip_prefix(prefix)
                            .is_some_and(|rest| rest.starts_with(' '))
                    })
        {
            *counts.entry(category).or_default() += 1;
        } else {
            notes += 1;
        }
    }
    let total: usize = counts.values().sum();
    let mut lines = approval_review_lines(preview, width);
    lines.push(format!(
        "{total} scope entries; {notes} explanation/detail lines"
    ));
    for (kind, count) in &counts {
        lines.push(format!("{kind}: {count}"));
    }
    if total == 0 {
        lines.push("Scope text is available in full details.".to_string());
    }
    lines
        .into_iter()
        .map(|line| truncate_one_line(&line, usize::from(width).saturating_sub(4)))
        .collect()
}

pub(crate) fn approval_scope_reviewed(
    menu: &crate::state::BottomPanelState,
    width: u16,
    height: u16,
) -> bool {
    let Some(crate::state::PanelKind::Approval {
        preview: Some(preview),
        ..
    }) = &menu.kind
    else {
        return true;
    };
    if menu
        .approval_view
        .presentation
        .as_ref()
        .is_some_and(|p| p.once_only)
    {
        return false; // This surface never issues reusable decisions.
    }
    let rows = approval_scope_lines(preview, width).len();
    let view = &menu.approval_view;
    approval_preview_fully_visible(width, height, Some(preview))
        || (view.width == width && view.reviewed >= rows)
}

pub(crate) fn record_approval_page(
    menu: &mut crate::state::BottomPanelState,
    width: u16,
    height: u16,
) {
    let Some(crate::state::PanelKind::Approval {
        preview: Some(preview),
        ..
    }) = &menu.kind
    else {
        return;
    };
    if !menu.approval_view.expanded && menu.approval_view.presentation.is_some() {
        return; // Summary display is not evidence that exact rows were displayed.
    }
    let rows = approval_scope_lines(preview, width).len();
    let view = &mut menu.approval_view;
    if view.width != width {
        view.reviewed = 0;
        view.width = width;
    }
    view.total_rows = rows;
    view.page_size = usize::from(height).saturating_sub(7);
    if view.expanded && view.offset <= view.reviewed {
        view.reviewed = view
            .reviewed
            .max(view.offset.saturating_add(view.page_size).min(rows));
    } else if view.presentation.is_none() && rows <= view.page_size {
        view.reviewed = rows;
    }
}

pub(crate) fn wrap_text_to_lines(text: &str, max_width: usize, max_lines: usize) -> Vec<String> {
    if max_width == 0 || max_lines == 0 {
        return Vec::new();
    }
    let flat: String = text
        .chars()
        .map(|c| if c == '\n' { ' ' } else { c })
        .collect();

    let mut all_lines: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut current_w = 0usize;

    for ch in flat.chars() {
        let cw = unicode_width::UnicodeWidthChar::width(ch).unwrap_or(0);
        if current_w + cw > max_width && !current.is_empty() {
            all_lines.push(std::mem::take(&mut current));
            current_w = 0;
        }
        current.push(ch);
        current_w += cw;
    }
    if !current.is_empty() {
        all_lines.push(current);
    }

    if all_lines.is_empty() {
        return Vec::new();
    }

    if all_lines.len() <= max_lines {
        return all_lines;
    }

    let mut result: Vec<String> = all_lines[..max_lines].to_vec();
    if let Some(last) = result.last_mut() {
        while unicode_width::UnicodeWidthStr::width(last.as_str()) >= max_width && !last.is_empty()
        {
            last.pop();
        }
        last.push('…');
    }
    result
}

pub(crate) fn truncate_end_to_width(s: &str, max_width: u16) -> String {
    let max = max_width as usize;
    if unicode_width::UnicodeWidthStr::width(s) <= max {
        return s.to_string();
    }
    let chars: Vec<char> = s.chars().collect();
    let mut width = 0usize;
    let mut start = chars.len();
    for (i, ch) in chars.iter().enumerate().rev() {
        let cw = unicode_width::UnicodeWidthChar::width(*ch).unwrap_or(0);
        if width + cw > max {
            break;
        }
        width += cw;
        start = i;
    }
    chars[start..].iter().collect()
}

pub(crate) fn stream_padding_for(
    source: Option<&MessageSource>,
    line_index: usize,
) -> &'static str {
    if line_index > 0 {
        return "   ";
    }

    match source {
        Some(MessageSource::User) => " > ",
        Some(MessageSource::Assistant) => " • ",
        Some(MessageSource::System) => " # ",
        Some(MessageSource::Error) => " ! ",
        Some(MessageSource::Reasoning) => " ◇ ",
        Some(MessageSource::Tool { .. }) => " ● ",
        None => "   ",
    }
}

pub(crate) fn stream_bg_for(source: Option<&MessageSource>) -> Option<CColor> {
    match source {
        Some(MessageSource::User) => to_crossterm_color(semantic::INPUT_BG),
        _ => None,
    }
}

pub(crate) fn prefix_color_for(
    source: Option<&MessageSource>,
    line_index: usize,
) -> Option<CColor> {
    if line_index > 0 {
        return None;
    }

    match source {
        Some(MessageSource::User) => to_crossterm_color(semantic::PREFIX_USER),
        Some(MessageSource::Assistant)
        | Some(MessageSource::Tool { .. })
        | Some(MessageSource::Reasoning) => to_crossterm_color(semantic::PREFIX_ASSISTANT),
        Some(MessageSource::System) => to_crossterm_color(semantic::PREFIX_SYSTEM),
        Some(MessageSource::Error) => to_crossterm_color(semantic::PREFIX_ERROR),
        None => None,
    }
}

pub(crate) fn stream_opening_lines(
    stream_count: usize,
    opening: Vec<ScrollbackLine>,
) -> Vec<ScrollbackLine> {
    let mut lines = Vec::new();
    if stream_count > 0 {
        lines.push(ScrollbackLine::plain(String::new(), None));
    }
    lines.extend(opening);
    lines
}

pub(crate) fn strip_llm_hints(content: &str) -> String {
    content
        .trim_end_matches("\n\n[Analyze the error above and try a different approach.]")
        .to_string()
}

pub(crate) fn summary_fields_for(tool_name: &str) -> Vec<String> {
    match tool_name {
        "read" | "write" | "edit" | "delete" | "ls" | "stat" => vec!["path".to_string()],
        "bash" => vec!["command".to_string()],
        "process" => ["action", "job_id", "cursor", "max_bytes", "wait_ms"]
            .into_iter()
            .map(String::from)
            .collect(),
        "grep" => vec!["pattern".to_string()],
        "glob" => vec!["pattern".to_string()],
        "fetch_url" => vec!["url".to_string(), "mode".to_string()],
        "http_request" => vec!["method".to_string(), "url".to_string()],
        "save_url" => vec!["url".to_string(), "destination".to_string()],
        "web_search" => vec!["query".to_string()],
        "git_add" | "git_commit" | "git_push" | "git_pull" | "git_checkout" => {
            vec!["path".to_string()]
        }
        _ => vec![],
    }
}

#[allow(dead_code)]
pub(crate) fn render_history_messages(
    stream_count: &mut usize,
    history: &[Message],
    viewport_width: u16,
) -> Vec<ScrollbackLine> {
    let mut lines = Vec::new();
    let mut pending_tool_names: Vec<String> = Vec::new();
    for message in history {
        match message {
            Message::Tool { result } => {
                let tool_name = if !pending_tool_names.is_empty() {
                    pending_tool_names.remove(0)
                } else {
                    result.tool_use_id.clone()
                };
                let icon = if result.is_error { "✗" } else { "" };
                let color = if result.is_error {
                    to_crossterm_color(semantic::TEXT_ERROR)
                } else {
                    to_crossterm_color(semantic::TEXT_SUCCESS)
                };
                let content = strip_llm_hints(&result.content);
                let display = talos_conversation::ToolResultDisplay {
                    todo_presentation: None,
                    tool_name: Some(tool_name),
                    is_error: result.is_error,
                    content,
                };
                lines.extend(crate::tool_display::build_tool_result_scrollback_lines(
                    &display,
                    icon,
                    color,
                    viewport_width,
                ));
            }
            Message::Assistant {
                content,
                tool_calls,
                ..
            } => {
                let tool_calls_in_text = talos_core::message::extract_tool_calls_from_text(content);
                let cleaned = talos_core::message::strip_tool_syntax(content);
                let has_tool_calls = !tool_calls.is_empty() || !tool_calls_in_text.is_empty();

                pending_tool_names.clear();
                for tc in tool_calls {
                    pending_tool_names.push(tc.name.clone());
                }

                if !has_tool_calls && !cleaned.is_empty() {
                    lines.extend(render_history_message(
                        stream_count,
                        MessageSource::Assistant,
                        &cleaned,
                    ));
                }

                let calls: Vec<talos_conversation::ToolCallDisplay> = if !tool_calls.is_empty() {
                    tool_calls
                        .iter()
                        .map(|tc| talos_conversation::ToolCallDisplay {
                            tool_name: tc.name.clone(),
                            arguments: tc.input.clone(),
                            provenance: talos_core::tool::ToolProvenance::Native,
                            summary_fields: summary_fields_for(&tc.name),
                        })
                        .collect()
                } else if !tool_calls_in_text.is_empty() {
                    for tc in &tool_calls_in_text {
                        pending_tool_names.push(tc.name.clone());
                    }
                    tool_calls_in_text
                        .iter()
                        .map(|tc| talos_conversation::ToolCallDisplay {
                            tool_name: tc.name.clone(),
                            arguments: tc.input.clone(),
                            provenance: talos_core::tool::ToolProvenance::Native,
                            summary_fields: summary_fields_for(&tc.name),
                        })
                        .collect()
                } else {
                    vec![]
                };

                for call in &calls {
                    lines.extend(crate::tool_display::build_tool_call_scrollback_lines(
                        call,
                        viewport_width,
                    ));
                }
            }
            _ => {
                let Some((source, content)) = history_message_parts(message) else {
                    continue;
                };
                if content.is_empty() {
                    continue;
                }
                lines.extend(render_history_message(stream_count, source, &content));
            }
        }
    }
    lines
}

pub(crate) fn render_history_message(
    stream_count: &mut usize,
    source: MessageSource,
    content: &str,
) -> Vec<ScrollbackLine> {
    render_message(
        &mut StreamRenderState::default(),
        stream_count,
        source,
        content,
    )
}

pub(crate) fn render_message(
    renderer: &mut StreamRenderState,
    stream_count: &mut usize,
    source: MessageSource,
    content: &str,
) -> Vec<ScrollbackLine> {
    let mut lines = stream_opening_lines(*stream_count, renderer.start(source));
    lines.extend(renderer.push_chunk(content));
    if !content.ends_with('\n') {
        lines.extend(renderer.push_chunk("\n"));
    }
    lines.extend(renderer.finish());
    *stream_count += 1;
    lines
}

fn history_message_parts(message: &Message) -> Option<(MessageSource, String)> {
    match message {
        Message::User { content } => Some((MessageSource::User, content.clone())),
        Message::Assistant { content, .. } => Some((MessageSource::Assistant, content.clone())),
        Message::Tool { result } => Some((
            MessageSource::Tool {
                name: result.tool_use_id.clone(),
            },
            result.content.clone(),
        )),
        Message::System { content, .. } => Some((MessageSource::System, content.clone())),
        Message::Context { content } => Some((MessageSource::System, content.clone())),
        // R10: Multimodal messages must render a safe summary instead of
        // being silently dropped on history hydration. We surface only
        // the text content (if any) and a per-image marker containing
        // basename + MIME + byte count. Full canonical paths and image
        // bytes never enter the terminal scrollback.
        Message::Multimodal { parts } => {
            let mut summary = String::new();
            for part in parts {
                match part {
                    talos_core::message::ContentPart::Text { text } => {
                        if !summary.is_empty() {
                            summary.push('\n');
                        }
                        summary.push_str(text);
                    }
                    talos_core::message::ContentPart::Image {
                        path,
                        mime,
                        byte_count,
                        content_digest: _,
                    } => {
                        if !summary.is_empty() {
                            summary.push('\n');
                        }
                        let basename = path
                            .file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("(unknown)");
                        summary
                            .push_str(&format!("[Image: {basename} ({byte_count} bytes, {mime})]"));
                    }
                }
            }
            if summary.is_empty() {
                None
            } else {
                Some((MessageSource::User, summary))
            }
        }
    }
}

#[cfg(test)]
mod r10_tests {
    use super::*;
    use talos_core::message::{ContentPart, Message};

    fn image_part(name: &str, mime: &str, bytes: u64) -> ContentPart {
        ContentPart::Image {
            path: std::path::PathBuf::from(format!("/tmp/{name}")),
            mime: mime.to_string(),
            byte_count: bytes,
            content_digest: talos_core::message::ContentDigest::default(),
        }
    }

    #[test]
    fn plain_user_message_round_trips() {
        let msg = Message::User {
            content: "hello".to_string(),
        };
        let (source, content) = history_message_parts(&msg).expect("must return Some");
        assert_eq!(source, MessageSource::User);
        assert_eq!(content, "hello");
    }

    /// R10 regression: Multimodal messages must NOT be silently dropped
    /// from history. The summary must include the text part and an
    /// [Image: ...] marker per image. The full canonical path must NOT
    /// appear — only the basename.
    #[test]
    fn multimodal_message_produces_safe_summary_instead_of_none() {
        let msg = Message::Multimodal {
            parts: vec![
                ContentPart::Text {
                    text: "describe these".to_string(),
                },
                image_part("a.png", "image/png", 100),
                image_part("b.jpg", "image/jpeg", 200),
            ],
        };
        let (source, content) =
            history_message_parts(&msg).expect("R10: Multimodal must produce a summary, not None");
        assert_eq!(source, MessageSource::User);
        assert!(content.contains("describe these"));
        assert!(content.contains("[Image: a.png (100 bytes, image/png)]"));
        assert!(content.contains("[Image: b.jpg (200 bytes, image/jpeg)]"));
        // Critical privacy invariant: full canonical path must not leak.
        assert!(
            !content.contains("/tmp/"),
            "summary must not expose the full canonical path, got: {content}"
        );
    }

    /// R10 privacy: image-only Multimodal messages (no text) still
    /// render a safe per-image marker.
    #[test]
    fn image_only_multimodal_produces_summary() {
        let msg = Message::Multimodal {
            parts: vec![image_part("shot.png", "image/png", 4096)],
        };
        let (source, content) = history_message_parts(&msg).expect("must produce summary");
        assert_eq!(source, MessageSource::User);
        assert_eq!(content, "[Image: shot.png (4096 bytes, image/png)]");
    }

    /// R10 edge: empty Multimodal parts vector returns None (nothing
    /// to render), preserving the existing skip-empty contract.
    #[test]
    fn empty_multimodal_returns_none() {
        let msg = Message::Multimodal { parts: vec![] };
        assert!(history_message_parts(&msg).is_none());
    }

    /// I154: A read_image tool result renders only the safe summary
    /// (basename, MIME, byte count) — no raw path, data URL, or base64.
    #[test]
    fn read_image_tool_result_renders_safe_summary() {
        let msg = Message::Tool {
            result: talos_core::message::MessageToolResult {
                tool_use_id: "call_1".into(),
                content: "[Image read: `screenshot.png` (1024 bytes, image/png); attached to next provider request]".into(),
                is_error: false,
            },
        };
        let (source, content) = history_message_parts(&msg).expect("tool result must render");
        assert!(
            matches!(source, MessageSource::Tool { .. }),
            "source must be Tool"
        );
        assert!(
            content.contains("screenshot.png"),
            "must contain basename: {content}"
        );
        assert!(
            content.contains("image/png"),
            "must contain MIME: {content}"
        );
        assert!(
            content.contains("1024"),
            "must contain byte count: {content}"
        );
        assert!(
            !content.contains("data:"),
            "must not contain data URL: {content}"
        );
        assert!(
            !content.contains("base64"),
            "must not contain base64: {content}"
        );
    }

    /// I154: A read_image tool result marked as error renders the
    /// error text without leaking the raw input path.
    #[test]
    fn read_image_error_result_does_not_leak_path() {
        let msg = Message::Tool {
            result: talos_core::message::MessageToolResult {
                tool_use_id: "call_2".into(),
                content: "Permission denied: path is outside the workspace and no matching authorization was provided.".into(),
                is_error: true,
            },
        };
        let (_, content) = history_message_parts(&msg).expect("error tool result must render");
        assert!(
            !content.contains("/"),
            "error result must not leak any path component: {content}"
        );
    }

    /// I154: The tool provenance for a read_image result is preserved
    /// as MessageSource::Tool with the tool_use_id. This feeds
    /// scrollback rendering, export, and copy paths.
    #[test]
    fn read_image_tool_result_preserves_tool_provenance() {
        let msg = Message::Tool {
            result: talos_core::message::MessageToolResult {
                tool_use_id: "call_read_img".into(),
                content: "[Image read: `shot.png` (512 bytes, image/png)]".into(),
                is_error: false,
            },
        };
        let (source, _) = history_message_parts(&msg).expect("must render");
        match source {
            MessageSource::Tool { name } => {
                assert_eq!(name, "call_read_img", "tool_use_id must be preserved");
            }
            _ => panic!("source must be MessageSource::Tool"),
        }
    }

    /// I154: The export path uses the same history_message_parts output.
    /// This test verifies the content string produced for a read_image
    /// tool result is safe to write to an export file — no raw path,
    /// no data URL, no base64.
    #[test]
    fn read_image_tool_result_export_content_is_safe() {
        let msg = Message::Tool {
            result: talos_core::message::MessageToolResult {
                tool_use_id: "call_x".into(),
                content: "[Image read: `diagram.png` (4096 bytes, image/png); attached to next provider request]".into(),
                is_error: false,
            },
        };
        let (_, content) = history_message_parts(&msg).expect("must render");
        assert!(content.contains("diagram.png"), "basename present");
        assert!(content.contains("image/png"), "MIME present");
        assert!(content.contains("4096"), "byte count present");
        assert!(!content.contains("data:"), "no data URL");
        assert!(!content.contains("base64"), "no base64");
        assert!(
            !content.contains("/Users/") && !content.contains("/tmp/"),
            "no raw path: {content}"
        );
    }
}

#[cfg(test)]
mod modal_cursor_tests {
    use super::*;
    use ratatui::{buffer::Buffer, layout::Rect};

    fn rendered_row(buffer: &Buffer, width: u16, row: u16) -> String {
        buffer
            .content()
            .iter()
            .skip(usize::from(row) * usize::from(width))
            .take(usize::from(width))
            .flat_map(|cell| cell.symbol().chars())
            .collect()
    }

    #[test]
    fn credential_base_url_cursor_targets_the_rendered_secondary_field_row() {
        let mut menu = crate::panel_state::BottomPanelState::open_credential_input(
            "provider", None, true, None,
        );
        menu.credential_field = crate::state::CredentialField::BaseUrl;
        let component = BottomPanelComponent {
            menu: &menu,
            query: "",
            max_height: u16::MAX,
        };
        let area = Rect::new(0, 0, 40, 4);
        let mut buffer = Buffer::empty(area);
        let mut frame = InlineFrame::new(area, &mut buffer);
        component.render(&mut frame, area);

        assert_eq!(
            credential_cursor_position(&menu).map(|target| target.row),
            Some(3)
        );
        assert!(rendered_row(&buffer, 40, 3).contains("required"));
    }

    #[test]
    fn provider_protocol_cursor_targets_the_rendered_selected_option_row() {
        for (value, selected_row) in [("anthropic-messages", 3), ("openai-responses", 4)] {
            let mut menu = crate::panel_state::BottomPanelState::open_provider_wizard();
            let Some(crate::state::PanelKind::ProviderWizard { step, protocol, .. }) =
                menu.kind.as_mut()
            else {
                panic!("provider wizard panel expected");
            };
            *step = crate::state::WizardStep::Protocol;
            *protocol = value.to_string();
            let component = BottomPanelComponent {
                menu: &menu,
                query: "",
                max_height: u16::MAX,
            };
            let area = Rect::new(0, 0, 40, 5);
            let mut buffer = Buffer::empty(area);
            let mut frame = InlineFrame::new(area, &mut buffer);
            component.render(&mut frame, area);

            assert_eq!(
                provider_wizard_local_cursor_position(&menu).map(|target| target.row),
                Some(selected_row)
            );
            assert!(rendered_row(&buffer, 40, selected_row).contains(&format!("▸ {value}")));
        }
    }
}
