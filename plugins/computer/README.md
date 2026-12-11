# Desktop helper fixture

This standalone Rust workspace exercises the v1 window inventory and focus contracts against
a deterministic in-process desktop. It requires no display server or desktop
permission. Run these commands from this directory or an exported copy.

```sh
cargo build --locked
cargo test --locked
cargo run --locked --quiet < v1/request.json
```

The fixture recognizes session UUID 1 and window UUID 2 (in full UUID form).
The sample prints `{"completed":{}}`. An unknown window prints `"stale_target"`.
Malformed input exits unsuccessfully before dispatch.

To enumerate the fixture window, focus its returned token, and check stale-target refusal with the Talos SDK, run from the Talos repository root:

```sh
cargo build --locked --manifest-path plugins/computer/Cargo.toml
cargo run --locked -p talos-core --example computer_helper_interop -- plugins/computer/target/debug/talos-computer-helper
```

The example serializes SDK requests, starts the fixture and decodes its output
with the public success and failure types. Successful validation exits zero.
The stdin/stdout interface is a development harness. Production transport,
installation and signing belong to PLUGIN-002.

## Linux candidate qualification (I359)

On 2026-12-09 the I355 candidate at `2982298a342024a05cb759faa2121f1543e57616` built with `cargo +1.99.0 build --locked --bin computer-use-linux`. The local debug executable had SHA-256 `e82b4dd48e0d61c71213179730c6c3eebf9a70e431af2e6300e9a49f73318e5e`.

On Arch Linux, Xvfb 21.1.26-1 provided a disposable 800×600 X11 display without a window manager. The test used private PID, network and mount namespaces, a fresh home and runtime directory, a private D-Bus session and no host input devices. Running the candidate's `doctor` exited 0. Its D-Bus introspection activated desktop portal services, including the permission store and documents portal. The documents portal's FUSE mount failed in this environment. Consequently, the upstream doctor is unsuitable for implicit Talos capability discovery.

The report preferred xdotool for input and X11 for screenshots and listed zero window-control routes. The upstream X11 screenshot path reads the root drawable. The run exercised diagnostics only. Window-private capture, target-bound input, cancellation, and desktop-specific Wayland behavior still require separate native tests before advertising those capabilities.

A second Xvfb run mapped two 200×140 Xlib windows with separate key-event counters. A positive control focused each window in turn and delivered one key to each. With B still focused, the candidate's stdio MCP fixture sent `press_key` naming A by title. The candidate reported it could not focus the target; both counters remained at one. This is a measured refusal on bare Xvfb. It establishes neither successful target-bound delivery nor behavior under a compositor. In the same session the candidate's screenshot command reported an 800×600 X11 PNG (8,750 bytes), the dimensions of the entire display. This route cannot be advertised as a private capture of either 200×140 window.

On nested niri 26.04 (8ed0da4), using software rendering over the isolated Xvfb parent, the candidate's windows command found both native Wayland GTK entry windows. Their distinct compositor IDs, titles and focus flags matched niri IPC. Starting with B focused, a targeted press_key for A returned failure because the private portal lacked RemoteDesktop.CreateSession. An independent compositor query then showed A focused: a reported input failure can still change desktop state. The response reported no ydotool replay. After closing A, retrying discovery by its old window ID through a separate test request produced “No window matched” before input. This run measured inventory, focus change and stale-ID refusal; key delivery and revocation require independent evidence. Treat focus changes as effects when mapping upstream failures to the domain contract.

### Replaying the Linux qualification

Build the pinned candidate above. On an Arch Linux test host with bubblewrap, Xvfb, Xlib headers, a C compiler, xdotool, Python 3, jq, dbus-run-session, niri, zenity and software-rendering Mesa, run both commands from the exported helper directory. Supply the absolute paths to the built candidate and Xvfb. The C listener is a test window only and is compiled in a temporary directory.

```sh
sh qualification/linux/replay.sh x11 /absolute/path/to/computer-use-linux /absolute/path/to/Xvfb
sh qualification/linux/replay.sh niri /absolute/path/to/computer-use-linux /absolute/path/to/Xvfb
```

For X11, record the positive control, screenshot dimensions and backend, targeted response and final event sequence (ready, A, B). For niri, compare the compositor and candidate window IDs, inspect the targeted response, then record the compositor's focused ID and the response for the destroyed target. Record local software versions and executable digest alongside the results. Portal availability may differ; inspect the actual effects on that session.

### Replaying X11 window capture and lifetime checks

On a host with the Xlib and XComposite development headers, run the isolated pixel fixture:

```sh
sh qualification/linux/replay.sh x11-capture /absolute/path/to/Xvfb
```

On 24-bit Xvfb the fully covered green window's named pixmap contains 19,200 green pixels while the same rectangle on the fixture display contains 19,200 red pixels. After resize, repaint and destruction, the original and resized pixmaps still contain the old green and new blue images. The fixture checks every pixel in memory. A production adapter must independently prove live target identity, geometry generation and current disclosure authorization. This experiment qualifies XComposite behavior only.

### Native niri inventory and focus

The Linux library accepts an already-connected compositor socket supplied by the caller. Inventory issues opaque references scoped to that connection. Focus rechecks existence, sends one ID-addressed action and reads back the compositor's focused window. Disconnect or revocation after dispatch produces an indeterminate outcome. No backend reconnect or retry occurs. The default stdin fixture continues to use its simulated desktop.

In a disposable niri session with exactly two consenting fixture windows, run the following from the helper directory. The example focuses both fixture windows.

```sh
cargo run --locked --example niri_inventory -- "$NIRI_SOCKET"
```

On nested niri 26.04, both window references were stable across repeated reads and both focus actions passed compositor readback. Socket-pair tests cover revocation and disconnect after dispatch. Keyboard input, private capture and production carrier integration remain pending.

### Isolated X11 window capture qualification

From this directory, build the optional Linux adapter and run its fixture with an
absolute path to Xvfb. The launcher requires Bubblewrap and starts its own X server
in private namespaces. The example creates both windows itself.

```sh
cargo build --locked --features x11 --example qualify_x11_capture
sh qualification/linux/replay-helper-capture.sh target/debug/examples/qualify_x11_capture /absolute/path/to/Xvfb
```

The fixture checks that the visible region is red while capture of the covered
window returns 19,200 green pixels. It rejects a different session and a token from an earlier observation before consulting the grant. It also checks refusal after a grant is
revoked, the target resizes, or the target is destroyed. This library path
currently qualifies viewable borderless direct children of the fixture root
with no child windows, a 24-bit TrueColor visual and 32-bit pixels. The host must keep the authorized observation alive between inventory and capture. Product entry-point integration remains pending.

### Linux qualification matrix

These observations apply to the standalone helper and the named test sessions.
Product entry points still require an authorized executor and target binding.

| Session | Window inventory and focus | Window capture | Targeted text replacement |
| --- | --- | --- | --- |
| X11 (private Xvfb) | Capture fixture supplies its own window identity | Covered borderless X11 target passed the XComposite pixel and lifetime checks above | GTK 4.24.2 AT-SPI fixture passed |
| Wayland (nested niri 26.04) | Native inventory and focus passed on one IPC connection | Start returned success; the Winit backend supplied no GBM device and delivered no frame | GTK 4.24.2 AT-SPI fixture passed |
| Mutter 51.2 (headless, default plugin) | Untested | Untested | GTK AT-SPI Unicode replacement and stale-target refusal passed |
| Full GNOME Shell Wayland session | Untested | Untested | Untested |
| KWin 6.8.4 (virtual Wayland output) | Untested | Untested | GTK AT-SPI Unicode replacement and stale-target refusal passed |
| Full KDE Plasma Wayland session | Untested | Untested | Untested |
| cosmic-comp (Winit over Xvfb) | Untested | Untested | GTK AT-SPI Unicode replacement and stale-target refusal passed |
| Full COSMIC Wayland session | Untested | Untested | Untested |

Mutter ran with its default plugin and `--headless --no-x11 --virtual-monitor 800x600`.
The COSMIC fixture used Arch package `cosmic-comp 1:1.12.0-1` (binary revision
`0681eaf68324d2afd8cac175d1e10a22b7d34cdf`) with `COSMIC_BACKEND=winit` and
`--no-xwayland` over a private Xvfb display. In each session GTK connected over
Wayland and independently read back the text. Both replays rejected stale targets
after window recreation and returned an indeterminate receipt when the target
exited during mutation. [Mutter run evidence](https://github.com/wjhuang88/talos/issues/1192#issuecomment-7573309975)

The KWin run used an isolated D-Bus session with software rendering and an 800×600
virtual output. Start the compositor inside the disposable fixture environment with
`kwin_wayland --virtual --socket wayland-qualify --width 800 --height 600`.
Once the socket is ready, set `WAYLAND_DISPLAY=wayland-qualify`, `GDK_BACKEND=wayland`
and `GTK_A11Y=atspi` for the existing GTK fixture and AT-SPI probe. The fixture
verified the text in its own process after replacement and reported loss of the
reply when the target exited during mutation. [Run evidence](https://github.com/wjhuang88/talos/issues/1192#issuecomment-7573198418)

At niri revision `8ed0da4`, the screencast implementation requests a GBM
device before initializing PipeWire. Both Winit and Headless return `None`.
Exposing the host render node reproduced the same failure in the nested session.
Qualifying this capture route requires an isolated TTY/DRM session and a pixel
comparison of overlapping fixture windows.
[Backend selection](https://github.com/YaLTeR/niri/blob/8ed0da4/src/backend/mod.rs#L159-L169) · [Screencast initialization](https://github.com/YaLTeR/niri/blob/8ed0da4/src/screencasting/mod.rs#L81-L86)

From the helper directory, run the GTK fixture with Bubblewrap, Xvfb, D-Bus,
Python GObject bindings for GTK 4 and AT-SPI, and niri for the second replay:

```sh
cargo build --locked --features atspi --example qualify_atspi
sh qualification/linux/atspi/replay.sh /absolute/path/to/Xvfb target/debug/examples/qualify_atspi x11
sh qualification/linux/atspi/replay.sh /absolute/path/to/Xvfb target/debug/examples/qualify_atspi niri
```

The application reads both entries after each attempted write. The fixture covers
Unicode replacement, wrong-window and stale-object refusal, the UTF-8 byte limit,
revocation checks and loss of the reply after mutation. This exercises AT-SPI
EditableText in GTK. Keyboard injection, arbitrary toolkits and mapping an X11
or niri window identity to an accessible object require separate qualification.

### Windows WGC candidate qualification (I360)

Use a disposable interactive Windows desktop with the candidate xcap 0.9.11
checkout at `7ed7ef15fdc98a27c3e3a0d52034e592b55f3ae8`. Copy
`qualification/windows/wgc_pixels.rs` into that checkout's `examples`
directory. Copy the supplied `qualification/windows/xcap-0.9.11.lock` to the
checkout root as `Cargo.lock`. This qualification lockfile has SHA-256
`2cc3879abdb132b9634e6d1cc11ec153432d793913c234d5cc7dc9dbd4e2ee79`.
Copy `qualification/windows/wgc_pixels.manifest` to the checkout root. Build the probe with its per-monitor DPI declaration:

```powershell
cargo +1.99.0-x86_64-pc-windows-msvc rustc --locked --example wgc_pixels --features wgc --target x86_64-pc-windows-msvc -- -C link-arg=/MANIFEST:EMBED -C link-arg=/MANIFESTINPUT:wgc_pixels.manifest
```

Run `qualification/windows/replay-wgc.ps1 -Probe <path-to-wgc_pixels.exe>`
from a Windows PowerShell STA session. The launcher creates two test windows at
the same location, keeps their message loop running, and closes them on exit.
The probe matches their process ID and per-run titles, verifies the cover is
above the target, and checks the central pixels of each frame against its own
window's solid color. Output contains dimensions and counts. Run only on the
disposable test desktop because xcap enumerates visible windows.

On Windows 26H2 build 26300.9974 at 150% system scale, the DPI-aware probe
passed three consecutive paired-window replays per launcher. PowerShell 7
(`pwsh -NoProfile -STA`) produced 320×240 frames with 19,200 interior pixels
checked per window. Windows PowerShell (`powershell.exe -NoProfile -STA`)
produced 480×360 frames with 43,200 interior pixels checked per window.
Without the manifest, the PowerShell 7 run timed out after xcap rejected the
requested region as out of bounds. Other DPI settings, permission
withdrawal and the Cua input path still require native qualification.
This standalone candidate is outside the shipped helper dependency graph.

### macOS and Windows semantic helper replay

From this helper directory, use a disposable unlocked desktop and Python 3. The launcher owns two windows. The helper session resolves the launcher's target window, observes its editable control, applies one Unicode value and refuses a second request using the consumed reference. The launcher checks both windows independently.

macOS, with Accessibility granted to the responsible launch identity:

```sh
cargo build --locked --features macos-ax
swift qualification/macos/replay-ax.swift "$(command -v python3)" granted "$PWD/qualification/semantic/replay.py" "$PWD/target/debug/talos-computer-helper"
```

Repeat the macOS command with `denied` after withdrawing Accessibility from the responsible identity. The helper must exit before inventory with the passive denial diagnostic, and AppKit must read both original field values. This run checks startup with the grant withdrawn. For live withdrawal, start the same command with `withdraw` while AX is granted. At the printed helper PID, withdraw Accessibility from the responsible identity and press Enter in the launching terminal. Record the permission transition, PID and outcome. This run checks refusal of a fresh semantic observation and both original field values. It issues no write after withdrawal.

Windows, from PowerShell in the interactive desktop:

```powershell
cargo build --locked --features windows-uia
.\qualification\windows\uia\replay-uia.ps1 -Helper .\target\debug\talos-computer-helper.exe -Python python.exe
```

Record the commit, binary digest, exit code, OS and permission state. These commands exercise the standalone helper's qualification entry. Installed application dispatch requires the trusted carrier.
