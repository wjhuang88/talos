# CI-001 CI reliability follow-up

Status: Intake / Unclaimed

Source: [GitHub Issue #1543](https://github.com/wjhuang88/talos/issues/1543)

Track the remaining work after [#1528](https://github.com/wjhuang88/talos/pull/1528)
and [plugin PR #193](https://github.com/wjhuang88/talos-plugins/pull/193).
The original tasks remain complete. This intake does not select an iteration,
assign either repository or authorize implementation.

## Follow-up evidence

- Compare repeated native Windows Desktop runs on matching source and toolchains.
  Record test names and the Auto case's process and result timing. The serial
  run passed all 130 tests. The two earlier 15-second timeouts remain unexplained.
  Preserve the assertion, deadlines, test coverage and concurrency inside tests.
  Record the cause and regression check or the evidence and criteria for retaining
  serial scheduling.
- At Talos `ad4e330ba` and talos-plugins `aecd5e816`, 98 of 108 external Action
  step references use tags or branches. Verify upstream commits, update and
  rollback procedures, checks for new references and any reviewed exceptions.
  Each repository controls its own changes.
- Assess extracting Windows workspace diagnostics, Git identity checks and
  release notes into testable scripts. Compare outputs, failure propagation,
  cancellation, cleanup and evidence on fixtures. Keep permissions, dependencies
  and time limits visible in the workflows.
- Compare first attempts, retries, queue and execution percentiles, runner time
  and required coverage by route, OS and architecture. State the sample window,
  gaps and any remaining decisions. Keep skipped and cancelled jobs separate.

Failed prerequisites must block dependent tests. Keep independent matrices,
the plugin delivery gate and full release evidence requirements. No change
to product behavior, branch protection, publishing or history is authorized.
Record reviewed evidence and the disposition of unresolved work before closure.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Unclaimed |
| Responsible Actor | Not assigned |
| Executing Agent | Not assigned |
| Work Slice | Cross-repository CI reliability and maintenance follow-up |
| Claimed At | Not applicable |
| Source Issue | #1543 |
| Governance Claim PR | Not applicable |
| Authorization Mode | Not applicable |
| Authorization Evidence | Not applicable |
| Implementation PR | Not started |
| Last Updated | 2026-12-28 |
| Handoff / Release Condition | Refine the scope and establish ownership before implementation. |

## Required reads

Review the [Talos record](../../tasks/2026-12-26-ci-workflow-gates.md),
[plugin record](https://github.com/wjhuang88/talos-plugins/blob/aecd5e8164627e31b908b12dd7625151501feb4b/docs/tasks/2026-12-26-ci-workflow-gates.md),
[CI routing rules](../../sop/TESTING.md#pull-request-ci-routing),
[ADR-071](../../decisions/071-local-convergence-and-scoped-remote-gates.md)
and [TEST-005-G](TEST-005-G-continuous-ci-quality.md).
