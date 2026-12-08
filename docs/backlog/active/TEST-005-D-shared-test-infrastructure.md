# TEST-005-D: Shared deterministic test infrastructure

**Status**: Complete / Closed on closeout publication
**Source Issue**: [#1103](https://github.com/wjhuang88/talos/issues/1103)
**Parent Epic**: [TEST-005](TEST-005-deterministic-testing-ci-reliability.md)

Inventory existing test helpers and dependency boundaries. Identify real duplicate consumers
before selecting shared clock, synchronization, isolation, cleanup or diagnostic fixtures.
Verify each selected helper with named tests. Preserve existing owners for #316 and #717.

Selected iteration: [I345](../../iterations/I345-shared-test-infrastructure.md).

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex |
| Work Slice | TEST-005-D / #1103 shared test infrastructure |
| Claimed At | 2026-12-01 |
| Source Issue | #1103 |
| Governance Claim PR | #1104 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Maintainer requested completion of #1069 and authorized related merges after review and CI. |
| Implementation PR | #1105 |
| Last Updated | 2026-12-02 |
| Handoff / Release Condition | Effective on #1104 merge. Verify named fixtures and document their test-only consumers. |

## Completion evidence

Completion Commit: `8bad1c0f046edf0e9c4a223793be63bb9977736c`

#1105 published the shared test-only HTTP header reader and its consumer inventory
in the testing SOP. Four named tests cover the paused-clock deadline, premature
EOF, the exact header limit and preservation of the body, and independent peers
with explicit completion and cleanup. Locked Linux library runs passed 41 tests
with default features and 662 with network and file-write enabled.

The original Windows workspace step timed out during run 46671513169. After
#1110 separated compilation and execution budgets, the reviewed equivalent patch
at a7a29a6ff passed the [Windows workspace job](https://github.com/wjhuang88/talos/actions/runs/46683713378/job/142774394228)
in 32m44s. #316 and #717 retain their existing owners.
