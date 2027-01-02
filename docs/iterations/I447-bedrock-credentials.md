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
| Implementation PR | #1643 (design and tests), #1657 (environment signing admission) |
| Last Updated | 2027-01-02 |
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

## Environment signing admission (2027-01-01)

#1643 merged at `495629bde373990063716d296a55d2cd65dc9846` after CI #6571
attempt 2 and maintainer authorization. It delivered the design and tests.
The follow-up candidate passes the original absolute deadline through retries
and checks the signing window after image validation. Independent read-only
review found no blocker for this environment-only slice. The 60-second
credential margin remains a test model. Managed B leases, closed C admission,
trusted profile selection and file rotation remain open under #1638.

Local verification on the follow-up candidate passed 413/413 Provider library
tests with the lockfile and offline mode. The loopback test
`post_signing_rejections_never_send_or_schedule_backoff` exercised excessive
signature age, clock divergence and deadline equality. Each case returned a
terminal error before HTTP dispatch, with no scheduled backoff. Formatting,
diff checks and project governance passed. Claim validation reported two
existing SEARCH warnings. No native Windows or macOS result is claimed for
this runtime change. No AWS calls were made.

## Offline resolver checkpoint (2027-01-02)

#1657 merged at `e981c5a05fd19982a68d05e33505518f28097c3f`. The next
candidate exercises the resolver with a test-only fixed expiry policy and
synthetic bindings. Five controls cover the earlier expiry, slow acquisition,
policy isolation, late publication after A → B → A and rejection of tuples
outside host enrollment. No filesystem, managed transport or live AWS use.

The Provider library test harness was rebuilt directly with Rust 1.99 and
existing compiled dependencies selected by Cargo fingerprints. All 418 tests
passed. Non-test metadata compilation passed. This is local evidence only.
A clean locked Cargo build, independent review and native CI remain pending.
