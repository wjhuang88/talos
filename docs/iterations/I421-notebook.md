# I421 Model-managed notebook

> Document status: Active
> Published plan date: 2026-12-26
> Planned objective: Replace cognitive memory with an opt-in global and session notebook.
> MVP deliverable: A user can manage notes directly and have the current model remember, recall, correct and forget a preference across two real Talos sessions.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | Verify the end-to-end notebook transition, host parity, erasure, legacy removal and release migration evidence |
| Claimed At | 2026-12-26 |
| Source Issue | #475, #114 and #116 |
| Governance Claim PR | #1525 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Sole maintainer delegated concurrent delivery, independent Agent reviews and merges after checks. Require independent security, technical and API review and a separate maintainer decision for each candidate. |
| Implementation PR | Not started |
| Last Updated | 2026-12-26 |
| Handoff / Release Condition | Retain until the assigned acceptance has verified implementation evidence or an explicit handoff. |

Effective only on merge of [#1525](https://github.com/wjhuang88/talos/pull/1525) to main.

## Selection and working agreement

At b02d3bb3e the 412 numbered owners retain I164 and I404 paused, I249
planned and deferred, I277, I302 and I318 in Review pending their own
evidence and I324 decision-blocked on Git. No separate Blocked header.
Preserve active I340, I363, I417 and I420, PRs #1089, #1473, #1510 and
the paused #1445. No overlapping memory branch, PR or owner was found.
The maintainer explicitly authorized this parallel iteration in a separate
worktree, GitHub synchronization, independent Agent review and merge after
successful checks. The repository has one collaborator. Disclose shared
identity separately from the merge decision. Use Standard mode with no
deferred tracker. The [decision and disposition ledger](../decisions/161-model-managed-notebook.md)
reconcile the December requirements and prior decisions on claim merge.

## Ordered implementation and gates

1. [MEM-010](../backlog/active/MEM-010-user-origin-memory-admission.md)
   under #114 first. Baseline Rust 1.99.0 cargo test --locked -p talos-memory
   passed 71 tests at b02d3bb3e. Verify the user-only extractor, evidence,
   sensitivity, duplicates, limits and unchanged TLOG in a separate commit.
2. [MEM-012-B](../backlog/active/MEM-012-B-pages.md) and
   [MEM-011](../backlog/active/MEM-011-extensible-memory-scopes.md)
   under #116. Establish scoped page transactions first, then add separate
   v1–v3 migration fixtures, read-only inspection, consent, erasure,
   rollback, fault and multi-process checks. No live dual engines.
3. [MEM-012-C](../backlog/active/MEM-012-C-hosts.md) under #475.
   Exercise tool authority, shared prompt and real user management in all
   hosts. Cut over atomically. Run synthetic scripted conversations first.
   Separately record representative real model, settings, repetitions,
   prompt version, write and cross-session recall rates, correction, scope,
   injection resistance, irrelevant calls and cost. Require every scenario
   demonstrated, zero unauthorized effects and no forced memory calls.
   Report failures and observed rates even on passing runs.
4. [MEM-012](../backlog/active/MEM-012-evolving-memory-experience.md)
   verifies removal against the exact symbol, dependency and API inventory.
   Replace algorithm tests with applicable safety checks. Update user-facing
   README translations, CLI help, SDK examples, architecture, schema and
   release migration docs. Verify feature combinations and external fixtures.
   Run locked focused and workspace tests, fmt, Clippy, release_preflight.sh,
   both governance validators, applicable platform CI and independent
   technical, API and security reviews on each stable candidate.

## Checkpoints and recovery

Work locally from the merged claim in an isolated implementation worktree.
Use ordinary local resources and CI, private synthetic profiles and bounded
evaluation. No release, paid inference without consent, live personal data,
destructive user migration, session redesign or unrelated site work. Prefer
off and fail closed on ambiguity. Do not bypass a failed gate. Preserve
the failure and fix locally, then repeat the affected validation. Keep
recovery compatible with deletion. Record changes, validation, next gate
and outstanding risks here and on the owning Story. Resume from the first
incomplete item after verifying main, authorization and evidence. Synchronize
the indexes, Board, matrix and Issues after owners. Completion requires
existing implementation SHAs and separate closeout.

## Local execution on 2026-12-26

Claim #1525 merged at 9d43a1bb5 after independent review 8095435768
and CI 51961706513. Use feat/i421-model-notebook. A five-role probe
on the baseline admitted assistant and user. At e010f650c it admitted
only user. The locked memory suite passed 72 tests. Existing rows were
untouched. With the new page operations, 81 tests passed including
separate profile roots, stale consent, concurrent updates, restart,
literal Unicode search, aliases and transactional rollback. Clippy passed
after replacing test unwraps. Resolve only the parent directory of the
database to accommodate macOS /var while retaining NOFOLLOW on the leaf.
Next verify v1–v3 handling before any host cutover. The maintainer also
authorized at most 30 configured-model requests with synthetic data only.

## Migration checkpoint

Page operations landed locally in 50416de72. The migration candidate passed
85 locked memory tests, including WAL byte preservation, and all-target
memory Clippy. Next integrate the permission-bound host path. No personal
database was opened for migration.
