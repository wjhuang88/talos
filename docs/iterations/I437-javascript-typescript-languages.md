# I437 Choose JavaScript and TypeScript analysis

> Document status: Complete
> Published plan date: 2026-12-29

[LANG-004-E5](../backlog/active/LANG-004-E5-javascript-typescript-languages.md)
· [#616](https://github.com/wjhuang88/talos/issues/616)
· [ADR-170](../decisions/170-javascript-typescript-languages.md)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | LANG-004-E5 separate JavaScript and TypeScript analysis from the standalone CLI |
| Claimed At | 2026-12-29 |
| Source Issue | #616 |
| Governance Claim PR | #1594 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The maintainer directed continued retirement under #616. See the [independent technical, API and security review](https://github.com/wjhuang88/talos/pull/1595#issuecomment-8192897455) and the separate [delegated merge decision](https://github.com/wjhuang88/talos/pull/1595#issuecomment-8192923313). |
| Implementation PR | #1595 |
| Last Updated | 2026-12-30 |
| Handoff / Release Condition | Verified both packages, independent build options and recovery on main. Leave Rust, Python, YAML and the final matrix under #616. |

The claim and activation took effect when [#1594](https://github.com/wjhuang88/talos/pull/1594) merged into main.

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

### Installed behavior

Built on x86-64 Linux with Rust 1.99.0 and `--locked`. The baseline
is `f3a87ddfe`. The GNU `cargo build --locked --release -p talos-cli --bin talos`
output matched the `--no-default-features` build and a separate
`cargo install --offline --locked --path crates/talos-cli --bin talos`
using the same target directory. Cargo warned about the existing
yanked `async-executor` 1.14.0. The lockfile did not change.
The musl build used `musl-gcc` and `--target x86_64-unknown-linux-musl`.

| CLI | Baseline bytes | Candidate bytes | Reduction | With both archives | Candidate SHA-256 |
|---|---:|---:|---:|---:|---|
| GNU | 67,139,960 | 65,270,136 | 1,869,824 | 66,152,996 | `26091d5b8a2b9af298306a729799a09361be4af9b7376ec72b29868f5cd89583` |
| musl | 67,258,288 | 65,394,608 | 1,863,680 | 66,277,468 | `10d7a348fd72f1effd67a4d932b70dd1ed57678911c499247b05ee8b2db7d060` |

Both archives total 882,860 bytes. The uncompressed modules total
4,220,501 bytes. Direct installation keeps the archives and one
empty lock file per ID. Excluding filesystem overhead and other
profile data, installing both saves 986,964 bytes on GNU and
980,820 on musl compared with each baseline. Both executables
exceed [TOOL-008](../backlog/active/TOOL-008-tree-sitter-on-demand.md)'s 35 MB target.

For each target, ran 40 sessions with a loopback model in temporary
profiles with up to 23 direct selections. The
candidate ran 36 sessions with 171 tool calls and 139 symbol
dispatches. The [I433](I433-data-markup-languages.md#verified-merge)
host ran four with 38 calls and 21 dispatches. It used the 21
familiar packages, retained native JavaScript and TypeScript and
left the two additional files intact. Checked explicit order in
both directions, opt-out, removal, exclusions, unusable files and
repair. With no provider, each of the five extensions gave an
explicit error on file queries. Mixed directory scans kept useful
results with one notice counting each unavailable language.
Repeated partial and full selection in print, inline, pipe and RPC.

Each target installed all 23 releases from GitHub. Separate offline
runs used only loopback and local copies of the same files. Tested wrong identities and bytes, links,
file type and access checks, writer contention, disabled packages
and recovery without overwriting a good file on failure. Verified
private TUI skip, retry, cancel, confirmation, mixed fences, absent
selections and bursts. No model request was needed for installation.
Configuration, storage and Markdown message rendering worked with
both new guests selected and with neither selected.

The first two musl online comparisons stopped at Go with the
cancellation or timeout message. The next two reported an invalid
or missing HTTPS response at HTML and Go respectively. In separate
checks both baseline and candidate binaries and a direct download
matched each digest. The cause remains unknown. A fresh musl run
completed all 23 installs without retrying any file.
The temporary test driver could repeat individual requests after a
failure. It did not need to do so. Product deadlines, transport and
validation remained unchanged. The offline runs and the GNU installation suite passed without these errors.

Both targets reproduced the development-directory results for
each language on shallow and 145-level inputs and the two
function samples padded to 262,144 and 262,145 bytes. At the
limit both guests answered. Above it, file queries failed and a
directory query retained Rust results with a single omission notice.
The two deeply nested examples returned empty outlines and misses.

The JavaScript package covers `.js`, `.jsx` and `.mjs`. The
TypeScript package covers `.ts` and `.tsx`. Each passed its own
routing, fallback and recovery checks. Under [ADR-170](../decisions/170-javascript-typescript-languages.md)
keep both native grammars optional in the standalone CLI.

### Individual cost and recovery

Ran the [installed suite](../../scripts/validate_language_plugins.sh)
on the changed defaults. The 23 online adds, removals, local restores
and file comparisons passed. The direct, terminal, symbol tool,
production permission and independent lifetime tests each ran and passed.
Also verified a GNU writer and musl reader, then the reverse, with the
same disposable profile. Both readers exercised four queries for each
new language and removed the two packages separately.

To measure a native option, add the corresponding
[feature](../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md#native-compatibility)
to the standalone release command. For example, use
`--features builtin-javascript`. Each single-switch build reported
three native grammars. For each switch, queried the native sample,
selected its local package, repeated the queries, removed the guest and
verified native results again on restart. The two-switch release
reported four grammars and repeated the full 40-session comparison.

The native delta is the increase over the 65,270,136-byte
GNU executable. Archive and module columns are bytes. Timing pairs
show median milliseconds for first and repeated `list_symbols` requests.
For each measurement, seven fresh processes used a loopback model that sent
the request twice. The interval between model requests includes host
and tool work as well as the guest. These local observations used
three Cargo jobs, a 350% CPU quota and a 12 GiB memory limit. They
do not predict interactive latency on another machine.

| Language | Native delta | Archive | WASM | Both native | One installed | Both installed |
|---|---:|---:|---:|---:|---:|---:|
| JavaScript | 420,864 | 403,965 | 1,592,541 | 2.7 / 2.2 | 384.8 / 2.8 | 385.4 / 2.7 |
| TypeScript | 1,451,264 | 478,895 | 2,627,960 | 2.7 / 2.2 | 384.0 / 2.7 | 382.9 / 3.0 |

The combined build measured 67,135,224 bytes, a
1,865,088-byte increase. Shared dependencies
and linking make the individual deltas nonadditive. Median wall times
for seven `--mock --no-context --no-init --print trial` runs were
109.5 ms for the baseline build, 98.8 ms for the standalone
candidate, 102.7 ms with both switches and 152.5 ms
with both packages selected. The mock runs made no guest calls.

At candidate review the remaining checks were preflight, independent
assessment, CI, a merge decision and installation on main.

## Verified merge

Completion Commit: ffed6cbf91363e43d879324b9a70cbf826363aa6

[Implementation #1595](https://github.com/wjhuang88/talos/pull/1595) merged
`f7af51e36fb0c54e9bc13d3a74847621c3b2d17a` into
`4036237099a3cdfddfbd7164f849dc7810c99ad6`. Verified both parents and tree
`dab4b913ea57fe8c1ad9bac796b5a4bbdbf9e20f`. The [independent assessment](https://github.com/wjhuang88/talos/pull/1595#issuecomment-8192897455)
and delegated merge decision cover this revision. Locked workspace
preflight passed 6,533 unfiltered tests and 3 filtered child checks.
One existing fixture runs through its isolated parent.

[PR CI](https://github.com/wjhuang88/talos/actions/runs/52559839178) passed 22 jobs
on attempt 1. [Main CI](https://github.com/wjhuang88/talos/actions/runs/52568326885) passed
12 jobs on attempt 2 with 3 skipped.

[Initial CI](https://github.com/wjhuang88/talos/actions/runs/52557383644)
stopped at Issue reconciliation. The candidate still showed #1557
in Review after its closure. Integrated the [PowerShell records](https://github.com/wjhuang88/talos/pull/1593)
from main. Both directions of the diff matched the reviewed patches.
Repeated independent assessment and full preflight on the updated
head. No executable changes came from that integration.

[Search #1588](https://github.com/wjhuang88/talos/pull/1588) added
three tests and an offline coverage note on main while CI ran.
Both code additions are under test-only modules. Checked the
diff in both directions, verified ownership, obtained independent
integration review and ran locked preflight on the combined tree.
All 6,536 unfiltered tests and three focused checks passed with
the same existing isolated fixture. GitHub still showed the
older merge preview. The actual parents and tree matched the
independently verified combination.

The [first main run](https://github.com/wjhuang88/talos/actions/runs/52568326885/attempts/1)
was cancelled during the Windows and macOS workspace checks when
[#1589](https://github.com/wjhuang88/talos/pull/1589) reached main.
The dependent summaries failed. After the newer run finished, retried
the affected jobs on the unchanged merge. The final result includes
the eight successes from the first attempt.

From a clean checkout of this merge, installed with
`cargo install --offline --locked --path crates/talos-cli --bin talos`
using a separate root and shared target per platform. Added
`--target x86_64-unknown-linux-musl` for musl. Both installations
matched the [candidate bytes and hashes](#installed-behavior).
The 24 IDs, two native grammars and 23 direct targets also matched.

Each run combined the installed CLI and an I433 reader of the same
libc. These counts cover the comparison only.

| Reader per run | Sessions | Tool operations | Guest dispatches |
|---|---:|---:|---:|
| Installed CLI | 36 | 171 | 139 |
| Previous CLI | 4 | 38 | 21 |
| Total | 40 | 209 | 160 |

Separately repeated online installation and offline restoration of
all 23 packages, mixed projects, the five extensions, input limits,
private terminal choices and application checks. Each build installed
both packages for the other to query and remove. The previous host
preserved the two new files.

Rust and Python remain native pending separate decisions. Keep YAML
recognition only and leave #616, plugin #197 and TOOL-008 open.
No runtime index lookup, trust change or Talos release.
