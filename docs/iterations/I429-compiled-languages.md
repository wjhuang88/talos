# I429 Separate language packages for C, C++, Java, Kotlin, C#, Dart and Swift

> Document status: Complete

[LANG-004-E1](../backlog/active/LANG-004-E1-compiled-languages.md)
· [#616](https://github.com/wjhuang88/talos/issues/616)
· [ADR-165](../decisions/165-compiled-languages.md)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | LANG-004-E1 separate C and C++ and five application language grammars from the standalone CLI |
| Claimed At | 2026-12-28 |
| Source Issue | #616 |
| Governance Claim PR | #1565 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The maintainer directed continued retirement under #616. See the [independent technical, API and security review](https://github.com/wjhuang88/talos/pull/1567#issuecomment-8151715120), [integration review](https://github.com/wjhuang88/talos/pull/1567#issuecomment-8153767179) and the separate [delegated merge decision](https://github.com/wjhuang88/talos/pull/1567#issuecomment-8153795982). |
| Implementation PR | #1567 |
| Last Updated | 2026-12-28 |
| Handoff / Release Condition | Seven standalone language packages verified on main. Keep remaining decisions with #616 and plugin #197. No Talos release. |

The claim and activation took effect when [#1565](https://github.com/wjhuang88/talos/pull/1565) merged into main.

## Selection

Inventory of 419 numbered iterations at `3173bdbc9` on 2026-12-28.
Retain I164 and I404 paused, I249 deferred, I277, I302, I318 and I426
in Review and I324 blocked on the Git decision. No separate Blocked
header. Leave I363, I424 and I427 with their actors. I426 has an
independent closeout in #1564. Reserve I428 for Search #1562. Keep the
signed store draft #1445, site and Computer work separate. Recheck
parallel ownership, shared files and the current target before merging.

[I425](I425-go.md#verified-merge) completed the required pilot. The
[producer groups](https://github.com/wjhuang88/talos-plugins/blob/b000f59deb5c3ceb26023785f9852d8e77e73aab/docs/tasks/language-migration.md#inventory-on-2026-12-27)
3 and 4 can use independent grammar switches while TypeScript remains
a native mixed-project control. #1535 owns coordination only. Leave
the other groups, Rust and Python, YAML and the final matrix with #616.

## Execution plan

Work mode: Standard. Deferred validation tracker: None.

Deliver explicit installation and offline recovery for seven direct
packages in the standalone CLI and TUI. Follow [the acceptance rows](../backlog/active/LANG-004-E1-compiled-languages.md#acceptance)
in order of the steps below. Each step requires its predecessor.

| Step | Deliverable and check | Recovery |
|---|---|---|
| A | From effective main, extend direct identity and validation in talos-plugin and installation in talos-cli. Exercise the private talos-tui panel and rejection paths. | Preserve existing choices and native controls. |
| B | Compare selected C and C++ with native results. Repeat separately for Java, Kotlin, C#, Dart and Swift. Verify the installed profile, restart and mixed use. | Investigate any dispatch or output mismatch before retirement. |
| C | Isolate the grammar features in talos-text, talos-cli and talos-runtime. Compare profiles, cost and restoration for each ID. Verify the resulting CLI and embedded hosts. | Retain native support where checks fail. |
| D | Update guides and owners, run local and remote gates, then verify the merge before closing this child. | Record a failing step here and resume there. |

Use an isolated governance worktree and a separate implementation
branch from the effective claim. Use Rust 1.99.0 with locked builds
and focused tests, the host language script, both governance validators
and `./scripts/release_preflight.sh` including workspace tests. Require
independent technical, API and security review, exact-head CI and a
separate merge decision. Check current base, ownership and review
feedback again before each merge.

Bound local builds to three jobs. Use temporary profiles, offline
fixtures, GitHub public assets and the project's PR and Issue workflow.
No paid services, personal profile changes, producer work, tags,
release, destructive migration or changes to publisher trust. Retry
transient failures on unchanged inputs. Revalidate changes. Append
evidence here and update the Story, indexes, Board and #616. Resume
from the last verified commit. Preserve residual work under #616.

## Host comparison

Claim [#1565](https://github.com/wjhuang88/talos/pull/1565) merged at
`c7d758a3704580a7a20ab1417ca859a66e54797f`. The baseline `3173bdbc9`,
the claim merge and subsequent site change in #1560 had the same Rust
source and lockfile. Updating the unpublished branch to `966176aa9`
preserved the A and B patch byte for byte.

### Public packages and native controls

Use the public [release list](https://github.com/wjhuang88/talos-plugins/blob/7535cd755d30e9a9dadf748322750de5853f81f0/docs/releases/languages-0.1.0.json)
with SHA-256 `0aa7ddb097a1d8e47998eda5474ab5e0ba2119f9afcf1e61731de926a9b4b523`.
The package and module pins in [the direct selector](../../crates/talos-plugin/src/signed/download/direct.rs)
include the final Swift module. Each archive has one `language.<id>`
1.0.0 provider, ABI 2, schema 3, host protocol 1 and symbol protocol 1.
Use the [producer receipt](https://github.com/wjhuang88/talos-plugins/issues/197#issuecomment-8140082511)
for publication evidence. No publisher trust is implied.

`de831a53d` adds seven direct installs with native support still present.
`d0253e880` exercises their actual bytes and tool permissions. The original
CLI rejected these new direct names. In an isolated profile the new CLI
downloaded all ten files, including Go and both previews, with an empty
PATH. Offline add, removal and restoration preserved the other languages.
Wrong release, damage, wrong length, links, special and publicly writable
files, competing writes, exclusions, unreadable policy and pending edits
left the previous bytes intact. An initial test profile containing a
parent component was refused. The final checks used canonical paths.

Use the [host samples](../../crates/talos-cli/src/bundle/direct/acceptance.rs)
with a loopback model returning one tool request per continuation. Read
each file with `list_symbols`, find `Probe` in its directory, then use
`find_references` and `list_imports` on the file. Compare complete tool
results within each of print, pipe, inline and RPC. Check the actual
dispatch ID separately. Use a new project per session and keep the
profile across steps. The columns below count outline rows, definitions,
references and imports in that order. Spans count validated guest
highlights for standalone source.

| ID | TBND bytes | WASM bytes | Spans | Four query counts | Additional routing and syntax |
|---|---:|---:|---:|---|---|
| c | 413,979 | 1,819,589 | 13 | 0, 0, 2, 0 | .c and .h, header declaration |
| cpp | 649,564 | 6,630,067 | 9 | 0, 0, 2, 0 | .cc, .cpp, .cxx and .hpp, class method |
| java | 401,554 | 1,597,336 | 13 | 3, 1, 2, 1 | .java, generic method and wildcard import |
| kotlin | 611,286 | 6,676,451 | 22 | 0, 0, 0, 2 | .kt and .kts, class and script |
| c-sharp | 571,686 | 6,297,814 | 25 | 3, 1, 2, 0 | .cs, namespace and method |
| dart | 446,531 | 2,163,188 | 21 | 0, 0, 2, 3 | .dart, class and import |
| swift | 588,516 | 4,579,330 | 13 | 1, 0, 0, 1 | .swift, struct and member |

For these inputs the query results matched native controls, including
empty results. Native highlights contained overlapping spans. They
failed strict validation on the seven samples. The guest highlights
validated. This comparison makes no general claim of visual parity.
Permission checks used `method` for Java and C# and `function` for the
other examples. Each allowed request reached the tool once. Each denial
reached it zero times.

### Limits and failures

With only loopback available, the native comparison ran 59 sessions,
342 tool calls and 300 guest dispatches. The 43 original controls include
both groups separately and together. Checked upgrades and downgrades
on one profile, opt-out, explicit directories in both orders, policies,
corruption, one-language repair, removal and offline recovery. The old
CLI left the new files untouched and continued to use its three known
packages. For each group and the union, four CLI modes exercised the
native reference, a complete installation and a partial installation.
TypeScript remained available throughout.

Seven individual terminal sessions each exercised four queries and a
highlight. Skip, retry, cancel and confirmation sent no model requests.
Installation applied on a new session. An initial mixed check expected
all five selected fences in one streaming delta to dispatch. Only four
did. The existing [TUI queue](../../crates/talos-tui/src/app_stream.rs)
bounds pending work and results to four slots. Repeating with five and
eight guest fences left later blocks plain. Batches of up to four
exercised every route with all of the same tools and packages present.
Keep that limit and the plain text.

Files padded to 262,144 bytes succeeded. One more byte caused an explicit
failure per language. Two directory queries with all seven oversized
inputs, a YAML file and a TypeScript peer over 2 MiB preserved the
ordinary TypeScript result and one final notice. The eight provider
omissions and one traversal omission were separate. With 145 nested
pairs of parentheses the native and guest outlines reported failure.
The guest definition response was a successful `null` in all seven cases.
The native directory query reported an omission. A Rust protocol check
confirmed `parse budget exceeded` for each outline and the ambiguous
miss for the definition. Simple queries still worked afterwards. Keep
this [limitation](../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md#partial-directory-results)
with #616. Do not retry the request.

### Build profiles

`e867d131c` enables the native switches separately. We compared 38 profiles
with `cargo tree --locked --offline -e normal --format '{p}|{f}'` for
the CLI, SDK, Desktop, TUI, text, plugin, Test Kit, tools, MCP and
workspace. The normal dependency sets changed only by removal of
language crates in scope. An initial crate count assumed `builtin-cpp`
would have a single dependency. [Arborium C++ 2.18.2](https://docs.rs/crate/arborium-cpp/2.18.2/source/src/lib.rs)
also imports C highlighting queries. Checked registered features separately.
The standalone CLI has 15 native grammars and 10 download IDs among 24 IDs.
Desktop, the combined workspace and SDK composition retain native grammars.
The default SDK and standalone Test Kit keep their previous dependencies.

`cargo build --locked -p talos-cli -p talos-desktop` restored all 23
native grammars. A separate standalone build returned to 15 and its
diagnostics matched the original standalone report. We ran
`cargo test --locked -p talos-text --features builtin-cpp --test language_identity`
with each of the eight switches in turn. All three tests passed each time,
including the distinct C and C++ paths.

A Rust client exercised the standalone libraries. A second build used
`talos-runtime/language-provider,talos-runtime/shared-composition`
and `LanguageProviderHost`. Without a selection, the standalone client
reported all seven languages unavailable. SDK composition retained the
native query results. After selection both clients got the validated spans and symbol counts above,
refused oversized input, recovered on simple input and stopped serving
the retired selection. TypeScript still worked. Markdown fences produced
24 to 43 raw captures with embedded grammars and 9 or 10 without them.
Neither set passed strict span validation. Selecting the standalone
guest left the Markdown result unchanged.

### Cost and recovery

Measured Linux x86-64 GNU binaries with Rust 1.99.0 and
`cargo build --release --locked --offline -p talos-cli --bin talos`.
The reduced build added `--no-default-features`. The installed build used
`cargo install --offline --locked --path crates/talos-cli --target-dir "$CARGO_TARGET_DIR" --root "$PREFIX" --bin talos`.
It matched both standalone builds byte for byte. Cargo again warned
that locked async-executor 1.14.0 was yanked. The lockfile is unchanged.

| Linux GNU configuration | Bytes | SHA-256 |
|---|---:|---|
| Before this change, `3173bdbc9` | 104,075,128 | `e07c46184c853e7ff0427d9a74f390f1ba7999eec7e67d54c352dc2f09a9ee28` |
| Installer with all seven grammars still included | 104,074,872 | `838b69e361d9eec6cf68f8f910720021ada43261cc759290af705a2057376118` |
| Standalone, reduced and installed, `e867d131c` | 82,713,336 | `a19948daa9466e961039b10ba07a6c1da599dbb061275523b8d559e727f5b63d` |
| Seven restored on the same code as standalone | 104,076,408 | `706c3de2dc5e32a9f6441565b03834b8c6fad0678b44bd0d4cb5784d90c0b331` |

The seven switches together add 21,363,072 bytes on the same revision.
The standalone CLI shrank by 21,361,792 bytes from the original build.
The seven archives add 3,683,116 bytes and seven zero-byte locks.
Together they total 86,396,452 bytes, 17,678,676 below baseline.
These figures exclude filesystem overhead, backups and unrelated files.
The unpacked WASM modules total 29,763,775 bytes. Selected languages keep the
module bytes in memory and initialize on first use. Keep the independent
[TOOL-008](../backlog/active/TOOL-008-tree-sitter-on-demand.md) objective open.

Each row enabled one feature with the same release command and `--features`.
All seven binaries reported 16 native grammars. The increase is over the
standalone binary on the same revision. Shared code and link optimization
make these differences non-additive.

| Feature | GNU bytes | Increase in bytes |
|---|---:|---:|
| `builtin-c` | 83,347,192 | 633,856 |
| `builtin-cpp` | 88,144,120 | 5,430,784 |
| `builtin-java` | 83,138,168 | 424,832 |
| `builtin-kotlin` | 88,175,096 | 5,461,760 |
| `builtin-c-sharp` | 87,826,936 | 5,113,600 |
| `builtin-dart` | 83,710,072 | 996,736 |
| `builtin-swift` | 86,029,176 | 3,315,840 |

For each language, all four queries reproduced the native results. A
local install routed the four requests to the guest. Removal and restart
restored the original native results with no guest dispatches. With C
only, `.h` worked and `.hpp` reported missing analysis. With C++ only,
`.hpp` worked and `.h` reported missing analysis.

### Standalone sessions

The installed GNU CLI downloaded all ten files in a private home with
no PATH tools. All seven confirmations in a controlling terminal
installed the expected bytes with zero model requests. With loopback
only, the standalone executable repeated the 59 sessions, 342 calls
and 300 dispatches, including both orders of explicit selection. All
four CLI modes ran complete and partial installations per group and in
combination. The partial profiles omitted C++ from group 3 and both Java
and Swift from group 4. All other results matched the complete controls.
Each partial directory query added one final notice with counts by
language. A terminal with neither group installed
dispatched to no guest and preserved TypeScript results. The full set,
queue burst, cancellation, size and depth cases matched the documented
outcomes.

### First use

Seven fresh processes per case on the same Linux GNU machine. Times are
medians in milliseconds. We timed `--mock --no-context --no-init --print trial`
without a source file. In a separate print session we sent two identical
`list_symbols` requests for the small sample. The intervals between
loopback requests include transport. The native column uses the same revision with the
seven features restored and no guest selected. The next three columns
use a single installed package. The last two use all seven installed.
Mock print never dispatched to a guest. Each selected query dispatched once.

| ID | Native first | Mock for one | First for one | Repeat for one | First with seven | Repeat with seven |
|---|---:|---:|---:|---:|---:|---:|
| c | 3.1 | 137.1 | 517.3 | 2.7 | 458.7 | 2.9 |
| cpp | 3.0 | 145.8 | 546.2 | 2.8 | 496.5 | 3.0 |
| java | 3.0 | 130.6 | 440.0 | 2.8 | 472.6 | 3.3 |
| kotlin | 2.8 | 145.7 | 510.3 | 3.0 | 515.0 | 3.0 |
| c-sharp | 2.8 | 135.2 | 482.8 | 2.9 | 487.3 | 3.6 |
| dart | 2.9 | 133.8 | 464.9 | 3.1 | 445.4 | 3.0 |
| swift | 3.1 | 140.1 | 629.8 | 3.0 | 801.2 | 3.7 |

Mock print took 122.1 ms before migration, 122.5 ms with native compatibility,
131.0 ms for the standalone CLI and 235.4 ms with all seven files installed.
The unselected standalone requests reported unavailable analysis. The
timing process had a 350% CPU quota and 12 GiB memory limit. The cgroup
reported no CPU throttling or memory high, max or OOM events. It counted
six socket throttles. Other builds ran on this machine. These are local observations.

### Local checks

Rust 1.99.0 with the tracked lockfile passed formatting and focused
Clippy. A temporary build probe initially lacked a `Path` import.
After adding it, the full focused check passed. The CLI passed 42 bundle tests, 11 routing tests, two build
diagnostics tests and two download tests. All seven interactive tests
also passed with the seven compatibility switches. The public download
and consumer checks in `bash scripts/validate_language_plugins.sh`
passed with the standalone CLI.

`cargo xwin check --locked --tests --target x86_64-pc-windows-msvc`
passed for talos-cli, talos-plugin, talos-text, talos-tui and
talos-runtime. The CLI also passed separately with `plugin-acceptance`
and with all eight native switches. Native Windows execution remains a CI gate.

We built a static PIE with `cargo build --locked --release --target x86_64-unknown-linux-musl -p talos-cli --bin talos` and `musl-gcc`.
Before integrating #1561 it measured 82,835,376 bytes, SHA-256
`97611db6fa36830f9fefa2c04a0ccc69e2331af58ac5feeec0a99f6aab0ca325`.
It matched the GNU build inventory and downloaded the same ten files.
All offline install and recovery cases, the 59 sessions, the size
limits and depth observations matched. Terminal cancellation, per-ID
queries and highlighting, mixed projects, missing providers and burst
behavior also passed. Each binary restored all seven packages into a
fresh profile. The other binary read them, returned the 28 expected
query results and removed the files. Both directions passed.

## Integration with main

[Computer #1561](https://github.com/wjhuang88/talos/pull/1561) advanced
main to `472b986a0`. Integration `f0960d107` retained both additions
to the lessons file and both sets of architecture and SDK changes.
We compared both sets of additions and deletions with the originals.
The 24-file language change was intact, including the identical source
patch. The root README files match the new main. The earlier size and
timing comparisons above use matching controls before this integration.

On the integrated revision `./scripts/release_preflight.sh` passed
with the pinned toolchain. The 185 unfiltered test summaries contained
6,526 passes, no failures and one existing Git fixture reserved for its
parent test. Three filtered subprocess runs passed separately. Formatting,
workspace check and Clippy, SDK and SQLite fixtures and both governance
checks passed. Two prior Search intake warnings remain.

The integrated CLI passed the public consumer suite and the same three
MSVC cross-checks. The GNU release, reduced and installed binaries were
identical. We compared the CLI with a fresh build of the same main
revision without E1, using the release commands above.

| Host | Bytes | SHA-256 |
|---|---:|---|
| GNU before E1, `472b986a0` | 104,324,216 | `da96397b485ef4707f32197ef6cedbf7c0f0db19267f320469f9417b4377d4ba` |
| GNU standalone, `f0960d107` | 82,970,744 | `07669981ec545340568d189efd66a4db321dcb9a922e50905146a941b0a2dcec` |
| Static musl standalone, `f0960d107` | 83,097,520 | `aafe2669c898aaacc2a56562893c8fbdf273ddd7852a0ef0b03f40beee3c2d33` |

The GNU executable shrank by 21,353,472 bytes (20.47%). With the seven
archives it occupies 86,653,860 bytes, 17,670,356 below baseline.

The 43 native references on `472b986a0` matched the originals exactly.
A further 16 sessions with that older host and the integrated CLI
covered 113 tool calls and 83 guest dispatches. Both retained the saved
files. With only loopback available the integrated GNU CLI repeated
the 59 sessions, all complete and partial group checks, size and depth
observations and the terminal checks.

The integrated musl build repeated the 59 sessions and the offline
install, recovery, individual terminal, mixed and missing cases.
GNU and musl again restored, queried and removed each other's seven
packages. In an additional online run the first GNU `bundle add rust`
reported cancellation or timeout. The cause is unknown. The unchanged
suite passed on retry with the original deadlines. Both builds fetched
all ten expected files with an empty PATH. Seven private terminal
confirmations on the installed GNU build fetched the expected files
with zero model requests.

The parallel [I426](https://github.com/wjhuang88/talos/pull/1564)
and [I427](https://github.com/wjhuang88/talos/pull/1566) closeouts
changed only documentation and governance. The language patch is
unchanged and both root README files match main. All six external
SDK configurations printed their success messages during preflight.

The change covers standalone distribution for the seven rows above.
Keep the other releases, the Rust and Python previews, YAML and the
final matrix with [#616](https://github.com/wjhuang88/talos/issues/616).

## Verified merge

Completion Commit: 07a4fa3e5d9875bf4585d66c6de0f0d363f99247

[Implementation #1567](https://github.com/wjhuang88/talos/pull/1567) merged
`302dfa50a76fbd66cd442e6e065e1eeccd3a7c4d` into
`70bead8174a8a76615e08e5a630f7c7c308ec600`.
The PR preview still named `602b7c189`. Both actual parents and the
merged tree `ef6b4595a05681a010cfd7d9fd441d73360069de` matched
the [integration review](https://github.com/wjhuang88/talos/pull/1567#issuecomment-8153767179).
Compared both patches, including the six files from [#1569](https://github.com/wjhuang88/talos/pull/1569).
The combined tree passed both governance checks.

[PR CI](https://github.com/wjhuang88/talos/actions/runs/52303061248) passed all
22 checks after a Windows retry. The [first Windows job](https://github.com/wjhuang88/talos/actions/runs/52303061248/job/161755819670)
timed out waiting two seconds for provider entry in
`runtime_fork_rejects_active_turn_and_then_succeeds_when_idle` at
[lib.rs:7292](https://github.com/wjhuang88/talos/blob/302dfa50a76fbd66cd442e6e065e1eeccd3a7c4d/crates/talos-runtime/src/lib.rs#L7292).
It had not reached either fork assertion. Its dependent summary also
failed. The test passed 40 times in isolation on the Linux preflight
binary. The [Windows retry](https://github.com/wjhuang88/talos/actions/runs/52303061248/job/161781478013)
passed all 126 runtime tests. Both Windows jobs used the same head,
windows-2025-vs2026 image 20261213.340.1, Rust 1.99.0, full checkpoint
fixture and locked workspace command with default features. Both passed
recovery, link, confirmation and signed choice checks. The initial
timeout remains unexplained. The [Linux job](https://github.com/wjhuang88/talos/actions/runs/52303061248/job/161755819568)
verified installation, recovery, highlighting, four tools, independent
lifetimes and permission denial. [Main CI](https://github.com/wjhuang88/talos/actions/runs/52317243473)
passed 12 jobs on attempt 2. Three PR-only jobs were skipped.

The [first macOS preflight](https://github.com/wjhuang88/talos/actions/runs/52317243473/job/161804323211)
reported `Busy` from `withdrawn_and_expired_evidence_allows_only_offline_removal`.
The log does not identify the operation that returned the error.
The signed store and uninstall code did not change. Keep lock lifetime
with [I404](I404-signed-store-locks.md). The failure does not establish
a particular cause. The test passed 20 times in isolation on Linux
and in three four-thread runs of all 278 Linux plugin tests. The
[macOS retry](https://github.com/wjhuang88/talos/actions/runs/52317243473/job/161821204615)
passed the test and the full preflight on the same merge, macos-15-arm64
image 20261215.0602.1 and Rust 1.99.0 using
`./scripts/release_preflight.sh --after-ci-governance`. The Windows
workspace and Linux language checks passed on their first main run.

Installed both executables from a clean checkout of the merge with
the offline, locked install command above and separate GNU and musl
build caches. For musl add `--target x86_64-unknown-linux-musl` with
`CC_x86_64_unknown_linux_musl=musl-gcc`. The binaries matched the
integrated sizes and digests above byte for byte. Both reported the
same 24 IDs, 15 native grammars and ten direct choices.

With only loopback available, each installation passed the 59 sessions,
342 tool calls and 300 guest dispatches again. Repeated the mixed
directories across four modes, source size and depth checks, terminal
confirmation cancellation, individual selections and bursts. Each
installation read the other's seven saved files, matched all 28 query
results and removed the files. Offline recovery passed in both builds.

The first online check passed on GNU. The first musl `bundle add rust`
reported a missing or invalid HTTPS response. The cause is unknown.
The unchanged online suite then passed in full. Each build downloaded
all ten files with an empty PATH. In each terminal seven confirmations
installed the exact bytes with zero model requests.

This changes the standalone source build. Keep #616 and plugin #197
open. No Talos release, trust change or further retirement in I429.
