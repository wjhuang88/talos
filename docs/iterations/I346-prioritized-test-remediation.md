# I346: Prioritized test remediation

Status: Active on claim publication.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex |
| Work Slice | TEST-005-E / #1106 prioritized test remediation |
| Claimed At | 2026-12-01 |
| Source Issue | #1106 |
| Governance Claim PR | #1107 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Maintainer requested completion of #1069 and authorized related merges after review and CI. |
| Implementation PR | Pending |
| Last Updated | 2026-12-01 |
| Handoff / Release Condition | Effective on #1107 merge. Deliver named regressions, native results and owner dispositions. |

## Selection and acceptance

Retain active I324, I334, I339, I340 and I345. Retain review I277, I302 and I318, planned I249, blocked I329 T3b and paused I164. I342–I344 are complete. I345 owns shared infrastructure.

The [Story](../backlog/active/TEST-005-E-prioritized-test-remediation.md) defines runnable regressions, native acceptance and existing owners. Document commands and per-case evidence in the Story and link reusable test practices from docs/sop/TESTING.md.

The Story records the historical fork contention reproduction and the delayed
checkpoint submission control. PR #1156 covers multiline refusal diagnostics.
Windows and macOS passed both named cases on 8be75d8d. The fix merged at
9dfd27377c538b93781e112c981c069c5635a5fa. The Story tracks the remaining
historical investigations.
