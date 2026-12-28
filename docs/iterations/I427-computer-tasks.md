# I427 Computer access from ordinary tasks

> Document status: Planned
> Published plan date: 2026-12-28
> Planned objective: Resolve and approve an application for one user task.
> MVP deliverable: An installed Talos TUI and a minimal Rust SDK host complete a semantic edit through shared task consent.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Unclaimed |
| Responsible Actor | Not assigned |
| Executing Agent | Not assigned |
| Work Slice | I427 / COMPUTER-006 task access, application resolution, scoped approvals and revocation in ordinary TUI chat and the Rust SDK |
| Claimed At | Not applicable |
| Source Issue | #1546 |
| Governance Claim PR | Pending |
| Authorization Mode | Not applicable |
| Authorization Evidence | Not applicable |
| Implementation PR | Not started |
| Last Updated | 2026-12-28 |
| Handoff / Release Condition | Verify the merged TUI and SDK implementation on isolated Linux. Retain unmet task acceptance with #1546. |

The finalized claim and activation take effect together on main. Start
implementation from that merge or later. Preserve this plan and append
execution evidence.

## Selection

At `04f34919c`, checked 418 numbered iteration files. Retain I164 and
I404 paused, I249 Planned and deferred, I277, I302 and I318 in Review,
I324 blocked on Git policy and I363 with its Git owner. No separate
Blocked header. Leave I423 Search (merged, closeout #1554), I424 Vertex,
I425 Go and I426 compaction with their owners. The maintainer requested
#1546 in an independent worktree alongside these scopes. No overlap with
open #1445, #1541 or #1554. Recheck shared Agent and index files at merge.
The earlier #1547 registered the request only. Select just the
[COMPUTER-006 Story](../backlog/active/COMPUTER-006-task-access.md#required-reads)
after completed I412. This new objective leaves the manual baseline intact.

## Execution contract

Standard mode. Deferred validation tracker is None. On 2026-12-28 the
maintainer authorized the full #1546 cycle in an isolated worktree,
GitHub branches, PRs and Issue updates, independent Agent technical,
security and API reviews and delegated merges and closeout after the
required checks. One maintainer account is available. Record reviewer
identity limits and each maintainer decision separately.

Follow [ADR-164](../decisions/164-computer-task-access.md) and all five
[acceptance rows](../backlog/active/COMPUTER-006-task-access.md#acceptance).
Use the pinned toolchain, bounded local builds and disposable profiles,
a loopback model and isolated Linux desktop within this task window. No
paid services, real user desktop, migration, deployment, destructive
operations, release or plugin changes. Each item depends on the last.

| ID | Output and verification | Failure and recovery |
|---|---|---|
| A | Test original arguments, private provider handling, Agent turn ownership, Tools task policy and SDK events. Check denial, expiry, steering, stop and stale replies. | Fail closed. Keep existing manual and injected tools working. |
| B | Connect the CLI and ordinary TUI, verify prompts, local status and teardown. Drive the installed TUI and minimal SDK host with a real helper, inspect actual controls and count writes independently. | Retain pending writes and require manual reconciliation. No automatic retry. |
| C | Update the English and Chinese READMEs, Computer guide, Runtime SDK contract and architecture. Run focused locked tests, MSVC test cross-check, both validators and full untagged release preflight. | Correct locally and repeat affected checks. Keep limitations with this Story. |
| D | Update owners before indexes and Board, review the staged diff, obtain exact-head CI and independent technical, API and permission/security reviews. Verify scope, feedback, merge parents and tree. Close from an existing implementation SHA and synchronize #1546. | Retry transient infrastructure failures on the same head. Revalidate changed candidates. Revert a failed route through review. |

Checkpoint here after each phase. Resume at the next unverified gate
using the last verified commit. Keep incomplete work in Review or Blocked.

## Baseline observation

At `04f34919c`, a disposable PTY ran the locked workspace test build of
`talos --tui --no-init --no-context` with Xvfb, private D-Bus, GTK 4 and
a loopback Chat Completions fixture in a separate network namespace. The
ordinary Chinese request from #1546 reached the model with 48 tools and
no Computer. Explicit manual selection exposed 49 tools. Five operation
reviews led to one SetTextContents call, the intended Unicode value on
independent GTK readback, the sibling unchanged and no helper remaining.
The next request had 48 tools. This measures the existing gap and the
manual control using the local GNU package recorded in [I412](I412-tui-computer.md).
