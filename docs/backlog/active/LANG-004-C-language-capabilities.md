# LANG-004-C Local language capabilities

Status: Complete

Completion Commit: 725841d7ad3783e97f44291da6937ae2a99e6461

[LANG-004](LANG-004-language-provider-composition-migration-closure.md) under [#616](https://github.com/wjhuang88/talos/issues/616) owns language identity and routing. [I370](LANG-004-A-explicit-language-routing.md#acceptance-on-2026-12-14) and [I371](LANG-004-B-cli-language-routing.md#acceptance-on-2026-12-14) delivered the explicit consumers. This work pairs [I372](../../iterations/I372-language-capabilities.md) with [ADR-123](../../decisions/123-language-capabilities.md). The claim, activation and decision took effect on main at `c6463938` with [#1314](https://github.com/wjhuang88/talos/pull/1314).

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-5 |
| Work Slice | LANG-004-C shared language identities and read-only build capabilities for CLI diagnostics |
| Claimed At | 2026-12-14 |
| Source Issue | #616 |
| Governance Claim PR | #1314 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [Claim #1314](https://github.com/wjhuang88/talos/pull/1314) took effect at c6463938. [Implementation #1315](https://github.com/wjhuang88/talos/pull/1315) passed [independent security and API review](https://github.com/wjhuang88/talos/pull/1315#issuecomment-7690315264) and [CI](https://github.com/wjhuang88/talos/actions/runs/49230678960). The [separate maintainer decision](https://github.com/wjhuang88/talos/pull/1315#issuecomment-7690969204) applied only to 9dff1be1. |
| Implementation PR | #1315 |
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

## Candidate validation on 2026-12-14

Use Rust 1.99.0, the tracked lockfile and Linux x86_64. The [independent lookup tests](../../../crates/talos-text/tests/language_identity.rs) freeze the original spellings. The file and neutral lookup test passed on the #1314 baseline before the refactor. Both new commands then exited 2 for an unknown subcommand. The [candidate](../../../crates/talos-cli/src/diagnostics/languages.rs) produced the same text and JSON on repeat runs. Existing `diagnostics status` output in both formats matched the baseline byte for byte in the same empty workspace.

The [shared table](../../../crates/talos-text/src/languages.rs) produced 24 distinct rows and 35 extensions. An external Rust workspace repeated the [baseline](#observed-baseline) against both revisions. All IDs, file-only spellings, 23 direct grammars, real highlighting and four syntax query results matched, including YAML and the Python rendering limitation. Without code intelligence all 24 entries kept their identities with no built-in operations. Only the exact names `rust` and `python` selected a package. [Download checks](../../../crates/talos-plugin/src/signed/tests/download_tests.rs) kept custom IDs distinct and rejected aliases and profile mismatches.

The [process tests](../../../crates/talos-cli/tests/language_diagnostics.rs) compare both outputs and exercise bad configuration, unavailable explicit input, private source, invalid store policy and a loopback model endpoint. Separately, watch a disposable home, source directory, two installed selections and two explicit guest directories with Linux inotify. A control read produced events. Repeat both report forms without a plugin, with both orders, a missing path and duplicate Rust. All ten runs gave identical output per format, empty stderr with guest tracing enabled, zero events over the 37 watched files and directories and zero connections to the loopback model and proxy listener. No network client or provider is constructed on this path.

Repeat the [I371 process matrix](LANG-004-B-cli-language-routing.md#real-cli-and-tui) with the [producer inputs](https://github.com/wjhuang88/talos-plugins/actions/runs/49210510124) and the Linux debug binary built with `cargo build --locked -p talos-cli --bin talos`, incremental compilation and debug symbols off. SHA-256 was `d007770d28b7cf3c89837635fe3ef1aaa81312bd1cb1f980f22a480c407f304e`. All 40 processes matched the expected results for both input orders, the single-language cases and local controls. The commands returned 680 tool results and traced 384 guest calls. All 56 denied operations made zero calls. All 12 invalid starts made zero model requests and no guest calls. Multi-turn and interrupted sessions recorded 18 dispatches. Fifteen ordinary tool cases and 195 TUI queries passed, including replacement, fork and resume. The existing ABI 2 pair and the local compatibility build passed independent lifetime checks.

The six packages in the [validation plan](../../iterations/I372-language-capabilities.md#validation-and-recovery) passed strict Clippy with all targets and CLI plugin acceptance enabled, and `cargo xwin check --locked --tests` for `x86_64-pc-windows-msvc`. The text tests passed with code intelligence (25) and without (17). Reduced plugin builds, including WASM alone, also passed. Both the local locked Kit (`fee421c4b5c3170f1da01283c5195598d25cf905a73cbf08420cec2f26b2ceb1`) and the [previous Linux download](https://github.com/wjhuang88/talos/actions/runs/49203646747) passed `validate`, `test` and `verify` on the four signed test files. The local Kit rejected the modified example with all three commands. No producer files changed. Fresh five-platform checks still apply.

Keep this child in Review until the [remaining gates](../../iterations/I372-language-capabilities.md#validation-and-recovery) pass. No production release, managed execution, grammar removal or download policy change. The parent retains capture normalization and migration.

## Acceptance on 2026-12-14

[Implementation #1315](https://github.com/wjhuang88/talos/pull/1315) merged at `725841d7ad3783e97f44291da6937ae2a99e6461` with parents `c646393874bbb1e08b910f83812522d95a86fd6d` and `9dff1be15fe75a3ad52294439da7681df8d719d4`. Local Git, GitHub's preview and the final merge agreed on tree `e68459f57e365fa001c1328a6415a3b4ccd3b499`. Two [independent reviewers](https://github.com/wjhuang88/talos/pull/1315#issuecomment-7690315264) examined source, exercised the CLI and reviewed the recorded test results. The shared GitHub identity required a [separate maintainer decision](https://github.com/wjhuang88/talos/pull/1315#issuecomment-7690969204). Final verification found no conflicting claim or unresolved feedback.

Rust 1.99.0 workspace preflight passed with 6,039 tests and one existing child fixture run by its parent. The six focused packages passed 2,986 tests. Both governance validators passed with two existing SEARCH-001 reminders. All twelve [host checks](https://github.com/wjhuang88/talos/actions/runs/49230678960) and five [Kit jobs](https://github.com/wjhuang88/talos/actions/runs/49230679035) passed on the first attempt. The [download record](https://github.com/wjhuang88/talos/pull/1315#issuecomment-7690884207) covers all five executable and JSON pairs. The x86_64 Linux musl binary `5cf465d7c71ef9b6b7e4724610aacc5607dc9b00e29ff9b3209695eb9e350c23` passed all three commands on both versions of both producer packages. A modified sample failed all three. The [main checks](https://github.com/wjhuang88/talos/actions/runs/49235295362) passed with six jobs run and six skipped.

The documentation-only base had a [Windows history timeout](https://github.com/wjhuang88/talos/actions/runs/49227278640/job/151443928611) and [a separate checkpoint timeout with SQLite busy observations](https://github.com/wjhuang88/talos/actions/runs/49227278640/job/151457079418) on retry. The next attempt was cancelled. The [candidate Windows job](https://github.com/wjhuang88/talos/actions/runs/49230678960/job/151454686390) passed both cases and all 48 WAL observations. Cause remains unconfirmed. This change did not adjust those tests or timeouts.

The [observations](#candidate-validation-on-2026-12-14) establish build capabilities only. Keep capture normalization, qualified external availability, grammar migration and size evidence with [LANG-004](LANG-004-language-provider-composition-migration-closure.md). Keep first use, managed execution and publication with [PLUGIN-002](PLUGIN-002-official-bundle-delivery.md).
