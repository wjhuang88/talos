# I344: Deterministic test contracts

Status: Complete / Closed on closeout publication. Infrastructure-only documentation deliverable.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex |
| Work Slice | TEST-005-C / #1097 deterministic testing SOP and review criteria |
| Claimed At | 2026-12-01 |
| Source Issue | #1097 |
| Governance Claim PR | #1100 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Maintainer requested completion of #1069 and authorized related merges after review and CI. |
| Implementation PR | #1101 |
| Last Updated | 2026-12-01 |
| Handoff / Release Condition | Effective on #1100 merge. Publish reviewed SOP and trace its criteria to A and B. |

## Selection and acceptance

The [Story](../backlog/active/TEST-005-C-deterministic-test-contracts.md) owns scope and acceptance.
A and B completed in I342 and I343. Retain active I324, I334, I339 and I340 and review items
I277, I302 and I318. Defer planned I249, retain the external I329 T3b blocker and paused I164.
I341 is complete. No parallel implementation owns the testing contract SOP.

After claim publication, update docs/sop/TESTING.md with L1–L4 contracts, controlled clocks
and causal ordering, fixture isolation, precise negative assertions, diagnostic evidence and
exception/review routing. Explain the difference between current_thread and an actual timeout.
Verify the criteria against published A/B cases, review the documentation diff and run both
governance validators and applicable CI. Existing native, release and security gates apply.
Implementation excludes product changes and test remediation.

## Completion evidence

Completion Commit: `b79880e06fbcdf897ba0c4f0d3bd125988483629`

[#1101](https://github.com/wjhuang88/talos/pull/1101) published the [testing SOP](../sop/TESTING.md) after independent review of a74d8c79 and successful applicable CI. The SOP specifies L1–L4 contracts, watchdog behavior, isolation, negative cases and diagnostic routing. The open Epic retains infrastructure, remediation and qualification work.
