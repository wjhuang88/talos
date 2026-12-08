# TEST-005-G: Continuous CI quality

**Status**: Complete / Closed on closeout publication

**Source Issue**: [#1113](https://github.com/wjhuang88/talos/issues/1113)

Parent #1069, child TEST-005-G. Deliver the recurring executable CI quality mechanism specified by the Epic, with the historical A census, the C testing contract and F qualification as inputs.

Preserve every attempt with a sanitized failure fingerprint, job and step identity, checkout revision, environment/feature and fixture evidence, first causal stage, owner and disposition. Compute first-attempt success with explicit eligible-run denominators. Compute same-SHA rerun discordance only for comparable inputs. Show missing evidence, cancellations, skips, non-test failures, recurrence, unknown attribution and age separately. Avoid double counting aggregate gate failures. Compare baseline and follow-up with identical metric definitions.

Integrate collection and reporting with normal repository operation, document how to reproduce the report, and verify expected outputs on controlled fixtures including an initially failing run followed by a passing retry. Retain the failure evidence and report both attempts. Add a review and exception route for new/changed L1/L2 tests that links to the C contract. Retain redaction and access boundaries; do not collect raw private tool/session payloads. Evidence of actual runs, a named owner, a maintained report and the implementation commit are required for closure.

Registration merged in #1114. I348 starts on publication of this claim. F qualification remains owned by #1111.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex |
| Work Slice | TEST-005-G / #1113 continuous CI quality |
| Claimed At | 2026-12-02 |
| Source Issue | #1113 |
| Governance Claim PR | #1117 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Maintainer requested completion of #1069 and authorized related merges after review and CI. |
| Implementation PR | #1119 |
| Last Updated | 2026-12-02 |
| Handoff / Release Condition | Effective on #1117 merge. Publish the executable reporter, review route and verified run evidence. |


## Implementation evidence

Local API verification used the same collector and reporter for both windows.
The [November 4 run](https://github.com/wjhuang88/talos/actions/runs/41839654389)
had zero successes in one eligible first attempt. Its second attempt succeeded,
with a failed reconciliation job. The ledger retained both attempts, four failed
jobs and the downstream aggregate. The three upstream observations comprise two
governance steps on Linux and one Windows test execution step. The comparable
retry denominator was zero because equivalent inputs could not be established.

The [December 2 run](https://github.com/wjhuang88/talos/actions/runs/46788392946)
had one success in one eligible first attempt, six successful jobs and six skipped
jobs. These single-run verification windows exercise the metric definitions. A
project-wide trend requires the daily workflow artifacts. Reproduction commands
and the evidence format are in the [testing SOP](../../sop/TESTING.md).

Completion Commit: c5659ed7d2267556bbecbbe0ede9c49e908b2c53

The main workflow published two daily ledgers. November 30 had 15 successful first attempts among 31 eligible runs. December 1 had 24 among 40, with 53 unavailable attempt records. The respective 3 and 13 adjacent retries lacked comparable inputs. The discordance rate is undefined in both windows. [Workflow artifact](https://github.com/wjhuang88/talos/actions/runs/46814395204) · [Independent ledger counts](https://github.com/wjhuang88/talos/issues/1113#issuecomment-7335911238)
