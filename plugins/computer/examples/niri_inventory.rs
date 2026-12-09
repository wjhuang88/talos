//! Qualify inventory in an explicitly provisioned disposable niri session.
#[cfg(target_os = "linux")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use std::os::unix::net::UnixStream;
    use std::time::{Duration, Instant};
    use talos_computer_helper::niri::NiriSession;
    let path = std::env::args_os()
        .nth(1)
        .ok_or("expected disposable compositor socket")?;
    let mut session = NiriSession::new(UnixStream::connect(path)?);
    let inventory = session.inventory(
        Instant::now() + Duration::from_secs(2),
        &AtomicBool::new(false),
    )?;
    let again = session.inventory(
        Instant::now() + Duration::from_secs(2),
        &AtomicBool::new(false),
    )?;
    if inventory.len() != 2
        || inventory.iter().any(|token| !again.contains(token))
        || again.len() != 2
    {
        return Err("expected the same two fixture windows".into());
    }
    use std::sync::atomic::AtomicBool;
    use talos_computer_helper::niri::FocusFailure;
    let deadline = || Instant::now() + Duration::from_secs(2);
    assert_eq!(
        session.focus(inventory[0], deadline(), &AtomicBool::new(true)),
        Err(FocusFailure::CancelledBeforeEffect)
    );
    assert_eq!(
        session.focus(inventory[0], Instant::now(), &AtomicBool::new(false)),
        Err(FocusFailure::CancelledBeforeEffect)
    );
    for token in inventory {
        session
            .focus(token, deadline(), &AtomicBool::new(false))
            .map_err(|failure| format!("focus failed: {failure:?}"))?;
    }
    println!("Both fixture targets confirmed by compositor focus readback.");
    println!("Two native window references verified across repeated inventory.");
    Ok(())
}

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("This qualification requires a disposable Linux niri session.");
    std::process::exit(1);
}
