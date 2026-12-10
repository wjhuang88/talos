# COMPUTER-001-E Windows and macOS desktop backend

Status: Active

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex |
| Work Slice | I360 Windows/macOS Cua qualification and optional platform adapters |
| Claimed At | 2026-12-09 |
| Source Issue | #1192 |
| Governance Claim PR | #1224 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Maintainer requests full #1192 delivery. Activation takes effect on main. |
| Implementation PR | #1237 (merged macOS capture fixture), #1232 (merged Windows capture fixture) |
| Last Updated | 2026-12-09 |
| Handoff / Release Condition | Merge reviewed adapters and retain verified support matrix and native evidence for both platforms. |

## Deliverable and acceptance

Start with I355's pinned Cua source. Review reachable native code, licenses, responsible signing identity, startup prompts and dependency exceptions before adoption. Build only the optional backend in the exported I358 helper. Keep shared contract changes coordinated with I359; E owns Windows and macOS platform modules and evidence. Document prerequisites, consent, denial and supported operations in the helper README.

Use disposable interactive sessions and two instrumented windows with distinct visible markers and counters. Compare each captured image with the authorized target while the other window overlaps it. Verify Unicode and scaling, matched targets, successful input on A with zero input on B, and stale references after target recreation. Change foreground and revoke access during operations. Measure cancellation before and after dispatch, actor shutdown, session loss and cleanup. Require independent event evidence for successful delivery and preserve partial or indeterminate effects without replay.

On Windows record OS build, console/RDP state, process integrity, UIA identity and DPI. Test UIPI denial; background delivery failure must never trigger a foreground retry. On macOS record OS build, responsible app identity, display scale and separate Screen Recording and Accessibility grants. Verify passive availability checks and observed behavior after each grant is withdrawn. Record the candidate revision, executable digest, command and actual result for every native run. Cross-compilation and noninteractive runner checks establish build compatibility only. I359 owns Linux. G owns product composition, and PLUGIN-002 owns shared distribution and trust.

### Negative acceptance

For denial, revocation or a stale target detected before delegation, both windows' input counters must stay at their baseline. For a change after dispatch, record any observed effect on A, verify zero unintended input on B, report PartialEffect for known partial effects or Indeterminate for unconfirmed effects, and never replay. After macOS Screen Recording revocation verify zero new image disclosures. After Accessibility revocation verify input refusal and unchanged input counters. Mark a platform/operation combination unavailable whenever effect-time target binding cannot be established.

## macOS paired-window capture evidence

On macOS 26.5.2 arm64 at 2× scale, the same Alacritty launcher ran the pinned xcap probe with Screen Recording denied and granted. Denial exited 77 before inventory with zero pixel-count lines. Grant exited 0. Each overlapping window matched its own isolated baseline (480×424, 50,880 sampled pixels) and differed from the other baseline. The tested Talos revision was `44bb6fba6`. This qualifies the standalone probe on this configuration. Installed helper dispatch and Windows qualification require separate evidence. [Device transcript and binary digest](https://github.com/wjhuang88/talos/issues/1192#issuecomment-7578329195)

## macOS live Screen Recording withdrawal

At Talos revision `f6998b123` on macOS 26.5.2 arm64, probe PID 53794 captured one 480×424 frame from fixture window 10229 before withdrawal. After withdrawal, TCC recorded denial for the Alacritty launcher while the same probe's preflight still returned true. Window identity revalidation failed before the second capture call. The probe exited with status 1 and delivered zero new images. The capture API's post-withdrawal result remains unmeasured. [Device transcript, source and binary digest](https://github.com/wjhuang88/talos/issues/1192#issuecomment-7580039595)
