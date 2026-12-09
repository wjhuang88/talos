# I360 Windows and macOS Cua admission

Status: Platform design under review. Native conformance pending.

## Candidate boundary

At Cua revision `984e28bed634c17e576cd294ad89c06d5197b834`, the upstream lockfile identifies both platform crates as 0.73.6. Windows resolves the windows crate to 0.61.3. macOS resolves objc2 to 0.5.2 and its AppKit bindings to 0.2.2; the platform manifest enables ScreenCaptureKit's macos_15_0 feature. Both target-specific manifests include clipboard-rs and both platform crates reference cursor-overlay. These are declared dependencies. Runtime availability, actual clipboard access, minimum deployable OS and redistribution coverage require separate checks on the selected artifact. [Lockfile](https://github.com/trycua/cua/blob/984e28bed634c17e576cd294ad89c06d5197b834/libs/cua-driver/rust/Cargo.lock) · [Windows manifest](https://github.com/trycua/cua/blob/984e28bed634c17e576cd294ad89c06d5197b834/libs/cua-driver/rust/crates/platform-windows/Cargo.toml) · [macOS manifest](https://github.com/trycua/cua/blob/984e28bed634c17e576cd294ad89c06d5197b834/libs/cua-driver/rust/crates/platform-macos/Cargo.toml)

## Required adapter behavior

Start from an explicitly supplied platform instance and a host-authorized session. Resolve opaque session/window references within that instance. Select the operation and exact target at dispatch; keep platform handles, process identifiers, window titles and full upstream replies out of persisted receipts. A lost instance invalidates its references. Preserve a typed uncertain result if an effect might have crossed the boundary before disconnect. Disable automatic redispatch.

On Windows qualify background-targeted input separately from focus changes and foreground input. A refusal of the background path terminates that operation. On macOS query passive permission status before invoking any path that may prompt. Treat Screen Recording and Accessibility as independent grants. Validate final target identity and authorization again before image disclosure. The I360 two-window fixtures must demonstrate these behaviors on the selected native implementations.

Keep platform integration confined to the optional exported helper. Record exact artifact digest, reachable libraries and notices before admission. H/I remain dependent on PLUGIN-002 for trusted carrier, installation and official release. The maintainer retained #1189 as unclaimed on 2026-12-09. [Disposition](https://github.com/wjhuang88/talos/issues/1192#issuecomment-7539080339)

## Window enumeration

The Windows list_windows tool enumerates processes as well as windows, including when filtering by PID. Its blocking task uses unwrap_or_default on the join result. A worker failure can therefore produce the same empty inventory as a successful scan. Require a distinguishable platform error before using an empty result to invalidate references. On macOS the unfiltered path asks WindowServer for a Space snapshot and returns window titles, owning applications and geometry. The current Space filter defaults to false. The Talos adapter must project only the authorized session's opaque references. Neither source inspection nor the upstream read_only annotation establishes passive behavior on a native device. [Windows implementation](https://github.com/trycua/cua/blob/984e28bed634c17e576cd294ad89c06d5197b834/libs/cua-driver/rust/crates/platform-windows/src/tools/list_windows.rs) · [macOS implementation](https://github.com/trycua/cua/blob/984e28bed634c17e576cd294ad89c06d5197b834/libs/cua-driver/rust/crates/platform-macos/src/tools/list_windows.rs)

## macOS permission checks

At the pinned revision, permissions::status::current_status reads separate accessibility and screen_recording booleans using AXIsProcessTrusted and CGPreflightScreenCaptureAccess. Permission requests are separate functions. Use the status path for an explicit probe and qualify the entire startup path under the signed responsible identity. Never infer permission to disclose pixels from a nonempty window inventory. Native acceptance must include a populated test desktop with the Screen Recording grant withdrawn, and a separate case with Accessibility withdrawn while Screen Recording remains available. Record OS prompts, image disclosure and both windows' input counters independently. [Pinned status and request functions](https://github.com/trycua/cua/blob/984e28bed634c17e576cd294ad89c06d5197b834/libs/cua-driver/rust/crates/platform-macos/src/permissions/status.rs)
