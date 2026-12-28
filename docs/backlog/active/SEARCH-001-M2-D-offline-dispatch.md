# SEARCH-001-M2-D Offline host dispatch authorization

Status: Complete

[Parent](SEARCH-001-M-provider-plugins.md) · [#1392](https://github.com/wjhuang88/talos/issues/1392) · [I423](../../iterations/I423-search-offline-dispatch.md)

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

## Outcome

Verify that only a host-approved operation reaches a fake transport. I414 counts parser calls. This slice separately counts simulated outbound attempts, including retries and redirects. Preserve the existing corpus and I416 evidence. I417 remains cancelled.

## Acceptance

1. Record ordered synthetic events for authorization, budget reservation and dispatch. Include an allowed positive control with exactly one dispatch. Missing, stale, revoked, cancelled or expired authority before the first attempt produces zero simulated resolution and send events.
2. Inject cancellation or revocation after planning and before dispatch. Recheck at each simulated boundary. After simulated proxy CONNECT, revocation must leave exactly one CONNECT and zero application sends. Document that the real client exposes no equivalent intermediate check.
3. A retry, redirect or synthetic peer change must obtain a fresh destination and method decision. Share the remaining attempt allowance and absolute deadline across all branches. With two allowed attempts, reject a third even after a route change. Never refund an attempted send. Reject an unapproved redirect before resolution.
4. Malformed or replayed output, a guest-suggested destination and a fabricated failure must not trigger an unauthorized fallback, paid route or credential lookup. Compare exact event order and counts against independently specified expected traces. Keep parser calls distinct from transport attempts.
5. Run locked offline host regressions and the unchanged I414 host and Kit consumers. Record negative controls, limitations and rollback. Fail on any unexpected simulated event. No real DNS, sockets, secrets, providers or peer discovery.

## Required reads

Read [ADR-157](../../decisions/157-search-provider-boundary.md), [I414](../../reference/SEARCH-001-M2-A-OFFLINE.md), [I416](../../reference/SEARCH-001-M2-B-OFFLINE.md), the [host transport](../../../crates/talos-tools/src/search_backend/transport.rs) and the [claim procedure](../../sop/AGENT-COLLABORATION.md). Recheck both repositories and active ownership before implementation.

## Offline candidate on 2026-12-28

Claim #1538 merged at 851dceff. [Implementation #1545](https://github.com/wjhuang88/talos/pull/1545) adds the [offline replay matrix](../../reference/SEARCH-001-M2-D-OFFLINE.md). Focused Rust 1.99 offline Cargo harness with a temporary local manifest passed I423 13/13, I414 host 4/4 and Kit 4/4 plus strict Clippy. Independent review confirmed credential control, injected destination and cross-request reply replay coverage after corrections. The final decision is recorded below. No production or real transport claim. Live delegation stays NO-GO.

## Offline acceptance on 2026-12-28

Completion Commit: `04f34919c27b5084e5f3a492960210df3c1d1155`

The maintainer authorized #1545 after independent technical, API and security review of `94cab923dd3039faad39ee49d6f9ab8267fc4184`. [CI #6329](https://github.com/wjhuang88/talos/actions/runs/52198205984) passed after a same-head [Windows retry](https://github.com/wjhuang88/talos/actions/runs/52198205984/job/161429837058). The initial session history timeout did not recur. Its cause remains unknown. Windows passed all 13 I423 tests and both four-test I414 targets.

Only I423 / M2-D closes. Synthetic dispatch cannot prove real proxy revocation or runtime isolation. M2, #1392 and #624 remain open. Live delegation stays NO-GO. No M3 activation or Auto change.
