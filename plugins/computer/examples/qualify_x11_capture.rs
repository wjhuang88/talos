//! Run via qualification/linux/replay-helper-capture.sh against its private Xvfb.
#[cfg(target_os = "linux")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use std::{
        cell::Cell,
        io,
        os::unix::net::UnixStream,
        time::{Duration, Instant},
    };
    use talos_computer_helper::x11::{ObservationRequest, with_observed_window};
    use uuid::Uuid;
    use x11rb::{
        connection::Connection,
        protocol::xproto::{
            ConfigureWindowAux, ConnectionExt, CreateWindowAux, ImageFormat, ImageOrder,
            WindowClass,
        },
        rust_connection::{DefaultStream, RustConnection},
    };

    let path = std::env::args_os()
        .nth(1)
        .ok_or("expected private fixture socket path")?;
    let (stream, _) = DefaultStream::from_unix_stream(UnixStream::connect(&path)?)?;
    let c = RustConnection::connect_to_stream_with_auth_info(stream, 0, vec![], vec![])?;
    let root = &c.setup().roots[0];
    let target = c.generate_id()?;
    let cover = c.generate_id()?;
    for (window, color) in [(target, 0xff00), (cover, 0xff0000)] {
        c.create_window(
            root.root_depth,
            window,
            root.root,
            30,
            30,
            160,
            120,
            0,
            WindowClass::INPUT_OUTPUT,
            root.root_visual,
            &CreateWindowAux::new().background_pixel(color),
        )?
        .check()?;
        c.map_window(window)?.check()?;
    }
    // Positive control on the private server: the covering window is red at every target pixel.
    let control = c
        .get_image(ImageFormat::Z_PIXMAP, root.root, 30, 30, 160, 120, u32::MAX)?
        .reply()?;
    assert_eq!(control.depth, 24);
    assert_eq!(control.data.len(), 76_800);
    assert!(control.data.as_chunks::<4>().0.iter().all(|pixel| {
        let value = if c.setup().image_byte_order == ImageOrder::LSB_FIRST {
            u32::from_le_bytes(*pixel)
        } else {
            u32::from_be_bytes(*pixel)
        };
        value & 0xffffff == 0xff0000
    }));
    let mut previous = None;
    for scenario in [
        "overlap",
        "wrong-session",
        "previous-observation",
        "revoke",
        "revoke-before-return",
        "resize",
        "destroy",
    ] {
        let revoked = std::sync::atomic::AtomicBool::new(false);
        let checks = Cell::new(0);
        let result = with_observed_window(
            UnixStream::connect(&path)?,
            0,
            (vec![], vec![]),
            Instant::now() + Duration::from_secs(10),
            ObservationRequest {
                revoked: &revoked,
                session: Uuid::from_u128(1),
                locator: target,
                byte_budget: 76_800,
            },
            |observed| {
                match scenario {
                    "resize" => c
                        .configure_window(target, &ConfigureWindowAux::new().width(80))
                        .map_err(io::Error::other)?
                        .check()
                        .map_err(io::Error::other)?,
                    "destroy" => c
                        .destroy_window(target)
                        .map_err(io::Error::other)?
                        .check()
                        .map_err(io::Error::other)?,
                    _ => {}
                }
                let reference = observed.reference();
                let mut requested = reference;
                if scenario == "wrong-session" {
                    requested.session = Uuid::from_u128(2);
                }
                if scenario == "previous-observation" {
                    requested = previous.expect("prior observation");
                }
                previous = Some(reference);
                let captured = observed.capture(requested, |checked| {
                    assert_eq!(checked, reference);
                    checks.set(checks.get() + 1);
                    if scenario == "revoke-before-return" && checks.get() == 2 {
                        revoked.store(true, std::sync::atomic::Ordering::Release);
                    }
                    scenario != "revoke" || checks.get() == 1
                });
                if scenario == "revoke-before-return" {
                    assert_eq!(
                        captured.as_ref().err().map(io::Error::kind),
                        Some(io::ErrorKind::PermissionDenied)
                    );
                }
                captured
            },
        );
        match scenario {
            "overlap" => {
                let frame = result?;
                let reference = previous.expect("observed window");
                assert_eq!(frame.receipt.observation.window, reference);
                assert_ne!(frame.receipt.observation.observation, reference.window);
                assert_eq!((frame.receipt.width, frame.receipt.height), (160, 120));
                let metadata = serde_json::to_value(&frame.receipt)?;
                assert_eq!(
                    metadata,
                    serde_json::json!({
                        "observation": {"window":reference, "observation":frame.receipt.observation.observation},
                        "width":160, "height":120, "elements":[]
                    })
                );
                let pixels = frame.rgba;
                assert_eq!(pixels.len(), 76_800);
                assert!(
                    pixels
                        .as_chunks::<4>()
                        .0
                        .iter()
                        .all(|p| *p == [0, 255, 0, 255])
                );
            }
            "wrong-session" | "previous-observation" => {
                assert_eq!(
                    result.err().expect("capture refused").kind(),
                    io::ErrorKind::PermissionDenied
                );
                assert_eq!(checks.get(), 0);
            }
            "revoke" | "revoke-before-return" => {
                assert_eq!(
                    result.err().expect("capture refused").kind(),
                    io::ErrorKind::PermissionDenied
                );
                assert_eq!(checks.get(), 2);
            }
            _ => {
                assert_eq!(checks.get(), 1);
                assert!(result.is_err());
            }
        }
        println!("{scenario} passed");
    }
    Ok(())
}
#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("X11 qualification requires Linux Xvfb");
    std::process::exit(2);
}
