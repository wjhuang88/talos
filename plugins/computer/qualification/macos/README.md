# macOS window capture qualification

Use a disposable unlocked macOS desktop. The candidate enumerates visible windows.
Record macOS and Xcode versions, screen recording permission, display scale and
the probe digest with the result. Run first with Screen Recording denied.
The probe checks its own CoreGraphics permission before enumerating windows.
With permission denied, expect exit 77 and the diagnostic
`screen recording permission denied before inventory`. This path exits before
sampling, so the probe prints no pixel-count lines. With permission granted,
expect exit 0 and four lines in order: `target target`, `cover cover`,
`overlap cover`, and `overlap target`. Each reports dimensions and the number
of central RGBA pixels. The probe checks window IDs internally.
Recheck the permission after changing it or relaunching the terminal.

In a clean xcap checkout at `7ed7ef15fdc98a27c3e3a0d52034e592b55f3ae8`,
copy `paired_pixels.rs` to `examples/fixture_pixels.rs` and the adjacent
Windows qualification's `xcap-0.9.11.lock` to `Cargo.lock`.
The probe uses xcap's platform-selected window API. Build the macOS path
with the repository-pinned Rust toolchain:

```sh
cargo +1.99.0 build --locked --example fixture_pixels
swift /absolute/path/to/replay-window.swift "$PWD/target/debug/examples/fixture_pixels"
```

The launcher owns two overlapping AppKit windows and keeps the main run loop
active while the probe matches its PID and per-run titles. It captures each
window in isolation and checks its identity, bounds and stacking order before
sampling the overlapping windows. Each central RGBA region must match its own
baseline and differ from the other window's baseline. The launcher closes both
windows after the probe exits.

The [paired native run](https://github.com/wjhuang88/talos/issues/1192#issuecomment-7578329195)
passed on macOS 26.5.2 arm64 at 2× display scale. The earlier
[absolute RGB check](https://github.com/wjhuang88/talos/issues/1192#issuecomment-7573993702)
failed on captured color values. The paired probe compares captured samples in
the same format. Each phase starts a new probe process. Revocation during an
active capture session requires separate evidence.

### Passive Accessibility qualification

Compile once with `swiftc check-ax.swift -o check-ax` in this directory. Run
`./check-ax` on a disposable macOS desktop with Accessibility denied, granted,
and then withdrawn for the responsible identity. Record that identity, executable
digest and OS version. Expect exit statuses 77, 0 and 77 respectively, with no
permission prompt in any run. Screen Recording permission is independent.

For semantic text replacement, compile the companion probe with
`swiftc replace-ax.swift -o replace-ax`. Run
`swift replay-ax.swift "$PWD/replace-ax" denied` before granting Accessibility,
repeat with `granted`, and run `denied` again after withdrawal. Keep Screen
Recording denied throughout. The launcher checks both text values inside its
own process after the probe exits. The probe requires exactly one matching
fixture window and one direct text field, verifies its owning window, and
issues one AX value replacement. The native run confirmed denial, grant and
withdrawal, including Unicode replacement with Screen Recording disabled.

### Logout with the driver pipe open

The standalone AX helper requires a non-root user owning `/dev/console`.
It checks ownership during semantic operations and polls every 250 ms while
waiting for input. Missing metadata or a different owner ends the session.
This samples console ownership. It does not identify brief transitions
between samples or distinguish login generations belonging to the same UID.

On a disposable console account, obtain an observation, leave the driver
and its input pipe open, and log out from the Apple menu. Monitor the
original helper PID from another account. Record the console UID transition,
helper exit and whether the driver was still holding the pipe. The helper
must exit without a driver timeout or EOF. A disconnect after dispatch
leaves the effect uncertain; do not retry the write.
