# TEST-005-E: Prioritized test remediation

Status: Active / Claimed on claim publication.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex |
| Work Slice | TEST-005-E / #1106 prioritized test remediation |
| Claimed At | 2026-12-01 |
| Source Issue | #1106 |
| Governance Claim PR | #1107 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Maintainer requested completion of #1069 and authorized related merges after review and CI. |
| Implementation PR | Pending |
| Last Updated | 2026-12-01 |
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

### Open causal investigations

I346/#1106 retains the following observations until a narrower issue assumes
ownership or the subsystem supplies causal evidence. Passing later revisions and
the F sample counts establish the tested behavior at their recorded revisions.

| Observation | Evidence still needed for closure | Responsible subsystem |
|---|---|---|
| P1 Windows receipt unavailable, run 46601089209 | Windows verified stage-specific refusals, the physical limit and persisted digest at 4f688f5f. The original log lacks the failure stage. #1106 retains the historical P1 for disposition. | Session / #1106, [#1127 verification](../../tasks/windows-fork-receipt-diagnostics.md) |
| P1 macOS ShutdownIncomplete, run 46601089209 | The original attempt exited before the descendant PID check. Capture the failing shutdown phase and descendant state on macOS, then verify a correction using the strict native fixture. #1109 exercises the successful cleanup path. | Desktop/runtime, #1106 |
| P1 Windows actor checkpoint unavailable, CI4728 | Correlate the original second submit with its typed terminal or reproduce the same refusal with a controlled input, then verify the correction on Windows. The controlled refusal and successful F samples establish separate paths. | Agent/Session, #1106 |
| Missing installed projection, macOS at bed0c3282 | The original live provider request at step 2 or 4 lacked its projection before fork/reopen. Identify the admission or installation outcome and verify the regression on macOS. F records the failed attempt and later recovery passes. | Runtime, #1106 |

Each open P1 needs a verified fix or explicit maintainer acceptance with a
separately tracked owner before Epic closure.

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
