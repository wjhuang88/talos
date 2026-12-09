//! Exercise an independently built desktop fixture helper with public v1 types.
use std::io::Write;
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
    let [target] = windows.as_slice() else {
        return Err("expected one fixture window".into());
    };
    if target.session != session {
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
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while child.try_wait()?.is_none() {
        if std::time::Instant::now() >= deadline {
            child.kill()?;
            child.wait()?;
            return Err("desktop fixture timed out after dispatch".into());
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let output = child.wait_with_output()?;
    if !output.status.success() {
        return Err("fixture helper failed".into());
    }
    Ok(output.stdout)
}
