# COMPUTER-001-E Windows and macOS desktop backend

Status: Complete

Completion Commit: 7931158160d86da7aabd21302d12e2234ba3da16

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex |
| Work Slice | I360 Windows/macOS Cua qualification and optional platform adapters |
| Claimed At | 2026-12-09 |
| Source Issue | #1192 |
| Governance Claim PR | #1224 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Claim #1224 took effect on main. The maintainer accepted the revised #1192 scope on 2026-12-23 and assigned formal release and new Windows and macOS interaction checks to [plugin #10](https://github.com/wjhuang88/talos-plugins/issues/10#issuecomment-7983281789). |
| Implementation PR | #1237 (merged macOS capture fixture), #1232 (merged Windows capture fixture), #1264, #1266 (Windows WGC qualification) |
| Last Updated | 2026-12-23 |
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

## Post-merge acceptance, 2026-12-11

The standalone helpers merged in `793115816` (#1264). On macOS, a live AX withdrawal refused the pending write with unchanged fields. At final candidate `6a902359e` the helper exited after logout while its driver held stdin open. No write was sent in the logout case. The 10 host regression tests used injected executors. [AX withdrawal](https://github.com/wjhuang88/talos/issues/1192#issuecomment-7608101396) · [Logout](https://github.com/wjhuang88/talos/issues/1192#issuecomment-7611866321) · [Host regression](https://github.com/wjhuang88/talos/issues/1192#issuecomment-7612050323)

Windows at `9ebea74e` verified UIA Unicode replacement on A, unchanged B, consumed and recreated target refusal, and loss of the receipt after an effective write. Subsequent shared session checks compile to the original cancellation predicate on Windows. This evidence applies to the measured UIA operations. G/H own installed-host cancellation and preventing replay after an uncertain write. [Windows device evidence](https://github.com/wjhuang88/talos/pull/1264#issuecomment-7592235975)

At main revision `793115816`, the Windows UIA probe passed its same-integrity positive control. Against an elevated fixture, the medium-integrity probe stopped at the ValuePattern precondition before SetValue. Independent readbacks showed both baseline values and zero text changes. The specific failing predicate and native SetValue error remain unmeasured. [Cross-integrity device receipt](https://github.com/wjhuang88/talos/issues/1192#issuecomment-7614530102)

The WGC qualification fix merged in `e5332a1c2` (#1266). On Windows 26H2 at 144 DPI, the manifested probe verified both the cover and fully occluded target in six alternating runs across PowerShell 7 and Windows PowerShell. Each launcher passed three runs. The device record retains the original timeout and missing exit status. [WGC device receipt](https://github.com/wjhuang88/talos/issues/1192#issuecomment-7614329210)

The same-session Windows control ended after the driver closed stdin. The maintainer deferred real logoff and cross-session cleanup to [Issue #1267](https://github.com/wjhuang88/talos/issues/1267) pending a disposable interactive login.

## Host scope on 2026-12-23

For [#1192](https://github.com/wjhuang88/talos/issues/1192), the accepted scope covers standalone UIA and AX results from #1264 and the WGC check in #1266 at `e5332a1c2c5d3b13c08f65470214a8cce61a0fc7`. New installed Windows and macOS interactions remain disabled until qualified under [plugin #10](https://github.com/wjhuang88/talos-plugins/issues/10#issuecomment-7983281789).

## Windows logoff on 2026-12-25

The maintainer authorized one real logoff in an offline Windows Sandbox for [Issue #1267](https://github.com/wjhuang88/talos/issues/1267). An observer in guest session 0 found **no surviving helper, driver or fixture** 5.003112 seconds after receiving the logoff notification for session 1. All three had already exited when the notification arrived.

The Windows x64 host ran build 26300.10251. The paired control and logoff tests each used a fresh guest running build 26100.10251. Session 1 was active, remote and unlocked at 96 DPI. The guest setup launcher ran at high integrity. The test worker ran with a non-administrative, medium-integrity token. The local UIA helper matched two builds of [plugin commit c39b348](https://github.com/wjhuang88/talos-plugins/commit/c39b34874ba5b23177eb6d1bcc79da910a843bd3) byte for byte. Its SHA-256 was `4942cfcecf6be59f141c5f57a77417e8156e0e513095272dcbe7de83276d940e`.

The driver launched `helper.exe --qualification-session <fixture-pid> <nonce> <session-uuid> <target-hwnd>` against two overlapping WinForms windows. The target and cover started at `initial` and `cover-sentinel`. The only requests were `list_windows` and `observe_semantic`. The selected window matched and exposed one element. The observer verified waitable handles for all three processes by image, PID, creation time and session. A fresh heartbeat confirmed that the helper was alive and the driver held stdin open.

In the control, the driver closed stdin. All three processes exited with code 0, the field values stayed unchanged and the observer received no session events. In the logoff run, only the guest test account requested its own non-forced logoff. Windows accepted the request at 06:22:48.096247 UTC. The observer read the following times from the process handles.

| Session 1 process | Created (UTC) | Exited (UTC) | Exit code |
|---|---|---|---|
| Helper | 06:22:41.924939 | 06:22:48.158358 | `0x40010004` |
| Driver | 06:22:41.825715 | 06:22:48.158850 | `0x40010004` |
| Fixture | 06:22:39.149093 | 06:22:48.201811 | `0x40010004` |

The observer received `WTS_SESSION_LOGOFF` (6) at 06:22:50.225374 UTC, then session termination (11) and remote disconnect (4) for the same session. At 06:22:55.228486 UTC there was no driver left to query the old window. The driver did not initiate EOF or time out. No manual cleanup occurred before the sample. The sandbox was reclaimed afterwards. The exit data cannot distinguish OS teardown from pipe closure as the cause of helper exit.

This result covers the standalone helper. The managed host path associated with [#1189](https://github.com/wjhuang88/talos/issues/1189), user switching, unlock and reconnection were outside this test. [Plugin #10](https://github.com/wjhuang88/talos-plugins/issues/10) retains integrated device qualification and release work.
