# SEARCH-001-M2-H Offline WASM bridge

Status: In Progress

[Parent](SEARCH-001-M-provider-plugins.md) · [I446](../../iterations/I446-search-wasm-bridge.md) · [#1392](https://github.com/wjhuang88/talos/issues/1392)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | SEARCH-001-M2-H private offline Search adapter and WASM invocation tests |
| Claimed At | 2026-12-31 |
| Source Issue | #1392 |
| Governance Claim PR | #1637 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | On 2026-12-31 the maintainer authorized the design, claim proposal and independent review. Governance merge and implementation require separate authorization. |
| Implementation PR | Not started |
| Last Updated | 2026-12-31 |
| Handoff / Release Condition | Record bounded offline results and remaining gaps, or document the blocker and release the claim. Keep live delegation NO-GO. |

Activation requires merge of [#1637](https://github.com/wjhuang88/talos/pull/1637). No implementation before activation and authorization.

## Acceptance

- Connect the existing I441 private adapter to actual I416 test invocations. Prove that denied, revoked, cancelled, expired and over-budget requests create no instance and make no guest call. Include a valid fresh-instance control.
- Separate execution failures from invalid replies. Exercise bounded copies, correlation, forbidden operations, fuel, memory, deadline, in-flight cancellation, trap cleanup and sibling isolation. Reject late success and never refund a consumed ID or reservation.
- Keep I414, I416, I423 and I441 controls. Report actual executed counts and unsupported cases. No production wiring, new dependency, manifest, public ABI, CI edit, syscall audit, credentials, provider request, network or M3. M2, #1392 and #624 stay open.

## Required reads

[Design](../../proposals/search-offline-wasm-bridge.md), [ADR-157](../../decisions/157-search-provider-boundary.md), [I416 observations](../../reference/SEARCH-001-M2-B-OFFLINE.md), [I441 evidence](../../reference/SEARCH-001-M2-G-OFFLINE.md), [WASM tests](../../../crates/talos-plugin/src/wasm/search_offline.rs) and [adapter](../../../tests/fixtures/search-contract/adapter/mod.rs).
