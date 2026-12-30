# LANG-004-G Keep syntax colors when native captures overlap

Status: Complete

Product Story · P1 · [LANG-004](LANG-004-language-provider-composition-migration-closure.md)
· [#616](https://github.com/wjhuang88/talos/issues/616) · [I442](../../iterations/I442-native-language-highlights.md)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | LANG-004-G normalize overlapping native highlights and verify the language migration requirements |
| Claimed At | 2026-12-30 |
| Source Issue | #616 |
| Governance Claim PR | #1612 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The maintainer requested completion of #616 after I439. See the [independent technical, API and security review](https://github.com/wjhuang88/talos/pull/1617#issuecomment-8217116103) and the separate [delegated merge decision](https://github.com/wjhuang88/talos/pull/1617#issuecomment-8217136302). |
| Implementation PR | #1617 |
| Last Updated | 2026-12-30 |
| Handoff / Release Condition | Verified native and guest rendering, installed routes and the #616 checklist on main. Parent assessment remains separate. |

Claim and activation took effect in [#1612](https://github.com/wjhuang88/talos/pull/1612) at `8400a58db`.

## User outcome

A Python definition in a native build can carry two captures for the
same name. Keep the name colored and the entire source readable, even
with nested expressions. Keep a malformed plugin response out of the
renderer.

## Required reads

- [Routing and the Python example](../../decisions/121-explicit-language-routing.md),
  [CLI consumers](../../decisions/122-cli-language-routing.md) and
  [capabilities](../../decisions/123-language-capabilities.md).
- [Distribution](../../decisions/172-language-distribution-footprint.md),
  [I439 acceptance](https://github.com/wjhuang88/talos/issues/616#issuecomment-8212151587) and
  [package limitations](../../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md#limits-of-the-direct-packages).
- [Native capture decision](../../decisions/173-native-language-highlights.md),
  [host adapter](../../../crates/talos-text/src/lib.rs),
  [TUI](../../../crates/talos-tui/src/highlight.rs) and
  [guest validation](../../../crates/talos-text/src/wasm_provider.rs).

## Acceptance

1. Reproduce the overlapping Python ranges and at least one nested
   or partial overlap. Resolve them inside the native adapter while
   retaining exact-range priority. Keep already usable ranges, byte
   offsets and capture names intact. Check invalid boundaries, empty
   input, UTF-8, multiline text and trailing newlines.
2. Verify production TUI colors and exact source reconstruction. Cover
   native Rust, Python, JavaScript and TypeScript and sample all 23
   explicit grammars. Keep absent and failed providers plain. Reject
   malformed or overlapping external ranges without sorting, repairing,
   dropping text or retrying another provider.
3. Exercise the installed router with real Rust and Python together in
   both orders, native Go and TypeScript controls, duplicate selection,
   failures and permission denial. Check TUI and symbol dispatch, default
   grammar absence, explicit builds and the installed package inventory.
4. Publish the [distribution guide](../../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md)
   update and map each original #616 criterion and required test to
   implementation and evidence. Identify the owner and user-visible
   impact of any remaining differences. Verify the merged revision
   before a separate parent decision.

## Limits

No change to language selection, default grammars, query semantics,
guest ABI, trust, permissions, releases or root guides. Keep guest
production with [plugin #197](https://github.com/wjhuang88/talos-plugins/issues/197),
broader query work with [#317](CODE-003-tree-sitter-usage-pattern-analysis.md)
and size targets with [TOOL-008](TOOL-008-tree-sitter-on-demand.md).
Do not infer visual parity from matching language IDs or counts.

## Migration acceptance for #616

The row numbers follow the [original Issue](https://github.com/wjhuang88/talos/issues/616).
The [iteration](../../iterations/I442-native-language-highlights.md#native-and-external-results)
records the test inputs and build settings. Standalone results refer
to the CLI built separately from Desktop. Workspace feature unification
can enable native grammars.

| Criterion | Implementation and verification |
|---|---|
| 1. Concurrent providers | [LanguageRoutes](../../../crates/talos-text/src/routes.rs) retains each canonical assignment. The [direct session](../../../crates/talos-cli/src/bundle/direct/acceptance.rs) publishes 23 routes and checks each binding before and after first use. |
| 2. Rust and Python | [Two real guests](../../../crates/talos-cli/src/language_routing/integration.rs) serve two distinct sources each. Highlights and outlines survive stopping the other package. |
| 3. Unrelated native languages | In a compatible build the same test checks Go and TypeScript highlights and outlines before and after the stop. Without their grammars it checks plain text and unavailable outlines. |
| 4. Order independence | [Both load orders](LANG-004-A-explicit-language-routing.md#mixed-project) and the current real guest test select by ID. |
| 5. Collisions | [Batch validation](../../../crates/talos-text/src/routes.rs) rejects duplicate IDs, sorts the conflicting package names and rejects aliases as assignments. Failed setup leaves the old session usable. |
| 6. Revocation | [Session retirement](../../../crates/talos-cli/src/language_routing.rs) withdraws access. A stopped or failed selection never delegates that request. Returning to a [native provider](../../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md#native-compatibility) requires removing the selection, rebuilding the routes or starting a new session, and having the grammar compiled in. |
| 7. Shared dispatch | [Registry composition](../../../crates/talos-cli/src/registry.rs) passes the published context to all four symbol tools. [TUI highlighting](../../../crates/talos-cli/src/language_routing.rs) follows the current session and its bindings. |
| 8. No first-provider selection | [`take_explicit_languages`](../../../crates/talos-cli/src/registry.rs) collects the selected development, direct and managed bindings before constructing the routes. [CLI](../../../crates/talos-cli/src/configured_registry.rs) and [TUI](../../../crates/talos-cli/src/tui_runtime_builder.rs) use `prepare_session_plugins`. |
| 9. Metadata | [LanguageInfo](../../../crates/talos-text/src/languages.rs) owns canonical IDs, aliases, suffixes and guarded grammar and operation availability. [ADR-123](../../decisions/123-language-capabilities.md) derives capabilities from IDs. The [release pins](../../../crates/talos-plugin/src/signed/download/direct.rs) identify packages separately. [Diagnostics](../../../crates/talos-cli/tests/language_diagnostics.rs) and the direct installation test check the mapping. |
| 10. Real retirement | [Go](../../iterations/I425-go.md#verified-merge) left the standalone defaults. Its package, explicit native build, compatibility hosts, offline restoration and downgrade were tested separately. |
| 11. Static footprint | [I439](../../iterations/I439-language-distribution-footprint.md#a-build-and-storage-measurements) measured 29 release builds after the last retirement. The [size comparison](../../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md#compare-installed-sizes) separates native increments, WASM bytes and installed archives. |
| 12. Remaining languages | [E1 through E6](LANG-004-language-provider-composition-migration-closure.md#delivery-sequence-for-616) cover the remaining 20 original candidates plus Rust and Python. YAML has extension recognition only. |
| 13. Distribution | [ADR-172](../../decisions/172-language-distribution-footprint.md) selects zero native grammars and zero preinstalled guests for standalone use. All 23 are [optional packages](../../reference/LANGUAGE-DOWNLOAD.md) or individual native switches. Desktop and the documented SDK features keep all 23 native grammars. No startup download. |
| 14. Print and inline | [I371](LANG-004-B-cli-language-routing.md#real-cli-and-tui) retained context across print, pipe, inline and RPC. [I438](../../iterations/I438-rust-python-native-options.md#rust-and-python-queries) also exercised the current Rust and Python packages in those modes. |
| 15. Ownership and recovery | The [distribution policy](../../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md#installed-languages) and [offline recovery](../../reference/LANGUAGE-DOWNLOAD.md#restore-a-package-offline) apply to all published choices. Talos owns the contract, routing, consent and native switches. The [producer](https://github.com/wjhuang88/talos-plugins/issues/197#issuecomment-8140082511) owns guest builds, queries and release artifacts, including [Rust and Python](https://github.com/wjhuang88/talos-plugins/issues/205#issuecomment-8182995830). |

### Required tests in Issue order

See the [CLI integration suite](../../../crates/talos-cli/src/language_routing/integration.rs)
for the first seven rows and the installed host checks below for the
other consumers.

| Test | Evidence |
|---|---|
| 1. Rust and Python together | `two_real_guests_keep_independent_lifetimes` with reviewed 0.3.2 modules. |
| 2. Reversed arguments | The same test reverses the order and stops the first instance each time. |
| 3. Rust plus native TypeScript | Both orders check the unselected TypeScript function `peer` with both selected guests. |
| 4. Python plus native Go | The corresponding Go control uses the same selection and lifecycle. |
| 5. Duplicate Rust | `duplicate_alias_and_failed_admission_leave_the_running_selection_untouched` verifies a stable diagnostic in both orders. |
| 6. Revoked Rust | The two-guest test plus `failed_tool_withdraws_only_its_own_language` check the stopped route. [Queued calls](../../../crates/talos-text/src/lib.rs) lose admission and late results are discarded. |
| 7. Incompatible version | The duplicate and admission test checks ABI 999 and a malformed module before publishing a batch. |
| 8. Panic, trap and resources | [Provider panic](../../../crates/talos-text/src/lib.rs), `admitted_identity_survives_manifest_change_and_guest_failure_never_retries` and [real guest limits](../../../crates/talos-plugin/examples/verify_language_guests.rs) cover panic, trap, loop, invalid range and near-limit source. |
| 9. Consumer agreement | `exact_guest_and_source_for_both_orders_and_zero_dispatch_on_denial`, [installed TUI](../../../crates/talos-tui/src/highlight.rs), [four tools](../../../crates/talos-tools/tests/installed_language_plugins.rs) and [production denial](../../../crates/talos-cli/tests/installed_language_permissions.rs). |
| 10. No provider | [Language identity tests](../../../crates/talos-text/tests/language_identity.rs) and [standalone checks](../../../crates/talos-cli/src/bundle/direct/acceptance.rs) verify availability, plain source and failed queries. [Directory omissions](../../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md#partial-directory-results) remain visible. |
| 11. Per-language retirement | Each of the 23 single-switch dependency graphs enables just its own direct grammar. The [identity test](../../../crates/talos-text/tests/language_identity.rs) checks every known ID against the selected features. |
| 12. Size comparison | [Full, individual and reduced builds](../../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md#reproduce-the-comparison) at #1603. The independent [TOOL-008](TOOL-008-tree-sitter-on-demand.md) default set and 35 MB target remain unmet. |

### Limits after migration

An empty syntax result can still miss a real symbol. [#317](CODE-003-tree-sitter-usage-pattern-analysis.md)
owns broader code intelligence. [Plugin #197](https://github.com/wjhuang88/talos-plugins/issues/197)
retains the guest queries and embedded HTML and Markdown limitations.
See the [observed limits](../../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md#limits-of-the-direct-packages).
[Publisher trust](PLUGIN-003-publisher-trust.md) remains with #1447.
The host pins release bytes. Neither a release index nor package presence
authorizes a different provider or a download at startup.

## Acceptance on main

Completion Commit: 5a628f34df7bcef0ce559a069fb38668112ed6fb

[Implementation #1617](https://github.com/wjhuang88/talos/pull/1617) and
[merged checks](../../iterations/I442-native-language-highlights.md#verified-merge)
cover all four acceptance rows. Python function names render in the
native TUI. Already valid spans retain their names and byte ranges.
An invalid guest response still fails without changing providers.
Tests include all 23 individual grammars, installed guests and control
sessions with no grammar. The [migration checklist](#migration-acceptance-for-616)
informs a separate decision on [LANG-004](LANG-004-language-provider-composition-migration-closure.md).
