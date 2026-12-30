# LANG-004-G Keep syntax colors when native captures overlap

Status: In Progress

Product Story · P1 · [LANG-004](LANG-004-language-provider-composition-migration-closure.md)
· [#616](https://github.com/wjhuang88/talos/issues/616) · [I442](../../iterations/I442-native-language-highlights.md)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | LANG-004-G normalize overlapping native highlights and verify the language migration requirements |
| Claimed At | 2026-12-30 |
| Source Issue | #616 |
| Governance Claim PR | #1612 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The maintainer requested completion of #616 after I439. Require independent Agent review and a separate delegated merge decision on each verified head. |
| Implementation PR | Not started |
| Last Updated | 2026-12-30 |
| Handoff / Release Condition | Verify native rendering, strict guest handling and the #616 acceptance checklist on main before closing this child. |

Both claim and activation take effect only on the reviewed [#1612](https://github.com/wjhuang88/talos/pull/1612) merge into main.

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
