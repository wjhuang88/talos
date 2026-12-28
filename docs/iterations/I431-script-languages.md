# I431 Choose language analysis for scripts

> Document status: Active
> Published plan date: 2026-12-29

[LANG-004-E2](../backlog/active/LANG-004-E2-script-languages.md)
· [#616](https://github.com/wjhuang88/talos/issues/616)
· [ADR-166](../decisions/166-script-languages.md)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | LANG-004-E2 separate Bash, PowerShell, Lua, PHP and Ruby grammars from the standalone CLI |
| Claimed At | 2026-12-29 |
| Source Issue | #616 |
| Governance Claim PR | #1572 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The maintainer directed continued retirement under #616. Require independent Agent review and a separate delegated merge decision on each verified head. |
| Implementation PR | Not started |
| Last Updated | 2026-12-29 |
| Handoff / Release Condition | Verify the installed merge per language and record its commit. Leave #616 and plugin #197 open. |

Both claim and activation take effect only on the reviewed [#1572](https://github.com/wjhuang88/talos/pull/1572) merge into main.

## Selection

Inventory on 2026-12-29 at `d24ed4aab` covers 421 numbered iteration
files. The [historical index](ITERATIONS-INDEX-pre-I170-closeout-2026-08-01.md)
records I001 through I007 as complete. Keep I164 and I404 paused,
defer I249, retain I277, I302 and I318 in Review and preserve I324's
Git decision block. No additional Blocked header. Leave I363, I424
and I430 with their actors. Reserve I428 for Search #1562. No overlap
with #1445, #1541 or #1570. Recheck owners, shared documents and
the target before merging.

[I425](I425-go.md#verified-merge) and [I429](I429-compiled-languages.md#verified-merge)
are complete. [Producer group 5](https://github.com/wjhuang88/talos-plugins/blob/b000f59deb5c3ceb26023785f9852d8e77e73aab/docs/tasks/language-migration.md#inventory-on-2026-12-27)
can use the existing direct selector while TypeScript remains available
for mixed projects. The #1535 claim covers coordination. Leave the
other eight releases, both previews, YAML and the final matrix under
#616. Leave shell execution and PowerShell tool behavior with their
existing owners.

## Execution plan

Work mode: Standard. Deferred validation tracker: None.

Deliver separate direct packages for Bash, PowerShell, Lua, PHP and
Ruby in the standalone CLI and TUI. Apply the [acceptance checks](../backlog/active/LANG-004-E2-script-languages.md#acceptance)
in the order below. Each step depends on the previous one.

| Step | Deliverable and verification | Recovery |
|---|---|---|
| A | From the effective claim, extend talos-plugin pins, CLI management and TUI consent. Check every refusal and offline reinstallation. | Retain the earlier profile and native controls. |
| B | Compare real guests with native analysis for every ID. Verify lifecycle, permission counts, mixed sessions and failure isolation. | Resolve unexplained differences before changing distribution. |
| C | Enable independent native options and verify the standalone and embedded builds. Compare sizes and actual recovery. | Retain any grammar that fails acceptance. |
| D | Update the guides and owners, review the complete patch, verify CI and install the merge. | Record any failing row here and resume at that row. |

Use a separate implementation branch after claim merge. Limit each
build to three jobs. Use Rust 1.99.0, locked tests, the language host
suite, both governance validators and `./scripts/release_preflight.sh`
including workspace tests. Require independent technical, API and
security review, CI on the candidate and a separate merge decision.
Recheck current ownership, feedback and the actual tree.

Use temporary profiles, local fixtures and public GitHub assets.
No paid services, personal configuration changes, guest production,
signed store changes, trust changes, tags or release. Retry transient
failures on unchanged inputs. Revalidate changed candidates. Append
evidence here, then synchronize the Story, derived views and #616.
Resume at the last verified commit.

## Script queries

Claim [#1572](https://github.com/wjhuang88/talos/pull/1572) took effect at
`1ba6451700b27f68020ee2f3d42d0cd96ad00b02`. Main CI 52334363038 was
cancelled when #1570 advanced main. The two dependent summaries failed
after cancellation. The unpublished install and acceptance patches
replayed byte for byte onto `f358b48bb`. Its standalone release matched
all 30 original controls, including every extension and four CLI modes.
An initial byte comparison stopped on different JSON indentation. Their parsed objects are identical.

[Producer receipt](https://github.com/wjhuang88/talos-plugins/issues/197#issuecomment-8140082511)
and [release list](https://github.com/wjhuang88/talos-plugins/blob/7535cd755d30e9a9dadf748322750de5853f81f0/docs/releases/languages-0.1.0.json)
with SHA-256 `0aa7ddb097a1d8e47998eda5474ab5e0ba2119f9afcf1e61731de926a9b4b523`.
`0d0312aa0` adds five direct 0.1.0 entries without changing the signed
selector. Checked all 13 such archives, their modules and the download
table against that list. Each new guest has a single `language.<id>`
1.0.0 capability, schema 3, ABI 2, host and symbol protocols 1.
Public release evidence grants no Talos publisher trust.

`8650c0ee4` adds the [installed samples](../../crates/talos-cli/src/bundle/direct/acceptance.rs)
and [permission controls](../../crates/talos-cli/tests/installed_language_permissions.rs).
Before removing native grammars we exercised the 15 checked archives
in one profile, then the extracted modules with the production Agent.
Each allow decision called the tool once. Each denial called it zero
times. Both exact tests passed. The command monitor stopped during
the permission test and the baseline build. The independent service
logs recorded the passing test name and final success marker, plus
the release binary hash before the JSON comparison.

Counts below are outline rows, definition hits, references and imports.
Native and selected providers agreed on all four counts.
The spans column gives raw native captures and validated guest spans.
The query strings use `Probe` except for Ruby’s `probe`.

| Language | Outline | Definition | References | Imports | Spans | TBND bytes | Module bytes |
|---|---:|---:|---:|---:|---:|---:|---:|
| Bash | 0 | 0 | 0 | 0 | 4 / 4 | 516,212 | 2,597,006 |
| PowerShell | 0 | 0 | 0 | 0 | 5 / 5 | 436,449 | 2,264,010 |
| Lua | 1 | 1 | 2 | 0 | 20 / 14 | 371,720 | 1,233,344 |
| PHP | 1 | 1 | 2 | 1 | 9 / 9 | 445,063 | 2,234,640 |
| Ruby | 0 | 0 | 2 | 0 | 21 / 12 | 486,627 | 3,312,816 |

The native Lua and Ruby spans failed strict validation. No visual
parity claim. Additional samples covered Bash functions, PowerShell
parameters, a local Lua module, a PHP class with surrounding HTML and
a Ruby method. Both PHP providers found two outline rows in the mixed
sample. Neither Lua provider listed the `require` as an import.

A Bash check initially expected a `sh` fence to dispatch. [ADR-121](../decisions/121-explicit-language-routing.md)
and the [TUI eligibility check](../../crates/talos-tui/src/highlight.rs)
require canonical spelling. In separate terminals `.bash`, `.sh` and
`.zsh` dispatched all four symbol operations. Only the `bash` fence
dispatched a highlight. Neither alias is an install name.

### Installation and boundaries

With native grammars still present the loopback host comparison
covered 46 sessions, 268 tool calls and 224 guest dispatches.
Print, pipe, inline and RPC checked Bash with PowerShell, the other
three together and all five with TypeScript. The previous binary
ignored new files and still used the earlier ten. Explicit directories
in both orders, an unrelated explicit Rust selection, saved opt-out,
disabled and removed policy, damage, partial repair, independent
removal and offline recovery preserved unrelated choices.

The CLI refused malformed, truncated, changed and mismatched archives,
links, shared writable files, directories, pipes, policy conflicts and
contended writes. Existing files survived. With a native grammar the
private panel required **E**. Each skip, retry, cancellation and
confirmed GitHub download sent zero requests to the model. Checked
the resulting file and that the running session kept its old choice.
With five or six guest fences in one delta the [four background slots](../../crates/talos-tui/src/app_stream.rs)
initially served four. Smaller batches exercised every selection.

### Standalone builds

`aa1f9b709` gives each grammar an independent native switch.
Compared 48 configurations with `cargo tree --locked --offline -e normal --format '{p}|{f}'`
across CLI, Desktop, runtime, text, TUI, tools, plugin, Test Kit, MCP
and workspace. Only the five grammar crates changed membership.
Checked registered features separately from transitive dependencies.
The standalone debug CLI reported 24 IDs, 10 native grammars and 15
download IDs. The SDK composition features and Desktop kept the five.
YAML still has no standalone grammar.

An external Rust client linked first against the standalone libraries,
then against `talos-runtime/language-provider,talos-runtime/shared-composition`
with `LanguageProviderHost`. The first client returned plain text and
unavailable queries before selection. The second retained native support.
Both reproduced the guest counts above, refused oversized calls, handled
the next simple input, and stopped serving the selected language after
revocation. TypeScript stayed available. Markdown fences had 9 to 12 raw
captures without embedded grammars and 14 to 33 with them. Neither set
passed strict span validation. Selecting a guest for that language left
the separate Markdown captures unchanged.

At 145 nested pairs of parentheses, native and guest outlines gave
an explicit file error or a directory omission. The five guest definition
lookups returned empty results without the native omission notice.
A Rust client read the actual TBND modules and repeated simple, deep
and simple requests. All five deep outline responses said
`parse budget exceeded`. The definition responses were successful
`null` values. The simpler requests still worked. Keep this
[known limitation](../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md#partial-directory-results)
under #616. No other provider retries the failed call.

The additional TUI regression in `350d95fdf` passed in both standalone
and `talos-text/builtin-bash` builds after formatting the new list.
The focused suite passed 42 bundle, 11 language routing, four diagnostic
and download, and seven compatibility panel tests. The identity suite
passed without code intelligence, with code intelligence and with
`builtin-compat`. Focused Clippy checks used `-D warnings`.
