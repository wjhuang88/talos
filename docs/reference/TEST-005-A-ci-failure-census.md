# TEST-005-A CI failure census — initial causal job classification

Window: 2026-11-01T05:00:00Z..2026-12-01T04:59:59Z
Collection commit: 7452e94f (run ledger).
Collection method: GitHub Actions workflow API, five-day pagination slices, then the jobs endpoint for every failure or action-required run. No logs or secrets were copied.

## Coverage

- Run-level records: 1,179 (490 success, 203 failure, 479 cancelled, 7 action_required).
- Non-success run records inspected for jobs: 210.
- Job records collected: 1697. Job-level results are not causal test counts. A single run can contain multiple failed or skipped jobs.
- Raw job logs remain on GitHub Actions. This report preserves the run and job identifiers through the source ledger and API collection procedure.

## Job result census

| Job | Result | Count |
|---|---:|---:|
| Classify CI change scope | success | 195 |
| Format + Check + Clippy + Test | cancelled | 1 |
| Format + Check + Clippy + Test | failure | 150 |
| Format + Check + Clippy + Test | success | 44 |
| I334 TEMPORARY independent SDK lock generation (not acceptance) | success | 1 |
| Linux Desktop explicit feature | failure | 6 |
| Linux Desktop explicit feature | skipped | 41 |
| Linux Desktop explicit feature | success | 148 |
| Project governance and claim registration | failure | 4 |
| Project governance and claim registration | skipped | 4 |
| Project governance and claim registration | success | 17 |
| Remote issue / owner reconciliation | failure | 58 |
| Remote issue / owner reconciliation | success | 137 |
| Windows Desktop explicit feature | failure | 15 |
| Windows Desktop explicit feature | skipped | 41 |
| Windows Desktop explicit feature | success | 139 |
| Windows Rust workspace | failure | 118 |
| Windows Rust workspace | skipped | 38 |
| Windows Rust workspace | success | 39 |
| Windows installer fixture | skipped | 8 |
| Windows installer fixture | success | 187 |
| Windows workspace validation | cancelled | 1 |
| Windows workspace validation | failure | 110 |
| Windows workspace validation | skipped | 41 |
| Windows workspace validation | success | 43 |
| macOS Desktop explicit feature | skipped | 9 |
| macOS Desktop explicit feature | success | 28 |
| macOS language plugins | failure | 4 |
| macOS language plugins | skipped | 9 |
| macOS language plugins | success | 24 |
| macOS workspace preflight | failure | 16 |
| macOS workspace preflight | skipped | 8 |
| macOS workspace preflight | success | 13 |

## Initial classification limits

- This is a run/job census, not a claim that each failed job is a distinct failure. Downstream aggregate failures and cancellation fan-out require step-level log inspection before causal counting.
- The largest follow-up surfaces are Format + Check + Clippy + Test, Windows Rust workspace, Windows workspace validation, and macOS workspace preflight.
- The Windows workspace timeout observed during release validation remains a step-budget candidate until its first causal step is extracted. It is not counted as a flaky assertion here.
- Governance and remote-owner failures are classified separately from compile/test failures.
- Historical E1–E7 evidence remains in the TEST-005 parent and #1070. This report does not reassign #316, #717, #768, #919 or #1054.

## Next audit input

1. Inspect the first failing step for each failed job family and preserve the original attempt link.
2. Deduplicate aggregate failures against prerequisite jobs and classify timeout, compile/format, governance drift, environment/oracle, product defect, or unknown.
3. Record same-SHA rerun comparisons only when checkout SHA, workflow inputs and runner facts are comparable.
4. Add denominator and age fields before selecting TEST-005-B oracle audit or implementation remediation.

## First-attempt outcomes

The 1,179 runs include 67 with multiple attempts. For these, enumerate attempts 1 through
the recorded latest attempt using GET /repos/wjhuang88/talos/actions/runs/{run}/attempts/{n}
and its paginated jobs endpoint. For the remaining runs the ledger already records attempt 1.
All 143 requested attempts returned matching run and attempt identifiers.

| First outcome | Runs |
|---|---:|
| Success | 455 |
| Failure | 245 |
| Cancelled | 470 |
| Action required | 9 |

First-attempt success was 455/1,179 (38.6%) across all runs and 455/700 (65.0%) among
runs initially concluding success or failure. Of the 245 initial failures, 203 finished
failed, 31 finished successful and 11 finished cancelled. Runner image, checkout and
workflow input equivalence require individual verification before attributing a change
in outcome to a flaky test.

The [attempt evidence](TEST-005-A-attempt-evidence.tsv) includes the API head SHA and
start time for rerun attempts. The deduplicated job table contains 655 records (622 failed and 33 cancelled).
The 483 individually verified latest-job records were one input to this table. A step name identifies
where Actions observed failure. Job rows do not cover all single-attempt cancellations.

### Failed attempts with no job evidence

Across 1,255 attempts (1,112 single-attempt runs plus 143 attempts on rerun runs),
255 attempts concluded failure. Joining on both run ID and attempt number located a
failed job for 247 of those attempts. Direct queries to the attempt-1 jobs endpoint
returned HTTP success and zero jobs for the other eight runs:

| Run IDs (all attempt 1) | Disposition |
|---|---|
| 41285526169, 41285913102, 41286469949, 41286518159 | Unknown before any job visible to the API |
| 41324624302, 41324741507, 43009089392, 45312697628 | Unknown before any job visible to the API |

The proposed diagnostic owner is CI maintenance. Inspect the check suite annotations
and workflow at each event revision before assigning a workflow or infrastructure cause.
Exclude these eight from test-level counts and retain them in the failed-attempt denominator.

### Log observations and diagnostic routing

The [fingerprint table](TEST-005-A-failure-fingerprints.tsv) joins one-to-one to
all 622 failure-conclusion job rows in the attempt evidence on (run, attempt,
job ID). The log endpoint returned content for the collector to inspect on all
622 requests. Jobs can fail during attempts that ultimately conclude cancelled.
The job denominator therefore differs from the 255 failure-conclusion attempts.
Classification records one observation per job. Multiple anomalies may occur in one log.

| Observation | Jobs | Proposed diagnostic owner and next action |
|---|---:|---|
| Downstream aggregate | 195 | CI maintenance: inspect prerequisite jobs at the same attempt. Exclude aggregate failures from test recurrence. |
| Test failure observed | 159 | Owning crate: inspect the named test and its earliest failed precondition before assigning a product or fixture defect. |
| Remote governance check | 94 | Governance: compare the Issue snapshot and owner revision used by that attempt. |
| Unknown | 69 | CI maintenance: open the failed step, locate the earliest abnormal event and route to a crate or runner owner. |
| Format difference | 64 | Change author: check the pinned formatter against the historical checkout. |
| Compiler diagnostic | 25 | Owning crate: reproduce with the logged feature selection and target. |
| Timeout signal | 11 | Workflow and crate owners: distinguish the outer job or step watchdog from an inner timeout or diagnostic message. |
| Claim validation | 5 | Governance: compare the historical claim and validator revision. |

These are automated log observations. In particular, 159 jobs with named failing
tests cannot establish a flaky-test rate. For TEST-005-B, prioritize the checkpoint
budget and Git discovery cases where an upstream failure changes a downstream
business assertion, then the negative fixtures where an earlier rejection can
mask a missing target check. Audit the platform step-budget cases separately.

### Representative retries checked against logs

| Run and job pair | Direct observation | Remaining uncertainty |
|---|---|---|
| 45653152919, Windows jobs 139342835881 and 139615264448 | Both attempts report head 26620ebc and runner image version 20261116.315.1. Git configuration path discovery failed on the first attempt. The second attempt passed. | The logs do not establish identical Git discovery inputs. |
| 46282210858, macOS jobs 141407608785 and 141558582694 | Both checkout logs report 99c2e9f38999c6dd4181e587e8cc00eb5a469545 and image version 20261123.0558.1. Both plugin steps exhausted the recorded 15-minute budget. | Per-test timing and runner load can differ. No named assertion is established as the cause. |
| 46544339348, Windows jobs 142296149729 and 142315000053 | Attempts 3 and 4 report head b1d56d64 and image version 20261123.321.1. The workspace step failed then passed. Earlier attempts 1 and 2 failed remote reconciliation. | External governance state and runner load were uncontrolled. |

Use the run and job identifiers above with the Actions job logs endpoint. Image versions refer
to the hosted image, not an identical runner instance. The Windows checkout logs also agree
within each pair: Git discovery used `26620ebc00f7323aff1c9a22481654997211a4ac` and the
workspace budget case used `b1d56d640565a74525a7be42c52ebbbe9882f673`.

### Retry comparability, recurrence and age

Group attempt rows by run ID and compare all recorded conclusions within each group.
All 67 rerun groups retained one API head SHA. In 47/67 groups at least two attempts
had different conclusions (70.1%, including cancellation and governance outcomes).
Zero groups have verified equivalence across all relevant external inputs, runner state
and test settings. The strict same-input discordance rate is therefore undefined.

Counting each named test at most once per failed job, the checkpoint discovery/admission
test occurred in 54 jobs and the recovered-source binding test in 25. The auto-allow-once
runtime test occurred in 11. These are job occurrences across revisions. Aggregate-only
rows contribute no named tests. Use the full names in the fingerprint table to reproduce
the counts before comparing a particular fix against its parent.

For the 69 unknown job observations, age is measured from parent run creation to the
window cutoff, 2026-12-01 05:00 UTC. Their runs were created between 2026-11-02 04:20 UTC
and 2026-11-30 13:17 UTC (approximately 16 hours to 29 days). This measures the age of
unexplained observations, not how long a product defect persisted.

### Platform and contract coverage

Among 622 observed failed jobs, explicit Windows lanes account for 305, macOS for 28
and Linux for 7. The remaining 282 have no OS prefix in the job name. Named failed
tests occur in 89 Windows, 17 macOS and 53 OS-unspecified jobs. Platform is assigned
from the job name only. Among the 159 named-test jobs the E1 checkpoint fixture
exercises native storage and the actor boundary (L3). E2 mixes component binding
(L2) with native history recovery (L3). The evidence cannot assign an exclusive
L1–L4 level to a mixed workspace job. Seed, parallelism, resolved features and
toolchain were not extracted systematically. Exact checkout and hosted image
comparisons cover the six job logs listed above.

### Historical cases and ownership

These references retain their original evidence scope. Only runs enumerated in the
frozen ledger contribute to window metrics.

| Case | Evidence and routing |
|---|---|
| E1 | [CI4728](https://github.com/wjhuang88/talos/actions/runs/46118283216) falls within the window. Session/checkpoint maintainers should compare recurrence across the #1054 fix. |
| E2 | [Clock isolation change](https://github.com/wjhuang88/talos/commit/153971bcab215130bf09f281ee555894e24cbf36) provides historical implementation context for the 25 named job occurrences. Route to Agent/Session. |
| E3 | [CI4657](https://github.com/wjhuang88/talos/actions/runs/45653152919) is the Windows Git pair above. Coordinate with #919/I324. |
| E4 | [I338 deadline fix](https://github.com/wjhuang88/talos/commit/afc4a5b1db419b290adec19bb15f1f630e75bbdc) is historical Red/Green evidence under its existing owner. |
| E5 | [PR #928 review](https://github.com/wjhuang88/talos/pull/928#discussion_r4666109888) records a false-green fixture. TEST-005-B should audit the target rejection stage. |
| E6 | Existing isolation, socket and handle investigations belong to [#316](https://github.com/wjhuang88/talos/issues/316), [#768](https://github.com/wjhuang88/talos/issues/768) and [#717](https://github.com/wjhuang88/talos/issues/717). These historical references are outside the run-counting procedure. |
| E7 | Historical format, missing-feature and governance examples are listed in [the Epic evidence](../backlog/active/TEST-005-deterministic-testing-ci-reliability.md). Route formatter and compiler failures to the change author, reconciliation to governance. |

### Repeating collection

Query GET /repos/wjhuang88/talos/actions/workflows/ci.yml/runs with per_page=100
and created=start..end in consecutive five-day UTC ranges. End each inclusive
range one second before the next range begins. Follow every Link rel=next, retain
pull_request or push with head_branch=main, and deduplicate by run ID. Use the
frozen ledger for the snapshot of latest attempt, since subsequent retries can
change the live API. Retrieve jobs from the attempt-specific endpoint for every
multi-attempt run. Inspect default jobs for the final failure/action-required
cohort. Join by run, attempt and job ID. Download individual job logs through
GET /repos/wjhuang88/talos/actions/jobs/{job}/logs and retain sanitized observations.

Assign the first matching observation in this order: missing log, downstream
requirement step, remote issue check, claim validation, timeout signal, named
failed test, format difference, Rust compiler diagnostic, unknown. Names come
from terminal failed-test output. An injected panic alone does not qualify.
The ordering can hide additional signals from one job and does not establish
which signal caused the first failure.
