use crossterm::style::Color as CColor;
use talos_conversation::{ToolCallDisplay, ToolResultDisplay};
use talos_core::tool::ToolProvenance;

use crate::app::ScrollbackLine;
use crate::inline_terminal::{HistoryAttrs, HistorySegment};
use crate::theme::{semantic, to_crossterm_color};

/// When a tool's result exceeds this many lines, the scrollback shows a summary
/// instead of the full content. Only applies to tools in the threshold-summarize set.
const SUMMARIZE_OUTPUT_THRESHOLD_LINES: usize = 30;
/// Leading lines retained when a non-summarized tool result exceeds the shared
/// threshold and is rendered with head+tail truncation (TUI-015).
const HEAD_LINES: usize = 3;
/// Trailing lines retained when a non-summarized tool result exceeds the shared
/// threshold and is rendered with head+tail truncation (TUI-015).
const TAIL_LINES: usize = 3;
const TOOL_CALL_ARGS_BUDGET_CHARS: usize = 180;

/// Converts a structured background-job result into a bounded human-facing
/// summary while leaving the raw result available to the model/transcript.
fn checkpoint_result_summary(display: &ToolResultDisplay) -> Option<String> {
    if display.is_error {
        return None;
    }
    match display.tool_name.as_deref()? {
        "compact_context" => {
            let value: serde_json::Value = serde_json::from_str(&display.content).ok()?;
            let status = value["status"].as_str()?;
            let label = match status {
                "Admitted" => "已受理，等待应用",
                "Applied" => "已应用",
                other => other,
            };
            Some(format!(
                "检查点 #{} · {label}",
                value["operation_id"].as_u64()?
            ))
        }
        "history_search" => {
            let value: serde_json::Value = serde_json::from_str(&display.content).ok()?;
            if let Some(text) = value["text"].as_str() {
                return Some(truncate_single_line(text, 180));
            }
            let (items, label) = if let Some(items) = value["sources"].as_array() {
                (items, "条历史来源")
            } else {
                (value["results"].as_array()?, "条匹配记录")
            };
            let more = if value["complete"].as_bool() == Some(false) {
                "，还有下一页"
            } else {
                ""
            };
            Some(format!("本页 {} {label}{more}", items.len()))
        }
        _ => None,
    }
}

fn background_job_projection(display: &ToolResultDisplay) -> Option<String> {
    let tool_name = display.tool_name.as_deref()?.strip_prefix("background:")?;
    if !matches!(tool_name, "bash" | "exec" | "process") {
        return None;
    }
    let value = serde_json::from_str::<serde_json::Value>(&display.content).ok()?;
    let object = value.as_object()?;
    if tool_name == "process"
        && let Some(jobs) = object.get("jobs").and_then(|v| v.as_array())
    {
        let truncated = object
            .get("truncated")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        let entries = jobs
            .iter()
            .take(8)
            .filter_map(|job| {
                let id = job.get("job_id")?.as_str()?;
                let state = job
                    .get("state")
                    .and_then(|v| v.as_str())
                    .unwrap_or("unknown");
                Some(format!("{id}={state}"))
            })
            .collect::<Vec<_>>();
        let details = if entries.is_empty() {
            format!("{} job(s)", jobs.len())
        } else {
            format!(
                "{}{}",
                entries.join(", "),
                if jobs.len() > entries.len() {
                    ", …"
                } else {
                    ""
                }
            )
        };
        return Some(format!(
            "background jobs: {details}{}",
            if truncated { ", list truncated" } else { "" }
        ));
    }
    let job_id = object.get("job_id")?.as_str()?;
    if job_id.is_empty() {
        return None;
    }
    let state = object
        .get("state")
        .and_then(|v| v.as_str())
        .unwrap_or("unknown");
    if matches!(
        state,
        "completed"
            | "exited"
            | "failed"
            | "cancelled"
            | "timed_out"
            | "spawn_failed"
            | "supervision_failed"
    ) {
        return Some(format!("background {job_id}: process request handled"));
    }
    if let Some(events) = object.get("events").and_then(|v| v.as_array()) {
        let cursor = object
            .get("next_cursor")
            .and_then(|v| v.as_u64())
            .unwrap_or_default();
        let eof = object.get("eof").and_then(|v| v.as_bool()).unwrap_or(false);
        return Some(format!(
            "background {job_id}: {state}, {} event(s), next cursor {cursor}{}",
            events.len(),
            if eof { ", eof" } else { "" }
        ));
    }
    let exit = object
        .get("exit_code")
        .and_then(|v| v.as_i64())
        .map(|code| format!(", exit code {code}"))
        .unwrap_or_default();
    let deadline = object
        .get("deadline_secs")
        .and_then(|v| v.as_u64())
        .map(|seconds| format!(", deadline {seconds}s"))
        .unwrap_or_default();
    Some(format!("background {job_id}: {state}{exit}{deadline}"))
}

pub(crate) fn truncate_single_line(s: &str, max: usize) -> String {
    let single = s.replace('\n', " ");
    let chars: Vec<char> = single.chars().collect();
    if chars.len() <= max {
        single
    } else if max == 0 {
        String::new()
    } else {
        format!(
            "{}…",
            chars[..max.saturating_sub(1)].iter().collect::<String>()
        )
    }
}

pub(crate) fn summarize_tool_args(
    tool_name: &str,
    args_str: &str,
    summary_fields: &[String],
) -> String {
    if let Ok(args) = serde_json::from_str::<serde_json::Value>(args_str) {
        let summary = match tool_name {
            "git_branch_list" if args.is_object() => Some(
                match args["remote"].as_bool() {
                    Some(true) => "本地和远端分支",
                    _ => "本地分支",
                }
                .to_owned(),
            ),
            "git_status" if args.as_object().is_some_and(|o| o.is_empty()) => {
                Some("工作区状态".to_owned())
            }
            "validate_project"
                if args.as_object().is_some_and(|fields| {
                    fields
                        .keys()
                        .all(|key| matches!(key.as_str(), "mode" | "profile"))
                        && fields
                            .get("profile")
                            .is_none_or(|profile| profile == "governance")
                }) =>
            {
                match args["mode"].as_str() {
                    Some("plan") => Some("规划项目校验 · 治理规范".to_owned()),
                    Some("run") => Some("运行项目校验 · 治理规范".to_owned()),
                    _ => None,
                }
            }
            "compact_context" => Some("提交上下文检查点".to_owned()),
            "history_search" => args["mode"].as_str().map(|mode| match mode {
                "discover" => "列出可压缩的历史".to_owned(),
                "search" | "source_search" => {
                    format!("搜索历史 · {}", args["query"].as_str().unwrap_or(""))
                }
                "detail" | "source_detail" => "读取历史详情".to_owned(),
                other => other.to_owned(),
            }),
            _ => None,
        };
        if let Some(summary) = summary {
            return truncate_single_line(&summary, TOOL_CALL_ARGS_BUDGET_CHARS);
        }
    }
    summarize_tool_args_with_budget(args_str, summary_fields, TOOL_CALL_ARGS_BUDGET_CHARS)
}

pub(crate) fn summarize_tool_args_with_budget(
    args_str: &str,
    summary_fields: &[String],
    budget_chars: usize,
) -> String {
    let obj: serde_json::Value =
        serde_json::from_str(args_str).unwrap_or(serde_json::Value::Object(Default::default()));

    let parts: Vec<String> = summary_fields
        .iter()
        .filter_map(|field| {
            obj.get(field.as_str()).map(|val| {
                let display = match val {
                    serde_json::Value::String(s) => s.clone(),
                    serde_json::Value::Array(arr) => {
                        let strs: Vec<String> = arr
                            .iter()
                            .filter_map(|v| v.as_str().map(String::from))
                            .collect();
                        strs.join(", ")
                    }
                    serde_json::Value::Number(n) => n.to_string(),
                    serde_json::Value::Bool(b) => b.to_string(),
                    _ => val.to_string(),
                };
                format!("{field}: {display}")
            })
        })
        .collect();

    let summary = if parts.is_empty() {
        args_str.replace('\n', " ")
    } else {
        parts.join(", ")
    };
    truncate_single_line(&summary, budget_chars)
}

pub(crate) fn summarize_symbol_results(content: &str, noun: &str) -> String {
    let count = serde_json::from_str::<serde_json::Value>(content)
        .ok()
        .and_then(|v| v.as_array().map(|a| a.len()))
        .unwrap_or_else(|| content.lines().count());
    let singular = noun.strip_suffix('s').unwrap_or(noun);
    let label = if count == 1 { singular } else { noun };
    format!("found {count} {label}")
}

/// One-line summary for a `grep` result. Grep output uses `path:` file headers
/// followed by indented `  line_num: content` match lines; we count each shape
/// and fall back to a raw line count if neither is recognizable.
pub(crate) fn summarize_grep_result(content: &str) -> String {
    let byte_count = content.len();
    let mut file_count = 0usize;
    let mut match_count = 0usize;
    for line in content.lines() {
        let indented = line.len() > line.trim_start().len();
        if indented && line.contains(':') {
            match_count += 1;
        } else if !indented && line.ends_with(':') {
            file_count += 1;
        }
    }
    if match_count == 0 {
        let line_count = content.lines().count();
        let label = if line_count == 1 { "line" } else { "lines" };
        return format!("grep matched {line_count} {label}, {byte_count} bytes");
    }
    let line_label = if match_count == 1 { "line" } else { "lines" };
    let file_label = if file_count == 1 { "file" } else { "files" };
    format!(
        "grep matched {match_count} {line_label} in {file_count} {file_label}, {byte_count} bytes"
    )
}

pub(crate) fn should_suppress_tool_result_content(display: &ToolResultDisplay) -> bool {
    if display.is_error {
        return false;
    }
    let Some(name) = display.tool_name.as_deref() else {
        return false;
    };
    const ALWAYS_SUMMARIZE: &[&str] = &[
        "read",
        "list_symbols",
        "find_symbol",
        "find_references",
        "fetch_url",
        "http_request",
        "web_search",
    ];
    if ALWAYS_SUMMARIZE.contains(&name) {
        return true;
    }
    const THRESHOLD_SUMMARIZE: &[&str] = &["glob", "grep", "ls", "list_imports"];
    if THRESHOLD_SUMMARIZE.contains(&name) {
        return display.content.lines().count() > SUMMARIZE_OUTPUT_THRESHOLD_LINES;
    }
    false
}

pub(crate) fn suppressed_tool_result_summary(display: &ToolResultDisplay) -> String {
    let line_count = display.content.lines().count();
    let byte_count = display.content.len();
    let name = display.tool_name.as_deref().unwrap_or("tool");
    match name {
        "read" => {
            let label = if line_count == 1 { "line" } else { "lines" };
            format!("read {line_count} {label}, {byte_count} bytes")
        }
        "list_symbols" => summarize_symbol_results(&display.content, "symbols"),
        "find_symbol" => summarize_symbol_results(&display.content, "matching symbols"),
        "find_references" => summarize_symbol_results(&display.content, "references"),
        "glob" => {
            let label = if line_count == 1 { "file" } else { "files" };
            format!("glob matched {line_count} {label}, {byte_count} bytes")
        }
        "grep" => summarize_grep_result(&display.content),
        "ls" => {
            let label = if line_count == 1 { "entry" } else { "entries" };
            format!("ls returned {line_count} {label}, {byte_count} bytes")
        }
        "list_imports" => summarize_symbol_results(&display.content, "imports"),
        "fetch_url" => summarize_http_like_result("fetch_url", &display.content),
        "http_request" => summarize_http_request(&display.content),
        "web_search" => summarize_web_search(&display.content),
        _ => {
            let label = if line_count == 1 { "line" } else { "lines" };
            format!("{line_count} {label}, {byte_count} bytes")
        }
    }
}

fn summarize_http_request(content: &str) -> String {
    summarize_http_like_result("http_request", content)
}

fn summarize_http_like_result(tool: &str, content: &str) -> String {
    let status = content
        .lines()
        .find(|l| l.starts_with("Status: "))
        .map(|l| l.trim_start_matches("Status: ").to_string())
        .unwrap_or_else(|| "?".to_string());
    let content_type = content
        .lines()
        .find(|line| line.trim().to_lowercase().starts_with("content-type:"))
        .map(|line| {
            line.trim()
                .split_once(':')
                .map(|(_, value)| value.trim().to_string())
                .unwrap_or_else(|| "unknown".to_string())
        })
        .unwrap_or_else(|| "unknown".to_string());
    let size = content
        .lines()
        .find(|l| l.starts_with("Content ("))
        .map(|l| {
            l.split('(')
                .nth(1)
                .and_then(|s| s.split(')').next())
                .unwrap_or("?")
                .to_string()
        })
        .unwrap_or_else(|| "? bytes".to_string());
    format!("{tool}: {status}, {size}, {content_type}")
}

fn summarize_web_search(content: &str) -> String {
    let query = content
        .lines()
        .find(|l| l.starts_with("Searched: "))
        .map(|l| {
            l.trim_start_matches("Searched: ")
                .trim_matches('"')
                .to_string()
        })
        .unwrap_or_else(|| "?".to_string());
    let source = content
        .lines()
        .find(|l| l.starts_with("Source: "))
        .map(|l| l.trim_start_matches("Source: ").to_string())
        .unwrap_or_else(|| "?".to_string());
    let results = content
        .lines()
        .find(|l| l.starts_with("Results: "))
        .map(|l| l.trim_start_matches("Results: ").to_string())
        .unwrap_or_else(|| "0".to_string());
    format!("web_search: {results} results for \"{query}\" via {source}")
}

pub(crate) fn build_tool_result_scrollback_lines(
    display: &ToolResultDisplay,
    icon: &str,
    color: Option<CColor>,
    viewport_width: u16,
) -> Vec<ScrollbackLine> {
    let mut lines = build_tool_result_display_lines(display, icon, color);
    for line in &mut lines {
        line.text = if viewport_width == 0 {
            String::new()
        } else {
            crate::scrollback::truncate_to_display_width(&line.text, viewport_width as usize)
        };
        // Result rows carry one styled segment; keep the render source and text in sync.
        if let Some(segment) = line.segments.first_mut() {
            segment.text = line.text.clone();
        }
    }
    lines
}

pub(crate) fn build_tool_result_display_lines(
    display: &ToolResultDisplay,
    icon: &str,
    color: Option<CColor>,
) -> Vec<ScrollbackLine> {
    if should_suppress_tool_result_content(display) {
        let (line_color, attrs) = if display.is_error {
            (color, primary_result_attrs())
        } else {
            (secondary_result_color(), secondary_result_attrs())
        };
        return vec![ScrollbackLine::styled(
            vec![HistorySegment::styled(
                format!(
                    "{}{}",
                    result_line_prefix(icon, true),
                    suppressed_tool_result_summary(display)
                ),
                line_color,
                attrs,
            )],
            None,
        )];
    }

    if let Some(summary) =
        checkpoint_result_summary(display).or_else(|| background_job_projection(display))
    {
        let (line_color, attrs) = if display.is_error {
            (color, primary_result_attrs())
        } else {
            (secondary_result_color(), secondary_result_attrs())
        };
        return vec![ScrollbackLine::styled(
            vec![HistorySegment::styled(
                format!("{}{}", result_line_prefix(icon, true), summary),
                line_color,
                attrs,
            )],
            None,
        )];
    }

    if display.content.is_empty() {
        let (line_color, attrs) = if display.is_error {
            (color, primary_result_attrs())
        } else {
            (secondary_result_color(), secondary_result_attrs())
        };
        return vec![ScrollbackLine::styled(
            vec![HistorySegment::styled(
                format!("{}(no output)", result_line_prefix(icon, true)),
                line_color,
                attrs,
            )],
            None,
        )];
    }

    let validation_text = crate::validation_display::project(display);
    let visible_content = validation_text.as_deref().unwrap_or(&display.content);
    let all_lines: Vec<&str> = visible_content.lines().collect();

    // TUI-015: tools that are not summarized still collapse once they cross the
    // shared threshold, keeping the first and last lines visible with an omitted
    // counter in between. This is scrollback-display only; `/export` writes the
    // raw `ToolResultDisplay::content` and never enters this path.
    if all_lines.len() > SUMMARIZE_OUTPUT_THRESHOLD_LINES {
        return build_head_tail_scrollback_lines(display, &all_lines, icon, color);
    }

    let diff_aware =
        !display.is_error && is_diff_content(&display.content, display.tool_name.as_deref());
    let mut lines = Vec::with_capacity(all_lines.len());
    for (idx, line) in all_lines.iter().enumerate() {
        let (line, active_todo) = todo_display_line(display, line, idx);
        let (line_color, attrs, bg) =
            displayed_result_style(display, &line, idx, color, diff_aware, active_todo);
        let fill = bg.map(|_| HistorySegment::styled(" ", line_color, attrs));
        lines.push(ScrollbackLine::styled_with_fill(
            vec![HistorySegment::styled(
                format!("{}{line}", result_line_prefix(icon, idx == 0)),
                line_color,
                attrs,
            )],
            bg,
            fill,
        ));
    }

    lines
}

fn build_head_tail_scrollback_lines(
    display: &ToolResultDisplay,
    all_lines: &[&str],
    icon: &str,
    color: Option<CColor>,
) -> Vec<ScrollbackLine> {
    let secondary = secondary_result_color();
    let mut lines = Vec::with_capacity(HEAD_LINES + 1 + TAIL_LINES);
    let diff_aware =
        !display.is_error && is_diff_content(&display.content, display.tool_name.as_deref());

    for (idx, line) in all_lines.iter().take(HEAD_LINES).enumerate() {
        let (line, active_todo) = todo_display_line(display, line, idx);
        let (line_color, attrs, bg) =
            displayed_result_style(display, &line, idx, color, diff_aware, active_todo);
        let fill = bg.map(|_| HistorySegment::styled(" ", line_color, attrs));
        lines.push(ScrollbackLine::styled_with_fill(
            vec![HistorySegment::styled(
                format!("{}{line}", result_line_prefix(icon, idx == 0)),
                line_color,
                attrs,
            )],
            bg,
            fill,
        ));
    }

    let omitted = all_lines
        .len()
        .saturating_sub(HEAD_LINES)
        .saturating_sub(TAIL_LINES);
    lines.push(ScrollbackLine::styled(
        vec![HistorySegment::styled(
            format!("   ⋯ {omitted} lines omitted"),
            secondary,
            secondary_result_attrs(),
        )],
        None,
    ));

    let tail_start = all_lines.len().saturating_sub(TAIL_LINES);
    for (index, line) in all_lines.iter().enumerate().skip(tail_start) {
        let (line, active_todo) = todo_display_line(display, line, index);
        let (line_color, attrs, bg) =
            displayed_result_style(display, &line, index, color, diff_aware, active_todo);
        let fill = bg.map(|_| HistorySegment::styled(" ", line_color, attrs));
        lines.push(ScrollbackLine::styled_with_fill(
            vec![HistorySegment::styled(
                format!("{}{line}", result_line_prefix(icon, false)),
                line_color,
                attrs,
            )],
            bg,
            fill,
        ));
    }

    lines
}

/// Presentation-only projection of the stable native todo text format. Never
/// rewrite descriptions, arbitrary checkboxes in other tools, or error output.
fn todo_display_line<'a>(
    display: &ToolResultDisplay,
    line: &'a str,
    index: usize,
) -> (std::borrow::Cow<'a, str>, bool) {
    if display.is_error {
        return (line.into(), false);
    }
    let Some(spans) = display
        .todo_presentation
        .as_ref()
        .and_then(|metadata| metadata.spans_for(&display.content))
    else {
        return (line.into(), false);
    };
    // Resolve original byte positions before wrapping/truncation. No line prefix,
    // UUID or header can introduce a new trusted item.
    let start: usize = display
        .content
        .split_inclusive('\n')
        .take(index)
        .map(str::len)
        .sum();
    let Some(end) = start.checked_add(line.len()) else {
        return (line.into(), false);
    };
    if display.content.get(start..end) != Some(line) {
        return (line.into(), false);
    }
    let active = spans.iter().any(|span| {
        span.status == talos_core::tool::TodoDisplayStatus::InProgress
            && span.item_range.start < end
            && span.item_range.end > start
            && {
                let total_lines = display.content.lines().count();
                let status_line = display.content[..span.status_range.start]
                    .bytes()
                    .filter(|byte| *byte == b'\n')
                    .count();
                total_lines <= SUMMARIZE_OUTPUT_THRESHOLD_LINES
                    || status_line < HEAD_LINES
                    || status_line >= total_lines.saturating_sub(TAIL_LINES)
            }
    });
    if let Some(span) = spans
        .iter()
        .find(|span| span.status_range.start >= start && span.status_range.end <= end)
    {
        let local_start = span.status_range.start - start;
        let local_end = span.status_range.end - start;
        let mut projected = line.to_owned();
        projected.replace_range(
            local_start..local_end,
            &crate::app::status_display(span.status.source_text()),
        );
        return (projected.into(), active);
    }
    (line.into(), active)
}

fn displayed_result_style(
    display: &ToolResultDisplay,
    line: &str,
    index: usize,
    color: Option<CColor>,
    diff_aware: bool,
    active_todo: bool,
) -> (Option<CColor>, HistoryAttrs, Option<CColor>) {
    if active_todo {
        return (
            to_crossterm_color(semantic::TODO_ACTIVE_FG),
            HistoryAttrs::default(),
            None,
        );
    }
    if diff_aware {
        // Terminal backgrounds have no alpha channel. These theme tints provide
        // the subdued overlay appearance, without changing the source result.
        if display.tool_name.as_deref() == Some("edit") {
            let bg = if line.starts_with('+') && !line.starts_with("+++") {
                Some(semantic::DIFF_ADDED_BG)
            } else if line.starts_with('-') && !line.starts_with("---") {
                Some(semantic::DIFF_REMOVED_BG)
            } else {
                None
            };
            if let Some(bg) = bg {
                return (
                    to_crossterm_color(semantic::TEXT_PRIMARY),
                    HistoryAttrs::default(),
                    to_crossterm_color(bg),
                );
            }
        }
        if let Some((fg, attrs)) = diff_line_style(line) {
            return (fg, attrs, None);
        }
    }
    let (fg, attrs) = result_line_style(display, index, color);
    (fg, attrs, None)
}
fn is_diff_content(content: &str, tool_name: Option<&str>) -> bool {
    match tool_name {
        Some("edit") | Some("diff") => true,
        _ => content.lines().any(|line| {
            line.starts_with("diff --git")
                || line.starts_with("@@")
                || line.starts_with("--- ")
                || line.starts_with("+++ ")
        }),
    }
}

fn diff_line_style(line: &str) -> Option<(Option<CColor>, HistoryAttrs)> {
    if line.starts_with('+') && !line.starts_with("+++") {
        Some((
            to_crossterm_color(semantic::TEXT_SUCCESS),
            HistoryAttrs::default(),
        ))
    } else if line.starts_with('-') && !line.starts_with("---") {
        Some((
            to_crossterm_color(semantic::TEXT_ERROR),
            HistoryAttrs::default(),
        ))
    } else if line.starts_with("@@") {
        Some((
            to_crossterm_color(semantic::TEXT_ACCENT),
            HistoryAttrs::default(),
        ))
    } else {
        None
    }
}

fn result_line_style(
    display: &ToolResultDisplay,
    _line_index: usize,
    primary_color: Option<CColor>,
) -> (Option<CColor>, HistoryAttrs) {
    if display.is_error {
        return (primary_color, primary_result_attrs());
    }

    (secondary_result_color(), secondary_result_attrs())
}

fn result_line_prefix(icon: &str, is_first_line: bool) -> String {
    if icon.trim().is_empty() {
        "   ".to_string()
    } else if is_first_line {
        format!("   {icon} ")
    } else {
        "     ".to_string()
    }
}

fn primary_result_attrs() -> HistoryAttrs {
    HistoryAttrs {
        bold: true,
        ..HistoryAttrs::default()
    }
}

fn secondary_result_attrs() -> HistoryAttrs {
    HistoryAttrs::default()
}

pub(crate) fn secondary_result_color() -> Option<CColor> {
    Some(CColor::Rgb {
        r: 0x9A,
        g: 0xA4,
        b: 0xB2,
    })
}

// Floor mirroring the tool-result budget so narrow viewports wrap into bounded
// continuation rows instead of single-character fragments.
const MIN_TOOL_CALL_ARGS_BUDGET: usize = 20;

pub(crate) fn build_tool_call_scrollback_lines(
    tool_call: &ToolCallDisplay,
    viewport_width: u16,
) -> Vec<ScrollbackLine> {
    let args_str = serde_json::to_string_pretty(&tool_call.arguments)
        .unwrap_or_else(|_| tool_call.arguments.to_string());
    let args_summary =
        summarize_tool_args(&tool_call.tool_name, &args_str, &tool_call.summary_fields);
    let provenance_marker = match &tool_call.provenance {
        ToolProvenance::Native => None,
        ToolProvenance::McpRemote { server } => Some(format!("[mcp:{}]", server)),
        ToolProvenance::Plugin {
            name,
            version,
            carrier,
        } => Some(format!("[plugin:{}@{}/{}]", name, version, carrier)),
    };
    let accent = to_crossterm_color(semantic::TEXT_ACCENT);
    let prefix_color = to_crossterm_color(semantic::PREFIX_ASSISTANT);
    let dim = to_crossterm_color(semantic::DIM_TEXT);

    let mut prefix_segments = vec![
        HistorySegment::styled(
            " → ",
            prefix_color,
            HistoryAttrs {
                bold: true,
                ..HistoryAttrs::default()
            },
        ),
        HistorySegment::styled(
            tool_call.tool_name.to_string(),
            accent,
            HistoryAttrs {
                bold: true,
                ..HistoryAttrs::default()
            },
        ),
    ];
    if let Some(marker) = provenance_marker {
        prefix_segments.push(HistorySegment::styled(marker, dim, HistoryAttrs::default()));
    }
    prefix_segments.push(HistorySegment::raw(", "));

    let prefix_width: usize = prefix_segments
        .iter()
        .map(|s| unicode_width::UnicodeWidthStr::width(s.text.as_str()))
        .sum();
    let budget = (viewport_width as usize)
        .saturating_sub(prefix_width)
        .max(MIN_TOOL_CALL_ARGS_BUDGET);

    let wrapped = crate::scrollback::wrap_to_display_width(&args_summary, budget);

    let mut lines = Vec::with_capacity(wrapped.len());
    for (idx, chunk) in wrapped.iter().enumerate() {
        let mut segments = Vec::with_capacity(prefix_segments.len() + 1);
        if idx == 0 {
            segments.extend(prefix_segments.iter().cloned());
        } else {
            // Continuation rows indent by the prefix display width so they align under
            // the argument summary without repeating the tool name.
            segments.push(HistorySegment::styled(
                " ".repeat(prefix_width),
                dim,
                HistoryAttrs::default(),
            ));
        }
        segments.push(HistorySegment::styled(
            chunk.to_string(),
            dim,
            HistoryAttrs::default(),
        ));
        lines.push(ScrollbackLine::styled(segments, None));
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use talos_conversation::{ConversationEngine, ToolCallDisplay, UiOutput};
    use talos_core::message::{AgentEvent, MessageToolResult, ToolCall};

    fn make_display(provenance: ToolProvenance) -> ToolCallDisplay {
        ToolCallDisplay {
            tool_name: "custom_tool".to_string(),
            arguments: serde_json::json!({}),
            provenance,
            summary_fields: vec![],
        }
    }

    fn project_real_tool_event_chain(
        tool_name: &str,
        input: serde_json::Value,
        result: &str,
    ) -> String {
        let mut engine = ConversationEngine::new("test-model".into(), "test-provider".into());
        engine.handle_agent_event(&AgentEvent::ToolCall {
            call: ToolCall {
                id: "call-1".into(),
                name: tool_name.into(),
                input,
            },
            provenance: ToolProvenance::Native,
            summary_fields: vec![],
        });
        let outputs = engine.handle_agent_event(&AgentEvent::ToolResult {
            todo_presentation: None,
            result: MessageToolResult {
                tool_use_id: "call-1".into(),
                content: result.into(),
                is_error: false,
            },
        });
        let display = outputs
            .iter()
            .find_map(|output| match output {
                UiOutput::ToolResult(display) => Some(display),
                _ => None,
            })
            .expect("real engine tool-result projection");
        let lines = build_tool_result_scrollback_lines(display, "", None, 120);
        assert_eq!(lines.len(), 1);
        lines[0].text.clone()
    }

    #[test]
    fn governance_summary_keeps_unrecognized_arguments_visible() {
        assert_eq!(
            summarize_tool_args("validate_project", r#"{"mode":"plan"}"#, &[]),
            "规划项目校验 · 治理规范"
        );
        assert_eq!(
            summarize_tool_args(
                "validate_project",
                r#"{"mode":"run","profile":"governance"}"#,
                &[]
            ),
            "运行项目校验 · 治理规范"
        );
        let unknown = r#"{"mode":"run","extra":"value"}"#;
        assert_eq!(
            summarize_tool_args("validate_project", unknown, &[]),
            unknown
        );
    }

    #[test]
    fn plugin_provenance_scrollback_marker() {
        let display = make_display(ToolProvenance::Plugin {
            name: "my-plugin".to_string(),
            version: "0.1.0".to_string(),
            carrier: "wasm".to_string(),
        });
        let lines = build_tool_call_scrollback_lines(&display, 160);
        assert!(lines[0].text.contains("[plugin:my-plugin@0.1.0/wasm]"));
    }

    #[test]
    fn native_provenance_has_no_marker() {
        let display = make_display(ToolProvenance::Native);
        let lines = build_tool_call_scrollback_lines(&display, 160);
        assert!(!lines[0].text.contains("[mcp:"));
        assert!(!lines[0].text.contains("[plugin:"));
    }

    #[test]
    fn mcp_provenance_scrollback_marker_unchanged() {
        let display = make_display(ToolProvenance::McpRemote {
            server: "github".to_string(),
        });
        let lines = build_tool_call_scrollback_lines(&display, 160);
        assert!(lines[0].text.contains("[mcp:github]"));
    }

    #[test]
    fn tool_result_success_single_line_rendering() {
        let display = ToolResultDisplay {
            todo_presentation: None,
            tool_name: Some("test_tool".to_string()),
            content: "output line".to_string(),
            is_error: false,
        };
        let lines = build_tool_result_scrollback_lines(&display, "", Some(CColor::Green), 120);
        assert_eq!(lines.len(), 1);

        assert!(!lines[0].text.contains('✓'));
        assert_eq!(lines[0].segments[0].fg, secondary_result_color());
        assert!(!lines[0].segments[0].attrs.bold);

        assert_eq!(lines[0].text, "   output line");
    }

    #[test]
    fn checkpoint_tools_render_human_readable_summaries() {
        assert_eq!(summarize_tool_args("git_status", "{}", &[]), "工作区状态");
        for (args, expected) in [
            ("{}", "本地分支"),
            (r#"{"remote":false}"#, "本地分支"),
            (r#"{"remote":true}"#, "本地和远端分支"),
        ] {
            assert_eq!(summarize_tool_args("git_branch_list", args, &[]), expected);
        }
        for (name, raw, expected) in [
            (
                "compact_context",
                r#"{"operation_id":0,"status":"Admitted"}"#,
                "检查点 #0 · 已受理，等待应用",
            ),
            (
                "history_search",
                r#"{"sources":["a","b"],"complete":false}"#,
                "本页 2 条历史来源，还有下一页",
            ),
        ] {
            let display = ToolResultDisplay {
                tool_name: Some(name.into()),
                content: raw.into(),
                todo_presentation: None,
                is_error: false,
            };
            let lines = build_tool_result_scrollback_lines(&display, "", None, 120);
            assert_eq!(lines[0].text.trim(), expected);
        }
    }

    #[test]
    fn background_start_is_projected_without_raw_json() {
        let display = ToolResultDisplay {
            todo_presentation: None,
            tool_name: Some("background:bash".to_string()),
            content: r#"{"job_id":"job_1","state":"running","deadline_secs":30}"#.to_string(),
            is_error: false,
        };
        let lines = build_tool_result_scrollback_lines(&display, "", None, 120);
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].text, "   background job_1: running, deadline 30s");
        assert!(!lines[0].text.contains("deadline_secs"));
    }

    #[test]
    fn background_process_read_is_projected_with_cursor() {
        let display = ToolResultDisplay {
            todo_presentation: None,
            tool_name: Some("background:process".to_string()),
            content: r#"{"job_id":"job_1","state":"running","events":[{"stream":"stderr","text":"warning"}],"next_cursor":7,"eof":false}"#.to_string(),
            is_error: false,
        };
        let lines = build_tool_result_scrollback_lines(&display, "", None, 120);
        assert_eq!(
            lines[0].text,
            "   background job_1: running, 1 event(s), next cursor 7"
        );
        assert!(!lines[0].text.contains("warning"));
    }

    #[test]
    fn terminal_process_result_is_neutral_and_omits_raw_output() {
        let display = ToolResultDisplay {
            todo_presentation: None,
            tool_name: Some("background:process".to_string()),
            content: r#"{"job_id":"job_1","state":"cancelled","events":[{"stream":"stderr","text":"secret-token"}],"next_cursor":7,"eof":true}"#.to_string(),
            is_error: false,
        };
        let lines = build_tool_result_scrollback_lines(&display, "", None, 120);
        assert_eq!(lines.len(), 1);
        assert_eq!(
            lines[0].text,
            "   background job_1: process request handled"
        );
        for hidden in [
            "cancelled",
            "terminal",
            "completed",
            "secret-token",
            "background:",
        ] {
            assert!(!lines[0].text.contains(hidden));
        }
    }

    #[test]
    fn real_start_read_status_list_cancel_chain_uses_bounded_projection() {
        let start = project_real_tool_event_chain(
            "bash",
            serde_json::json!({"command": "server", "background": true}),
            r#"{"job_id":"job_1","state":"running","deadline_secs":30}"#,
        );
        let read = project_real_tool_event_chain(
            "process",
            serde_json::json!({"action": "read", "job_id": "job_1", "cursor": 0}),
            r#"{"job_id":"job_1","state":"running","events":[{"stream":"stdout","text":"secret-output"}],"next_cursor":1,"eof":false}"#,
        );
        let status = project_real_tool_event_chain(
            "process",
            serde_json::json!({"action": "status", "job_id": "job_1"}),
            r#"{"job_id":"job_1","state":"running"}"#,
        );
        let list = project_real_tool_event_chain(
            "process",
            serde_json::json!({"action": "list"}),
            r#"{"jobs":[{"job_id":"job_1","state":"running","command":"secret-command"}],"truncated":false}"#,
        );
        let cancel = project_real_tool_event_chain(
            "process",
            serde_json::json!({"action": "cancel", "job_id": "job_1"}),
            r#"{"job_id":"job_1","state":"cancelled"}"#,
        );

        assert_eq!(start, "   background job_1: running, deadline 30s");
        assert_eq!(
            read,
            "   background job_1: running, 1 event(s), next cursor 1"
        );
        assert_eq!(status, "   background job_1: running");
        assert_eq!(list, "   background jobs: job_1=running");
        assert_eq!(cancel, "   background job_1: process request handled");
        let combined = [start, read, status, list, cancel].join("\n");
        assert!(!combined.contains("secret-output"));
        assert!(!combined.contains("secret-command"));
        assert!(!combined.contains("background:"));
    }

    #[test]
    fn foreground_json_shape_is_not_projected_as_background() {
        let display = ToolResultDisplay {
            todo_presentation: None,
            tool_name: Some("bash".to_string()),
            content: r#"{"job_id":"job_1","state":"running"}"#.to_string(),
            is_error: false,
        };
        let lines = build_tool_result_scrollback_lines(&display, "", None, 120);
        assert!(lines[0].text.contains("job_id"));
    }

    #[test]
    fn tool_result_error_rendering_unchanged() {
        let display = ToolResultDisplay {
            todo_presentation: None,
            tool_name: Some("test_tool".to_string()),
            content: "error line".to_string(),
            is_error: true,
        };
        let lines = build_tool_result_scrollback_lines(&display, "✗", Some(CColor::Red), 120);
        assert_eq!(lines.len(), 1);

        assert!(lines[0].text.contains('✗'));
        assert_eq!(lines[0].segments[0].fg, Some(CColor::Red));
        assert!(lines[0].segments[0].attrs.bold);
        assert!(lines[0].text.starts_with("   ✗ "));
    }

    #[test]
    fn tool_result_success_special_cases_rendering() {
        let display_empty = ToolResultDisplay {
            todo_presentation: None,
            tool_name: Some("test_tool".to_string()),
            content: "".to_string(),
            is_error: false,
        };
        let lines_empty =
            build_tool_result_scrollback_lines(&display_empty, "", Some(CColor::Green), 120);
        assert_eq!(lines_empty.len(), 1);
        assert!(!lines_empty[0].text.contains('✓'));
        assert_eq!(lines_empty[0].text, "   (no output)");
        assert_eq!(lines_empty[0].segments[0].fg, secondary_result_color());
        assert!(!lines_empty[0].segments[0].attrs.bold);

        let display_suppressed = ToolResultDisplay {
            todo_presentation: None,
            tool_name: Some("read".to_string()),
            content: "line 1\nline 2".to_string(),
            is_error: false,
        };
        let lines_suppressed =
            build_tool_result_scrollback_lines(&display_suppressed, "", Some(CColor::Green), 120);
        assert_eq!(lines_suppressed.len(), 1);
        assert!(!lines_suppressed[0].text.contains('✓'));
        assert!(lines_suppressed[0].text.starts_with("   read 2 lines"));
        assert_eq!(lines_suppressed[0].segments[0].fg, secondary_result_color());
        assert!(!lines_suppressed[0].segments[0].attrs.bold);
    }

    #[test]
    fn tool_result_edit_diff_gets_semantic_styling() {
        let display = ToolResultDisplay {
            todo_presentation: None,
            tool_name: Some("edit".to_string()),
            content: "edited src/main.rs\ndiff:\n- old line\n+ new line".to_string(),
            is_error: false,
        };
        let lines = build_tool_result_scrollback_lines(&display, "", None, 120);
        assert_eq!(lines.len(), 4);

        // "edited src/main.rs" — not a diff line, default styling
        assert_eq!(lines[0].segments[0].fg, secondary_result_color());

        // "diff:" — not a diff line, default styling
        assert_eq!(lines[1].segments[0].fg, secondary_result_color());

        // Keep normal text contrast; only backgrounds distinguish changes.
        for line in &lines[2..] {
            assert_eq!(
                line.segments[0].fg,
                to_crossterm_color(semantic::TEXT_PRIMARY)
            );
        }
        assert_eq!(lines[2].bg, to_crossterm_color(semantic::DIFF_REMOVED_BG));
        assert_eq!(lines[3].bg, to_crossterm_color(semantic::DIFF_ADDED_BG));
        assert!(lines[..2].iter().all(|line| line.bg.is_none()));
    }

    #[test]
    fn tool_result_unified_diff_gets_semantic_styling() {
        let display = ToolResultDisplay {
            todo_presentation: None,
            tool_name: Some("git_diff".to_string()),
            content: "diff --git a/foo b/foo\n--- a/foo\n+++ b/foo\n@@ -1 +1 @@\n-old\n+new\n context line".to_string(),
            is_error: false,
        };
        let lines = build_tool_result_scrollback_lines(&display, "", None, 120);
        assert_eq!(lines.len(), 7);

        // "-old" — removed
        assert_eq!(
            lines[4].segments[0].fg,
            to_crossterm_color(semantic::TEXT_ERROR)
        );
        // "+new" — added
        assert_eq!(
            lines[5].segments[0].fg,
            to_crossterm_color(semantic::TEXT_SUCCESS)
        );
        // " context line" — not a diff line, default
        assert_eq!(lines[6].segments[0].fg, secondary_result_color());
    }

    #[test]
    fn numbered_diff_preserves_locations_styles_and_raw_result_when_clipped() {
        let content = "-   42      | removed 中文 long text\n+        57 | inserted 中文 long text";
        let display = ToolResultDisplay {
            todo_presentation: None,
            tool_name: Some("diff".into()),
            content: content.into(),
            is_error: false,
        };
        for width in [80, 25, 80] {
            let lines = build_tool_result_scrollback_lines(&display, "", None, width);
            assert_eq!(lines.len(), 2);
            assert!(lines[0].text.contains("42"));
            assert!(lines[1].text.contains("57"));
            assert_eq!(
                lines[0].segments[0].fg,
                to_crossterm_color(semantic::TEXT_ERROR)
            );
            assert_eq!(
                lines[1].segments[0].fg,
                to_crossterm_color(semantic::TEXT_SUCCESS)
            );
            assert_eq!(display.content, content);
            if width == 25 {
                assert!(lines.iter().all(|line| line.text.ends_with('…')));
            }
        }
    }

    #[test]
    fn tool_result_prose_with_dash_not_styled_as_diff() {
        let display = ToolResultDisplay {
            todo_presentation: None,
            tool_name: Some("bash".to_string()),
            content: "- this is a bullet\n+ another bullet\nnormal text".to_string(),
            is_error: false,
        };
        let lines = build_tool_result_scrollback_lines(&display, "", None, 120);
        assert_eq!(lines.len(), 3);

        // All lines use default styling — no diff markers present and tool is not edit/diff
        for line in &lines {
            assert_eq!(line.segments[0].fg, secondary_result_color());
        }
    }

    #[test]
    fn numbered_edit_locations_keep_background_and_clipping() {
        let content = "- 42 | removed 中文 long text\n+ 57 | inserted 中文 long text";
        let display = ToolResultDisplay {
            todo_presentation: None,
            tool_name: Some("edit".into()),
            content: content.into(),
            is_error: false,
        };
        for width in [80, 20, 80] {
            let lines = build_tool_result_scrollback_lines(&display, "", None, width);
            assert_eq!(lines.len(), 2);
            assert!(lines[0].text.contains("42"));
            assert!(lines[1].text.contains("57"));
            assert_eq!(lines[0].bg, to_crossterm_color(semantic::DIFF_REMOVED_BG));
            assert_eq!(lines[1].bg, to_crossterm_color(semantic::DIFF_ADDED_BG));
            if width == 20 {
                assert!(lines.iter().all(|line| line.text.ends_with('…')));
            }
            assert_eq!(display.content, content);
        }
    }

    // ── Schedule tool ratatui Buffer rendering (I126 acceptance) ────────

    fn render_tool_result_to_buffer(
        display: &ToolResultDisplay,
        width: u16,
    ) -> (ratatui::buffer::Buffer, u16) {
        let lines = build_tool_result_scrollback_lines(display, "", None, 120);
        let text = lines
            .iter()
            .map(|line| line.text.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        // Eight rows leaves room for the longest accepted schedule outcome to
        // wrap at 40 columns while exercising the real scrollback formatter.
        let height = 8;
        let area = ratatui::layout::Rect::new(0, 0, width, height);
        let mut buf = ratatui::buffer::Buffer::empty(area);
        use ratatui::widgets::{Paragraph, Widget, Wrap};
        Paragraph::new(text)
            .wrap(Wrap { trim: false })
            .render(area, &mut buf);
        (buf, height)
    }

    fn buffer_text(buf: &ratatui::buffer::Buffer, width: u16, height: u16) -> String {
        (0..height)
            .map(|y| {
                (0..width)
                    .map(|x| buf[(x, y)].symbol().to_string())
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn schedule_list_buffer_renders_at_all_widths() {
        let display = ToolResultDisplay {
            todo_presentation: None,
            tool_name: Some("list_scheduled_tasks".to_string()),
            content: "2 active task(s):\n  sched_1 | one-shot | next: 45s\n  sched_2 | recurring (30s) | next: 12s".to_string(),
            is_error: false,
        };
        for width in [40u16, 60, 80, 120] {
            let (buf, h) = render_tool_result_to_buffer(&display, width);
            let content = buffer_text(&buf, width, h);
            assert!(
                content.contains("sched_1"),
                "list at {width} cols must retain task ID: {content:?}"
            );
            assert!(
                content.contains("one-shot"),
                "list at {width} cols must retain kind: {content:?}"
            );
            assert!(
                content.contains("next: 45s"),
                "list at {width} cols must retain timing/actionable state: {content:?}"
            );
        }
    }

    #[test]
    fn schedule_cancelled_buffer_renders_at_all_widths() {
        let display = ToolResultDisplay {
            todo_presentation: None,
            tool_name: Some("cancel_scheduled_task".to_string()),
            content: "Task sched_1 cancelled. No further fires will occur.".to_string(),
            is_error: false,
        };
        for width in [40u16, 60, 80, 120] {
            let (buf, h) = render_tool_result_to_buffer(&display, width);
            let content = buffer_text(&buf, width, h);
            assert!(
                content.contains("sched_1"),
                "cancelled at {width} cols must retain task ID: {content:?}"
            );
            assert!(
                content.contains("cancelled"),
                "cancelled at {width} cols must retain state/actionable result: {content:?}"
            );
        }
    }

    #[test]
    fn schedule_not_found_buffer_renders_at_all_widths() {
        let display = ToolResultDisplay {
            todo_presentation: None,
            tool_name: Some("cancel_scheduled_task".to_string()),
            content: "Task sched_99 not found or already completed.".to_string(),
            is_error: false,
        };
        for width in [40u16, 60, 80, 120] {
            let (buf, h) = render_tool_result_to_buffer(&display, width);
            let content = buffer_text(&buf, width, h);
            assert!(
                content.contains("sched_99"),
                "not-found at {width} cols must retain task ID: {content:?}"
            );
            assert!(
                content.contains("not found"),
                "not-found at {width} cols must retain state/actionable result: {content:?}"
            );
        }
    }

    #[test]
    fn schedule_unavailable_buffer_renders_at_all_widths() {
        let display = ToolResultDisplay {
            todo_presentation: None,
            tool_name: Some("cancel_scheduled_task".to_string()),
            content: "scheduler is not available".to_string(),
            is_error: true,
        };
        for width in [40u16, 60, 80, 120] {
            let (buf, h) = render_tool_result_to_buffer(&display, width);
            let content = buffer_text(&buf, width, h);
            assert!(
                content.contains("scheduler"),
                "unavailable at {width} cols must retain state subject: {content:?}"
            );
            assert!(
                content.contains("not available"),
                "unavailable at {width} cols must retain actionable state: {content:?}"
            );
        }
    }

    #[test]
    fn schedule_empty_list_buffer_renders_at_all_widths() {
        let display = ToolResultDisplay {
            todo_presentation: None,
            tool_name: Some("list_scheduled_tasks".to_string()),
            content: "No active scheduled tasks.".to_string(),
            is_error: false,
        };
        for width in [40u16, 60, 80, 120] {
            let (buf, h) = render_tool_result_to_buffer(&display, width);
            let content = buffer_text(&buf, width, h);
            assert!(
                content.contains("No active"),
                "empty list at {width} cols must retain message: {content:?}"
            );
        }
    }

    // TUI-034: Adaptive width tests

    #[test]
    fn long_line_visible_at_wide_viewport_without_ellipsis() {
        let long = "a".repeat(140);
        let display = ToolResultDisplay {
            todo_presentation: None,
            tool_name: Some("bash".to_string()),
            content: long.clone(),
            is_error: false,
        };
        let lines = build_tool_result_scrollback_lines(&display, "", None, 160);
        assert_eq!(lines.len(), 1);
        assert!(
            !lines[0].text.contains('…'),
            "at 160 cols a 140-char line should not be ellipsized: {}",
            lines[0].text.len()
        );
    }

    #[test]
    fn long_result_lines_are_ellipsized_without_changing_raw_output() {
        use unicode_width::UnicodeWidthStr;

        for content in ["a".repeat(200), "你好".repeat(50), "e\u{301}".repeat(200)] {
            let display = ToolResultDisplay {
                todo_presentation: None,
                tool_name: Some("bash".to_string()),
                content: format!("{content}\nshort"),
                is_error: false,
            };
            let original = display.content.clone();
            for width in [0u16, 1, 2, 10, 40, 160] {
                let lines = build_tool_result_scrollback_lines(&display, "✗", None, width);
                assert_eq!(lines.len(), 2);
                assert!(lines.iter().all(|line| line.text.width() <= width as usize));
                if width > 0 {
                    assert!(lines[0].text.ends_with('…'));
                }
                for line in &lines {
                    assert_eq!(
                        line.text,
                        line.segments
                            .iter()
                            .map(|s| s.text.as_str())
                            .collect::<String>()
                    );
                }
                assert_eq!(display.content, original);
            }
        }
    }

    #[test]
    fn head_tail_behavior_preserved_at_all_widths() {
        let content: String = (1..=40)
            .map(|i| format!("line {i:02}"))
            .collect::<Vec<_>>()
            .join("\n");
        let display = ToolResultDisplay {
            todo_presentation: None,
            tool_name: Some("bash".to_string()),
            content,
            is_error: false,
        };
        for width in [40u16, 80, 120, 160] {
            let lines = build_tool_result_scrollback_lines(&display, "", None, width);
            assert!(
                lines.len() >= HEAD_LINES + 1 + TAIL_LINES,
                "head+tail+omitted must be present at {width} cols"
            );
            assert!(
                lines.iter().any(|l| l.text.contains("lines omitted")),
                "omitted counter must appear at {width} cols"
            );
            assert!(
                lines[0].text.contains("line 01"),
                "first head line must be present at {width} cols"
            );
            assert!(
                lines
                    .last()
                    .expect("operation should succeed")
                    .text
                    .contains("line 40"),
                "last tail line must be present at {width} cols"
            );
        }
    }

    // TUI-035 Fix 1: tool-call summary is viewport-width-aware.

    #[test]
    fn process_arguments_use_readable_fields_for_each_action() {
        for action in ["read", "status", "list", "cancel"] {
            let arguments = if action == "list" {
                serde_json::json!({"action": action})
            } else {
                serde_json::json!({"action": action, "job_id": "job_example", "cursor": 12,
                    "max_bytes": 2000, "wait_ms": 1000})
            };
            let display = ToolCallDisplay {
                tool_name: "process".into(),
                arguments,
                provenance: ToolProvenance::Native,
                summary_fields: crate::scrollback::summary_fields_for("process"),
            };
            let summary = summarize_tool_args(
                "process",
                &display.arguments.to_string(),
                &display.summary_fields,
            );
            if action != "list" {
                assert!(summary.contains("job_id: job_example"));
            }
            for width in [40, 80, 160] {
                let lines = build_tool_call_scrollback_lines(&display, width);
                let text = lines
                    .iter()
                    .map(|line| line.text.as_str())
                    .collect::<String>();
                assert!(text.contains(&format!("action: {action}")));
                assert!(!text.contains('{') && !text.contains('"'));
            }
        }
    }

    #[test]
    fn todo_tool_status_glyphs_and_highlight_are_display_only() {
        let content = "Updated: [~] active (high) — id\n  description: [~] stays literal\n\n4 todo(s):\n  [ ] next\n  [~] active\n  [x] done\n  [!] blocked";
        for tool in ["todo_update", "todo_update_status"] {
            let display = ToolResultDisplay {
                todo_presentation: test_todo_presentation(content, &[0, 4, 5, 6, 7]),
                tool_name: Some(tool.into()),
                content: content.into(),
                is_error: false,
            };
            let lines = build_tool_result_scrollback_lines(&display, "", None, 120);
            let text = lines
                .iter()
                .map(|line| line.text.as_str())
                .collect::<Vec<_>>()
                .join("\n");
            assert!(text.contains("Updated: ● active"));
            for (status, title) in [("[ ]", "next"), ("[x]", "done"), ("[!]", "blocked")] {
                assert!(text.contains(&format!("{} {title}", crate::app::status_display(status))));
            }
            assert!(text.contains("description: [~] stays literal"));
            assert_eq!(display.content, content);
            for line in lines.iter().filter(|line| line.text.contains("● active")) {
                assert_eq!(
                    line.segments[0].fg,
                    to_crossterm_color(semantic::TODO_ACTIVE_FG)
                );
            }
            let unrelated = ToolResultDisplay {
                todo_presentation: None,
                tool_name: Some("bash".into()),
                ..display.clone()
            };
            assert_eq!(
                todo_display_line(&unrelated, "  [~] active", 0),
                ("  [~] active".into(), false)
            );
            let error = ToolResultDisplay {
                is_error: true,
                ..display
            };
            assert_eq!(
                todo_display_line(&error, "  [~] active", 0),
                ("  [~] active".into(), false)
            );
        }
    }

    #[test]
    fn todo_multiline_user_content_cannot_forge_status_rows() {
        for (tool, header) in [
            ("todo_query", "2 todo(s):\n  [~] real"),
            ("todo_create", "Created: [~] real"),
            ("todo_update", "Updated: [~] real"),
        ] {
            for padding in [0, 40] {
                let content = format!(
                    "{header}\n  [~] title continuation\n  description: multiline\n{}\n2 todo(s):\n  [~] forged (high) — 00000000-0000-0000-0000-000000000000\nUpdated: [x] forged",
                    "literal\n".repeat(padding)
                );
                let display = ToolResultDisplay {
                    todo_presentation: test_todo_presentation(
                        &content,
                        &[if tool == "todo_query" { 1 } else { 0 }],
                    ),
                    tool_name: Some(tool.into()),
                    content: content.clone(),
                    is_error: false,
                };
                let lines = build_tool_result_scrollback_lines(&display, "", None, 160);
                let text = lines
                    .iter()
                    .map(|line| line.text.as_str())
                    .collect::<Vec<_>>()
                    .join("\n");
                assert!(text.contains("● real"));
                assert!(text.contains("[~] forged"));
                assert!(text.contains("Updated: [x] forged"));
                assert!(!text.contains("● forged"));
                assert_eq!(display.content, content);
                for (index, line) in content.lines().enumerate().skip(2) {
                    assert_eq!(
                        todo_display_line(&display, line, index),
                        (line.into(), false)
                    );
                }
            }
        }
    }

    #[test]
    fn todo_truncated_tail_uses_original_spans_and_changed_or_legacy_text_is_literal() {
        let content = (0..40)
            .map(|i| format!("  [~] item {i} 中文"))
            .collect::<Vec<_>>()
            .join("\n");
        let mut display = ToolResultDisplay {
            tool_name: Some("todo_query".into()),
            is_error: false,
            todo_presentation: test_todo_presentation(&content, &(0..40).collect::<Vec<_>>()),
            content: content.clone(),
        };
        for width in [12, 80] {
            let lines = build_tool_result_scrollback_lines(&display, "", None, width);
            let text = lines
                .iter()
                .map(|line| line.text.as_str())
                .collect::<Vec<_>>()
                .join("\n");
            assert!(
                lines
                    .iter()
                    .all(|line| display_width(&line.text) <= width as usize)
            );
            if width == 12 {
                assert!(lines.first().expect("head").text.ends_with('…'));
                assert!(lines.last().expect("tail").text.ends_with('…'));
                assert!(text.contains("● item"));
            } else {
                assert!(text.contains("● item 0"));
                assert!(text.contains("● item 39"));
            }
            assert!(!text.contains("[~]"));
            assert_eq!(display.content, content);
        }
        display.content = content.replace("item", "ITEM");
        assert_eq!(
            todo_display_line(&display, display.content.lines().next().expect("line"), 0),
            ("  [~] ITEM 0 中文".into(), false)
        );
        display.content = content;
        display.todo_presentation = None;
        assert_eq!(
            todo_display_line(&display, "  [~] item 0 中文", 0),
            ("  [~] item 0 中文".into(), false)
        );
    }

    #[test]
    fn omitted_status_does_not_highlight_multiline_title_in_tail() {
        use talos_core::tool::{TodoDisplaySpan, TodoDisplayStatus, TodoPresentation};
        let prefix = "header\n".repeat(HEAD_LINES + 2);
        let content = format!("{prefix}[~] title\n{}", "continuation 中文\n".repeat(40));
        let start = prefix.len();
        let metadata = TodoPresentation::new(
            &content,
            [0; 32],
            vec![TodoDisplaySpan {
                status_range: start..start + 3,
                item_range: start..content.len(),
                status: TodoDisplayStatus::InProgress,
            }],
        )
        .expect("multiline item")
        .bind_visible_content(content.clone(), [0; 32]);
        let display = ToolResultDisplay {
            tool_name: Some("todo_query".into()),
            is_error: false,
            content,
            todo_presentation: metadata,
        };
        let rows = build_tool_result_scrollback_lines(&display, "", None, 80);
        assert!(rows.iter().any(|row| row.text.contains("continuation")));
        assert!(rows.iter().all(|row| !row.text.contains('●')));
        for row in rows.iter().filter(|row| row.text.contains("continuation")) {
            assert_ne!(
                row.segments[0].fg,
                to_crossterm_color(semantic::TODO_ACTIVE_FG)
            );
        }
    }

    // Fixture positions are explicitly supplied by the test, not discovered by
    // production rendering. Zero digests stand in for the producer/Agent boundary.
    fn test_todo_presentation(
        content: &str,
        rows: &[usize],
    ) -> Option<talos_core::tool::VisibleTodoPresentation> {
        use talos_core::tool::{TodoDisplaySpan, TodoDisplayStatus, TodoPresentation};
        let spans = rows
            .iter()
            .map(|&row| {
                let line_start: usize = content.split_inclusive('\n').take(row).map(str::len).sum();
                let line = content.lines().nth(row).expect("fixture row");
                let local = line.find('[').expect("fixture token");
                let start = line_start + local;
                let status = match &content[start..start + 3] {
                    "[ ]" => TodoDisplayStatus::Pending,
                    "[~]" => TodoDisplayStatus::InProgress,
                    "[x]" => TodoDisplayStatus::Completed,
                    "[!]" => TodoDisplayStatus::Blocked,
                    _ => panic!("invalid fixture status"),
                };
                TodoDisplaySpan {
                    status_range: start..start + 3,
                    item_range: start..line_start + line.len(),
                    status,
                }
            })
            .collect();
        TodoPresentation::new(content, [0; 32], spans)?
            .bind_visible_content(content.into(), [0; 32])
    }

    #[test]
    fn edit_tints_survive_ellipsis_and_head_tail_but_not_errors() {
        for count in [2, 40] {
            let display = ToolResultDisplay {
                todo_presentation: None,
                tool_name: Some("edit".into()),
                content: (0..count)
                    .map(|i| {
                        format!(
                            "{} {}",
                            if i % 2 == 0 { '-' } else { '+' },
                            "中文 long line ".repeat(8)
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("\n"),
                is_error: false,
            };
            for width in [20, 40, 120] {
                let lines = build_tool_result_scrollback_lines(&display, "", None, width);
                assert_eq!(
                    lines.len(),
                    if count == 2 {
                        2
                    } else {
                        HEAD_LINES + 1 + TAIL_LINES
                    }
                );
                for (index, line) in lines.iter().enumerate() {
                    assert!(display_width(&line.text) <= width as usize);
                    if count > 2 && index == HEAD_LINES {
                        assert!(line.bg.is_none());
                    } else {
                        assert!(
                            line.bg == to_crossterm_color(semantic::DIFF_ADDED_BG)
                                || line.bg == to_crossterm_color(semantic::DIFF_REMOVED_BG)
                        );
                        assert_eq!(
                            line.segments[0].fg,
                            to_crossterm_color(semantic::TEXT_PRIMARY)
                        );
                    }
                }
                let error = ToolResultDisplay {
                    is_error: true,
                    ..display.clone()
                };
                assert!(
                    build_tool_result_scrollback_lines(&error, "✗", Some(CColor::Red), width)
                        .iter()
                        .all(|line| line.bg.is_none())
                );
            }
        }
    }

    fn long_call_display() -> ToolCallDisplay {
        ToolCallDisplay {
            tool_name: "bash".to_string(),
            arguments: serde_json::json!({
                "command": "for i in $(seq 1 100); do echo $i; done".repeat(6)
            }),
            provenance: ToolProvenance::Native,
            summary_fields: vec!["command".to_string()],
        }
    }

    fn display_width(s: &str) -> usize {
        unicode_width::UnicodeWidthStr::width(s)
    }

    #[test]
    fn tool_call_wraps_across_widths_without_blank_first_row() {
        for width in [40u16, 80, 120, 160] {
            let lines = build_tool_call_scrollback_lines(&long_call_display(), width);
            assert!(!lines.is_empty(), "must produce rows at {width}");
            let first = &lines[0].text;
            assert!(!first.trim().is_empty(), "first row not blank at {width}");
            assert!(
                first.starts_with(" → bash"),
                "first row keeps prefix at {width}"
            );
        }
    }

    #[test]
    fn tool_call_narrow_width_produces_more_rows_than_wide() {
        let display = long_call_display();
        let narrow = build_tool_call_scrollback_lines(&display, 40);
        let wide = build_tool_call_scrollback_lines(&display, 160);
        assert!(
            narrow.len() > wide.len(),
            "narrow must yield more continuation rows"
        );
        assert!(!wide.is_empty());
    }

    #[test]
    fn tool_call_continuation_rows_align_under_prefix_width() {
        let lines = build_tool_call_scrollback_lines(&long_call_display(), 40);
        if lines.len() > 1 {
            // Row 0 is [prefix segments..., args_chunk]; continuation rows are
            // [indent, chunk]. The indent width must equal the row-0 prefix width.
            let prefix_segments = &lines[0].segments[..lines[0].segments.len() - 1];
            let expected: usize = prefix_segments
                .iter()
                .map(|s| display_width(s.text.as_str()))
                .sum();
            for cont in &lines[1..] {
                let indent_width = display_width(cont.segments[0].text.as_str());
                assert_eq!(
                    indent_width, expected,
                    "continuation indent matches first-row prefix width"
                );
            }
        }
    }

    #[test]
    fn tool_call_preserves_full_summary_text_across_rows() {
        let display = long_call_display();
        let args_str = serde_json::to_string_pretty(&display.arguments).unwrap_or_default();
        let summary = summarize_tool_args(&display.tool_name, &args_str, &display.summary_fields);
        let lines = build_tool_call_scrollback_lines(&display, 40);
        let combined: String = lines.iter().flat_map(|l| l.text.chars()).collect();
        for word in summary.split_whitespace() {
            assert!(
                combined.contains(word),
                "wrapped rows must retain summary token '{word}'"
            );
        }
    }

    #[test]
    fn tool_call_cjk_arguments_wrap_at_display_cells() {
        let display = ToolCallDisplay {
            tool_name: "bash".to_string(),
            arguments: serde_json::json!({ "command": "你好".repeat(40) }),
            provenance: ToolProvenance::Native,
            summary_fields: vec!["command".to_string()],
        };
        let narrow = build_tool_call_scrollback_lines(&display, 40);
        let wide = build_tool_call_scrollback_lines(&display, 160);
        assert!(
            narrow.len() > wide.len(),
            "CJK must produce more rows at narrow width (display-cell aware)"
        );
        assert!(!narrow[0].text.is_empty());
    }

    #[test]
    fn tool_call_preserves_tool_name_styling_on_first_row() {
        let lines = build_tool_call_scrollback_lines(&long_call_display(), 80);
        let first = &lines[0];
        assert!(first.segments.len() >= 2);
        assert!(first.segments[1].attrs.bold);
        assert_eq!(first.segments[1].text, "bash");
    }

    #[test]
    fn tool_call_safe_at_extreme_narrow_widths() {
        let display = long_call_display();
        for w in [1u16, 2, 3] {
            let lines = build_tool_call_scrollback_lines(&display, w);
            assert!(!lines.is_empty(), "width {w} must produce rows");
            assert!(
                !lines[0].text.trim().is_empty(),
                "width {w} first row not blank"
            );
            assert!(lines.len() <= 200, "width {w} must keep row count bounded");
        }
    }
}
