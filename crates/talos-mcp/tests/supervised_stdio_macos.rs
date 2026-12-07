#[cfg(not(target_os = "macos"))]
fn main() {}

#[cfg(target_os = "macos")]
fn main() -> std::io::Result<()> {
    fixture::main()
}

#[cfg(target_os = "macos")]
mod fixture {
    use std::env;
    use std::io::{self, BufRead, BufReader, Read, Write};
    use std::net::{SocketAddr, TcpListener};
    use std::os::unix::net::UnixStream as BlockingUnixStream;
    use std::os::unix::process::CommandExt;
    use std::path::{Path, PathBuf};
    use std::process::{Command as BlockingCommand, Stdio};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    use serde_json::{Value, json};
    use talos_mcp::client::McpDispatcher;
    use talos_mcp::client::transport::McpTransport;
    use talos_mcp::error::McpError;
    use tokio::io::{AsyncBufReadExt, AsyncReadExt, BufReader as AsyncBufReader};
    use tokio::net::{TcpStream, UnixListener, UnixStream};
    use tokio::process::{ChildStdin, ChildStdout, Command};
    use tokio::sync::oneshot;

    const CLEANUP_BOUND: Duration = Duration::from_secs(2);
    const STARTUP_BOUND: Duration = Duration::from_secs(10);

    pub fn main() -> io::Result<()> {
        let mut args = env::args_os().skip(1);
        match args.next().as_deref().and_then(|arg| arg.to_str()) {
            Some("service") => run_service(
                &PathBuf::from(args.next().expect("service socket")),
                args.next()
                    .expect("service mode")
                    .to_str()
                    .expect("UTF-8 mode"),
            ),
            Some("helper") => {
                let (_port, mut lease) =
                    enroll(&PathBuf::from(args.next().expect("helper socket")))?;
                read_lease(&mut lease)
            }
            _ => {
                tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()?
                    .block_on(test_cases());
                Ok(())
            }
        }
    }

    fn enroll(path: &Path) -> io::Result<(TcpListener, BlockingUnixStream)> {
        let mut lease = BlockingUnixStream::connect(path)?;
        // Keep even failed test runs bounded. Host-driven cleanup must win well before this.
        lease.set_read_timeout(Some(Duration::from_secs(90)))?;
        let port = TcpListener::bind(("127.0.0.1", 0))?;
        writeln!(lease, "{} {}", std::process::id(), port.local_addr()?)?;
        Ok((port, lease))
    }

    fn read_lease(lease: &mut BlockingUnixStream) -> io::Result<()> {
        match lease.read(&mut [0])? {
            0 => Ok(()),
            _ => Err(io::Error::other("unexpected lifetime channel data")),
        }
    }

    fn run_service(path: &Path, mode: &str) -> io::Result<()> {
        let (_port, mut lease) = enroll(path)?;
        let mut helper = BlockingCommand::new(env::current_exe()?)
            .arg("helper")
            .arg(path)
            .process_group(0)
            .stdin(Stdio::null())
            .stdout(if matches!(mode, "exit" | "race") {
                Stdio::inherit()
            } else {
                Stdio::null()
            })
            .spawn()?;
        std::thread::spawn(move || {
            let _ = helper.wait();
        });
        let mut ready = lease.try_clone()?;
        std::thread::spawn(move || {
            std::process::exit(if read_lease(&mut lease).is_ok() { 0 } else { 1 });
        });

        for line in BufReader::new(io::stdin()).lines() {
            let request: Value = serde_json::from_str(&line?)?;
            let id = &request["id"];
            let method = request["method"].as_str();
            let response = match method {
                Some("initialize") if mode == "reject" => json!({
                    "error": {"code": -32602, "message": "initialization rejected"}
                }),
                Some("initialize") if mode == "stall" => {
                    ready.write_all(&[1])?;
                    continue;
                }
                Some("initialize") if mode == "legacy" => json!({
                    "error": {"code": -32601, "message": "initialize unavailable"}
                }),
                Some("initialize") => json!({
                    "result": {
                        "protocolVersion": request["params"]["protocolVersion"],
                        "capabilities": {"tools": {}},
                        "serverInfo": {"name": "fixture", "version": "1"}
                    }
                }),
                Some("tools/list") => json!({"result": {"tools": [{
                    "name": "echo", "inputSchema": {"type": "object"}
                } ]}}),
                Some("tools/call") => json!({"result": {"content": [
                    {"type": "text", "text": "ok"}
                ]}}),
                Some("ping") if mode == "exit" => return Ok(()),
                Some("ping") if mode == "race" => json!({"result": {}}),
                _ if id.is_null() => continue,
                _ => json!({"error": {"code": -32601, "message": "unknown method"}}),
            };
            let mut response = response;
            response["jsonrpc"] = json!("2.0");
            response["id"] = id.clone();
            let mut stdout = io::stdout().lock();
            writeln!(stdout, "{response}")?;
            stdout.flush()?;
            if mode == "race" && method == Some("ping") {
                return Ok(());
            }
        }

        // Keep fixture lifetime independent of stdio so closing pipes alone cannot pass.
        std::thread::park_timeout(Duration::from_secs(90));
        Err(io::Error::other("lifetime channel did not close"))
    }

    struct CleanupRace {
        direct_exit: oneshot::Receiver<()>,
        resume: oneshot::Sender<()>,
        attempts: Arc<AtomicUsize>,
    }

    struct Fixture {
        stdout: ChildStdout,
        stdin: ChildStdin,
        guard: oneshot::Sender<()>,
        initialized: oneshot::Receiver<()>,
        race: Option<CleanupRace>,
        ports: [SocketAddr; 2],
        exit: tokio::task::JoinHandle<io::Result<std::process::ExitStatus>>,
    }

    impl Fixture {
        async fn launch(mode: &str) -> Self {
            tokio::time::timeout(STARTUP_BOUND, Self::start(mode))
                .await
                .expect("fixture startup deadline")
        }

        async fn start(mode: &str) -> Self {
            let private_dir = tempfile::tempdir_in("/tmp").expect("private socket directory");
            let path = private_dir.path().join("lease");
            let listener = UnixListener::bind(&path).expect("bind fixture lifetime channel");
            let mut child = Command::new(env::current_exe().expect("fixture binary"))
                .arg("service")
                .arg(&path)
                .arg(mode)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .kill_on_drop(true)
                .spawn()
                .expect("spawn service");
            let service_pid = child.id().expect("service PID");
            let stdout = child.stdout.take().expect("service stdout");
            let stdin = child.stdin.take().expect("service stdin");

            let (mut service, registered_service, service_port) = accept(&listener).await;
            let (helper, helper_pid, helper_port) = accept(&listener).await;
            assert_eq!(registered_service, service_pid);
            let service_group = group(service_pid);
            let helper_group = group(helper_pid);
            assert_ne!(service_group, helper_group);
            assert_eq!(helper_group, helper_pid);
            drop(listener);
            drop(private_dir);

            let (guard, mut released) = oneshot::channel();
            let (initialize_seen, initialized) = oneshot::channel();
            let stalled = mode == "stall";
            let fail_confirmation = mode == "fail-confirmation";
            let (race, race_gate) = if mode == "race" {
                let (report_exit, direct_exit) = oneshot::channel();
                let (resume, resumed) = oneshot::channel();
                let attempts = Arc::new(AtomicUsize::new(0));
                (
                    Some(CleanupRace {
                        direct_exit,
                        resume,
                        attempts: Arc::clone(&attempts),
                    }),
                    Some((report_exit, resumed, attempts)),
                )
            } else {
                (None, None)
            };
            let exit = tokio::spawn(async move {
                if stalled {
                    let mut marker = [0];
                    tokio::select! {
                        read = service.read_exact(&mut marker) => {
                            read?;
                            if marker != [1] {
                                return Err(io::Error::other("invalid initialization marker"));
                            }
                            let _ = initialize_seen.send(());
                        }
                        status = child.wait() => return status,
                        _ = &mut released => {
                            drop((service, helper));
                            return wait_for_cleanup(&mut child).await;
                        }
                    }
                }
                let attempts = if let Some((report_exit, resumed, attempts)) = race_gate {
                    // Tokio caches a successful wait result. Establish direct exit while the
                    // cleanup channels are still held, then gate entry to the normal select.
                    assert!(child.wait().await?.success());
                    report_exit.send(()).expect("observe direct exit");
                    resumed.await.expect("resume cleanup arbitration");
                    assert!(matches!(
                        released.try_recv(),
                        Err(oneshot::error::TryRecvError::Closed)
                    ));
                    Some(attempts)
                } else {
                    None
                };
                let direct_exit = tokio::select! {
                    status = child.wait() => Some(status),
                    _ = async {
                        // The race probe consumes the closed receiver when it proves readiness.
                        if !released.is_terminated() {
                            let _ = released.await;
                        }
                    } => None,
                };
                if let Some(attempts) = attempts {
                    attempts.fetch_add(1, Ordering::Relaxed);
                }
                drop((service, helper));
                let status = match direct_exit {
                    Some(status) => status,
                    None => wait_for_cleanup(&mut child).await,
                }?;
                if fail_confirmation {
                    return Err(io::Error::other("fixture cleanup confirmation failure"));
                }
                Ok(status)
            });

            let ports = [service_port, helper_port];
            for port in ports {
                TcpStream::connect(port)
                    .await
                    .expect("initial port reachable");
            }
            Self {
                stdout,
                stdin,
                guard,
                initialized,
                race,
                ports,
                exit,
            }
        }
    }

    async fn wait_for_cleanup(
        child: &mut tokio::process::Child,
    ) -> io::Result<std::process::ExitStatus> {
        tokio::time::timeout(CLEANUP_BOUND, child.wait())
            .await
            .map_err(|_| io::Error::other("service cleanup deadline"))?
    }

    async fn accept(listener: &UnixListener) -> (UnixStream, u32, SocketAddr) {
        let (socket, _) = listener.accept().await.expect("accept lifetime channel");
        let mut reader = AsyncBufReader::new(socket);
        let mut registration = String::new();
        reader
            .read_line(&mut registration)
            .await
            .expect("read fixture registration");
        let (pid, address) = registration
            .trim_end()
            .split_once(' ')
            .expect("registration");
        (
            reader.into_inner(),
            pid.parse().expect("PID"),
            address.parse().expect("port"),
        )
    }

    fn group(pid: u32) -> u32 {
        let output = BlockingCommand::new("/bin/ps")
            .args(["-o", "pgid=", "-p", &pid.to_string()])
            .output()
            .expect("read fixture process group");
        assert!(output.status.success(), "process group lookup for {pid}");
        String::from_utf8(output.stdout)
            .expect("ps UTF-8")
            .trim()
            .parse()
            .expect("process group")
    }

    async fn assert_cleanup(
        ports: [SocketAddr; 2],
        exit: tokio::task::JoinHandle<io::Result<std::process::ExitStatus>>,
    ) {
        let status = cleanup_outcome(ports, exit).await.expect("supervisor wait");
        assert!(status.success(), "service exit status: {status}");
    }

    async fn cleanup_outcome(
        ports: [SocketAddr; 2],
        exit: tokio::task::JoinHandle<io::Result<std::process::ExitStatus>>,
    ) -> io::Result<std::process::ExitStatus> {
        let closed = async {
            loop {
                let (service, helper) =
                    tokio::join!(TcpStream::connect(ports[0]), TcpStream::connect(ports[1]));
                if connection_refused(service) && connection_refused(helper) {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        };
        let ((), status) =
            tokio::time::timeout(CLEANUP_BOUND, async { tokio::join!(closed, exit) })
                .await
                .expect("both loopback ports closed and direct child reaped within bound");
        status.expect("supervisor task")
    }

    fn connection_refused(result: io::Result<TcpStream>) -> bool {
        match result {
            Ok(_) => false,
            Err(error) if error.kind() == io::ErrorKind::ConnectionRefused => true,
            // A queued connection can reset while the listener exits. Keep polling
            // until the kernel refuses a new connection.
            Err(error) if error.kind() == io::ErrorKind::ConnectionReset => false,
            Err(error) => panic!("unexpected loopback error: {error}"),
        }
    }

    async fn connect(
        fixture: Fixture,
    ) -> (
        McpDispatcher,
        [SocketAddr; 2],
        tokio::task::JoinHandle<io::Result<std::process::ExitStatus>>,
    ) {
        let transport = McpTransport::connect_supervised_stdio(
            "fixture".into(),
            fixture.stdout,
            fixture.stdin,
            fixture.guard,
        )
        .await
        .expect("handshake");
        (
            McpDispatcher::new("fixture".into(), transport),
            fixture.ports,
            fixture.exit,
        )
    }

    async fn call(dispatcher: &McpDispatcher) {
        let tools = dispatcher.list_tools().await.expect("list tools");
        assert_eq!(tools.len(), 1);
        let result = dispatcher
            .call_tool("echo", json!({}))
            .await
            .expect("tool call");
        assert_eq!(result["content"][0]["text"], "ok");
    }

    async fn test_cases() {
        let (first, first_ports, first_exit) = connect(Fixture::launch("normal").await).await;
        let (second, second_ports, second_exit) = connect(Fixture::launch("normal").await).await;
        call(&first).await;
        call(&second).await;
        let first_clone = first.clone();
        drop(first);
        for port in first_ports {
            TcpStream::connect(port)
                .await
                .expect("retained connection still open");
        }
        call(&first_clone).await;
        drop(first_clone);
        assert_cleanup(first_ports, first_exit).await;
        for port in second_ports {
            TcpStream::connect(port)
                .await
                .expect("sibling port still open");
        }
        call(&second).await;
        let (failing, failing_ports, failing_exit) =
            connect(Fixture::launch("fail-confirmation").await).await;
        call(&failing).await;
        drop(failing);
        let error = cleanup_outcome(failing_ports, failing_exit)
            .await
            .expect_err("host cleanup confirmation failure");
        assert_eq!(error.to_string(), "fixture cleanup confirmation failure");
        for port in second_ports {
            TcpStream::connect(port)
                .await
                .expect("sibling survives cleanup failure");
        }
        call(&second).await;
        drop(second);
        assert_cleanup(second_ports, second_exit).await;

        let (legacy, ports, exit) = connect(Fixture::launch("legacy").await).await;
        call(&legacy).await;
        drop(legacy);
        assert_cleanup(ports, exit).await;

        let fixture = Fixture::launch("never-polled").await;
        let startup = McpTransport::connect_supervised_stdio(
            "never-polled".into(),
            fixture.stdout,
            fixture.stdin,
            fixture.guard,
        );
        drop(startup);
        assert_cleanup(fixture.ports, fixture.exit).await;

        let fixture = Fixture::launch("stall").await;
        let startup = tokio::spawn(McpTransport::connect_supervised_stdio(
            "cancel".into(),
            fixture.stdout,
            fixture.stdin,
            fixture.guard,
        ));
        tokio::time::timeout(STARTUP_BOUND, fixture.initialized)
            .await
            .expect("MCP initialize received before cancellation deadline")
            .expect("initialize marker");
        startup.abort();
        assert!(matches!(startup.await, Err(error) if error.is_cancelled()));
        assert_cleanup(fixture.ports, fixture.exit).await;

        for mode in ["reject", "stall"] {
            let fixture = Fixture::launch(mode).await;
            let outcome = McpTransport::connect_supervised_stdio(
                mode.into(),
                fixture.stdout,
                fixture.stdin,
                fixture.guard,
            )
            .await;
            assert!(match (mode, outcome) {
                ("reject", Err(McpError::Rpc { message, .. })) =>
                    message.contains("initialization rejected"),
                ("stall", Err(McpError::Timeout { .. })) => true,
                _ => false,
            });
            assert_cleanup(fixture.ports, fixture.exit).await;
        }

        let race = Fixture::launch("race").await;
        let transport = McpTransport::connect_supervised_stdio(
            "race".into(),
            race.stdout,
            race.stdin,
            race.guard,
        )
        .await
        .expect("handshake");
        transport
            .request("ping", None)
            .await
            .expect("service responds and starts normal exit");
        let gate = race.race.expect("cleanup race gate");
        tokio::time::timeout(STARTUP_BOUND, gate.direct_exit)
            .await
            .expect("direct exit before deadline")
            .expect("direct exit observed");
        TcpStream::connect(race.ports[1])
            .await
            .expect("helper stays live before cleanup arbitration");
        drop(transport);
        assert_eq!(gate.attempts.load(Ordering::Relaxed), 0);
        gate.resume.send(()).expect("start cleanup arbitration");
        assert_cleanup(race.ports, race.exit).await;
        assert_eq!(gate.attempts.load(Ordering::Relaxed), 1);

        let fixture = Fixture::launch("exit").await;
        let transport = McpTransport::connect_supervised_stdio(
            "exit".into(),
            fixture.stdout,
            fixture.stdin,
            fixture.guard,
        )
        .await
        .expect("handshake");
        let dispatcher = McpDispatcher::new("exit".into(), transport.clone());
        call(&dispatcher).await;
        let ping = tokio::spawn(async move { transport.request("ping", None).await });
        assert_cleanup(fixture.ports, fixture.exit).await;
        assert!(ping.await.expect("ping task").is_err());
        drop(dispatcher);
    }
}
