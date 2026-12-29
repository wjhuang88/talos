# I433 Choose analysis for data and markup files

> Document status: Complete
> Published plan date: 2026-12-29

[LANG-004-E4](../backlog/active/LANG-004-E4-data-markup-languages.md)
· [#616](https://github.com/wjhuang88/talos/issues/616)
· [ADR-168](../decisions/168-data-markup-languages.md)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | LANG-004-E4 separate JSON, TOML, SQL, HTML, CSS and Markdown analysis from the standalone CLI |
| Claimed At | 2026-12-29 |
| Source Issue | #616 |
| Governance Claim PR | #1581 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The maintainer directed continued retirement under #616. See the [independent technical, API and security review](https://github.com/wjhuang88/talos/pull/1586#issuecomment-8185852676) and the separate [delegated merge decision](https://github.com/wjhuang88/talos/pull/1586#issuecomment-8185873337). |
| Implementation PR | #1586 |
| Last Updated | 2026-12-29 |
| Handoff / Release Condition | Verified six independent packages, native options and installed recovery. Leave the four native decisions, YAML and the final matrix with #616. |

The claim and activation took effect when [#1581](https://github.com/wjhuang88/talos/pull/1581) merged into main.

## Selection

Inventory on 2026-12-29 at `a88da4972` covers 424 numbered iteration
files. The [historical index](ITERATIONS-INDEX-pre-I170-closeout-2026-08-01.md)
marks I001 through I007 complete. Leave I164 and I404 paused,
defer I249 and retain I277, I302 and I318 in Review. I324 remains
active with a Git decision block. No separate Blocked header.
Leave I363, I424 and I428 with their current actors. No competing
claim in #1445, #1541, #1573 or #1574. I404 retains signed store
lock work. Recheck shared documentation before merging.

[I431](I431-script-languages.md#verified-merge) left ten native
grammars in the standalone CLI. [I432](I432-rust-python-releases.md#verified-merge)
verified explicit upgrades and recovery of Rust and Python. Evaluate
the [six data and markup packages](https://github.com/wjhuang88/talos-plugins/issues/197#issuecomment-8140082511)
while retaining JavaScript and TypeScript for mixed and embedded
controls. Keep the remaining four native decisions, YAML and the
final matrix under #616. Claim #1535 covers coordination.

## Execution plan

Work mode: Standard. Deferred validation tracker: None.

Deliver separate 0.1.0 packages for JSON, TOML, SQL, HTML, CSS and
Markdown through the standalone CLI and TUI. Follow the [acceptance checks](../backlog/active/LANG-004-E4-data-markup-languages.md#acceptance)
in order. Begin implementation on a separate branch after claim merge.

| Step | Deliverable and verification | Recovery |
|---|---|---|
| A | Check the six public inputs. Extend direct offers, CLI management and private consent. Exercise refusal and offline restoration. | Keep native controls and previous files. |
| B | Verify query and highlight results, application behavior, lifecycle, mixing, permission counts and limits. | Resolve unexplained differences before changing defaults. |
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

## Data and markup queries

The [public sources](https://github.com/wjhuang88/talos-plugins/blob/7535cd755d30e9a9dadf748322750de5853f81f0/docs/releases/languages-0.1.0.json)
match the six release and asset statements checked with `gh release verify`
and `gh release verify-asset`. The JSON list has SHA-256
`0aa7ddb097a1d8e47998eda5474ab5e0ba2119f9afcf1e61731de926a9b4b523`.
All six portable TBNDs together are 2,764,787 bytes. The uncompressed
modules total 17,404,803 bytes. These are separate measures. A direct
installation retains the archive and a zero-byte lock per ID.

The GNU and musl [I432 installations](I432-rust-python-releases.md#verified-merge)
provided native results and independent development-directory controls
for all six source types. The CLI rejected the six unfamiliar download
names without creating a profile. Each platform ran 36 pairs of sessions across
print, pipe, inline and RPC. Compare responses within each mode because
RPC can add `./` to relative paths. With a selected directory each of
the 144 selected operations produced exactly one matching symbol dispatch. Without
a selection there were none. The responses matched within every pair.

The table shows the four query result counts from the [host samples](../../crates/talos-cli/src/bundle/direct/acceptance.rs).
The columns cover outline entries, definitions, references and imports.
The last column shows raw native and guest highlight counts.

| Language | Outline | Definition | References | Imports | Native / guest spans |
|---|---:|---:|---:|---:|---:|
| JSON | 0 | 0 | 0 | 0 | 6 / 4 |
| TOML | 0 | 0 | 0 | 0 | 6 / 6 |
| SQL | 1 | 0 | 2 | 0 | 12 / 11 |
| HTML | 0 | 0 | 0 | 0 | 22 / 17 |
| CSS with an import | 0 | 0 | 1 | 2 | 16 / 15 |
| Markdown | 0 | 0 | 0 | 0 | 2 / 2 |

Across 18 inputs all guest spans passed strict validation. Nine native
sets failed that check. Even equal counts did not imply identical captures.
Cases included nested JSON, arrays of TOML tables, SQL views and joins,
HTML attributes, scripts and styles, CSS rules and Markdown with code,
HTML and front matter. The SQL outline listed the column and missed
the table definition. CSS produced two import entries for one statement.
Markdown with embedded HTML returned 10 valid native spans and two guest
spans. Keep the host's existing validation and avoid any visual parity claim.

For the depth check, repeat `> ` 145 times before `Probe` in a Markdown
file. The guest reported `parse budget exceeded` for the outline and a
successful null for definition lookup. The [guest lookup](https://github.com/wjhuang88/talos-plugins/blob/e58c22266f9bf43112a4d1ac2663632e52fcfb46/languages/guest/src/symbol_queries.rs)
can map a parse failure to a miss. The host cannot distinguish that
response from an ordinary miss. It must not retry the input elsewhere.

### Before changing the default

The installer in `27fb3e9e1` used the existing selection,
exclusion and atomic replacement paths. The signed selector stayed
exhaustive for Rust and Python. A standalone GNU release with the six
native grammars still present measured 77,428,344 bytes. I432 measured
77,424,504 bytes. The two builds used the same grammar set. The 3,840-byte difference
includes the new installation targets.

`3e2765fe5` added the [production permission checks](../../crates/talos-cli/tests/installed_language_permissions.rs)
and host samples. Installed all 21 current packages into an empty home
with `talos bundle add <id> --from-file <copy>`. The direct host test
checked selection, lazy initialization, highlighting, symbol queries and
revocation. The permission test exercised one allowed call and zero
calls after denial for each ID. SQL exposed its column. The five empty
outlines had no omission notice. Also ran 42 bundle tests, two diagnostic
tests, two download tests and focused Clippy.

The release comparison for all six languages ran 54 sessions
with 329 tool calls and 271 guest dispatches. It included all 36 sample
and mode pairs, the previous host reading the same profile, opt-out,
both explicit orders, previously selected languages, an unrelated explicit
plugin, disable and removal policies, corrupt files, repairs and restart.
Separate mixed projects compared data files, markup files and all six
together with TypeScript in four modes. Tested complete and partial
selections against the previous host. The application checks covered
configuration, JSON RPC, inline output, session search, SQLite integrity
and the TUI’s Markdown heading, list and inline text with no guest calls.

In a real PTY, each private offer required choosing the external provider
first. Skipping, revisiting the skipped entry, retrying and cancelling
left the profile without a new archive. Confirming each package downloaded
the expected bytes without a model request. Checked four queries and
a canonical fence per language. A `.md` file used Markdown analysis with
either fence spelling. Only `markdown` dispatched a highlight.
In a burst of six guest fences the four background slots served the
first four. Smaller batches reached each guest.

One temporary mixed-project driver omitted a Python import. Corrected
the driver and repeated the full offline group. Six local wrappers
waiting for a completion message with the wrong indentation were stopped
before their checks began. Only completed runs count here.

### Native registration

`de3cdb1d5` made all six grammars optional in a standalone
build. Compared 60 profiles before and after with
`cargo tree --offline --locked -e normal --prefix none --format '{p}|{f}'`.
The comparison included CLI, runtime, Desktop, text, TUI, tools,
plugin, Test Kit, MCP and the workspace. The plain CLI and
`--no-default-features` dropped the six grammar dependencies and
the transitive YAML parser. The 24 recognized IDs stayed the same.
Rust, Python, JavaScript and TypeScript remained native. YAML stayed
recognition only. Desktop and the three SDK compatibility features
retained all 23 registered grammars.

The first dependency comparison expected a C++ build to exclude the C
dependency. The [I429 check](I429-compiled-languages.md#build-profiles)
explains why that assumption fails. The corrected comparison checks
Arborium registrations and parser dependencies independently.
With Arborium 2.18.2, `builtin-html` compiles CSS and JavaScript.
`builtin-markdown` compiles HTML, TOML and YAML and inherits HTML's
dependencies. Each switch registers only the requested extra language.
A separate CLI build is necessary after Cargo combines features with
Desktop.

Ran the [language identity tests](../../crates/talos-text/tests/language_identity.rs)
with no grammars, with `code-intelligence` and with `builtin-compat`.
The [fence tests](../../crates/talos-tui/src/highlight.rs) passed with and
without `talos-text/builtin-markdown`. Repeating the 18 input checks
after removal gave plain text and an unavailable native outline without
a selection. The guest captures were unchanged. With all six switches,
the native captures also matched their original values. Formatting and
focused Clippy passed.

### Installed behavior

Built the candidate at `de3cdb1d5` with Rust 1.99.0 and `--locked`
on x86-64 Linux. Integrated [#1573](https://github.com/wjhuang88/talos/pull/1573)
at `ad25ff597` for workspace validation. It changed only Search
tests and their documentation.
The GNU `cargo build --release -p talos-cli --bin talos` output,
the same build with `--no-default-features` and a separate
`cargo install --offline --locked --path crates/talos-cli --bin talos`
using the shared GNU target were byte-identical. The musl target was
`x86_64-unknown-linux-musl` with `musl-gcc`. Both report 24 recognized
IDs, four built-in grammars and 21 download IDs.

| CLI | I432 bytes | Candidate bytes | Reduction | With six archives | Candidate SHA-256 |
|---|---:|---:|---:|---:|---|
| GNU | 77,424,504 | 67,138,040 | 10,286,464 | 69,902,827 | `1241bacee27e004a3798ba64491cc449a1660c662e5b7b0cb6fdd0b91b3eabde` |
| musl | 77,547,440 | 67,254,192 | 10,293,248 | 70,018,979 | `fc1f44bbc4eed276cf7e4dfbcd7f54b5dde2d004ea066cbd35cad5f326269453` |

The combined size counts the executable plus the six archives only.
Filesystem overhead, profiles and runtime memory are separate costs.
Both executables still exceed [TOOL-008](../backlog/active/TOOL-008-tree-sitter-on-demand.md)’s 35 MB target.

Each executable repeated the 54-session comparison above. In each run
the current host used all 21 packages and I432 still used its 15 from
the same profile. Compared full and partial selections in three mixed
projects. Each project ran in four modes with the previous host as a
control. Missing SQL or Markdown left the other results intact and
produced one final directory notice. Tests used a loopback model and
temporary profiles. The offline units had only a loopback interface.
The six languages without a provider returned explicit errors for
single-file outlines, references and imports. Directory definition
lookups reported the missing provider.

Each host installed all 21 exact releases online and from disk. For each
of the six new IDs, exercised wrong bytes, wrong identity, links, shared permissions,
directories, FIFOs, writer contention and operator exclusions. Failed
attempts preserved the original bytes. Repaired a corrupt file, removed
the repaired selection and restored from the archive. The isolated
offline runs had no network route to GitHub. In PTYs the six offers no longer needed
the extra built-in choice. Verified skip, retry, cancel, confirmation,
restart, mixed fences and missing selections. Repeated the application
checks with zero and six selections.

The direct route matched the development-directory results for 24 cases
per host. For each ID queried shallow and 145-level inputs, then the
sample padded to 262,144 and 262,145 bytes. The smaller padded examples
completed. At one byte over the limit, single-file calls failed,
directory requests kept Rust results with one omission notice and Rust
remained usable. The nested Markdown miss above was unchanged.

An external Rust client linked against the standalone libraries and
again against `talos-runtime/language-provider,talos-runtime/shared-composition`.
The second used `LanguageProviderHost`. Both produced the same selected
results, refused excess input, recovered for a smaller request and
retained TypeScript after revocation. A combined Desktop and CLI build
had 23 grammars. A standalone rebuild returned to four. Tested all 19
individual `talos-text` switches. Both release builds also checked
13 additional native and explicit JavaScript and TypeScript pairs per host against
the I432 results. Existing JSX and TSX differences remained.

Three locked `cargo xwin check --tests` runs for
`x86_64-pc-windows-msvc` covered the CLI, plugin, text, TUI and runtime
crates, CLI acceptance tests and all 19 CLI native switches. These
are compile checks. Native Windows results belong to CI.

### Individual cost and recovery

Ran the [installed suite](../../scripts/validate_language_plugins.sh)
on the changed defaults. The 21 online adds, removals, local restores
and file comparisons passed. The direct, terminal, symbol tool,
production permission and independent lifetime tests each ran and passed.
Also verified a GNU writer and musl reader, then the reverse, with the
same disposable profile. Both readers exercised four queries for each
new language and removed the six packages separately.

To measure a native option, add the corresponding
[feature](../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md#native-compatibility)
to the standalone release command. For example, use
`--features builtin-markdown`. Each of six single-switch builds reported
five native grammars. For each switch, queried the native sample,
selected its local package, repeated the queries, removed the guest and
verified native results again on restart. The six-switch release
reported ten grammars and repeated the full 54-session comparison.

The native delta is the increase over the 67,138,040-byte
GNU executable. Archive and module columns are bytes. Timing pairs
show median milliseconds for first and repeated `list_symbols` requests.
For each language and configuration, seven fresh processes used a
loopback model that sent the request twice. Each interval between model
requests includes host and tool work as well as the guest. These local observations used
three Cargo jobs, a 350% CPU quota and a 12 GiB memory limit. They
do not predict interactive latency on another machine.

| Language | Native delta | Archive | WASM | Six native | One installed | Six installed |
|---|---:|---:|---:|---:|---:|---:|
| JSON | 9,088 | 361,877 | 1,187,294 | 2.8 / 2.4 | 374.1 / 2.7 | 367.7 / 2.8 |
| TOML | 27,392 | 366,731 | 1,206,723 | 2.8 / 2.5 | 374.7 / 2.5 | 369.8 / 2.6 |
| SQL | 9,727,616 | 882,688 | 10,886,188 | 2.9 / 2.4 | 401.6 / 2.9 | 422.7 / 2.7 |
| HTML | 20,608 | 366,437 | 1,201,608 | 2.7 / 2.2 | 375.4 / 2.7 | 377.7 / 2.9 |
| CSS | 119,040 | 377,761 | 1,327,961 | 2.8 / 2.7 | 451.4 / 2.6 | 402.1 / 2.9 |
| Markdown | 386,048 | 409,293 | 1,595,029 | 2.7 / 2.6 | 449.6 / 2.7 | 444.4 / 2.6 |

The combined build measured 77,431,416 bytes, a
10,293,376-byte increase. SQL accounts for most of the difference.
For each other language, the archive alone is larger than its native
delta. Shared dependencies and linking make the deltas nonadditive. Median wall times
for seven `--mock --no-context --no-init --print trial` runs were
99.1 ms for the previous release build, 97.0 ms for the standalone
candidate, 100.0 ms with all six switches and 184.4 ms
with all six packages selected. The mock runs made no guest calls.

At candidate review the remaining checks were preflight, independent
assessment, CI, a merge decision and installation on main.

## Verified merge

Completion Commit: aeed4ed779aabe3cb6c29b2cd3ec04f98ae90744

[Implementation #1586](https://github.com/wjhuang88/talos/pull/1586) merged
`8b0c53d9b0ba29c50df1593c845444b7c0a760d6` into
`0e9a66ce41357aafa1196a99b9975a37425b5bc1`. Verified both parents and tree
`08a34aa63a424a6424fbff679b526ea8cc0e96d9`. The [independent assessment](https://github.com/wjhuang88/talos/pull/1586#issuecomment-8185852676)
and delegated merge decision cover this revision. Locked workspace
preflight passed 6,530 unfiltered tests and 3 filtered child checks.
One existing fixture runs through its isolated parent.

[PR CI](https://github.com/wjhuang88/talos/actions/runs/52514142359) passed 22 jobs
on attempt 1. [Main CI](https://github.com/wjhuang88/talos/actions/runs/52523224687) passed
12 jobs on attempt 3 with 3 skipped.

[The first CI run](https://github.com/wjhuang88/talos/actions/runs/52512066390)
stopped on a missing matrix entry for #1583 before platform tests ran.
[Computer intake #1585](https://github.com/wjhuang88/talos/pull/1585)
owned that registration. Synchronized main after #1582 and #1585.
Compared both sets of changes, repeated independent review and locked
preflight and submitted a new revision. Also verified that the
[PowerShell claim](https://github.com/wjhuang88/talos/pull/1584)
and I433 both survive in the shared indexes.
[Search #1587](https://github.com/wjhuang88/talos/pull/1587) added documentation.
[Agent #1574](https://github.com/wjhuang88/talos/pull/1574) added a test
for one permission profile per prepared stage. The combined tree
`7c89682726436f0d35b160ef4251cdf09931d780` passed full locked
preflight with 6,531 unfiltered tests, including that additional
test, and three filtered checks. The installed sources and manifests
matched the PR candidate.
[Computer claim #1590](https://github.com/wjhuang88/talos/pull/1590)
added only documentation after that preflight. Checked both sides of
the final merge and repeated governance and independent review.

The [first main run](https://github.com/wjhuang88/talos/actions/runs/52523224687/job/162499161117)
reported a missing or invalid HTTPS response while adding Swift 0.1.0
after Dart. The log gives no status or specific cause. The language
job and its dependent check failed. This change did not touch Swift’s
pin or the transport. Both main installations downloaded the expected
588,516 bytes. Repeated the entire unmodified
`bash scripts/validate_language_plugins.sh` on the clean merge locally.
All 21 downloads and restores and the five host tests passed.
On the [second run](https://github.com/wjhuang88/talos/actions/runs/52523224687/job/162527326405)
Swift succeeded and the same error appeared while adding PHP 0.1.0.
Both jobs stopped before the six new languages. The immutable release
records for Swift and PHP matched the sizes and digests observed on
both local installations. PHP was 445,063 bytes. No URL, response
check, pin or timeout changed between attempts.
The [third attempt](https://github.com/wjhuang88/talos/actions/runs/52523224687/job/162531131424)
on the same commit passed all 21 downloads and local restores,
all five host tests and the dependent check.

From a clean checkout of this merge, installed with
`cargo install --offline --locked --path crates/talos-cli --bin talos`
using a separate root and shared target per platform. Added
`--target x86_64-unknown-linux-musl` for musl. Both installations
matched the [candidate bytes and hashes](#installed-behavior).
The 24 IDs, four native grammars and 21 direct targets also matched.

Each run combined the installed CLI and an I432 reader of the same
libc. These counts cover the comparison only.

| Reader per run | Sessions | Tool operations | Guest dispatches |
|---|---:|---:|---:|
| Installed CLI | 50 | 280 | 256 |
| Previous CLI | 4 | 49 | 15 |
| Total | 54 | 329 | 271 |

Separately repeated online installation and offline restoration of
all 21 packages, the three mixed projects, each input limit, private
terminal choices and application checks. Each build installed all
six new languages for the other to query and remove. Neither build
changed the older selections implicitly.

Keep JavaScript, TypeScript, Rust and Python native pending their own
decisions. YAML remains recognition only. Keep #616, plugin #197 and
TOOL-008 open. No runtime index lookup, trust change or Talos release.
