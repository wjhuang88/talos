# I437 Choose JavaScript and TypeScript analysis

> Document status: Active
> Published plan date: 2026-12-29

[LANG-004-E5](../backlog/active/LANG-004-E5-javascript-typescript-languages.md)
· [#616](https://github.com/wjhuang88/talos/issues/616)
· [ADR-170](../decisions/170-javascript-typescript-languages.md)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | LANG-004-E5 separate JavaScript and TypeScript analysis from the standalone CLI |
| Claimed At | 2026-12-29 |
| Source Issue | #616 |
| Governance Claim PR | #1594 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The maintainer directed continued retirement under #616 after publication of the individual packages. Require independent Agent review and a separate delegated merge decision on each verified head. |
| Implementation PR | Not started |
| Last Updated | 2026-12-29 |
| Handoff / Release Condition | Verify each distribution decision, installed recovery and mixed results. Leave #616 and plugin #197 open. |

Both claim and activation take effect only on the reviewed [#1594](https://github.com/wjhuang88/talos/pull/1594) merge into main.

## Selection

Inventory on 2026-12-29 at `f3a87ddfe` covers 428 numbered iteration
files. The [historical index](ITERATIONS-INDEX-pre-I170-closeout-2026-08-01.md)
marks I001 through I007 complete. Leave I164 and I404 paused,
defer I249 and retain I277, I302, I318 and I434 in Review. I324
remains active with its Git decision block. No separate Blocked
header. Leave I363, I424, I435 and I436 with their current actors.
None of the four open PRs (#1445, #1541, #1588 and #1589) claims
these languages. Keep signed store lock work with I404. Recheck
shared indexes and ownership at merge.

[I433](I433-data-markup-languages.md#verified-merge) left four native
grammars in the standalone CLI. JavaScript and TypeScript are the
last two of the original 21 languages with [0.1.0 releases](https://github.com/wjhuang88/talos-plugins/issues/197#issuecomment-8140082511).
Preserve the native comparisons from [I370](I370-explicit-language-routing.md)
in compatible builds. Keep Rust, Python, YAML and the final matrix
under #616. Claim #1535 covers coordination.

## Execution plan

Work mode: Standard. Deferred validation tracker: None.

Deliver separate 0.1.0 packages for JavaScript and TypeScript through the standalone CLI and TUI. Follow the [acceptance checks](../backlog/active/LANG-004-E5-javascript-typescript-languages.md#acceptance)
in order. Begin implementation on a separate branch after claim merge.

| Step | Deliverable and verification | Recovery |
|---|---|---|
| A | Check both public inputs. Extend direct offers, CLI management and private consent. Exercise refusal and offline restoration. | Keep native controls and previous files. |
| B | Verify query and highlight results, aliases, JSX, TSX, lifecycle, mixed routing, permission counts and limits. | Resolve unexplained differences before changing defaults. |
| C | Test the native switches individually and together. Compare default, reduced, release and embedded configurations. | Retain any grammar that fails its checks. |
| D | Update the guides and owners. Review the full diff and install the verified merge. | Record failed checks here and resume at the first pending row. |

Use Rust 1.99.0 and three build jobs per target. Run locked checks,
the installed language suite, both governance validators and
`./scripts/release_preflight.sh` including workspace tests. Require
independent technical, API and security review, CI on the submitted
head and a separate merge decision. Recheck current ownership,
feedback and the merge tree.

Use temporary profiles, local fixtures and public GitHub assets. No
personal configuration changes, paid services, guest production, trust
changes, tags or release. Retry transient failures with unchanged
inputs and revalidate changed candidates. Record the results here,
then update the Story, derived views and #616. Resume from the last
verified commit.

## JavaScript and TypeScript queries

Claim [#1594](https://github.com/wjhuang88/talos/pull/1594) took effect at `6c9b4bf90`.
The [direct pins](../../crates/talos-plugin/src/signed/download/direct.rs)
and [installed tests](../../crates/talos-cli/src/bundle/direct/acceptance.rs)
use the [0.1.0 release list](https://github.com/wjhuang88/talos-plugins/blob/7535cd755d30e9a9dadf748322750de5853f81f0/docs/releases/languages-0.1.0.json)
from [plugin #197](https://github.com/wjhuang88/talos-plugins/issues/197#issuecomment-8140082511).
Checked the GitHub release and asset statements, original IDs, lengths,
archive and module digests, schema 3, ABI 2, protocol 1 and single
capability for each package. Direct delivery grants no publisher trust.

| ID | Release | Asset | Archive bytes | WASM bytes |
|---|---:|---:|---:|---:|
| `javascript` | 500288850 | 955882095 | 403,965 | 1,592,541 |
| `typescript` | 500289102 | 955883249 | 478,895 | 2,627,960 |

For each input, the four counts show outline entries, a definition
of `Probe` (1 if found), references and import rows. The last two
columns count raw highlight spans before rendering.

| Input | Native and guest counts | Native spans | Guest spans |
|---|---|---:|---:|
| JavaScript function with a default import | 1, 1, 2, 2 | 25 | 15 |
| JSX | 1, 1, 2, 2 | 29 | 21 |
| JSDoc and Unicode | 1, 1, 2, 0 | 23 | 18 |
| Arrow function with a renamed import | 0, 0, 2, 5 | 35 | 28 |
| JavaScript view | 1, 1, 2, 1 | 33 | 28 |
| JavaScript class | 1, 1, 2, 1 | 29 | 25 |
| TypeScript function with a named import | 1, 1, 2, 4 | 57 | 18 |
| TSX function returning `JSX.Element` | 0, 0, 2, 2 | 68 | 20 |
| Generic function | 1, 1, 2, 5 | 81 | 33 |
| Interface | 0, 0, 0, 1 | 29 | 16 |
| TSX component | 1, 1, 1, 4 | 89 | 35 |
| Namespace declaration | 0, 0, 1, 0 | 57 | 23 |

All 12 native samples contained overlapping captures. Each guest
returned disjoint spans that passed [UTF-8 and ordering checks](../../crates/talos-text/src/lib.rs).
The TUI can display the original source in plain text for the native
samples. An empty range is valid. The two TSX samples each contained
two such native ranges. A syntax query can miss declarations and
return several rows for a single import. Keep these limitations
visible. No change to parsing, rendering or validation.

### Before changing the default

`38758031a` added the two 0.1.0 offers with all four native languages
still present. `d8099b4b3` exercised the installed packages and the
production permission controller. Allowed calls reached the tool once
and denied calls never reached it. Confirmed that a stopped TypeScript
selection stays unavailable with a native parser present. A separate
Python selection continued to work. With only Rust and Python guests
selected in either order, native TypeScript remained available after
the first selected guest stopped.

Compared CLI results with the previous standalone host on GNU and
musl. Used 21 pairs of sessions per platform, including all five extensions,
both ordinary functions in print, pipe, inline and RPC modes, plus
the JSX and TSX samples above. In a PTY only the canonical
`javascript` and `typescript` fences reached the selected highlighter.
Neutral identifiers accept `js`, `jsx`, `ts` and `tsx`. The `.mjs`
extension selects JavaScript and `mjs` stays a separate neutral ID.

An optional strict Clippy run over all CLI test targets reported
`useless_concat` in `i340_provider_admission.rs` and `unwrap_used` in
`bundle/transport/tests/github.rs`. Compared the two test diagnostics
with `f3a87ddfe` using the same compiler and features. Both were
unchanged. Strict checks for the binary and the three affected
integration test targets passed.

### Native registration

`8bcb1dd1f` made each native grammar optional for the standalone CLI.
Compared 64 dependency configurations across standalone, library,
Desktop and combined workspace builds using `cargo tree --locked -e normal`.
Checked the actual CLI report and every individual switch in
`talos-text`. The 24 recognized IDs now have 23 direct targets.
Rust and Python remain native by default. YAML still has no grammar.

| Standalone CLI feature | JavaScript registered | TypeScript registered | Related compiled parsers |
|---|---|---|---|
| Neither | No | No | None in the default build |
| `builtin-javascript` | Yes | No | JavaScript and JSDoc |
| `builtin-typescript` | No | Yes | TypeScript, JavaScript and JSDoc |
| Both | Yes | Yes | TypeScript, JavaScript and JSDoc |
| `builtin-html` alone | No | No | HTML also builds JavaScript and JSDoc |
| `builtin-markdown` alone | No | No | The HTML dependency brings in JavaScript and JSDoc |

A combined Desktop and CLI build kept all 23 grammars. Rebuilding
the CLI separately restored the two. An external Rust client checked
the standalone libraries and the SDK with `language-provider` and
`shared-composition`. Both returned the expected selected results,
rejected oversized source, accepted the next small request, retained
Rust after revocation and left Markdown's handling of nested code
unchanged. The SDK retained both native grammars.

Three `cargo xwin check --locked --tests` runs for
`x86_64-pc-windows-msvc` covered the five affected crates and the runtime, CLI acceptance features and the full set of CLI switches.
Native Windows execution belongs to CI.
