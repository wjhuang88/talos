# TEST-005-G: Continuous CI quality

**Status**: Intake / Unclaimed

**Source Issue**: [#1113](https://github.com/wjhuang88/talos/issues/1113)

Parent #1069, child TEST-005-G. Deliver the recurring executable CI quality mechanism specified by the Epic, with the historical A census, the C testing contract and F qualification as inputs.

Preserve every attempt with a sanitized failure fingerprint, job and step identity, checkout revision, environment/feature and fixture evidence, first causal stage, owner and disposition. Compute first-attempt success with explicit eligible-run denominators. Compute same-SHA rerun discordance only for comparable inputs. Show missing evidence, cancellations, skips, non-test failures, recurrence, unknown attribution and age separately. Avoid double counting aggregate gate failures. Compare baseline and follow-up with identical metric definitions.

Integrate collection and reporting with normal repository operation, document how to reproduce the report, and verify expected outputs on controlled fixtures including an initially failing run followed by a passing retry. Retain the failure evidence and report both attempts. Add a review and exception route for new/changed L1/L2 tests that links to the C contract. Retain redaction and access boundaries; do not collect raw private tool/session payloads. Evidence of actual runs, a named owner, a maintained report and the implementation commit are required for closure.

This is intake. Publish the owner and effective claim before implementation. F qualification remains owned by #1111.
