# I426 Continue a long tool turn after compaction

> Document status: Active
> Published plan date: 2026-12-28
> Planned objective: Recover a full request within the current turn after a completed tool batch.
> MVP deliverable: One TUI or Runtime SDK submission finishes through a verified checkpoint without replaying tools.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | MEM-013 / #1550 automatic and manual recovery of completed tool batches in one TUI or SDK turn |
| Claimed At | 2026-12-28 |
| Source Issue | #1550 |
| Governance Claim PR | #1553 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | On 2026-12-28 the maintainer authorized parallel work on #1550 in an isolated worktree, independent Agent reviews, PR merges after validation and Issue closeout. Record the merge decision separately on each reviewed head. |
| Implementation PR | Not started |
| Last Updated | 2026-12-28 |
| Handoff / Release Condition | Verify I426 with a merged implementation and close separately. Keep failures with MEM-013. |

Ownership and activation take effect together only on the finalized claim
merge into main. Start the implementation branch from that merge or later.

## Selection

At `eb3e4a11b`, checked 417 numbered iteration files. Retain I164 and
I404 paused, I249 deferred, I277, I302, I318 and I422 in Review and
I324 decision-blocked. Keep I363 with its actor. Leave I423 Search,
I424 Vertex and I425 Go to their owners. No separate Blocked header
or competing #1550 branch or PR. Recheck overlap, including shared
files, before merge. Select only [MEM-013](../backlog/active/MEM-013-single-turn-compaction.md#required-reads)
after its predecessor MEM-005. Keep its exclusions and all five
[acceptance rows](../backlog/active/MEM-013-single-turn-compaction.md#acceptance).

## Execution

Standard mode, no deferred validation. Each step depends on the previous
one. Work in an isolated checkout with the pinned Rust toolchain, bounded
build concurrency, local synthetic providers and temporary data. Use
GitHub for this issue and its PRs. No paid calls, profile changes, data
migration, destructive operations or release.

| Step | Deliverable and verification | Recovery |
|---|---|---|
| A | Establish failing controls for source binding, both result orders and admission. Verify selection, complete pairs, deadline and privacy boundaries in talos-agent. | Preserve canonical messages and original limits. |
| B | Verify automatic and manual checkpoint reuse, rejection, bounded fallback and host feedback in Agent and Runtime. Exercise multi-turn, image, steering, write and reopen cases. | Retain the verified projection or refuse an oversized request. |
| C | Drive the built talos binary with a local provider, including a TUI terminal. Update both READMEs, architecture and SDK contract. Run locked focused tests and full preflight including external fixtures. | Reproduce failures locally, correct and revalidate the full candidate. |
| D | Synchronize owners before indexes and Board. Review the staged diff, run both governance validators and obtain exact-head CI and independent technical, API and privacy/security review. Recheck target, scope and feedback before merge. | Record failures here and resume at the last verified step. Prior behavior can be restored without touching raw history. |

Use up to six local build jobs within the approved task window. Use
`./scripts/release_preflight.sh` for the full workspace check.
Keep work in Review until a reachable implementation commit supports
closeout. Record each verified stage and outstanding checks here. Retry
transient infrastructure failures on the same head. Revalidate substantive
corrections and keep any unmet acceptance with #1550.

## Baseline observations

On Linux with Rust 1.99.0 at `eb3e4a11b`, a disposable copy with only the
five probes from #1550 reproduced the defect. Ran
`cargo test --locked -p talos-agent -p talos-runtime --lib -- _probe --nocapture --test-threads=1`.
With 85 successful calls in both cases, short results first stopped at
38,046 / 36,500 and long results first continued after two omissions.
Neither applied a checkpoint. Live binding failed at 2,166,390 bytes
while recovered binding succeeded. Manual preparation failed at
31,697 / 33,017. These measurements describe the baseline only.
