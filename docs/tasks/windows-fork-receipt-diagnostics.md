# TEST-005-E-RECEIPT — Windows fork receipt diagnostics

**Status**: Complete

Completion Commit: 4f688f5fde372ce05645fe22e8b86adf4a40e266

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
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex |
| Work Slice | TEST-005-E-RECEIPT / #1127 Windows fork receipt failure during append |
| Claimed At | 2026-12-02 |
| Source Issue | #1127 |
| Governance Claim PR | #1131 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Maintainer requires repair and native verification before #1069 closes. |
| Implementation PR | #1132 |
| Last Updated | 2026-12-02 |
| Handoff / Release Condition | Effective on claim merge. Deliver controlled operation and reason coverage plus native Windows append-limit and persisted digest evidence before closing #1069. |

The Session slice covers append receipt handling and its tests. Checkpoint recovery and Desktop shutdown remain under #1106. Update this task with the implementation commit and the native result. User-facing documentation is unaffected by this internal diagnostic and validation work.

## Native verification

Windows ran the following tests on the reviewed implementation at a281cb822cf188d242ba3f8864bc1305b2c9f63f. All three passed. [Windows workspace job](https://github.com/wjhuang88/talos/actions/runs/46842068283/job/143328699641)

- `fork_receipt::tests::altered_inherited_head_reports_first_failed_receipt_operation` verifies both validation stages and the preserved bytes.
- `fork_receipt::tests::append_reports_expired_receipt_stage_without_mutation` verifies each expired load through append and a successful retry.
- `fork_receipt::tests::append_cannot_exceed_physical_limit_when_logical_records_still_fit` verifies the physical limit and persisted digest.

The original Windows log lacks the detail needed to identify its first failed operation.
