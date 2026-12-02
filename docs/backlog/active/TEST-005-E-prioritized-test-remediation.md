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
| E3 Git auto-review | CI4657 failed at discovery before later auto-review assertions. The original I324/#919 owner is open. That P1 discovery residual requires separate acceptance before Epic closure if still unresolved. |
| E4 provider deadline | The reviewed fixture controls publication ordering and checks deadline rejection, cache state and producer retry. Retain the I338 regression. |
| E5 Git attributes | #928 corrected fixture object identity and differentiated parser, completeness and path failures. The B trace verified the resulting assertions. |
| E6 existing owners | #316 remains open for process HOME isolation and #717 remains open for Windows handle ownership. #768 closed through the socket fixture remediation. TEST-002/I227 remains completed. |
| E7 non-test failures | The A census separates format, feature compilation and governance failures from named tests. #1110 separated Windows test build and execution budgets. Retain the original suite timeout even after a successful native run. |

The Windows receipt regression in #1108 checks the typed refusal and durable
file digest. The macOS Desktop regressions in #1109 require native sandbox
execution and verify descendant cleanup at the observed shutdown stage. The
[qualification report](../../reference/TEST-005-F-reproducibility.md) identifies
each tested revision and native job. The separate Desktop auto-review sandbox
error-text branch remains a P2 diagnostic concern for Desktop. Native shutdown
acceptance does not exercise that branch.
