use super::*;

#[cfg(feature = "shell")]
#[test]
fn memory_allocation_probe_child() {
    if std::env::var_os("TALOS_MEMORY_ALLOCATION_CHILD").is_none() {
        return;
    }
    let mut small = Vec::<u8>::new();
    small
        .try_reserve_exact(1024 * 1024)
        .expect("small allocation must succeed");
    let mut large = Vec::<u8>::new();
    assert!(
        large.try_reserve_exact(512 * 1024 * 1024).is_err(),
        "Job must refuse allocation beyond per-process committed memory limit"
    );
    println!("windows-bounded-allocation-denied");
}

#[cfg(feature = "shell")]
#[tokio::test]
async fn background_memory_override_denies_real_allocation() {
    use talos_core::background_job::{BackgroundJobLauncher, BackgroundProcessEvent};
    let root = tempfile::tempdir().expect("workspace");
    let executable = std::env::current_exe().expect("test executable");
    let launcher = super::super::WindowsBackgroundLauncher::new(
        executable.to_string_lossy().into_owned(),
        vec![
            "--exact".into(),
            "process_boundary::windows_foreground::tests::memory_allocation_probe_child".into(),
            "--nocapture".into(),
        ],
        root.path().to_path_buf(),
        std::collections::BTreeMap::from([("TALOS_MEMORY_ALLOCATION_CHILD".into(), "1".into())]),
    )
    .with_memory_policy(
        crate::process_memory::ProcessMemoryPolicy::resolve(Some(128), Default::default())
            .expect("policy"),
    );
    let mut launched = Box::new(launcher).launch().await.expect("background child");
    let result = tokio::time::timeout(Duration::from_secs(20), async {
        let mut output = Vec::new();
        while let Some(event) = launched.events.recv().await {
            match event {
                BackgroundProcessEvent::Output(chunk) => {
                    if output.len() + chunk.bytes.len() > 16384 {
                        return Err("probe output exceeded bound".to_owned());
                    }
                    output.extend_from_slice(&chunk.bytes);
                }
                BackgroundProcessEvent::Exited(exit) => return Ok((exit.success, output)),
                BackgroundProcessEvent::SupervisionFailed(error) => return Err(error),
            }
        }
        Err("missing background exit evidence".to_owned())
    })
    .await;
    launched
        .control
        .force_terminate()
        .await
        .expect("Job cleanup");
    let (success, output) = result
        .expect("bounded background probe")
        .expect("background evidence");
    assert!(success, "{}", String::from_utf8_lossy(&output));
    assert!(String::from_utf8_lossy(&output).contains("windows-bounded-allocation-denied"));
}

#[cfg(feature = "shell")]
#[tokio::test]
async fn job_memory_policy_denies_real_allocation() {
    let root = tempfile::tempdir().expect("workspace");
    let executable = std::env::current_exe().expect("test executable");
    let args = [
        "--exact",
        "process_boundary::windows_foreground::tests::memory_allocation_probe_child",
        "--nocapture",
    ]
    .map(str::to_owned);
    let environment = std::collections::BTreeMap::from([(
        "TALOS_MEMORY_ALLOCATION_CHILD".to_owned(),
        "1".to_owned(),
    )]);
    let owner = OwnedCommandExecutor::default();
    let result = owner
        .operation()
        .execute_tool_command(
            executable.to_str().expect("executable path"),
            &args,
            root.path(),
            &environment,
            None,
            Duration::from_secs(20),
            4096,
            false,
            crate::process_memory::ProcessMemoryPolicy::resolve(Some(128), Default::default())
                .expect("policy"),
        )
        .await
        .expect("allocation probe starts");
    assert!(result.status.success(), "{result:?}");
    assert!(
        String::from_utf8_lossy(result.stdout.bytes())
            .contains("windows-bounded-allocation-denied")
    );
    owner.seal();
    owner.wait(Duration::from_secs(3)).await.expect("cleanup");
}

#[cfg(feature = "shell")]
#[tokio::test]
async fn tool_memory_adapter_preserves_truncation_and_timeout_output() {
    let root = tempfile::tempdir().expect("workspace");
    for timed_out in [false, true] {
        let owner = OwnedCommandExecutor::default();
        let operation = owner.operation();
        let script = if timed_out {
            "[Console]::Out.Write('started'); [Console]::Out.Flush(); Start-Sleep -Seconds 30"
        } else {
            "[Console]::Out.Write(('x' * 4092) + 'OUT!'); [Console]::Error.Write(('y' * 2044) + 'ERR!')"
        };
        let args = [
            "-NoLogo",
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            script,
        ]
        .map(str::to_owned);
        let result = operation
            .execute_tool_command(
                "powershell.exe",
                &args,
                root.path(),
                &Default::default(),
                None,
                Duration::from_secs(if timed_out { 5 } else { 20 }),
                32,
                false,
                crate::process_memory::ProcessMemoryPolicy::default(),
            )
            .await
            .expect("owned command result");
        assert_eq!(result.timed_out, timed_out);
        if timed_out {
            assert_eq!(result.stdout.bytes(), b"started");
            assert_eq!(result.stdout.total_bytes(), 7);
        } else {
            assert!(result.status.success());
            assert_eq!(
                result.stdout.bytes(),
                [vec![b'x'; 28], b"OUT!".to_vec()].concat()
            );
            assert_eq!(
                result.stderr.bytes(),
                [vec![b'y'; 28], b"ERR!".to_vec()].concat()
            );
            assert_eq!(
                (result.stdout.total_bytes(), result.stderr.total_bytes()),
                (4096, 2048)
            );
        }
        owner.seal();
        owner
            .wait(Duration::from_secs(3))
            .await
            .expect("confirmed cleanup");
    }
}

#[cfg(feature = "project-management")]
#[tokio::test]
async fn cancelled_preparation_remains_owned_until_blocking_worker_returns() {
    let owner = OwnedCommandExecutor::default();
    let operation = owner.operation();
    let token = tokio_util::sync::CancellationToken::new();
    let worker_token = token.clone();
    let (entered_tx, entered_rx) = oneshot::channel();
    let (release_tx, release_rx) = std::sync::mpsc::channel();
    let pending = tokio::spawn(async move {
        operation
            .run_preparation(worker_token, move |cancel| {
                entered_tx.send(()).expect("entered");
                release_rx.recv().expect("released");
                assert!(
                    cancel.is_cancelled(),
                    "dropped call must close preparation authority"
                );
            })
            .await
    });
    tokio::time::timeout(Duration::from_secs(3), entered_rx)
        .await
        .expect("worker starts")
        .expect("entry signal");
    pending.abort();
    assert!(pending.await.expect_err("cancelled caller").is_cancelled());
    assert!(token.is_cancelled());
    owner.seal();
    let waiting = owner.wait(Duration::from_millis(20)).await;
    // Release before asserting, so a failed assertion cannot strand the fixture.
    release_tx.send(()).expect("release worker");
    assert_eq!(waiting, Err(ToolCleanupError::Timeout));
    owner
        .wait(Duration::from_secs(3))
        .await
        .expect("worker completion releases ownership");
}

#[tokio::test]
async fn foreground_launch_observes_pre_cancel_closed_sender_and_expired_deadline() {
    for mode in 0..3 {
        let root = tempfile::tempdir().expect("workspace");
        let command = powershell("Set-Content -LiteralPath escaped -Value ran");
        let encoded =
            super::super::WindowsLaunchCommand::new(
                std::path::Path::new(command.get_program()),
                command.get_program(),
                &command
                    .get_args()
                    .map(ToOwned::to_owned)
                    .collect::<Vec<_>>(),
                root.path(),
                super::super::windows_environment::snapshot(command.get_envs().filter_map(
                    |(key, value)| value.map(|value| (key.to_owned(), value.to_owned())),
                ))
                .expect("environment"),
                false,
            )
            .expect("encoded command");
        let (sender, receiver) = oneshot::channel();
        let retained_sender = match mode {
            0 => {
                sender.send(()).expect("cancel");
                None
            }
            1 => {
                drop(sender);
                None
            }
            _ => Some(sender),
        };
        let deadline = tokio::time::Instant::now()
            + if mode == 2 {
                Duration::ZERO
            } else {
                Duration::from_secs(30)
            };
        let mut state = CommandStartState::Unknown;
        let (result, unconfirmed) =
            supervise(encoded, None, deadline, 128, receiver, &mut state, None).await;
        assert!(
            matches!(result, Err(ref message) if message.contains("launch cancelled or deadline exceeded"))
        );
        assert_eq!(state, CommandStartState::Unknown);
        assert!(
            unconfirmed,
            "native error path must not invent cleanup evidence"
        );
        assert!(!root.path().join("escaped").exists());
        drop(retained_sender);
    }
}

#[tokio::test]
async fn launch_checkpoints_refuse_before_payload_can_run() {
    for refusal_stage in 1..=4 {
        let root = tempfile::tempdir().expect("workspace");
        let command = powershell("Set-Content -LiteralPath escaped -Value ran");
        let executable = std::path::Path::new(command.get_program());
        let encoded =
            super::super::WindowsLaunchCommand::new(
                executable,
                command.get_program(),
                &command
                    .get_args()
                    .map(ToOwned::to_owned)
                    .collect::<Vec<_>>(),
                root.path(),
                super::super::windows_environment::snapshot(command.get_envs().filter_map(
                    |(key, value)| value.map(|value| (key.to_owned(), value.to_owned())),
                ))
                .expect("environment"),
                false,
            )
            .expect("encoded command");
        let mut stage = 0;
        let result = super::super::create_windows_job_native_checked(
            encoded,
            || {
                stage += 1;
                if stage == refusal_stage {
                    Err("injected launch cancellation".into())
                } else {
                    Ok(())
                }
            },
            super::super::WindowsLaunchTestHooks::default(),
        );
        assert!(matches!(result, Err(ref message) if message == "injected launch cancellation"));
        assert_eq!(stage, refusal_stage);
        assert!(
            !root.path().join("escaped").exists(),
            "payload must never resume"
        );
    }
}

#[tokio::test]
async fn typed_start_evidence_preserves_preflight_refusal_and_started_timeout() {
    let owner = OwnedCommandExecutor::default();
    let operation = owner.operation();
    let refusal = operation
        .execute_with_start_evidence(
            Command::new("unbound-relative-command"),
            Duration::from_secs(1),
            128,
        )
        .await
        .expect_err("unbound command refused");
    assert_eq!(refusal.start_state, CommandStartState::NotStarted);
    operation
        .cleanup_receipt()
        .wait(Duration::from_secs(1))
        .await
        .expect("nothing launched");
    let timeout = operation
        .execute_with_start_evidence(
            powershell("Start-Sleep -Seconds 30"),
            Duration::from_millis(100),
            128,
        )
        .await
        .expect_err("started deadline");
    assert_eq!(timeout.start_state, CommandStartState::Started);
    operation
        .cleanup_receipt()
        .wait(Duration::from_secs(3))
        .await
        .expect("Job cleaned");
}

#[tokio::test]
async fn panicked_io_worker_never_confirms_cleanup() {
    let mut task = tokio::spawn(async {
        panic!("injected IO panic");
        #[allow(unreachable_code)]
        Ok::<(), String>(())
    });
    let mut joined = None;
    assert!(join(&mut task, &mut joined).await.is_err());
    assert!(!finish_io(&mut task, joined, tokio::time::Instant::now()).await);
}

#[tokio::test]
async fn ordinary_io_error_has_completed_resource_ownership() {
    let mut task = tokio::spawn(async { Err::<(), String>("injected IO error".into()) });
    let mut joined = None;
    assert!(join(&mut task, &mut joined).await.is_err());
    assert!(finish_io(&mut task, joined, tokio::time::Instant::now()).await);
}

#[tokio::test]
async fn dropped_reservation_is_sticky_but_other_operations_are_isolated() {
    let owner = OwnedCommandExecutor::default();
    let failed = owner.operation();
    let clean = owner.operation();
    drop(failed.scope.register().expect("admitted"));
    assert!(matches!(
        failed.scope.wait(Duration::from_secs(1)).await,
        Err(ToolCleanupError::Unconfirmed)
    ));
    assert!(clean.scope.wait(Duration::from_secs(1)).await.is_ok());
    assert!(matches!(
        owner.wait(Duration::from_secs(1)).await,
        Err(ToolCleanupError::Unconfirmed)
    ));
    owner.seal();
    assert!(clean.scope.register().is_err());
}

fn powershell(script: &str) -> Command {
    let root = std::env::var_os("SystemRoot").expect("Windows system root");
    let executable =
        std::path::PathBuf::from(root).join(r"System32\WindowsPowerShell\v1.0\powershell.exe");
    let mut command = Command::new(executable);
    command
        .args([
            "-NoLogo",
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            script,
        ])
        .current_dir(std::env::current_dir().expect("current directory"))
        .env_clear()
        .envs(std::env::vars_os());
    command
}

#[tokio::test]
async fn foreground_finite_binary_input_reaches_eof_and_returns_exact_output() {
    let owner = OwnedCommandExecutor::default();
    let operation = owner.operation();
    let input = vec![0, 1, 127, 128, 255, 10, 13];
    let result = operation
        .execute_with_input(
            powershell("[Console]::OpenStandardInput().CopyTo([Console]::OpenStandardOutput())"),
            Duration::from_secs(20),
            4096,
            input.clone(),
        )
        .await;
    owner.seal();
    owner
        .wait(Duration::from_secs(10))
        .await
        .expect("confirmed cleanup");
    let output = result.expect("finite stdin execution");
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, input);
}

#[tokio::test]
async fn foreground_large_input_drains_both_output_pipes_concurrently() {
    let owner = OwnedCommandExecutor::default();
    let input: Vec<u8> = (0..512 * 1024).map(|index| (index % 256) as u8).collect();
    let result = owner.operation().execute_with_input(
        powershell("$inputStream = [Console]::OpenStandardInput(); $out = [Console]::OpenStandardOutput(); $err = [Console]::OpenStandardError(); $buffer = New-Object byte[] 4096; while (($count = $inputStream.Read($buffer, 0, $buffer.Length)) -gt 0) { $out.Write($buffer, 0, $count); $out.Flush(); $err.Write($buffer, 0, $count); $err.Flush() }"),
        Duration::from_secs(30),
        2 * 1024 * 1024,
        input.clone(),
    ).await;
    owner.seal();
    owner
        .wait(Duration::from_secs(10))
        .await
        .expect("large IO cleanup");
    let output = result.expect("large input and both output streams");
    assert!(output.status.success());
    assert_eq!(output.stdout, input);
    assert_eq!(output.stderr, input);
}

#[tokio::test]
async fn foreground_timeout_confirms_job_and_io_cleanup() {
    let owner = OwnedCommandExecutor::default();
    let result = owner
        .operation()
        .execute(
            powershell("Start-Sleep -Seconds 60"),
            Duration::from_millis(100),
            4096,
        )
        .await;
    owner.seal();
    owner
        .wait(Duration::from_secs(10))
        .await
        .expect("confirmed timeout cleanup");
    assert!(result.expect_err("deadline must fail").contains("deadline"));
}

#[tokio::test]
async fn foreground_output_limit_terminates_writer_and_confirms_cleanup() {
    let owner = OwnedCommandExecutor::default();
    let result = owner
        .operation()
        .execute(
            powershell(
                "$bytes = New-Object byte[] 8192; $out = [Console]::OpenStandardOutput(); while ($true) { $out.Write($bytes, 0, $bytes.Length); $out.Flush() }",
            ),
            Duration::from_secs(20),
            1024,
        )
        .await;
    owner.seal();
    owner
        .wait(Duration::from_secs(10))
        .await
        .expect("confirmed output-limit cleanup");
    assert!(
        result
            .expect_err("output must exceed allowance")
            .contains("output limit"),
    );
}

#[tokio::test]
async fn foreground_leader_exit_reaps_descendant_with_redirected_stdio() {
    let directory = tempfile::tempdir().expect("descendant fixture");
    let quote = |path: &std::path::Path| path.to_string_lossy().replace('\'', "''");
    let pid = directory.path().join("child.pid");
    let ready = directory.path().join("child.ready");
    let child_script = directory.path().join("child.ps1");
    let stdout = directory.path().join("child.stdout");
    let stderr = directory.path().join("child.stderr");
    std::fs::write(
        &child_script,
        format!(
            "$ErrorActionPreference = 'Stop'; [System.IO.File]::WriteAllText('{}', [string]$PID); [System.IO.File]::WriteAllText('{}', 'ready'); while ($true) {{ Start-Sleep -Seconds 60 }}",
            quote(&pid),
            quote(&ready),
        ),
    )
    .expect("child script");
    // The descendant owns different stdio files, so EOF from the leader is
    // insufficient evidence of cleanup. Its acknowledged loop cannot exit naturally.
    let script = format!(
        "$ErrorActionPreference = 'Stop'; $child = Start-Process -FilePath (Join-Path $PSHOME 'powershell.exe') -ArgumentList '-NoLogo','-NoProfile','-NonInteractive','-ExecutionPolicy','Bypass','-File','\"{}\"' -RedirectStandardOutput '{}' -RedirectStandardError '{}' -PassThru; $until = [DateTime]::UtcNow.AddSeconds(10); while (!(Test-Path -LiteralPath '{}')) {{ if ($child.HasExited -or [DateTime]::UtcNow -gt $until) {{ throw 'child failed to acknowledge' }}; Start-Sleep -Milliseconds 10 }}; if ($child.HasExited) {{ throw 'child exited before leader' }}; [System.IO.File]::WriteAllText('{}', [string]$child.Id)",
        quote(&child_script),
        quote(&stdout),
        quote(&stderr),
        quote(&ready),
        quote(&pid),
    );
    let owner = OwnedCommandExecutor::default();
    let result = owner
        .operation()
        .execute(powershell(&script), Duration::from_secs(20), 4096)
        .await;
    owner.seal();
    let cleanup = owner.wait(Duration::from_secs(10)).await;
    // Observe and stop survivors before asserting execution or cleanup results.
    // The child publishes its own PID before entering its persistent loop.
    let acknowledgement = std::fs::read_to_string(ready);
    let pid: u32 = std::fs::read_to_string(pid)
        .expect("descendant was started")
        .parse()
        .expect("numeric descendant id");
    let observer = OwnedCommandExecutor::default();
    let observed = observer
        .operation()
        .execute(
            powershell(&format!(
                "if (Get-Process -Id {pid} -ErrorAction SilentlyContinue) {{ $process = Get-CimInstance Win32_Process -Filter 'ProcessId = {pid}'; if ($process.CommandLine -and $process.CommandLine.Contains('{}')) {{ Stop-Process -Id {pid} -Force -ErrorAction Stop }}; exit 1 }} else {{ exit 0 }}",
                quote(&child_script),
            )),
            Duration::from_secs(20),
            4096,
        )
        .await;
    observer.seal();
    observer
        .wait(Duration::from_secs(10))
        .await
        .expect("observer cleanup");
    assert!(observed.expect("observe descendant").status.success());
    cleanup.expect("confirmed descendant cleanup");
    assert!(result.expect("leader execution").status.success());
    assert_eq!(acknowledgement.expect("child acknowledgement"), "ready");
}

#[tokio::test]
async fn dropped_foreground_wait_keeps_cleanup_owned() {
    let owner = OwnedCommandExecutor::default();
    let operation = owner.operation();
    let directory = tempfile::tempdir().expect("ready directory");
    let ready = directory.path().join("ready");
    let script = format!(
        "[System.IO.File]::WriteAllText('{}', 'ready'); Start-Sleep -Seconds 60",
        ready.to_string_lossy().replace('\'', "''"),
    );
    let task = tokio::spawn(async move {
        operation
            .execute(powershell(&script), Duration::from_secs(60), 4096)
            .await
    });
    let started = tokio::time::timeout(Duration::from_secs(20), async {
        while !tokio::fs::try_exists(&ready).await.expect("ready metadata") {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await;
    // Cancel only after the child has acknowledged running; always clean up
    // before asserting readiness, including on a slow or failing Windows host.
    task.abort();
    let _ = task.await;
    owner.seal();
    let cleanup = owner.wait(Duration::from_secs(10)).await;
    assert!(started.is_ok(), "child never acknowledged startup");
    cleanup.expect("confirmed cancellation cleanup");
}

#[tokio::test]
async fn cancelling_one_foreground_operation_preserves_another_live_job() {
    let owner = OwnedCommandExecutor::default();
    let directory = tempfile::tempdir().expect("concurrent jobs");
    let ready_a = directory.path().join("ready-a");
    let ready_b = directory.path().join("ready-b");
    let release_b = directory.path().join("release-b");
    let quote = |path: &std::path::Path| path.to_string_lossy().replace('\'', "''");
    let first = owner.operation();
    let first_receipt = first.cleanup_receipt();
    let first_script = format!(
        "[System.IO.File]::WriteAllText('{}', 'ready'); Start-Sleep -Seconds 60",
        quote(&ready_a),
    );
    let first = tokio::spawn(async move {
        first
            .execute(powershell(&first_script), Duration::from_secs(60), 4096)
            .await
    });
    let second = owner.operation();
    let second_script = format!(
        "[System.IO.File]::WriteAllText('{}', 'ready'); while (!(Test-Path -LiteralPath '{}')) {{ Start-Sleep -Milliseconds 10 }}; [Console]::Write('survived')",
        quote(&ready_b),
        quote(&release_b),
    );
    let mut second = tokio::spawn(async move {
        second
            .execute(powershell(&second_script), Duration::from_secs(60), 4096)
            .await
    });
    let ready = tokio::time::timeout(Duration::from_secs(20), async {
        while !(ready_a.exists() && ready_b.exists()) {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await;
    let first_was_running = !first.is_finished();
    first.abort();
    let cancelled = first.await;
    let first_closed = first_receipt.wait(Duration::from_secs(10)).await;
    // Release the other operation only after the cancelled operation's cleanup.
    // A shared-Job cancellation bug makes its exact success output impossible.
    let released = std::fs::write(release_b, "release");
    let survived = tokio::time::timeout(Duration::from_secs(20), &mut second).await;
    if survived.is_err() {
        second.abort();
        let _ = second.await;
    }
    owner.seal();
    let cleanup = owner.wait(Duration::from_secs(10)).await;
    assert!(ready.is_ok(), "both jobs must acknowledge startup");
    first_closed.expect("cancelled operation cleanup");
    released.expect("release second job");
    cleanup.expect("all jobs cleaned up");
    assert!(first_was_running, "first operation must still be running");
    assert!(
        cancelled
            .expect_err("first task was cancelled")
            .is_cancelled()
    );
    let output = survived
        .expect("second job deadline")
        .expect("second task")
        .expect("second execution");
    assert!(output.status.success());
    assert_eq!(output.stdout, b"survived");
}
