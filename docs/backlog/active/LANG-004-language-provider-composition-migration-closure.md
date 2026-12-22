# LANG-004: Language Provider Composition And Migration Completion

> Document status: Refinement / Unclaimed

| Field | Value |
|---|---|
| Story ID | LANG-004 |
| Type | Language Provider Architecture / Migration Completion |
| Priority | P1 |
| Status | Refinement / Unclaimed |
| Source | [GitHub Issue #616](https://github.com/wjhuang88/talos/issues/616) |
| Selected Iteration | None |
| Depends On | CAP-001; LANG-001; LANG-002; LANG-003; CAP-001-D; TOOL-008; Issue #317 |

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Unclaimed |
| Responsible Actor | Not assigned |
| Executing Agent | Not assigned |
| Work Slice | Own multi-provider language composition, deterministic routing and language-by-language ownership transfer out of the transitional single-provider model |
| Claimed At | Not applicable |
| Source Issue | #616 |
| Governance Claim PR | Not applicable |
| Authorization Mode | Not applicable |
| Authorization Evidence | Not applicable |
| Implementation PR | Not started |
| Last Updated | 2026-09-29 |
| Handoff / Release Condition | Refine child decomposition and migration/fallback policy before provider-router or built-in grammar retirement implementation |

## Scope

- Define one authoritative multi-provider routing/composition model keyed by canonical LanguageId.
- Preserve unrelated built-in languages while multiple external providers coexist.
- Define deterministic duplicate-provider, lifecycle-revocation and fallback semantics.
- Converge language metadata ownership and provide an explicit per-language built-in retirement path.
- Keep TUI highlighting and symbol/code-intelligence consumers on the same routing decision.

## Exclusions

No wholesale language migration, Arborium/Tree-sitter replacement, startup network dependency, silent fallback broadening, or TOOL-008 completion claim is authorized.

## Acceptance

- Multiple providers coexist deterministically and load order cannot select semantics.
- Rust/Python external providers can coexist with unrelated built-in languages.
- At least one later claimed child proves real ownership transfer and static grammar retirement with compatibility/footprint evidence.
- Remaining language classes have explicit owners or an explicit built-in decision before LANG-004 can close.

## Delivery sequence for #616

The first child combines the router and TUI integration into one runnable result. This refines the proposed sequence in #616. Each later row needs its own decision and effective claim. [PLUGIN-002](PLUGIN-002-official-bundle-delivery.md) owns installation, managed-store activation, first use and final release.

| Child | Prerequisite | Observable outcome |
|---|---|---|
| [LANG-004-A](LANG-004-A-explicit-language-routing.md) | Existing explicit loader and [routing decision](../../decisions/121-explicit-language-routing.md) | TUI and all four symbol tools use one deterministic selection in a mixed Rust and Python session. Unrelated built-ins remain usable. |
| [LANG-004-B](LANG-004-B-cli-language-routing.md) | A | Print, inline and remaining explicit CLI entry points route through the same contract. Verify unchanged script output, tool exposure and permission decisions. |
| [LANG-004-C](LANG-004-C-language-capabilities.md) | A | Consolidate canonical IDs, extensions, aliases, actual grammar and operation support. Supply local capability observations for first use without execution. Coordinate with #317. |
| LANG-004-D | A, B, C, separate distribution decision and qualified external availability | Transfer one language using measured compatibility, fallback, upgrade, downgrade and static parser removal evidence. Keep an offline recovery path. |
| LANG-004-E | D | Record migration or an explicit built-in decision for every remaining language class. Verify each changed class separately. |
| LANG-004-F | D and E | Publish a verified default language matrix with host, parser, guest and installed sizes reported separately. Reconcile the independent TOOL-008 targets. |

Built-in capture normalization requires independent acceptance before claiming visual parity for affected samples. Preserve existing strict validation for guest output. Track this work with LANG-004 separately from A. The [receiving repository](https://github.com/wjhuang88/talos-plugins/issues/4) retains guest builds, packaging, signing and distribution evidence. [I406](PLUGIN-002-AE-direct-releases.md#acceptance-on-2026-12-22) exercised both public 0.3.0 packages together after user selection and offline restart. Guest production has moved. Keep built-in grammar retirement and footprint decisions with #616. Publisher trust is deferred to [#1447](PLUGIN-003-publisher-trust.md).

## Explicit TUI progress on 2026-12-14

[LANG-004-A](LANG-004-A-explicit-language-routing.md#acceptance-on-2026-12-14) completed [I370](../../iterations/I370-explicit-language-routing.md) in [#1310](https://github.com/wjhuang88/talos/pull/1310) at `d48d7c44` under claim #1309. Both development directories worked together in either order in the Linux TUI. [LANG-004-B](LANG-004-B-cli-language-routing.md#acceptance-on-2026-12-14) completed [I371](../../iterations/I371-cli-language-routing.md) in [#1313](https://github.com/wjhuang88/talos/pull/1313) at `faa9a16d` for print, piped input, inline and RPC. [LANG-004-C](LANG-004-C-language-capabilities.md#acceptance-on-2026-12-14) completed [I372](../../iterations/I372-language-capabilities.md) in [#1315](https://github.com/wjhuang88/talos/pull/1315) at `725841d7` for [local language capabilities](../../decisions/123-language-capabilities.md). D still requires a distribution decision and qualified external availability. Normalization of overlapping built-in captures, grammar migration and size acceptance remain open. No built-in parser has been retired. [PLUGIN-002](PLUGIN-002-official-bundle-delivery.md) retains installed-session and release acceptance.
