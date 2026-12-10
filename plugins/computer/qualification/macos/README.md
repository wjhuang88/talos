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
active while the probe matches its PID and per-run titles. Acceptance requires
the cover to sort above the target and both captured interiors to match their
respective colors. The probe prints dimensions and pixel counts. The launcher
closes both windows after the probe exits and kills a probe still running after
30 seconds. On the [native run](https://github.com/wjhuang88/talos/issues/1192#issuecomment-7573993702),
the denial check passed. With permission granted, the captured interiors were
uniform and distinct, but the absolute RGB assertion failed. The probe does
not normalize captured pixels to the sRGB space used by the fixture.
For the pending window-identity check, capture each window in isolation,
then compare its dimensions and central RGBA region after overlap with that
window's baseline. Verify the window identities, bounds and stacking order
before sampling. Swapping the two distinct baselines must fail.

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
