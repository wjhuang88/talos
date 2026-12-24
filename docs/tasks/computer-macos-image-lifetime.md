# Computer helper lifetime on macOS

Status: Review

Follow-up to [#1492](https://github.com/wjhuang88/talos/issues/1492) for [plugin #10](https://github.com/wjhuang88/talos-plugins/issues/10).
The pinned host at e3a2384b lost the local helper before handshake on Apple Silicon.
A local experiment that retained the image only through handshake still returned StaleTarget
during enumeration. Retaining it until exit allowed enumeration of both fixture windows.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | Retain the verified macOS Computer helper in its private run directory through child exit |
| Claimed At | 2026-12-24 |
| Source Issue | #1492 |
| Governance Claim PR | #1506 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Sole maintainer requires independent technical and security review and passing checks before merge. |
| Implementation PR | Not started |
| Last Updated | 2026-12-24 |
| Handoff / Release Condition | Verify startup, cancellation and private image cleanup on macOS and retain Linux and Windows behavior. |

## Acceptance

Keep the executable in its existing private directory until child teardown. Preserve the
permission boundary, package checks, original bytes, deadlines, and cleanup failure handling.
Test normal and interrupted sessions and verify the two-window fixture with the original TBND.
Update [Computer](../reference/COMPUTER.md) for the macOS lifetime. Remaining device and
publication checks stay with plugin #10. This task grants no release authority.

## Local evidence

Claim [#1506](https://github.com/wjhuang88/talos/pull/1506) reached main at 41e8d5acb.
On macOS 26.5.2 arm64, the original host launch path failed the handshake.
The retained-image experiment passed normal, revoked and interrupted cleanup checks.
With the same local TBND (SHA-256 `0aa620a30384568128dc30fb3907cf0dd4087f6d5fd973e232da85ee8323cc99`),
the patched CLI enumerated two windows and the fixture from
[plugin #170](https://github.com/wjhuang88/talos-plugins/pull/170) reported one matching
Unicode replacement with protected fields intact. The separate guided recovery experiment
used a test-only CLI. This change excludes that automation. Device lifecycle and publication
remain open under plugin #10.
