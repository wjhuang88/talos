# ADR-123 Local language capability reporting

Status: Accepted on merge of [#1314](https://github.com/wjhuang88/talos/pull/1314) for [LANG-004-C](../backlog/active/LANG-004-C-language-capabilities.md) in [I372](../iterations/I372-language-capabilities.md). Effective only on reviewed governance merge.

## Problem

A user deciding whether to obtain a language package needs evidence about the running build. A file extension can be known when its grammar is unavailable. A valid grammar can yield plain text or an empty symbol list. A package can be present without being selected. The [baseline](../backlog/active/LANG-004-C-language-capabilities.md#observed-baseline) shows all three lookup layers have different purposes. Treating every file extension as a new alias would change dispatch and could invalidate a previously canonical declaration.

## Decision

Keep one static description of known languages in `talos-text`. Use it for the existing exact extension lookup, neutral alias normalization and read-only enumeration. Preserve the existing open set of nonempty neutral IDs and all current public signatures and serialized forms. Preserve [ADR-121](121-explicit-language-routing.md) and [ADR-122](122-cli-language-routing.md) eligibility. In particular, file lookup stays case-sensitive, neutral normalization retains its existing trimming and case rules, and TUI fences and provider declarations must still pass their current canonical checks. Never turn a file-only spelling into a new route by changing normalization.

Use the actual build's guarded grammar lookup. A transitive dependency, extension or feature name alone cannot prove availability. The metadata must remain usable without enabling a native parser in reduced-feature consumers. A build without code intelligence cannot advertise built-in operations. Keep built-in highlighting and the existing four syntax operations distinguishable. Describe which operations can be attempted, with their rendering or syntax limitations. A successful parse does not establish a matching declaration, import, reference, valid highlight spans, scope or semantic resolution. Do not call a provider with source to infer capability. [#317](../backlog/active/CODE-003-tree-sitter-usage-pattern-analysis.md) owns behavioral characterization and future query support on the same identities.

Derive the language capability from the canonical ID. Keep the existing exact download mapping and identity checks in [the plugin library](../../crates/talos-plugin/src/signed/download.rs). Only Rust and Python have known single-language targets under [ADR-119](119-language-download.md). Reuse that mapping in the report. Do not create a second allowlist in the CLI, infer trust from a name, permit aliases as download selectors or limit custom provider declarations to these two targets. Keep package and version admission, selection, lifecycle and publisher policy separate.

## Consumer boundary

Add `talos diagnostics languages` and its `--json` form as a deterministic, read-only description of this build. Include all known language IDs and indicate which file spellings and neutral aliases apply. Identify the scope and output version in JSON. Leave `diagnostics status` intact. Do not read source, load configuration, inspect the store, start a model, contact a repository, parse a sample or initialize any guest. An explicit directory argument must not trigger loading here.

Use [ADR-120](120-local-bundle-discovery.md) for installed evidence and the bound runtime for live providers. Future interactive demand must combine those facts with policy, exclusions, revocation and explicit consent under [ADR-077](077-consented-on-demand-bundle-resolution.md). This diagnostic alone can never authorize an offer, download or activation.

## Consequences

A CLI-only list would drift from library consumers. An eager scan would conflate current build support with mutable local state. A shared description plus the existing guarded availability and package checks avoids both problems. [ADR-076](076-language-provider-default-distribution-policy.md) still governs defaults. Public additions require compatibility tests. No change to the plugin ABI, external dependencies, grammar set, persistent formats, permissions, startup behavior or release policy. See [I372](../iterations/I372-language-capabilities.md#validation-and-recovery) for validation and reversal.
