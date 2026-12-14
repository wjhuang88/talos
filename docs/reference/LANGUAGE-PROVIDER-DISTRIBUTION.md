# Language Provider Distribution Matrix

This matrix records the first post-Rust provider distribution path required by LANG-003.
Providers are verified offline Bundles and are never downloaded or activated implicitly.

| Language | Bundle identity | ABI | Compatibility | Missing/corrupt/incompatible fallback | Consumers |
|---|---|---:|---|---|---|
| Python | `offline-python-language-provider` `0.1.0` | WASM language ABI `1` | `talos-plugin` Bundle manifest + `talos_text::LanguageId::python` | Plain text; provider remains unavailable | Highlighting and shared symbol-provider context |

The fixture under `crates/talos-plugin/tests/fixtures/language-provider-python` is deliberately
offline and has no network or startup activation path. Its zero-result provider exercises the
safe plain-text fallback while validating the same Bundle and ABI boundary used by a real asset.
Static parser dependencies remain part of the existing default build; the provider fixture is a
separately distributed asset and must not be counted as a default parser footprint.

## Explicit TUI language selection

Build the host from source and supply [trusted development directories](../../plugins/README.md#use-both-directories).
The [independent producer](https://github.com/wjhuang88/talos-plugins) builds each guest separately.
The original full-checkout build remains available for compatibility testing. The commands here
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

- Use `/plugins` to inspect the current WASM packages and explicit inputs by package identity.
  A package listing alone cannot tell you whether an operation succeeded.
- `find_symbol`, `find_references`, `list_symbols` and `list_imports` share the renderer's
  language selection. File extensions remain case-sensitive. Use canonical code fences.
  Unknown fences and aliases such as `rs` remain plain. TypeScript and Go keep their built-in
  behavior unless explicitly assigned. Some built-in captures overlap, so a block may render
  as plain text even when symbol lookup works.
- Duplicate assignments reject the entire setup. Remove the extra `--plugin` or rebuild the
  development package with its canonical declaration. Never edit a signed package in place.
- A selected provider that stops, times out or returns invalid data keeps its assignment.
  Failed highlighting preserves the source. A definition scan may omit a match, and another
  symbol query may report an error, including for a mixed directory. The host never retries
  that source with a different provider. Other languages remain available.
- If one package supplies a tool and a language, a tool error or cancellation after admission
  stops that package's language provider too. Start a new session with a working package to
  use that language provider again.
- A failed preparation leaves the active session usable. After shutdown begins, a failed
  handoff leaves language calls unavailable. Resume a session or start a new one after fixing
  the inputs. A successful switch replaces the selection for both consumers together.

Print and inline modes retain their existing built-in symbol behavior. Desktop and the SDK
keep their existing interfaces. No default grammar has been removed. The historical ABI 1
fixture above remains a compatibility check.
