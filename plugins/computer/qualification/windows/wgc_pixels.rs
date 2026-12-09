//! Qualification example for the pinned xcap checkout, on a disposable desktop.
use std::error::Error;
use xcap::Window;

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let pid: u32 = args.next().ok_or("missing fixture PID")?.parse()?;
    let nonce: String = args.next().ok_or("missing fixture nonce")?;
    if nonce.len() != 32 || !nonce.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("invalid fixture nonce".into());
    }
    // The candidate itself only warns when the macOS preflight fails.
    #[cfg(target_os = "macos")]
    if !objc2_core_graphics::CGPreflightScreenCaptureAccess() {
        eprintln!("screen recording permission denied before inventory");
        std::process::exit(77);
    }
    let windows = Window::all()?;
    let mut cover_index = None;
    for (role, expected) in [("cover", [255, 0, 0]), ("target", [0, 255, 0])] {
        let title = format!("Talos-I360-{nonce}-{role}");
        let matches =
            |w: &Window| w.pid().ok() == Some(pid) && w.title().ok().as_ref() == Some(&title);
        let mut matching = windows.iter().enumerate().filter(|(_, w)| matches(w));
        let (index, window) = matching.next().ok_or("fixture window unavailable")?;
        if matching.next().is_some() {
            return Err("duplicate fixture identity".into());
        }
        if role == "cover" {
            cover_index = Some(index);
        } else if !cover_index.is_some_and(|cover| cover < index) {
            return Err("cover not above target in window inventory".into());
        }
        let image = window.capture_image()?;
        if !matches(window) {
            return Err("fixture identity changed".into());
        }
        let (width, height) = image.dimensions();
        if width < 32 || height < 32 {
            return Err("empty fixture interior".into());
        }
        // Exclude DWM decorations. Compare every source pixel in the central quarter.
        let mut checked = 0u64;
        for y in height / 4..height - height / 4 {
            for x in width / 4..width - width / 4 {
                if image.get_pixel(x, y).0[..3] != expected {
                    return Err(format!("{role} interior color mismatch").into());
                }
                checked += 1;
            }
        }
        println!("{role}: {width}x{height}, {checked} interior pixels matched");
    }
    Ok(())
}
