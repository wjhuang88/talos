# SEARCH-001-M1 Evaluate Search provider plugins offline

Architecture spike under [SEARCH-001-M](SEARCH-001-M-provider-plugins.md) / [#1392](https://github.com/wjhuang88/talos/issues/1392) in [I405](../../iterations/I405-search-plugin-design.md).

Status: In Progress

Claim and activation take effect together only when the finalized governance PR reaches main.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | SEARCH-001-M1 review the offline Search provider contract and migration options |
| Claimed At | 2026-12-21 |
| Source Issue | #1392 |
| Governance Claim PR | #1446 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [Maintainer decision for #1446](https://github.com/wjhuang88/talos/pull/1446) pending. The sole maintainer has no second merge approver. Require explicit concurrent activation and exact-head authorization separately from independent technical, API and security review. Recheck CI, feedback and ownership before merge. |
| Implementation PR | Not started |
| Last Updated | 2026-12-22 |
| Handoff / Release Condition | Record the reviewed proposal or a reason to stop. Keep runtime and provider admission unchanged. Assign further work separately. |

## Required Reads

Follow the [parent reading list](SEARCH-001-M-provider-plugins.md#required-reads), including the existing provider owners and ADRs. Review [redirect confirmation](TOOL-031-redirect-confirmation.md), the current [shared delivery work](PLUGIN-002-official-bundle-delivery.md), and the [receiving register](https://github.com/wjhuang88/talos-plugins/blob/5cb96f91d93e603fd84ef476d44d6262049ab121/docs/migration.md). Recheck claims, open PRs and both default branches before drafting.

## Scope and acceptance

Deliver one reviewable proposal in docs/proposals with a decision on whether to proceed to a separate ADR. Identify decisions that need amendment. Leave all existing decisions in force.

1. Trace web_search through SearchRouter, SearchBackend, prepared invocation and transport to the actual send. Map host responsibilities, shared Bundle and Test Kit capabilities and provider-owned logic to pinned sources. Identify missing capabilities and the published contract pins a standalone guest would need. Compare a versioned boundary with keeping the existing adapters. Sketch the minimum handshake, request, result, error and cancellation messages in prose. Specify supported host and guest version pairs, negotiation, rejection before dispatch, upgrade order and rollback to a compatible pair. Do not expose a Rust trait as a wire contract.
2. Walk through a permitted request and rejected cases for incompatible or missing guests, revoked approval, redirect, retry, changed peer, cancellation and exhausted shared budget. For each case specify who checks what, when and the expected send count. Explain how to prevent direct guest egress. If confinement or destination binding cannot be established, record that gap and keep delegation offline.
3. For DDG, Bing, Tavily, SearXNG, Exa and Parallel list current selection, configuration, cost, errors, fallback, parity evidence needed, cutover and rollback. Treat Wikipedia OpenSearch as the host-owned Auto fallback. Compare before, after and rollback traces for compatibility chain exhaustion, success and other errors. Require the same trigger, destination approval and remaining shared budget, including zero sends on denial or budget exhaustion. Preserve [#848](https://github.com/wjhuang88/talos/issues/848). Treat YaCy and InfoMesh as unqualified research leads. Distinguish static checks from installed-host evidence and require separate receiving ownership before extraction.
4. Record independent technical, API and security findings, unresolved questions and a go or stop recommendation for each next step. A documented stop is an acceptable outcome.

## Exclusions

No runtime, wire schema, release, dependency, provider trial, guest build, supplier contact, peer discovery or network traffic for the spike. Keep #624 and #1189 independent. No implementation assignment for M2 through M6.
