# CI workflow gates

Status: Review

Keep failed prerequisites from running dependent tests. Preserve the native
platform checks and reduce repeated work on documentation and SDK changes.
This infrastructure task has no product acceptance or release authority.

## Selection on 2026-12-26

At `6e26c9214`, the 412 numbered owners leave I164 and I404 paused,
I249 planned, I277, I302 and I318 in Review, and I324 decision-blocked.
Keep I340, I363, I417 and I420 with their actors. Leave #1089, #1445,
#1473 and #1510 in place, including the Desktop test concurrency proposal
and Search observation. Keep #1521's Linux language checks. The completed
routing and reporting tasks do not own these repairs. No iteration is activated.

## Execution

Use Standard mode with no deferred tracker. The maintainer requested these
repairs and authorized registration, separate branches, independent review
and merge after CI. Use the existing runners, pinned toolchain and locked
dependencies. No paid services, rule changes, product edits, history deletion,
publication or deployment. The plugin repository owns its own orchestration.

1. After the claim reaches main, test the routing and failure cases, then
   update CI and its scripts. Keep remote reconciliation and governance as
   prerequisites. Preserve diagnostics and required checks. Bound waits,
   remove duplicate work, and require full validation on ambiguous changes.
2. Validate preview-only defaults, preservation of active workflow evidence,
   the five CLI artifacts and optional Test Kit before publication, and the
   site before upload. Use fixtures only. Keep tag and release authority intact.
3. Reconcile the testing and collaboration guides and platform map. Run both
   governance validators, targeted regressions and locked preflight. Verify
   independent review, exact PR checks and concurrent changes before merge.
   Close here and in the [Board](../BOARD.md) using the merged commit.

Use a separate checkout and one implementation PR. If a step fails, retain
the example, fix and rerun it before continuing. Record any blocked check
and the next command here. Revert through a reviewed PR if necessary.

## Candidate validation

The candidate keeps the reconciliation and governance dependencies. Windows
normal steps now require prior success. The SDK verifier checks the named
subset on each platform. Linux retains its session tests and language checks.
The target classifier selects the optional matrices and Ubuntu documentation
route. Only a verified full PR may supply release evidence.

Use the [routing and fixture checks](../sop/TESTING.md#pull-request-ci-routing),
project governance, collaboration validation and `./scripts/release_preflight.sh`.
Review the five-platform CLI and Kit contract against the plugin repository.
Use synthetic inputs for maintenance, publication and deployment checks. Verify
the resulting job set and independent review on the implementation PR. Close
with the existing merge commit and the PR number after validation.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | Talos CI prerequisites, routing, workflow maintenance and artifact checks |
| Claimed At | 2026-12-26 |
| Source Issue | None |
| Governance Claim PR | #1524 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Maintainer requires independent agent review and passing CI before merge. The shared account records the merge decision separately. |
| Implementation PR | Not started |
| Last Updated | 2026-12-27 |
| Handoff / Release Condition | Record the merged checks and evidence here or hand off the remaining checks explicitly. |

Assignment takes effect only when [#1524](https://github.com/wjhuang88/talos/pull/1524) reaches main.
