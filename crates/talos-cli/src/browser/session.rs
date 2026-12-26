use anyhow::{Context, Result, bail, ensure};
use serde_json::json;
use std::{
    fs::{File, OpenOptions},
    io::{self, IsTerminal, Read, Write},
    os::unix::fs::OpenOptionsExt,
    path::Path,
    time::Duration,
};
use talos_tools::browser_executor::{
    BrowserDocumentOrigin, BrowserHostError, BrowserOperation as Op, BrowserOrigin,
    BrowserPermissionEvaluator, BrowserPermissionResource, BrowserPermissionTarget as Target,
    ExactBrowserPermissionEvaluator, local::LocalBrowser,
};
use tokio::{
    io::unix::AsyncFd,
    signal::unix::{SignalKind, signal},
    time::{Instant, timeout_at},
};
use tokio_util::sync::CancellationToken;

const INTERACTION: Duration = Duration::from_secs(120);
const TOP: &str = "http://127.0.0.1:18080";
const CHILD: &str = "http://127.0.0.1:18081";

struct Terminal(AsyncFd<File>);

impl Terminal {
    fn open() -> Result<Self> {
        ensure!(
            io::stdin().is_terminal() && io::stdout().is_terminal() && io::stderr().is_terminal(),
            "Browser requires an interactive terminal. Pipes and redirects are disabled"
        );
        // Prompts and replies use the same controlling terminal. No background
        // reader survives a timeout, interruption or dropped approval.
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .custom_flags(libc::O_NONBLOCK)
            .open("/dev/tty")?;
        Ok(Self(AsyncFd::new(file)?))
    }

    fn show(&self, text: &str) -> Result<()> {
        writeln!(self.0.get_ref(), "{text}")?;
        Ok(())
    }

    async fn line(&self, prompt: &str) -> Result<String> {
        self.0.get_ref().write_all(prompt.as_bytes())?;
        // Linux canonical input can silently truncate a line to 4095 bytes
        // plus newline. Never authorize a prefix at that boundary.
        let mut buffer = [0; 4096];
        let length = loop {
            let mut ready = self.0.readable().await?;
            if let Ok(result) = ready.try_io(|fd| fd.get_ref().read(&mut buffer)) {
                break result?;
            }
        };
        ensure!(length < buffer.len(), "Browser terminal line too long");
        let line = buffer[..length]
            .strip_suffix(b"\n")
            .filter(|line| !line.contains(&b'\n'))
            .context("Browser requires one complete terminal line")?;
        Ok(std::str::from_utf8(line)
            .context("Browser requires UTF-8 input")?
            .to_owned())
    }

    async fn timed_line(&self, prompt: &str, expired: &'static str) -> Result<String> {
        let deadline = Instant::now() + INTERACTION;
        let input = timeout_at(deadline, self.line(prompt))
            .await
            .context(expired)?;
        // Tokio polls ready input first, even on a late wake after suspension.
        ensure!(Instant::now() < deadline, "{expired}");
        input
    }

    async fn confirm(&self, details: &str) -> Result<bool> {
        let nonce = std::panic::catch_unwind(uuid::Uuid::new_v4)
            .map_err(|_| anyhow::anyhow!("Browser confirmation unavailable"))?
            .simple()
            .to_string();
        let code = &nonce[..8];
        let prompt =
            format!("{details}\nType {code} to approve once, or press Enter to decline > ");
        Ok(self
            .timed_line(&prompt, "Browser confirmation expired")
            .await?
            == code)
    }

    fn failure(&self, error: BrowserHostError, op: Option<Op>) -> Result<()> {
        self.show(&error.to_prepared(op).into_output().result.content)
    }
}

// Display only exact origins from this fixture. No request strings, private
// references or debug formatting cross the permission boundary.
fn origin(value: &BrowserOrigin) -> Option<&'static str> {
    [TOP, CHILD]
        .into_iter()
        .find(|url| BrowserOrigin::from_effective_url(url).as_ref() == Ok(value))
}

fn challenge(resource: &BrowserPermissionResource) -> Option<String> {
    let op = resource.operation;
    let details = match (&resource.target, op) {
        (Target::SessionInventory, Op::TabList) => {
            return Some(format!(
                "List tabs (tab-list). The first approval starts one isolated test tab at {TOP}."
            ));
        }
        (
            Target::FrameInventory {
                tab,
                top_origin: BrowserDocumentOrigin::Http(top),
            },
            Op::FrameTree,
        ) => json!({"operation": op, "tabRef": tab, "topOrigin": origin(top)?}),
        (
            Target::Observe {
                scope,
                operation,
                element: None,
            },
            Op::Read | Op::Snapshot,
        ) if *operation == op => {
            json!({"operation":op, "tabRef": scope.tab, "topOrigin":origin(&scope.top_origin)?,
                "frameRef":scope.frame,"frameOrigin":origin(&scope.frame_origin)?})
        }
        (
            Target::Interact {
                scope,
                operation: Op::Click,
                element: Some((snapshot, element)),
            },
            Op::Click,
        ) => json!({"operation":op, "tabRef":scope.tab,"topOrigin":origin(&scope.top_origin)?,
                "frameRef":scope.frame,"frameOrigin":origin(&scope.frame_origin)?,
                "snapshotRef":snapshot,"elementRef":element,"button":"Increment"}),
        _ => return None,
    };
    Some(format!("Browser approval\n{details}"))
}

async fn interact(tty: &Terminal, session: &mut LocalBrowser) -> Result<()> {
    tty.show("Browser ready. Enter one v2 JSON request or quit. Each operation needs a new approval.\nStart with {\"protocolVersion\":2,\"operation\":\"tab-list\"}")?;
    loop {
        let line = tokio::select! {
            biased;
            _ = session.disconnected() => bail!("Browser disconnected or interrupted"),
            input = tty.timed_line("browser > ", "Browser session idle timeout") => input?,
        };
        if line == "quit" {
            return Ok(());
        }
        let (invocation, resource) = match session.prepare(&line) {
            Ok(pair) => pair,
            Err(error) => {
                tty.failure(error, None)?;
                continue;
            }
        };
        let op = Some(resource.operation);
        let details = challenge(&resource).context("Browser target unavailable")?;
        let approved = tokio::select! {
            biased;
            _ = session.disconnected() => {
                tty.failure(BrowserHostError::Denied,op)?;
                bail!("Browser disconnected or interrupted before approval")
            },
            result = tty.confirm(&details) => result,
        };
        if !matches!(approved, Ok(true)) {
            let reason = session
                .discard(invocation)
                .err()
                .unwrap_or(BrowserHostError::Denied);
            tty.failure(reason, op)?;
            approved?;
            continue;
        }
        let evaluator = ExactBrowserPermissionEvaluator::for_resource(resource.clone());
        let Ok(grant) = evaluator.evaluate(&resource) else {
            let reason = session
                .discard(invocation)
                .err()
                .unwrap_or(BrowserHostError::Denied);
            tty.failure(reason, op)?;
            continue;
        };
        match session.execute_prepared(invocation, grant).await {
            Ok(result) => {
                tty.show(result.model_json())?;
                ensure!(
                    !result.is_failure(),
                    "Browser helper refused the operation. Session ended"
                );
            }
            Err(error) => {
                tty.failure(error, op)?;
                ensure!(
                    error != BrowserHostError::Indeterminate,
                    "Browser outcome unknown. Do not retry"
                );
            }
        }
    }
}

async fn selected(
    bundle: &Path,
    sha256: &str,
    chromium: &Path,
    cancel: CancellationToken,
) -> Result<()> {
    let tty = Terminal::open()?;
    ensure!(
        bundle.is_absolute()
            && bundle.extension().is_some_and(|s| s == "tbnd")
            && sha256.len() == 64
            && sha256.bytes().all(|b| matches!(b,b'0'..=b'9'|b'a'..=b'f')),
        "Expected an absolute .tbnd path and a lowercase whole-file SHA-256"
    );
    let setup = format!(
        "Run the selected native Browser helper with your account privileges for this session?\nSHA-256 {sha256}\nVerify the build independently. Setup grants no browser operation."
    );
    tokio::select! {
        biased;
        _ = cancel.cancelled() => bail!("Browser setup interrupted"),
        result = tty.confirm(&setup) => if !result? { return tty.show("Browser setup declined.") },
    }
    let mut session = LocalBrowser::select(bundle, sha256, chromium, cancel).await?;
    let result = interact(&tty, &mut session).await;
    session.shutdown().await?;
    result?;
    tty.show("Browser session stopped.")
}

pub(super) async fn run(bundle: &Path, sha256: &str, chromium: &Path) -> Result<()> {
    let mut interrupt = signal(SignalKind::interrupt())?;
    let mut terminate = signal(SignalKind::terminate())?;
    let mut hangup = signal(SignalKind::hangup())?;
    let cancel = CancellationToken::new();
    let run = selected(bundle, sha256, chromium, cancel.clone());
    tokio::pin!(run);
    tokio::select! {
        biased;
        _ = interrupt.recv() => (),
        _ = terminate.recv() => (),
        _ = hangup.recv() => (),
        result = &mut run => return result,
    }
    cancel.cancel();
    run.await
}
