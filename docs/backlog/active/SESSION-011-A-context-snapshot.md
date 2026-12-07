# SESSION-011-A Context snapshot and sealed dispatch

Status: Complete

Completion Commit: 24c64e98f21e2dd832e20b286bf7f129620e05ff

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex |
| Work Slice | Implement internal context provenance, projection and sealed dispatch correlation for #612, preserving session storage, fork and settlement contracts. |
| Claimed At | 2026-12-06 |
| Source Issue | #612 |
| Governance Claim PR | #1196 |
| Authorization Mode | Independent review |
| Authorization Evidence | Maintainer requested work on #612 and #614 on 2026-12-06 |
| Implementation PR | [#1199](https://github.com/wjhuang88/talos/pull/1199) |
| Last Updated | 2026-12-07 |
| Handoff / Release Condition | Return the implementation commit and dispatch evidence for context origin, loss and snapshot identity to SESSION-011 after verification |

## Acceptance

I353-A implements the internal representation of origin and loss, stable snapshot identity, and bounded diagnostics for actual provider dispatch. Exercise original history, synthetic inputs, omission, summaries and transformed tool exchanges against the sealed plan. Preserve durable session identity, existing provider redaction and archive recovery. Parent SESSION-011 coordinates the independent child candidate and acceptance evidence.

## Verification

Independent review approved candidate `aeb27f5e6e9b3e17a37a211abf1ed99d9e1b357d`, including buffered archive writes and the pre-publication flush and sync. The request-plan suite checks that removing assistant reasoning retains the verified entry ID. Its combined provider fixture rewrites a tool result, appends host continuation, drops an older exchange to fit the budget, and compares the captured provider request with the sealed message sequence. The opaque snapshot ID is independent of private message contents.

The long-session runtime fixture executes a repair tool, creates two checkpoints, archives the TLOG, verifies original record bytes, reopens the parent and forks. Child continuation preserves parent bytes and the original durable receipt remains committed. This fixture exercises a plain durable parent; publication from a previously receipt-enveloped archived head is a distinct storage path.

The [native Windows workspace run](https://github.com/wjhuang88/talos/actions/runs/47768484254/job/146461959944)
passed `runtime_coding_artifact_survives_two_checkpoints_and_fork_recovery` on
`aeb27f5e` after archived child publication began batching write-through I/O.
