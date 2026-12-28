# ADR-165 Separate distribution for seven compiled languages

Accepted on merge of [#1565](https://github.com/wjhuang88/talos/pull/1565) for [LANG-004-E1](../backlog/active/LANG-004-E1-compiled-languages.md)
and [I429](../iterations/I429-compiled-languages.md) under [#616](https://github.com/wjhuang88/talos/issues/616).

## Context

The [Go pilot](../iterations/I425-go.md#verified-merge) established an
explicit direct install and recovery path. [Earlier controls](https://github.com/wjhuang88/talos/issues/616#issuecomment-8138584311)
matched the four symbol operations on small selected samples, including
empty results. The locked Arborium 2.18.2 features are independent.
These two groups can be checked without removing the TypeScript
control or changing the web and markup language set.

## Decision

Extend [ADR-163](163-go-language-distribution.md) independently for
each row. Change [ADR-076](076-language-provider-default-distribution-policy.md)
only after the [checks](../backlog/active/LANG-004-E1-compiled-languages.md#acceptance)
pass for that language. Offer explicit standalone CLI and private TUI
installation before removing the corresponding default grammar.
Preserve the canonical [IDs, aliases and extensions](../../crates/talos-text/src/languages.rs).

| Direct ID | Extensions | Required comparison |
|---|---|---|
| `c` | c, h | Declarations and references in headers |
| `cpp` | cc, cpp, cxx, hpp | C++ headers and distinct C routing |
| `java` | java | Class members and imports |
| `kotlin` | kt, kts | Types, imports and script routing |
| `c-sharp` | cs | Types, members and the canonical download spelling |
| `dart` | dart | Imports and declarations |
| `swift` | swift | Imports and members with the final public guest |

Pin each `talos-language-<id>` 0.1.0 portable TBND and module by
length and SHA-256 from the [immutable release list](https://github.com/wjhuang88/talos-plugins/blob/7535cd755d30e9a9dadf748322750de5853f81f0/docs/releases/languages-0.1.0.json).
Require schema 3, `language.<id>` 1.0.0, ABI 2 and host and symbol
protocols 1. Keep signed choices limited to Rust and Python. Extend the
non-exhaustive direct API and build diagnostics. Preserve the existing
profile format, operator exclusions, direct precedence and writer
checks. The local copy must pass the same checks. Pin changes require
review. No publisher verification, implicit download or automatic update.

## Consequences

A selected guest may receive matching source on subsequent sessions.
Missing analysis leaves text plain and operations unavailable. Report
incomplete directory results. Never switch providers during a failed
request. Preserve the 256 KiB guest limit, ambiguous definition misses
and existing syntax limitations. A standalone guest cannot restore
embedded captures in a different grammar. Measure and disclose these
differences and first-use costs. Do not claim visual parity.

Keep native build options per ID and retain native Desktop and existing
SDK composition. Verify Cargo feature unification separately. A user
can restore the pinned file offline or run a native build after
removing the selection and restarting. Earlier hosts ignore the new
files. Leave the rest of the matrix and [TOOL-008](../backlog/active/TOOL-008-tree-sitter-on-demand.md)
to their owners.
