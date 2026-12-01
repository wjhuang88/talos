# I342: CI failure census

Status: Complete / Closed. The collaboration claim and acceptance evidence are in the [TEST-005-A owner](../backlog/active/TEST-005-A-ci-failure-census.md).

Completion Commit: `972137e5cb0aa4bb8ae98562c0fb233286863cce`

## Selection

Retain active I324, I334, I339 and I340, the review gates for I277, I302 and I318, planned I249, paused I164 and blocked I329 T3b. I341 is complete. I342 uses historical CI evidence and requires no edits to their implementations.

## Deliverable

Freeze a 30-day UTC window and enumerate main and PR CI runs, including their original and subsequent attempts. Publish a sanitized ledger, collection procedure and ranked audit inputs under docs/reference. Record missing logs and distinguish a step timeout from a failing test assertion. Independently compare representative rows with raw logs and reconcile failed attempts and metric denominators before closing #1070. Parent #1069 stays open.

## Closeout — 2026-12-01

[PR #1090](https://github.com/wjhuang88/talos/pull/1090) published the
[census and collection procedure](../reference/TEST-005-A-ci-failure-census.md) and
[run ledger](../reference/TEST-005-A-ci-run-ledger-2026-12-01.md) to `main`. Independent review
approved `0ba7db3209df87182b9903574abf3f7dd2e0f84f` and
[CI #4862 attempt 2](https://github.com/wjhuang88/talos/actions/runs/46601089209/attempts/2)
passed all 12 checks on that head. The eight failed attempts with zero returned jobs are
an explicit coverage gap. The TEST-005-A owner records the post-window macOS and Windows
observations separately for TEST-005-B / #1092 in [I343](I343-repository-wide-oracle-audit.md).
Reconcile #1070 after the closeout reaches `main`; #1092 and #1069 remain open.
