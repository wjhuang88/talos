# ADR-168 Separate distribution of data and markup analysis

Accepted on merge of [#1581](https://github.com/wjhuang88/talos/pull/1581) for [LANG-004-E4](../backlog/active/LANG-004-E4-data-markup-languages.md)
and [I433](../iterations/I433-data-markup-languages.md) under [#616](https://github.com/wjhuang88/talos/issues/616).

## Context

The [published packages](https://github.com/wjhuang88/talos-plugins/issues/197#issuecomment-8140082511) provide six
independently selectable source analyzers. Some queries return no
symbols even with a working provider. The guests do not reproduce
every embedded highlight. The host must report failures separately
from empty results and maintain its own data and display functions.

## Decision

Extend [ADR-163](163-go-language-distribution.md) to each row below.
Change [ADR-076](076-language-provider-default-distribution-policy.md)
for the standalone CLI and its TUI only after each language meets the
[acceptance checks](../backlog/active/LANG-004-E4-data-markup-languages.md#acceptance).
Keep canonical spellings from the [registry](../../crates/talos-text/src/languages.rs).

| ID | Extension | Decision to verify independently |
|---|---|---|
| `json` | json | Move analysis of JSON text. Preserve structured data parsing. |
| `toml` | toml | Move TOML source analysis. Verify configuration loading separately. |
| `sql` | sql | Move SQL text analysis. Check column and reference results. Leave storage alone. |
| `html` | html | Move markup analysis. Check inline, script and style captures. |
| `css` | css | Move stylesheet analysis. Check class references and imports. |
| `markdown` | md | Move Markdown source analysis. Preserve message layout and canonical fence selection. |

Require the [pinned 0.1.0 archive and module](https://github.com/wjhuang88/talos-plugins/blob/7535cd755d30e9a9dadf748322750de5853f81f0/docs/releases/languages-0.1.0.json)
for each portable TBND with one `language.<id>` 1.0.0 capability,
schema 3, ABI 2, host and symbol protocols 1. Extend the non-exhaustive
direct API. Use the existing explicit CLI and private TUI paths for
selection. Apply identical archive checks to a local copy. Keep
exclusions and the final write check. Retain signed selection for Rust
and Python only. No implicit network access, automatic update, change
to stored formats or new publisher trust.

## Consequences

After a change restart the session. A selected guest can see matching
source. Without a provider the host keeps plain text and reports
unavailable analysis. A failed selection cannot switch providers
within a request. Do not route embedded content to another guest.

Align optional native builds with the actual Arborium feature graph.
Record shared dependencies and any extra languages registered by an
individual switch. Keep all native grammars in Desktop and the existing
SDK host features. Preserve JavaScript, TypeScript, Rust and Python
defaults here. YAML remains recognition only. Keep TOOL-008 separate.
