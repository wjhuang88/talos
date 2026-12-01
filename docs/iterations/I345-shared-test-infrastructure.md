# I345: Shared deterministic test infrastructure

Status: Active on publication of #1104.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex |
| Work Slice | TEST-005-D / #1103 shared test infrastructure |
| Claimed At | 2026-12-01 |
| Source Issue | #1103 |
| Governance Claim PR | #1104 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Maintainer requested completion of #1069 and authorized related merges after review and CI. |
| Implementation PR | Pending |
| Last Updated | 2026-12-01 |
| Handoff / Release Condition | Effective on #1104 merge. Verify named fixtures and document their test-only consumers. |

## Selection and acceptance

I342–I344 completed the census, repository audit and testing SOP. Retain I324,
I334, I339 and I340 in progress and I277, I302 and I318 in review. Defer I249.
Retain the I329 T3b blocker and paused I164. D owns shared test infrastructure.

Inventory clock, synchronization, filesystem and environment isolation, process and
transport fixtures, event recording, fault injection and diagnostic helpers. Record
Cargo features and dependency boundaries and trace duplicate consumers before consolidation.
Exercise controlled time, deterministic ordering, isolation, cleanup and typed failure
with named runnable tests. Document fixture selection and commands in docs/sop/TESTING.md.
Use test-only dependencies. Route production injection through design review.
Preserve #316 and #717 ownership. Run locked fixture and consumer tests and applicable CI.
