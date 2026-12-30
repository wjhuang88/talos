# I442 Render overlapping native highlights

> Document status: Review
> Published plan date: 2026-12-30
> Planned objective: Resolve duplicate and nested native captures and verify the migration contract.
> MVP deliverable: Render Python function names in a native TUI without losing source text or accepting malformed guest output.

[LANG-004-G](../backlog/active/LANG-004-G-native-language-highlights.md)
· [#616](https://github.com/wjhuang88/talos/issues/616)
· [ADR-173](../decisions/173-native-language-highlights.md)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | LANG-004-G normalize overlapping native highlights and verify the language migration requirements |
| Claimed At | 2026-12-30 |
| Source Issue | #616 |
| Governance Claim PR | #1612 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The maintainer requested completion of #616 after I439. Require independent Agent review and a separate delegated merge decision on each verified head. |
| Implementation PR | Not started |
| Last Updated | 2026-12-30 |
| Handoff / Release Condition | Verify native rendering, strict guest handling and the #616 acceptance checklist on main before closing this child. |

Claim and activation took effect in [#1612](https://github.com/wjhuang88/talos/pull/1612) at `8400a58db`.

## Selection

The 2026-12-30 inventory at `84a58e8ec` covers 432 numbered
iteration files. The [historical index](ITERATIONS-INDEX-pre-I170-closeout-2026-08-01.md)
marks I001 through I007 complete. Retain I164 and I404 as paused.
Defer I249 in Planned. Leave I277, I302 and I318 in Review.
Keep I324 active with its Git decision block, I363 in progress and
I424 active with their existing owners. No separate Blocked header.
Open PRs cover signed store locks (#1445), Vertex (#1541), Git approval
(#1605) and a Search claim for I441 (#1606). Recheck the shared
indexes and ownership before merging.

The migration through [I439](I439-language-distribution-footprint.md#verified-merge)
is complete. Select the [remaining native capture work](../decisions/121-explicit-language-routing.md)
under [LANG-004](../backlog/active/LANG-004-language-provider-composition-migration-closure.md#delivery-sequence-for-616).
Parent claim #1535 covers coordination.

## Execution plan

Work mode: Standard. Deferred validation tracker: None.

Follow the [acceptance tests and exclusions](../backlog/active/LANG-004-G-native-language-highlights.md#acceptance).
Start a separate implementation worktree at the effective claim or later.
Each step depends on the previous one. Save logs and the last checked
commit outside the worktree. Resume at the first unmet check.

| Step | Deliverable and gate | Recovery |
|---|---|---|
| A | Compare the original native results with the documented samples. Require a failing regression on the baseline. | Identify the actual overlapping ranges before changing the adapter. |
| B | Normalize only native captures and exercise the TUI and malformed inputs. Compare feature graphs, no-grammar and compatibility builds. | Keep the source readable. Reject unsafe results and investigate any lost valid capture. |
| C | Verify installed and explicit routes, run host acceptance and publish the guide and issue checklist. | Record any unsupported case with its actual owner. Keep #616 open for unmet migration requirements. |
| D | Review the staged diff, run both governance validators and locked preflight, check native CI and verify the merged result. | Keep failures in Review. Recheck feedback, ownership, the reviewed revision and merge tree before any new decision. |

Use Rust 1.99.0 and locked Cargo checks, tests, Clippy and
`./scripts/release_preflight.sh`. Use isolated profiles and local copies
of the reviewed packages. Run large builds sequentially with three
Cargo jobs and a 12 GiB memory limit within this session. The maintainer
requested completion of #616. Use the repository PR and CI workflow
with an independent technical, API and security assessment and a separate
delegated merge decision. No new paid service, destructive operation,
publication, user profile, root README or plugin repository change.

Keep the earlier distribution measurements tied to their revisions.
Update the Story, iteration, parent and derived views in that order.
Report results in #616. Keep remaining release and query limitations
visible in the [guide](../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md).

## Native and external results

[Claim #1612](https://github.com/wjhuang88/talos/pull/1612) took effect
at `8400a58db74cf2bf6b32fac1b50f504d3dead3c2`. Both
[PR](https://github.com/wjhuang88/talos/actions/runs/52701352718) and
[main](https://github.com/wjhuang88/talos/actions/runs/52702494699)
passed. The draft hit a missing Issue registration resolved independently
in [#1613](https://github.com/wjhuang88/talos/pull/1613).

### Native captures

Before changing the adapter, ran the new
[TUI regression](../../crates/talos-tui/src/highlight.rs) on Linux x86-64
with Rust 1.99.0. It failed with both Python lines entirely uncolored.

```sh
cargo test --locked -p talos-tui --lib --features talos-text/builtin-compat \
  highlight::tests::native_function_colors_preserve_the_source -- --exact
```

For `def myfunction():\n    pass`, Arborium 2.18.2 returned
`keyword` at 0..3 and 22..26. It returned `function` and `variable`
at 4..14 with pattern indexes 8 and 0. The
[adapter](../../crates/talos-text/src/native_highlights.rs) now resolves
the name to `function`. The same test then recovered the original text
and the expected keyword and function colors in Python, Rust, JavaScript
and TypeScript. The native budget is an elapsed-time check after parsing
and after conversion. It cannot interrupt a dependency mid-call.

The [unit tests](../../crates/talos-text/src/native_highlights.rs) cover
both input orders, nesting, partial overlap, malformed UTF-8 boundaries,
invalid ranges, empty input, zero-width captures next to plain gaps,
multiple trailing newlines and guest rejection. A zero-width capture
must never remain active over the next gap. Arborium trims line feeds
when flattening, so a native span crossing the last visible character
needs its endpoint preserved. Valid native results retain even empty
ranges and specific capture names. The guest decoder and consumer
validation are unchanged.

In a temporary Rust consumer linked to the locked compatibility build,
checked raw `highlight_spans` and the public `BuiltinHighlighter` on 49
inputs. Reused the 12 [web](I437-javascript-typescript-languages.md#javascript-and-typescript-queries)
and 12 [Rust and Python](I438-rust-python-native-options.md#rust-and-python-queries)
inputs. For those 24, the raw native rows and current guest responses
matched the earlier records. Added one sample for each of the 19 other
grammars and six cases covering ADR-121, a Unicode f-string, CRLF Rust,
a JavaScript template, HTML with a script and style, and a Markdown
fence. YAML stayed unavailable.

| Inputs | Previously valid | Valid with at least one nonempty range after conversion |
|---|---:|---:|
| 12 JavaScript and TypeScript | 0 | 12 |
| 12 Rust and Python | 2 | 12 |
| 19 other grammars | 6 | 19 |
| 6 additional cases | 0 | 6 |

All eight originally valid outputs were identical after conversion.
A valid range does not guarantee a palette entry or an embedded parser.
The [per-language test](../../crates/talos-text/tests/language_identity.rs)
checks each selected grammar on its own fixture and plain output on
each absent grammar.

### Build and routing checks

Compared sorted `cargo tree --locked --offline -e normal --prefix none
--format '{p}|{f}'` records before and after the change for 30 builds.
These cover the CLI default, all 23 together, each of 23 individually,
`talos-text` with and without code intelligence, TUI, Desktop and the
shared SDK with language support. Package versions and enabled features
matched in each pair. Only the two direct edges to already resolved
libraries changed in each applicable lock. The [text boundary](../../scripts/validate_text_boundary.py)
and its four self-tests passed.

Use a disposable host profile. Set `TALOS_LANGUAGE_BUNDLE_ROOT` to
the parent of the verified 0.3.2 `rust/` and `python/` directories.

```sh
cargo test --locked -p talos-text --features builtin-compat,wasm-provider
cargo test --locked -p talos-tui --lib --features talos-text/builtin-compat highlight::tests::
cargo test --locked -p talos-cli --features plugin-acceptance,talos-text/builtin-compat \
  --bin talos language_routing::integration::
```

The suites passed 39, 7 and 10 tests respectively. The two real
guests ran in both argument orders, with native TypeScript and Go
controls before and after stopping the first guest. The default CLI
and `--no-default-features` passed nine routing tests each. The
text-only, code-intelligence-only and WASM-only checks, standalone
TUI, language diagnostics and download tests passed.

The optional BrowserHost workspace, outside the language builds,
failed an extra locked tree check on the original claim and the candidate.
Its lock still lists the `talos-agent` edge to `talos-memory` removed in
[`fa942d08d`](https://github.com/wjhuang88/talos/commit/fa942d08d34e178de2bf1c18074bb76e39d45cf9).
Disposable offline lock comparisons produced identical files after
dropping that edge and the unused package. Leave the fixture unchanged
for [BrowserHost](../backlog/active/WEB-007-optional-managed-browser-tool-core.md).
The external SDK and SQLite fixtures passed the locked graph check.

### Installed terminal checks

Built separate binaries with `cargo install --offline --locked --debug
--path crates/talos-cli --bin talos --root <private-directory>`, adding
`--features talos-text/builtin-compat` for the second profile. Checked
local diagnostics in an empty home with an empty executable search path.
The standalone binary listed no native grammar. The compatibility binary
listed 23. Both listed 24 IDs and 23 download targets.

| Linux x86-64 debug installation | SHA-256 |
|---|---|
| Standalone | `b1f3372204e7bab2a14efd0e888453cda38a3e306bba621445c058904bf6bb1d` |
| Compatibility | `d342eab3b5dae73a794a0531931fe59e2bcde213df1c58ca4bd7480ab49ca5dc` |

Used a disposable PTY, a loopback-only test model and fresh home and
workspace per launch. Each prompt requested a `list_symbols` call per
sample followed by a canonical code fence for each one. Checked the
returned names, emitted Nord colors, guest dispatch trace and executable
digest. The four files defined `myfunction` in Python, `rscolor` in Rust,
`gocolor` in Go and `tscolor` in TypeScript. A separate JavaScript input
defined `jscolor`. No user profile or paid model was involved.

- Eight compatibility sessions covered the native four, JavaScript,
  both orders of explicit Rust and Python, both installation orders of
  0.3.2, the local 0.3.0 pair and a fresh native control. Go and
  TypeScript stayed native.
- Four standalone sessions covered no choice, all four direct releases
  installed in both orders and the four with Rust and Python at 0.3.0.
  The empty case preserved plain source and reported unavailable file
  queries. The selected cases matched each other.
- Across these 12 sessions, 45 tool results and 44 guest calls
  (22 highlights and 22 outlines) matched the expected routes.
  The initial temporary color check assumed every function name would
  use the function color. Go's [identifier pattern](https://docs.rs/crate/arborium-go/2.18.2/source/queries/highlights.scm)
  has priority 7 over the declaration's 3. The rerun checked the variable
  color for that name and function colors for the other four languages.
  The installed compatibility binary remained unchanged.

The old-version sessions used the original, separately pinned files
in fresh profiles. The [upgrade and rollback tests](I438-rust-python-native-options.md#installed-behavior)
cover in-place changes. This comparison makes no cross-provider visual
parity claim.

### Release consumption and static checks

The [implementation](https://github.com/wjhuang88/talos/commit/63ca34016a9824be8754585fcabb87f313991116)
changes native highlights and tests. Use the [archive layout](../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md#check-offline-copies)
for the second command.

```sh
bash scripts/validate_language_plugins.sh
bash scripts/validate_language_plugins.sh --offline "$copies"
```

Each mode passed the same six host checks, including the production
agent's denial path. Installed, removed and restored every language
with an empty executable search path. Checked all 46 additions and
compared the 23 installed versions, archive sizes and decoded module
sizes against the [21 releases at 0.1.0](https://github.com/wjhuang88/talos-plugins/blob/7535cd755d30e9a9dadf748322750de5853f81f0/docs/releases/languages-0.1.0.json)
and [two at 0.3.2](https://github.com/wjhuang88/talos-plugins/blob/10127a8a533fd6d86bf5ecf0a44cc06b5a159bc7/docs/releases/languages-0.3.2.json). Each set held 10,944,479
archive bytes and 69,453,435 decoded WASM bytes.
The offline service had only the loopback interface.

The [real module checks](../../crates/talos-plugin/examples/verify_language_guests.rs)
used 262,143 Rust bytes and 262,142 Python bytes for the largest cases.
Both reported that the highlight response exceeded the guest limit.
Reference and import queries exhausted their fuel safely. The [checklist](../backlog/active/LANG-004-G-native-language-highlights.md#migration-acceptance-for-616)
distinguishes these results from I439's release measurements.

Rustfmt passed after formatting the new tests. Repeated the identity
tests with the compatibility and WASM features together, code
intelligence alone, then Python, TypeScript and Go individually.
Strict locked Clippy passed for all text targets, the TUI library,
CLI executable and installed permission test with compatibility enabled.
An extra CLI and TUI test lint run warned about existing `concat!` and
`unwrap_err()` uses in the [admission](../../crates/talos-cli/tests/i340_provider_admission.rs)
and [transport](../../crates/talos-cli/src/bundle/transport/tests/github.rs)
tests. Cargo also reported the previously locked `async-executor` 1.14.0
as yanked. No dependency version changed.

Cross-checked the tests for Windows MSVC. Native execution belongs to CI.

```sh
cargo xwin check --locked -p talos-text -p talos-tui -p talos-cli --tests \
  --features talos-text/builtin-compat,talos-tui/plugin-acceptance,talos-cli/plugin-acceptance \
  --target x86_64-pc-windows-msvc
```
