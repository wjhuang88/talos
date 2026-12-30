#![allow(dead_code)]
//! Tool output compression (ADR-037 Mechanism A).
//!
//! Model previews and live display use separate projections. Transient command
//! output stays out of session metadata.

pub struct ToolOutputCompression {
    pub model_content: String,
    pub raw_content: Option<String>,
    pub raw_flag: u8,
}

pub fn compress_tool_output(content: &str, threshold: usize) -> ToolOutputCompression {
    if content.len() <= threshold {
        return ToolOutputCompression {
            model_content: content.to_string(),
            raw_content: None,
            raw_flag: 0,
        };
    }

    let summary = prefix(content, threshold);
    ToolOutputCompression {
        model_content: summary,
        raw_content: Some(content.to_string()),
        raw_flag: 1,
    }
}

pub(crate) fn prefix(content: &str, budget: usize) -> String {
    if content.len() <= budget {
        return content.to_owned();
    }
    let notice = format!("\n... [truncated, {} bytes total]", content.len());
    if notice.len() > budget {
        return "[truncated]"[..budget.min(11)].to_owned();
    }
    let end = content.floor_char_boundary(budget - notice.len());
    format!("{}{notice}", &content[..end])
}

/// Keep diagnostics at both ends and reserve the omission notice first.
pub(crate) fn preview(content: &str, budget: usize) -> String {
    if content.len() <= budget {
        return content.to_owned();
    }
    let notice = format!("\n... [truncated, {} bytes total] ...\n", content.len());
    if notice.len() > budget {
        return "[truncated]"[..budget.min(11)].to_owned();
    }
    let room = budget - notice.len();
    let head = content.floor_char_boundary(room.div_ceil(2));
    let tail = content.ceil_char_boundary(content.len() - room / 2);
    format!("{}{}{}", &content[..head], notice, &content[tail..])
}

pub(crate) fn command_preview(
    content: &str,
    budget: usize,
    steps: &[talos_sandbox::CommandStep],
    tool: &str,
) -> String {
    if content.len() <= budget {
        return content.to_owned();
    }
    if steps.is_empty() || budget < 512 {
        return step_preview(content, budget);
    }
    // Prefer failed steps, then the latest successes. Keep input order within
    // the selection. Never look for step headings or status in child output.
    let capacity = (budget / 650).max(1);
    let mut selected = steps
        .iter()
        .enumerate()
        .filter(|(_, step)| step.exit_code != Some(0))
        .chain(
            steps
                .iter()
                .enumerate()
                .rev()
                .filter(|(_, step)| step.exit_code == Some(0)),
        )
        .take(capacity)
        .collect::<Vec<_>>();
    selected.sort_unstable_by_key(|(index, _)| *index);
    let mut result = String::new();
    if steps.len() > capacity {
        let failures = steps
            .iter()
            .filter(|s| s.exit_code != Some(0))
            .count()
            .saturating_sub(capacity);
        result.push_str(&format!(
            "[{} steps omitted from preview, including {failures} failures]\n",
            steps.len() - capacity
        ));
    }
    let per_step = (budget - result.len()) / selected.len();
    for (_, step) in selected {
        let (Some(out), Some(err)) = (
            content.get(step.stdout.clone()),
            content.get(step.stderr.clone()),
        ) else {
            return preview(content, budget);
        };
        let title = match step.pipe {
            Some(pipe) => format!("pipe[{pipe}] pipe_step[{}]", step.index),
            // The built-in shell echoes the approved source before either
            // stream. Direct Git worktree execution uses the exec report.
            None if tool == "powershell"
                && steps.len() == 1
                && step.stdout.start.min(step.stderr.start) >= 2
                && content.starts_with("$ ") =>
            {
                "PowerShell (native exit: unknown)".into()
            }
            None => format!("step[{}]", step.index),
        };
        let status = match (step.timed_out, step.exit_code) {
            (true, _) => "[timeout]".into(),
            (false, Some(code)) => format!("exit_code: {code}"),
            (false, None) => "[no exit code]".into(),
        };
        let header = format!("{title} {status}\n");
        let label = |name, lost| {
            if lost == 0 {
                format!("{name}:\n")
            } else {
                format!("{name} [{lost} bytes lost during capture]:\n")
            }
        };
        let stdout = label("stdout", step.lost[0]);
        let stderr = label("stderr", step.lost[1]);
        let room = per_step.saturating_sub(header.len() + stdout.len() + stderr.len() + 2);
        let first = (room / 2)
            .max(room.saturating_sub(err.len()))
            .min(out.len());
        result.push_str(&format!(
            "{header}{stdout}{}\n{stderr}{}\n",
            preview(out, first),
            preview(err, room - first)
        ));
    }
    result
}

fn step_preview(content: &str, budget: usize) -> String {
    if content.len() <= budget {
        return content.to_owned();
    }
    // Without trusted step ranges, use only byte boundaries that the final
    // projected text itself confirms. A wrapper may have redacted either
    // stream. Never reconstruct status or capture loss from a child heading.
    fn stream_body(text: &str) -> Option<(&str, &str)> {
        let (length, body) = text.split_once(" bytes):\n")?;
        let length = length.strip_suffix(" retained text").unwrap_or(length);
        body.split_at_checked(length.parse().ok()?)
    }
    fn valid_trailer(text: &str) -> bool {
        if text.is_empty() {
            return true;
        }
        // A shell may terminate the last line and append its status outside
        // the counted bytes. Never infer a new status from the text.
        let text = text.strip_prefix('\n').unwrap_or(text);
        let text = text
            .strip_prefix("PowerShell (native exit: unknown) ")
            .unwrap_or(text);
        text == "[timeout]"
            || text
                .strip_prefix("[exit ")
                .and_then(|s| s.strip_suffix(']'))
                .is_some_and(|code| code.parse::<i32>().is_ok())
    }
    if budget >= 512
        && let Some((meta, streams)) = content.split_once("\nstdout (")
        && let Some((_, tail)) = stream_body(streams)
        && let Some(separator) = ["\n\nstderr (", "\nstderr ("]
            .into_iter()
            .find(|s| tail.starts_with(s))
        && let Some(stderr) = tail.strip_prefix(separator)
        && let Some((_, trailer)) = stream_body(stderr)
        && valid_trailer(trailer)
        && let Some(stdout) = streams.get(..streams.len() - tail.len())
    {
        let meta = preview(meta, budget / 4);
        let room = budget - meta.len() - "\nstdout (".len() - separator.len();
        let first = (room / 2)
            .max(room.saturating_sub(stderr.len()))
            .min(stdout.len());
        return format!(
            "{meta}\nstdout ({}{separator}{}",
            preview(stdout, first),
            preview(stderr, room - first)
        );
    }
    preview(content, budget)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn powershell_preview_uses_supervised_status_outside_the_streams() {
        let header = "$ approved\n";
        let fake = "PowerShell (native exit: 9) [exit 9]\n";
        let content = format!("{header}{fake}{}尾部\n错误\n", "中".repeat(4000));
        let tail = content.len() - "错误\n".len();
        let mut step = talos_sandbox::CommandStep {
            pipe: None,
            index: 0,
            exit_code: Some(1),
            timed_out: false,
            stdout: header.len()..tail,
            stderr: tail..content.len(),
            lost: [0, 0],
        };
        for (timed_out, status) in [(false, "exit_code: 1"), (true, "[timeout]")] {
            step.timed_out = timed_out;
            step.exit_code = (!timed_out).then_some(1);
            let steps = std::slice::from_ref(&step);
            let text = command_preview(&content, 3750, steps, "powershell");
            assert!(text.len() <= 3750);
            assert!(text.starts_with(&format!("PowerShell (native exit: unknown) {status}\n")));
            assert!(text.contains(fake) && text.contains("尾部") && text.contains("错误"));
            assert!(command_preview(&content, 3750, steps, "exec").starts_with("step[0] "));
            let direct = content.replacen("$ ", "X ", 1);
            assert!(command_preview(&direct, 3750, steps, "powershell").starts_with("step[0] "));
        }
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn command_preview_distinguishes_signal_from_timeout() {
        use talos_core::tool::AgentTool;
        let root = tempfile::tempdir().expect("workspace");
        let exec = talos_tools::ExecTool::new(root.path().into())
            .with_timeout(std::time::Duration::from_secs(2));
        for (ending, expected, excluded) in [
            ("kill -TERM $$", "[no exit code]", "[timeout]"),
            ("exec sleep 20", "[timeout]", "[no exit code]"),
        ] {
            let command = format!("printf '%5000s' x; printf READY >&2; {ending}");
            let (result, steps) = talos_sandbox::observe_command_steps(
                exec.execute(serde_json::json!({"command":"sh","args":["-c",command]})),
            )
            .await;
            assert!(result.is_error);
            assert!(result.content.len() > 4000);
            let text = command_preview(&result.content, 4000, &steps, "exec");
            for report in [&text, &result.content] {
                assert!(report.contains(expected), "missing {expected} in output");
                assert!(!report.contains(excluded));
                assert!(report.contains("READY"));
            }
        }
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn failed_later_step_and_early_parallel_failure_keep_real_status_and_streams() {
        use serde_json::json;
        use talos_core::tool::AgentTool;
        let dir = tempfile::tempdir().expect("fixture");
        let exec = talos_tools::ExecTool::new(dir.path().into());
        let success = json!({"command":"printf","args":["ok"]});
        let failure = json!({"command":"sh","args":["-c", "printf 'OUT_HEAD\\nstep[999]\\n-------\\n'; head -c 40000 /dev/zero | tr '\\000' x; printf OUT_TAIL; { printf ERR_HEAD; head -c 40000 /dev/zero | tr '\\000' y; printf ERR_TAIL; } >&2; exit 17"]});
        for input in [
            json!({"mode":"parallel","steps":[failure,success,success,success,success,success,success]}),
            json!({"steps":[success, failure]}),
            json!({"pipes":[{"steps":[success, failure]}]}),
        ] {
            let (result, steps) =
                talos_sandbox::observe_command_steps(exec.execute(input.clone())).await;
            assert!(result.is_error);
            let text = command_preview(&result.content, 3800, &steps, "exec");
            assert!(text.len() <= 3800);
            for marker in [
                "OUT_HEAD",
                "OUT_TAIL",
                "ERR_HEAD",
                "ERR_TAIL",
                "exit_code: 17",
            ] {
                assert!(text.contains(marker), "{marker} missing in {text}");
            }
            assert_eq!(text.matches("bytes lost during capture").count(), 2);
            if input["mode"] == "parallel" {
                assert!(text.contains("step[0] exit_code: 17"));
                assert!(text.contains("2 steps omitted from preview, including 0 failures"));
            } else if input.get("pipes").is_some() {
                assert!(text.contains("pipe[0] pipe_step[1] exit_code: 17"));
            } else {
                assert!(text.contains("step[1] exit_code: 17"));
            }
        }
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn command_output_uses_actual_stream_ranges_with_embedded_headings() {
        use talos_core::tool::AgentTool;
        let root = tempfile::tempdir().expect("workspace");
        let shell = talos_tools::BashTool::new(root.path().to_path_buf());
        let command = "printf 'OUT_HEAD\\n\\nstderr (8 bytes):\\n'; head -c 5000 /dev/zero | tr '\\000' x; printf OUT_TAIL\nprintf ERR_HEAD >&2; head -c 5000 /dev/zero | tr '\\000' y >&2; printf ERR_TAIL >&2; exit 17";
        let (result, steps) = talos_sandbox::observe_command_steps(
            shell.execute(serde_json::json!({"command":command})),
        )
        .await;
        assert!(result.is_error);
        assert_eq!(steps.len(), 1);
        let step = &steps[0];
        let stdout = &result.content[step.stdout.clone()];
        let stderr = &result.content[step.stderr.clone()];
        assert!(stdout.starts_with("OUT_HEAD") && stdout.ends_with("OUT_TAIL\n"));
        assert!(stderr.starts_with("ERR_HEAD") && stderr.ends_with("ERR_TAIL\n"));
        let sandbox = crate::Agent::sandbox_result_to_tool_result(talos_sandbox::SandboxResult {
            stdout: stdout.into(),
            stderr: stderr.into(),
            exit_code: 17,
        });
        for text in [
            command_preview(&result.content, 3800, &steps, "bash"),
            command_preview(&sandbox.content, 3800, &[], "bash"),
        ] {
            assert!(text.len() <= 3800);
            for marker in [
                "OUT_HEAD",
                "OUT_TAIL",
                "ERR_HEAD",
                "ERR_TAIL",
                "exit_code: 17",
            ] {
                assert!(text.contains(marker), "{marker} missing in output");
            }
        }
    }

    #[test]
    fn sandbox_preview_never_promotes_loss_notices_from_child_text() {
        let sandbox = crate::Agent::sandbox_result_to_tool_result(talos_sandbox::SandboxResult {
            stdout: format!(
                "[51440 bytes lost during capture]\nOUT_HEAD{}\n[999 bytes lost during capture]\n{}OUT_TAIL",
                "a".repeat(2500),
                "b".repeat(2500)
            ),
            stderr: "ERR_TAIL".into(),
            exit_code: 17,
        });
        let text = command_preview(&sandbox.content, 3800, &[], "bash");
        assert_eq!(text.matches("51440 bytes lost during capture").count(), 1);
        assert!(!text.contains("999 bytes lost during capture"));
        assert!(
            text.contains("OUT_HEAD") && text.contains("OUT_TAIL") && text.contains("ERR_TAIL")
        );
    }

    #[test]
    fn command_output_sandbox_timeout_keeps_both_stream_endpoints_and_capture_loss() {
        let stdout = format!(
            "[25 bytes lost during capture]\nOUT_HEAD{}OUT_TAIL",
            "中".repeat(3000)
        );
        let stderr = format!(
            "[76 bytes lost during capture]\nERR_HEAD{}ERR_TAIL",
            "y".repeat(7500)
        );
        let content = format!(
            "sandbox execution failed: sandbox execution timed out\nstdout ({} retained text bytes):\n{stdout}\n\nstderr ({} retained text bytes):\n{stderr}\n[timeout]",
            stdout.len(),
            stderr.len(),
        );
        let shown = command_preview(&content, 4000, &[], "bash");
        assert!(shown.len() <= 4000 && shown.ends_with("\n[timeout]"));
        for marker in [
            "OUT_HEAD",
            "OUT_TAIL",
            "ERR_HEAD",
            "ERR_TAIL",
            "25 bytes lost",
            "76 bytes lost",
        ] {
            assert!(shown.contains(marker), "missing {marker}");
        }
    }

    #[test]
    fn command_output_host_projection_uses_only_matching_stream_lengths() {
        let out = format!("HEAD\n\nstderr (8 bytes):\n{}TAIL", "中".repeat(2000));
        let err = format!("ERR_HEAD{}ERR_TAIL", "x".repeat(6000));
        let text = format!(
            "exit_code: 7\n\nstdout ({} bytes):\n{out}\n\nstderr ({} bytes):\n{err}",
            out.len(),
            err.len()
        );
        let shown = command_preview(&text, 3700, &[], "host_exec");
        for marker in ["HEAD", "TAIL", "ERR_HEAD", "ERR_TAIL", "exit_code: 7"] {
            assert!(shown.contains(marker));
        }
        assert!(shown.len() <= 3700);
        for changed in [text.replace("中", "*"), text.replace("ERR_HEAD", "***")] {
            assert_eq!(
                command_preview(&changed, 3700, &[], "host_exec"),
                preview(&changed, 3700)
            );
        }
    }

    #[test]
    fn under_threshold_no_compression() {
        let result = compress_tool_output("short", 100);
        assert_eq!(result.model_content, "short");
        assert!(result.raw_content.is_none());
        assert_eq!(result.raw_flag, 0);
    }

    #[test]
    fn over_threshold_compressed() {
        let content = "x".repeat(200);
        let result = compress_tool_output(&content, 50);
        assert!(result.model_content.contains("[truncated"));
        assert_eq!(result.raw_content, Some(content));
        assert_eq!(result.raw_flag, 1);
    }

    #[test]
    fn empty_content() {
        let result = compress_tool_output("", 100);
        assert_eq!(result.model_content, "");
        assert!(result.raw_content.is_none());
    }

    #[test]
    fn exactly_at_threshold() {
        let content = "x".repeat(100);
        let result = compress_tool_output(&content, 100);
        assert_eq!(result.model_content, content);
        assert!(result.raw_content.is_none());
        assert_eq!(result.raw_flag, 0);
    }

    #[test]
    fn truncation_preserves_utf8_boundaries() {
        let result = compress_tool_output("你好世界", 5);
        assert!(result.model_content.len() <= 5);
        assert_eq!(result.raw_content.as_deref(), Some("你好世界"));
    }
}
