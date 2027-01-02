# I450 Full window actions in chat

> Document status: Review
> Published plan date: 2026-12-31
> Planned objective: Keep window tasks consistent across five targets.
> MVP deliverable: Select a full helper in SDK or TUI, observe a window, approve one action and verify its effect.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | I450 COMPUTER-010 A through C, explicit full visual tasks in SDK and TUI |
| Claimed At | 2026-12-31 |
| Source Issue | #1650 |
| Governance Claim PR | #1651 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Claim #1651 and implementation #1652 approved separately. [Maintainer decision](https://github.com/wjhuang88/talos/pull/1652#issuecomment-8262688054) after independent review and CI. |
| Implementation PR | #1652 |
| Last Updated | 2027-01-02 |
| Handoff / Release Condition | Verify both clients and record platform limits. Coordinate device acceptance with talos-plugins#210. No release. |

## Selection and dependencies

Activate [COMPUTER-010 A through C](../backlog/active/COMPUTER-010-visual.md#acceptance)
on main after #1651. Build on I436 and I445 under
[ADR-178](../decisions/178-computer-visual.md).
At 1e7aa0066 retain I164 and I404 paused, I249 Planned,
I277/I302/I318 in Review, I324 active with its Git decision blocked,
I363 in progress and I446/I447/I449 active under existing owners.
No separate Blocked iteration or competing Computer claim.

## Execution and verification

Work mode: Standard. Deferred validation tracker: None.

Start the implementation branch at the merged claim or later.
Exercise selection in talos-plugin, talos-tools and talos-cli,
then validate task admission, provider images, recovery and both
clients with isolated doubles. Update docs/reference/COMPUTER.md,
RUNTIME-SDK-CONTRACT.md and ARCHITECTURE.md. Run focused locked tests,
both governance validators, ./scripts/release_preflight.sh including
workspace tests and exact-head platform CI. Require independent API,
technical, security and permission review. Leave the implementation
PR open for a separate decision. Record evidence and outstanding
checks here. No live desktop operation or release.

## Host candidate

Claim #1651 reached main at `82d890bcc`. Implementation
`5c042f972` shares selection, the action engine and private reviews
between SDK and TUI. The fixture from talos-plugins `1dc92d0f`
exercises each full route without opening a desktop. Tests cover
the five package targets, separate image decisions, single-use
operations, refreshed inventory, model withdrawal and cancellation.
The Linux route checks the local session hints and rechecks socket
identities at launch. The native helper must verify live login, peer
and window ownership before delivery.

Independent review found and verified corrections for repeated inventory,
model downgrade and interruption during private review. After inventory
validation detected the launcher change, independent protected review
verified all 16 sources and the launcher's descriptor, staging, pipe,
process and cleanup paths. Only index 13 changed. `b63b4c0d8` refreshes
that fingerprint. All three inventory tests passed. Locked Linux suites
passed 54 Computer host, 15 native archive and 13 CLI cases. Two Agent
timeouts in the initial workspace run passed at lower concurrency.

Keep platform CI and a separate implementation decision open. Resume by
checking the candidate's exact head and linking the implementation PR.
No device claim follows from simulated replies. Coordinate real app
effects, protected neighbors and refusal checks after all native
candidates arrive through [plugin #210](https://github.com/wjhuang88/talos-plugins/issues/210).

On Linux, Rust 1.99.0, `RUST_TEST_THREADS=6 CARGO_BUILD_JOBS=4 ./scripts/release_preflight.sh`
passed, including locked workspace check, Clippy, tests (6,678 passes
across result summaries and one existing child-only fixture ignored by
the outer runner), external Runtime SDK and SQLite checks.

## Installed host checkpoint

On 2027-01-02 the earlier PR and CI reminders are resolved. #1652
merged as `79afac93662eea5413a3612829c40658953a4439` after
[review](https://github.com/wjhuang88/talos/pull/1652#issuecomment-8260455384)
and [22 checks](https://github.com/wjhuang88/talos/actions/runs/53005254397)
on `a90a28eee371b0bfa0cf27e7eabeed612c0e688f`.

[Producer handoff](https://github.com/wjhuang88/talos-plugins/issues/210#issuecomment-8279329918)
at `4df48fdc87d8b32d91e558ece7181534fdee5433`,
[receipt](https://github.com/wjhuang88/talos/issues/1650#issuecomment-8285277553).
SHA256SUMS `b399a7d5aec7bcbfa2fbc7ba328b3829c7e1c8a94f3ce06d50aefac6ff6f60bb`
matched before checking all 44 entries. Reused producer Kit evidence.
Host codecs processed 64 frames and 26 request/result pairs offline.
The visual fixture declares all twelve operations in order.

| Target | TBND SHA-256 | Installed host coverage |
|---|---|---|
| Linux x64 musl | `29b6c76989e0ab9e5bd795eeaa137952c7ff165e9f7621ac1eaf9b17cd9a4501` | Source-local, X11 and Wayland installed runs below |
| Linux arm64 musl | `f92e64f574a486302f6a856dab8de4b0ed5710f5652b95004da3daa06ddbf11a` | Static only. Need native rebuild and both isolated sessions |
| Windows x64 MSVC | `cb227a805ea49db43a8a0afba6f4965e00fd8bdf80055d311e0c33becc3d57ca` | Static only. Need local Windows build and isolated GUI |
| macOS arm64 | `af117a3260d547307bb3ce1131eb3fc8037bfa60ca16ba9480fbd3247e4c1fa5` | Static only. Need Apple Silicon build and authorized AX and capture session |
| macOS x64 | `e57d98a933fc37ee19141f373ff83ef92bcc8ad9b7721201b8cabce6ade7a72a` | Static only. Need Intel build and authorized AX and capture session |

Installed debug CLI from the merge, SHA-256
`52725b50f8b0d658a738c8108c9925b6f942702e4145d8bb21fb44e7ea3d1725`.
External Rust probes linked against the same build, setup and codec probe
`38fa2db047d6382e792b78e58c110239b7b1204eb8cf4fcfb7926b82d3983f6b`,
access refusal probe
`7b92e40319aafdc37c5d711b77ae04e39892ba62cdc54e4675389576cd52338b`.
Built the GTK app from the handoff sources
(`a7e5187966a8262eae29b377982308a6ce0edb302adee2b14c2ef8f98c949223`).

Each run used a fresh network and PID namespace, private D-Bus and
simulated login1. X11 used Xvfb 26.1.0-4. Native Wayland used the
private Sway 1.12 build with talos_scene_v2
(`24d4c14da24f23b2f559cae1795fb89445c685c74b775cfc89eb5714c9b4fd68`)
on a private Xvfb backend with XWayland disabled and DISPLAY removed
from clients. No daily desktop, X credentials or real provider.

On both routes the installed mock TUI showed the correct target and
digest for `/computer visual`. Esc left Computer off and exit was clean.
External `setup_visual` gated act_with_vision on model image support
and shut down cleanly. For the live synthetic target the SDK matched
the private review PID and executable, declined ActionAccess and shut
down. After both refusals GTK independently reported
`READBACK 0 0 0 0 5 0 0 0` on each route, including zero neighbor
effects and unchanged text and adjustment.

Remain in Review. These refusals precede helper launch. Resume with
operator decisions for the isolated clients, separate capture and
local disclosure, then individual effects. Verify semantic observation,
invoke and replacement separately from the ordered visual sample,
fresh observations, denied effects, revocation, lost receipts without
replay and recovery. Neither simulated login nor prior host doubles
establish these installed end-to-end results. Physical qualification
stays with plugin #210.

## Authorized isolated execution

The operator subsequently authorized individual decisions for synthetic
apps and loopback services. This resolves the Linux x64 consent hold
above. The installed CLI and package pins are unchanged. External SDK
probe SHA-256 was
`d75fa765f1344998b313a8419386f52c0e6970c14229fcc981fa8f747a83b2e7`
and the probe checking pending shutdown and recovery was
`7ea1cd4062b7ffaeaeab02a66ee7c52dcba8deeed11ebc03ed3cd0a1227dd85f`.
No helper from static CI artifacts ran.

| Linux x64 client | X11 | Native Sway |
|---|---|---|
| Installed TUI, /computer visual | 9/9 | 9/9 |
| External Rust, setup_visual | 9/9 | 9/9 |

Each cell used nine fresh synthetic app instances with simulated login1.
The installed TUI used a deterministic loopback chat-completions service
in its own network namespace. Only synthetic images reached that service.
The local gpt-4o 128k profile hit the context limit after the first
observation. The successful runs used the gpt-4.1 1M profile. Smaller
context support remains unverified beyond that observation.

1. The ordered twelve-capability helper ran the visual sample. After
   distinct access, capture and disclosure decisions, each scroll,
   click, Right and text insertion required one confirmation. The
   host supplied one initial image and four fresh verification images,
   including verification after insertion. GTK checked each step,
   caret 4, L中文✓R, one key pair and zero neighbor effects.
   Final readback was `1 0 1 1 6 1 1 3`.
2. Semantic observation and invoke_element on Open produced one click.
3. Separate replace intent and set_value produced 目标✓ once.
   Both semantic sessions ran without images.
4. Declining capture transferred no image and left GTK unchanged.
5. Declining disclosure after allowing capture did the same.
6. Declining the key left all effect counters at zero.
7. Locking simulated login1 after observation yielded StaleTarget
   despite action approval, with no effect.
8. Reusing a consumed observation failed. Only the first Enter pair arrived.
9. Withholding the GTK receipt after one Enter pair yielded Indeterminate.
   The SDK returned Pending at shutdown. After independent app readback,
   a fresh SDK process reconciled the record. The TUI warned against
   replay and the installed `talos computer recover` reconciled after
   app readback and checking helper exit. Neither path retried the key.

Keep #1650 in Review. The other four installed targets still require
the native builds and sessions listed above. Physical logins and device
qualification remain with the producer. No release.
