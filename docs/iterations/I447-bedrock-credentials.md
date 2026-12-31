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
| Governance Claim PR | #1639 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Maintainer authorized issue intake and preparation of this proposal on 2026-12-31. The maintainer separately authorized parallel activation, governance merge and offline development. #1639 merged at 90e09f9c after CI #6551 and independent review. |
| Implementation PR | Not started |
| Last Updated | 2026-12-31 |
| Handoff / Release Condition | Activate only on #1639 merge. Close after verified delivery and reconciliation or record an explicit blocker and handoff. |

The #1639 merge activated I447. Runtime changes require design review. No implementation merge or live AWS calls authorized.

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

## Offline checkpoint (2026-12-31)

The approved governance merge at 90e09f9c started the offline phase.
The original Bedrock baseline passed 25 tests. Adding the synthetic
consecutive_signatures_use_only_the_supplied_session case brought that run
to 26 and the Provider library total to 406. It checks two temporary identities
and one static identity on fresh requests, not file rotation or resolver use.

After workspace recovery the design and signer case were reconstructed on
4f9bc9c5. The Provider sources were unchanged from 90e09f9c. Independent review
of the earlier draft identified signing-copy lifetime, replacement races and
signature timing as review points. The revised [proposal](../backlog/active/PROVIDER-003-E-bedrock-credentials.md#offline-design-proposal-2026-12-31)
records these and the outer retry boundary. Four standalone signing-window
tests passed. No production admission change, new credential source or live
AWS validation.

The final Bedrock filter passed 30/30 and the locked offline Provider library
suite passed 410/410. Reused the existing signed denial and redirect tests.
Formatting, diff and project governance checks passed. Claim validation
reported two unrelated SEARCH warnings. These checks validate fixtures and
the timing model only. Actual dispatch does not enforce the proposed limits.

The independent review of the reconstructed candidate identified a Windows
clock precision issue. The signing tests now use a one-millisecond step on
both sides of the proposed bounds. This change does not relax any limit.
