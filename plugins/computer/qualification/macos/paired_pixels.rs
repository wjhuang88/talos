//! macOS window identity qualification for the pinned xcap checkout.
use std::{
    error::Error,
    fs,
    path::Path,
    thread,
    time::{Duration, Instant},
};
use xcap::Window;

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = std::env::args().collect();
    let [_, pid, nonce, phase, directory] = args.as_slice() else {
        return Err("expected PID, nonce, phase and baseline directory".into());
    };
    let pid: u32 = pid.parse()?;
    if nonce.len() != 32
        || !nonce.bytes().all(|b| b.is_ascii_hexdigit())
        || !matches!(phase.as_str(), "target" | "cover" | "overlap")
    {
        return Err("invalid fixture arguments".into());
    }
    if !objc2_core_graphics::CGPreflightScreenCaptureAccess() {
        eprintln!("screen recording permission denied before inventory");
        std::process::exit(77);
    }
    let title = |role| format!("Talos-I360-{nonce}-{role}");
    let deadline = Instant::now() + Duration::from_secs(5);
    let windows = loop {
        let mut visible = Vec::new();
        for window in Window::all()? {
            if window.pid().ok() == Some(pid) {
                let name = window.title()?;
                if name == title("target") || name == title("cover") {
                    visible.push((name, window));
                }
            }
        }
        let ready = match visible.as_slice() {
            [(name, _)] => phase != "overlap" && *name == title(phase.as_str()),
            [(front, a), (back, b)] => {
                phase == "overlap"
                    && *front == title("cover")
                    && *back == title("target")
                    && a.x()? == b.x()?
                    && a.y()? == b.y()?
                    && a.width()? == b.width()?
                    && a.height()? == b.height()?
            }
            _ => false,
        };
        if ready {
            break visible;
        }
        if Instant::now() >= deadline {
            return Err("fixture placement did not converge".into());
        }
        thread::sleep(Duration::from_millis(25));
    };
    for (name, window) in windows {
        let role = if name == title("cover") {
            "cover"
        } else {
            "target"
        };
        let id = window.id()?;
        let image = window.capture_image()?;
        if window.pid()? != pid || window.title()? != name || window.id()? != id {
            return Err("fixture identity changed during capture".into());
        }
        let (w, h) = image.dimensions();
        if w < 32 || h < 32 {
            return Err("empty fixture interior".into());
        }
        let mut pixels = Vec::new();
        for y in h / 4..h - h / 4 {
            for x in w / 4..w - w / 4 {
                pixels.extend_from_slice(&image.get_pixel(x, y).0);
            }
        }
        let path = Path::new(directory);
        let identity = format!("{id} {w} {h}");
        if phase == "overlap" {
            let other = if role == "cover" { "target" } else { "cover" };
            if fs::read_to_string(path.join(format!("{role}.id")))? != identity
                || fs::read(path.join(role))? != pixels
                || fs::read(path.join(other))? == pixels
            {
                return Err(format!("{role} baseline or swapped control failed").into());
            }
        } else {
            fs::write(path.join(format!("{role}.id")), identity)?;
            fs::write(path.join(role), &pixels)?;
        }
        println!("{phase} {role}: {w}x{h}, {} RGBA pixels", pixels.len() / 4);
    }
    Ok(())
}
