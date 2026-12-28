# MEM-013 Continue one long tool turn after compaction

Status: Intake / Unclaimed

Source: [GitHub Issue #1550](https://github.com/wjhuang88/talos/issues/1550)

A TUI or Rust SDK user gives one instruction that requires many tool calls.
When the next request approaches or exceeds its budget, Talos should recover
space from eligible completed exchanges and continue the same turn without
asking the user to resume or repeating an action.

The Issue reports an offline reproduction at `72bbafa18`. Reordering the
same short and long results changed whether the SDK could send the next
request after 85 successful calls. Neither run applied a checkpoint.
The original fixtures and proposed acceptance remain in the Issue.

## Scope to refine

- Check the full request budget near 95% and after one large result crosses
  the limit. Verify both result orders with a valid simulated summarizer.
- Preserve call and result pairs, user steering, recent evidence, protected
  replay and write identity. Cover parallel completion, images, repeated
  compaction, reopened history and accumulated input above 2 MiB.
- Keep recovery bounded. On cancellation, stale or unverifiable sources,
  failed summaries or insufficient savings, preserve the prior projection,
  raw records, privacy and permissions. Report a content-free reason.
  Withhold ordinary requests that still exceed the budget.
- Retain existing multi-turn, manual, resume and transient image checks.

Registration only. No design choice, implementation, iteration or release
is approved here. Keep the previous checkpoint work closed.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Unclaimed |
| Responsible Actor | Not assigned |
| Executing Agent | Not assigned |
| Work Slice | Intake for same-turn compaction and continuation in TUI and Rust SDK |
| Claimed At | Not applicable |
| Source Issue | #1550 |
| Governance Claim PR | Not applicable |
| Authorization Mode | Not applicable |
| Authorization Evidence | Not applicable |
| Implementation PR | Not started |
| Last Updated | 2026-12-28 |
| Handoff / Release Condition | Refine recovery and compatibility requirements before selection. |

## Required reads

Read [#1550](https://github.com/wjhuang88/talos/issues/1550),
[MEM-005](MEM-005-context-compaction-policy.md),
[ADR-096](../../decisions/096-whole-request-checkpoint-boundary.md)
and the [earlier checkpoint issue](https://github.com/wjhuang88/talos/issues/390).
