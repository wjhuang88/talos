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
    for window in [2, 3] {
        let request = ComputerRequest::new(ComputerOperation::FocusWindow(WindowRef {
            session: Uuid::from_u128(1),
            window: Uuid::from_u128(window),
        }))?;
        let mut child = Command::new(&helper)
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
        if window == 2 {
            assert!(matches!(
                serde_json::from_slice::<ComputerSuccess>(&output.stdout)?,
                ComputerSuccess::Completed {}
            ));
        } else {
            assert!(matches!(
                serde_json::from_slice::<ComputerFailure>(&output.stdout)?,
                ComputerFailure::StaleTarget
            ));
        }
    }
    Ok(())
}
