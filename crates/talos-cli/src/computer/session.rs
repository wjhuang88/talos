use super::ComputerCommand;
use anyhow::{Context, Result, ensure};
use std::{
    io::{self, IsTerminal, Write},
    sync::Arc,
    time::Duration,
};
use talos_core::computer::{
    ComputerOperation as Op, ComputerRequest, ComputerSuccess as Success, ElementRef, WindowRef,
};
use talos_tools::computer_host::{
    ComputerGrant, ComputerHost, ComputerHostError, ComputerPermissionResolver,
    ManagedComputerTool,
    local::{LocalApplication, LocalComputer, Reconciliation},
};
use tokio::{
    sync::Mutex,
    time::{Instant, timeout},
};
use tokio_util::sync::CancellationToken;

pub(super) const INTERACTION: Duration = Duration::from_secs(120);
const IDLE: Duration = Duration::from_secs(150);

/// A canonical local terminal, never provider input or an automation stream.
/// Nonblocking reads can be discarded on timeout without leaving a reader.
struct Terminal {
    #[cfg(target_os = "linux")]
    tty: tokio::io::unix::AsyncFd<std::fs::File>,
    #[cfg(target_os = "macos")]
    tty: std::fs::File,
}
#[cfg(windows)]
mod windows;
impl Terminal {
    fn open() -> Result<Self> {
        ensure!(
            io::stdin().is_terminal() && io::stdout().is_terminal() && io::stderr().is_terminal(),
            "Computer requires an interactive terminal. Pipes and redirected input are disabled"
        );
        #[cfg(unix)]
        let tty = {
            use std::os::unix::fs::OpenOptionsExt;
            std::fs::OpenOptions::new()
                .read(true)
                .custom_flags(libc::O_NONBLOCK)
                .open("/dev/tty")
                .context("open the controlling terminal")?
        };
        #[cfg(target_os = "linux")]
        let tty =
            tokio::io::unix::AsyncFd::new(tty).context("register the controlling terminal")?;
        Ok(Self {
            #[cfg(unix)]
            tty,
        })
    }

    async fn line(&self, prompt: &str) -> Result<String> {
        write!(io::stderr().lock(), "{prompt}")?;
        io::stderr().flush()?;
        #[cfg(windows)]
        return windows::line().await;
        #[cfg(unix)]
        self.read_line().await
    }

    #[cfg(unix)]
    async fn read_line(&self) -> Result<String> {
        let mut buffer = vec![0; talos_core::computer::MAX_REQUEST_BYTES + 1];
        #[cfg(target_os = "linux")]
        let length = loop {
            use std::io::Read;
            let mut ready = self.tty.readable().await?;
            if let Ok(result) = ready.try_io(|file| file.get_ref().read(&mut buffer)) {
                break result?;
            }
        };
        #[cfg(target_os = "macos")]
        let length = read_darwin_tty(&self.tty, &mut buffer).await?;
        buffer.truncate(length);
        ensure!(
            buffer.pop() == Some(b'\n') && !buffer.contains(&b'\n'),
            "expected one complete terminal line"
        );
        String::from_utf8(buffer).context("expected UTF-8 input")
    }

    async fn confirm(&self, details: &str) -> Result<bool> {
        // A new challenge prevents a pasted batch of requests from approving
        // itself. A decline, EOF or the wrong answer never creates a grant.
        let nonce = uuid::Uuid::new_v4().simple().to_string();
        let code = &nonce[..6];
        let prompt =
            format!("\n{details}\nType {code} to approve once, or press Enter to decline > ");
        Ok(timeout(INTERACTION, self.line(&prompt))
            .await
            .context("confirmation expired")??
            == code)
    }
}

// Darwin can reject kqueue registration on /dev/tty with EINVAL. Read the
// dedicated O_NONBLOCK descriptor in the calling future so cancellation leaves
// no reader behind to consume the next prompt. See ADR-158.
#[cfg(all(unix, any(target_os = "macos", test)))]
async fn read_darwin_tty(mut tty: &std::fs::File, buffer: &mut [u8]) -> io::Result<usize> {
    use std::io::Read;
    loop {
        match tty.read(buffer) {
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                tokio::time::sleep(Duration::from_millis(15)).await;
            }
            result => return result,
        }
    }
}

// Keep all target fields and the complete literal visible. Escape control and
// formatting characters, including terminal commands and bidirectional marks.
fn visible(text: &str) -> String {
    let mut display = String::new();
    for ch in text.chars() {
        match ch {
            '"' | '\'' | '\\' => display.push(ch),
            _ => display.extend(ch.escape_debug()),
        }
    }
    display
}

pub(super) fn operation(request: &ComputerRequest) -> Option<(&'static str, String)> {
    let action = match request.clone().into_operation() {
        Op::Capabilities {} => "Read supported operations",
        Op::OpenSession {} => "Open one session",
        Op::ListWindows { .. } => "Enumerate the application's windows",
        Op::ObserveSemantic(_) => "Observe editable control IDs without a screenshot",
        Op::SetValue { value, .. } if !value.contains('\0') => {
            "Replace the entire selected control value. Decline if you cannot independently identify it."
        }
        Op::CloseSession { .. } => "Close this session",
        _ => return None,
    };
    let text = serde_json::to_string(request).ok()?;
    Some((action, text))
}

struct Human {
    terminal: Arc<Mutex<Terminal>>,
    pid: u32,
    stop: CancellationToken,
}

#[async_trait::async_trait]
impl ComputerPermissionResolver for Human {
    fn take_grant(&self, _: &ComputerRequest) -> Option<ComputerGrant> {
        None
    }

    async fn request_grant(&self, request: &ComputerRequest) -> Option<ComputerGrant> {
        let (action, text) = operation(request)?;
        let prompt = format!("Computer · PID {} · {action}\n{}", self.pid, visible(&text));
        let input = self.terminal.lock().await;
        if self.stop.is_cancelled() {
            return None;
        }
        match input.confirm(&prompt).await {
            Ok(true) if !self.stop.is_cancelled() => {}
            Ok(_) => return None,
            Err(_) => {
                self.stop.cancel();
                return None;
            }
        }
        Some(ComputerGrant::new(
            request.clone(),
            Instant::now() + Duration::from_secs(20),
            self.stop.child_token(),
        ))
    }
}

pub(super) async fn run(command: ComputerCommand) -> Result<()> {
    let terminal = Terminal::open()?;
    let home = dirs::home_dir().context("Computer needs a local home directory")?;
    let (bundle, sha256, pid, agent) = match command {
        ComputerCommand::Recover => {
            let Some(record) = Reconciliation::pending(&home)? else {
                println!("No pending Computer write.");
                return Ok(());
            };
            ensure!(terminal.confirm("A previous write may have succeeded. Confirm only after checking the actual application independently and verifying the old helper is gone. This clears the pending record without retrying.").await?,
                "reconciliation declined. The pending record is unchanged");
            record.confirm()?;
            println!("Reconciled. Start a new session and observe again. No write was replayed.");
            return Ok(());
        }
        ComputerCommand::Session {
            bundle,
            sha256,
            pid,
            agent,
        } => (bundle, sha256, pid, agent),
    };
    let config = agent
        .then(talos_config::Config::load)
        .transpose()
        .context("load model configuration")?;
    let mode = if let Some(config) = &config {
        format!(
            "Send one instruction and opaque tool receipts to provider {} using model {}.",
            visible(&config.provider),
            visible(&config.model)
        )
    } else {
        "Local controls only. No model connection.".to_owned()
    };
    let app = Arc::new(LocalApplication::inspect(pid)?);
    let target = talos_plugin::archive::computer_target()
        .context("Unsupported build target for Computer.")?;
    let details = format!(
        "Run this native Computer build as your user for PID {pid}?\nApplication {:?}\nTarget {target}\nFile {}\nSHA-256 {sha256}\nOnly proceed if you trust this exact program and application. A digest cannot verify its publisher.\n{mode} Approve each operation separately.",
        app.executable(),
        visible(&bundle.to_string_lossy())
    );
    let selected = LocalComputer::select_application(&home, bundle, sha256, app.clone()).await?;
    let accepted = tokio::select! {
        biased;
        () = selected.revoked() => anyhow::bail!("The selected application or session changed."),
        result = terminal.confirm(&details) => result?,
    };
    ensure!(accepted, "Computer session declined");
    ensure!(app.live(), "The selected application or session changed.");
    let terminal = Arc::new(Mutex::new(terminal));
    let stop = CancellationToken::new();
    let host = Arc::new(selected.host(Arc::new(Human {
        terminal: terminal.clone(),
        pid,
        stop: stop.clone(),
    })));
    let mut owner = crate::provider_setup::ProviderOwner::default();
    let result = tokio::select! {
        biased;
        ()=selected.revoked()=>Err(anyhow::anyhow!("The selected application or session changed.")),
        ()=stop.cancelled()=>Err(anyhow::anyhow!("Computer confirmation interrupted or expired")),
        _=tokio::signal::ctrl_c()=>Err(anyhow::anyhow!("Computer session interrupted")),
        result=async {
            if let Some(config)=config { model_turn(&mut owner,host,terminal,stop.clone(), &config).await }
            else { manual(&host,&terminal,&stop).await }
        }=>result,
    };
    stop.cancel();
    let startup_error = selected.startup_error();
    let cleanup = selected.shutdown().await;
    owner.finish(cleanup.map_err(anyhow::Error::from)).await?;
    match startup_error {
        Some(message) => result.context(message),
        None => result,
    }
}

#[derive(Default)]
struct Cursor {
    session: Option<uuid::Uuid>,
    windows: Vec<WindowRef>,
    controls: Vec<ElementRef>,
}

fn at<T: Clone>(items: &[T], number: &str) -> Option<T> {
    items
        .get(number.parse::<usize>().ok()?.checked_sub(1)?)
        .cloned()
}

impl Cursor {
    fn request(&self, line: &str) -> Option<Vec<u8>> {
        // SDK authors can also enter one original v1 object. Never normalize
        // an untrusted request before ComputerHost performs strict parsing.
        if line.starts_with('{') {
            return Some(line.as_bytes().to_vec());
        }
        let op = match line {
            "caps" => Op::Capabilities {},
            "open" => Op::OpenSession {},
            "windows" => Op::ListWindows {
                session: self.session?,
            },
            "close" => Op::CloseSession {
                session: self.session?,
            },
            _ if line.starts_with("observe ") => {
                Op::ObserveSemantic(at(&self.windows, &line[8..])?)
            }
            _ => {
                let (number, text) = line.strip_prefix("set ")?.split_once(' ')?;
                Op::SetValue {
                    target: at(&self.controls, number)?,
                    value: serde_json::from_str(text).ok()?,
                }
            }
        };
        serde_json::to_vec(&ComputerRequest::new(op).ok()?).ok()
    }

    fn record(&mut self, result: Success) {
        match result {
            Success::SessionOpened(session) => self.session = Some(session),
            Success::Windows(windows) => {
                self.windows = windows;
                self.controls.clear();
            }
            Success::SemanticObserved {
                observation,
                elements,
            } => {
                self.controls = elements
                    .into_iter()
                    .map(|element| ElementRef {
                        observation: observation.clone(),
                        element,
                    })
                    .collect();
            }
            Success::Completed {} => self.controls.clear(),
            _ => {}
        }
    }
}

async fn manual(
    host: &ComputerHost,
    terminal: &Mutex<Terminal>,
    stop: &CancellationToken,
) -> Result<()> {
    eprintln!(
        "Commands in order: caps, open, windows, observe N, set N \"text\", close. Use quit to stop.\nCount from 1 in the last list. Check the target independently before writing."
    );
    let mut cursor = Cursor::default();
    loop {
        let input = terminal.lock().await;
        let line = timeout(IDLE, input.line("computer> "))
            .await
            .context("idle session expired")??;
        drop(input);
        if line == "quit" {
            return Ok(());
        }
        let Some(bytes) = cursor.request(&line) else {
            eprintln!(
                "Invalid command or selection. Choose a current number and use a JSON string for text."
            );
            continue;
        };
        let closing = matches!(
            ComputerRequest::parse(&bytes).map(ComputerRequest::into_operation),
            Ok(Op::CloseSession { .. })
        );
        let invocation =
            match host.prepare(&bytes, Instant::now() + INTERACTION, stop.child_token()) {
                Ok(invocation) => invocation,
                Err(_) => {
                    eprintln!("Invalid Computer request.");
                    continue;
                }
            };
        match invocation.execute().await {
            Ok(text) => {
                let receipt = serde_json::from_str(&text).context("invalid Computer receipt")?;
                cursor.record(receipt);
                println!("{text}");
                if closing {
                    return Ok(());
                }
            }
            Err(ComputerHostError::Denied) if !stop.is_cancelled() => {
                eprintln!("Operation declined or unsupported.")
            }
            Err(error) => return Err(error.into()),
        }
    }
}

async fn model_turn(
    owner: &mut crate::provider_setup::ProviderOwner,
    host: Arc<ComputerHost>,
    terminal: Arc<Mutex<Terminal>>,
    stop: CancellationToken,
    config: &talos_config::Config,
) -> Result<()> {
    let key = config
        .api_key()
        .map_err(|_| anyhow::anyhow!("configure a model first"))?;
    let provider = owner
        .build(config, &key, false)
        .map_err(|_| anyhow::anyhow!("configure a valid Computer model provider first"))?;
    let instruction = timeout(
        IDLE,
        terminal
            .lock()
            .await
            .line("One instruction for the configured model > "),
    )
    .await
    .context("instruction expired")??;
    ensure!(!instruction.trim().is_empty(), "no instruction supplied");
    let tool = Arc::new(ManagedComputerTool::new(host, stop, INTERACTION));
    let agent = computer_agent(config, provider, tool)?;
    let response = timeout(Duration::from_secs(600), agent.run(instruction))
        .await
        .context("Computer model turn expired")?
        .map_err(|_| anyhow::anyhow!("Computer model turn did not complete"))?;
    println!("{}", visible(&response));
    Ok(())
}

// A single in-memory Agent turn. Session composition would also install
// process and checkpoint tools. Here only the selected Computer is registered.
fn computer_agent(
    config: &talos_config::Config,
    provider: Arc<dyn talos_core::provider::LanguageModel>,
    tool: Arc<ManagedComputerTool>,
) -> Result<talos_agent::Agent> {
    let mut tools = talos_core::tool::ToolRegistry::new();
    tools.register(tool);
    let mut agent =
        talos_agent::Agent::with_security(provider, tools, None, None, std::env::current_dir()?)
            .with_permission_deadline(INTERACTION);
    agent.set_tool_protocol(config.tool_protocol());
    crate::mode_runtime::set_request_budget_spec(&mut agent, config);
    agent.set_custom_prompt("Use only the computer tool, version talos.computer.executor/v1. Open one session, list_windows, then observe_semantic on the requested window. Window and element IDs are opaque. Use set_value only for an explicit replacement on an unambiguous target. Never infer content or focus. Stop on any denial, failure or uncertainty. Never replay. Close the session when finished.".into());
    Ok(agent)
}

#[cfg(test)]
mod tests;
