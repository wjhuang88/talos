# COMPUTER-001-F Linux desktop backend

Status: Active

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex |
| Work Slice | I359 isolated Linux native qualification and optional Linux helper backend |
| Claimed At | 2026-12-09 |
| Source Issue | #1192 |
| Governance Claim PR | Pending backfill |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Maintainer requests completion of #1192. Activation takes effect on main. |
| Implementation PR | Not started |
| Last Updated | 2026-12-09 |
| Handoff / Release Condition | Merge independently reviewed Linux implementation, native evidence and support matrix. |

## Acceptance

Use I355's pinned computer-use-linux candidate and standalone I358 helper. Review license, native dependencies, privilege requirements, setup side effects and cleanup in a platform decision before adoption. Build with the pinned toolchain and lock. In a disposable consenting session record versions, doctor exit and setup effects. Use two disposable windows to test inventory, bounded capture, consent denial, revocation, geometry/scale changes, focus races, Unicode, cancellation and disconnect. Record effects on both windows. Expose an operation only when evidence supports its target binding. Report unsupported or untested operations per X11, GNOME, KDE, COSMIC and niri. Require fresh observation after target changes. Do not retry indeterminate effects.

Document reproducible commands and the measured matrix in plugins/computer/README.md. Verify an exported build, fixture compatibility and unchanged default dependencies. G owns host composition. H and PLUGIN-002 own production transport. E retains Windows/macOS qualification.
