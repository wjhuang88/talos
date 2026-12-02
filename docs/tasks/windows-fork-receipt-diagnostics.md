# TEST-005-E-RECEIPT — Windows fork receipt diagnostics

**Status**: Intake / Unclaimed

**Source Issue**: [#1127](https://github.com/wjhuang88/talos/issues/1127)

Session owns the investigation from [TEST-005-E](../backlog/active/TEST-005-E-prioritized-test-remediation.md).
Receipt publication succeeded in the original Windows run. Append returned a generic receipt error before the test reached its file digest assertion.
[Original Windows job](https://github.com/wjhuang88/talos/actions/runs/46601089209/job/142483839031)

On Linux, expiring either the read or rewrite deadline independently produced that error with an unchanged transcript. The failing Windows stage and cause remain unknown.
[Controlled experiment](https://github.com/wjhuang88/talos/issues/1106#issuecomment-7336275218)

Acceptance requires distinguishing the first failed operation and sanitized refusal reason on Windows, exercising both stages with controlled inputs, and verifying physical-limit rejection and persisted digest with the native fixture.
