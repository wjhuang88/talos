# ADR-178 Explicit full visual Computer tasks

Status: Accepted on merge of #1651 for [I450](../iterations/I450-computer-visual.md).

Extend [ADR-169](169-computer-actions.md) and [ADR-176](176-unix-computer-actions.md)
only for a distinct selection. Preserve old selectors and package checks.
Require the seven ordered action operations followed by observe, click,
scroll, type_text and press_key. Reuse 0.2.0 and executor v1 unchanged.
A shorter receipt cannot establish a full session. Never switch routes.

Bind a trusted digest, target, session and application. Keep capture and
one-turn model disclosure separately approved before pixels, and filter
schema and dispatch against current grants and one-use observations.
Review each effect privately, verify independently and preserve pending
recovery without replay. No global input, clipboard or cross-app actions.

Soft dependency on local desktop services follows from native window
identity. Clear inherited environment. Keep macOS empty. On Linux allow
the reviewed local session bus and only the selected session metadata.
Require canonical local DISPLAY on X11 or private same-user Sway and
Wayland sockets on native Wayland. Never read Xauthority or user config.
Require the trusted helper to verify login, endpoint and exact window at
delivery. Refuse missing or ambiguous facilities. Revisit when native
providers change. Roll back by disabling setup and reconciling pending
effects before explicit reselection.
