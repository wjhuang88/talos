# TEST-005-F: Reproducibility qualification

Status: Active / Claimed on claim publication.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex |
| Work Slice | TEST-005-F / #1111 reproducibility qualification |
| Claimed At | 2026-12-01 |
| Source Issue | #1111 |
| Governance Claim PR | PR_PENDING |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Maintainer requested completion of #1069 and authorized related merges after review and CI. |
| Implementation PR | Pending |
| Last Updated | 2026-12-01 |
| Handoff / Release Condition | Effective on PR_PENDING merge. Publish exact-revision qualification evidence and original attempts. |

Child of #1069. Qualify the verified fixes handed off by #1106 using an exact implementation revision, pinned toolchain, Cargo.lock, explicit features, fixture mode and native platform. Record each original attempt, command, denominator, concurrency, failures and disposition.

Use the A/B risk inventory to select deterministic regressions. Plan at least 20 matched inputs for repaired high-risk logic with isolated and concurrent execution. Document separate native budgets for Windows checkpoint/fork receipt and macOS descendant cleanup before execution. Preserve original failures and distinguish controlled refusals, actual regressions, suite timeouts and missing platform coverage. A macOS Desktop result counts for process cleanup only when execution of the sandbox assertions is proven.

Reconcile the Linux evidence already posted on #1106 against the exact reviewed revisions and test contents. Keep historical and current samples distinct. Qualify isolated fixtures, intentional faults and shared-resource contention where relevant. Output a reproducible report and runnable commands for G; unresolved failures retain owners and evidence. Scope and claim must be published before new F implementation.

## Sampling plan

For each repaired high-risk logic case record at least 20 isolated runs and 20 concurrent executions on Linux. For native Windows checkpoint and receipt cases, begin with one named execution per case at the reviewed revision. For macOS descendant cleanup require one strict native run of both shutdown and interrupt. A native first-attempt failure requires diagnosis and a documented follow-up sample decision. Capture the exact native runner, log, revision and feature selection. Describe outstanding platform limits separately.

Selected iteration: [I347](../../iterations/I347-test-reproducibility-qualification.md).
