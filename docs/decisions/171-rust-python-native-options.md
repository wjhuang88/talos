# ADR-171 Native Rust and Python options

Accepted on merge of [#1598](https://github.com/wjhuang88/talos/pull/1598) for [LANG-004-E6](../backlog/active/LANG-004-E6-rust-python-native-options.md)
and [I438](../iterations/I438-rust-python-native-options.md) under [#616](https://github.com/wjhuang88/talos/issues/616).

## Context

[I432](../iterations/I432-rust-python-releases.md#verified-merge)
made both [official releases](https://github.com/wjhuang88/talos-plugins/blob/10127a8a533fd6d86bf5ecf0a44cc06b5a159bc7/docs/releases/languages-0.3.2.json) available separately.
[I437](../iterations/I437-javascript-typescript-languages.md#verified-merge)
left Rust and Python as the last native defaults in the standalone CLI.
The `code-intelligence` feature currently includes both. A host needs
the routing and syntax APIs even when no grammar was compiled in.

## Decision

Refine [ADR-076](076-language-provider-default-distribution-policy.md)
and the native defaults in [ADR-167](167-rust-python-releases.md)
for the standalone CLI and TUI. Apply the [acceptance checks](../backlog/active/LANG-004-E6-rust-python-native-options.md#acceptance)
to each language before changing its default. Preserve the registry,
file extensions, spelling rules and tool permissions.

| Language | Extension | Explicit release | Native recovery |
|---|---|---|---|
| Rust | `.rs` | `talos bundle add rust` | `builtin-rust` |
| Python | `.py` | `talos bundle add python` | `builtin-python` |

Enable each native grammar only with its corresponding feature on
`talos-cli` or `talos-text`. A caller that depends on native behavior
through `talos-text/code-intelligence` must add the desired feature.
Keep both in `talos-text/builtin-compat`. Preserve all 23 grammars for
Desktop and the existing SDK compatibility features. Public Rust
signatures, protocol versions and stored formats stay unchanged.

## Migration and recovery

An ordinary standalone build can have zero native grammars. Keep the
24 known IDs and 23 explicit downloads. Route a matching selection
through the existing checks. Without a provider, preserve plain text,
return an unavailable result for a file and report omissions in mixed
queries. A stopped assignment remains unavailable in that session.
Changing the selection requires a new session. Never dispatch a failed
request through a second provider.

Keep the exact 0.3.2 and local 0.3.0 checks, signed previews, explicit
overrides, disabled choices and rollback of [ADR-167](167-rust-python-releases.md).
A user may restore a reviewed archive with `--from-file`, install
from GitHub explicitly or build with one or both native features.
A selected guest can see matching source and incurs first-use cost.
No automatic downloads, index lookup, provider update, broadened
permissions or publisher trust. Keep YAML recognition only. I438 left
the TOOL-008 size target open. The later [CLI size amendment](172-language-distribution-footprint.md#cli-size-amendment)
withdrew that target.
