//! #1557. Only synthetic output reaches the Windows CI log. The exact shell
//! invocation, the status probe and the object observation are separate runs.
use super::windows_foreground::OwnedCommandExecutor;
use serde_json::{Value, json};
use std::path::Path;
use std::time::Duration;
use talos_core::tool::{AgentTool, ToolCleanupOwner, ToolCleanupReceipt};
use windows_sys::Win32::System::Threading::{CREATE_NO_WINDOW, DETACHED_PROCESS};

const HOST: &str = "TALOS_I434_TEST_HOST";
const TIMEOUT: Duration = Duration::from_secs(15);

#[tokio::test]
async fn windows_powershell_native_pipeline() {
    const TEST: &str = "process_boundary::windows_launch_command_tests::native_pipeline::windows_powershell_native_pipeline";
    if std::env::var(HOST).as_deref() == Ok("detached") {
        assert!(
            super::console_window().is_null(),
            "expected a detached host"
        );
        let root = tempfile::tempdir().expect("fixture");
        matrix(root.path()).await;
        println!("I434 detached complete");
        return;
    }

    let mut host = tokio::process::Command::new(std::env::current_exe().expect("test executable"));
    host.kill_on_drop(true)
        .creation_flags(DETACHED_PROCESS)
        .args(["--exact", TEST, "--nocapture"])
        .env(HOST, "detached");
    let output = tokio::time::timeout(Duration::from_secs(240), host.output())
        .await
        .expect("bounded detached test host")
        .expect("start detached host");
    let log = String::from_utf8_lossy(&output.stdout);
    print!("{log}");
    assert!(
        output.status.success() && log.contains("I434 detached complete"),
        "{log}\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[tokio::test]
async fn powershell_utf8_preserves_attached_console() {
    const TEST: &str = "process_boundary::windows_launch_command_tests::native_pipeline::powershell_utf8_preserves_attached_console";
    let root = tempfile::tempdir().expect("fixture");
    if std::env::var(HOST).as_deref() == Ok("attached") {
        assert!(
            !super::console_window().is_null(),
            "expected a console window"
        );
        let page = std::env::var("TALOS_I440_PAGE").expect("fixture code page");
        check_isolation(root.path(), &page).await;
        println!("I434 attached complete");
        return;
    }

    for page in ["437", "936", "65001"] {
        attached_host(TEST, root.path(), page).await;
    }
}

async fn attached_host(test: &str, root: &Path, page: &str) {
    // CREATE_NO_WINDOW alone need not give the test a window handle. Use
    // Start-Process with redirection and Hidden for a new, hidden window.
    // Only the inner PowerShell sets its private fixture code page.
    const LAUNCH: &str = r#"
$ErrorActionPreference = 'Stop'
$command = '-NoLogo -NoProfile -NonInteractive -Command $ErrorActionPreference = ''Stop''; [Console]::OutputEncoding = [Text.Encoding]::GetEncoding([int]$env:TALOS_I440_PAGE); & $env:TALOS_I434_TEST_EXE --exact $env:TALOS_I434_TEST_NAME --nocapture; exit $LASTEXITCODE'
$p = Start-Process -FilePath (Join-Path $PSHOME 'powershell.exe') -ArgumentList $command -WindowStyle Hidden -RedirectStandardOutput attached.out -RedirectStandardError attached.err -PassThru
try {
    $null = $p.Handle
    if (!$p.WaitForExit(45000)) { $p.Kill(); throw 'Attached host timed out' }
    exit $p.ExitCode
} finally { $p.Dispose() }
"#;
    let mut launcher = tokio::process::Command::new("powershell.exe");
    launcher
        .current_dir(root)
        .kill_on_drop(true)
        .creation_flags(CREATE_NO_WINDOW)
        .env(HOST, "attached")
        .env(
            "TALOS_I434_TEST_EXE",
            std::env::current_exe().expect("test executable"),
        )
        .env("TALOS_I434_TEST_NAME", test)
        .env("TALOS_I440_PAGE", page)
        .env_remove("PYTHONUTF8")
        .env_remove("PYTHONIOENCODING")
        .args([
            "-NoLogo",
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            LAUNCH,
        ]);
    let output = tokio::time::timeout(Duration::from_secs(60), launcher.output())
        .await
        .expect("bounded console launcher")
        .expect("start console launcher");
    let log = std::fs::read(root.join("attached.out")).unwrap_or_default();
    let log = String::from_utf8_lossy(&log);
    print!("{log}");
    assert!(
        output.status.success() && log.contains("I434 attached complete"),
        "{log}\n{}\n{}",
        String::from_utf8_lossy(&output.stderr),
        String::from_utf8_lossy(&std::fs::read(root.join("attached.err")).unwrap_or_default())
    );
}

async fn check_isolation(cwd: &Path, page: &str) {
    let shell = crate::BashTool::new(cwd.into()).with_timeout(TIMEOUT);
    // A new shell for each sample avoids the Framework encoding cache.
    let check = async |phase: &str| {
        let result = shell
            .execute(json!({"command":"[Console]::OutputEncoding.CodePage"}))
            .await;
        assert!(
            !result.is_error && result.content.lines().any(|line| line == page),
            "{phase}: {}",
            result.content
        );
    };
    check("before").await;
    assert!(std::env::var_os("PYTHONIOENCODING").is_none());
    std::fs::write(
        cwd.join("wait.py"),
        r#"import sys, time, os
tag = sys.argv[1]
open('ready' + tag, 'w').close()
while not os.path.exists('done' + tag):
    time.sleep(0.02)
print(sys.stdout.encoding)
print(chr(20013)+chr(25991))
"#,
    )
    .expect("isolated producer");
    for (tag, prefix) in [("utf-8", ""), ("gbk", "$env:PYTHONIOENCODING='gbk'; ")] {
        let source = format!("{prefix}python -B -S wait.py {tag} | Select-Object -Last 2");
        let during = async {
            tokio::time::timeout(TIMEOUT, async {
                while !cwd.join(format!("ready{tag}")).exists() {
                    tokio::time::sleep(Duration::from_millis(20)).await;
                }
            })
            .await
            .expect("automatic child started");
            check("during automatic call").await;
            std::fs::write(cwd.join(format!("done{tag}")), "").expect("release producer");
        };
        let (result, ()) = tokio::join!(shell.execute(json!({"command":source})), during);
        assert!(
            !result.is_error && result.content.contains(&format!("\n{tag}\n中文\n")),
            "{}",
            result.content
        );
        check("after automatic call").await;
        assert!(std::env::var_os("PYTHONIOENCODING").is_none());
        println!("I440 CP{page} before/during/after automatic {tag}, text ok");
    }
    if page != "936" {
        return;
    }
    let source = "[Console]::OutputEncoding.CodePage; [IO.File]::WriteAllText('ready','x'); while (!(Test-Path -LiteralPath done)) { Start-Sleep -Milliseconds 20 }";
    let during = async {
        tokio::time::timeout(TIMEOUT, async {
            while !cwd.join("ready").exists() {
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        })
        .await
        .expect("explicit child started");
        check("during").await;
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
    check("after").await;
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
