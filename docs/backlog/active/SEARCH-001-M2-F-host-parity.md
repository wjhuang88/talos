# SEARCH-001-M2-F Offline Search host parity

Status: In Progress

[Parent](SEARCH-001-M-provider-plugins.md) · [I435](../../iterations/I435-search-host-parity.md) · [#1392](https://github.com/wjhuang88/talos/issues/1392)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | SEARCH-001-M2-F offline prepared router and guarded BingDual conformance tests |
| Claimed At | 2026-12-29 |
| Source Issue | #1392 |
| Governance Claim PR | #1587 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | On 2026-12-29 the maintainer authorized independent review, governance merge and offline development after CI and branch checks. Implementation merge requires separate approval. |
| Implementation PR | Not started |
| Last Updated | 2026-12-29 |
| Handoff / Release Condition | Record reproducible offline results and evidence limits, or document the blocker and successor scope. Keep live delegation NO-GO. |

Activation requires merge of [#1587](https://github.com/wjhuang88/talos/pull/1587). No implementation before merge.

## Acceptance

- Map the 39 I414 vectors to applicable built-in behaviors or explicit gaps. Do not equate simulated parser negotiation with installed-host support.
- Exercise both the prepared router and guarded BingDual through existing host code with synthetic inputs. Verify denied and revoked authority, exhausted budgets and error propagation. Check observable dispatch counts and absence of unauthorized fallback. Include an authorized control that terminates at an injected offline boundary.
- Use only test code and offline fixtures. If a case needs a production seam, stop that case and report the gap. No real DNS, sockets, provider requests, credentials, public API, dependencies, CI edits, syscall auditing, Auto changes or M3.
- Record commands and evidence by route. Keep M2, #1392 and #624 open. No proof of runtime confinement or revocation inside CONNECT. Live delegation remains NO-GO.

## Required reads

[ADR-157](../../decisions/157-search-provider-boundary.md), [I428](../../iterations/I428-search-proxy-budget.md), [router](../../../crates/talos-tools/src/search_backend/router.rs), [production selection](../../../crates/talos-tools/src/search_backend/production.rs) and [vectors](../../../tests/fixtures/search-contract/cases.txt).
