# I347: Test reproducibility qualification

Status: Complete / Closed on closeout publication.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex |
| Work Slice | TEST-005-F / #1111 reproducibility qualification |
| Claimed At | 2026-12-01 |
| Source Issue | #1111 |
| Governance Claim PR | #1112 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Maintainer requested completion of #1069 and authorized related merges after review and CI. |
| Implementation PR | #1116 |
| Last Updated | 2026-12-02 |
| Handoff / Release Condition | Effective on #1112 merge. Publish exact-revision qualification evidence and original attempts. |

## Selection and acceptance

Retain I324, I334, I339, I340, I345 and I346 in progress, I277, I302 and I318 in review, I249 planned, I329 T3b blocked and I164 paused. I342–I344 are complete. E owns remediation. F qualifies fixes as E hands them off and supplies G with the resulting baselines.

The [Story](../backlog/active/TEST-005-F-test-reproducibility-qualification.md) owns sampling budgets. Publish runnable commands and per-case results under docs/reference and link them from docs/sop/TESTING.md. Preserve original failures, denominators and open residuals.

## Completion evidence

Completion Commit: `c9fb72407f3399d0c7ba25ceac89ce253078b237`
Supplemental qualification commit: `69a0b645caf8c76a4f838cf273fb94b96bd9c0f9` (#1120), including 60 matched Linux observations.

#1116 published the reproducibility report and the testing SOP entry point. The report identifies native runner images, actual fixture selections where known, first failures, revision-specific Linux denominators and remaining causal uncertainty. E owns further remediation and G consumes the reported baselines.
