# Language Provider Distribution Matrix

The standalone CLI recognizes 24 language IDs. Its current source build has
22 built-in grammars. Go is available as a [separate package](LANGUAGE-DOWNLOAD.md).
YAML has extension recognition only. Check the binary before choosing a provider.

## Historical fixture

LANG-003 used this offline fixture to exercise a second language after Rust.

| Language | Bundle identity | ABI | Compatibility | Missing/corrupt/incompatible fallback | Consumers |
|---|---|---:|---|---|---|
| Python | `offline-python-language-provider` `0.1.0` | WASM language ABI `1` | `talos-plugin` Bundle manifest + `talos_text::LanguageId::python` | Plain text; provider remains unavailable | Highlighting and shared symbol-provider context |

The fixture under `crates/talos-plugin/tests/fixtures/language-provider-python` is deliberately
offline and has no network or startup activation path. Its zero-result provider exercises the
safe plain-text fallback while validating the same Bundle and ABI boundary used by a real asset.
This fixture is separate from both the built-in parsers and the downloadable Python preview.

## Inspect this build

Use a current source build or Talos v0.12.0-preview.5 to check local support.

```sh
talos diagnostics languages
talos diagnostics languages --json
```

Both commands describe the binary. They work in an empty directory and ignore configuration,
project files, installed packages and explicit `--plugin` inputs. They do not start a model,
run a guest or contact a repository. Use [`talos bundle list`](LOCAL-BUNDLES.md) for local
installation evidence and `/plugins` in a running TUI for the current session.

| Report field | How to read it |
|---|---|
| `id` and `capability` | Use the ID in a canonical code fence. For example, `rust` corresponds to `language.rust`. |
| `extensions` | File matching is case-sensitive. A `.h` file maps to `c`. |
| `aliases` | Additional names accepted by `LanguageId::parse`. For example, `.PY` normalizes to `python`, while `h` remains a distinct ID. Use canonical names for fences and provider declarations. |
| `grammar_available` | A direct lookup succeeded in this build. The standalone CLI recognizes Go and YAML files without a built-in grammar for either. |
| `builtin_operations` | Operations the built-in can attempt. Highlighting may return plain text. Symbol, import, definition and reference results are syntax candidates and can be empty. They cannot establish compiler-level resolution. |
| `download_id` | A recognized single-language package ID or `null`. The current [download targets](LANGUAGE-DOWNLOAD.md) are `go`, `rust` and `python`. The released v0.12.0-preview.5 lists only `rust` and `python`. An ID alone says nothing about availability online, trust, installation or activation. |

The JSON object has `schema_version: 1`, `scope: "build"`, `operation_semantics: "attempt_only"`
and a `languages` array sorted by canonical ID. The text report shows each ID after the
`language.` prefix and uses `-` for empty aliases and absent download IDs. Custom providers can
declare other canonical IDs. This list neither selects a provider nor requests an installation.

Use [`/language go`, `/language rust` or `/language python`](LANGUAGE-DOWNLOAD.md#ask-in-the-tui) to compare
the actual session assignment with local installation evidence. A provider under a different
ID still owns the language after a failed call. A stopped provider requires a new session.
With no assignment, the panel reports built-in support. It can also offer a direct GitHub Release in a clean default profile.

## Go builds

Check `language.go` with `talos diagnostics languages` on the executable you intend to use.
An installation does not change the build report.

| Build from this checkout | Native Go when no provider is selected |
|---|---|
| `cargo build --locked -p talos-cli` with or without `--no-default-features` | No. Use [Go 0.1.0](LANGUAGE-DOWNLOAD.md#restore-go-offline) to enable syntax queries and highlighting. |
| `cargo build --locked -p talos-cli --features builtin-go` | Yes. This compatibility option also works with `--release`. |
| Desktop and the SDK’s `shared-composition`, `language-provider` or `managed-languages` features | Yes. The CLI profile grants no permission to these hosts. |
| `cargo build --locked --workspace` | Yes, because Cargo combines features with Desktop. Build the CLI separately to reproduce the release configuration. |

For a library using `talos-text`, `code-intelligence` gives the standalone grammar set.
Add `builtin-go` on that dependency to restore the previous set. This also applies
when `talos-tools` or `talos-plugin` enables code intelligence. The SDK’s default
build does not opt into these grammars. See [ADR-163](../decisions/163-go-language-distribution.md).

Without a provider, the standalone build keeps `.go` recognition, renders a `go`
block as plain text and reports unavailable analysis. A selected Go guest can
highlight a standalone block. It does not add Go to the Markdown parser’s
internal grammar registry. Embedded Go captures can differ, and overlapping
captures can produce plain text.

## Installed languages

For direct releases, [add Go, Rust or Python](LANGUAGE-DOWNLOAD.md#add-a-github-release) and restart the session. All three portable ABI 2 guests share the CLI symbol and TUI highlighting routes below. No signed selection is needed. Read [precedence and removal](LOCAL-BUNDLES.md#direct-language-downloads) before switching sources.

### Saved signed packages

The preview can [remember an exact installation](LOCAL-BUNDLES.md#remember-an-installed-language) for later sessions in every workspace. After a separate record migration and approval, startup checks the saved package offline. The first matching request initializes it. Use `--no-saved-languages` for a one-time bypass. Any `--plugin` or `--use-language` bypasses all saved choices for that invocation.

For one invocation, [review each signed selection](LOCAL-BUNDLES.md#choose-an-installed-language)
with `talos bundle session rust` or `talos bundle session python`. Check its initial root
fingerprint independently. Copy only the reviewed session digest for each language you choose.
An installation digest cannot authorize execution. Keep the preview and digests private.

```sh
talos --tui --use-language python="$PYTHON_SHA" --use-language rust="$RUST_SHA"
printf '%s\n' 'List symbols in main.rs' | talos --use-language rust="$RUST_SHA"
talos --inline --use-language python="$PYTHON_SHA"
talos --mode rpc --use-language rust="$RUST_SHA" --use-language python="$PYTHON_SHA"
```

The same choice works with `--print`. The TUI passes matching code blocks to the selected
guest. All five paths use the selected guests for matching symbol requests after permission
checks. Existing tool visibility and unrelated built-ins stay unchanged. You may also use
`--plugin` for unrelated development packages. A duplicate component or language, incomplete
inventory, stale approval or failed guest admission rejects the batch before publication.

Use `/plugins` to compare the session version with the disk selection. If a new session
cannot start after an upgrade, preview the new version and launch again with fresh consent.
If an exclusion or withdrawn release retires the binding, affected queries can return an
error or no match, and highlighting can return plain text. Directory queries can return
[partial results](#partial-directory-results). The host never sends the same input to a replacement guest. See [local recovery](LOCAL-BUNDLES.md#choose-an-installed-language).

If you disable Rust and clear it before the next request, existing Rust bindings still
retire on their next check. Previously approved sessions cannot start with that Rust digest.
Review `talos bundle session rust` again and start a new invocation with the new digest.
Python keeps its approval as long as its own selection and policy stay valid. The same
rule applies with the languages reversed and when you mark a package removed.
Upgrade all readers before accepting the first [policy migration](LOCAL-BUNDLES.md#record-exclusions).

[Uninstall](LOCAL-BUNDLES.md#uninstall-one-bundle) covers every retained version of one language.
An old session can still hold its version after an upgrade. Close sessions using that ID and
release retained contexts before retrying. The other installed language remains independent.
Reinstall requires fresh approval, preserves the exclusion and starts without rollback.

## Explicit TUI language selection

Build the host from source and supply [trusted development directories](https://github.com/wjhuang88/talos-plugins/blob/90697170abd34de8a2866a201301fe59e409de86/README.md#build-the-language-guests) from the independent producer. The commands here
do not contact a registry or select a managed installation.

```sh
talos --tui --plugin /path/to/rust --plugin /path/to/python
```

| Explicit development input | Canonical declaration and code fence | Symbol extension | Transport |
|---|---|---|---|
| `talos-language-rust` | `rust` | `.rs` | WASM ABI 2 |
| `talos-language-python` | `python` | `.py` | WASM ABI 2 |

The two arguments may appear in either order. Both directories must contain a valid
`talos-plugin.toml` and the declared module. The host checks compatibility and uses the
instance's declared language. Only use directories whose origin and contents you trust.
The [signed installation workflow](LANGUAGE-DOWNLOAD.md) stores a single language as an
inactive `.tbnd`. The [read-only inventory](LOCAL-BUNDLES.md) does not load it.

- Use `/plugins` in the TUI to inspect the current WASM packages and explicit inputs by package identity.
  A package listing alone cannot tell you whether an operation succeeded.
- `find_symbol`, `find_references`, `list_symbols` and `list_imports` share the renderer's
  language selection. File extensions remain case-sensitive. Use canonical code fences.
  Unknown fences and aliases such as `rs` remain plain. TypeScript keeps its built-in
  behavior unless explicitly assigned. Some built-in captures overlap, so a block may render
  as plain text even when symbol lookup works.
- Duplicate assignments reject the entire setup. Remove the extra `--plugin` or rebuild the
  development package with its canonical declaration. Never edit a signed package in place.
- A selected provider that stops, times out or returns invalid data keeps its assignment.
  Failed highlighting preserves the source. A file query may report an error and a
  directory query may return partial results. The host never retries
  that source with a different provider. Other languages remain available.
- If one package supplies a tool and a language, a tool error or cancellation after admission
  stops that package's language provider too. Start a new session with a working package to
  use that language provider again.
- A failed preparation leaves the active session usable. After shutdown begins, a failed
  handoff leaves language calls unavailable. Resume a session or start a new one after fixing
  the inputs. A successful switch replaces the selection for both consumers together.

## CLI symbol queries

Start in the project you want to inspect. Set the two paths to trusted development directories.
Use a configured model for the examples that submit prompts.

```sh
rust=/path/to/rust
python=/path/to/python
talos --print --plugin "$rust" --plugin "$python" "List symbols in this project"
printf '%s\n' 'List imports in main.py' | talos --plugin "$python"
talos --inline --plugin "$python" --plugin "$rust"
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"agent.run","params":{"prompt":"List symbols in this project","stream":true}}' |
  talos --mode rpc --plugin "$rust" --plugin "$python"
```

The model decides whether to call a tool. For a dispatch check, set
`RUST_LOG=off,talos_plugin::language=trace` on the Talos process and inspect stderr.
The language trace records the provider and operation. It omits source, arguments, paths
and results. A trace records an attempt. Check the tool result separately.

Each command uses the same language rules as the TUI symbol tools. Omitting a language
keeps its built-in parser when available. Duplicate or noncanonical declarations and
incompatible modules stop startup before a model request. Start again with corrected
directories. Existing noninteractive permissions still apply. Inline and RPC reuse the
selection across turns. Use `/quit` in inline or close the RPC input to end the runtime.
The legacy REPL retains explicit tools without symbol queries. Desktop, the SDK and the MCP
server keep their existing interfaces. The historical ABI 1 fixture remains a compatibility
check.

## Partial directory results

For a directory, `find_symbol` and `list_symbols` preserve successful rows in
traversal order. If a recognized file was admitted but its provider was absent,
stopped or reported a failure, the final array element is a
`talos_notice: "bounded_traversal"` object. The host appends
`provider_unavailable` to `reasons` and counts affected files by canonical ID in
`provider_omissions`. For example, one unavailable Go file and one YAML file
give `{"go": 1, "yaml": 1}`. A file counts once per query, even when a provider
reported multiple problems. A successful empty result adds no omission.

The five traversal counters and admission limits are unchanged. A file over
2 MiB counts as `oversized_file` before provider dispatch. A 256 KiB + 1 byte Go file
fits this traversal limit but exceeds the 0.1.0 guest limit. Both reasons
can occur in a single notice. With only traversal omissions the new field
is absent. A complete response has no notice.

Go 0.1.0 can also return a successful `null` for a deeply nested definition
query that exhausted its parse budget. The host cannot distinguish this from
a miss. An outline for the same file may report an omission. Single-file
operations still report explicit failures directly. Permission denials,
invalid paths and file decoding retain their own behavior.

The additive `talos_text::SymbolProvider::try_find_symbol` method returns
`Result<Option<SymbolResult>, String>`. Existing implementations inherit a
single call to `find_symbol` wrapped in `Ok`. Override it to propagate an
explicit error. The original optional method remains available. The tool
helper `find_symbol_with_provider` now propagates that error to callers.
