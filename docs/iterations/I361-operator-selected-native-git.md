# I361: Operator-selected native Git trust contract

Status: Active (effective only upon claim PR merge).

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | ChatGPT / Codex |
| Work Slice | HOST-TRUST-002 / #1241 documentary threat-model and proposed ADR |
| Claimed At | 2026-12-09 |
| Source Issue | #1241 |
| Governance Claim PR | #1245 |
| Authorization Mode | Independent review |
| Authorization Evidence | [Maintainer research intake](https://github.com/wjhuang88/talos/issues/919#issuecomment-7518699789) |
| Implementation PR | Pending effective claim |
| Last Updated | 2026-12-09 |
| Handoff / Release Condition | Independent security review records viability or infeasibility and residuals for #919. |

Story: HOST-TRUST-002 / #1241 — In Progress upon claim merge.

## Selection and dispositions

I324 retains sole ownership of #919 production compatibility and its decision blocker. I350 / #1154 is complete and supplies the alternatives analysis. Retain I334 host composition, I339 search, I340 provider and I359/I360 desktop qualifications with their owners. Retain I302/I318 review, I249 deferred planning and I329 rights gate. The open PR inventory covers runtime, desktop, search and provider work. None claims the operator-selected trust study. Recheck overlap and iteration allocation before merge.

## Research plan and acceptance

Study the operator-selected native-program trust contract proposed in #919 (https://github.com/wjhuang88/talos/issues/919#issuecomment-7518699789), using completed #1154/I350 as the baseline. Route A remains operative and #919 remains open.

Deliver an attacker/asset/assumption matrix, ordinary Windows Scoop feasibility assessment, separate Linux/macOS assessment, Git-specific versus reusable contract comparison, proposed ADR delta, rejection semantics and independent security review. Compare installation-controller and concurrent same-user mutation assumptions. Retain repository, cwd, model, config and environment as adversarial. Record infeasible if the necessary separation cannot be demonstrated.

Review must cover selected writer and dependencies, exact source or absence through use, effect authorization, stale/cancel/replay, historical 17 MiB checkout and commit acceptance criteria and newer-Git differential. Scope is documentary research. Runtime changes, policy adoption, support expansion and native reruns require separate decisions.

The evidence matrix must name the enforcer, principal, asset, validity interval and counterevidence for each proposed guarantee. Trace repository-controlled inputs from discovery to actual write. Distinguish independent-probe observations from product evidence. Record ordinary Scoop infeasibility if the separation depends on a principal that can also influence the repository-controlled loader namespace. Compare portability per platform. Document migration and failure behavior for existing callers.

## Publication

Both governance validators, exact-head CI, independent review and merge-time CAS precede activation. Start the documentary research branch from the effective claim merge or a later main. Record completion and the review disposition separately.

## Execution record

2026-12-10: [Research PR #1248](https://github.com/wjhuang88/talos/pull/1248) submits the ordinary Scoop feasibility assessment for independent security review. Product acceptance remains with #919.
