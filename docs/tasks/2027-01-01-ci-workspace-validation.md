# CI-001 workspace validation

Status: In Progress / Claimed

This task owns only [W1–W6](../backlog/active/CI-001-ci-reliability-follow-up.md#workspace-validation-work-items)
under [#1543](https://github.com/wjhuang88/talos/issues/1543). The umbrella stays open.
The proposed assignment and activation take effect only on main.

## Selection and limits

At `02948dafdc4b`, 442 numbered iteration files leave I164 and I404 paused,
I249 deferred as planned, I277, I302 and I318 in Review, and I324
decision-blocked. Leave I363, I446, I447 and I450 with their owners.
PRs #1652, #1654 and #1655 do not edit the workspace workflow. Keep the
closed #1528 and TEST-005-G records intact. This infrastructure task
activates no product iteration.

The maintainer authorized the full W1–W6 cycle on 2027-01-01 (Shanghai).
Use Standard mode, no deferred tracker. Work in isolated checkouts.
Use the existing public repository runners within the available allowance.
No paid resources, rule changes, releases, deployments, destructive operations
or plugin changes. Keep Desktop scheduling, Action pinning, general script
extraction and other #1543 work separate. Do not alter product behavior.

## Checkpoints

Use the linked work items for dependencies, thresholds and acceptance. Freeze
W1 measurements and review the W2 coverage map before migrating regressions
in W3. Preserve isolation when the evidence is incomplete. Measure W4 trials
against comparable inputs. W5 protects future additions and is required for
W6. Keep the workflow, scripts, operator testing guide, closeout SOP and
fixtures in sync. No end-user interface changes.

1. Establish this claim on main. Check the Issue and conflicts again before
   each merge. Record responsibility here before updating the backlog, Board,
   Issue matrix and #1543.
2. Start the implementation branch from that merge or later. Record each
   checkpoint here, including commands, results, failures and next check.
   Validate locally with the pinned locked preflight and focused fixtures.
   Push stable candidates only. Require both governance checks, independent
   Agent review, exact-head CI and a separate maintainer merge decision under
   the shared account. Never represent a shared identity as human approval.
3. Check the merged tree, first five eligible full runs per platform and
   the approved comparison cohorts. Do not generate unrelated commits or
   treat retries as independent samples. Keep incomplete samples in Review
   with run IDs and resume instructions. Record existing evidence commits
   before closing this task. Synchronize #1543 without closing it.

Retain failed samples. Diagnose before retrying. If coverage regresses,
restore the original command through a reviewed change. Record unachieved
budgets and insufficient native observations here with the responsible actor,
next check and recovery command. No pass by timeout or missing data.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | CI-001 W1–W6 · Talos workspace validation cost, acceptance coverage and lifecycle |
| Claimed At | 2027-01-01 |
| Source Issue | #1543 |
| Governance Claim PR | #1656 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Sole maintainer authorized #1543 W1–W6 PRs and merges after independent Agent review and passing exact-head checks. Only the shared maintainer identity is available. |
| Implementation PR | Not started |
| Last Updated | 2027-01-01 |
| Handoff / Release Condition | Verify W1–W6 or document remaining measurements and the exact resume gate. |
