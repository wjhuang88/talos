# ADR-113 X11 window capture in the standalone computer helper

Status: Proposed for I359. Dependency adoption requires independent review and maintainer merge.

## Decision

Select x11rb 0.14.0 (MIT OR Apache-2.0) with default features disabled and the composite feature enabled for the optional Linux/X11 helper backend. Use RustConnection and the standard XComposite protocol. Keep the dependency out of the default Talos workspace. Track the resolved dependency graph in the helper lockfile and review the notices before redistribution under PLUGIN-002.

The caller selects an authorized session and previously inventoried opaque window token. Bind the X connection, target lifetime and observation generation; window IDs can be reused. A capture operation redirects only that window, names its backing pixmap, and reads a bounded in-memory image. Establish byte budget and supported visual, masks, depth, stride, byte order and dimensions before allocating or decoding. Reject unknown formats. Root-window reads are restricted to the synthetic positive control. Abort on target replacement, resize, revocation, timeout or connection loss. Release the pixmap and redirect on every exit, close the dedicated connection when cleanup cannot be confirmed, and recheck authorization before disclosure. Never fall back to screen capture or persist pixels. The session and execution deadline cover I/O and cleanup; a thread blocked indefinitely on an X server reply cannot count as bounded execution.

## Evidence and limits

On 24-bit little-endian Xvfb the fully occluded green window returned 19,200 green pixels via the named pixmap. A visible root control contained 19,200 red pixels. The locked Rust fixture using x11rb reproduced both counts and released the pixmap and redirect. Its executable had no dynamic Xlib/XCB/XComposite dependency. The full xcap 0.9.11 public API returned all 19,200 green pixels for a visible window and zero green pixels after occlusion on this display. A named pixmap retained its previous dimensions and pixels after resize and window destruction. Reading that resource successfully cannot verify the continued lifetime of the authorized target. [Rust qualification](https://github.com/wjhuang88/talos/issues/1192#issuecomment-7541082554) · [xcap comparison](https://github.com/wjhuang88/talos/issues/1192#issuecomment-7541050327) · [Lifetime experiment](https://github.com/wjhuang88/talos/issues/1192#issuecomment-7540557043)

Require native regression checks for overlap, replacement, resize, cancellation, revoke-before-disclosure, cleanup and an unresponsive server before claiming support. Xwayland and native Wayland require separate qualification. Windows and macOS retain the common domain contract and their I360 candidate decisions. This ADR covers selection of the X11 implementation dependency only.
