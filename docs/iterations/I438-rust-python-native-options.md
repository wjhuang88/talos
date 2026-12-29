# I438 Choose Rust and Python analysis

> Document status: Complete
> Published plan date: 2026-12-30

[LANG-004-E6](../backlog/active/LANG-004-E6-rust-python-native-options.md)
· [#616](https://github.com/wjhuang88/talos/issues/616)
· [ADR-171](../decisions/171-rust-python-native-options.md)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | LANG-004-E6 make native Rust and Python analysis optional in the standalone CLI |
| Claimed At | 2026-12-30 |
| Source Issue | #616 |
| Governance Claim PR | #1598 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The maintainer directed continued retirement under #616. See the [independent technical, API and security review](https://github.com/wjhuang88/talos/pull/1599#issuecomment-8199166399) and the separate [delegated merge decision](https://github.com/wjhuang88/talos/pull/1599#issuecomment-8199187461). |
| Implementation PR | #1599 |
| Last Updated | 2026-12-30 |
| Handoff / Release Condition | Verified both native options, absence, installation, replacement and recovery on main. Leave the final matrix under #616. |

The claim and activation took effect when [#1598](https://github.com/wjhuang88/talos/pull/1598) merged into main.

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

## Installed behavior

`fd328f31d` gives Rust and Python their own native build options.
Compared 68 locked dependency graphs against the claim branch.
Building `talos-cli` alone drops both grammar dependencies and
registers no native languages. Its TUI uses the same routes.
`code-intelligence` retains the API without activating a grammar.
Each of the 23 switches passed the [identity tests](../../crates/talos-text/tests/language_identity.rs)
in isolation. The 24 recognized IDs and 23 download IDs are unchanged.
YAML remains recognition only.

Building the CLI with Desktop reported 23 grammars. Building the CLI
alone again reported zero. The default SDK and `tool-composition`
have zero. The SDK's `shared-composition`, `language-provider` and
`managed-languages` retain all 23. External Rust callers exercised
the standalone libraries, both native options and SDK compatibility
with both real guests. Stopping the selected provider left the other
routes usable and did not restore native results in that request.

The initial isolated package runs exposed 24 tests that assumed native
Rust or Python. Added checks for unavailable operations, omissions,
plain text and active versus retired routes. Kept positive assertions
with the grammars enabled. A small Wasm guest supplies the saved
highlight in the TUI replay test. Repeated the individual packages with
no native grammars, then the relevant suites with Rust, Python and
all 23 grammars. All passed. The [two-guest test](../../crates/talos-cli/src/language_routing/integration.rs)
ran in both orders without native grammars, with native Go and
TypeScript and with all four native grammars. The [production permission
test](../../crates/talos-cli/tests/installed_language_permissions.rs)
counted one tool call when allowed and none when denied.

### Selection and recovery

On each platform, installed all 23 pinned packages from GitHub in an
isolated profile. Also used `--from-file` with only loopback available.
Checked the actual files, `bundle list`, repair, removal, links, access
modes, contention, exclusions and refusal of wrong inputs without
overwriting a working file. In the private TUI, skipped, retried,
cancelled and approved the Rust and Python offers with zero model requests.
Confirmed that an installation takes effect in a new session.
Only `rust` and `python` dispatched guest highlights in the fence tests.
Capitalized spellings, `rs`, `py`, `.rs` and `.py` stayed plain.

Each platform ran 64 comparison sessions with 358 tool calls and
358 guest symbol dispatches. One session used the prior host to
compare 23 calls. With Rust, Python, Go and TypeScript together,
verified both selection orders, explicit directories, opt-out,
missing languages, mixed directories and YAML omissions in print,
pipe, inline and RPC. Empty profiles returned errors for unavailable
file queries and a single omission notice in directory scans. Checked
configuration, storage and message rendering with both guests selected
and with neither.

Repeated upgrades and local rollback between 0.3.0 and 0.3.2 in
each order, with the two Linux builds taking turns as the primary
reader. Per round, the primary ran 144 sessions with 576 calls
and 496 dispatches. The other libc ran 20 sessions with 80 calls
and the prior host ran 34 sessions with 136 calls. Both controls
dispatched every call. Twenty primary sessions exercised unavailability.
Disabled and removed choices blocked changes until cleared. Replacing
one file preserved saved choices and unrelated packages. Separate
signed fixtures verified direct priority, explicit signed selection,
suppression of the signed choice
after direct file damage and restoration after direct file removal.
The saved signed files did not change.

### Limits and repeat checks

With 145 nested parentheses, both 0.3.2 guests returned an empty
definition result where native queries reported an omission.
Outline, reference and import requests failed explicitly. Both
guests handled the simple samples padded with spaces to 262,144 bytes.
At 262,145 bytes they refused the file queries and reported omissions
in directories. Native queries still worked at that size. Go remained
available. The [consumer suite](../../scripts/validate_language_consumers.sh)
also exercised dense inputs near the limit. Both highlighters fell
back and both reference and import queries reached the fuel ceiling.

The first musl online run stopped on the seventh download (C++)
with an invalid HTTPS response. The repository's installation
script initially stopped on SQL with the same error. The cause is unknown.
Repeated both complete 23-file runs without changing the client or
pins. Both passed.

Two early musl checks had incorrect expectations in local test drivers.
One expected a single error line and the other compared a single-file result
with a directory-relative path. Rechecked the first error line, the
empty relative path for a file and each directory entry. The full
terminal and offline runs passed with these checks.

On GNU, each single native build handled its own sample and reported
the other as unavailable. Both enabled together matched prior native
queries. Each option allowed installation of its guest and native
recovery after removal and restart. The combined build also exercised
private TUI confirmation choices and saved selections. Its comparison
covered 82 sessions, 430 tool calls and 358 guest symbol dispatches.
The [installed suite](../../scripts/validate_language_plugins.sh) ran
all five consumer tests after an online install, removal and offline
restore of every package. Strict Clippy checks covered the affected
libraries, binary and integration targets. Three locked MSVC test
cross-checks covered the six affected crates, the CLI acceptance
feature and all native switches. Native platform runs remain CI gates.
An additional Clippy scan covering every CLI test target found the
same two warnings as at `4f3a8400c`. `i340_provider_admission.rs`
uses `concat!` unnecessarily and `bundle/transport/tests/github.rs`
uses `unwrap_err()`. Neither file changed.

Keep both grammars optional under [ADR-171](../decisions/171-rust-python-native-options.md).
Use [explicit installation](../reference/LANGUAGE-DOWNLOAD.md)
or [native options](../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md#native-compatibility).
No automatic download, index lookup, trust change, format change,
new permission or Talos release. Retain #616 for the final matrix.

### Size and first use

Use `cargo build --locked --release -p talos-cli --bin talos`.
For musl add `--target x86_64-unknown-linux-musl` and set
`CC_x86_64_unknown_linux_musl=musl-gcc`. On GNU the default build,
`--no-default-features` and `cargo install --offline --locked`
yielded identical files. Measured logical bytes on Linux x86-64.
The first three numeric columns compare just the executables.
The last two include both direct archives with the new executable.
The installed files are the archives themselves. Each zero-byte lock
adds no logical bytes. Filesystem allocation and extra backups vary.

| Target | Prior | Current | Decrease | With both packages | Net decrease |
|---|---:|---:|---:|---:|---:|
| GNU | 65,270,136 | 62,676,344 | 2,593,792 | 63,643,208 | 1,626,928 |
| musl | 65,394,608 | 62,789,552 | 2,605,056 | 63,756,416 | 1,638,192 |

Add `--features builtin-rust`, `--features builtin-python` or
`--features builtin-rust,builtin-python` to the GNU build.
The native delta for each language is its increase over the standalone
executable. The combined build measured 65,270,904 bytes,
an increase of 2,594,560. Linking and shared dependencies
affect these deltas. The WASM column gives the uncompressed module
inside the archive. Do not add it to the installed bytes.

The last three columns show median milliseconds for the first and
second `list_symbols` calls to the same sample. Each of seven processes
used a loopback model to request the outline twice. The time between
model requests includes host and tool work. The tests used a 350% CPU
quota and 12 GiB memory limit on one machine.

| Language | Native delta | Archive | WASM | Both native | One installed | Both installed |
|---|---:|---:|---:|---:|---:|---:|
| Rust | 2,129,024 | 535,922 | 3,304,357 | 2.8 / 2.6 | 417.6 / 3.2 | 413.6 / 2.8 |
| Python | 543,616 | 430,942 | 1,721,507 | 2.8 / 2.2 | 414.8 / 3.1 | 409.7 / 2.9 |

Median process wall time over seven invocations with
`--mock --no-context --no-init --print trial` was 104.3 ms before the change,
112.1 ms for the standalone CLI, 112.0 ms with
both native options and 154.8 ms with both packages installed.
Both executables exceed the independent [TOOL-008](../backlog/active/TOOL-008-tree-sitter-on-demand.md)
35 MB target.

## Verified merge

Completion Commit: cbac0d832fd5c00dbb721de8b32250def4159be2

[Implementation #1599](https://github.com/wjhuang88/talos/pull/1599) merged
`a73146eaf0889a7bfea2f4509f89a0925d1ea333` into
`2ec1599fb77de33dbe4c5e924f823b527b9f4a70`. Verified both parents and tree
`a0f8e567643f7caa913eb11f95d7941223870ade`. The [independent assessment](https://github.com/wjhuang88/talos/pull/1599#issuecomment-8199166399)
and delegated merge decision cover this revision. Locked workspace
preflight passed 6,539 unfiltered tests and 3 filtered child checks.
One existing fixture runs through its isolated parent.

[PR CI](https://github.com/wjhuang88/talos/actions/runs/52602884728) passed 22 jobs
on attempt 1. [Main CI](https://github.com/wjhuang88/talos/actions/runs/52609202582) passed
6 jobs on attempt 1 with 9 skipped.

Both first online runs on the installed merge stopped with a missing
or invalid HTTPS response. GNU stopped on C and musl on SQL.
The cause is unknown. Repeated each whole run in a fresh profile
with the unchanged binary. Both completed 23 downloads with exact
file comparisons and both private terminal confirmations.

From a clean checkout of this merge, installed with
`cargo install --offline --locked --path crates/talos-cli --bin talos`
using a separate root and shared target per platform. Added
`--target x86_64-unknown-linux-musl` for musl. Each installed binary
matched the corresponding [candidate](#size-and-first-use) byte for byte.

| Target | CLI bytes | SHA-256 |
|---|---:|---|
| GNU | 62,676,344 | `3575a5c34d0761664b98ef659c0460b205513bea500d63493eee86eef4e5661b` |
| musl | 62,789,552 | `d9f4eafdb5b16d8c81ffaa6bc71e6e1d65f97728760fab5c644713c9ec9dd7e3` |

Both reported 24 IDs, no native grammars and 23 direct targets.
Repeated the [selection and recovery checks](#selection-and-recovery),
including 23 public downloads, offline restore, private confirmations,
mixed results, order and opt-out. Each target repeated the 64-session
comparison and took a turn as the primary CLI in a 198-session version
and recovery check. The responses at the size and nesting boundaries
matched the candidate. Configuration and message rendering still worked.

Keep YAML recognition only. Keep #616, plugin #197 and TOOL-008 open.
No runtime index lookup, trust change or Talos release.
