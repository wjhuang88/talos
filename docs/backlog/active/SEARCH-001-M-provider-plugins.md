# SEARCH-001-M Search provider plugin migration

Status: Intake / Unclaimed

Source: [#1392](https://github.com/wjhuang88/talos/issues/1392)

Type: Architecture Epic

Parent Epic: [SEARCH-001 / #624](SEARCH-001-zero-config-global-search.md)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Unclaimed |
| Responsible Actor | Not assigned |
| Executing Agent | Not assigned |
| Work Slice | SEARCH-001-M track Search provider migration across Talos and talos-plugins |
| Claimed At | Not applicable |
| Source Issue | #1392 |
| Governance Claim PR | Not applicable |
| Authorization Mode | Not applicable |
| Authorization Evidence | Not applicable |
| Implementation PR | Not started |
| Last Updated | 2026-12-17 |
| Handoff / Release Condition | Assign each child separately. Retain compatibility until installed-host acceptance and rollback pass. |

## Outcome and ownership

An operator can select a compatible provider delivered through [PLUGIN-002 / #1189](PLUGIN-002-official-bundle-delivery.md). Preserve the current `web_search` behavior, explicit options, costs, error reporting and fallback policy. Missing, disabled or incompatible providers must be diagnosable. Never silently enable an unapproved network or paid route. This intake selects no iteration or provider.

Talos retains `SearchBackend`, `SearchRouter`, selection, permission and invocation authority, response limits, diagnostics, global budgets, deadlines, cancellation and host conformance. Reuse the common Bundle, Test Kit and execution path. The [plugin repository](https://github.com/wjhuang88/talos-plugins) would own implementation protocols, parsing, discovery, provider tests and independent delivery. A receiving claim and published compatibility pins are still required. Rust traits supply no cross-process ABI.

[SEARCH-001-M1](SEARCH-001-M1-search-plugin-design.md) / [I405](../../iterations/I405-search-plugin-design.md) completed the [offline proposal](https://github.com/wjhuang88/talos/pull/1475) at [a1ddb0e4](https://github.com/wjhuang88/talos/commit/a1ddb0e4b35adb9b92edf5702cf2ab325ae88d9d). [#1392](https://github.com/wjhuang88/talos/issues/1392) remains open. No live delegation. The parent remains unclaimed.

[ADR-157](../../decisions/157-search-provider-boundary.md) defines the offline parser boundary on merge of [#1489](https://github.com/wjhuang88/talos/pull/1489). [M2-A](SEARCH-001-M2-A-offline-contract.md) / [I414](../../iterations/I414-search-offline-contract.md) completed offline contract tests in [#1499](https://github.com/wjhuang88/talos/pull/1499). [M2-B](SEARCH-001-M2-B-offline-wasm.md) / [I416](../../iterations/I416-search-offline-wasm.md) completed synthetic WASM isolation evaluation in [#1503](https://github.com/wjhuang88/talos/pull/1503) with NO-GO for live delegation because independent external-effect observation was unavailable. [M2-C](SEARCH-001-M2-C-offline-observation.md) / [I417](../../iterations/I417-search-offline-observation.md) is Cancelled / Closed by scope reduction. Independent observation remains inconclusive. Live delegation remains NO-GO. Other M2 work remains unassigned. No receiving assignment or live delegation is authorized.

[M2-H](SEARCH-001-M2-H-wasm-bridge.md) / [I446](../../iterations/I446-search-wasm-bridge.md) is Complete / Closed for the offline WASM bridge in [#1642](https://github.com/wjhuang88/talos/pull/1642). M2 remains open. Live delegation stays NO-GO.

[M2-I](SEARCH-001-M2-I-offline-matrix.md) / [I451](../../iterations/I451-search-matrix.md) is Active / Claimed on merge of [#1662](https://github.com/wjhuang88/talos/pull/1662) for offline conformance only. Live delegation stays NO-GO.

[M2-G](SEARCH-001-M2-G-parser-adapter.md) / [I441](../../iterations/I441-search-parser-adapter.md) is Complete / Closed for offline parser conformance in [#1625](https://github.com/wjhuang88/talos/pull/1625). M2 remains open. Live delegation stays NO-GO.

[M2-F](SEARCH-001-M2-F-host-parity.md) / [I435](../../iterations/I435-search-host-parity.md) is Complete / Closed for offline host checks in [#1588](https://github.com/wjhuang88/talos/pull/1588). M2 remains open. Live delegation stays NO-GO.

[M2-E](SEARCH-001-M2-E-proxy-budget.md) / [I428](../../iterations/I428-search-proxy-budget.md) is Complete / Closed for offline proxy budget parity in [#1573](https://github.com/wjhuang88/talos/pull/1573). M2 remains open. Live delegation stays NO-GO.

[M2-D](SEARCH-001-M2-D-offline-dispatch.md) / [I423](../../iterations/I423-search-offline-dispatch.md) is Complete / Closed for offline dispatch in [#1545](https://github.com/wjhuang88/talos/pull/1545). M2 and #1392 stay open. Live delegation stays NO-GO.

## Proposed sequence

| Candidate | Depends on | Evidence before proceeding |
|---|---|---|
| SEARCH-001-M1 design (complete in #1475) | Current claims, contracts and implementation inventory | Review the versioned domain contract, authority model, ownership, migration and rollback matrix in a separate proposal. Keep the spike offline. |
| SEARCH-001-M2 host contract | M1 and accepted decisions | Shared synthetic vectors verify negotiation, conflicts, cancellation, revocation, budget limits and zero dispatch without permission. |
| SEARCH-001-M3 provider trial | M1 and separate research clearance | Isolated protocol or private fixtures only. Preserve independent builds and avoid unpublished cross-repository dependencies. Real delegation also requires M2 and a reviewed carrier. |
| SEARCH-001-M4 installed delivery | M2, M3 and the corresponding #1189 capabilities | Pin released inputs and verify clean installation, new-session selection, refusal, exit, upgrade, rollback and withdrawal in the actual host. |
| SEARCH-001-M5 compatibility migration | M4 | Inventory current providers, preserve existing admission and behavior, prove equivalence and recovery before removing each replaced source and dependency. |
| SEARCH-001-M6 acceptance | M5 | Link both repositories' commits, reviews, CI, digests, support matrix, documentation and installed-host receipts. |

The host must enforce authorization at actual egress, including redirects, retries and dynamic peers. Discovery grants no network authority. Budget and cancellation span the invocation. If that boundary cannot be enforced, keep delegation offline. No public peer activity, provider outreach, indexing, search requests, paid fallback or change to existing vendor decisions is authorized here. Preserve separate rights, output-use and regional checks under #624. This work does not close #1189.

## Required Reads

Read [the source scope](https://github.com/wjhuang88/talos/issues/1392), the [parent](SEARCH-001-zero-config-global-search.md) and its A/B/C/H/K/L owners, [plugin runtime](../../decisions/027-plugin-runtime-boundary.md), [provider boundary](../../decisions/072-capability-provider-bundle-boundary.md), [manifest](../../decisions/073-bundle-manifest-migration-contract.md), [routing](../../decisions/085-talos-owned-search-routing-boundary.md), [endpoint authority](../../decisions/090-invocation-bound-search-endpoint-authority.md), [NET-001](https://github.com/wjhuang88/talos/issues/199), [Computer](https://github.com/wjhuang88/talos/issues/1192) and [receiving procedures](https://github.com/wjhuang88/talos-plugins/blob/main/docs/procedures.md). Recheck both main branches, effective claims, active PRs, current transport, Test Kit and host before proposing M1.
