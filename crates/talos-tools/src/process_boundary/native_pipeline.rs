//! #1557. Only synthetic output reaches the Windows CI log. The exact shell
//! invocation, the status probe and the object observation are separate runs.
use super::windows_foreground::OwnedCommandExecutor;
use serde_json::{Value, json};
use std::path::Path;
use std::time::Duration;
use talos_core::tool::{AgentTool, ToolCleanupOwner, ToolCleanupReceipt};
use windows_sys::Win32::System::Threading::{CREATE_NO_WINDOW, DETACHED_PROCESS};

const HOST: &str = "TALOS_I434_TEST_HOST";
const TEST: &str = "process_boundary::windows_launch_command_tests::native_pipeline::windows_powershell_native_pipeline";
const TIMEOUT: Duration = Duration::from_secs(15);

#[tokio::test]
async fn windows_powershell_native_pipeline() {
    let root = tempfile::tempdir().expect("fixture");
    let cwd = root.path();
    match std::env::var(HOST).as_deref() {
        Ok("detached") => {
            assert!(
                super::console_window().is_null(),
                "expected a detached host"
            );
            matrix(cwd).await;
            println!("I434 detached complete");
        }
        Ok("attached") => {
            check_isolation(cwd).await;
            println!("I434 attached complete");
        }
        _ => {
            // Give the attached test a private non-UTF-8 console. Only this
            // launcher sets its initial code page, never the CI runner.
            let exe = std::env::current_exe().expect("fixture path");
            let mut attached = tokio::process::Command::new("powershell.exe");
            attached.creation_flags(CREATE_NO_WINDOW)
                .env("TALOS_I434_TEST_EXE", &exe).env("TALOS_I434_TEST_NAME", TEST)
                .args(["-NoProfile","-NonInteractive","-Command",
                    "$ErrorActionPreference = 'Stop'; [Console]::OutputEncoding = [Text.Encoding]::GetEncoding(936); & $env:TALOS_I434_TEST_EXE --exact $env:TALOS_I434_TEST_NAME --nocapture; exit $LASTEXITCODE"]);
            let mut detached = tokio::process::Command::new(exe);
            detached
                .creation_flags(DETACHED_PROCESS)
                .args(["--exact", TEST, "--nocapture"]);
            for (mut host, stage, seconds) in
                [(attached, "attached", 60), (detached, "detached", 240)]
            {
                host.kill_on_drop(true).env(HOST, stage);
                let output = tokio::time::timeout(Duration::from_secs(seconds), host.output())
                    .await
                    .expect("bounded test host")
                    .expect("start test host");
                let log = String::from_utf8_lossy(&output.stdout);
                print!("{log}");
                assert!(
                    output.status.success() && log.contains(&format!("I434 {stage} complete")),
                    "{stage}: {log}\n{}",
                    String::from_utf8_lossy(&output.stderr)
                );
            }
        }
    }
}

async fn check_isolation(cwd: &Path) {
    let shell = crate::BashTool::new(cwd.into()).with_timeout(TIMEOUT);
    let check = async || {
        let result = shell
            .execute(json!({"command":"[Console]::OutputEncoding.CodePage"}))
            .await;
        assert!(
            !result.is_error && result.content.lines().any(|line| line == "936"),
            "{}",
            result.content
        );
    };
    check().await;
    let source = "[Console]::OutputEncoding.CodePage; [IO.File]::WriteAllText('ready','x'); while (!(Test-Path -LiteralPath done)) { Start-Sleep -Milliseconds 20 }";
    let during = async {
        tokio::time::timeout(TIMEOUT, async {
            while !cwd.join("ready").exists() {
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        })
        .await
        .expect("explicit child started");
        check().await;
        std::fs::write(cwd.join("done"), "").expect("release");
    };
    let (result, ()) = tokio::join!(
        shell.execute(json!({"command":source,"native_output_encoding":"utf-8"})),
        during
    );
    assert!(
        !result.is_error && result.content.lines().any(|line| line == "65001"),
        "{}",
        result.content
    );
    check().await;
    println!("I434 CP936 before/during/after, private child CP65001");
}

async fn matrix(cwd: &Path) {
    let owner = OwnedCommandExecutor::default();
    let shell = crate::BashTool::new(cwd.into()).with_timeout(TIMEOUT);
    let exec = crate::ExecTool::new(cwd.into()).with_timeout(TIMEOUT);
    let args = ["/d", "/c", "native.cmd"].map(str::to_owned);
    for (encoding, bytes) in [
        ("utf8", "中文".as_bytes()),
        ("gbk", &b"\xd6\xd0\xce\xc4"[..]),
    ] {
        let stdout = [b"O:".as_slice(), bytes, bytes, b"\r\n"].concat();
        let stderr = [b"E:".as_slice(), bytes, bytes, bytes, b"\r\n"].concat();
        std::fs::write(cwd.join("out.bin"), &stdout).expect("stdout");
        std::fs::write(cwd.join("err.bin"), &stderr).expect("stderr");
        for (both, exit) in [(false, 0), (true, 0), (false, 7), (true, 7)] {
            let err = if both { "type err.bin 1>&2\r\n" } else { "" };
            std::fs::write(
                cwd.join("native.cmd"),
                format!("@echo off\r\ntype out.bin\r\n{err}exit /b {exit}\r\n"),
            )
            .expect("native command");
            let raw = owner
                .operation()
                .execute_tool_command(
                    "cmd.exe",
                    &args,
                    cwd,
                    &Default::default(),
                    None,
                    TIMEOUT,
                    16384,
                    false,
                    Default::default(),
                )
                .await
                .expect("raw streams");
            assert!(!raw.timed_out && raw.status.code() == Some(exit));
            assert_eq!(raw.stdout.bytes(), stdout);
            assert_eq!(
                raw.stderr.bytes(),
                if both { stderr.as_slice() } else { &[] }
            );
            let direct = exec
                .execute(json!({"command":"cmd.exe", "args":args}))
                .await;
            assert_eq!(direct.is_error, exit != 0, "{}", direct.content);
            assert!(
                direct
                    .content
                    .lines()
                    .any(|s| s == format!("exit_code: {exit}"))
            );
            assert!(!direct.content.contains("native exit: unknown"));
            println!(
                "I434 producer={encoding} exec={exit} out={:02x?} err={:02x?}",
                raw.stdout.bytes(),
                raw.stderr.bytes()
            );

            for (merge, filter) in [(false, false), (true, false), (false, true), (true, true)] {
                let redirect = if merge { " 2>&1" } else { "" };
                let pipe = if filter {
                    " | Select-Object -Last 6"
                } else {
                    ""
                };
                let source = format!("cmd.exe /d /c native.cmd{redirect}{pipe}");
                let sample = Sample {
                    encoding,
                    both,
                    exit,
                    merge,
                    filter,
                };
                sample.observe(&shell, &source, "default").await;
                if encoding == "utf8" {
                    sample.observe(&shell, &source, "explicit").await;
                } else {
                    // Fixture-only matched control. The detached host has no
                    // console and its PowerShell child has a private one.
                    let control = format!(
                        "[Console]::OutputEncoding = [Text.Encoding]::GetEncoding(936)\n{source}"
                    );
                    sample.observe(&shell, &control, "cp936").await;
                }
            }
        }
    }
    owner.seal();
    owner.wait(TIMEOUT).await.expect("raw producer cleanup");
    for receipt in [shell.cleanup_receipt(), exec.cleanup_receipt()] {
        let receipt = receipt.expect("owned host");
        receipt.seal();
        receipt.wait(TIMEOUT).await.expect("tool cleanup");
    }
}

struct Sample {
    encoding: &'static str,
    both: bool,
    exit: i32,
    merge: bool,
    filter: bool,
}

impl Sample {
    async fn observe(&self, shell: &crate::BashTool, source: &str, mode: &str) {
        let run = async |command: &str| {
            let mut input = json!({"command":command});
            if mode == "explicit" {
                input["native_output_encoding"] = Value::from("utf-8");
            }
            let (result, steps) = talos_sandbox::observe_command_steps(shell.execute(input)).await;
            assert_eq!(steps.len(), 1, "{}", result.content);
            let step = &steps[0];
            let exit = step.exit_code.expect("shell completed");
            assert_eq!(result.is_error, exit != 0, "{}", result.content);
            assert_eq!(
                &result.content[step.stderr.end..],
                format!("PowerShell (native exit: unknown) [exit {exit}]")
            );
            (
                exit,
                result.content[step.stdout.clone()].to_owned(),
                result.content[step.stderr.clone()].to_owned(),
            )
        };

        let (outer, out, err) = run(source).await;
        let (_, probe, _) = run(&format!("{source}\n$ok = $?; $native = $LASTEXITCODE; [Console]::Out.WriteLine(('META ps={{0}} cp={{1}} ok={{2}} native={{3}}' -f $PSVersionTable.PSVersion,[Console]::OutputEncoding.CodePage,$ok,$native))")).await;
        let meta = probe
            .lines()
            .find(|line| line.starts_with("META "))
            .expect("status probe");
        // Observing objects introduces another pipe, so never use this run
        // to classify the original command's exit or byte streams.
        let (_, objects, _) = run(&format!(r#"{source} | ForEach-Object {{
            if ($_ -is [Management.Automation.ErrorRecord]) {{
                [Console]::Out.WriteLine(('ErrorRecord|{{0}}|{{1}}|{{2}}' -f $_.FullyQualifiedErrorId,$_.Exception.GetType().Name,$_.Exception.Message))
            }} else {{ [Console]::Out.WriteLine(($_.GetType().Name + '|' + $_)) }}
        }}"#)).await;
        println!(
            "I434 {} {mode} both={} merge={} filter={} {meta} outer={outer} objects={objects:?} out={out:?} err={err:?}",
            self.encoding, self.both, self.merge, self.filter
        );
        assert!(
            meta.starts_with("META ps=5.1.") && meta.ends_with(&format!("native={}", self.exit)),
            "{meta}"
        );
        assert!(meta.contains(&format!(
            "ok={} ",
            if outer == 0 { "True" } else { "False" }
        )));
        if self.exit != 0 {
            assert_eq!(outer, 1);
        } else if !(self.merge && self.both) {
            assert_eq!(outer, 0);
        }
        assert!(objects.contains("String|O:"));
        assert_eq!(
            objects.contains("ErrorRecord|NativeCommandError|RemoteException|E:"),
            self.merge && self.both
        );
        assert!(out.contains("O:"));
        let combined = format!("{out}{err}");
        assert_eq!(combined.contains("E:"), self.both);
        if mode == "explicit" {
            assert!(meta.contains(" cp=65001 "));
            assert!(out.contains("O:中文中文") && !combined.contains('�'));
            assert_eq!(combined.contains("E:中文中文中文"), self.both);
        }
        if mode == "cp936" {
            assert!(meta.contains(" cp=936 "));
        }
        if mode != "default" {
            assert!(objects.contains("String|O:中文中文"));
            assert_eq!(objects.contains("E:中文中文中文"), self.merge && self.both);
            if self.filter {
                assert!(out.contains("O:中文中文"));
            }
            if self.merge && self.both {
                assert!(combined.contains("E:中文中文中文"));
            }
        }
    }
}
