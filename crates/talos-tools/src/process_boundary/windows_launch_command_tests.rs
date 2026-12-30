use super::*;

#[cfg(feature = "shell")]
#[path = "native_defaults.rs"]
mod native_defaults;

#[cfg(feature = "shell")]
#[path = "native_pipeline.rs"]
mod native_pipeline;

#[cfg(feature = "shell")]
fn console_window() -> windows_sys::Win32::Foundation::HWND {
    // SAFETY: no arguments, inspect only the borrowed console window (ADR-134).
    unsafe { windows_sys::Win32::System::Console::GetConsoleWindow() }
}

// Exercise the production foreground and background adapters in an isolated
// console-less host. Only the fixture host uses DETACHED_PROCESS (ADR-134).
#[cfg(feature = "shell")]
#[tokio::test]
async fn console_visibility_in_command_hosts() {
    use std::time::Duration;
    use talos_core::tool::AgentTool;
    use windows_sys::Win32::System::Threading::DETACHED_PROCESS;
    use windows_sys::Win32::UI::WindowsAndMessaging::IsWindowVisible;

    const STAGE: &str = "TALOS_I384_CONSOLE_TEST";
    const TEST: &str =
        "process_boundary::windows_launch_command_tests::console_visibility_in_command_hosts";
    let executable = std::env::current_exe().expect("test executable");
    let args = ["--exact", TEST, "--nocapture"];
    let cwd = std::env::current_dir().expect("test workspace");
    let exec = crate::ExecTool::new(cwd.clone());

    let console = console_window();
    match std::env::var(STAGE).as_deref() {
        Ok("utf8") => {
            println!("原生输出");
            eprintln!("原生错误");
            return;
        }
        Ok("child") => {
            // SAFETY: a non-null borrowed window handle is queried only here.
            assert!(console.is_null() || unsafe { IsWindowVisible(console) } == 0);
            println!("console-child-out");
            eprintln!("console-child-err");
            return;
        }
        Ok("attached") => {
            assert!(!console.is_null(), "attached host lost its console");
            assert_eq!(
                format!("{console:p}"),
                std::env::var("TALOS_I384_PARENT").expect("parent window")
            );
            println!("attached-child-ok");
            return;
        }
        Ok("host") => assert!(console.is_null(), "host must have no console"),
        _ => {
            if !console.is_null() {
                let result = exec
                    .execute(serde_json::json!({
                        "command": executable, "args": args, "env": {(STAGE): "attached", "TALOS_I384_PARENT": format!("{console:p}")}
                    }))
                    .await;
                assert!(
                    !result.is_error && result.content.contains("attached-child-ok"),
                    "{}",
                    result.content
                );
            }
            let mut host = tokio::process::Command::new(executable);
            host.kill_on_drop(true)
                .creation_flags(DETACHED_PROCESS)
                .args(args)
                .env(STAGE, "host");
            let output = tokio::time::timeout(Duration::from_secs(60), host.output())
                .await
                .expect("host timeout")
                .expect("start isolated host");
            assert!(output.status.success(), "{output:?}");
            let log = String::from_utf8_lossy(&output.stdout);
            assert!(log.contains("console-host-ok") && log.contains("I419 candidate"));
            print!("{log}");
            return;
        }
    }

    let result = exec
        .execute(serde_json::json!({
            "command": executable, "args": args, "env": {(STAGE): "child"}
        }))
        .await;
    assert!(!result.is_error, "{}", result.content);
    assert!(result.content.contains("console-child-out"));
    assert!(result.content.contains("console-child-err"));
    assert!(result.content.contains("exit_code: 0"));

    redirected_powershell_bytes(&executable, TEST).await;
    assert_eq!(std::env::var(STAGE).as_deref(), Ok("host"));

    let shell = crate::BashTool::new(cwd.clone())
        .execute(serde_json::json!({
            "command": "Write-Output 'ps-out'; [Console]::Error.WriteLine('ps-err'); exit 17"
        }))
        .await;
    let body = shell.content.split_once('\n').expect("command echo").1;
    assert!(shell.is_error && body.contains("[exit 17]"), "{body}");
    assert!(body.contains("ps-out") && body.contains("ps-err"), "{body}");

    let launched = Box::new(WindowsBackgroundLauncher::new(
        executable
            .to_str()
            .expect("test executable path")
            .to_owned(),
        args.into_iter().map(str::to_owned).collect(),
        cwd,
        std::collections::BTreeMap::from([(STAGE.to_owned(), "child".to_owned())]),
    ))
    .launch()
    .await
    .expect("launch background fixture");
    let mut events = launched.events;
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let status = tokio::time::timeout(Duration::from_secs(15), async {
        while let Some(event) = events.recv().await {
            match event {
                BackgroundProcessEvent::Output(chunk) => match chunk.stream {
                    BackgroundOutputStream::Stdout => out.extend(chunk.bytes),
                    BackgroundOutputStream::Stderr => err.extend(chunk.bytes),
                },
                BackgroundProcessEvent::Exited(exit) => return exit.code,
                BackgroundProcessEvent::SupervisionFailed(error) => panic!("{error}"),
            }
        }
        None
    })
    .await;
    launched.control.terminate().await.expect("job cleanup");
    assert_eq!(status.expect("background timeout"), Some(0));
    assert!(String::from_utf8_lossy(&out).contains("console-child-out"));
    assert!(String::from_utf8_lossy(&err).contains("console-child-err"));
    println!("console-host-ok");
}

// Run the original invocation first. Do not infer the reporter's code page
// from this runner. Only synthetic bytes and writer metadata go to CI.
#[cfg(feature = "shell")]
async fn redirected_powershell_bytes(executable: &std::path::Path, test: &str) {
    use talos_core::tool::{ToolCleanupOwner, ToolCleanupReceipt};
    use windows_foreground::{CommandStartState, OwnedCommandExecutor};

    let root = tempfile::tempdir().expect("workspace");
    let cwd = root.path().join("中文目录");
    std::fs::create_dir(&cwd).expect("Chinese path");
    let owner = OwnedCommandExecutor::default();
    let op = owner.operation();
    let timeout = std::time::Duration::from_secs(15);
    let plain = async |source: &str, input| {
        let args = [
            "-NoLogo",
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            source,
        ]
        .map(str::to_owned);
        op.execute_tool_command(
            "powershell.exe",
            &args,
            &cwd,
            &Default::default(),
            input,
            timeout,
            16384,
            false,
            Default::default(),
        )
        .await
        .expect("PowerShell control")
    };
    let run = async |source: &str, exit: i32| {
        let result = op
            .execute_powershell(
                source,
                Default::default(),
                &cwd,
                timeout,
                16384,
                Default::default(),
            )
            .await
            .expect("foreground PowerShell")
            .command;
        assert!(
            !result.timed_out && result.status.code() == Some(exit),
            "{source}: {result:?}"
        );
        (
            String::from_utf8(result.stdout.bytes().to_vec()).expect("UTF-8 stdout"),
            String::from_utf8(result.stderr.bytes().to_vec()).expect("UTF-8 stderr"),
        )
    };
    const PROBE: &str = r#"[Console]::Out.WriteLine(('{0}|{1}|{2}' -f $PSVersionTable.PSVersion.ToString(2),[Console]::Out.Encoding.CodePage,[Console]::Error.Encoding.CodePage)); [Console]::Out.Write('所在位置'); [Console]::Error.Write('行:1 字符: 32')"#;
    let control = plain(PROBE, None).await;
    assert!(
        control.status.success() && !control.timed_out,
        "{control:?}"
    );
    let mut lines = control.stdout.bytes().splitn(2, |b| *b == b'\n');
    let meta = lines.next().expect("control header");
    let bytes = lines.next().expect("control sample");
    let meta = std::str::from_utf8(meta)
        .expect("ASCII writer information")
        .trim_end();
    println!(
        "I419 control ps|out|err={meta} stdout={bytes:02x?} stderr={:02x?}",
        control.stderr.bytes()
    );
    assert!(meta.starts_with("5.1|"), "{meta}");
    let (out, err) = run(PROBE, 0).await;
    assert_eq!(out, "5.1|65001|65001\r\n所在位置");
    assert_eq!(err, "行:1 字符: 32");
    println!(
        "I419 candidate ps|out|err=5.1|65001|65001 stdout={:02x?} stderr={:02x?}",
        out.split_once('\n').expect("candidate header").1.as_bytes(),
        err.as_bytes()
    );

    let (out, err) = run(r#"Write-Output (Split-Path -Leaf (Get-Location).Path); Write-Warning '警告'; Write-Error '错误'; exit 7"#, 7).await;
    assert!(out.contains("中文目录") && out.contains("警告"), "{out}");
    assert!(err.contains("错误"), "{err}");
    let (out, err) = run(r#"$b = [Text.Encoding]::UTF8.GetBytes('显式编码🙂'); [Console]::OpenStandardOutput().Write($b,0,$b.Length); [Console]::Error.Write('诊断'); if ([Console]::OpenStandardInput().ReadByte() -ne -1) { exit 8 }"#, 0).await;
    assert_eq!((out.as_str(), err.as_str()), ("显式编码🙂", "诊断"));

    // The producer controls explicit binary writes. Never transcode them as GBK.
    let raw = op.execute_powershell(
        "$b = [byte[]](0xcb,0xf9,0xd4,0xda); [Console]::OpenStandardError().Write($b,0,$b.Length)",
        Default::default(), &cwd, timeout, 16384, Default::default(),
    ).await.expect("explicit bytes").command;
    assert!(raw.status.success() && raw.stdout.bytes().is_empty());
    assert_eq!(raw.stderr.bytes(), &[0xcb, 0xf9, 0xd4, 0xda]);

    let path = executable
        .to_str()
        .expect("executable path")
        .replace('\'', "''");
    let native =
        format!("$env:TALOS_I384_CONSOLE_TEST='utf8'; & '{path}' --exact '{test}' --nocapture");
    let (out, err) = run(&native, 0).await;
    assert!(
        out.contains("原生输出") && err.contains("原生错误"),
        "{out} / {err}"
    );
    println!("I419 native UTF-8 stdout and stderr verified");
    run("cmd.exe /d /c exit 9", 1).await;
    run("cmd.exe /d /c exit 9; exit $LASTEXITCODE", 9).await;
    run("Write-Error '允许'; exit 0", 0).await;
    run("Write-Error '失败'", 1).await;
    let (_, err) = run("throw '终止'", 1).await;
    assert!(
        err.contains("throw '终止'") && !err.contains("$pipeline.Invoke"),
        "{err}"
    );
    let write = "[IO.File]::AppendAllText('runs','x')";
    let (_, err) = run(&format!("{write}; Write-Output '中文'; ("), 1).await;
    assert!(
        !err.is_empty() && !err.contains("$pipeline.Invoke"),
        "{err}"
    );
    let incomplete = include_str!("foreground.ps1")
        .replace("__UNITS__", "100")
        .replace("__NATIVE_PAGE__", "0");
    let rejected = plain(&incomplete, Some(write.as_bytes().to_vec())).await;
    assert_eq!(rejected.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(rejected.stderr.bytes()).contains("Incomplete PowerShell command")
    );
    for invalid in [
        format!("{write}\0"),
        format!("{write}; #{}", "中".repeat(32767)),
    ] {
        let error = op
            .execute_powershell(
                &invalid,
                Default::default(),
                &cwd,
                timeout,
                16384,
                Default::default(),
            )
            .await
            .expect_err("original command-line admission");
        assert_eq!(error.start_state, CommandStartState::NotStarted);
    }
    assert!(!cwd.join("runs").exists());
    run(&format!("{write}; #{}", "中".repeat(16000)), 0).await;
    assert_eq!(
        std::fs::read(cwd.join("runs")).expect("execution count"),
        b"x"
    );
    owner.seal();
    owner.wait(timeout).await.expect("foreground cleanup");
}

#[tokio::test]
async fn no_input_child_observes_eof() {
    let launched = Box::new(WindowsBackgroundLauncher::new(
        "powershell.exe".into(),
        vec![
            "-NoLogo".into(),
            "-NoProfile".into(),
            "-NonInteractive".into(),
            "-Command".into(),
            "[Console]::Write([Console]::OpenStandardInput().ReadByte())".into(),
        ],
        std::env::current_dir().expect("current directory"),
        std::collections::BTreeMap::new(),
    ))
    .launch()
    .await
    .expect("launch");
    let mut events = launched.events;
    let control = launched.control;
    let result = tokio::time::timeout(std::time::Duration::from_secs(10), async {
        let mut output = Vec::new();
        while let Some(event) = events.recv().await {
            match event {
                BackgroundProcessEvent::Output(chunk) => output.extend(chunk.bytes),
                BackgroundProcessEvent::Exited(exit) => return Ok((exit, output)),
                BackgroundProcessEvent::SupervisionFailed(error) => return Err(error),
            }
        }
        Err("missing terminal event".into())
    })
    .await;
    control.terminate().await.expect("cleanup before assertion");
    let (exit, output) = result.expect("bounded EOF read").expect("terminal event");
    assert!(exit.success);
    assert_eq!(output, b"-1");
}

#[test]
fn no_input_launch_owns_inheritable_nul_with_immediate_eof() {
    use std::io::Read;
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Foundation::{GetHandleInformation, HANDLE_FLAG_INHERIT};
    let mut command = WindowsLaunchCommand::new(
        std::path::Path::new(r"C:\bound\git.exe"),
        std::ffi::OsStr::new("git.exe"),
        &[],
        std::path::Path::new(r"C:\work"),
        vec![0, 0],
        false,
    )
    .expect("no-input command");
    let WindowsInput::Null(input) = &mut command.input else {
        panic!("explicit EOF handle required");
    };
    let mut flags = 0;
    // SAFETY: borrowed live handle and valid writable flags output.
    assert_ne!(
        unsafe { GetHandleInformation(input.as_raw_handle() as _, &mut flags) },
        0
    );
    assert_ne!(flags & HANDLE_FLAG_INHERIT, 0);
    assert_eq!(input.read(&mut [0; 1]).expect("NUL read"), 0);
}

#[tokio::test]
async fn job_cleanup_confirms_live_process_exit_before_returning() {
    let launched = create_windows_job(
        "powershell.exe",
        &[
            "-NoLogo".into(),
            "-NoProfile".into(),
            "-NonInteractive".into(),
            "-Command".into(),
            "Start-Sleep -Seconds 60".into(),
        ],
        &std::env::current_dir().expect("current directory"),
        &std::collections::BTreeMap::new(),
    )
    .expect("launch owned process");
    // SAFETY: native launch transfers its sole process-handle ownership here.
    // File is used only as a CloseHandle owner, never for process I/O.
    use std::os::windows::io::FromRawHandle;
    let _process = unsafe { std::fs::File::from_raw_handle(launched.process as _) };
    let control = WindowsJobControl { job: launched.job };
    assert!(control.active_processes().expect("live Job query") > 0);
    control.terminate().await.expect("confirmed process exit");
    assert_eq!(control.active_processes().expect("empty Job query"), 0);
}

#[tokio::test]
async fn job_cleanup_confirms_empty_job_and_rejects_invalid_handle() {
    use windows_sys::Win32::System::JobObjects::CreateJobObjectW;
    // SAFETY: default security attributes and no name; ownership transfers below.
    let job = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
    assert!(!job.is_null(), "{}", last_windows_error("CreateJobObjectW"));
    let control = WindowsJobControl { job };
    assert_eq!(control.active_processes().expect("query empty Job"), 0);
    control
        .terminate()
        .await
        .expect("confirmed empty Job cleanup");

    let invalid = WindowsJobControl {
        job: std::ptr::null_mut(),
    };
    assert!(invalid.active_processes().is_err());
    assert!(invalid.terminate().await.is_err());
}

#[test]
fn finite_input_pipe_delivers_bytes_then_eof_and_inherits_only_reader() {
    use std::io::{Read, Write};
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Foundation::{GetHandleInformation, HANDLE_FLAG_INHERIT};
    let WindowsInputPipe {
        mut child,
        mut parent,
    } = WindowsInputPipe::create().expect("pipe");
    let mut child_flags = 0;
    let mut parent_flags = 0;
    // SAFETY: borrowed live File handles, valid writable flag outputs.
    unsafe {
        assert_ne!(
            GetHandleInformation(child.as_raw_handle() as _, &mut child_flags),
            0
        );
        assert_ne!(
            GetHandleInformation(parent.as_raw_handle() as _, &mut parent_flags),
            0
        );
    }
    assert_ne!(child_flags & HANDLE_FLAG_INHERIT, 0);
    assert_eq!(parent_flags & HANDLE_FLAG_INHERIT, 0);
    parent.write_all(b"finite\0input").expect("write");
    drop(parent);
    let mut received = Vec::new();
    child
        .read_to_end(&mut received)
        .expect("EOF after parent closes");
    assert_eq!(received, b"finite\0input");
}

#[test]
fn native_launch_inputs_preserve_raw_arguments_and_frozen_environment() {
    use std::ffi::{OsStr, OsString};
    use std::os::windows::ffi::OsStringExt;
    let environment =
        windows_environment::snapshot([(OsString::from("FROZEN"), OsString::from_wide(&[0xd800]))])
            .expect("snapshot");
    let command = WindowsLaunchCommand::new(
        std::path::Path::new(r"C:\bound\git.exe"),
        OsStr::new(r"C:\bound\git.exe"),
        &[OsString::from_wide(&[0xdc00])],
        std::path::Path::new(r"C:\work"),
        environment.clone(),
        false,
    )
    .expect("raw command");
    assert_eq!(command.environment, environment);
    assert!(command.command.contains(&0xdc00));
    assert!(
        WindowsLaunchCommand::new(
            std::path::Path::new(r"C:\bound\git.exe"),
            OsStr::new("bad\0program"),
            &[],
            std::path::Path::new(r"C:\work"),
            vec![0, 0],
            false,
        )
        .is_err()
    );
}
