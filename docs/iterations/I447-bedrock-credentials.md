# I447 Bedrock credential resolution and final signing

> Document status: Active
> Published plan date: 2026-12-31
> Baseline: f041f86ade256ebad05c44f2f65ccb1567d47d33
> Planned objective: Bind approved Bedrock credentials to the exact request admitted for dispatch.
> MVP deliverable: A synthetic ConverseStream request survives credential rotation and sends nothing to a substituted endpoint.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PROVIDER-003-E / #1638, Bedrock credential sources, expiry and final SigV4 admission |
| Claimed At | 2026-12-31 |
| Source Issue | #1638 |
| Governance Claim PR | PR_REF |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Maintainer authorized issue intake and preparation of this proposal on 2026-12-31. Parallel activation and merge require a separate decision on PR_REF. |
| Implementation PR | Not started |
| Last Updated | 2026-12-31 |
| Handoff / Release Condition | Activate only on PR_REF merge. Close after verified delivery and reconciliation or record an explicit blocker and handoff. |

This proposal takes effect only when PR_REF merges into main. No implementation branch before activation.

## Selection and dependencies

Select only [PROVIDER-003-E](../backlog/active/PROVIDER-003-E-bedrock-credentials.md) under #132. Use its E01–E07 matrix and decision gate. A/B/C are complete. Preserve #1009 and F / I424. The parent stays open.

Checked 437 numbered iteration files and the index at f041f86a. Preserve paused I164 and I404, deferred I249, I277/I302/I318 in Review and the I324 decision block. Leave I363 (#1636), I445 and proposed I446 (#1637) with their owners. No overlapping Bedrock selection found. Recheck shared indexes, active claims and branch heads before merge. Parallel activation needs explicit approval.

## Ordered delivery

1. After activation, inventory source and signing boundaries. Reproduce the existing environment and signing fixtures. Resolve the owner decision gate before implementation.
2. Establish negative controls for fallback, stale publication and destination substitution. Integrate B lifecycle and C admission without changing unrelated hosts or global retry policy.
3. Verify E01–E07, document configuration and migration, collect independent review and exact-head CI. Keep incomplete coverage in Review. Roll back the integration as a unit without enabling fallback.

## Planned validation

Use synthetic offline fixtures only. Run cargo fmt --all -- --check, cargo test --locked -p talos-provider, cargo clippy --locked -p talos-provider --tests -- -D warnings, targeted host tests and workspace CI. Run both governance validators and remote Issue reconciliation.

## Execution record

2026-12-31 — Intake and proposed activation only. No runtime changes or implementation acceptance.
