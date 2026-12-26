# CI workflow gates

Status: Proposed

Keep failed prerequisites from running dependent tests. Preserve the native
platform checks and reduce repeated work on documentation and SDK changes.
This infrastructure task has no product acceptance or release authority.

## Selection on 2026-12-26

At `6e26c9214`, the 412 numbered owners leave I164 and I404 paused,
I249 planned, I277, I302 and I318 in Review, and I324 decision-blocked.
Keep I340, I363, I417 and I420 with their actors. Leave #1089, #1445,
#1473 and #1510 in place, including the Desktop test concurrency proposal
and Search observation. Keep #1521's Linux language checks. The completed
routing and reporting tasks do not own these repairs. No iteration is activated.

## Execution

Use Standard mode with no deferred tracker. The maintainer requested these
repairs and authorized registration, separate branches, independent review
and merge after CI. Use the existing runners, pinned toolchain and locked
dependencies. No paid services, rule changes, product edits, history deletion,
publication or deployment. The plugin repository owns its own orchestration.

1. After the claim reaches main, test the routing and failure cases, then
   update CI and its scripts. Keep remote reconciliation and governance as
   prerequisites. Preserve diagnostics and required checks. Bound waits,
   remove duplicate work, and require full validation on ambiguous changes.
2. Validate preview-only defaults, preservation of active workflow evidence,
   the five CLI artifacts and optional Test Kit before publication, and the
   site before upload. Use fixtures only. Keep tag and release authority intact.
3. Reconcile the testing and collaboration guides and platform map. Run both
   governance validators, targeted regressions and locked preflight. Verify
   independent review, exact PR checks and concurrent changes before merge.
   Close here and in the [Board](../BOARD.md) using the merged commit.

Use a separate checkout and one implementation PR. If a step fails, retain
the example, fix and rerun it before continuing. Record any blocked check
and the next command here. Revert through a reviewed PR if necessary.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Unclaimed |
| Responsible Actor | Not assigned |
| Executing Agent | Not assigned |
| Work Slice | Talos CI prerequisites, routing, workflow maintenance and artifact checks |
| Claimed At | Not applicable |
| Source Issue | None |
| Governance Claim PR | Pending |
| Authorization Mode | Not applicable |
| Authorization Evidence | Maintainer requires independent agent review and passing CI before merge. The shared account records the merge decision separately. |
| Implementation PR | Not started |
| Last Updated | 2026-12-26 |
| Handoff / Release Condition | Record the merged checks and evidence here or hand off the remaining checks explicitly. |
