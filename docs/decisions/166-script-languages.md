# ADR-166 Separate distribution for script language analysis

Accepted on merge of [#1572](https://github.com/wjhuang88/talos/pull/1572) for [LANG-004-E2](../backlog/active/LANG-004-E2-script-languages.md)
and [I431](../iterations/I431-script-languages.md) under [#616](https://github.com/wjhuang88/talos/issues/616).

## Context

The [first eight direct releases](../iterations/I429-compiled-languages.md#verified-merge)
demonstrated offline recovery and individual native options. The next
five [published guests](https://github.com/wjhuang88/talos-plugins/issues/197#issuecomment-8140082511)
analyze source text. A script extension or fence alias can select
analysis without selecting an interpreter. Shell tools, operating
system command handling and user consent for execution must not change.

## Decision

Apply [ADR-163](163-go-language-distribution.md) per row. Refine
[ADR-076](076-language-provider-default-distribution-policy.md) for a
standalone grammar only when its [acceptance checks](../backlog/active/LANG-004-E2-script-languages.md#acceptance)
pass. Preserve the [current identities](../../crates/talos-text/src/languages.rs).

| Direct ID | Extensions | Analysis to compare |
|---|---|---|
| `bash` | bash, sh, zsh | Functions, calls and both fence aliases |
| `powershell` | ps1 | Functions, parameters and commands |
| `lua` | lua | Local modules and functions |
| `php` | php | Imports, methods and embedded markup |
| `ruby` | rb | Requires, lower-case names and methods |

Offer each package through explicit CLI selection and private terminal
confirmation. Extend the non-exhaustive direct API. Use the exact
[0.1.0 pins](https://github.com/wjhuang88/talos-plugins/blob/7535cd755d30e9a9dadf748322750de5853f81f0/docs/releases/languages-0.1.0.json)
for archive and module length and SHA-256. Require a single
`language.<id>` 1.0.0 guest with schema 3, ABI 2, host protocol 1 and
symbol protocol 1. Check the local copy identically. Preserve profile
format, operator exclusions, explicit priority and the final write
check. Keep the signed selector limited to Rust and Python. No implicit
download, automatic updates or new publisher trust.

## Consequences

The user must select a separate package or native build for each
retired grammar and restart after changes. Selected guests can receive
matching source. Without a provider, retain plain text and explicit
unavailability, including partial directory results. Never retry
a failed request with a different provider. Keep consumer limits and
report any false negatives, missing embedded highlights and first-use
costs. An installed guest cannot add native Markdown captures.

Retain native Desktop and SDK composition. Check combined builds and
each recovery switch. Older hosts ignore the new files. Stop removing
defaults where evidence is insufficient. Revisit other ownership and
cost decisions separately under #616 and TOOL-008.
