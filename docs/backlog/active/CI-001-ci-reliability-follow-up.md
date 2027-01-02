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

## Workspace validation work items

[Execution record](../../tasks/2027-01-01-ci-workspace-validation.md) for the Talos performance follow-up.
Only W1–W6 are in Review / Claimed under #1656. The
[controlled comparison](../../reference/ci-workspace-validation.md#accepted-comparison)
passed eight limits. Exact-head review and post-merge monitoring are pending.
The remaining intake stays unassigned under the [collaboration SOP](../../sop/AGENT-COLLABORATION.md).
Keep Windows Desktop scheduling, Action pinning, script extraction and plugin
work independently tracked. No release, product or branch protection change.

**Outcome.** Full PR and main validation should detect the same regressions
with less compilation. Every permanent standalone check must protect a named
contract that the ordinary suite cannot verify. A temporary delivery check
needs an owner and an exit condition. Renaming a step or moving it into a
script leaves its cost and coverage obligations intact.

### Starting observations

2026-12-31 UTC, successful full runs. Cells show job time and Cargo
`Compiling` lines / distinct package name and version pairs.

| Run | macOS preflight | Windows workspace |
|---|---|---|
| [52982806800](https://github.com/wjhuang88/talos/actions/runs/52982806800) | 51m12s · 1780/832 | 38m45s · 172/76 |
| [52982266520](https://github.com/wjhuang88/talos/actions/runs/52982266520) | 31m16s · 144/33 | 32m42s · 117/23 |
| [52964666463](https://github.com/wjhuang88/talos/actions/runs/52964666463) | 46m49s · 1770/832 | 51m58s · 1520/646 |

Even with exact cache hits in 52982266520, macOS reported 11 builds of
`talos-session` and Windows 13 of `talos-tools`. Different features, targets
and profiles can require distinct artifacts. These observations establish
investigation priorities only. No savings or trend can be inferred from them.

### Delivery checkpoints

- [ ] **W1 · Reproduce costs before edits (P0).** Extend the existing
  [CI quality](TEST-005-G-continuous-ci-quality.md) report or supply a
  reproducible companion command with sanitized fixtures. Trace every command
  in both jobs through called scripts, including shared Linux SDK callers.
  Record run, attempt, SHA, event, OS/arch, image, toolchain, lockfiles, cache
  key match and restore time, package, target, profile, features and test binary.
  Separate queue, compile/link, test execution and other time. Mark unknowns and
  overlapping intervals explicitly. Confirm suspected rebuilds using Cargo
  timings and feature trees. Checkpoint W1 passes when a second reader can
  reproduce counts and stage boundaries from fixtures including a cache miss,
  a hit, a retry and a skipped job. Identify the slowest Windows test binaries
  separately from compilation. Freeze the comparison protocol below.

- [ ] **W2 · Decide each check's future (P0, after W1).** Produce a reviewed
  before/after matrix covering 100% of workflow steps and nested invocations.
  For each record the protected behavior, exact cases or assertions, trigger,
  native environment, isolation, required failure signal, proposed destination,
  owner, evidence link and rollback command or revert commit. Classify each as
  ordinary regression, permanent isolated contract, temporary acceptance or
  diagnostic. Checkpoint W2 requires zero unclassified rows and reviewer
  agreement on exceptions. Keep any row with uncertain coverage running.

- [ ] **W3 · Consolidate ordinary regressions (P1, after W2).** Migrate one
  platform or contract per reversible change. Compare discovered and executed
  test identities under the same configuration. Preserve required output,
  permissions, timeouts, serialization and process boundaries. Verify a passing
  case, an omitted or renamed required case, and a failing assertion with
  controlled fixtures. Both negative cases must fail the replacement gate.
  A green zero-test filter is a failure. Remove the old invocation only after
  this comparison. Checkpoint W3 requires links to old and new results for
  every migrated row and zero uncovered assertions.

- [ ] **W4 · Reduce remaining build and test time (P1, after W3).** Group only
  compatible targets and feature sets. Measure one change at a time, starting
  with the largest verified costs. Evaluate reuse of CLI binaries, check versus
  Clippy coverage, cache restore/save cost and Windows slow tests. Preserve
  standalone and tagged preflight behavior. Retain the existing configuration
  if a trial loses evidence or increases runner cost without approval. Checkpoint
  W4 requires measured deltas per trial and the performance gate below.
  Parallel jobs count toward the same total.

- [ ] **W5 · Prevent recurrence (P0, after W2, required before closure).**
  Update [testing](../../sop/TESTING.md), [iteration closeout](../../sop/ITERATION-WORKFLOW.md)
  and workflow tests. Require each added standalone invocation, including nested
  scripts, to declare contract, owner, isolation reason, measured cost and
  review trigger. Temporary checks also require an expiry and disposition at
  closeout. Reject missing or expired entries in validation without silently
  disabling the check. Exercise valid, missing, expired and nested cases.
  Checkpoint W5 requires passing fixtures and a documented process for updating
  the inventory and reviewing cost changes on future PRs.

- [ ] **W6 · Verify and monitor (P0, after W3–W5).** Attach the comparison,
  native run URLs, coverage matrix, independent review and existing pushed
  implementation SHAs. Recheck the first five eligible full runs per platform
  after merge. Restore a lost gate immediately. For a sustained budget miss,
  revert the responsible change or record a reviewed correction with owner
  and due date. Keep the work open until verified. Closing this slice alone
  cannot close #1543.

### Initial decisions to test at W2

| Candidate | Proposed destination and proof required |
|---|---|
| I334 SDK named acceptance | Match required names and outcomes on all three platforms against ordinary integration results. Keep any unmatched consumer or environment contract. |
| Windows model, Git and PowerShell | Map exact cases to native suites. Retain any distinct feature, serialization, timeout and identity assertions. |
| Windows agent checkpoint and workspace prebuild | Preserve checkpoint selection and separate timeout budgets. Verify artifact reuse before removing any invocation. |
| Pending-store permission denial | Require actual permission-denied evidence in the intended environment. A skipped path cannot satisfy it. |
| WAL diagnostics | Check who consumes success evidence before moving to failure-only or manual collection. Prove the original failure survives collection. |
| SDK feature matrix, local storage and SQLite | Keep independent manifests, locked dependency resolution, disabled-feature assertions and external API checks. Reject accidental feature unification. |
| CLI/TUI smoke and locale | Reuse only a binary with matching configuration and provenance. Exercise the real processes on each required platform. |

### Performance and release gates

Proposed planning thresholds, to confirm at W1 before optimization. Compare
baseline and candidate with unchanged product sources, pinned toolchain,
runner class, fixture selection and coverage. Alternate runs where practical.
Use at least three successful first attempts per revision per platform for
each of exact-hit and cold-cache cohorts. Separate fallback restores and
unknowns. Report individual samples, median, range, failures and retries.
Use the wider CI quality window for percentiles and first-attempt reliability.
Insufficient comparable evidence keeps the checkpoint open.

- For **each platform**, reduce median exact-hit compilation time by at least
  15% and median exact-hit job elapsed time by at least 10%. Include any
  replacement jobs on the critical path. Cold median elapsed time and summed
  runner minutes per full route must each stay within 5% of baseline in their
  respective cohorts. Report queue time separately. No threshold changes after
  measurement without a recorded scope decision and fresh comparison.
- Require zero lost contracts, zero expired checks and zero unexplained new
  failures. Verify failed prerequisites block downstream jobs, reduced routes
  remain scoped, and missing, cancelled or skipped results cannot supply
  required evidence. Preserve full release checks and the plugin delivery gate.
- Run `python3 scripts/test_ci_quality.py`, `python3 scripts/test_ci_workflows.py`,
  `python3 scripts/test_ci_change_classifier.py`, both governance validators
  and `./scripts/release_preflight.sh` with the repository toolchain. Require
  locked workspace tests and exact-head native CI for affected platforms.
  Record commands, results and residuals here before updating derived views.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Unclaimed |
| Responsible Actor | Not assigned |
| Executing Agent | Not assigned |
| Work Slice | Remaining cross-repository follow-up outside the W1–W6 task |
| Claimed At | Not applicable |
| Source Issue | #1543 |
| Governance Claim PR | Not applicable |
| Authorization Mode | Not applicable |
| Authorization Evidence | Not applicable |
| Implementation PR | Not started |
| Last Updated | 2027-01-01 |
| Handoff / Release Condition | Refine the scope and establish ownership before implementation. |

## Required reads

Review the [Talos record](../../tasks/2026-12-26-ci-workflow-gates.md),
[plugin record](https://github.com/wjhuang88/talos-plugins/blob/aecd5e8164627e31b908b12dd7625151501feb4b/docs/tasks/2026-12-26-ci-workflow-gates.md),
[CI routing rules](../../sop/TESTING.md#pull-request-ci-routing),
[ADR-071](../../decisions/071-local-convergence-and-scoped-remote-gates.md)
and [TEST-005-G](TEST-005-G-continuous-ci-quality.md).
