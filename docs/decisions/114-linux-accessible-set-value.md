# ADR-114 Linux accessible text value replacement

Status: Proposed for I359.

## Decision

Use zbus 5.19.0 (MIT) with Tokio for an optional Linux helper implementation of
SetValue on an AT-SPI EditableText element. Keep the helper dependency lock
separate from the default workspace. Invoke SetTextContents once on the unique
bus owner and object path from a trusted, current element observation. The host
must supply the authorized connection and bind the element to the inventoried
window, session and observation. A PID, title, role or a reconnected bus alone
cannot resolve an old element token. Keep addresses and text out of logs and
receipts. Check authorization and cancellation before delivery. On a timeout,
disconnect or revocation after dispatch, report an uncertain effect and avoid
redispatch. Application acceptance and independent value readback need separate
evidence. Expose the operation only where that binding is available.

## Native qualification

A disposable GTK 4.24.2 process owned two windows with independent text entries
on Xvfb and nested niri 26.04. On each display an independent Rust/zbus client
sent Unicode text to A. The fixture process read its own widgets and reported
the exact string for A and empty text for B. Destroying A and creating a fresh
window with its original title preserved PID and bus owner but changed the entry
object path. Sending to the retained old path produced a D-Bus error and the
application confirmed both current entries were empty. The local debug probe
digest was `f77f9a4df0945cdc27949e2b4301350b765c9f5bf1ca036deef692fe35f7ac70`.

The fixture used known windows inside a private accessibility bus. Product
discovery must qualify the window-to-accessible mapping independently. Other
toolkits may recycle paths; qualify their lifecycle before exposure. Xlib key
delivery and GTK text mutation have distinct outcomes. Global keystrokes or
clipboard changes cannot provide the target binding for this operation.

[AT-SPI EditableText interface](https://gnome.pages.gitlab.gnome.org/at-spi2-core/iface.EditableText.html) · [zbus 5.19.0](https://docs.rs/zbus/5.19.0/zbus/) · [Initial two-process experiment](https://github.com/wjhuang88/talos/issues/1192#issuecomment-7542134872)
