# LANG-004-C Local language capabilities

Status: In Progress

[LANG-004](LANG-004-language-provider-composition-migration-closure.md) under [#616](https://github.com/wjhuang88/talos/issues/616) owns language identity and routing. [I370](LANG-004-A-explicit-language-routing.md#acceptance-on-2026-12-14) and [I371](LANG-004-B-cli-language-routing.md#acceptance-on-2026-12-14) delivered the explicit consumers. This work pairs [I372](../../iterations/I372-language-capabilities.md) with [ADR-123](../../decisions/123-language-capabilities.md). The claim, activation and decision take effect only when the finalized governance PR reaches main.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-5 |
| Work Slice | LANG-004-C shared language identities and read-only build capabilities for CLI diagnostics |
| Claimed At | 2026-12-14 |
| Source Issue | #616 |
| Governance Claim PR | #1314 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [PR #1314](https://github.com/wjhuang88/talos/pull/1314) requires both governance validators, checks on the proposed commit, independent technical review and a separate maintainer decision because the reviewers share the GitHub account. The claim takes effect only on merge to main. |
| Implementation PR | Not started |
| Last Updated | 2026-12-14 |
| Handoff / Release Condition | Prove parity of existing language inputs and show local capabilities without executing a guest. Keep first use, managed state and trust with #1189. |

## User outcome

Before choosing a language package, a user can inspect what the current binary recognizes and what it can attempt locally. Run `talos diagnostics languages` for a readable inventory, or add `--json` for a deterministic report. No project or account is required. A known extension, an available grammar, an operation that can run, a recognized download ID and an active provider answer different questions. Use [local discovery](PLUGIN-002-G-local-discovery.md) for installed files and the current session for live dispatch.

## Observed baseline

At `faa9a16d`, repeat the following on Linux x86_64 with Rust 1.99.0 and the locked dependencies. Use a separate Rust consumer of `talos-text` with `code-intelligence` enabled. Compare [the exact file lookup and neutral parser](../../../crates/talos-text/src/lib.rs) on each accepted extension and ask `BuiltinHighlighter::supports` for every distinct file language. The submitted #1313 tree and this merge are identical.

- File lookup recognizes 35 case-sensitive extensions and 24 distinct language IDs. Of those IDs, 23 have a direct grammar. `cargo tree --locked -p talos-cli -i arborium-yaml` shows YAML behind Markdown. For `sample: true` followed by a newline, the YAML grammar check returned false, the renderer fell back to plain text and the outline reported `language not loaded`.
- Seven file spellings remain distinct neutral IDs. File lookup maps `mjs` to `javascript`, `h` to `c`, `hpp` to `cpp`, `ps1` to `powershell`, `rb` to `ruby`, and both `kt` and `kts` to `kotlin`. Neutral parsing returns each of those seven inputs unchanged. Preserve those results, along with the distinction between a canonical fence and a neutral alias.
- A Python sample with `import sys`, `def sample(): pass` and `sample()` on separate lines yielded one outline, one import, two identifier matches and a definition. Its raw highlight result did not pass span validation. [ADR-121](../../decisions/121-explicit-language-routing.md#reproducible-built-in-behavior) records the capture issue. A rendering fallback alone cannot justify installation.

## Acceptance

1. Given an empty private home and workspace, run both report forms twice. They must agree on each known ID, neutral aliases, file extensions, capability name, direct grammar availability, built-in operation paths and recognized single-language package ID when present. Require stable ordering, unique identities and versioned JSON. Report the build scope explicitly. Include Rust, Python, TypeScript, Go, JSON and YAML as controls. Preserve the existing status command and its JSON.
2. Given the 35 file spellings, canonical IDs, dotted and mixed-case aliases, unknown extensions, empty inputs and custom IDs, compare the actual public lookups to the baseline. Verify strict declaration and fence checks, duplicate rejection and existing signed package compatibility. Preserve the exact two download choices and their component checks. There must be no new dispatch based on a file-only alias.
3. Given invalid configuration, a nonexistent explicit directory, an isolated managed store or a workspace with source files, the report must still be local and unchanged. Check zero guest calls, zero model or network requests and no changed files. Omit paths, source, configuration and credentials. Never infer successful output or compiler-level resolution from grammar availability. Exercise actual highlight and symbol calls separately in tests.
4. Check the reduced-feature library, external consumer, explicit Rust and Python in both orders, unrelated built-ins and lifecycle withdrawal. Keep permission and traversal behavior unchanged. Follow the [iteration gates](../../iterations/I372-language-capabilities.md#validation-and-recovery) before closure.

## Required Reads

Read [ADR-123](../../decisions/123-language-capabilities.md), [the existing CLI routing decision](../../decisions/122-cli-language-routing.md), [the download contract](../../decisions/119-language-download.md), [CODE-003-A](CODE-003-A-code-intelligence-contract-characterization.md), [CODE-003](CODE-003-tree-sitter-usage-pattern-analysis.md) and [the first-use proposal](../../proposals/PLUGIN-002-official-delivery-contract.md#language-demand-and-first-run). Inspect the [text library](../../../crates/talos-text/src/lib.rs), [file consumer](../../../crates/talos-tools/src/symbol.rs), [TUI](../../../crates/talos-tui/src/highlight.rs), [routing](../../../crates/talos-cli/src/language_routing.rs), [diagnostics](../../../crates/talos-cli/src/diagnostics.rs), [archive checks](../../../crates/talos-plugin/src/archive.rs) and [download identities](../../../crates/talos-plugin/src/signed/download.rs).

## Ownership and exclusions

This file owns C. [CODE-003-A](CODE-003-A-code-intelligence-contract-characterization.md) retains characterization of the four tools under #317. Its successors own query packs, scopes, semantic maturity, resolution and indexing. They should consume the same language identities. [PLUGIN-002](PLUGIN-002-official-bundle-delivery.md) retains policy, consent, first use, installation, managed execution, production trust and release. [Plugin #4](https://github.com/wjhuang88/talos-plugins/issues/4) retains guest production. Keep parser retirement and size evidence with later LANG-004 children. No new grammar, parser, download target, dependency, ABI, authorization or storage format. Update both READMEs, the distribution guide and architecture when this behavior ships.
