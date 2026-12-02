# TEST-005-F: Reproducibility qualification

Status: Complete / Closed on closeout publication.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex |
| Work Slice | TEST-005-F / #1111 reproducibility qualification |
| Claimed At | 2026-12-01 |
| Source Issue | #1111 |
| Governance Claim PR | #1112 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Maintainer requested completion of #1069 and authorized related merges after review and CI. |
| Implementation PR | #1116 |
| Last Updated | 2026-12-02 |
| Handoff / Release Condition | Effective on #1112 merge. Publish exact-revision qualification evidence and original attempts. |

Child of #1069. Qualify the verified fixes handed off by #1106 using an exact implementation revision, pinned toolchain, Cargo.lock, explicit features, fixture mode and native platform. Record each original attempt, command, denominator, concurrency, failures and disposition.

Use the A/B risk inventory to select deterministic regressions. Plan at least 20 matched inputs for repaired high-risk logic with isolated and concurrent execution. Document separate native budgets for Windows checkpoint/fork receipt and macOS descendant cleanup before execution. Preserve original failures and distinguish controlled refusals, actual regressions, suite timeouts and missing platform coverage. A macOS Desktop result counts for process cleanup only when execution of the sandbox assertions is proven.

Reconcile the Linux evidence already posted on #1106 against the exact reviewed revisions and test contents. Keep historical and current samples distinct. Qualify isolated fixtures, intentional faults and shared-resource contention where relevant. Output a reproducible report and runnable commands for G; unresolved failures retain owners and evidence. Scope and claim must be published before new F implementation.

## Sampling plan

For each repaired high-risk logic case record at least 20 isolated runs and 20 concurrent executions on Linux. For native Windows checkpoint and receipt cases, begin with one named execution per case at the reviewed revision. For macOS descendant cleanup require one strict native run of both shutdown and interrupt. A native first-attempt failure requires diagnosis and a documented follow-up sample decision. Capture the exact native runner, log, revision and feature selection. Describe outstanding platform limits separately.

Selected iteration: [I347](../../iterations/I347-test-reproducibility-qualification.md).

## Completion evidence

Completion Commit: `c9fb72407f3399d0c7ba25ceac89ce253078b237`
Supplemental qualification commit: `69a0b645caf8c76a4f838cf273fb94b96bd9c0f9` (#1120), including 60 matched Linux observations.

#1116 published the reproducibility report and the testing SOP entry point. The report identifies native runner images, actual fixture selections where known, first failures, revision-specific Linux denominators and remaining causal uncertainty. E owns further remediation and G consumes the reported baselines.
