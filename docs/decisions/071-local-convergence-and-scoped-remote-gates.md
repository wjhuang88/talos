# ADR-071: Local Convergence And Scoped Remote Gates

## Status

**Accepted for governance workflow** (2026-09-03). The 2026-12-26 clarification below
records the mandatory CI prerequisite introduced on 2026-11-29. It supersedes the original
advisory treatment in decision 3 and the migration guidance.

## Context

Remote review is valuable as a stage gate, but it is a poor edit loop. A repository-wide Issue
reconciliation check recently blocked a converged implementation because unrelated Issues were
registered in a separate governance change, forcing a rebase and making valid exact-head evidence
stale without changing the implementation scope.

## Decision

The first version dates from 2026-09-03. The current enforcement section replaces the CI rule in item 3.

1. **Local convergence is the default loop.** Complete design, implementation, tests, affected
   documentation, owner synchronization, residuals, and staged-diff review locally before the
   first stable push. Intermediate local commits are allowed.
2. **Remote gates are scope-based.** Implementation candidates require exact-head CI and the
   authorization-specific independent review required by their Work Slice. Permission, sandbox,
   process-hardening, release, public API, and security changes retain their applicable hard gates.
   Governance-only candidates run checks relevant to their files.
3. **Global reconciliation is batched.** Open-Issue registration, global owner matrices, Board
   mirrors, and unrelated metadata are separate governance work. They must not block or invalidate
   an unrelated implementation candidate; temporary drift is a separately owned residual.
4. **Evidence invalidation is substantive.** Code, behavior, contract, security scope, acceptance,
   validation evidence, or a relevant target-base change requires fresh exact-head evidence.
   Comments, labels, Issue synchronization, unrelated reconciliation, and Board/matrix batches that
   leave the candidate and relevant base unchanged do not.
5. **One stable candidate, batched corrections.** Fix routine findings locally and submit them
   together. Do not create a new PR for each compile, wording, owner-sync, or reviewer finding.
   A substantive correction produces one new stable candidate and fresh gates.

## Enforcement And Migration

> Historical guidance, superseded by [current enforcement](#current-enforcement-2026-12-26).

The `remote-governance-reconciliation` job is advisory for implementation PRs while changed-file
routing is being implemented. It remains required evidence for dedicated governance,
release, and closeout reconciliation batches. The PR body must record its result and any residual.
This ADR does not waive relevant security review, exact-head validation, merge-time CAS, or
Completion Commit evidence.

## Current Enforcement (2026-12-26)

[Commit `29c80490`](https://github.com/wjhuang88/talos/commit/29c80490fad2ab84247e0f06eb058bf2a4a77550)
made remote Issue-owner reconciliation a prerequisite for project governance in
[Talos CI](../../.github/workflows/ci.yml). The maintainer confirmed this ordering for both
implementation and governance changes. A failed prerequisite stops dependent checks even when
another work slice owns the discrepancy. The [routing tests](../../scripts/test_ci_change_classifier.py)
cover this dependency.

Keep unrelated repairs in a separately owned batch. Local work may continue within its claim.
Record the failed check and any residual in the PR. After repair, rerun the affected checks if
their inputs are current. If the candidate still contains a stale matrix, update it and validate
the new head. Existing review and evidence rules continue to apply.

## Consequences

A failed prerequisite saves native runner time and can delay unrelated candidates. A skipped
test supplies no passing evidence. See [CI routing](../sop/TESTING.md#pull-request-ci-routing)
for independent workflows, reporting jobs and the difference between failure and planned skips.
