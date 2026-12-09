//! Exercise an independently built desktop fixture helper with public v1 types.
use std::io::{Read, Write};
use std::process::{Command, Stdio};
use talos_core::computer::{
    ComputerFailure, ComputerOperation, ComputerRequest, ComputerSuccess, WindowRef,
};
use uuid::Uuid;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let helper = std::env::args_os()
        .nth(1)
        .ok_or("expected path to fixture helper")?;
    let session = Uuid::from_u128(1);
    let inventory = invoke(&helper, ComputerOperation::ListWindows { session })?;
    let ComputerSuccess::Windows(windows) = serde_json::from_slice(&inventory)? else {
        return Err("expected window inventory".into());
    };
    let Some(target) = windows.first() else {
        return Err("expected fixture windows".into());
    };
    if windows.iter().any(|window| window.session != session) {
        return Err("inventory returned a different session".into());
    }
    let focused = invoke(&helper, ComputerOperation::FocusWindow(target.clone()))?;
    assert!(matches!(
        serde_json::from_slice::<ComputerSuccess>(&focused)?,
        ComputerSuccess::Completed {}
    ));
    let stale = invoke(
        &helper,
        ComputerOperation::FocusWindow(WindowRef {
            session,
            window: Uuid::from_u128(3),
        }),
    )?;
    assert!(matches!(
        serde_json::from_slice::<ComputerFailure>(&stale)?,
        ComputerFailure::StaleTarget
    ));
    Ok(())
}

fn invoke(
    helper: &std::ffi::OsStr,
    operation: ComputerOperation,
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let request = ComputerRequest::new(operation)?;
    let mut child = Command::new(helper)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    child
        .stdin
        .take()
        .ok_or("missing helper stdin")?
        .write_all(&serde_json::to_vec(&request)?)?;
    // Drain concurrently: a valid inventory can exceed the platform pipe capacity.
    let stdout = child.stdout.take().ok_or("missing helper stdout")?;
    let (send, receive) = std::sync::mpsc::sync_channel(1);
    const MAX_OUTPUT: usize = 16 * 1024 + 1; // JSON plus the fixture newline.
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let result = stdout.take(MAX_OUTPUT as u64 + 1).read_to_end(&mut bytes);
        let _ = send.send(result.map(|_| bytes));
    });
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    let output =
        receive.recv_timeout(deadline.saturating_duration_since(std::time::Instant::now()));
    let outcome = match output {
        Ok(Ok(bytes)) if bytes.len() <= MAX_OUTPUT => Ok(bytes),
        Ok(Ok(_)) => Err("oversized fixture response"),
        Ok(Err(_)) => Err("fixture output read failed"),
        Err(_) => Err("fixture output unavailable before deadline"),
    };
    while outcome.is_ok() && std::time::Instant::now() < deadline {
        if let Some(status) = child.try_wait()? {
            if !status.success() {
                return Err("fixture helper failed".into());
            }
            return Ok(outcome?);
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    if child.try_wait()?.is_none() {
        child.kill()?;
    }
    child.wait()?;
    Err(outcome
        .err()
        .unwrap_or("desktop fixture timed out after dispatch")
        .into())
}
