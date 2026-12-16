//! Windows execution-level acceptance evidence for I170 / TOOL-023-C.
//!
//! These tests deliberately exercise the public production `BashTool::execute` path. On Windows
//! that path constructs and supervises `powershell.exe` through the same command builder used by
//! the product. Process-global environment mutation is confined to this integration-test process,
//! serialized by one lock, and restored by an unwind-safe guard.

#![cfg(windows)]

use std::env;
use std::ffi::OsString;
use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, Instant};

use talos_core::tool::AgentTool;
use talos_tools::BashTool;
use tokio::sync::Mutex;

static ENVIRONMENT_LOCK: Mutex<()> = Mutex::const_new(());

const LD_PRELOAD_SENTINEL: &str = "talos-i170-parent-ld-preload";
const DYLD_INSERT_LIBRARIES_SENTINEL: &str = "talos-i170-parent-dyld-insert-libraries";

const NORMAL_COMMAND: &str = r#"Write-Output "stdout-ok"; [Console]::Error.WriteLine("stderr-ok"); (Get-Location).Path; exit 7"#;
const TIMEOUT_COMMAND: &str = r#"Write-Output "before-timeout"; Write-Output "direct-child-pid=$PID"; Start-Sleep -Seconds 10; Write-Output "after-timeout""#;

struct EnvironmentRestore {
    original: Vec<(&'static str, Option<OsString>)>,
}

impl EnvironmentRestore {
    fn set(values: &[(&'static str, &'static str)]) -> Self {
        let original = values
            .iter()
            .map(|(name, _)| (*name, env::var_os(name)))
            .collect();

        for (name, value) in values {
            // SAFETY: this integration-test process serializes every environment mutation in this
            // file through ENVIRONMENT_LOCK. The guard restores all original states before the lock
            // is released, including variables that were originally absent.
            unsafe {
                env::set_var(name, value);
            }
        }

        Self { original }
    }
}

impl Drop for EnvironmentRestore {
    fn drop(&mut self) {
        for (name, value) in &self.original {
            // SAFETY: EnvironmentRestore is dropped while ENVIRONMENT_LOCK is still held. This
            // unwind-safe cleanup restores the exact pre-test state before another test can mutate
            // the process environment.
            unsafe {
                match value {
                    Some(value) => env::set_var(name, value),
                    None => env::remove_var(name),
                }
            }
        }
    }
}

fn test_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn checked_out_head() -> String {
    let output = Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(test_dir())
        .output()
        .expect("failed to read the checked-out Git Head");
    assert!(
        output.status.success(),
        "git rev-parse HEAD failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout)
        .expect("git rev-parse HEAD returned non-UTF-8 output")
        .trim()
        .to_owned()
}

fn captured_output(content: &str) -> &str {
    content.split_once('\n').map_or(content, |(_, body)| body)
}

fn parse_direct_child_pid(content: &str) -> u32 {
    captured_output(content)
        .lines()
        .find_map(|line| line.strip_prefix("direct-child-pid="))
        .and_then(|value| value.trim().parse().ok())
        .expect("timeout walkthrough must record the direct PowerShell child PID")
}

fn direct_shell_child_is_gone(pid: u32) -> bool {
    let probe = format!(
        "if (Get-Process -Id {pid} -ErrorAction SilentlyContinue) {{ exit 1 }} else {{ exit 0 }}"
    );
    Command::new("powershell.exe")
        .args([
            "-NoLogo",
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            &probe,
        ])
        .status()
        .is_ok_and(|status| status.success())
}

fn runner_value(name: &str) -> String {
    env::var(name).unwrap_or_else(|_| "<unset>".to_owned())
}

#[tokio::test]
async fn windows_private_entries_do_not_prevent_exec_or_powershell() {
    let executable = env::current_exe().expect("test executable");
    const TEST: &str = "windows_private_entries_do_not_prevent_exec_or_powershell";
    const STAGE: &str = "TALOS_I379_STAGE";
    let has_entry =
        |name: &str, value: &str| env::vars_os().any(|(key, val)| key == name && val == value);
    match env::var(STAGE).as_deref() {
        Ok("host") => {}
        Ok("child") => {
            assert!(!env::vars_os().any(|(key, _)| key == "=ExitCode"));
            assert!(has_entry("=Z:", r"Z:\work"));
            assert!(has_entry("TALOS_I379_NORMAL", "a=b"));
            println!("child-environment-verified");
            return;
        }
        _ => {
            // Launch a disposable host with a raw Windows environment block.
            // A private name cannot be set portably with std::env::set_var.
            let _environment_lock = ENVIRONMENT_LOCK.lock().await;
            let mut host = tokio::process::Command::new(&executable);
            host.kill_on_drop(true)
                .args(["--exact", TEST, "--nocapture"])
                .env(STAGE, "host")
                .env("=ExitCode", "37")
                .env("=Z:", r"Z:\work")
                .env("TALOS_I379_NORMAL", "a=b");
            let host = tokio::time::timeout(Duration::from_secs(60), host.output())
                .await
                .expect("isolated host timed out")
                .expect("run isolated host");
            assert!(host.status.success(), "{host:?}");
            assert!(String::from_utf8_lossy(&host.stdout).contains("both-tools-verified"));
            return;
        }
    }

    let check_parent = || {
        assert!(has_entry("=ExitCode", "37"));
        assert!(has_entry("=Z:", r"Z:\work"));
        assert!(has_entry("TALOS_I379_NORMAL", "a=b"));
    };
    check_parent();
    let exec = talos_tools::ExecTool::new(test_dir());
    let result = exec
        .execute(serde_json::json!({
            "command": executable,
            "args": ["--exact", TEST, "--nocapture"],
            "env": { (STAGE): "child" }
        }))
        .await;
    assert!(!result.is_error, "{}", result.content);
    assert!(result.content.contains("child-environment-verified"));
    check_parent();

    let shell = BashTool::new(test_dir())
        .execute(serde_json::json!({ "command": "Write-Output $env:TALOS_I379_NORMAL" }))
        .await;
    assert!(!shell.is_error, "{}", shell.content);
    assert!(captured_output(&shell.content).contains("a=b"));
    check_parent();
    println!("both-tools-verified");
}

#[tokio::test]
async fn windows_exec_rejects_malformed_overrides_before_launch() {
    let _environment_lock = ENVIRONMENT_LOCK.lock().await;
    let exec = talos_tools::ExecTool::new(test_dir());
    for (name, value) in [
        ("=ExitCode", "37"),
        ("", "empty"),
        ("A=B", "invalid"),
        ("A\0B", "invalid"),
        ("VALID", "a\0b"),
    ] {
        let result = exec
            .execute(serde_json::json!({
                "command": "cmd.exe",
                "args": ["/d", "/c", "exit 0"],
                "env": { (name): value }
            }))
            .await;
        assert!(result.is_error);
        assert!(result.content.contains("process start: NotStarted"));
        assert!(result.content.contains("invalid name or NUL"));
    }
}

#[tokio::test]
async fn windows_both_command_tools_retain_large_stream_heads_tails_and_failure() {
    let _environment_lock = ENVIRONMENT_LOCK.lock().await;
    let script = r#"[Console]::Out.Write('OUT_HEAD' + ('x' * 1100000) + 'OUT_TAIL'); [Console]::Error.Write('ERR_HEAD' + ('y' * 1100000) + 'ERR_TAIL'); exit 17"#;
    let shell = BashTool::new(test_dir());
    let exec = talos_tools::ExecTool::new(test_dir());
    let shell_result = shell.execute(serde_json::json!({"command":script})).await;
    let exec_result = exec
        .execute(serde_json::json!({
            "command":"powershell.exe",
            "args":["-NoLogo","-NoProfile","-NonInteractive","-Command",script]
        }))
        .await;
    for (result, status, lost) in [
        (shell_result, "[exit 17]", 51440),
        (exec_result, "exit_code: 17", 1067248),
    ] {
        assert!(result.is_error);
        let body = result
            .content
            .split_once("\nstdout (")
            .expect("stdout section")
            .1;
        let (out, err) = body.split_once("\n\nstderr (").expect("stderr section");
        assert!(out.contains("OUT_HEAD") && out.contains("OUT_TAIL"));
        assert!(err.contains("ERR_HEAD") && err.contains("ERR_TAIL"));
        assert_eq!(
            body.matches(&format!("{lost} bytes lost during capture"))
                .count(),
            2
        );
        assert!(result.content.contains(status));
    }
}

#[tokio::test]
async fn windows_spawned_powershell_child_cannot_observe_dangerous_parent_environment() {
    let _environment_lock = ENVIRONMENT_LOCK.lock().await;
    let original = [
        ("LD_PRELOAD", env::var_os("LD_PRELOAD")),
        (
            "DYLD_INSERT_LIBRARIES",
            env::var_os("DYLD_INSERT_LIBRARIES"),
        ),
    ];

    {
        let _restore = EnvironmentRestore::set(&[
            ("LD_PRELOAD", LD_PRELOAD_SENTINEL),
            ("DYLD_INSERT_LIBRARIES", DYLD_INSERT_LIBRARIES_SENTINEL),
        ]);

        let tool = BashTool::new(test_dir());
        let command = r#"$names = @('LD_PRELOAD','DYLD_INSERT_LIBRARIES'); foreach ($name in $names) { $value = [Environment]::GetEnvironmentVariable($name); if ($null -eq $value) { Write-Output "$name=<missing>" } else { Write-Output "$name=$value" } }"#;
        let result = tool
            .execute(serde_json::json!({ "command": command }))
            .await;

        assert!(
            !result.is_error,
            "production PowerShell child failed: {}",
            result.content
        );
        assert!(result.content.contains("LD_PRELOAD=<missing>"));
        assert!(result.content.contains("DYLD_INSERT_LIBRARIES=<missing>"));
        assert!(!result.content.contains(LD_PRELOAD_SENTINEL));
        assert!(!result.content.contains(DYLD_INSERT_LIBRARIES_SENTINEL));

        assert_eq!(
            env::var("LD_PRELOAD").expect("operation should succeed"),
            LD_PRELOAD_SENTINEL
        );
        assert_eq!(
            env::var("DYLD_INSERT_LIBRARIES").expect("operation should succeed"),
            DYLD_INSERT_LIBRARIES_SENTINEL
        );

        println!("I170_ENV_ISOLATION production_path=BashTool::execute");
        println!("I170_ENV_ISOLATION child_LD_PRELOAD=<missing>");
        println!("I170_ENV_ISOLATION child_DYLD_INSERT_LIBRARIES=<missing>");
        println!("I170_ENV_ISOLATION parent_LD_PRELOAD={LD_PRELOAD_SENTINEL}");
        println!(
            "I170_ENV_ISOLATION parent_DYLD_INSERT_LIBRARIES={DYLD_INSERT_LIBRARIES_SENTINEL}"
        );
        println!("I170_ENV_ISOLATION locking=process-local-static-async-mutex");
        println!("I170_ENV_ISOLATION cleanup=drop-guard-restores-present-or-absent-state");
    }

    for (name, expected) in original {
        assert_eq!(
            env::var_os(name),
            expected,
            "{name} was not restored to its pre-test state"
        );
    }
}

#[tokio::test]
async fn windows_direct_powershell_walkthrough_records_exact_head_and_timeout_evidence() {
    let event_sha = runner_value("GITHUB_SHA");
    let head = checked_out_head();
    if let Ok(expected_head) = env::var("I170_EXPECTED_HEAD") {
        assert_eq!(
            head, expected_head,
            "walkthrough must execute on the workflow's exact checked-out Head"
        );
    }

    println!("I170_WALKTHROUGH exact_head={head}");
    println!("I170_WALKTHROUGH event_sha={event_sha}");
    println!("I170_WALKTHROUGH runner_os={}", runner_value("RUNNER_OS"));
    println!(
        "I170_WALKTHROUGH runner_name={}",
        runner_value("RUNNER_NAME")
    );
    println!("I170_WALKTHROUGH image_os={}", runner_value("ImageOS"));
    println!(
        "I170_WALKTHROUGH image_version={}",
        runner_value("ImageVersion")
    );

    let working_dir = test_dir();
    let tool = BashTool::new(working_dir.clone());
    let normal = tool
        .execute(serde_json::json!({ "command": NORMAL_COMMAND }))
        .await;
    let normal_output = captured_output(&normal.content);
    let expected_cwd = working_dir.to_string_lossy().to_ascii_lowercase();

    assert!(normal.is_error, "exit 7 must be surfaced as a tool error");
    assert!(normal_output.contains("stdout-ok"));
    assert!(normal_output.contains("stderr-ok"));
    assert!(normal_output.ends_with("[exit 7]"));
    assert!(
        normal_output
            .to_ascii_lowercase()
            .contains(expected_cwd.as_str()),
        "PowerShell did not report the configured working directory: {}",
        normal.content
    );

    println!("I170_WALKTHROUGH normal_command={NORMAL_COMMAND}");
    println!("I170_WALKTHROUGH normal_stdout=stdout-ok");
    println!("I170_WALKTHROUGH normal_stderr=stderr-ok");
    println!(
        "I170_WALKTHROUGH normal_cwd={}",
        working_dir.to_string_lossy()
    );
    println!("I170_WALKTHROUGH normal_exit_code=7");
    println!("I170_WALKTHROUGH normal_result_begin");
    println!("{}", normal.content);
    println!("I170_WALKTHROUGH normal_result_end");

    let timeout_tool = BashTool::new(working_dir).with_timeout(Duration::from_secs(2));
    let started = Instant::now();
    let timeout = timeout_tool
        .execute(serde_json::json!({ "command": TIMEOUT_COMMAND }))
        .await;
    let elapsed = started.elapsed();
    let timeout_output = captured_output(&timeout.content);

    assert!(timeout.is_error);
    assert!(timeout_output.contains("before-timeout"));
    assert!(timeout_output.contains("[timeout]"));
    assert!(
        !timeout_output.lines().any(|line| line == "after-timeout"),
        "after-timeout appeared as completed command output: {}",
        timeout.content
    );
    assert!(
        elapsed < Duration::from_secs(6),
        "timeout walkthrough exceeded the bounded deadline: {elapsed:?}"
    );

    let direct_child_pid = parse_direct_child_pid(&timeout.content);
    assert!(
        direct_shell_child_is_gone(direct_child_pid),
        "direct PowerShell child {direct_child_pid} remained alive after BashTool returned"
    );

    println!("I170_WALKTHROUGH timeout_command={TIMEOUT_COMMAND}");
    println!("I170_WALKTHROUGH timeout_partial_output=before-timeout");
    println!("I170_WALKTHROUGH timeout_marker=[timeout]");
    println!(
        "I170_WALKTHROUGH timeout_elapsed_ms={}",
        elapsed.as_millis()
    );
    println!("I170_WALKTHROUGH timeout_after_output_observed=false");
    println!("I170_WALKTHROUGH timeout_direct_child_pid={direct_child_pid}");
    println!("I170_WALKTHROUGH timeout_direct_child_cleaned=true");
    println!("I170_WALKTHROUGH timeout_result_begin");
    println!("{}", timeout.content);
    println!("I170_WALKTHROUGH timeout_result_end");
    println!(
        "I170_WALKTHROUGH residual=Talos kills and waits for the direct shell child on timeout, but does not currently guarantee termination of the full descendant process tree created by the shell."
    );
}
