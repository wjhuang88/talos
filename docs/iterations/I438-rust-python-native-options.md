# I438 Choose Rust and Python analysis

> Document status: Active
> Published plan date: 2026-12-30

[LANG-004-E6](../backlog/active/LANG-004-E6-rust-python-native-options.md)
· [#616](https://github.com/wjhuang88/talos/issues/616)
· [ADR-171](../decisions/171-rust-python-native-options.md)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | LANG-004-E6 make native Rust and Python analysis optional in the standalone CLI |
| Claimed At | 2026-12-30 |
| Source Issue | #616 |
| Governance Claim PR | #1598 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The maintainer directed continued retirement under #616 after publication of the individual packages. Require independent Agent review and a separate delegated merge decision on each verified head. |
| Implementation PR | Not started |
| Last Updated | 2026-12-30 |
| Handoff / Release Condition | Verify each distribution decision, installed recovery and mixed results. Leave #616 and plugin #197 open. |

Both claim and activation take effect only on the reviewed [#1598](https://github.com/wjhuang88/talos/pull/1598) merge into main.

## Selection

Inventory on 2026-12-30 at `bab622b17` covers 429 numbered iteration files.
The [historical index](ITERATIONS-INDEX-pre-I170-closeout-2026-08-01.md)
marks I001 through I007 complete. Leave I164 and I404 paused,
I249 planned and I277, I302 and I318 in Review. I324 remains active
with its Git decision block. No separate Blocked header. Retain I363,
I424, I435 and I436 with their existing owners. The three open PRs
cover signed store locks (#1445), Vertex (#1541) and Search records
(#1596). None owns these native defaults. Recheck the shared indexes
and open work on the current main revision before merge.

[I437](I437-javascript-typescript-languages.md#verified-merge) left Rust and Python
as the last native defaults. [I432](I432-rust-python-releases.md#verified-merge)
verified 0.3.2 selection and offline preview recovery. Preserve both
and maintain the mixed-provider controls. Claim #1535 covers coordination.

## Execution plan

Work mode: Standard. Deferred validation tracker: None.

Deliver independent Rust and Python build options and installed analysis in the standalone CLI and TUI. Follow the [acceptance checks](../backlog/active/LANG-004-E6-rust-python-native-options.md#acceptance)
in order. Begin implementation on a separate branch after claim merge.

| Step | Deliverable and verification | Recovery |
|---|---|---|
| A | Check both public inputs. Verify direct and preview recovery, explicit and saved choices, private consent and offline behavior. | Keep native controls and previous files. |
| B | Verify query and highlight results, aliases, declarations, imports, lifecycle, mixed routing, permission counts and limits. | Resolve unexplained differences before changing defaults. |
| C | Test both native switches separately and together. Compare zero native grammars, release and embedded configurations. | Retain any grammar that fails its checks. |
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

## Rust and Python queries

[Claim #1598](https://github.com/wjhuang88/talos/pull/1598) took effect at `2ec1599fb`.
The previous CLI at `4f3a8400c` has the same executable sources.
Compared its native results on x86-64 Linux GNU and musl with the two
[0.3.2 releases](https://github.com/wjhuang88/talos-plugins/blob/10127a8a533fd6d86bf5ecf0a44cc06b5a159bc7/docs/releases/languages-0.3.2.json)
from [plugin #205](https://github.com/wjhuang88/talos-plugins/issues/205#issuecomment-8182995830).
Checked archive and module sizes and SHA-256 against the manifest.
Each 0.3.0 archive has a different digest and contains the same ABI 2
module as the corresponding 0.3.2 package. The [direct pins](../../crates/talos-plugin/src/signed/download/direct.rs)
and signed preview choices stay separate.

| ID | Release | Asset | Archive bytes | WASM bytes |
|---|---:|---:|---:|---:|
| `rust` | 501188030 | 959726963 | 535,922 | 3,304,357 |
| `python` | 501188468 | 959728681 | 430,942 | 1,721,507 |

The four counts show outline entries, definitions of `probe`, references
and import rows. The last two columns count raw highlight spans.
The native and 0.3.2 symbol results matched on these inputs.

| Input | Query counts | Native spans | Guest spans |
|---|---|---:|---:|
| Rust function with a `use` declaration | 2, 1, 2, 1 | 19 | 14 |
| Rust generic function with a trait bound | 2, 1, 2, 1 | 47 | 35 |
| Rust method on a unit struct | 2, 1, 1, 0 | 32 | 28 |
| Rust macro definition and invocation | 2, 1, 2, 0 | 25 | 15 |
| Rust async function in a module | 2, 1, 2, 0 | 25 | 20 |
| Rust Unicode parameter and format string | 2, 1, 2, 1 | 37 | 30 |
| Python function with a module import | 1, 1, 2, 1 | 13 | 8 |
| Decorated async Python function | 1, 1, 2, 2 | 30 | 22 |
| Python instance method with an f-string | 2, 1, 2, 0 | 21 | 15 |
| Two Python imports with aliases | 1, 1, 2, 6 | 21 | 18 |
| Python lambda assignment | 0, 0, 2, 0 | 11 | 8 |
| Python Unicode parameter and docstring | 1, 1, 2, 0 | 14 | 12 |

Ran both simple functions through print, pipe, inline and RPC with native
grammars, regular packages, development directories and local 0.3.0
archives. Ran the ten other inputs in print mode with native and 0.3.2
providers. Each platform produced the same 208 results across 52 sessions
with 136 guest dispatches. Neither provider found the lambda definition.
The six import rows represent two source statements.

All 12 guest outputs passed [span validation](../../crates/talos-text/src/lib.rs).
Ten native outputs contained overlapping captures. Only the simple Rust
function and the Rust async function passed. The native Unicode Rust sample
also included an empty range, which is legal. The TUI can show plain text
for overlapping output. These checks establish no visual equivalence.
