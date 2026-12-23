# SEARCH-001-M1 Evaluate Search provider plugins offline

Architecture spike under [SEARCH-001-M](SEARCH-001-M-provider-plugins.md) / [#1392](https://github.com/wjhuang88/talos/issues/1392) in [I405](../../iterations/I405-search-plugin-design.md).

Status: Complete

Completion Commit: a1ddb0e4b35adb9b92edf5702cf2ab325ae88d9d

Claim and activation take effect together only when the finalized governance PR reaches main.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | SEARCH-001-M1 review the offline Search provider contract and migration options |
| Claimed At | 2026-12-21 |
| Source Issue | #1392 |
| Governance Claim PR | #1446 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The sole maintainer had no second merge approver. [#1446](https://github.com/wjhuang88/talos/pull/1446) authorized concurrent activation. [#1475](https://github.com/wjhuang88/talos/pull/1475) separately records the conditional merge decision for the proposal and review corrections. See acceptance below. |
| Implementation PR | #1475 |
| Last Updated | 2026-12-23 |
| Handoff / Release Condition | Record the reviewed proposal or a reason to stop. Keep runtime and provider admission unchanged. Assign further work separately. |

## Required Reads

Follow the [parent reading list](SEARCH-001-M-provider-plugins.md#required-reads), including the existing provider owners and ADRs. Review [redirect confirmation](TOOL-031-redirect-confirmation.md), the current [shared delivery work](PLUGIN-002-official-bundle-delivery.md), and the [receiving register](https://github.com/wjhuang88/talos-plugins/blob/021ba1aa7484e1e8bf8fc57d961826c3e8bde054/docs/migration.md). Recheck claims, open PRs and both default branches before drafting.

## Scope and acceptance

Deliver one reviewable proposal in docs/proposals with a decision on whether to proceed to a separate ADR. Identify decisions that need amendment. Leave all existing decisions in force.

1. Trace both production web_search paths through preparation and transport to the actual send. The prepared router executes candidates directly in search_prepared. Explicit BingDual returns a guarded tool before router construction. Locate the legacy SearchBackend trait separately and verify which sends a proposed adapter would cover. Map host responsibilities, shared Bundle and Test Kit capabilities and provider-owned logic to pinned sources. Identify missing capabilities and the published contract pins a standalone guest would need. Compare a versioned boundary with keeping the existing adapters. Sketch the minimum handshake, request, result, error and cancellation messages in prose. Specify supported host and guest version pairs, negotiation, rejection before dispatch, upgrade order and rollback to a compatible pair. Do not expose a Rust trait as a wire contract.
2. Compare current transport behavior with the proposed authority model. For each offline trace identify the check, its owner and timing, the destination, guest dispatches, expected outbound sends and the remaining invocation budget and deadline.

   - Record request units reserved separately from actual sends. The current transport reserves before DNS, including both CONNECT and application units up front for proxied HTTPS. Include DNS failure and rejection after reservation with no application send. Do not infer sends from budget deltas.
   - Trace a permitted request, retry, redirect and peer change separately, then denial, cancellation, deadline expiry and exhaustion. Require the same shared limits and original absolute deadline across attempts. Discovery grants no authority. Without initial invocation-level Network permission require zero guest dispatch and zero outbound sends, including discovery and fallback.
   - Contrast revocation before dispatch, during a proxied hop and between hops. Today's final check precedes client execution and cannot intervene between internal CONNECT and application steps. For proposed per-send checks at actual egress, explain how to prevent direct guest egress and stop further unauthorized sends. Identify any unenforceable gap. Keep delegation offline unless confinement, destination binding and revocation are demonstrated.
   - For missing, disabled and incompatible guests separately, show the diagnostic, zero dispatch to that guest and shared budget before routing, at fallback entry if reached and after routing. Preserve only an existing authorized fallback with the remaining allowance and deadline. Otherwise fail explicitly with zero sends. Include exhausted allowance.
3. For DDG, Bing, Tavily, SearXNG, Exa and Parallel list current selection, configuration, cost, errors, fallback, parity evidence needed, cutover and rollback. Wikipedia OpenSearch is the host fallback on DDG compatibility chain exhaustion for both Auto and explicit DDG. Auto never selects Tavily or SearXNG, even if credentials or endpoints are available. For each valid explicit Tavily and SearXNG override with `search.fallback_to_auto` enabled, trace fallback to the zero-key route after both an eligible runtime failure and a response with no admissible results. Test successful overrides, disabled fallback and missing or invalid configuration. Reject invalid configuration before dispatch without falling back to Auto. Check that Wikipedia cannot be selected directly. Separate the DDG chain’s Bing CN step from explicit BingDual. Trace authorized WWW success, eligible WWW unavailability with a preauthorized CN attempt, and refusal when guards fail. BingDual never falls back to Auto. Compare before, after and rollback traces for compatibility chain exhaustion, success and other errors. Require the same trigger, destination approval and remaining shared budget, including zero sends on denial or budget exhaustion. Preserve [#848](https://github.com/wjhuang88/talos/issues/848). Treat YaCy and InfoMesh as unqualified research leads. Distinguish static checks from installed-host evidence and require separate receiving ownership before extraction.
4. Record independent technical, API and security findings, unresolved questions and a go or stop recommendation for each next step. A documented stop is an acceptable outcome.

## Exclusions

No runtime, wire schema, release, dependency, provider trial, guest build, supplier contact, peer discovery or network traffic for the spike. Keep #624 and #1189 independent. No implementation assignment for M2 through M6.


## Proposal review on 2026-12-23

The [offline assessment](../../proposals/search-provider-boundary.md) uses Talos c6d4d1d3 and talos-plugins 021ba1aa. [#1446](https://github.com/wjhuang88/talos/pull/1446) merged at d8873dcb after renewed authorization. The proposed next decision is whether to draft a Search ADR. Keep live delegation blocked. Local checks cover links, pinned source locations and diff hygiene. Remote governance checks and independent technical, API and security review are required before acceptance. No Search calls or package changes.

## Offline acceptance on 2026-12-23

[Claim #1446](https://github.com/wjhuang88/talos/pull/1446) took effect at d8873dcb. [Proposal #1475](https://github.com/wjhuang88/talos/pull/1475) merged at [a1ddb0e4](https://github.com/wjhuang88/talos/commit/a1ddb0e4b35adb9b92edf5702cf2ab325ae88d9d). The verified head was `865b78b9c9c6d40228801d11663b311dd443b2d9`. Both trees matched `a3d2813a964071319a6bf746c096fc8d081bba54`. The [final CI](https://github.com/wjhuang88/talos/actions/runs/51216101994) passed all six selected jobs including governance and claims. Locally git diff hygiene, link and source checks and the claim validator passed with two existing Bing claim warnings. Local project validation lacked Cargo for the SQLite check. Remote governance passed.

[Copilot review](https://github.com/wjhuang88/talos/pull/1475#pullrequestreview-6471532823) closed the trace gap after the [proposal](https://github.com/wjhuang88/talos/blob/a1ddb0e4b35adb9b92edf5702cf2ab325ae88d9d/docs/proposals/search-provider-boundary.md) added before, cutover and rollback examples for Auto, explicit DDG, BingDual, Tavily and SearXNG. These are paper traces. No provider requests, binaries, guest builds or installed-host trials were part of this spike.

The [decision on #1392](https://github.com/wjhuang88/talos/issues/1392#issuecomment-7974674290) recommends a separate ADR review. No public API or production security guarantee was accepted. Keep delegation offline until template confinement, actual egress control including proxy revocation and installed guest withdrawal are proven. Retain the current routes and #848 decision. The parent remains open. M2 through M6 require separate claims.
