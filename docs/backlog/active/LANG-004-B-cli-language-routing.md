# LANG-004-B Explicit language providers for CLI symbol tools

Status: In Progress (effective only upon reviewed merge of #1312)

[LANG-004](LANG-004-language-provider-composition-migration-closure.md) under [#616](https://github.com/wjhuang88/talos/issues/616) owns language composition. [LANG-004-A](LANG-004-A-explicit-language-routing.md#acceptance-on-2026-12-14) delivered the TUI selection in #1310. [I371](../../iterations/I371-cli-language-routing.md) and [ADR-122](../../decisions/122-cli-language-routing.md) take effect only after the reviewed governance change reaches main.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-5 |
| Work Slice | LANG-004-B explicit language routing for CLI symbol tools in print, piped input, inline and RPC |
| Claimed At | 2026-12-14 |
| Source Issue | #616 |
| Governance Claim PR | #1312 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The maintainer requested the language migration under #1189. [Claim #1312](https://github.com/wjhuang88/talos/pull/1312) selects the CLI work under #616. Require independent technical review, CI on the proposed head and a separate maintainer decision under the shared GitHub identity. No release or managed activation. |
| Implementation PR | Not started |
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

Follow [I371](../../iterations/I371-cli-language-routing.md) for validation and recovery. Update both READMEs, the [distribution guide](../../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md), [architecture](../../reference/ARCHITECTURE.md) and [plugin examples](../../../plugins/README.md) with runnable CLI examples and limitations. Record revisions, commands, digests, actual call counts and the permission and lifecycle results here before closure. Keep #616 open for metadata and grammar migration. [#1189](PLUGIN-002-official-bundle-delivery.md) owns managed activation, first use and release. [Plugin #4](https://github.com/wjhuang88/talos-plugins/issues/4) retains guest production.
