# I450 Full window actions in chat

> Document status: Active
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
