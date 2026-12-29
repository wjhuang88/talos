# I431 Choose language analysis for scripts

> Document status: Complete
> Published plan date: 2026-12-29

[LANG-004-E2](../backlog/active/LANG-004-E2-script-languages.md)
· [#616](https://github.com/wjhuang88/talos/issues/616)
· [ADR-166](../decisions/166-script-languages.md)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | LANG-004-E2 separate Bash, PowerShell, Lua, PHP and Ruby grammars from the standalone CLI |
| Claimed At | 2026-12-29 |
| Source Issue | #616 |
| Governance Claim PR | #1572 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The maintainer directed continued retirement under #616. See the [independent technical, API and security review](https://github.com/wjhuang88/talos/pull/1576#issuecomment-8176265852) and the separate [delegated merge decision](https://github.com/wjhuang88/talos/pull/1576#issuecomment-8176282712). |
| Implementation PR | #1576 |
| Last Updated | 2026-12-29 |
| Handoff / Release Condition | Main installation and recovery verified for five script languages. Keep remaining decisions under #616 and plugin #197. No Talos release. |

The claim and activation took effect when [#1572](https://github.com/wjhuang88/talos/pull/1572) merged into main.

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

### Cost and native recovery

Linux x86-64, Rust 1.99.0 and the tracked lockfile. Used
`cargo build --locked --offline --release -p talos-cli --bin talos`
and repeated with `--no-default-features`. Installed with
`cargo install --offline --locked --path crates/talos-cli --target-dir "$CARGO_TARGET_DIR" --root "$PREFIX" --bin talos`.
Cargo warned that the locked async-executor 1.14.0 was yanked.

| Build | Bytes | SHA-256 |
|---|---:|---|
| GNU before migration, `f358b48bb` | 82,970,232 | `ae0a8a3d297a7b719b793f14f8dbdaaa7b0be7f2f3fe36e00a13ce6c8984879b` |
| GNU standalone, reduced and installed, `a62cc2c50` | 77,425,272 | `d062454e4412cc06eba90b204b53d8b98eec64836f500e5b6ee82c51c657f585` |
| GNU with all five grammars restored on the same revision | 82,968,824 | `6af211131b3f8174590486875ac93bdf1ddc0fb9c227c761a5d65e64cd0011be` |
| Static PIE, `--target x86_64-unknown-linux-musl` with musl-gcc | 77,547,440 | `114cc55a85bf192a90f06bf4d1f7ee34337bbd28fc10bc7737fa79344f8dcbcc` |

The first GNU build started before the feature edits were committed.
Repeated all three GNU commands in the clean tree at `a62cc2c50` and
compared each binary byte for byte. Restoring the five native features
adds 5,543,552 bytes on that revision. Relative to the previous main,
the standalone CLI saves 5,544,960 bytes. Adding five archives takes
2,256,071 bytes plus five empty locks. The total is 79,681,343 bytes,
3,288,889 below baseline, excluding backups and filesystem overhead.
The five unpacked WASM modules total 11,641,816 bytes. Selected guests
hold their checked bytes before first use. Keep the separate
[TOOL-008](../backlog/active/TOOL-008-tree-sitter-on-demand.md) target open.

Enabled each feature separately with `--features` on the GNU build.
Each restored one native grammar for a total of 11. The increases are
relative to the same standalone binary and are not additive.

| Feature | Bytes | Increase in bytes |
|---|---:|---:|
| `builtin-bash` | 78,795,896 | 1,370,624 |
| `builtin-powershell` | 78,367,352 | 942,080 |
| `builtin-lua` | 77,479,416 | 54,144 |
| `builtin-php` | 78,488,312 | 1,063,040 |
| `builtin-ruby` | 79,549,304 | 2,124,032 |

With an empty profile, all seven extensions in each build used the
expected native route or reported unavailable analysis. Missing file
queries failed explicitly. Directory queries reported one omission for
the correct ID. Each external selection took precedence over its native
grammar for all four tools. Removal followed by restart restored the
native results with zero guest calls. The command monitor stopped
before collecting two exit statuses. Both logs contained their final
success markers. Verified each saved binary against its build digest
and repeated the selection, removal and seven-extension checks in an
isolated network. The results matched and the repeat exited zero.

### Standalone sessions

Both GNU and musl downloaded all 15 files without PATH tools.
Each binary installed the five files offline for the other to check,
query and remove. All 20 results matched in each direction.
Repeated the 46 sessions, 268 tool calls and 224 guest dispatches on
each binary. With the latest pre-migration binary, a further 14 GNU
sessions covered 103 calls and 75 dispatches. All eight other released
languages kept their native results across 11 extensions and 44 calls.

As a separate coexistence check, supplied all 23 trusted development
directories explicitly in both orders on GNU and musl. Each run made
23 matching outline dispatches, returned identical rows and reported
YAML unavailable. The inputs used [21 verified modules](https://github.com/wjhuang88/talos/issues/616#issuecomment-8138584311)
and [two 0.3.2 candidates](https://github.com/wjhuang88/talos/issues/616#issuecomment-8156830437).
Direct installation for the two candidates remains separate.

Print, pipe, inline and RPC covered both shells, the other three scripts
and all five with TypeScript. Checked complete selections and partial
ones missing PowerShell, PHP or both. Each partial directory result kept
the available rows and added one notice with per-language counts.
All five accepted small samples padded to 262,144 bytes. One more byte
yielded an explicit failure. With all five over that limit, a YAML
input and another TypeScript file over 2 MiB, each directory search
kept the small TypeScript match. It reported six provider omissions and
one traversal omission. The deep lookup limitation above remained.

Both terminal runs covered single and mixed selections, missing analysis,
the Bash aliases, cancellation and bursts. GNU also installed all five
through separate confirmed prompts. In the marker checks, all four
analysis tools processed source for seven script extensions without
writing any of the markers the scripts would have created if executed.
The tests used a private HOME, empty PATH and a loopback model.
No shell execution path changed.

### First use

Seven fresh GNU processes per case. Medians in milliseconds.
The mock run used `--mock --no-context --no-init --print trial` with
no matching file or guest dispatch. In a separate print session we
measured two identical `list_symbols` requests on the small sample,
including loopback transport. The native column uses all five switches
on the same revision. Each selected request dispatched once.

| ID | Native first | Mock with one | First with one | Repeat with one | First with five | Repeat with five |
|---|---:|---:|---:|---:|---:|---:|
| bash | 3.0 | 160.8 | 720.9 | 3.1 | 507.4 | 2.9 |
| powershell | 3.3 | 120.8 | 894.0 | 2.9 | 760.7 | 3.2 |
| lua | 3.0 | 126.3 | 438.4 | 3.1 | 470.5 | 3.3 |
| php | 2.8 | 135.8 | 481.7 | 3.2 | 482.3 | 2.8 |
| ruby | 3.3 | 137.3 | 469.3 | 2.9 | 513.4 | 3.1 |

Median mock print was 135.5 ms on the previous main, 136.5 ms standalone,
143.1 ms with all five native features, and 189.2 ms with the five files.
The first baseline mock took 8,958 ms. The other six took 133 to 139 ms.
In a repeat with 21 fresh processes per configuration, the slowest
baseline mock took 299 ms. All 84 finished within half a second. The
initial delay remains unexplained. Other builds shared the machine.
The timing cgroup had a 350% CPU quota, a 12 GiB limit and no recorded
CPU throttling or memory high, max or OOM events. These observations
are local.

### Local preflight

`bash scripts/validate_language_plugins.sh` passed the real release checks,
CLI and TUI consumers, four symbol tools, production permission checks
and independent provider lifetimes. A combined
`cargo build --locked -p talos-cli -p talos-desktop` exposed all 23
native grammars. A separate CLI rebuild returned to 10. The three
`language_identity` tests passed with each of the 13 native switches.
`cargo xwin check --locked --tests --target x86_64-pc-windows-msvc`
passed for talos-cli, talos-plugin, talos-text, talos-tui and
talos-runtime. The CLI passed separately with `plugin-acceptance` and
with all 13 switches. Native Windows runs remain a CI gate.

The first `./scripts/release_preflight.sh` failed at
[`text_and_json_agree_on_build_capabilities`](../../crates/talos-cli/tests/language_diagnostics.rs).
An overlapping standalone build replaced `target/debug/talos` while the
workspace tests ran. The workspace test expected 23 native grammars
and the standalone binary `acc74dfe70b1` reported 10. Reproduced that
failure. `cargo test --locked --workspace --test language_diagnostics --no-run`
restored the workspace binary `83c078382d0d`. The unchanged test binary
`63d61f835724` passed both cases. Kept other debug builds out of that
directory for the full repeat.

At `a62cc2c50` the full repeat passed. The 185 unfiltered summaries
from `cargo test --locked --workspace` recorded 6,527 passes and no
failures. The one ignored Git fixture belongs to its parent test.
Three filtered subprocess checks passed separately. Formatting,
workspace check and Clippy, SDK and SQLite fixtures and both governance
validators passed. Two pre-existing Search intake warnings remain.

## Verified merge

Completion Commit: f24ebd2f1e12476eb552533f80356b3b28b708dd

[Implementation #1576](https://github.com/wjhuang88/talos/pull/1576) merged
`2e7dc3569a4c0f60b33b514e2728664dec625c8a` into
`444fb2e20073af04651d1a331f0486324fa3ffaa`. Both parents
and tree `6ed99a5205bdde0ae0671162bacb22fea2f24a0f` matched
the [integrated review](https://github.com/wjhuang88/talos/pull/1576#issuecomment-8176265852).
The language changes and the six files in [#1575](https://github.com/wjhuang88/talos/pull/1575)
both survived the merge, including four shared indexes. Both validators
passed on the combined tree. The clean candidate preflight recorded
6,527 unfiltered passes, three child checks and one existing ignored
fixture.

[PR CI](https://github.com/wjhuang88/talos/actions/runs/52456545220) passed 22 jobs
on attempt 1. [Main CI](https://github.com/wjhuang88/talos/actions/runs/52461744030) passed
12 jobs on attempt 1 with 3 skipped.

Installed both builds from a clean checkout of the merge using the
offline locked install command above. The musl build added
`--target x86_64-unknown-linux-musl` with
`CC_x86_64_unknown_linux_musl=musl-gcc` in a separate target directory.
Each installed binary matched the corresponding reviewed build byte
for byte. Both reported 24 IDs, 10 native grammars and 15 direct choices.

| Installed CLI | Bytes | SHA-256 |
|---|---:|---|
| GNU | 77,425,272 | `d062454e4412cc06eba90b204b53d8b98eec64836f500e5b6ee82c51c657f585` |
| musl | 77,547,440 | `114cc55a85bf192a90f06bf4d1f7ee34337bbd28fc10bc7737fa79344f8dcbcc` |

Each installation passed 46 sessions with 268 tool calls and 224 guest
dispatches. Compared the results and dispatch counts to the candidate
and across builds. Repeated 36 mixed directory cases, 11 input size
checks and 20 depth observations per build. Checked Bash aliases,
script markers, terminal cancellation, missing languages, individual
and combined selections and bursts. Each build read the other's five
saved files offline, returned all 20 expected results and removed the
files. Both downloaded all 15 archives with an empty PATH. All five
private terminal confirmations on each build installed the exact file
without a model request.

This changes the standalone source build. No Talos release. Retain
#616, plugin #197 and TOOL-008, including the known query and highlight
limits. Decide the remaining eight 0.1.0 languages and Rust and Python
separately. YAML still has no direct grammar to retire.
