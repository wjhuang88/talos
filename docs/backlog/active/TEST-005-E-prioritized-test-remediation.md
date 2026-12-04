# TEST-005-E: Prioritized test remediation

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

Child of #1069. Deliver prioritized test remediation from the A census and B oracle inventory. Preserve the original failure and same-head rerun evidence. Track affected cases individually, retain their product owners, and require native execution where platform behavior is implicated.

Start with the Agent checkpoint actor test. At 2282d712 the restart child captures sanitized warnings, but the parent second-submit success assertion still precedes inspection of ModelCheckpointTerminal. Exercise a controlled refusal, make the earliest relevant stage and typed outcome observable, and retain the existing success-path operation-ID and durable-state assertions. Record exact locked test commands and results. CI4728 is a historical observation, not a proven current root cause.

Continue with the Windows receipt bound and Desktop descendant shutdown observations from run 46601089209. For each ranked case document a regression and native evidence, an existing owner with an explicit disposition, or evidence that the suspected defect is absent. Reconcile Git discovery with #919/I324, HOME isolation with #316, macOS socket behavior with #768 and existing Windows process work with #717. Retain these owners unless they explicitly accept a transfer. Cover the remaining workspace risk groups specified by the Epic. Route actual product defects separately. Unresolved P0/P1 cases stay open with an independent owner and tracking issue. Epic closeout with such a residual requires explicit maintainer acceptance. Record transferred work separately from verified fixes. For each verified fix hand F the exact implementation SHA, qualified test name and original native result with its platform and attempt.

Source evidence: docs/reference/TEST-005-B-workspace-oracle-inventory.md and docs/backlog/active/TEST-005-deterministic-testing-ci-reliability.md. Implementation begins after the collaboration claim is published.

Selected iteration: [I346](../../iterations/I346-prioritized-test-remediation.md).

## Remediation evidence and remaining ownership

The [B oracle inventory](../../reference/TEST-005-B-workspace-oracle-inventory.md)
traced eight functions across Agent, Desktop, Session, Tools and Provider. The
other 18 workspace members have target and platform inventories. Runtime received
additional named recovery qualification after the original audit. The inventory
establishes the sampling boundary for this disposition.

| Evidence group | Verified behavior or disposition |
|---|---|
| E1 checkpoint actor | #1108 added a controlled actor refusal and retained successful operation-ID and durable-state assertions. F records matched Linux observations and separate native samples. CI4728 remains the original Windows failure with unconfirmed cause. |
| E2 recovered-source binding | The traced test controls expiry and cancellation, checks foreign and changed content and inspects durable IDs. Retain this regression under Agent/Session. |
| E3 Git auto-review | CI4657 failed at discovery before later auto-review assertions. The original I324/#919 owner is open. The maintainer accepted independent tracking of this unresolved P1 by I324 for Epic closeout once the other criteria pass. [Disposition](https://github.com/wjhuang88/talos/issues/1069#issuecomment-7364600671) |
| E4 provider deadline | The reviewed fixture controls publication ordering and checks deadline rejection, cache state and producer retry. Retain the I338 regression. |
| E5 Git attributes | #928 corrected fixture object identity and differentiated parser, completeness and path failures. The B trace verified the resulting assertions. |
| E6 existing owners | #316 remains open for process HOME isolation and #717 remains open for Windows handle ownership. #768 closed through the socket fixture remediation. TEST-002/I227 remains completed. |
| E7 non-test failures | The A census separates format, feature compilation and governance failures from named tests. #1110 separated Windows test build and execution budgets. Retain the original suite timeout even after a successful native run. |

The Windows receipt regression in #1108 checks the typed refusal and durable
file digest. The macOS Desktop regressions in #1109 require native sandbox
execution and verify descendant cleanup after successful shutdown. The
[qualification report](../../reference/TEST-005-F-reproducibility.md) identifies
each tested revision and native job. The separate Desktop auto-review sandbox
error-text branch remains a P2 diagnostic concern for Desktop. Native shutdown
acceptance does not exercise that branch.

### Historical failures and recurrence review

I346 ended retrospective attribution for the four observations below on
2026-12-04. The retained failure artifacts lack the stage information needed
to choose a unique cause. Original failures and negative controls remain in
the census. A matching recurrence reopens investigation with the phase and
receipt data now collected.

| Original observation | Verified disposition | Recent named executions on affected OS |
|---|---|---|
| Windows fork receipt, run 46601089209 | Contention reproduced the old fixture failure. The smaller inherited head passed 3/3 under that load. #1167 qualified the physical byte bound and unchanged digest. Original refusal stage unknown. | 5 passed, 0 failed |
| macOS Desktop shutdown, run 46601089209 | #1145 qualified pipe draining under transient denial. #1168 fixed a separate missed broadcast. The historical report lacks the failing phase and PID states. | 5 passed, 0 failed |
| Windows actor checkpoint search, CI4728 | Missing persistent history and expiry after query can reproduce the parent assertion. #1159 distinguishes these paths in new diagnostics. The older report lacks that evidence. The current query-budget defect is tracked in #1171. | 5 passed, 0 failed |
| macOS Runtime checkpoint projection, bed0c3282 | The original failure preceded payload parsing and fork recovery. A stale-token control reproduced missing projection. #1156 qualified multiline refusal classification. The original admission result is unknown. | 8 passed, 0 failed |

Five completed CI runs contributed 15 native job logs, including a run that
failed elsewhere. Four macOS preflights each ran the Runtime case twice. The
fifth did not execute it. The observations span different commits. The
maintainer accepted independent tracking of the separate Git discovery P1
under #919. [Run links and disposition](https://github.com/wjhuang88/talos/issues/1106#issuecomment-7401778763)

### Verified plugin step budget

CI4790 exhausted the 15-minute macOS plugin step twice during compilation.
Commit b5af39b8549dae5361fe75c27297034a2249cd57 raised that step's limit to
35 minutes for native and Wasm builds with the registry-only cache. At
f0a51c667ff853aa072c90144c44b41877ea7cab, the step passed in 16m32s
(09:43:09–09:59:41 UTC). The whole job took 17m19s. This qualifies the P2
watchdog correction. The original logs identify no individual failing test.
[Native macOS timing](https://github.com/wjhuang88/talos/actions/runs/46844005230/job/143333194531)

### Native verification on 2026-12-02

- Agent long-history discovery now controls the Tokio clock. macOS passed
  `cooperative_discovery_accepts_long_bound_history` on candidate 34b195b26
  (main 65d08621e). [Native result](https://github.com/wjhuang88/talos/pull/1122#issuecomment-7333731582)
- Session uses a small inherited file and a large append to exercise the
  physical limit. Windows passed
  `fork_receipt::tests::append_cannot_exceed_physical_limit_when_logical_records_still_fit`
  on candidate d62d881c6 (main 861eeec06). Linux serial median fell from
  8.06 s to 0.14 s for this test. [Windows result](https://github.com/wjhuang88/talos/pull/1123#issuecomment-7333866798)
- Desktop captures both process observations when shutdown returns an error.
  The two strict macOS native cases passed on 9f0162f37 (main d011183de).
  The original ShutdownIncomplete cause remains open.
  [Native results](https://github.com/wjhuang88/talos/pull/1124#issuecomment-7333554141)
- CI4728 first failed while checking the recover-user tool response. The parent failed at its second-submit assertion before launching the restart child.
  Step 6 consumed the failed recover-user-5 search. The original log contains
  the generic execution error and lacks its internal refusal reason.
  [Original parent and child call sites](https://github.com/wjhuang88/talos/issues/1106#issuecomment-7363681697)
- Windows passed both checkpoint actor tests on e9da63adb (main f7780b643).
  The controlled refusals distinguish the parent search at step 5 and the
  restarted actor search at step 9. The first failed Windows attempt on
  c957a7773 also passed both tests before the standalone WAL probe reported
  SQLITE_BUSY during schema setup. [Windows results](https://github.com/wjhuang88/talos/issues/1106#issuecomment-7346472447)
- The macOS workspace passed the cancellation receipt regression on f0a51c667
  (main 6864100b0). The test releases a pending write after cleanup and verifies
  the descendant process state. The same workspace ran the Runtime checkpoint
  recovery case twice successfully. The historic missing-projection observation
  predates the admission diagnostic. [Original live-request failure](https://github.com/wjhuang88/talos/issues/1106#issuecomment-7363931526). [macOS results](https://github.com/wjhuang88/talos/actions/runs/46844005230/job/143333194728)

### Native verification on 2026-12-03

The Sandbox owner closed #1143 after independent review and native verification
of the pipe-drain fix in 9ef2bc87da504496b2113051844dbab85e521f58. macOS
exercised transient and persistent permission errors during actual pipe draining.
The Desktop shutdown test passed with native shell cleanup required. The
historical report omitted the phase that returned incomplete.
[Sandbox owner](../../tasks/macos-sandbox-pipe-drain.md)

For CI4728, Windows ran the parent refusal and successful actor recovery cases
at 7690f4cc552f78c1a1d4bf236a04a8ee272b7798. The controlled parent invalidated
the discovery lease before its single user search and captured
`permission_lease_revoked`. Both named tests and the workspace suite passed.
The workspace test step took 11m41s on attempt 1 and 11m30s on attempt 2.
On attempt 1, the CLI smoke build started 43m17s into the job and was
cancelled at the 45-minute job limit. Attempt 2 reached the same limit
while compiling talos-cli, before the mock CLI started. Windows claim
validation took 4m08s and 4m11s respectively before the smoke build.
[Windows attempt 2](https://github.com/wjhuang88/talos/actions/runs/47008238953/job/143947214107)
The historical refusal reason remains unknown.
[Windows attempt 1](https://github.com/wjhuang88/talos/actions/runs/47008238953/job/143920445228)

At 186943fda, Windows claim validation ran on the parallel Desktop runner
and passed in 4m29s (02:55:56–03:00:25 UTC).
[Desktop job](https://github.com/wjhuang88/talos/actions/runs/47023247714/job/143971071408)

PR #1146 merged to main at 46246938c2712bb093f01fae5ebf0abd9ed5afdf after all applicable checks passed.
The Windows workspace job passed on 186943fda. Its log records one pass each
for `checkpoint_failure_reports_first_refused_stage_without_tool_payload` and
`registered_model_checkpoint_discovers_admits_and_applies_through_actor`.
The rebuilt CLI mock smoke passed in 49 seconds (03:18:15–03:19:04 UTC).
[Windows workspace job](https://github.com/wjhuang88/talos/actions/runs/47023247714/job/143971071251)

On candidate 7690f4cc, macOS ran both
`registered_checkpoint_rejects_insufficient_reclaim_preserving_installed_projection`
and `runtime_coding_artifact_survives_two_checkpoints_and_fork_recovery` twice
in one workflow job. Both invocations of each test passed. The original
bed0c3282 run lacks the admission outcome needed to assign its cause.
[macOS job](https://github.com/wjhuang88/talos/actions/runs/47008238953/job/143920445274)

### Historical controls for the Windows fork and macOS checkpoint failures

On Linux at 0ba7db320, the fork fixture passed without contention. With the
fixture and three CPU loads sharing one logical CPU, the first receipt read
succeeded in 9.45 ms. The current-record read failed at a cumulative 6.146 s against the shared 5 s
deadline and reproduced the historical assertion. Substituting the fixture
from #1123 passed 3/3 under the same constraint with the size refusal and
persisted digest assertions intact. The original Windows log omits the
refusal stage. [Experiment](https://github.com/wjhuang88/talos/issues/1106#issuecomment-7372471362)

At bed0c3282 the historical macOS runtime test set passed 107/107 on Linux.
Replacing the first discovered token reproduced the missing projection at
provider step 2. The multiline tool receipt exposed the classification defect
covered by #1156. With the genuine tokens and a three-second delay before each
submission, both projections appeared and fork recovery passed (1 passed,
106 filtered, 14.75 s). The original macOS log omits the tool receipt, so its
cause remains open. [Test set](https://github.com/wjhuang88/talos/issues/1106#issuecomment-7372760976)
[Timing experiment](https://github.com/wjhuang88/talos/issues/1106#issuecomment-7373894266)

### Native qualification of the multiline refusal diagnostic

PR #1156 merged at 9dfd27377c538b93781e112c981c069c5635a5fa. CI attempt 1
passed all 12 checks on 8be75d8d0b2adb1433f57b2c76f8cc86a693e718. Windows
ran the new refusal diagnostic and the two-checkpoint recovery case once each.
macOS ran each twice. All six invocations passed. The historical macOS log
still omits the failed request's admission outcome.
[Windows](https://github.com/wjhuang88/talos/actions/runs/47081692373/job/144168440268)
[macOS](https://github.com/wjhuang88/talos/actions/runs/47081692373/job/144168440086)

### CI4728 delivery diagnostics and preflight qualification

Two controlled Linux runs reproduced the historical parent assertions through
different paths: missing persistent history and expiry after a successful query.
The original Windows parent log cannot distinguish them. PR #1159
(e2ec06a6daa9290d7f48ace6088fde607ff34508) records bounded refusal evidence;
its Windows actor success and refusal tests passed. The original CI4728 failure
stays in the census with unknown cause.

PR #1161 (ffff41e2b74af0fe5eb58c9caa16397ae79e69f4) removed five completed
I324 investigation steps and ran all 33 named Windows Git/process tests in one
Cargo invocation. PR #1164 (ea5d2526130a845547583852981f8f48ed02ee4b)
removed the empty I170 invocation and required the actual workspace test's
success line. I302 module identity collection remains associated with #717.
[F qualification, including exact native jobs](../../reference/TEST-005-F-reproducibility.md)

### Background shutdown broadcast and the historical Desktop observation

PR #1168 fixed a missed broadcast in both background shutdown waits. The
controlled regression and exact-head native results are in the F record.
The historical macOS harness finished 118 tests in 1.79 s. This rules out
ordinary expiry of the 30 s total budget and the background finalizer's 3 s
cap. The original report omitted the failing phase. An immediate receipt
failure or durable reconciliation failure remains possible.
[Historical run analysis](https://github.com/wjhuang88/talos/issues/1106#issuecomment-7400015478)

### Additional native recurrence reports

- **CI5103, Agent history continuation.** On Windows at 6d11a727 the parent timed out waiting for completion after three events. CI4827 and CI4913 had the same observable failure. The event discriminant does not identify the operation that stalled. The named test passed on #1171 attempt 2. Retain the original report under the Agent history continuation case in #1106. On recurrence, capture the last completed provider/history operation and terminal event before changing the timeout. [Original report](https://github.com/wjhuang88/talos/issues/1106#issuecomment-7380196021) · [Later Windows sample](https://github.com/wjhuang88/talos/actions/runs/47270298453/job/144849718344)
- **CI5117, Session fork recovery.** On macOS at 7d78bb92 the active-lock check passed, then recovery retired zero intents after lock release where one was expected. A's fingerprint ledger contains earlier failures of the same named test. The three calls in the test share one two-second recovery budget. The original count alone cannot distinguish an exhausted budget from another skip reason. The named test passed on #1171 attempt 1. Retain the original report under the Session fork recovery case in #1106. On recurrence, capture the recovery skip reason and remaining budget at the post-release call. [Original report](https://github.com/wjhuang88/talos/issues/1106#issuecomment-7382136921) · [Later macOS sample](https://github.com/wjhuang88/talos/actions/runs/47270298453/job/144832180082)

Triage for CI5103 is P2 for the event-wait diagnostic under B's platform time-budget category. The observed effect was expiry of the fixture wait. Escalate to the Agent owner as P1 if a trace establishes an admitted user turn losing its terminal outcome. Triage for CI5117 is P2 for deferred cleanup of an unpublished intent. The lock-held assertion protected the partial file, and the observed failure was a zero retirement count on the first post-release sweep. Escalate to the Session owner as P1 if fresh-budget recovery repeatedly fails to make progress, removes protected data or exposes the unpublished child. Both named regressions remain active. Reopen #1106 on a matching fingerprint.
