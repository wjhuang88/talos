# ADR-112 Linux desktop backend qualification

Status: Proposed for I359 / COMPUTER-001-F. Acceptance requires independent review and maintainer merge. This decision covers the first niri operations; the Linux platform matrix remains open.

## Decision

Implement explicit window inventory and focus for niri inside the standalone helper. Use the compositor's documented Unix socket protocol through Rust's standard library and existing JSON dependency. Require a trusted session binding from the caller. Never select an endpoint from model input, scan for a replacement compositor or run a setup command. Bind opaque window references to that session and its compositor instance. Invalidate references on session loss; reconnect only through fresh authorized discovery.

Read inventory only under its own grant. A later focus grant names exactly one previously observed window. Check expiry, cancellation, instance identity and target existence before dispatch. Send one ID-addressed action, verify the focused ID, and bound the entire exchange, including reply bytes and elapsed time. An acknowledgment alone cannot confirm success. After possible delivery, preserve uncertainty on timeout, cancellation, malformed reply or connection loss. Never replay over another connection or invoke an external CLI as fallback.

## Evidence and alternatives

The pinned MIT-licensed computer-use-linux 0.7.67 remains a qualification candidate. Its command-line inventory worked on nested niri 26.04. Its targeted key operation changed focus before failing to start a portal session; its X11 capture returned display dimensions. Its diagnostic command activated D-Bus services. Its niri focus implementation can retry through a socket after a CLI error. These properties rule out exposing the upstream MCP surface directly or treating its errors as proof of zero effect. No upstream executable, source or transitive native dependencies are distributed by this decision. See the [native measurements](https://github.com/wjhuang88/talos-plugins/blob/90697170abd34de8a2866a201301fe59e409de86/computer/README.md) and [pinned focus implementation](https://github.com/agent-sh/computer-use-linux/blob/2982298a342024a05cb759faa2121f1543e57616/src/windowing/backends/niri.rs).

Global keyboard/pointer delivery needs a separate approved target-binding mechanism. Compositor screenshot commands with clipboard publication or disk output do not meet the ephemeral capture boundary. Keep these operations unavailable until private delivery is demonstrated. Independently qualify X11, GNOME, KDE and COSMIC and retain the complete F acceptance matrix. PLUGIN-002 owns trusted production transport and installation. Exercise this backend on disposable sessions before composition in G.
