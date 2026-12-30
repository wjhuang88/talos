//! I440. Use isolated test hosts so neither the user's console nor the
//! test runner's environment is changed. Python and Node are test producers.
use super::windows_foreground::{CommandStartState, OwnedCommandExecutor};
use crate::BashTool;
use crate::bash_tool::native_text::NativeText;
use serde_json::json;
use std::path::Path;
use std::time::Duration;
use talos_core::tool::{AgentTool, ToolCleanupOwner, ToolCleanupReceipt};
use windows_sys::Win32::System::Threading::DETACHED_PROCESS;

const HOST: &str = "TALOS_I440_TEST_HOST";
const TIMEOUT: Duration = Duration::from_secs(15);
const SUFFIXES: [&str; 4] = [
    "",
    " 2>&1",
    " | Select-Object -Last 6",
    " 2>&1 | Select-Object -Last 6",
];

#[tokio::test]
async fn native_text_defaults() {
    const TEST: &str =
        "process_boundary::windows_launch_command_tests::native_defaults::native_text_defaults";
    if let Ok(kind) = std::env::var(HOST) {
        assert!(super::console_window().is_null());
        let root = tempfile::tempdir().expect("test directory");
        let cwd = root.path();
        let shell = BashTool::new(cwd.into()).with_timeout(TIMEOUT);
        let inherited = std::env::var_os("PYTHONIOENCODING");
        if kind == "clean" {
            assert!(inherited.is_none());
            matrix(&shell).await;
            verify_policy(&shell, cwd).await;
            diagnostics(&shell).await;
            truncation(&shell).await;
        } else {
            assert_eq!(inherited.as_deref(), Some(std::ffi::OsStr::new(&kind)));
            inherited_calls(&shell, &kind).await;
        }
        assert_eq!(inherited, std::env::var_os("PYTHONIOENCODING"));
        let receipt = shell.cleanup_receipt().expect("owned shell");
        receipt.seal();
        receipt.wait(TIMEOUT).await.expect("no jobs remain");
        println!("I440 detached {kind} complete");
        return;
    }
    for kind in ["clean", "gbk:replace", "utf-8"] {
        let mut host = tokio::process::Command::new(std::env::current_exe().expect("test binary"));
        host.kill_on_drop(true)
            .creation_flags(DETACHED_PROCESS)
            .args(["--exact", TEST, "--nocapture"])
            .env(HOST, kind)
            .env_remove("PYTHONUTF8")
            .env_remove("PYTHONIOENCODING");
        if kind != "clean" {
            host.env("PYTHONIOENCODING", kind);
        }
        let output = tokio::time::timeout(Duration::from_secs(240), host.output())
            .await
            .expect("bounded detached host")
            .expect("start detached host");
        let log = String::from_utf8_lossy(&output.stdout);
        print!("{log}");
        assert!(
            output.status.success() && log.contains(&format!("I440 detached {kind} complete")),
            "{log}\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

async fn run(shell: &BashTool, source: &str, scope: &str) -> (i32, String, String) {
    let input = json!({"command":source});
    let profile = shell.permission_profile(&input);
    assert_eq!(profile.len(), 2, "{source}");
    assert!(
        profile[1]
            .resource
            .as_deref()
            .expect("scope")
            .starts_with(&format!("powershell:{scope}:exact:")),
        "{profile:?}"
    );
    // Never append a status probe to the invocation under test.
    let (result, steps) = talos_sandbox::observe_command_steps(shell.execute(input)).await;
    assert_eq!(steps.len(), 1, "{}", result.content);
    let step = &steps[0];
    let exit = step.exit_code.expect("completed");
    assert_eq!(result.is_error, exit != 0, "{}", result.content);
    assert_eq!(
        &result.content[step.stderr.end..],
        format!("PowerShell (native exit: unknown) [exit {exit}]")
    );
    assert_eq!(step.lost, [0, 0]);
    (
        exit,
        result.content[step.stdout.clone()].into(),
        result.content[step.stderr.clone()].into(),
    )
}

const DEFAULT: &str = "private-utf-8:PYTHONIOENCODING=utf-8";
const UTF8: &str = "private-utf-8";
const GBK: &str = "private-gbk";

async fn matrix(shell: &BashTool) {
    let version = shell
        .execute(json!({"command":"$PSVersionTable.PSVersion.ToString()"}))
        .await;
    let ps = version
        .content
        .lines()
        .find(|s| s.starts_with("5.1."))
        .expect("Windows PowerShell 5.1");
    println!("I440 Windows PowerShell {ps}");
    for (encoding, scope) in [("", DEFAULT), ("utf-8", UTF8), ("gbk", GBK)] {
        for (both, native) in [(false, 0), (true, 0), (false, 7), (true, 7)] {
            let env = if encoding.is_empty() {
                String::new()
            } else {
                format!("$env:PYTHONIOENCODING = '{encoding}'\n")
            };
            let error = if both {
                "print(s*3,file=sys.stderr); "
            } else {
                ""
            };
            for suffix in SUFFIXES {
                let source = format!(
                    "{env}$code = 'import sys; s=chr(20013)+chr(25991); print(s*2,flush=True); {error}sys.exit({native})'\npython -B -S -c $code{suffix}"
                );
                let (outer, out, err) = run(shell, &source, scope).await;
                println!(
                    "I440 {scope} both={both} native={native} suffix={suffix:?} outer={outer} out={out:?} err={err:?}"
                );
                assert_eq!(out.trim(), "中文中文");
                assert_eq!(err.contains("中文中文中文"), both);
                assert!(!err.contains('�'));
                // 5.1 can fail the pipeline on a merged error even at native 0.
                let merged_error = both && suffix.contains("2>&1");
                assert_eq!(err.contains("NativeCommandError"), merged_error);
                assert_eq!(outer, i32::from(native != 0 || merged_error));
            }
        }
    }
    for suffix in SUFFIXES {
        let source = format!(
            "node -e 'let s=String.fromCodePoint(20013,25991);console.log(s.repeat(2));console.error(s.repeat(3))'{suffix}"
        );
        let (outer, out, err) = run(shell, &source, UTF8).await;
        assert_eq!(out.trim(), "中文中文");
        assert!(err.contains("中文中文中文") && !err.contains('�'), "{err}");
        assert_eq!(outer, i32::from(suffix.contains("2>&1")));
    }
    println!("I440 Node text, all four routes passed");
}

async fn inherited_calls(shell: &BashTool, kind: &str) {
    let (scope, other) = if kind.starts_with("gbk") {
        (GBK, "utf-8")
    } else {
        (UTF8, "gbk")
    };
    for suffix in SUFFIXES {
        // C2 A9 is also valid UTF-8. A raw GBK result must still read 漏.
        let source = format!(
            "python -B -S -c 'import sys; print(chr(28431)); print(sys.stderr.encoding,file=sys.stderr)'{suffix}"
        );
        let (outer, out, err) = run(shell, &source, scope).await;
        assert_eq!(outer, i32::from(suffix.contains("2>&1")));
        assert_eq!(out.trim(), "漏");
        assert!(
            err.contains(kind.split(':').next().expect("codec")),
            "{err}"
        );
        let changed = format!("$env:PYTHONIOENCODING='{other}'; {source}");
        let (_, out, err) = run(shell, &changed, if other == "gbk" { GBK } else { UTF8 }).await;
        assert_eq!(out.trim(), "漏");
        assert!(err.contains(other), "{err}");
    }
}

async fn diagnostics(shell: &BashTool) {
    for suffix in SUFFIXES {
        let source =
            format!("$env:PYTHONIOENCODING='gbk'; & '.\\不存在\\python.exe' app.py{suffix}");
        let (outer, _, err) = run(shell, &source, GBK).await;
        assert_eq!(outer, 1);
        assert!(err.contains("不存在"), "{err}");
    }
    println!("I440 PowerShell launch diagnostics readable");
}

async fn truncation(shell: &BashTool) {
    // One ASCII byte on each side splits both GBK cuts.
    let source = "$env:PYTHONIOENCODING='gbk'; python -B -S -c 'import sys; s=chr(65)+chr(20013)*600000+chr(66); sys.stdout.write(s); sys.stderr.write(s)'";
    let (result, steps) =
        talos_sandbox::observe_command_steps(shell.execute(json!({"command":source}))).await;
    assert!(!result.is_error);
    assert_eq!(steps.len(), 1);
    let step = &steps[0];
    assert_eq!(step.lost, [151428, 151428]);
    let half = "中".repeat(262143);
    for (name, range) in [("stdout", &step.stdout), ("stderr", &step.stderr)] {
        let expected = format!(
            "A{half}\n[{name} truncated at 1048576 bytes] [151428 bytes lost during capture]\n{half}B\n"
        );
        assert!(
            result.content[range.clone()] == expected,
            "wrong {name} boundaries"
        );
    }
    println!("I440 GBK capture, 151428 bytes lost per stream at whole characters");
}

async fn verify_policy(shell: &BashTool, cwd: &Path) {
    let source =
        "python -B -S -c 'import sys; print(sys.stdin.read()==str()); print(sys.stdout.encoding)'";
    let (outer, out, _) = run(shell, source, DEFAULT).await;
    assert_eq!(outer, 0);
    assert_eq!(out, "True\nutf-8\n");
    let input = json!({"command":source});
    let profile = shell.permission_profile(&input);
    let explicit = json!({"command":source,"native_output_encoding":"utf-8"});
    let forced = shell.permission_profile(&explicit);
    assert_eq!(profile[0], forced[0]);
    assert_ne!(profile[1], forced[1]);
    assert!(
        forced[1]
            .resource
            .as_deref()
            .expect("explicit")
            .contains(":native-utf-8:exact:")
    );
    let other = tempfile::tempdir().expect("other cwd");
    assert_ne!(
        profile[1],
        BashTool::new(other.path().into()).permission_profile(&input)[1]
    );
    let bg = shell.permission_profile(&json!({"command":source, "background":true}));
    assert!(
        bg[1]
            .resource
            .as_deref()
            .expect("background")
            .starts_with("background:")
    );
    let mixed = "python -B -S -c 'import os; print(len(os.getenv(''PYTHONIOENCODING'',str())))'; Write-Output done";
    let input = json!({"command":mixed});
    assert_eq!(shell.permission_profile(&input).len(), 1);
    assert!(shell.execute(input).await.content.contains("\n0\ndone\n"));

    // Simulate approval under an inherited UTF-8 declaration before this
    // clean environment snapshot. No process may start under a new policy.
    let owner = OwnedCommandExecutor::default();
    let failed = owner
        .operation()
        .execute_powershell(
            "python -B -S -c 'open(''unexpected'',''w'')'",
            NativeText::Utf8,
            cwd,
            TIMEOUT,
            8192,
            Default::default(),
        )
        .await
        .expect_err("policy changed");
    assert_eq!(failed.start_state, CommandStartState::NotStarted);
    assert!(failed.message.contains("policy changed"));
    assert!(!cwd.join("unexpected").exists());
    owner.seal();
    owner.wait(TIMEOUT).await.expect("rejected launch cleanup");
    let timed = shell
        .execute(json!({
            "command":"python -B -S -c 'import time; time.sleep(30)'","timeout_secs":1
        }))
        .await;
    assert!(timed.is_error && timed.content.ends_with("[timeout]"));
    println!("I440 EOF, exact permissions, mixed script, environment guard and timeout passed");
}
