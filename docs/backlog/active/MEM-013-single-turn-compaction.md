# MEM-013 Continue one long tool turn after compaction

Status: Review / Claimed

Source: [GitHub Issue #1550](https://github.com/wjhuang88/talos/issues/1550)

A TUI or Rust SDK user gives one instruction that requires many tool calls.
When the next request approaches or exceeds its budget, Talos should recover
space from eligible completed exchanges and continue the same turn without
asking the user to resume or repeating an action.

The Issue reports an offline reproduction at `72bbafa18`. Reordering the
same short and long results changed whether the SDK could send the next
request after 85 successful calls. Neither run applied a checkpoint.
The original fixtures and proposed acceptance remain in the Issue.

The claim and activation take effect only on merge of [#1553](https://github.com/wjhuang88/talos/pull/1553).

## Scope and dependencies

This product Story builds on the completed MEM-005 checkpoints. Reuse the
Agent request estimate, structured folds, privacy projection, source checks,
commit gate and execution ledger. Session history remains authoritative.
Limit host changes to transient feedback and tests in Core, Runtime, the
conversation adapter and CLI/TUI. No extra history access, permission or
schema migration, new dependency, provider limit change, release or reopening
of #390. The [iteration](../../iterations/I426-single-turn-compaction.md)
owns execution evidence and any remaining work.

## Acceptance

1. Given one task with hundreds of calls, when the complete request reaches
   95% or one result crosses capacity, a valid summarizer and sufficient
   safe savings let the same turn finish. Verify both #1550 orders, text,
   repeated checkpoints and the next request carrying a large image.
2. Given parallel results in different order, steering and protected replay,
   preserve each complete pair, instructions, newest evidence and completed
   actions. Show one write and one approval even after recovery. Preserve
   the existing execution identity and tool protections.
3. Given more than 2 MiB of cumulative live records, retain verifiable
   sources in bounded batches. Reject oversized individual records, expired
   or cancelled scans and stale bindings atomically. Check manual eligibility,
   reuse and reopen without treating interior ranges as archive prefixes.
4. Given missing sources, no safe range, malformed or failed summaries,
   inadequate savings, cancellation or commit conflict, keep the previous
   valid projection and original records. Bound attempts and deterministic
   omission, including when 64 tiny or protected groups precede useful ones.
   Withhold any ordinary request still over budget and give actionable,
   content-free feedback without repeated identical notices.
5. Verify privacy and compatible SDK behavior. Keep summary text out of the
   transcript, private arguments, images, reasoning and UI-only output out
   of summaries, and model discovery and submitted coverage within the
   existing prefix authority. Retain multi-turn, manual, resume and transient
   image regressions.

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

## Required reads

Read [#1550](https://github.com/wjhuang88/talos/issues/1550),
[MEM-005](MEM-005-context-compaction-policy.md),
[ADR-096](../../decisions/096-whole-request-checkpoint-boundary.md#mem-013-completed-tool-batches),
[ADR-135](../../decisions/135-consecutive-tool-calls.md) and
[the earlier checkpoint issue](https://github.com/wjhuang88/talos/issues/390).
See the [I426 checks and documentation](../../iterations/I426-single-turn-compaction.md#execution).

## Implementation review

Claim [#1553](https://github.com/wjhuang88/talos/pull/1553) took effect at
`88c945e86`. The [I426 verification](../../iterations/I426-single-turn-compaction.md#verification)
covers all five acceptance rows with synthetic providers, the public SDK
and the built CLI. The two 85-call orders both continued automatically.
The 201-call case retained the completed write across multiple checkpoints
and rejected its resend before a second approval.

Keep #1550 open through independent technical, API and security review,
CI, implementation merge and owner closeout. No live service, model quality
assessment or release is part of this Story.
