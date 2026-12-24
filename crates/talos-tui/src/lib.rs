mod app;
mod app_layout;
mod app_stream;
mod app_summary;
mod clipboard;
/// Local, opt-in Computer selection and per-operation approval.
pub mod computer;
pub mod evolution;
mod export;
pub mod formatting;
mod git_snapshot_worker;
mod git_watch;
mod highlight;
mod history_projection;
mod inline_images;
mod inline_terminal;
/// Private interactive language package requests.
pub mod language;
mod observed_approval;
mod panel_state;
mod private_review;
mod process_poll;
mod render_metrics;
mod scrollback;
mod scrollback_input;
mod scrollback_markdown;
mod scrollback_status;
mod scrollback_status_git;
mod sidebar;
mod splash;
mod state;
mod stream_markdown;
mod theme;
mod tool_display;
mod transcript;
mod validation_display;
mod widgets;

pub use app::Tui;
pub use observed_approval::{
    ApprovalBinding, ApprovalResponseSource, ApprovalWaiter, ObservedApprovalRequest,
    ObservedApprovalResponse,
};
pub use sidebar::{SkillInfo, SkillSidebar};
pub use state::ApprovalState;
pub use theme::nord;
pub use widgets::ApprovalOverlay;

#[cfg(test)]
pub(crate) use theme::{contrast_ratio, rgb_components};
#[cfg(test)]
mod tests;
