# TEST-005-E-RECEIPT — Windows fork receipt diagnostics

**Status**: Active

**Source Issue**: [#1127](https://github.com/wjhuang88/talos/issues/1127)

Session owns the investigation from [TEST-005-E](../backlog/active/TEST-005-E-prioritized-test-remediation.md).
Receipt publication succeeded in the original Windows run. Append returned a generic receipt error before the test reached its file digest assertion.
[Original Windows job](https://github.com/wjhuang88/talos/actions/runs/46601089209/job/142483839031)

On Linux, expiring either the read or rewrite deadline independently produced that error with an unchanged transcript. The failing Windows stage and cause remain unknown.
[Controlled experiment](https://github.com/wjhuang88/talos/issues/1106#issuecomment-7336275218)

Acceptance requires distinguishing the first failed operation and sanitized refusal reason on Windows, exercising both stages with controlled inputs, and verifying physical-limit rejection and persisted digest with the native fixture.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex |
| Work Slice | TEST-005-E-RECEIPT / #1127 Windows fork receipt failure during append |
| Claimed At | 2026-12-02 |
| Source Issue | #1127 |
| Governance Claim PR | Pending |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Maintainer requires repair and native verification before #1069 closes. |
| Implementation PR | Pending |
| Last Updated | 2026-12-02 |
| Handoff / Release Condition | Effective on claim merge. Deliver controlled operation and reason coverage plus native Windows append-limit and persisted digest evidence before closing #1069. |

The Session slice covers append receipt handling and its tests. Checkpoint recovery and Desktop shutdown remain under #1106. Update this task with the implementation commit and the native result. User-facing documentation is unaffected by this internal diagnostic and validation work.
