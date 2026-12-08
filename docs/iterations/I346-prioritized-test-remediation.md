# I346: Prioritized test remediation

Status: Complete / Closed on closeout publication.

Completion Commit: 7188a74d52b2ce7829b2f3010a776525fb401112

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex |
| Work Slice | TEST-005-E / #1106 prioritized test remediation |
| Claimed At | 2026-12-01 |
| Source Issue | #1106 |
| Governance Claim PR | #1107 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Maintainer requested completion of #1069 and authorized related merges after review and CI. |
| Implementation PR | #1171 |
| Last Updated | 2026-12-04 |
| Handoff / Release Condition | Effective on #1107 merge. Deliver named regressions, native results and owner dispositions. |

## Selection and acceptance

Retain active I324, I334, I339, I340 and I345. Retain review I277, I302 and I318, planned I249, blocked I329 T3b and paused I164. I342–I344 are complete. I345 owns shared infrastructure.

The [Story](../backlog/active/TEST-005-E-prioritized-test-remediation.md) defines runnable regressions, native acceptance and existing owners. Document commands and per-case evidence in the Story and link reusable test practices from docs/sop/TESTING.md.

The Story records the historical fork contention reproduction and the delayed
checkpoint submission control. PR #1156 covers multiline refusal diagnostics.
Windows and macOS passed both named cases on 8be75d8d. The fix merged at
9dfd27377c538b93781e112c981c069c5635a5fa. The Story tracks the remaining
historical investigations.

The Story now records #1159's bounded history delivery diagnostics and the
Windows workspace qualification for #1161 and #1164. The original CI4728
parent log lacks the refusal evidence needed for retrospective attribution.
[F native results](../reference/TEST-005-F-reproducibility.md)
