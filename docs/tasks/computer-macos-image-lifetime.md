# Computer helper lifetime on macOS

Status: Active

Follow-up to [#1492](https://github.com/wjhuang88/talos/issues/1492) for [plugin #10](https://github.com/wjhuang88/talos-plugins/issues/10).
The pinned host at e3a2384b lost the local helper before handshake on Apple Silicon.
A local experiment that retained the image only through handshake still returned StaleTarget
during enumeration. Retaining it until exit allowed enumeration of both fixture windows.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Unclaimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | Retain the verified macOS Computer helper in its private run directory through child exit |
| Claimed At | 2026-12-24 |
| Source Issue | #1492 |
| Governance Claim PR | Pending |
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
