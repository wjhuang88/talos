# ADR-170 Separate JavaScript and TypeScript packages

Accepted on merge of [#1594](https://github.com/wjhuang88/talos/pull/1594) for [LANG-004-E5](../backlog/active/LANG-004-E5-javascript-typescript-languages.md)
and [I437](../iterations/I437-javascript-typescript-languages.md) under [#616](https://github.com/wjhuang88/talos/issues/616).

## Context

JavaScript and TypeScript have [independent releases](https://github.com/wjhuang88/talos-plugins/issues/197#issuecomment-8140082511).
A project may use either one or both. The native TypeScript package
depends on JavaScript. Dependency presence alone cannot establish
which languages a build offers. TypeScript is also a native control
in the existing mixed-provider tests.

## Decision

Extend [ADR-163](163-go-language-distribution.md) separately to
each language. Change [ADR-076](076-language-provider-default-distribution-policy.md)
for the standalone CLI and its TUI after checking the corresponding
[acceptance rows](../backlog/active/LANG-004-E5-javascript-typescript-languages.md#acceptance).
Preserve the [registry](../../crates/talos-text/src/languages.rs).

| ID | Extensions | Native recovery | Check |
|---|---|---|---|
| `javascript` | js, jsx, mjs | `builtin-javascript` | JavaScript and JSX imports, declarations, JSDoc and neutral aliases |
| `typescript` | ts, tsx | `builtin-typescript` | TypeScript and TSX queries, imports and mixed native routing |

Use each [0.1.0 archive](https://github.com/wjhuang88/talos-plugins/blob/7535cd755d30e9a9dadf748322750de5853f81f0/docs/releases/languages-0.1.0.json)
with its exact module, lengths and SHA-256 digests, one
`language.<id>` 1.0.0 capability, schema 3, ABI 2 and host and
symbol protocols 1. Extend the non-exhaustive direct selector. Use
the existing explicit CLI and private TUI paths with the same checks
for local files and downloaded archives. Preserve operator exclusions,
the final write check, signed Rust and Python selection and current
stored formats. No startup downloads, automatic updates, runtime
index lookup or trust change.

## Consequences

The selected provider can see matching source. Keep plain text and
explicitly unavailable analysis if no provider can serve a request.
A selected instance that fails cannot transfer that request to another
provider. Rebuild the session after changing the selection. No new
file extensions, JSX grammar or changes to guest queries. Record the
existing limits of syntax-based results.

Keep both native controls in compatibility builds and all 23 native
grammars in Desktop and the existing SDK host features. The standalone
Rust and Python defaults remain for separate review. Keep YAML
recognition only and TOOL-008 separate.
