//! TUI state machine — pure UI state only.
//!
//! Business logic (messages, streaming, queues) lives in `talos-conversation`.
//! This module owns only input handling, approval overlay, and display state.

use std::ops::Range;
use std::time::{Duration, Instant};
use unicode_segmentation::UnicodeSegmentation;

use talos_conversation::{
    CommandExecutionMode, CredentialResponseData, ImagePlacement, ModelPickerData,
    SessionPickerItem, StatusSnapshot, TipKind, UserInput,
};
use talos_core::ApprovalChoice;

pub(crate) use crate::panel_state::{
    BottomPanelState, CredentialField, PanelAcceptMode, PanelAction, PanelItemAction, PanelKind,
    SLASH_MENU_MAX_VISIBLE, WizardStep,
};

pub(crate) const DOUBLE_CTRL_C_WINDOW: Duration = Duration::from_secs(2);

// All labels occupy the same number of ASCII bytes. Renumbering or
// acknowledging a slot must not move any other slot or the cursor.
const CHECKING: &str = "[Checking]";
const WAIT_FOR_IMAGES: &str = "Waiting for image validation. Press Enter when ready.";
const _: () = assert!(talos_core::submission::MAX_SUBMISSION_IMAGE_COUNT < 10);

#[derive(Debug)]
struct ImageSlot {
    id: u64,
    start: usize,
    ready: bool,
}

impl ImageSlot {
    fn range(&self) -> Range<usize> {
        self.start..self.start + CHECKING.len()
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub enum ApprovalState {
    #[default]
    Hidden,
    Visible {
        tool_name: String,
        arguments: String,
        selected: ApprovalChoice,
    },
}

#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) enum CtrlCState {
    #[default]
    Idle,
    Waiting(Instant),
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Tip {
    pub kind: TipKind,
    pub text: String,
    pub ttl: Duration,
    pub created_at: Instant,
}

#[derive(Debug, Default)]
pub(crate) struct TuiState {
    pub input_buffer: String,
    pub cursor_pos: usize,
    images: Vec<ImageSlot>,
    last_image_id: u64,
    pub(crate) retired_images: Vec<u64>,
    pub ctrl_c_state: CtrlCState,
    pub should_exit: bool,
    pub approval_state: ApprovalState,
    pub pending_approval_response: Option<tokio::sync::oneshot::Sender<ApprovalChoice>>,
    pub tip: Option<Tip>,
    pub status: StatusSnapshot,
    pub compaction_pending: bool,
    pub thinking_preview: Option<String>,
    pub steering_queue_snapshot: Option<talos_conversation::SteeringQueueSnapshot>,
    pub slash_menu: BottomPanelState,
    /// In-memory submitted-input history (TUI-030). Index 0 = oldest.
    pub input_history: Vec<String>,
    /// `None` = editing the live draft; `Some(i)` = browsing `input_history[i]`.
    pub history_cursor: Option<usize>,
    /// Saved draft text when the user navigates into history. Restored on Down
    /// past the newest entry.
    pub draft_input: String,
}

impl TuiState {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) fn input_append_char(&mut self, ch: char) {
        self.input_append_str(ch.encode_utf8(&mut [0; 4]));
    }

    pub(crate) fn input_append_str(&mut self, text: &str) {
        let pos = self.cursor_byte_pos();
        for image in &mut self.images {
            if image.start >= pos {
                image.start += text.len();
            }
        }
        self.input_buffer.insert_str(pos, text);
        self.cursor_pos += text.chars().count();
    }

    pub(crate) fn input_paste(&mut self, text: &str) {
        self.ctrl_c_state = CtrlCState::Idle;
        if !matches!(self.approval_state, ApprovalState::Hidden) {
            return;
        }
        if self.slash_menu.is_credential_input() {
            self.credential_append_str(text);
        } else if self.slash_menu.is_provider_wizard() {
            for ch in text.chars() {
                self.wizard_append_char(ch);
            }
        } else if self.slash_menu.is_open {
            self.input_append_str(text);
            self.refresh_slash_menu_after_input();
        } else {
            self.input_append_str(text);
        }
    }

    pub(crate) fn has_images(&self) -> bool {
        !self.images.is_empty()
    }

    pub(crate) fn image_error(&mut self, text: &str) {
        self.tip = Some(Tip {
            kind: TipKind::Error,
            text: text.to_owned(),
            ttl: crate::app::tip_ttl(&TipKind::Error),
            created_at: Instant::now(),
        });
    }

    pub(crate) fn image_ranges(&self) -> impl Iterator<Item = Range<usize>> + '_ {
        self.images.iter().map(ImageSlot::range)
    }

    pub(crate) fn begin_image(&mut self) -> Option<u64> {
        if self.images.len() >= talos_core::submission::MAX_SUBMISSION_IMAGE_COUNT {
            return None;
        }
        let id = self.last_image_id.checked_add(1)?;
        self.last_image_id = id;
        let start = self.cursor_byte_pos();
        self.input_append_str(CHECKING);
        let index = self.images.partition_point(|image| image.start < start);
        self.images.insert(
            index,
            ImageSlot {
                id,
                start,
                ready: false,
            },
        );
        self.history_cursor = None;
        self.draft_input.clear();
        Some(id)
    }

    pub(crate) fn finish_image(&mut self, id: u64, attached: bool) {
        let Some(index) = self.images.iter().position(|image| image.id == id) else {
            return; // The user removed the slot while validation was pending.
        };
        if attached {
            self.images[index].ready = true;
            self.renumber_images();
        } else {
            let range = self.images.remove(index).range();
            self.erase(range);
        }
    }

    fn renumber_images(&mut self) {
        if self
            .tip
            .as_ref()
            .is_some_and(|tip| tip.text == WAIT_FOR_IMAGES)
            && self.images.iter().all(|slot| slot.ready)
        {
            self.tip = None;
        }
        for (i, slot) in self.images.iter().filter(|slot| slot.ready).enumerate() {
            self.input_buffer
                .replace_range(slot.range(), &format!("[Image #{}]", i + 1));
        }
    }

    pub(crate) fn restore_image_draft(
        &mut self,
        mut text: String,
        images: &[ImagePlacement],
    ) -> bool {
        if !self.input_buffer.is_empty()
            || self.slash_menu.is_open
            || !matches!(self.approval_state, ApprovalState::Hidden)
            || images.len() > talos_core::submission::MAX_SUBMISSION_IMAGE_COUNT
            || images.iter().enumerate().any(|(i, image)| {
                image.id > self.last_image_id
                    || !text.is_char_boundary(image.offset)
                    || images[..i]
                        .iter()
                        .any(|other| other.id == image.id || other.offset > image.offset)
            })
        {
            return false;
        }
        for (i, image) in images.iter().enumerate() {
            let start = image.offset + i * CHECKING.len();
            text.insert_str(start, CHECKING);
            self.images.push(ImageSlot {
                id: image.id,
                start,
                ready: true,
            });
        }
        self.cursor_pos = text.chars().count();
        self.input_buffer = text;
        self.renumber_images();
        true
    }

    pub(crate) fn plain_input(&self) -> String {
        let mut text = self.input_buffer.clone();
        for slot in self.images.iter().rev() {
            text.replace_range(slot.range(), "");
        }
        text
    }

    pub(crate) fn submission(&self) -> Result<UserInput, &'static str> {
        if !self.has_images() {
            return Ok(UserInput::Message(self.input_buffer.clone()));
        }
        if self.images.iter().any(|slot| !slot.ready) {
            return Err(WAIT_FOR_IMAGES);
        }
        let text = self.plain_input();
        if text.len() > talos_core::submission::MAX_SUBMISSION_ITEM_BYTES {
            return Err("Message exceeds the text limit. Shorten it and retry.");
        }
        let images = self
            .images
            .iter()
            .enumerate()
            .map(|(i, slot)| ImagePlacement {
                id: slot.id,
                offset: slot.start - i * CHECKING.len(),
            })
            .collect();
        Ok(UserInput::SubmitImages { text, images })
    }

    // Treat each synthetic label as one unit and segment the text between
    // them independently. Combining marks must never consume a bracket.
    fn edit_unit(&self, byte: usize) -> Range<usize> {
        let mut start = 0;
        let mut end = self.input_buffer.len();
        for range in self.image_ranges() {
            if byte < range.start {
                end = range.start;
                break;
            }
            if byte < range.end {
                return range;
            }
            start = range.end;
        }
        self.input_buffer[start..end]
            .grapheme_indices(true)
            .find(|(i, cluster)| start + i + cluster.len() > byte)
            .map_or(end..end, |(i, cluster)| {
                start + i..start + i + cluster.len()
            })
    }

    fn set_cursor_byte(&mut self, byte: usize) {
        self.cursor_pos = self.input_buffer[..byte].chars().count();
    }

    fn erase(&mut self, range: Range<usize>) {
        let cursor = self.cursor_byte_pos();
        if let Some(i) = self
            .images
            .iter()
            .position(|image| image.start == range.start)
        {
            self.retired_images.push(self.images.remove(i).id);
        }
        self.input_buffer.replace_range(range.clone(), "");
        for image in &mut self.images {
            if image.start >= range.end {
                image.start -= range.len();
            }
        }
        self.renumber_images();
        // A deletion may join graphemes. A rejected pending slot may also
        // be far from the current cursor.
        let new_cursor = cursor - cursor.saturating_sub(range.start).min(range.len());
        self.set_cursor_byte(self.edit_unit(new_cursor).start);
    }

    pub(crate) fn input_backspace(&mut self) {
        if let Some(byte) = self.cursor_byte_pos().checked_sub(1) {
            self.erase(self.edit_unit(byte));
        }
    }

    pub(crate) fn input_delete(&mut self) {
        let byte = self.cursor_byte_pos();
        if byte < self.input_buffer.len() {
            self.erase(self.edit_unit(byte));
        }
    }

    pub(crate) fn input_cursor_left(&mut self) {
        if let Some(byte) = self.cursor_byte_pos().checked_sub(1) {
            self.set_cursor_byte(self.edit_unit(byte).start);
        }
    }

    pub(crate) fn input_cursor_right(&mut self) {
        self.set_cursor_byte(self.edit_unit(self.cursor_byte_pos()).end);
    }

    pub(crate) fn input_cursor_to_line_start(&mut self) {
        let chars: Vec<char> = self.input_buffer.chars().collect();
        let mut pos = self.cursor_pos;
        while pos > 0 && chars[pos - 1] != '\n' {
            pos -= 1;
        }
        self.cursor_pos = pos;
    }

    pub(crate) fn input_cursor_to_line_end(&mut self) {
        let total = self.input_buffer.chars().count();
        let chars: Vec<char> = self.input_buffer.chars().collect();
        let mut pos = self.cursor_pos;
        while pos < total && chars[pos] != '\n' {
            pos += 1;
        }
        self.cursor_pos = pos;
    }

    pub(crate) fn input_clear(&mut self) {
        self.retired_images
            .extend(self.images.drain(..).map(|slot| slot.id));
        self.input_buffer.clear();
        self.cursor_pos = 0;
    }

    pub(crate) fn input_insert_command(&mut self, command: &str) {
        self.input_clear();
        self.input_append_str(command);
    }

    pub(crate) fn open_slash_menu(&mut self, registry: &talos_conversation::CommandRegistry) {
        self.input_append_char('/');
        self.slash_menu = BottomPanelState::open_slash(registry);
    }

    pub(crate) fn open_session_picker(&mut self, sessions: &[SessionPickerItem]) {
        self.slash_menu = BottomPanelState::open_session_picker(sessions);
    }

    pub(crate) fn open_model_picker(&mut self, data: &ModelPickerData) {
        self.slash_menu = BottomPanelState::open_model_picker(data);
    }

    pub(crate) fn open_connect_picker(&mut self, data: &talos_conversation::ConnectPickerData) {
        self.slash_menu = BottomPanelState::open_connect_picker(data);
    }

    pub(crate) fn open_credential_input(
        &mut self,
        provider: &str,
        model_id: Option<&str>,
        connect_mode: bool,
        default_base_url: Option<String>,
    ) {
        self.slash_menu = BottomPanelState::open_credential_input(
            provider,
            model_id,
            connect_mode,
            default_base_url,
        );
    }

    pub(crate) fn credential_append_char(&mut self, ch: char) {
        if self.slash_menu.is_credential_input() {
            match self.slash_menu.credential_field {
                CredentialField::ApiKey => self.slash_menu.credential_buffer.push(ch),
                CredentialField::BaseUrl => self.slash_menu.base_url_buffer.push(ch),
            }
        }
    }

    pub(crate) fn credential_append_str(&mut self, text: &str) {
        if self.slash_menu.is_credential_input() {
            match self.slash_menu.credential_field {
                CredentialField::ApiKey => self.slash_menu.credential_buffer.push_str(text),
                CredentialField::BaseUrl => self.slash_menu.base_url_buffer.push_str(text),
            }
        }
    }

    pub(crate) fn credential_backspace(&mut self) {
        if self.slash_menu.is_credential_input() {
            match self.slash_menu.credential_field {
                CredentialField::ApiKey => {
                    pop_grapheme(&mut self.slash_menu.credential_buffer);
                }
                CredentialField::BaseUrl => {
                    pop_grapheme(&mut self.slash_menu.base_url_buffer);
                }
            }
        }
    }

    /// Submits the currently focused credential field.
    ///
    /// In `connect_mode`, standard providers with a default endpoint submit
    /// after the API key. Providers without a default endpoint advance to the
    /// base URL field and require a URL before returning the response.
    /// Non-connect mode preserves the original single-field behavior.
    pub(crate) fn credential_submit(&mut self) -> Option<CredentialResponseData> {
        if !self.slash_menu.is_credential_input() {
            return None;
        }
        let (provider, model_id, connect_mode, default_base_url) = match &self.slash_menu.kind {
            Some(PanelKind::CredentialInput {
                provider,
                model_id,
                connect_mode,
                default_base_url,
            }) => (
                provider.clone(),
                model_id.clone(),
                *connect_mode,
                default_base_url.clone(),
            ),
            _ => return None,
        };

        let key = self.slash_menu.credential_buffer.trim().to_string();
        if key.is_empty() {
            self.slash_menu.close();
            return None;
        }

        if connect_mode && self.slash_menu.credential_field == CredentialField::ApiKey {
            if default_base_url.is_some() {
                self.slash_menu.close();
                return Some(CredentialResponseData {
                    provider,
                    api_key: key,
                    model_id,
                    connect_mode,
                    base_url: default_base_url,
                });
            }
            self.slash_menu.credential_field = CredentialField::BaseUrl;
            return None;
        }

        let key = std::mem::take(&mut self.slash_menu.credential_buffer)
            .trim()
            .to_string();
        let typed_base_url = std::mem::take(&mut self.slash_menu.base_url_buffer)
            .trim()
            .to_string();
        if connect_mode && default_base_url.is_none() && typed_base_url.is_empty() {
            self.slash_menu.credential_buffer = key;
            return None;
        }
        let base_url = if typed_base_url.is_empty() {
            default_base_url
        } else {
            Some(typed_base_url)
        };
        self.slash_menu.close();
        Some(CredentialResponseData {
            provider,
            api_key: key,
            model_id,
            connect_mode,
            base_url,
        })
    }

    pub(crate) fn credential_cancel(&mut self) {
        self.slash_menu.credential_buffer.clear();
        self.slash_menu.base_url_buffer.clear();
        self.slash_menu.close();
    }

    pub(crate) fn wizard_append_char(&mut self, ch: char) {
        let Some(PanelKind::ProviderWizard {
            step,
            name,
            base_url,
            api_key,
            ..
        }) = &mut self.slash_menu.kind
        else {
            return;
        };
        match *step {
            WizardStep::Name => name.push(ch),
            WizardStep::BaseUrl => base_url.push(ch),
            WizardStep::ApiKey => api_key.push(ch),
            _ => {}
        }
    }

    pub(crate) fn wizard_backspace(&mut self) {
        let Some(PanelKind::ProviderWizard {
            step,
            name,
            base_url,
            api_key,
            ..
        }) = &mut self.slash_menu.kind
        else {
            return;
        };
        match *step {
            WizardStep::Name => pop_grapheme(name),
            WizardStep::BaseUrl => pop_grapheme(base_url),
            WizardStep::ApiKey => pop_grapheme(api_key),
            _ => {}
        };
    }

    pub(crate) fn wizard_cycle_protocol(&mut self, reverse: bool) {
        let Some(PanelKind::ProviderWizard { step, protocol, .. }) = &mut self.slash_menu.kind
        else {
            return;
        };
        if *step == WizardStep::Protocol {
            *protocol = match (protocol.as_str(), reverse) {
                ("openai-chat", false) | ("openai-responses", true) => "anthropic-messages",
                ("anthropic-messages", false) | ("openai-chat", true) => "openai-responses",
                _ => "openai-chat",
            }
            .to_string();
        }
    }

    pub(crate) fn wizard_advance(&mut self) -> Option<PanelAction> {
        let Some(PanelKind::ProviderWizard {
            step,
            name,
            protocol,
            base_url,
            api_key,
            ..
        }) = &mut self.slash_menu.kind
        else {
            return None;
        };
        match *step {
            WizardStep::Name => {
                if name.trim().is_empty() {
                    return None;
                }
                *step = WizardStep::Protocol;
                if protocol.is_empty() {
                    *protocol = "openai-chat".to_string();
                }
                None
            }
            WizardStep::Protocol => {
                if protocol.is_empty() {
                    *protocol = "openai-chat".to_string();
                }
                *step = WizardStep::BaseUrl;
                None
            }
            WizardStep::BaseUrl => {
                if base_url.trim().is_empty() {
                    return None;
                }
                *step = WizardStep::ApiKey;
                None
            }
            WizardStep::ApiKey => {
                if api_key.trim().is_empty() {
                    return None;
                }
                *step = WizardStep::Confirm;
                None
            }
            WizardStep::Confirm => {
                let action = PanelAction::RegisterCustomProvider {
                    name: name.clone(),
                    protocol: protocol.clone(),
                    base_url: base_url.clone(),
                    api_key: api_key.clone(),
                };
                self.slash_menu.close();
                Some(action)
            }
        }
    }

    pub(crate) fn wizard_cancel(&mut self) {
        self.slash_menu.close();
    }

    pub(crate) fn slash_query(&self) -> &str {
        self.input_buffer.strip_prefix('/').unwrap_or_default()
    }

    /// Returns the active search query for the currently open panel.
    ///
    /// `SlashCommand` strips the leading `/` (matching `slash_query`).
    /// Picker kinds use the raw composer text as the "type to filter" query
    /// since pickers have no `/` prefix convention.
    pub(crate) fn panel_query(&self) -> &str {
        if self.slash_menu.is_slash() {
            self.slash_query()
        } else if self.slash_menu.is_picker() {
            self.input_buffer.as_str()
        } else {
            ""
        }
    }

    pub(crate) fn append_slash_query_char(&mut self, ch: char) {
        self.input_append_char(ch);
        self.refresh_slash_menu_after_input();
    }

    /// Completes command names only. Once arguments begin, preserve the composer
    /// verbatim for normal submission instead of filtering by the entire command.
    pub(crate) fn refresh_slash_menu_after_input(&mut self) {
        if self.slash_menu.is_slash() && !self.input_buffer.starts_with('/') {
            self.slash_menu.close();
            return;
        }
        if self.slash_menu.is_slash() && self.input_buffer.contains(char::is_whitespace) {
            self.slash_menu.close();
            return;
        }
        let query = self.panel_query().to_string();
        self.slash_menu.reset_selection_for_query(&query);
    }

    pub(crate) fn backspace_slash_query(&mut self) {
        self.input_backspace();
        if self.slash_menu.is_slash() && !self.input_buffer.starts_with('/') {
            self.slash_menu.close();
            return;
        }
        let query = self.panel_query().to_string();
        self.slash_menu.reset_selection_for_query(&query);
    }

    pub(crate) fn accept_selected_panel_item(&mut self) -> PanelAction {
        self.accept_selected_panel_item_with_mode(PanelAcceptMode::Enter)
    }

    pub(crate) fn complete_selected_panel_item(&mut self) -> PanelAction {
        self.accept_selected_panel_item_with_mode(PanelAcceptMode::Complete)
    }

    fn accept_selected_panel_item_with_mode(&mut self, mode: PanelAcceptMode) -> PanelAction {
        // A no-match query resets selection to zero. Never execute that hidden
        // fallback (or any stale selection outside the currently visible items).
        if !self
            .slash_menu
            .filtered_indices(self.panel_query())
            .contains(&self.slash_menu.selected_index)
        {
            return PanelAction::None;
        }
        let action = match self.slash_menu.items.get(self.slash_menu.selected_index) {
            Some(item) => item.action.clone(),
            None => return PanelAction::None,
        };

        match action {
            PanelItemAction::Header => PanelAction::None,
            PanelItemAction::SlashCommand {
                command,
                arg_hint,
                execution_mode,
            } => {
                if mode == PanelAcceptMode::Enter
                    && execution_mode == CommandExecutionMode::DirectExecution
                {
                    self.input_clear();
                    self.slash_menu.close();
                    return PanelAction::SendMessage(command);
                }
                let inserted = if arg_hint.is_some() {
                    format!("{command} ")
                } else {
                    command
                };
                self.input_insert_command(&inserted);
                self.slash_menu.close();
                PanelAction::None
            }
            PanelItemAction::Select { command, value } => {
                self.slash_menu.close();
                PanelAction::SendMessage(format!("{command} {value}"))
            }
            PanelItemAction::ProviderSetup { provider } => {
                self.slash_menu.close();
                PanelAction::ProviderSetup(provider)
            }
            PanelItemAction::ConnectSelect { provider } => {
                self.slash_menu.close();
                PanelAction::ConnectSelect { provider }
            }
            PanelItemAction::OpenWizard => {
                self.slash_menu = crate::panel_state::BottomPanelState::open_provider_wizard();
                PanelAction::None
            }
            PanelItemAction::OpenModelList { provider } => {
                if let Some(data) = self.slash_menu.model_picker_data.clone() {
                    self.slash_menu =
                        crate::panel_state::BottomPanelState::open_model_list(&provider, &data);
                }
                PanelAction::None
            }
            PanelItemAction::OpenVariantPicker {
                provider,
                model_id,
                variants,
            } => {
                let data = self.slash_menu.model_picker_data.clone();
                self.slash_menu = crate::panel_state::BottomPanelState::open_variant_picker(
                    provider, model_id, variants, data,
                );
                PanelAction::None
            }
            PanelItemAction::SwitchModel {
                provider,
                model_id,
                variant,
                ..
            } => {
                self.slash_menu.close();
                PanelAction::SwitchModel {
                    provider,
                    model_id,
                    variant,
                }
            }
        }
    }

    pub(crate) fn activate_approval(&mut self, tool_name: &str, arguments: &str) {
        self.slash_menu.close();
        self.approval_state = ApprovalState::Visible {
            tool_name: tool_name.to_string(),
            arguments: arguments.to_string(),
            selected: ApprovalChoice::ApproveOnce,
        };
    }

    pub(crate) fn input_submit(&mut self) -> String {
        // Recall preserves text without recreating attachments.
        let content = self.plain_input();
        self.images.clear(); // the submitted item owns these identities now
        if !content.is_empty() {
            self.record_history(&content);
        }
        self.input_clear();
        self.history_cursor = None;
        self.draft_input.clear();
        content
    }

    /// Record a submitted input, deduplicating consecutive duplicates (TUI-030).
    pub(crate) fn record_history(&mut self, input: &str) {
        if self.input_history.last().is_some_and(|last| last == input) {
            return;
        }
        self.input_history.push(input.to_string());
    }

    /// Navigate to the previous (older) history entry (TUI-030).
    pub(crate) fn history_prev(&mut self) {
        if self.has_images() || self.input_history.is_empty() {
            return;
        }
        match self.history_cursor {
            None => {
                self.draft_input = self.input_buffer.clone();
                self.history_cursor = Some(self.input_history.len() - 1);
            }
            Some(0) => return,
            Some(i) => self.history_cursor = Some(i - 1),
        }
        self.load_history_entry();
    }

    /// Navigate to the next (newer) entry or restore the draft (TUI-030).
    pub(crate) fn history_next(&mut self) {
        if self.has_images() {
            return;
        }
        match self.history_cursor {
            None => {}
            Some(i) => {
                if i + 1 >= self.input_history.len() {
                    self.history_cursor = None;
                    self.input_buffer = self.draft_input.clone();
                    self.draft_input.clear();
                    self.cursor_pos = self.input_buffer.chars().count();
                } else {
                    self.history_cursor = Some(i + 1);
                    self.load_history_entry();
                }
            }
        }
    }

    fn load_history_entry(&mut self) {
        if let Some(i) = self.history_cursor {
            self.input_buffer = self.input_history[i].clone();
            self.cursor_pos = self.input_buffer.chars().count();
        }
    }

    pub(crate) fn cursor_byte_pos(&self) -> usize {
        self.input_buffer
            .char_indices()
            .nth(self.cursor_pos)
            .map(|(i, _)| i)
            .unwrap_or(self.input_buffer.len())
    }

    pub(crate) fn handle_ctrl_c(&mut self) -> bool {
        let now = Instant::now();
        match &self.ctrl_c_state {
            CtrlCState::Idle => {
                let text = "Press Ctrl+C again within 2 seconds to exit.".to_string();
                self.tip = Some(Tip {
                    kind: TipKind::ExitHint,
                    text,
                    ttl: Duration::from_secs(2),
                    created_at: now,
                });
                self.ctrl_c_state = CtrlCState::Waiting(now);
                false
            }
            CtrlCState::Waiting(pressed_at) => {
                if now.duration_since(*pressed_at) < DOUBLE_CTRL_C_WINDOW {
                    self.should_exit = true;
                    true
                } else {
                    self.tip = Some(Tip {
                        kind: TipKind::ExitHint,
                        text: "Press Ctrl+C again within 2 seconds to exit.".to_string(),
                        ttl: Duration::from_secs(2),
                        created_at: now,
                    });
                    self.ctrl_c_state = CtrlCState::Waiting(now);
                    false
                }
            }
        }
    }

    pub(crate) fn expire_tip(&mut self, now: Instant) {
        if let Some(ref tip) = self.tip
            && now.saturating_duration_since(tip.created_at) >= tip.ttl
        {
            self.tip = None;
        }
    }
}

#[cfg(test)]
#[path = "state_tests.rs"]
mod tests;

fn pop_grapheme(text: &mut String) {
    if let Some((start, _)) = text.grapheme_indices(true).next_back() {
        text.truncate(start);
    }
}
