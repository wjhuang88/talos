# SEARCH-001-M2-A Offline Search parser contract

Status: Complete

Infrastructure Story under [SEARCH-001-M](SEARCH-001-M-provider-plugins.md) / [#1392](https://github.com/wjhuang88/talos/issues/1392) · [I414](../../iterations/I414-search-offline-contract.md)

Completion Commit: b2d32c2f91670e846bf674210d7534d61d061499

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | SEARCH-001-M2-A verify the private parser contract with shared offline host and Test Kit vectors |
| Claimed At | 2026-12-24 |
| Source Issue | #1392 |
| Governance Claim PR | #1495 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Sole maintainer, no second merge approver. The maintainer authorized [#1495](https://github.com/wjhuang88/talos/pull/1495), document corrections and parallel activation with I324, I340, I363 and I413 while active, conditional on independent technical, security and API review, exact-head CI and final ownership and head checks. The maintainer separately authorized [#1499](https://github.com/wjhuang88/talos/pull/1499) and review corrections within the offline scope. |
| Implementation PR | #1499 |
| Last Updated | 2026-12-24 |
| Handoff / Release Condition | Record shared case results for both consumers, limitations and review evidence. Leave runtime integration, carrier qualification and receiving work unassigned. |

Claim and activation take effect together only when the finalized governance record reaches main.

## Outcome

A host maintainer and a Test Kit maintainer can replay the same synthetic cases and identify a disagreement before admitting any Search plugin. This first part of M2 covers private contract tests only. [M1](SEARCH-001-M1-search-plugin-design.md) completed the design review. [ADR-157](../../decisions/157-search-provider-boundary.md) limits the exercise to synthetic responses. The ordinary router, explicit BingDual and installed Kit commands remain unchanged.

## Acceptance

1. Specify a private versioned request and one terminal reply with bounded data, correlation and typed errors. Document field encoding, required fields, integer bounds, compatibility and rejection. Exercise both host and Test Kit test targets against one checked-in vector corpus with stable case IDs, independent expected outcomes and the same case inventory. A missing case, duplicate ID, malformed vector or consumer disagreement must fail validation. Do not publish an ABI.
2. Test unique selection and negotiation, highest compatible minor with required features, incompatible major, empty overlap, missing features, conflicting identity, digest mismatch, missing and disabled providers. Reject before parser invocation with distinct safe diagnostics. Installation or discovery supplies no grant.
3. Use a deterministic in-process test double and synthetic DDG fixtures only. Cover admitted rows, empty results, malformed or oversized data, unsafe URLs, attempted extra operations, mismatched correlation, replay, duplicate terminal replies and output after cancellation. Map outcomes to existing host admission and error semantics where applicable. No fetching returned URLs or logging raw payloads.
4. Distinguish a local fixture parse from a simulated production invocation. For the latter, absent or revoked authority before admission means zero parser dispatch and zero outbound attempts. Include a permitted positive control, post-dispatch revocation, cancellation before and during execution, deadline expiry and exhausted allowances. Verify discarded late output and no further work using deterministic barriers or a controlled clock. Keep counters separate for parser calls, reserved units and attempted external operations. Every fixture has zero real network, DNS, credential, discovery and paid activity.
5. Verify host-enforced input, output, row, string and step limits at the boundary and one over. No real credentials, live bodies, dynamic endpoints or ambient proxy use. Record what the fake cannot establish, including guest confinement, interruption of hostile code, memory and fuel enforcement, actual egress and revocation between proxy sends. Keep those gates closed.

## Required Reads

Read the [parent references](SEARCH-001-M-provider-plugins.md#required-reads), [decision](../../decisions/157-search-provider-boundary.md), [paper traces](../../proposals/search-provider-boundary.md), [host](../../../crates/talos-tools/src/search_backend/production.rs), [Kit](../../../crates/talos-plugin-testkit/src/main.rs), [guest boundary](../../../crates/talos-plugin/src/wasm.rs) and [claim procedure](../../sop/AGENT-COLLABORATION.md). Recheck both repositories and pending work before implementation.

## Limits and recovery

No product feature, production registration, public protocol, CLI flag, real guest or WASM execution, dependency expansion, provider migration, package release or receiving assignment. No changes to #848, #1189 or #199. If a case would require broader authority, stop and report the gap. Revert the isolated test work through review. Completion of M2-A cannot close M2 or grant M3 admission.


## Candidate review on 2026-12-24

[Claim #1495](https://github.com/wjhuang88/talos/pull/1495) merged at cf1dc6db. The [replay guide](../../reference/SEARCH-001-M2-A-OFFLINE.md) describes the 39-case corpus, the independent expected outcomes and the two package test targets. Local standalone Rust tests passed four tests per binary, including drift controls and malformed terminal frames. Require locked package checks, independent technical, security and API review and exact-head CI before acceptance. No real guest or network operation is exercised. Keep M2 open after this slice.

## Acceptance and handoff

[Implementation #1499](https://github.com/wjhuang88/talos/pull/1499) merged at b2d32c2f after [independent technical, API and security review](https://github.com/wjhuang88/talos/pull/1499#pullrequestreview-6492557214) of 975a4b6c821c8f79c37adde9573f3d276c875e87. The merged tree matched the verified candidate. Both consumers reject trailing bytes on tag 2 and concatenated frames.

The locked offline package runs for talos-tools and talos-plugin-testkit passed 89 tests with none ignored. Each target passed four focused tests including drift controls and replayed the same 39 synthetic cases against independent expected outcomes. Formatting, targeted strict Clippy and both governance validators passed. See the replay guide above and [issue evidence](https://github.com/wjhuang88/talos/issues/1392#issuecomment-8025864736).

[Windows Desktop timed out](https://github.com/wjhuang88/talos/actions/runs/51532926059/attempts/1) waiting for a result after allow_once. The [same-head retry](https://github.com/wjhuang88/talos/actions/runs/51532926059/attempts/2) passed without assertion changes. The timeout cause remains unconfirmed. [Standalone Kit](https://github.com/wjhuang88/talos/actions/runs/51532926026) passed all five targets.

Only M2-A and I414 close when this record merges. M2 and #1392 remain open. Synthetic replay cannot demonstrate guest confinement or interruption, live egress control, revocation between proxy sends or withdrawal of installed plugins. No runtime wiring, receiving repository assignment, network operation or M3 admission follows from this result.
