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
| Authorization Evidence | The sole maintainer has no second merge approver. The [#1446 decision](https://github.com/wjhuang88/talos/pull/1446) conditionally authorized concurrent I405 activation and single-maintainer merge for 7d509e32 only. Any changed head requires renewed authorization recorded there. Check independent technical, API and security review, CI, feedback and final ownership and head separately. |
| Implementation PR | Not started |
| Last Updated | 2026-12-22 |
| Handoff / Release Condition | Record the reviewed proposal or a reason to stop. Keep runtime and provider admission unchanged. Assign further work separately. |

## Required Reads

Follow the [parent reading list](SEARCH-001-M-provider-plugins.md#required-reads), including the existing provider owners and ADRs. Review [redirect confirmation](TOOL-031-redirect-confirmation.md), the current [shared delivery work](PLUGIN-002-official-bundle-delivery.md), and the [receiving register](https://github.com/wjhuang88/talos-plugins/blob/021ba1aa7484e1e8bf8fc57d961826c3e8bde054/docs/migration.md). Recheck claims, open PRs and both default branches before drafting.

## Scope and acceptance

Deliver one reviewable proposal in docs/proposals with a decision on whether to proceed to a separate ADR. Identify decisions that need amendment. Leave all existing decisions in force.

1. Trace both production web_search paths through preparation and transport to the actual send. The prepared router executes candidates directly in search_prepared. Explicit BingDual returns a guarded tool before router construction. Locate the legacy SearchBackend trait separately and verify which sends a proposed adapter would cover. Map host responsibilities, shared Bundle and Test Kit capabilities and provider-owned logic to pinned sources. Identify missing capabilities and the published contract pins a standalone guest would need. Compare a versioned boundary with keeping the existing adapters. Sketch the minimum handshake, request, result, error and cancellation messages in prose. Specify supported host and guest version pairs, negotiation, rejection before dispatch, upgrade order and rollback to a compatible pair. Do not expose a Rust trait as a wire contract.
2. Walk through a permitted request and rejected cases for missing, disabled or incompatible guests, revoked approval, redirect, retry, changed peer, cancellation and exhausted shared budget. If invocation-level Network permission was never granted, require zero guest dispatch and zero outbound sends, including discovery and fallback. Contrast revocation before dispatch with revocation after an authorized send. Block all subsequent sends. Trace a permitted retry, redirect and peer change separately. Check each destination at actual egress and show the remaining request budget decreasing with every send under the original absolute deadline. Discovery grants no authority. For missing, disabled and incompatible guests separately, show the caller diagnostic, zero dispatch to the unavailable guest and the shared budget before routing, at fallback entry if reached and after routing. Reconcile each debit with actual sends and resource usage. Show that fallback inherits the remaining allowance and deadline without a reset, including an exhausted-budget case. Preserve only an existing authorized fallback or fail explicitly with zero sends. For each case specify who checks what, when and the expected send count. Explain how to prevent direct guest egress. If confinement or destination binding cannot be established, record that gap and keep delegation offline.
3. For DDG, Bing, Tavily, SearXNG, Exa and Parallel list current selection, configuration, cost, errors, fallback, parity evidence needed, cutover and rollback. Wikipedia OpenSearch is the host fallback on DDG compatibility chain exhaustion for both Auto and explicit DDG. Auto never selects Tavily or SearXNG, even if credentials or endpoints are available. For each override, verify that only a valid explicit selection with `search.fallback_to_auto` enabled can reach the zero-key route after an eligible runtime failure. Test successful overrides, disabled fallback and missing or invalid configuration. Reject invalid configuration before dispatch without falling back to Auto. Check that Wikipedia cannot be selected directly. Compare before, after and rollback traces for compatibility chain exhaustion, success and other errors. Require the same trigger, destination approval and remaining shared budget, including zero sends on denial or budget exhaustion. Preserve [#848](https://github.com/wjhuang88/talos/issues/848). Treat YaCy and InfoMesh as unqualified research leads. Distinguish static checks from installed-host evidence and require separate receiving ownership before extraction.
4. Record independent technical, API and security findings, unresolved questions and a go or stop recommendation for each next step. A documented stop is an acceptable outcome.

## Exclusions

No runtime, wire schema, release, dependency, provider trial, guest build, supplier contact, peer discovery or network traffic for the spike. Keep #624 and #1189 independent. No implementation assignment for M2 through M6.
