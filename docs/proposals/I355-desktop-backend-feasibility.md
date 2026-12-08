# Desktop executor feasibility for COMPUTER-001

## Candidate decision

Evaluate standalone Rust helpers in disposable native sessions. Keep the Talos contract independent of both upstream MCP surfaces. The findings below are source evidence; each native result is pending. No backend has passed admission.

Cua Driver's Rust workspace declares version 0.73.6 and MIT, with separate platform crates, a contract crate and a GUI test harness. Its workspace also includes perception and dynamic-runtime dependencies. Dependency reachability and licenses must be checked against the actual packaged binary and assets. Exclude the separately licensed optional perception model from the baseline. The Linux candidate declares version 0.7.67, Rust 1.95, AT-SPI, evdev and compositor-specific dependencies, and packages auxiliary binaries. Its MIT license requires the copyright and permission notice to accompany substantial copies. Neither root declaration establishes redistribution rights for every bundled component. Record the locked dependency graph, notices, native libraries, signing identity and archive digest before admission.

- [Cua workspace](https://github.com/trycua/cua/blob/984e28bed634c17e576cd294ad89c06d5197b834/libs/cua-driver/rust/Cargo.toml) and [driver distribution and test guide](https://github.com/trycua/cua/blob/984e28bed634c17e576cd294ad89c06d5197b834/libs/cua-driver/README.md).
- [Linux package manifest](https://github.com/agent-sh/computer-use-linux/blob/2982298a342024a05cb759faa2121f1543e57616/Cargo.toml), [license](https://github.com/agent-sh/computer-use-linux/blob/2982298a342024a05cb759faa2121f1543e57616/LICENSE) and [capability guide](https://github.com/agent-sh/computer-use-linux/blob/2982298a342024a05cb759faa2121f1543e57616/README.md).

## Native evidence to collect

| Session and candidate | Source evidence | Required observation and acceptance |
|---|---|---|
| Windows interactive console or RDP, Cua | Upstream documents a GUI harness requiring an interactive session | Use two fixture windows under the same user. Bind observe/input to one. Change foreground, close and recreate the target; stale references must fail before input. Record UIA target identity, scale and integrity level. Verify refusal across a higher-integrity boundary on an owned test desktop. |
| macOS logged-in session, Cua | Standalone app and direct MCP have different TCC attribution. Capture and input depend on Screen Recording and Accessibility grants | Record signed responsible identity. Grant and then revoke each permission separately. Verify typed denial and zero subsequent input to either window. Repeat across display scale changes and app restart. |
| Linux X11, computer-use-linux | Candidate exposes EWMH window identity, AT-SPI and screenshots | Record session, XID and fixture PID. Exercise window recreation, focus transfer and an absent accessibility bus. Reject an operation when exact target identity cannot be established. |
| GNOME/KDE Wayland, computer-use-linux | GNOME exact activation uses an extension; compositor facilities differ. Cua also documents GNOME/KDE GUI runners | Test each compositor with its stock configuration and separately record any explicitly provisioned extension. Verify portal refusal and focus races. Capability discovery must have zero setup side effects. |
| COSMIC/niri, computer-use-linux | Candidate advertises both and ships a separate COSMIC helper. Cua documents a niri runner | Record compositor version, helper identity and whether per-window capture/input is enforceable. Mark unavailable on a session where only global input can be demonstrated. |

## Controlled PoC

Provision a consenting disposable test login with synthetic fixture windows A and B, a per-window input counter and known rendered markers. Clear clipboard and exclude other applications. Pin the checkout and record OS build, session type, display topology, scale, binary digest and grant state. On a separately approved device use the upstream GUI entry points from the Cua guide: Windows `scripts/ci/windows/run-rust-e2e.ps1 -RequireGui`, macOS `scripts/ci/macos/run-rust-e2e.sh`, and Linux `scripts/ci/linux/run-rust-e2e-desktop.sh gnome` (repeat for kde and xorg). These establish upstream baselines. Repeat the following assertions through the reviewed Talos adapter for domain acceptance.

1. Observe A. Verify marker, declared image dimensions and byte budget. Search the fixture transcript, durable store and diagnostic logs for marker bytes after disposal; durable screenshots fail acceptance.
2. Authorize one Unicode text operation on A under fractional scaling. Assert the exact text and one effect on A, zero on B. Repeat after denial, grant revocation, focus change and target replacement. Record the target binding used at dispatch.
3. Cancel before dispatch, during an in-flight operation and after confirmed effect. Record counters, typed outcome and cleanup. Kill the helper during an operation; when completion is unknowable require indeterminate outcome and zero automatic replay. Verify process exit, released keys/buttons and revoked grants before teardown.
4. Repeat with missing backend and malformed/oversized requests. Capture typed failure, zero new desktop effects and absence of implicit setup. Destroy the disposable session. Missing devices or observations remain unverified.

## Handoff

B can define strict target and result fixtures with explicit unsupported and indeterminate outcomes. C owns one-use grants, cancellation, revocation and ephemeral projection. D must demonstrate standalone locked build and bounded mock exchange. E and F own actual native measurements, dependency and security decisions. G must distinguish SDK mock, real standalone helper and reviewed end-to-end evidence. PLUGIN-002 owns the production carrier, signing, installation and migration; H and I require its accepted delivery stages. Public API and native dependency decisions still require review.

## Adapter selection evidence

Windows Cua defines separate per-call background and foreground delivery. Its default PostMessage/UIA route can return background_unavailable. Refuse on that result: switching delivery mode changes the authorized effect. Native testing must establish whether handle reuse, higher-integrity windows and cancellation are distinguishable at the point of effect. [Delivery implementation](https://github.com/trycua/cua/blob/984e28bed634c17e576cd294ad89c06d5197b834/libs/cua-driver/rust/crates/platform-windows/src/input/delivery.rs)

On macOS the serve startup gate can ask for the first missing grant and poll from a helper process. Starting that path during discovery could prompt the user; require a passive status path before admitting a backend. Capture identity continuity, stale-window input and cleanup remain device gates. [Startup gate](https://github.com/trycua/cua/blob/984e28bed634c17e576cd294ad89c06d5197b834/libs/cua-driver/rust/crates/platform-macos/src/permissions/gate.rs)

On Linux target resolution enumerates windows, selects one and checks whether the backend can activate it. GNOME introspection can verify an already-focused window; other routes can activate and wait for focus. Verification precedes input and leaves a race to measure. The README describes pointer delivery via uinput or a portal, and capture via different backends. Availability, prompt behavior, and cancellation after delivery require separate observations per route. Prefer testing this candidate first because its compositor-specific resolution is inspectable. Keep Cua Linux as the comparator on X11 and Wayland; prefer it on a session if it demonstrates stricter target binding with fewer grants. Defer shipping either until native evidence exists. Reject direct upstream MCP passthrough because its setup and focus-changing operations exceed the authorized Talos contract. [Target resolution](https://github.com/agent-sh/computer-use-linux/blob/2982298a342024a05cb759faa2121f1543e57616/src/windowing/target.rs)

For Linux candidate qualification, in the disposable test login and from its checkout, run the following commands. The diagnostic is a one-shot CLI invocation. Record output, exit status and session state before and after; an unexpected prompt, setup change, retained process or input event fails passive qualification. The native run is pending.

```sh
git checkout --detach 2982298a342024a05cb759faa2121f1543e57616
cargo build --locked --bin computer-use-linux
./target/debug/computer-use-linux doctor
```
