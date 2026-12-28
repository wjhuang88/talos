# I423 Offline Search dispatch authorization

> Document status: Complete
> Published plan date: 2026-12-27
> Planned objective: Verify host decisions at simulated Search send boundaries.
> Baseline rule: Preserve this objective. Different work requires a new iteration.
> MVP deliverable: A deterministic offline host test and sanitized expected event matrix.

[SEARCH-001-M2-D](../backlog/active/SEARCH-001-M2-D-offline-dispatch.md) · [#1392](https://github.com/wjhuang88/talos/issues/1392)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | SEARCH-001-M2-D offline host dispatch authorization and invocation-wide budgets |
| Claimed At | 2026-12-27 |
| Source Issue | #1392 |
| Governance Claim PR | #1538 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The maintainer authorized this governance-only claim and activation PR on 2026-12-27. Separate merge decision, independent review, exact-head CI and final ownership checks remain required. |
| Implementation PR | #1545 |
| Last Updated | 2026-12-28 |
| Handoff / Release Condition | Record reproducible offline results and evidence limits, or document the blocker and successor scope. Keep live delegation NO-GO. |

Ownership and activation take effect only on merge of [#1538](https://github.com/wjhuang88/talos/pull/1538) to main. No implementation before merge.

## Selection and dependencies

At talos 7b39d5ea, retain I164 and I404 pauses, I249 deferral, I277/I302/I318 review and I324 decision block. I340 closed in #1530. Leave I363 with its actor. I420 and I421 are complete. Preserve the I422 prompt claim merged in #1537 and the I424 Vertex ADC claim merged in #1540. No competing Search PR was identified. Reconcile shared indexes before merge. The independent talos-plugins main at aecd5e81 had no open PR and receives no assignment.

## Execution after activation

1. Review I414 and I416, map the [acceptance cases](../backlog/active/SEARCH-001-M2-D-offline-dispatch.md#acceptance) to the existing host contract and identify where simulated events diverge from reqwest. Stop if production changes would be required.
2. Add a test-only host harness under crates/talos-tools/tests with fixed synthetic inputs and a deterministic clock. Exercise denial, revocation, cancellation, routing and budget exhaustion. Keep the existing I414 vectors intact.
3. Run the new integration target with cargo test --locked --offline -p talos-tools and replay the I414 host and Kit checks. Document results and gaps in a maintainer reference. Require independent technical, API and security review, applicable CI and final CAS.

No CI edits, general syscall auditing, public API, new dependency, production wiring, Auto change, live egress, provider migration or M3. No user-facing behavior or user guide change. Remove only the new test and its reference through review to roll back. A model pass cannot establish runtime isolation or actual proxy revocation. M2, #1392 and #624 remain open.

## Offline candidate on 2026-12-28

Claim #1538 merged at 851dceff. [Implementation #1545](https://github.com/wjhuang88/talos/pull/1545) adds the [offline replay matrix](../reference/SEARCH-001-M2-D-OFFLINE.md). Focused Rust 1.99 offline Cargo harness with a temporary local manifest passed I423 13/13, I414 host 4/4 and Kit 4/4 plus strict Clippy. Independent review confirmed credential control, injected destination and cross-request reply replay coverage after corrections. The final decision is recorded below. No production or real transport claim. Live delegation stays NO-GO.

## Offline acceptance on 2026-12-28

Completion Commit: `04f34919c27b5084e5f3a492960210df3c1d1155`

The maintainer authorized #1545 after independent technical, API and security review of `94cab923dd3039faad39ee49d6f9ab8267fc4184`. [CI #6329](https://github.com/wjhuang88/talos/actions/runs/52198205984) passed after a same-head [Windows retry](https://github.com/wjhuang88/talos/actions/runs/52198205984/job/161429837058). The initial session history timeout did not recur. Its cause remains unknown. Windows passed all 13 I423 tests and both four-test I414 targets.

Only I423 / M2-D closes. Synthetic dispatch cannot prove real proxy revocation or runtime isolation. M2, #1392 and #624 remain open. Live delegation stays NO-GO. No M3 activation or Auto change.
