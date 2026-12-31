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
| Authorization Evidence | Maintainer authorized claim merge only after independent review, governance, exact-head CI and resolution of blockers. Implementation requires separate review and decision. |
| Implementation PR | Not started |
| Last Updated | 2026-12-31 |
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
