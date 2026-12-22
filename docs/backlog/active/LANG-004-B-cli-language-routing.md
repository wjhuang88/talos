# LANG-004-B Explicit language providers for CLI symbol tools

Status: Complete

Completion Commit: faa9a16dabd3bf76466dcf1bd426a297ef806369

[LANG-004](LANG-004-language-provider-composition-migration-closure.md) under [#616](https://github.com/wjhuang88/talos/issues/616) owns language composition. [LANG-004-A](LANG-004-A-explicit-language-routing.md#acceptance-on-2026-12-14) delivered the TUI selection in #1310. [I371](../../iterations/I371-cli-language-routing.md) and [ADR-122](../../decisions/122-cli-language-routing.md) took effect with [claim #1312](https://github.com/wjhuang88/talos/pull/1312) at `077f43b0`.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-5 |
| Work Slice | LANG-004-B explicit language routing for CLI symbol tools in print, piped input, inline and RPC |
| Claimed At | 2026-12-14 |
| Source Issue | #616 |
| Governance Claim PR | #1312 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [Claim #1312](https://github.com/wjhuang88/talos/pull/1312) took effect at 077f43b0. [Implementation #1313](https://github.com/wjhuang88/talos/pull/1313) passed independent technical review and [CI](https://github.com/wjhuang88/talos/actions/runs/49220555646). The [maintainer decision](https://github.com/wjhuang88/talos/pull/1313#issuecomment-7689075178) authorized only the reviewed head. |
| Implementation PR | #1313 |
| Last Updated | 2026-12-14 |
| Handoff / Release Condition | Demonstrate both language orders, script compatibility, unchanged permissions and revocation in the existing CLI consumers. Leave managed execution with #1189. |

## User outcome

With explicit Rust and Python development directories, the same four symbol tools use the requested language implementation in print, piped input, inline and RPC. A query over a mixed directory can use both guests and unrelated built-in languages. Scripts keep their output format and permission behavior. The legacy REPL keeps its existing tool set.

## Observed baseline

On Linux x86_64 the reviewed #1310 executable at `9ff47f8fb903eb6ada770b15fd11ff7591d6699e` had SHA-256 `40e00508810a22a0710b1510b9ed3dc6b37e64c44d6c9721ad2b5d99b97138ab`. The [plugin PR build](https://github.com/wjhuang88/talos-plugins/actions/runs/49209091534) and [merged build](https://github.com/wjhuang88/talos-plugins/issues/4#issuecomment-7687425435) supplied the two development guests with the [same WASM digests as I370](LANG-004-A-explicit-language-routing.md#observed-baseline). No checkout of the producer is required to run them.

Use a private home, an isolated project, a loopback model fixture and `--no-context`. Run each row with neither guest, Rust alone, Python alone and both explicit orders. Give each of `one.rs`, `one.py`, `one.ts` and `one.go` an import, a named function and a call to that function. Request a directory outline, then each file's outline, imports and references and a directory search for that file's definition. Use distinct tool call IDs. Record `RUST_LOG=off,talos_plugin::language=trace` independently of the returned symbols.

| Entry point | Tools in this fixture | Output for the same final model text |
|---|---:|---|
| `--print` with a prompt | 47 | Answer and newline |
| Piped input without a mode | 47 | Same as print |
| `--inline` with a prompt and `/quit` | 46 | Existing greeting, prompts and answer |
| `--mode rpc` with a streamed `agent.run` | 47 | JSON-RPC delta followed by the correlated result |

All 20 processes exited successfully. The 340 results agreed after accounting for workspace paths and directory order. Imports and references used `./one.ext` in RPC and absolute paths elsewhere. File outlines returned the existing empty file field and directory definitions used relative names. Each mode kept identical stdout and tool names across the five inputs. Inline omitted `read_image`. All four symbol tools were present, with zero external language dispatches. The [earlier REPL check](https://github.com/wjhuang88/talos/issues/616#issuecomment-7686853513) observed none of the four symbol tools in its 28-tool profile. These counts describe the fixture, not a product-wide limit.

## Acceptance

1. Repeat the matrix against the actual implementation and two independently built, digest-checked ABI 2 guests. Require real `list_symbols`, `list_imports`, `find_references` and `find_symbol` calls on the selected provider. Match the language, operation and source with instrumentation. Include a changed input per language and a mixed directory. Compare both orders and both single-guest cases. A successful built-in result alone cannot establish guest use.
2. Compare stdout, exit status, tool names and path shapes with each mode's control. Keep TypeScript and Go on their original implementations. Exercise multiple turns in inline and RPC, including cancellation and a new request after a previous turn. Preserve existing RPC correlation, prompt handling and shutdown. Keep diagnostics off script stdout. Verify the legacy REPL has no new symbol tools and explicit tool packages still work.
3. Reject duplicate, noncanonical or incompatible assignments before publishing a partial tool set or sending a model request. Check that a denied source read causes zero guest calls. Preserve the existing permission pipeline, unavailable-approval behavior, workspace and session boundaries. No source probing of other providers. Check stopped, failed and cancelled mixed tool and language packages, queued work and retained handles. Preserve the other language after a failure.
4. Recheck TUI behavior, default and reduced feature builds, the independent language consumer and the existing WASM compatibility fixtures. Leave the SDK, Desktop, MCP server, discovery, managed installation and product permission policy unchanged.

## Validation and documentation

Follow [I371](../../iterations/I371-cli-language-routing.md) for validation and recovery. Update both READMEs, the [distribution guide](../../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md), [architecture](../../reference/ARCHITECTURE.md) and [plugin examples](https://github.com/wjhuang88/talos/blob/f0fd1fd558a40d90edd90353f80d148c1d75c35f/plugins/README.md) with runnable CLI examples and limitations. Record revisions, commands, digests, actual call counts and the permission and lifecycle results here before closure. Keep #616 open for metadata and grammar migration. [#1189](PLUGIN-002-official-bundle-delivery.md) owns managed activation, first use and release. [Plugin #4](https://github.com/wjhuang88/talos-plugins/issues/4) retains guest production.

## Candidate validation on 2026-12-14

The implementation starts at `077f43b0ff925c7ad3debf3d7a3607708830234d`. All four entry points now compose the existing symbol tools with the same admitted language selection as the TUI. The runtime keeps the lifecycle controllers until exit. A tool-only batch preserves the default symbol implementation. The permission engines, MCP server, SDK, Desktop and managed store are unchanged.

### Real CLI and TUI

Use a Linux x86_64 binary from `cargo test --locked -p talos-cli --test cli_language_routing --test i255_plugin_e2e` with Rust 1.99.0, debug symbols and incremental compilation disabled. The executable kept SHA-256 `89bfb996b2c80b68d0790bd7be711ae229f0f75941e8b5784baca2c463d16ba5` throughout the runs. Verify the development inputs from [producer main CI](https://github.com/wjhuang88/talos-plugins/actions/runs/49210510124) at `c70e361f53ab98d0b0f27bf7a831b0a06076dc79` before using the [script examples](../../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md#cli-symbol-queries).

| ABI 2 input | SHA-256 of provider.wasm |
|---|---|
| Rust 0.3.0 | `9fc56d315df56ca4a26eddce40ed24ad97cfc559ef656d70070c95ba26531fd5` |
| Python 0.3.0 | `ecb167f943fb30997eff752d97341225f11021fab396c96bdcd51f9f1a1932ef` |

Repeat the [baseline](#observed-baseline) with function names `rtest`, `ptest`, `ttest` and `gtest`, then change the suffix to `delta` in each source and query. Each mode passed ten runs and 170 tool calls. For each selected language and run, the trace recorded two outlines, one import query, one reference query and four definition searches. The 40 processes returned 680 results with 384 guest dispatches. Tool names, path forms, exit status and stdout matched the controls after accounting for workspace roots, directory order and RPC turn IDs. Unselected languages and unrelated Go and TypeScript results matched built-ins. The instrumented provider test separately compares language, operation and exact source.

- Repeat both orders with an isolated source directory outside the workspace. Request outlines, imports and references on each external file plus one directory definition search. All 56 requests were denied with approval unavailable and zero dispatches. A duplicate Rust declaration, alias `rs` or unsupported ABI 999 alongside a valid package stopped all twelve processes with exit 1, empty stdout, zero model requests and zero dispatches.
- In both orders, move the two disposable directories aside after a successful turn and change the source. In inline, interrupt a second turn with Ctrl+C after a Rust outline while the model is waiting. Both languages answered on the following turn. RPC preserved streamed deltas, numeric and string IDs, and returned `cancelled: false` for the finished turn. The same sequences matched the baseline protocol with 18 guest calls on the candidate and zero on the baseline. Stdio dispatch is sequential. The RPC adapter test separately interrupts a live actor, observes cancellation and verifies exact Python source on retry.
- The legacy REPL retained 28 tools, zero symbol tools and zero language dispatches. Add the workspace-local `capability-demo` fixture alone and alongside both language orders. Its tool returned 7 in all 15 runs across the four modes and REPL. The [I370 terminal checks](LANG-004-A-explicit-language-routing.md#acceptance-on-2026-12-14) passed again for 145 queries and 50 session-transition queries, including colors and diagnostics.

### Regression checks and remaining gates

The [binary regression](../../../crates/talos-cli/tests/cli_language_routing.rs) first reproduced successful output for duplicate Rust assignments on the original implementation. All four modes now reject them. The [registry tests](../../../crates/talos-cli/src/language_routing/integration.rs) check retained tool handles, collisions, failed providers, permission denial, actor interruption and retirement. The independent ABI 2 pair and the local compatibility builds both passed the [two-guest lifetime check](https://github.com/wjhuang88/talos/blob/f0fd1fd558a40d90edd90353f80d148c1d75c35f/plugins/README.md#checks-and-limits). A separate Rust workspace verified the public single-provider host, clone, gate, symbols and rendering.

With `RUST_TEST_THREADS=4`, `cargo test --locked -p talos-cli -p talos-plugin -p talos-text -p talos-runtime -p talos-tools -p talos-tui` passed 2,980 tests. The same six packages passed `cargo clippy --locked` with `--all-targets --features talos-cli/plugin-acceptance -- -D warnings` and `cargo xwin check --locked --tests --target x86_64-pc-windows-msvc`. Locked checks with no default features passed for all six together, text, tools and plugin individually, and plugin with only WASM. `bash scripts/validate_language_plugins.sh` passed. See the [iteration checks](../../iterations/I371-cli-language-routing.md#validation-and-recovery) for the remaining workspace and review requirements. Keep this child in Review through independent security and API review, native CI, applicable Test Kit checks and a separate maintainer decision. These results concern explicit development inputs. Signed installations remain inactive and the official releases remain deferred.

## Acceptance on 2026-12-14

[Implementation #1313](https://github.com/wjhuang88/talos/pull/1313) merged at `faa9a16dabd3bf76466dcf1bd426a297ef806369` with parents `077f43b0ff925c7ad3debf3d7a3607708830234d` and `eafd6345fd47c348250d97daee8c0bc7dbd74a15`. Local Git, the GitHub merge preview and the final commit agreed on tree `be8d45e4c24701d6ee7c03401bc5cddbe13487ed`. The [independent technical review](https://github.com/wjhuang88/talos/pull/1313) covered security, lifecycle, API and script compatibility. One reviewer examined the changes and test logs and relied on the recorded process matrix. The shared GitHub identity required a [separate maintainer decision](https://github.com/wjhuang88/talos/pull/1313#issuecomment-7689075178). The final check found no conflicting owner or unresolved feedback.

The locked workspace preflight passed with 6,033 tests. Both governance validators passed with two existing SEARCH-001 reminders. All twelve [candidate checks](https://github.com/wjhuang88/talos/actions/runs/49220555646) passed, including native Windows workspace tests and macOS plugin acceptance. The [Kit comparison](https://github.com/wjhuang88/talos/pull/1313#issuecomment-7688929468) covered the Linux build from this head and the earlier Linux download. Each passed all twelve commands on four producer files. All three commands rejected the changed sample and preserved its contents. This CLI and documentation change did not trigger the standalone five-platform workflow. The earlier five downloads were verified against their own revision.

The [process matrix](#real-cli-and-tui) establishes explicit Rust and Python dispatch in print, piped input, inline and RPC, including both argument orders. The legacy REPL keeps its tool set. [LANG-004](LANG-004-language-provider-composition-migration-closure.md) retains language metadata, capture normalization, parser migration and size evidence. [PLUGIN-002](PLUGIN-002-official-bundle-delivery.md) retains managed activation, first use and release.
