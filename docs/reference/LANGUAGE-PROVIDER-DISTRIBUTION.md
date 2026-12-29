# Language Provider Distribution Matrix

The standalone CLI built from current source recognizes 24 language IDs and
ships no native grammars by default. For 23 languages, including Rust and Python,
[install individual packages](LANGUAGE-DOWNLOAD.md) or enable their
[native switches](#native-compatibility). YAML has extension recognition only.
Without a provider, code stays plain, single-file queries report an error and
[directory queries report omissions](#partial-directory-results).

## Historical fixture

LANG-003 used this offline fixture to exercise a second language after Rust.

| Language | Bundle identity | ABI | Compatibility | Missing/corrupt/incompatible fallback | Consumers |
|---|---|---:|---|---|---|
| Python | `offline-python-language-provider` `0.1.0` | WASM language ABI `1` | `talos-plugin` Bundle manifest + `talos_text::LanguageId::python` | Plain text; provider remains unavailable | Highlighting and shared symbol-provider context |

The fixture under `crates/talos-plugin/tests/fixtures/language-provider-python` is deliberately
offline and has no network or startup activation path. Its zero-result provider exercises the
safe plain-text fallback while validating the same Bundle and ABI boundary used by a real asset.
This fixture is separate from both the built-in parsers and the downloadable Python releases.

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
| `grammar_available` | A direct lookup succeeded in this build. A recognized extension alone does not imply a built-in grammar. |
| `builtin_operations` | Operations the built-in can attempt. Highlighting may return plain text. Symbol, import, definition and reference results are syntax candidates and can be empty. They cannot establish compiler-level resolution. |
| `download_id` | A recognized single-language package ID or `null`. The current [download targets](LANGUAGE-DOWNLOAD.md) include 21 packages at 0.1.0 and Rust and Python at 0.3.2. The released v0.12.0-preview.5 lists only `rust` and `python`. An ID alone says nothing about availability online, trust, installation or activation. |

The JSON object has `schema_version: 1`, `scope: "build"`, `operation_semantics: "attempt_only"`
and a `languages` array sorted by canonical ID. The text report shows each ID after the
`language.` prefix and uses `-` for empty aliases and absent download IDs. Custom providers can
declare other canonical IDs. This list neither selects a provider nor requests an installation.

Use [`/language` with a download name](LANGUAGE-DOWNLOAD.md#ask-in-the-tui) to compare
the actual session assignment with local installation evidence. A provider under a different
ID still owns the language after a failed call. A stopped provider requires a new session.
With no assignment, the panel reports whether built-in support is available. It can also offer a direct GitHub Release in a clean default profile.

## Native compatibility

To build the standalone CLI, run `cargo build --locked -p talos-cli`. The same
grammar set applies to `--no-default-features` and `--release`. Add a native
grammar for each language you want to keep available without an installed guest.

```sh
cargo build --locked --release -p talos-cli --features builtin-c,builtin-cpp
./target/release/talos diagnostics languages
```

To keep the previous Rust and Python defaults, build with
`--features builtin-rust,builtin-python`. Either switch works independently.
A new CLI build leaves saved language selections intact.

The other switches are `builtin-go`, `builtin-c`, `builtin-cpp`, `builtin-java`,
`builtin-kotlin`, `builtin-c-sharp`, `builtin-dart`, `builtin-swift`,
`builtin-bash`, `builtin-powershell`, `builtin-lua`, `builtin-php`,
`builtin-ruby`, `builtin-json`, `builtin-toml`, `builtin-sql`, `builtin-html`,
`builtin-css`, `builtin-markdown`, `builtin-javascript` and `builtin-typescript`.

C++ uses some of C’s highlighting queries, but `builtin-cpp` only
enables C++ parsing. A project with `.h` and `.hpp` files needs both switches.
Arborium builds extra parsers for embedded content. For example,
`builtin-markdown` also compiles HTML and TOML. To analyze standalone
`.html` and `.toml` files, enable their own switches or install their packages.
Likewise, TypeScript and HTML compile the JavaScript parser, which depends
on JSDoc. To analyze JavaScript files alongside TypeScript, use both
`builtin-javascript` and `builtin-typescript` or install the corresponding packages.

A selected provider takes priority over its built-in grammar.
To return to the native parser, remove that selection and start a new
session. For a single run without saved choices, pass `--no-saved-languages`
and omit explicit plugin and language arguments.

| Host | Behavior without an external selection |
|---|---|
| Standalone CLI and its TUI | Only the native grammars you enable at build time. |
| Desktop and the SDK’s `shared-composition`, `language-provider` or `managed-languages` features | All 23 native grammars. The CLI profile grants no permission to these hosts. |
| CLI built with Desktop, including `cargo build --locked --workspace` | Cargo combines features. Build the CLI separately to reproduce the standalone configuration. |

For a library using `talos-text`, `code-intelligence` provides the routing,
highlighting and symbol APIs without selecting a grammar. If you relied on it
for Rust or Python, enable `builtin-rust`, `builtin-python` or both on your
`talos-text` dependency. Use `builtin-compat` for all 23. The same rule applies
when `talos-tools` or `talos-plugin` enables code intelligence.
The default SDK does not opt into these grammars.
See [ADR-163](../decisions/163-go-language-distribution.md),
[ADR-165](../decisions/165-compiled-languages.md),
[ADR-166](../decisions/166-script-languages.md),
[ADR-168](../decisions/168-data-markup-languages.md),
[ADR-170](../decisions/170-javascript-typescript-languages.md) and
[ADR-171](../decisions/171-rust-python-native-options.md).

### Limits of the direct packages

The direct guests accept up to [256 KiB of source per call](https://github.com/wjhuang88/talos-plugins/blob/b81af3dbbcce7f91bb842a6152cbb1a33c065913/languages/guest/src/lib.rs#L81). Near that
limit the Rust and Python guests can return plain text or exhaust the
execution budget for reference and import queries. Use smaller inputs
or a native build without a guest selection for that language.

With no built-in grammar or selected provider, the text stays readable
and syntax queries are unavailable. A stopped guest keeps its route. A failed request never retries
against another provider. A separate guest can highlight a standalone block.
It does not add a parser to Markdown’s internal registry. Embedded captures
can differ, and overlapping spans can leave plain text. The TUI reserves
four slots for background highlighting. During a burst, code beyond that
capacity stays readable as plain text.

Syntax queries can miss real declarations. In the [comparison samples](../iterations/I429-compiled-languages.md#host-comparison),
C, C++, Kotlin and Dart had empty function outlines with both providers.
Java and C# methods matched a `method` filter. Swift listed the import but
missed the function. In the [script samples](../iterations/I431-script-languages.md#script-queries),
both providers returned empty outlines for Bash, PowerShell and Ruby.
Ruby still found two references to a method. Lua and PHP found the function
and its references. PHP also listed the import. A successful empty result
produces no omission notice.

In the [data and markup samples](../iterations/I433-data-markup-languages.md#data-and-markup-queries),
both providers listed an SQL column and found two references to the table.
CSS reported a class reference and two entries for one import. JSON, TOML,
HTML and Markdown returned empty results for all four queries. HTML scripts
and styles and Markdown fences can lose highlighting inside the host document.
Even a successful lookup can miss a definition. With 145 nested Markdown
block quotes, the guest reported an unavailable outline and a successful
empty definition lookup for the same input.

In the [JavaScript and TypeScript samples](../iterations/I437-javascript-typescript-languages.md#javascript-and-typescript-queries),
both providers found a named function and its references. A JavaScript
arrow function, a TypeScript interface and a declaration were missing
from the outlines. The TSX sample had two references but no definition.
One import statement can produce several rows. Overlapping native
highlights left some code plain even when the guest could color it.

In the [Rust and Python samples](../iterations/I438-rust-python-native-options.md#rust-and-python-queries),
both providers found a generic Rust function and a Python method. Both missed
a Python lambda definition. Two Python import statements produced six rows.
Native highlights can overlap even when the guest returns valid spans.

## Go builds

To restore native Go, run `cargo build --locked -p talos-cli --features builtin-go`
and check `language.go` on the resulting executable. Alternatively,
[add Go 0.1.0](LANGUAGE-DOWNLOAD.md#restore-go-offline) to the standalone
build. An installation leaves the build report unchanged.

## Installed languages

For direct releases, [add a language](LANGUAGE-DOWNLOAD.md#add-a-github-release) and restart the session. The [0.3.2 updates and 0.3.0 rollback](LANGUAGE-DOWNLOAD.md#update-or-roll-back-rust-and-python) are explicit and independent. All 23 portable ABI 2 guests share the CLI symbol and TUI highlighting routes below. No signed selection is needed. Read [precedence and removal](LOCAL-BUNDLES.md#direct-language-downloads) before switching sources.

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
  Unknown fences and aliases such as `rs` remain plain. Overlapping built-in captures
  can leave a block plain even when symbol lookup works.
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

Both 0.1.0 and 0.3.2 guests can return a successful `null` for a deeply nested
definition query. The host cannot distinguish this from
a miss. An outline for the same file may report an omission. Single-file
operations still report explicit failures directly. Permission denials,
invalid paths and file decoding retain their own behavior.

The additive `talos_text::SymbolProvider::try_find_symbol` method returns
`Result<Option<SymbolResult>, String>`. Existing implementations inherit a
single call to `find_symbol` wrapped in `Ok`. Override it to propagate an
explicit error. The original optional method remains available. The tool
helper `find_symbol_with_provider` now propagates that error to callers.
