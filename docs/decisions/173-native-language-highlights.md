# ADR-173 Native syntax highlight ranges

Accepted on merge of [#1612](https://github.com/wjhuang88/talos/pull/1612) for [LANG-004-G](../backlog/active/LANG-004-G-native-language-highlights.md)
and [I442](../iterations/I442-native-language-highlights.md) under [#616](https://github.com/wjhuang88/talos/issues/616).

## Context

[ADR-121](121-explicit-language-routing.md) recorded overlapping Python
function and variable captures. The native adapter discarded the query
pattern index, then consumers rejected the entire result. A renderer
cannot recover the query priority at that point.

[Arborium 2.18.2](https://docs.rs/arborium/2.18.2/arborium/struct.Highlighter.html#method.highlight_spans)
returns raw ranges. Its [flat token function](https://docs.rs/arborium-highlight/2.18.2/arborium_highlight/fn.spans_to_flat_tokens.html)
resolves competing patterns and nested captures. The
[released guests](https://github.com/wjhuang88/talos-plugins/blob/b81af3dbbcce7f91bb842a6152cbb1a33c065913/languages/guest/src/lib.rs#L55-L76)
already use it with the [semantic names](https://docs.rs/arborium-theme/2.18.2/arborium_theme/fn.tag_to_name.html).

## Decision

Handle the raw native ranges inside `talos-text` while their pattern
indexes are available. Preserve already ordered, disjoint results
including their original names. Validate source boundaries before
resolving overlaps. Use the existing Arborium libraries behind
`code-intelligence`, with the same locked versions and no new grammar.
Check the final ordered UTF-8 byte ranges. Leave uncolored gaps and
trailing line breaks in the original source.

Keep the native panic guard, plain text fallback and 500 ms budget
through conversion. Preserve the strict guest and consumer checks.
Do not repair external output or switch providers on failure. No
public type, wire, operation, selection or permission change.

## Consequences

A native result formerly rejected for overlaps can now color a block.
Its resolved names may be less specific than the raw patterns. An
unavailable embedded grammar still contributes no captures. This
decision promises neither identical themes nor cross-language embedded
parsing. Revisit the adapter if the upstream range or tag contract
changes. A rollback restores the previous native fallback without
changing any installed package or selection.
