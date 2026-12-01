# I342: CI failure census

Status: Active on merge of #1087. The collaboration claim is in the [TEST-005-A owner](../backlog/active/TEST-005-A-ci-failure-census.md).

## Selection

Retain active I324, I334, I339 and I340, the review gates for I277, I302 and I318, planned I249, paused I164 and blocked I329 T3b. I341 is complete. I342 uses historical CI evidence and requires no edits to their implementations.

## Deliverable

Freeze a 30-day UTC window and enumerate main and PR CI runs, including their original and subsequent attempts. Publish a sanitized ledger, collection procedure and ranked audit inputs under docs/reference. Record missing logs and distinguish a step timeout from a failing test assertion. Independently compare representative rows with raw logs and reconcile failed attempts and metric denominators before closing #1070. Parent #1069 stays open.
