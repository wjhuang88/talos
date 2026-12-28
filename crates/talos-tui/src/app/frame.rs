use super::*;

#[derive(Default)]
pub(super) struct ComposerHeightCache {
    key: Option<(u16, String, usize)>,
    height: u16,
}

impl ComposerHeightCache {
    fn height(&mut self, state: &TuiState, width: u16) -> u16 {
        let cursor = state.cursor_byte_pos();
        if self
            .key
            .as_ref()
            .is_none_or(|(old_width, text, old_cursor)| {
                *old_width != width || text != &state.input_buffer || *old_cursor != cursor
            })
        {
            self.height = crate::scrollback::InputComponent {
                state,
                max_height: crate::scrollback::MAX_COMPOSER_LINES,
            }
            .height_hint(width);
            self.key = Some((width, state.input_buffer.clone(), cursor));
        }
        self.height
    }
}

#[cfg(test)]
mod cache_tests {
    use super::*;

    #[test]
    fn composer_cache_matches_uncached_height_after_edits_moves_and_resize() {
        let mut cache = ComposerHeightCache::default();
        let mut state = TuiState::new();
        for text in [
            "",
            "中文🦀e\u{301}\nnext line",
            "a\nb\nc\nd\ne\nf\ng\nh\ni\nj\nk",
        ] {
            state.input_buffer = text.to_string();
            for cursor in 0..=text.chars().count() {
                state.cursor_pos = cursor;
                for width in [1, 7, 20, 80] {
                    let natural = cache.height(&state, width);
                    for cap in [0, 1, 4, 10] {
                        let expected = crate::scrollback::InputComponent {
                            state: &state,
                            max_height: cap,
                        }
                        .height_hint(width);
                        assert_eq!(natural.min(cap), expected);
                        assert_eq!(cache.height(&state, width).min(cap), expected);
                    }
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct FrameHistoryScrollBounds {
    current_start: usize,
    max_start: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FrameHistoryScrollOutcome {
    Noop,
    Anchored { start: usize },
    FollowTail,
}

impl FrameHistoryScrollBounds {
    fn outcome_for_target(self, target: usize) -> FrameHistoryScrollOutcome {
        if target == self.current_start {
            FrameHistoryScrollOutcome::Noop
        } else if target == self.max_start {
            FrameHistoryScrollOutcome::FollowTail
        } else {
            FrameHistoryScrollOutcome::Anchored { start: target }
        }
    }

    fn scroll_up(self, rows: usize) -> FrameHistoryScrollOutcome {
        self.outcome_for_target(self.current_start.saturating_sub(rows))
    }

    fn scroll_down(self, rows: usize) -> FrameHistoryScrollOutcome {
        let target = self.current_start.saturating_add(rows).min(self.max_start);
        self.outcome_for_target(target)
    }
}

impl Tui {
    pub(super) fn is_startup_mode(&self) -> bool {
        self.transcript.entries().is_empty()
            && !self.first_message_dispatched
            && !self.state.slash_menu.is_open
            && matches!(self.state.approval_state, ApprovalState::Hidden)
    }

    pub(super) fn draw_frame(&mut self) -> io::Result<()> {
        let _draw_metric = crate::render_metrics::measure(crate::render_metrics::Stage::Draw);
        if self.computer.draw(&mut self.terminal)? || self.language.draw(&mut self.terminal)? {
            return Ok(());
        }
        let screen_size = self.terminal.size()?;
        crate::render_metrics::screen_size(screen_size.width, screen_size.height);
        if self
            .history_projection_cache
            .needs_update(&self.transcript, screen_size.width)
        {
            // Input has consumed the previous frame's hit map. Release its shared
            // snapshot before updating the cache so stable prefixes stay in place.
            // Other retained snapshots remain immutable through Arc copy-on-write.
            self.last_history_projection = Default::default();
        }
        let preparation_metric =
            crate::render_metrics::measure(crate::render_metrics::Stage::FramePreparation);
        let view = &mut self.state.slash_menu.approval_view;
        if view.width != screen_size.width {
            view.offset = 0;
            view.reviewed = 0;
            view.width = screen_size.width;
        }
        let state = &self.state;
        let status = &state.status;

        let (preview_padding, spinner_color) = if status.is_processing {
            let (padding, color_idx) =
                crate::scrollback::preview_spinner_padding(self.processing_frame);
            (padding, Some(semantic::PROCESSING_SPINNER[color_idx]))
        } else {
            if !state.compaction_pending {
                self.processing_frame = 0;
            }
            ("   ".to_string(), None)
        };
        let hold_status = self.stream_render.hold_status().cloned();
        let preview_text = preview_text_for_state(
            hold_status.as_ref(),
            status.phase.as_ref(),
            self.state.thinking_preview.as_deref(),
            status.is_processing,
            self.stream_render.preview(),
            self.processing_frame,
        );
        let tool_preview_active = status.is_processing
            && hold_status.is_none()
            && self.state.thinking_preview.is_none()
            && self.stream_render.preview().is_empty()
            && self.tool_activities.has_pending_activity();
        // Pending tool arguments are already rendered by the request/approval surface. Keep
        // them collapsed for the whole pending lifecycle, including model assessment, so the
        // activity preview never flashes a second JSON representation before the panel opens.
        let mut tool_preview = self.tool_activities.component_for_approval(true);
        tool_preview.animation_frame = status.is_processing.then_some(self.processing_frame);
        let preview_text_color = hold_status
            .as_ref()
            .map(|_| crate::scrollback::hold_preview_color(self.processing_frame));
        let thinking_label_frame = self
            .state
            .thinking_preview
            .as_ref()
            .filter(|_| status.is_processing && hold_status.is_none())
            .map(|_| self.processing_frame);
        let mut preview = crate::scrollback::PreviewComponent {
            padding: &preview_padding,
            text: &preview_text,
            spinner_color,
            text_color: preview_text_color,
            thinking_label_frame,
            max_height: crate::scrollback::MAX_ACTIVITY_HEIGHT,
        };
        let tips = crate::scrollback::TipsComponent {
            tip: state.tip.as_ref(),
            compaction_pending: state.compaction_pending,
            processing_frame: self.processing_frame,
            history_scrolled: !matches!(
                self.history_scroll.mode,
                crate::history_projection::HistoryScrollMode::FollowTail
            ),
        };
        let input_pad_top = crate::scrollback::InputPadComponent;
        let input_pad_bot = crate::scrollback::InputPadComponent;
        let query_for_panel = state.panel_query();
        let mut bottom_panel = crate::scrollback::BottomPanelComponent {
            menu: &state.slash_menu,
            query: query_for_panel,
            max_height: u16::MAX,
        };

        let width = screen_size.width;
        let is_startup = self.is_startup_mode();
        let approval_startup = self
            .approval_viewport_snapshot
            .as_ref()
            .is_some_and(|snapshot| snapshot.startup_mode);
        let approval_preserves_follow_tail =
            self.approval_viewport_snapshot
                .as_ref()
                .is_some_and(|snapshot| {
                    matches!(
                        snapshot.history_scroll.mode,
                        crate::history_projection::HistoryScrollMode::FollowTail
                    )
                });
        let natural_startup_flow = is_startup || approval_startup;
        let splash = self.splash_cache.lines(width, self.dashboard_availability);
        let splash_rows = splash.len();
        let startup_spacer_rows: usize = if natural_startup_flow { 1 } else { 0 };
        let follows_tail = matches!(
            self.history_scroll.mode,
            crate::history_projection::HistoryScrollMode::FollowTail
        );
        // A short FollowTail conversation is a single vertical flow: Logo,
        // transcript, then the input frame.  `history_cap` makes AppLayout
        // allocate only that natural history height.  Once it cannot fit, the
        // normal allocation clamps it to the remaining frame and the composer
        // naturally becomes bottom-fixed.  Anchored history deliberately uses
        // the regular viewport so scrolling never moves the input frame.
        let history_cap = if natural_startup_flow {
            Some((splash_rows + startup_spacer_rows) as u16)
        } else if follows_tail || approval_preserves_follow_tail {
            let natural_rows = self
                .history_projection_cache
                .total_rows(&self.transcript, screen_size.width);
            Some(
                splash_rows
                    .saturating_add(natural_rows)
                    .min(u16::MAX as usize) as u16,
            )
        } else {
            None
        };
        let status_comp = crate::scrollback::StatusComponent {
            status,
            width,
            git_summary: self
                .git_snapshot
                .get(&status.workspace_path, Instant::now()),
        };

        let preview_natural = if is_startup {
            0
        } else if tool_preview_active {
            tool_preview.height_hint(width)
        } else {
            self.preview_layout_cache[0]
                .plan(&preview, width)
                .rows
                .len() as u16
        };
        // Tips remain visible during startup for failures and other transient
        // notices. Successful Dashboard availability belongs to the Logo prefix.
        let tips_h = tips.height_hint(width);

        let input_natural = self.composer_height_cache.height(state, width);
        let modal_natural = bottom_panel.height_hint(width);
        let mut fixed_heights = tips_h
            + input_pad_top.height_hint(width)
            + input_pad_bot.height_hint(width)
            + status_comp.height_hint(width);
        let queue_natural = crate::scrollback::QueuePreviewComponent {
            snapshot: state.steering_queue_snapshot.as_ref(),
            followup_count: status.followup_count,
            max_rows: 6,
        }
        .height_hint(width);

        if queue_natural > 0 {
            // Optional padding and tips must not compress the queue to its
            // header before the final layout can reserve a body row.
            let content_floor = modal_natural
                .saturating_add(input_natural)
                .saturating_add(queue_natural.min(2));
            fixed_heights = fixed_heights.min(
                screen_size
                    .height
                    .saturating_sub(content_floor)
                    .max(status_comp.height_hint(width)),
            );
        }

        let content_budget = screen_size.height.saturating_sub(fixed_heights);
        let compressed = crate::scrollback::compress_layout(
            content_budget,
            modal_natural,
            input_natural,
            preview_natural,
            queue_natural,
        );
        bottom_panel.max_height = compressed.panel_max_height;
        preview.max_height = compressed.preview_max_height;
        tool_preview.max_height = compressed.preview_max_height;
        self.approval_preview_fully_visible = crate::scrollback::approval_scope_reviewed(
            &state.slash_menu,
            width,
            compressed.panel_max_height,
        );

        let input = crate::scrollback::InputComponent {
            state,
            max_height: compressed.input_max_height,
        };
        let queue = crate::scrollback::QueuePreviewComponent {
            snapshot: state.steering_queue_snapshot.as_ref(),
            followup_count: status.followup_count,
            max_rows: compressed.queue_max_rows,
        };

        let actual_input_h = input_natural.min(compressed.input_max_height);
        let queue_h = queue.height_hint(width);
        let panel_h = bottom_panel.height_hint(width);
        // Use the exact compressed plan for both geometry and painting. Replanning
        // here and again inside render repeats wrapping on every animation frame.
        let preview_plan = if tool_preview_active {
            tool_preview.plan(width)
        } else {
            self.preview_layout_cache[1].plan(&preview, width)
        };
        let preview_h = preview_plan.rows.len().min(u16::MAX as usize) as u16;
        // `bottom_panel_placement` adds its third argument itself, so this base
        // deliberately excludes the panel height. Preview is also excluded so
        // token-by-token growth cannot flip an open panel between placements.
        let base_height = fixed_heights + actual_input_h + queue_h;
        let menu_placement = crate::scrollback::bottom_panel_placement(
            screen_size.height,
            base_height,
            modal_natural,
        );

        let app_layout = self.layout_cache.layout(
            screen_size,
            ComponentMetrics {
                preview: preview_h,
                separate_preview: follows_tail
                    && self.transcript.entries().last().is_some_and(|entry| {
                        matches!(&entry.block, TranscriptBlock::StyledLine(line)
                            if line.bg.is_some()
                                && line.bg == crate::scrollback::stream_bg_for(Some(&talos_conversation::MessageSource::User)))
                    }),
                queue: queue_h,
                tips: tips_h,
                panel_required: if state.slash_menu.is_credential_input()
                    || state.slash_menu.is_provider_wizard()
                    || !matches!(state.approval_state, ApprovalState::Hidden)
                {
                    panel_h.min(4)
                } else {
                    0
                },
                panel_preferred: panel_h,
                composer: actual_input_h,
                history_cap,
            },
            menu_placement,
        );
        drop(preparation_metric);
        let history_height = app_layout.history.map_or(0, |rect| rect.height);
        self.last_history_viewport_height = history_height;
        self.last_history_area = app_layout.history;
        let history = self.history_projection_cache.project(
            &self.transcript,
            screen_size.width,
            history_height,
            &self.history_scroll,
        );
        if !follows_tail
            && splash_rows.saturating_add(history.total_rows) <= usize::from(history_height)
        {
            self.history_prefix_start = None;
            self.history_scroll.jump_to_end();
            // FollowTail restores the natural history cap. Replan this frame once so resize/reflow
            // cannot leave the composer in the stale anchored layout until another render tick.
            return self.draw_frame();
        }
        self.last_history_projection = history.clone();
        if let (Some(area), Some(selection)) = (app_layout.history, self.selection.as_mut())
            && selection.dragging
            && selection.history_anchor.is_some()
            && selection.edge != 0
        {
            let row = if selection.edge < 0 {
                history.visible_start
            } else {
                history
                    .visible_start
                    .saturating_add(history.rows.len().saturating_sub(1))
            };
            if let Some(point) =
                history.selection_point(row, selection.focus.0.saturating_sub(area.x))
            {
                selection.history_focus = Some(point);
            }
        }
        if let Some(prefix_start) = self.history_prefix_start.as_mut() {
            *prefix_start = (*prefix_start).min(splash_rows.saturating_sub(1));
        }
        let follow_tail = follows_tail;
        let natural_start = if history.total_rows == 0 {
            0
        } else if follow_tail {
            splash_rows
                .saturating_add(history.total_rows)
                .saturating_sub(usize::from(history_height))
        } else {
            splash_rows.saturating_add(history.visible_start)
        };
        let frame_history_start = self.history_prefix_start.unwrap_or(natural_start);
        self.last_frame_history_start = frame_history_start;
        self.last_splash_row_count = splash_rows;
        self.last_history_prefix_row_count = splash_rows.saturating_add(startup_spacer_rows);
        let selection = self.selection.and_then(|selection| {
            let live_focus = if selection.dragging {
                self.history_selection_point_at_screen(selection.focus.0, selection.focus.1)
            } else {
                None
            };
            match (
                selection.history_anchor,
                live_focus.or(selection.history_focus),
                app_layout.history,
            ) {
                (Some(start), Some(end), Some(area)) => history.visible_selection(
                    start,
                    end,
                    frame_history_start,
                    self.last_history_prefix_row_count,
                    area,
                ),
                _ => Some(selection.points()),
            }
        });

        let cursor = if state.slash_menu.is_approval() {
            None
        } else if state.slash_menu.is_credential_input() || state.slash_menu.is_provider_wizard() {
            let local = if state.slash_menu.is_credential_input() {
                crate::scrollback::credential_cursor_position(&state.slash_menu)
            } else {
                crate::scrollback::provider_wizard_local_cursor_position(&state.slash_menu)
            };
            app_layout.panel.zip(local).and_then(|(panel, local)| {
                (local.row < panel.height)
                    .then(|| {
                        crate::inline_terminal::cursor_position_in_rect(panel, local.col, local.row)
                    })
                    .flatten()
            })
        } else {
            app_layout.composer.and_then(|rect| {
                let byte_pos = state.cursor_byte_pos();
                let content_w = crate::scrollback::composer_content_width(screen_size.width);
                let (row, col) = crate::scrollback::cursor_line_col_with_width(
                    &state.input_buffer[..byte_pos],
                    content_w,
                );
                let offset = crate::scrollback::composer_scroll_offset(
                    &state.input_buffer[..byte_pos],
                    &state.input_buffer,
                    content_w,
                    rect.height,
                );
                crate::inline_terminal::cursor_position_in_rect(
                    rect,
                    crate::scrollback::COMPOSER_LEFT_PAD + col,
                    row.saturating_sub(offset),
                )
            })
        };

        // Schedule only animation that survived layout compression. Completed tool
        // titles have no animated prefix, even while the overall turn is active.
        self.visible_processing_animation = status.is_processing
            && app_layout.preview.is_some_and(|area| {
                area.width > 0
                    && preview_plan
                        .rows
                        .iter()
                        .take(usize::from(area.height))
                        .any(|row| !tool_preview_active || !row.prefix.trim().is_empty())
            })
            || (state.compaction_pending
                && state.tip.is_none()
                && app_layout
                    .tips
                    .is_some_and(|area| area.width > 1 && area.height > 0));
        self.terminal
            .draw_with_cursor(screen_size, cursor, |frame| {
                if let Some(area) = app_layout.history {
                    let history_text = frame_history_lines(
                        &history,
                        &splash,
                        frame_history_start,
                        startup_spacer_rows,
                    );
                    frame.render_widget(Paragraph::new(history_text), area);
                }
                if let Some(area) = app_layout.preview {
                    if tool_preview_active {
                        tool_preview.render_plan(frame, area, preview_plan);
                    } else {
                        preview.render_plan(frame, area, preview_plan);
                    }
                }
                if let Some(area) = app_layout.queue {
                    queue.render(frame, area);
                }
                if let Some(area) = app_layout.tips {
                    tips.render(frame, area);
                }
                if let Some(area) = app_layout.panel {
                    bottom_panel.render(frame, area);
                }
                if let Some(area) = app_layout.composer_top_pad {
                    input_pad_top.render(frame, area);
                }
                if let Some(area) = app_layout.composer {
                    input.render(frame, area);
                }
                if let Some(area) = app_layout.composer_bottom_pad {
                    input_pad_bot.render(frame, area);
                }
                if let Some(area) = app_layout.status {
                    if let Some(activity) = self.computer.activity() {
                        frame.render_widget(
                            Paragraph::new(activity).style(
                                ratatui::style::Style::default().fg(ratatui::style::Color::Cyan),
                            ),
                            area,
                        );
                    } else {
                        status_comp.render(frame, area);
                    }
                }
                if let Some((start, end)) = selection {
                    frame.highlight_selection(start, end);
                }
            })?;

        if let Some(area) = app_layout.panel {
            crate::scrollback::record_approval_page(
                &mut self.state.slash_menu,
                area.width,
                area.height,
            );
            if self.state.slash_menu.is_approval() {
                self.approval_preview_fully_visible = crate::scrollback::approval_scope_reviewed(
                    &self.state.slash_menu,
                    area.width,
                    area.height,
                );
            }
        }

        Ok(())
    }

    pub(super) fn anchor_frame_history_start(&mut self, frame_start: usize) {
        if frame_start < self.last_splash_row_count {
            self.history_prefix_start = Some(frame_start);
            if let Some(anchor) = self.last_history_projection.first_anchor() {
                self.history_scroll.anchor(anchor, 0);
            } else {
                self.history_scroll.jump_to_end();
            }
            return;
        }

        self.history_prefix_start = None;
        let transcript_index = frame_start.saturating_sub(self.last_splash_row_count);
        if let Some(anchor) = self.last_history_projection.anchor_at(transcript_index) {
            self.history_scroll.anchor(anchor, 0);
        }
    }

    fn frame_history_scroll_bounds(&self, height: u16) -> FrameHistoryScrollBounds {
        let total_rows = self
            .last_splash_row_count
            .saturating_add(self.last_history_projection.total_rows);
        let max_start = total_rows.saturating_sub(usize::from(height));
        FrameHistoryScrollBounds {
            current_start: self.last_frame_history_start.min(max_start),
            max_start,
        }
    }

    pub(super) fn scroll_frame_history_up(&mut self, rows: usize) {
        let bounds = self.frame_history_scroll_bounds(self.last_history_viewport_height);
        self.apply_frame_history_scroll(bounds.scroll_up(rows));
    }

    pub(super) fn scroll_frame_history_down(&mut self, rows: usize, height: u16) {
        let bounds = self.frame_history_scroll_bounds(height);
        self.apply_frame_history_scroll(bounds.scroll_down(rows));
    }

    fn apply_frame_history_scroll(&mut self, outcome: FrameHistoryScrollOutcome) {
        match outcome {
            FrameHistoryScrollOutcome::Noop => {}
            FrameHistoryScrollOutcome::Anchored { start } => {
                self.anchor_frame_history_start(start);
            }
            FrameHistoryScrollOutcome::FollowTail => {
                self.history_prefix_start = None;
                self.history_scroll.jump_to_end();
            }
        }
    }
}
