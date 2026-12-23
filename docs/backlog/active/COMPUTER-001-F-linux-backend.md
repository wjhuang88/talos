# COMPUTER-001-F Linux desktop backend

Status: Complete

Completion Commit: 4a58741654a533bf78fb22195ede7287897087b3

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex |
| Work Slice | I359 isolated Linux native qualification and optional Linux helper backend |
| Claimed At | 2026-12-09 |
| Source Issue | #1192 |
| Governance Claim PR | #1222 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Claim #1222 took effect on main. The maintainer accepted the revised #1192 scope on 2026-12-23 and assigned formal release and new Windows and macOS interaction checks to [plugin #10](https://github.com/wjhuang88/talos-plugins/issues/10#issuecomment-7983281789). |
| Implementation PR | #1239 (AT-SPI inventory and one-use references, merged at `4a58741654a533bf78fb22195ede7287897087b3`), #1263 |
| Last Updated | 2026-12-23 |
| Handoff / Release Condition | Merge independently reviewed Linux implementation, native evidence and support matrix. |

## Acceptance

Use I355's pinned computer-use-linux candidate and standalone I358 helper. Review license, native dependencies, privilege requirements, setup side effects and cleanup in a platform decision before adoption. Build with the pinned toolchain and lock. In a disposable consenting session record versions, doctor exit and setup effects. Use two disposable windows to test inventory, bounded capture, consent denial, revocation, geometry/scale changes, focus races, Unicode, cancellation and disconnect. Record the backend revision, build digest, compositor and session versions. For authorized input to A, verify the expected effect on A and a zero input count on B. Denial, revocation, focus changes and target recreation must never deliver input to an unintended window. If the backend cannot bind the authorized target, return Unsupported or StaleTarget without switching to global input or another backend. Distinguish measured support, measured refusal and untested cases. Expose an operation only when evidence supports its target binding. Report unsupported or untested operations per X11, GNOME, KDE, COSMIC and niri. Require fresh observation after target changes. Do not retry indeterminate effects.

Document reproducible commands and the measured matrix in plugins/computer/README.md. Verify an exported build, fixture compatibility and unchanged default dependencies. G owns host composition. H and PLUGIN-002 own production transport. E retains Windows/macOS qualification.

Merged Linux evidence includes niri IPC (#1227), window-bound X11 capture (#1231), AT-SPI text replacement (#1234), the desktop support matrix (#1236), and GTK reparenting replay (#1238). Product composition and native desktop coverage remain open.

## Post-merge acceptance, 2026-12-11

The niri focus-race replay reached main in `bcb125ba4` (#1263). It exercises a focus change during a target-bound GTK write. The [Linux support matrix](https://github.com/wjhuang88/talos-plugins/blob/90697170abd34de8a2866a201301fe59e409de86/computer/README.md) distinguishes nested compositor results from full GNOME Shell, KDE Plasma and COSMIC Wayland sessions. Those full sessions remain untested. F owns qualification before expanding advertised support.

## Host scope on 2026-12-23

The bound AT-SPI inventory in #1239 and focus-race replay in #1263 at `bcb125ba4a846a5ca42db0a1ef9c93f4ceea9136` cover the standalone work. [ADR-155](../../decisions/155-computer-session.md) limits the live entry to semantic operations. Earlier niri focus and X11 capture probes grant no live capability. The [I411 run](../../iterations/I411-computer-session.md#acceptance-on-2026-12-23) adds installed x86_64 GNU GTK acceptance with independent readback, explicit grants and no replay. The [plugin owner](https://github.com/wjhuang88/talos-plugins/issues/10#issuecomment-7983281789) retains desktop expansion. Full GNOME Shell, KDE Plasma and COSMIC Wayland sessions and live musl builds remain unqualified.
