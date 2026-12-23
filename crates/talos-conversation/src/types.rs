use std::pin::Pin;
use std::time::Instant;

use talos_core::message::Usage;
use talos_core::model::ImageInputCapability;
use talos_core::tool::ToolProvenance;

/// Trusted operation-oriented approval display. This carries no grant authority.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApprovalPresentation {
    /// Bounded operation/stage/effect lines; exact scope stays in the preview.
    pub summary: Vec<String>,
    /// The surface must submit only single-use decisions for this request.
    pub once_only: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ChatMessage {
    pub role: MessageRole,
    pub status: MessageStatus,
    pub content: String,
    pub tool_call: Option<ToolCallInfo>,
    pub created_at: Instant,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MessageRole {
    User,
    Assistant,
    System,
    Error,
    Reasoning,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MessageStatus {
    Pending,
    Accepted,
    Streaming,
    Completed,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ToolCallInfo {
    pub tool_name: String,
    pub arguments: String,
    pub provenance: ToolProvenance,
    pub result: Option<talos_core::message::MessageToolResult>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct PluginObservation {
    pub key: String,
    pub count: usize,
}

/// One explicitly loaded local plugin package exposed to diagnostics.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct LoadedPluginDiagnostic {
    /// Stable manifest package name.
    pub name: String,
    /// Manifest package version.
    pub version: String,
    /// Runtime carrier, currently `wasm`.
    pub carrier: String,
    /// Namespaced, read-only tool capabilities registered from the package.
    pub capabilities: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct McpServerDiagnostic {
    pub name: String,
    pub connected: bool,
    pub tool_count: usize,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct SkillDiagnostic {
    pub name: String,
    pub description: String,
    pub active: bool,
    pub source: String,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct ExtensionSnapshot {
    pub mcp_servers: Vec<McpServerDiagnostic>,
    pub hooks: HookSnapshot,
    /// Explicitly loaded local plugin packages, independent of invocation observations.
    pub loaded_plugins: Vec<LoadedPluginDiagnostic>,
    pub provenance: Vec<PluginObservation>,
    pub collisions: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct HookSnapshot {
    pub declarations: Vec<HookDeclarationDiagnostic>,
    pub executable_carriers_enabled: bool,
    pub event_catalog: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct HookDeclarationDiagnostic {
    pub name: String,
    pub event: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SkillCommandRequest {
    Activate { name: String },
    Reference { path: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TodoCommandAction {
    List,
    Show { id: String },
    Stats,
    Export { format: TodoExportFormat },
    Delete { id: String, confirm: bool },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TodoExportFormat {
    Markdown,
    Json,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TodoCommandRequest {
    pub action: TodoCommandAction,
    pub status_filter: Option<String>,
    pub priority_filter: Option<String>,
    pub tag_filter: Option<String>,
    pub sort: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TodoPanelData {
    pub title: String,
    pub rows: Vec<TodoPanelRow>,
    pub footer: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TodoPanelRow {
    pub id: String,
    pub status: String,
    pub priority: String,
    pub title: String,
    pub detail: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ScrollbackState {
    pub scrolled_line_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TipKind {
    ExitHint,
    QueueHint,
    ApprovalResult,
    LagWarning,
    Info,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TurnPhase {
    Connecting,
    Reconnecting { attempt: u32, max_attempts: u32 },
    Retrying { attempt: u32 },
    Thinking,
    Generating,
    RunningTool { name: String },
    TimedOut,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct StatusSnapshot {
    pub model_name: String,
    pub provider: String,
    pub workspace_path: String,
    pub usage: Usage,
    /// Latest complete local request estimate; None means no admission evidence yet.
    pub context_budget: Option<talos_core::message::ContextBudget>,
    pub branch_id: Option<String>,
    pub steering_count: usize,
    pub followup_count: usize,
    pub is_processing: bool,
    pub phase: Option<TurnPhase>,
    pub context_limit: Option<u32>,
    pub input_price_per_million: Option<f64>,
    pub output_price_per_million: Option<f64>,
    /// Selected variant ID (ADR-048).
    pub variant: Option<String>,
    /// Pending image attachments waiting for the next user submit.
    /// Surfaced in the status line so the user sees what will be sent.
    pub attachment_count: usize,
}

/// Model metadata passed from the CLI layer to the conversation engine.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ModelInfo {
    pub model_name: String,
    pub provider: String,
    pub context_limit: Option<u32>,
    pub input_price_per_million: Option<f64>,
    pub output_price_per_million: Option<f64>,
    /// Selected variant ID (ADR-048).
    pub variant: Option<String>,
    /// Resolved image-input capability (ADR-050). Controls whether `/attach`
    /// is permitted for the active model. Defaults to `Unknown` (fail-closed).
    pub image_input_capability: ImageInputCapability,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MessageSource {
    User,
    Assistant,
    Tool { name: String },
    System,
    Error,
    Reasoning,
}

pub struct StreamMessage {
    pub source: MessageSource,
    pub stream: Pin<Box<dyn futures::Stream<Item = String> + Send>>,
}

/// One FIFO-ordered content operation for the canonical UI output queue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContentOutput {
    /// Start a streamed logical message block.
    Start { source: MessageSource },
    /// Append text to the currently open logical message block.
    Delta { text: String },
    /// Finish the currently open logical message block.
    End,
    /// Render a complete non-streaming logical message atomically.
    Block { source: MessageSource, text: String },
}

/// Correlated facts for a transient tool activity title, never execution authority.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToolActivity {
    /// Begin a provider response's invocation namespace; call IDs may be reused
    /// by a later response. This is not completion of the enclosing user turn.
    ResponseStarted,
    /// Complete arguments have been received; execution is not yet established.
    Requested {
        /// Provider-issued invocation identity within the current turn.
        call_id: String,
        /// Tool name for display, not correlation.
        name: String,
        /// Displayable arguments, matching the existing tool history payload.
        body: String,
    },
    /// A result has arrived for this invocation.
    Finished {
        /// Identity copied from the structured result's tool_use_id.
        call_id: String,
        /// Whether the result reports an error; no error-text classification.
        is_error: bool,
        /// Displayable result, matching the existing tool history payload.
        body: String,
    },
}

pub enum UiOutput {
    /// Finish validation or retire one drop. Only a matching draft slot may change.
    ImageDrop {
        /// Opaque composer request, independent of the displayed ordinal.
        id: u64,
        /// The CLI holds the approved image for this draft.
        attached: bool,
    },
    /// The message was not accepted. Restore its text with only the
    /// remaining approved images. Never overwrite a newer draft.
    RestoreImageDraft {
        /// Plain prompt with no synthetic labels.
        text: String,
        /// Still-held IDs and their original offsets in the plain prompt.
        images: Vec<ImagePlacement>,
    },
    /// A submitted user message with presentation-only image ranges.
    UserImages {
        /// Path-free projection in submission order.
        text: String,
        /// UTF-8 byte ranges of actual labels, excluding literal lookalikes.
        markers: Vec<std::ops::Range<usize>>,
    },
    /// Host clipboard acquisition state; composer submission waits while true (ADR-100).
    ClipboardPastePending(bool),
    /// Request manual compaction through the active typed session transport.
    CompactRequest,
    /// Transient context-compaction activity, independent of transcript turn status.
    CompactionPending(bool),
    /// Canonical FIFO content path. All in-tree live runtime output uses this
    /// variant so text cannot race lifecycle/tool outputs on a nested channel.
    Content(ContentOutput),
    /// Legacy compatibility input for external callers.
    ///
    /// New code must use [`UiOutput::Content`]. This variant remains during
    /// the ADR-039 semver migration window.
    Stream(StreamMessage),
    /// A finalized reasoning block that must not replace the active assistant stream.
    Reasoning(String),
    Status(StatusSnapshot),
    /// Current durable session identity for UI summary surfaces.
    SessionIdentity {
        id: String,
    },
    Tip {
        text: String,
        kind: TipKind,
    },
    ToolCallStarted {
        name: String,
    },
    ToolCall(ToolCallDisplay),
    ToolResult(ToolResultDisplay),
    /// Presentation-only invocation identity and observed lifecycle facts.
    /// Legacy ToolCall/ToolResult events remain the durable display path.
    ToolActivity(ToolActivity),
    /// Replace or clear transient thinking preview text.
    ThinkingPreview {
        /// Current thinking preview text; `None` clears it.
        text: Option<String>,
    },
    ToolApprovalRequest {
        tool_name: String,
        arguments: serde_json::Value,
        summary_fields: Vec<String>,
        /// Trusted operation display; None retains the exact-scope legacy surface.
        presentation: Option<ApprovalPresentation>,
        /// Compiler-derived Session scope, kept separate from caller-supplied arguments.
        preview: Option<String>,
        response: tokio::sync::oneshot::Sender<talos_core::ApprovalChoice>,
    },
    /// Request the TUI/bridge to copy text to clipboard.
    /// The engine prepares the text; the bridge executes the I/O.
    CopyToClipboard {
        text: String,
        scope: CopyScope,
    },
    /// Request the TUI/bridge to write transcript content to a file.
    /// The engine prepares the content; the bridge handles permissions and I/O.
    ExportToFile {
        path: std::path::PathBuf,
        content: String,
    },
    /// Request a session transition to a fresh session (`/new`).
    /// The mode runner creates the new session, swaps the agent context,
    /// and reports success or failure back to the UI.
    SessionNew(SessionNewRequest),
    /// Request a session transition to an existing session (`/resume`).
    /// The mode runner validates the target, hydrates history, and swaps
    /// the agent context.
    SessionResume(SessionResumeRequest),
    /// Request a session fork — clone the active session's durable history
    /// into a distinct child identity (`/fork`). The mode runner copies the
    /// source JSONL, creates a new session, and swaps the agent context.
    SessionFork(SessionForkRequest),
    SessionDelete(SessionDeleteRequest),
    SessionPicker(Vec<SessionPickerItem>),
    /// Open the bottom panel as a two-layer model picker.
    ModelPicker(ModelPickerData),
    /// Open the bottom panel as a connect provider picker.
    ConnectPicker(ConnectPickerData),
    /// Request to switch the active model.
    ModelSwitchRequest(ModelSwitchRequest),
    /// Request to connect (register credential for) a provider.
    /// Empty `provider` signals "show picker".
    ConnectProviderRequest {
        provider: String,
    },
    /// Request runtime Skill activation or reference loading.
    SkillCommand(SkillCommandRequest),
    /// Request a read-only todo list/status/export view for the active session.
    TodoCommand(TodoCommandRequest),
    /// Read-only todo panel data rendered by TUI/bridges.
    TodoPanel(TodoPanelData),
    /// Presentation-neutral Mission/Delivery projection for downstream clients.
    WorkProjection(talos_core::work::MissionGateResult),
    /// Ask the TUI to collect an API key for the named provider.
    CredentialRequest(CredentialRequestData),
    /// TUI returns a collected API key to the lifecycle handler.
    CredentialResponse(CredentialResponseData),
    /// Bounded FIFO snapshot of the engine-owned steering queue. Emitted on
    /// every authoritative queue mutation (enqueue, post-turn drain, session
    /// replacement/clear). The TUI renders this transiently above the composer;
    /// it never enters scrollback history (ADR-035). See ADR-049 for the
    /// projection boundary and migration notes.
    ///
    /// **Semver (pre-1.0):** This is a new public enum variant. Downstream
    /// exhaustive `UiOutput` matches must add an arm or a wildcard fallback.
    /// The release containing this variant must be a minor bump, not a patch.
    SteeringQueueSnapshot(SteeringQueueSnapshot),
    /// Request to validate and attach a local image (MODEL-009-D/I152).
    /// The bridge calls `create_image_content_part` to validate the path
    /// and returns a `ContentPart::Image` or an error message.
    AttachImageRequest {
        path: String,
    },
    HydrateHistory(Vec<talos_core::message::Message>),
    Exit,
}

/// One entry in a [`SteeringQueueSnapshot`]. Text is capped at 4 KiB UTF-8;
/// `truncated` is `true` when the original message exceeded the cap.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SteeringQueueEntry {
    /// Preview text, at most 4096 UTF-8 bytes (plus a trailing `…` if truncated).
    pub text: String,
    /// `true` if the original message was longer than the 4 KiB cap.
    pub truncated: bool,
}

/// Bounded projection of the engine steering queue (ADR-049).
/// At most 8 FIFO entries; `omitted_count` is exact.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SteeringQueueSnapshot {
    /// FIFO entries, at most the first 8.
    pub entries: Vec<SteeringQueueEntry>,
    /// Total entries in the authoritative queue (may exceed `entries.len()`).
    pub total_count: usize,
    /// Entries outside the 8-entry projection window.
    pub omitted_count: usize,
}

/// Provider + optional model context for a credential collection prompt.
///
/// When `model_id` is `Some`, the credential is collected for a specific
/// model switch. When `None`, the credential is collected at the provider
/// level (normally from `/connect`) and the picker should re-open after the
/// key is saved.
#[derive(Debug, Clone)]
pub struct CredentialRequestData {
    pub provider: String,
    pub model_id: Option<String>,
    pub connect_mode: bool,
    /// Catalog/builtin base URL suggested as the default endpoint.
    /// Used when the user leaves the base URL field blank in `/connect`.
    pub default_base_url: Option<String>,
}

/// User-entered credential returned from the TUI credential input panel.
///
/// Mirrors [`CredentialRequestData`]: `model_id` is `Some` for a direct
/// model switch, `None` for provider-level setup.
#[derive(Clone, PartialEq, Eq)]
pub struct CredentialResponseData {
    pub provider: String,
    pub api_key: String,
    pub model_id: Option<String>,
    pub connect_mode: bool,
    /// Resolved base URL: user-entered value, falling back to the request's
    /// `default_base_url` when the user left the field blank. `None` means
    /// no base URL should be written (use the provider adapter's default).
    pub base_url: Option<String>,
}

impl std::fmt::Debug for CredentialResponseData {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CredentialResponseData")
            .field("provider", &self.provider)
            .field("api_key", &"***")
            .field("model_id", &self.model_id)
            .field("connect_mode", &self.connect_mode)
            .field("base_url", &self.base_url)
            .finish()
    }
}

#[derive(Debug, Clone)]
pub struct ToolCallDisplay {
    pub tool_name: String,
    pub arguments: serde_json::Value,
    pub provenance: ToolProvenance,
    pub summary_fields: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct ToolResultDisplay {
    pub tool_name: Option<String>,
    pub is_error: bool,
    pub content: String,
    /// Validated transient native Todo geometry, absent on replay or modified text.
    pub todo_presentation: Option<talos_core::tool::VisibleTodoPresentation>,
}

/// Scope for the `/copy` slash command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CopyScope {
    /// Copy only the last assistant text message.
    Last,
    /// Copy the full transcript as plain text.
    All,
}

/// Request to transition to a new session (created by `/new`).
///
/// The bridge forwards this to the mode runner, which creates a fresh
/// [`talos_session::Session`] and swaps the active agent context.
pub struct SessionNewRequest;

/// Request to resume an existing session (created by `/resume`).
///
/// If `session_id` is `None`, the mode runner lists workspace-scoped candidates.
/// If `Some`, the mode runner validates and loads the specified session.
pub struct SessionResumeRequest {
    /// Optional explicit session ID to resume.
    pub session_id: Option<String>,
}

/// Request to fork the active session (created by `/fork`).
///
/// The mode runner clones the source session's JSONL file to a new path
/// with a fresh UUID, creates a new [`talos_session::Session`], and swaps
/// the active agent context. The source session remains byte-for-byte unchanged.
pub struct SessionForkRequest;

pub struct SessionDeleteRequest {
    pub selection: Option<String>,
}

/// A candidate model displayed in the interactive model picker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelPickerItem {
    /// Slash command the picker stands in for, always `"/model"`.
    pub command: String,
    /// Model identifier, e.g. `"claude-sonnet-4-20250514"`.
    pub model_id: String,
    /// Provider name, e.g. `"anthropic"`.
    pub provider: String,
    /// Display line shown in the picker, e.g.
    /// `"claude-sonnet-4-20250514   Anthropic  200K  $3/$15"`.
    pub label: String,
    /// Context window limit in tokens, if known.
    pub context_limit: Option<u32>,
    /// Pre-formatted pricing string, e.g. `"$3/$15 per 1M"` or `None`.
    pub pricing: Option<String>,
    /// `true` → Ready group; `false` → Setup required group.
    pub authenticated: bool,
    /// `true` → this is the currently active model+provider.
    pub is_current: bool,
    /// Named invocation presets declared for this model (ADR-048).
    ///
    /// An empty list means the picker must switch directly without opening a
    /// variant selection stage.
    pub variants: Vec<ModelPickerVariantItem>,
    /// Recorded variant for this entry, used by Recent items to direct-switch
    /// with their last-used variant. `None` for ordinary model rows.
    pub variant: Option<String>,
}

/// Payload for [`UiOutput::ModelPicker`] — drives the two-layer picker.
///
/// `ready_models` are authenticated and listed individually. `setup_providers`
/// is retained for wire compatibility with older callers, but current `/model`
/// UX leaves unauthenticated provider setup to `/connect`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelPickerData {
    pub recent: Vec<ModelPickerItem>,
    pub ready_models: Vec<ModelPickerItem>,
    pub setup_providers: Vec<ProviderSetupItem>,
}

/// Legacy unauthenticated provider row for model picker payloads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderSetupItem {
    pub provider: String,
    pub model_count: usize,
}

/// A candidate provider displayed in the interactive connect picker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConnectPickerItem {
    pub provider: String,
    pub name: String,
    pub model_count: usize,
    pub api_base_url: Option<String>,
    pub has_credential: bool,
    pub doc_url: Option<String>,
}

/// Payload for [`UiOutput::ConnectPicker`] — drives the two-group provider picker.
///
/// `connected` providers have credentials configured. `available` providers
/// are in the catalog but not yet connected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConnectPickerData {
    pub connected: Vec<ConnectPickerItem>,
    pub available: Vec<ConnectPickerItem>,
}

/// Request to switch the active model (created by `/model`).
///
/// If `model_id` is empty, the mode runner should list available models
/// and open the model picker. If `Some`, the mode runner should attempt
/// to switch to the specified model directly.
pub struct ModelSwitchRequest {
    /// Target model ID. Empty string signals "show picker".
    pub model_id: String,
    /// Whether the provider needs credential setup before this model can be used.
    pub provider_needs_credential: bool,
    /// Explicit provider to disambiguate when the same model_id exists
    /// under multiple providers. When `Some`, `handle_session_model`
    /// uses `provider/model_id` to avoid ambiguity. When `None`, the
    /// model_id is resolved via `set_active_model` which errors on
    /// duplicates.
    pub provider_hint: Option<String>,
}

/// A candidate session displayed in the interactive session picker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionPickerItem {
    /// Slash command the picker stands in for, e.g. `"/resume"` or `"/delete"`.
    /// When the user accepts a row, the TUI submits `"{command} {ordinal}"`
    /// back into the composer, letting the same picker UI serve any
    /// session-list command.
    pub command: String,
    /// 1-based ordinal for `/resume <N>` selection.
    pub ordinal: usize,
    /// Human-readable timestamp (e.g., "2026-06-22 19:20").
    pub timestamp: String,
    /// Number of messages in the session.
    pub message_count: usize,
    /// Truncated preview of the last message.
    pub preview: String,
}

/// One previously validated image at a byte boundary in the unmarked prompt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImagePlacement {
    /// Composer identity acknowledged by the CLI.
    pub id: u64,
    /// Byte offset in the prompt without any synthetic labels.
    pub offset: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UserInput {
    Message(String),
    /// Request normal model and exact-path checks for a terminal file drop.
    DropImage {
        /// Unique for this composer lifetime.
        id: u64,
        /// Local candidate only. Never submit it as message text.
        path: String,
    },
    /// Retire a dropped image, including a validation still in flight.
    RemoveImage(u64),
    /// Submit all and only the draft's dropped images in visible order.
    SubmitImages {
        /// Original text with synthetic labels removed.
        text: String,
        /// Ordered placements authorized by the local host.
        images: Vec<ImagePlacement>,
    },
    Credential(CredentialResponseData),
    /// User selected a provider-level setup row. The bridge routes this to
    /// provider-level credential entry.
    ProviderSetup(String),
    /// User selected a model from the `/model` picker. Carries structured
    /// `(provider, model_id, variant)` identity so the bridge can forward it
    /// directly to the lifecycle handler without reserializing into
    /// `/model provider/model` or `/model model@variant` command text
    /// (TUI-033).
    SwitchModel {
        /// Provider key (e.g. `anthropic`, `openai`, custom slug).
        provider: String,
        /// Opaque provider-specific model identifier. May contain `/` or `@`
        /// without being parsed as command syntax.
        model_id: String,
        /// Optional variant identifier (ADR-048). `None` means no variant.
        variant: Option<String>,
    },
    /// User selected a provider from the `/connect` picker. Carries the
    /// provider name structurally so the bridge can forward it to the
    /// credential/connect lifecycle handler without reserializing into
    /// `/connect name` command text (TUI-033).
    ConnectSelect {
        /// Provider key to connect or re-connect.
        provider: String,
    },
    /// User completed the custom provider wizard (MODEL-008-A/I147).
    /// Carries all four fields structurally so the bridge can forward
    /// them to the lifecycle handler for atomic config save without
    /// reserializing into command text. The `api_key` is masked in all
    /// display surfaces per ADR-023.
    RegisterCustomProvider {
        name: String,
        protocol: String,
        base_url: String,
        api_key: String,
    },
    Cancel,
    Exit,
}

/// A selectable variant for the three-stage model picker (ADR-048).
#[allow(dead_code)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelPickerVariantItem {
    /// Variant identifier, e.g. "default", "high-reasoning".
    pub variant_id: String,
    /// Display label, e.g. "High Reasoning".
    pub label: String,
    /// Provider for this variant's model.
    pub provider: String,
    /// Model ID for this variant.
    pub model_id: String,
}
