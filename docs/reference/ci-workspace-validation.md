# Workspace validation contracts and measurements

[CI-001](../tasks/2027-01-01-ci-workspace-validation.md) covers the macOS and
Windows workspace jobs and the Linux SDK consumer. The [platform map](TEST-005-B-platform-coverage.md)
covers the other jobs. Keep [CI routing](../sop/TESTING.md#pull-request-ci-routing),
both aggregate checks and release eligibility unchanged.

The [accepted comparison](#accepted-comparison) reduced median exact-hit
elapsed time by 22.91% on macOS and 16.31% on Windows. Cargo invocations
with a finished profile fell from 21 to 16 and 27 to 18 respectively.
See the [coverage map](#initial-coverage-review) for the regressions that
now share an execution and the contracts that still require isolation.
Use the [inventory procedure](#reviewing-a-standalone-check) when updating CI.

## Reproduce a measurement

From the checkout with authenticated read access to Actions, run the following.
The reporter reads job metadata and streams only derived records to stdout.
It needs the GitHub CLI for the same reason as the existing attempt collector.
Offline, use the synthetic fixtures. If access or logs are unavailable, retain
the gap. Use a repository API client instead if the attempt collector migrates.

```sh
python3 -B scripts/test_ci_quality.py
python3 -B scripts/report_workspace_cost.py 52982806800 52982266520 52964666463 > costs.jsonl
git ls-tree HEAD crates Cargo.lock tests/fixtures/{runtime-sdk-external,sqlite-api-external}/Cargo.lock
cargo tree --locked --workspace --edges normal,build,dev --prefix none --format '{p}|{f}'
cargo test --locked --workspace --timings --no-run
cargo test --locked --workspace --features talos-runtime/shared-composition --lib --timings --no-run
cargo test --locked -p talos-agent --lib --timings --no-run
```

Run the last commands on the native host at the selected revision. Keep the
same target directory. Compare Cargo timing files, feature trees and the
emitted test executable hashes. Repeat with the package and flags of a
suspected rebuild. A repeated package/version line alone proves no waste.

**Frozen protocol.** Compare successful first attempts only. Hold the crates
tree, three lockfiles, toolchain, architecture, image, route, checkpoint mode
and coverage constant. Use the [W1 thresholds](../backlog/active/CI-001-ci-reliability-follow-up.md#performance-and-release-gates)
unchanged. Collect at least three samples on each side for each native job in
each cold and exact-hit group. A restored prefix, missing metadata, a partial
retry, a skipped check or a failed route cannot fill a group. Retain them in
the attempt report. Repeated job names with identical start and end on a
retry can be carried over under new job IDs. Charge their runner time once.

- Queue seconds run from job creation to start. Elapsed seconds cover the
  runner job, including setup and teardown. Sum distinct jobs for the entire
  route. Compare like job sets, record PR-only matrices separately.
- `cargo_s` is elapsed time Cargo reports in finished dev/test profiles.
  This includes checks, linking and Cargo preparation, even for a warm launch.
  Cargo rounds long timings. Raw rustc CPU time is unavailable. Each element
  in `builds` gives the profile, package counts and end time. Subtract seconds
  for approximate start on streamed commands. A selector can buffer Cargo
  output until its tests finish. For those groups use the duration inside
  each summary and the enclosing step boundaries. Correlate with `steps`
  and the workflow at the reported SHA. `suites[].artifact` identifies the test executable.
  A trailing list of unfinished compiles excludes the sample.
- `test_s` sums the parent libtest summary per execution. Pair ordered Cargo
  headers with summaries matching the outer test count, even when a
  complete suite precedes its header. Child summaries in uncaptured output
  overlap the parent.
  When a child has the same count, check the raw log for ambiguity.
  A list command or custom harness can
  have no summary. Unknown suites have null times. `other_s` includes those
  gaps, doctests, audits, process startup and setup. A negative residual
  indicates overlap. Do not use that sample for comparisons.
- Keep run, attempt, job, SHA, cache classification, restore time, fixture,
  host, image version and command set with the report. Review the route's
  queue and elapsed distributions using the wider attempt window. Report
  medians and ranges for small cohorts. Keep raw logs out of the repository.

### Repeat the performance check

Retain the full attempt ledger. Prepare one JSONL file per revision with
the reporter above, selecting all comparable, successful first attempts
from the declared window. Keep priming runs, mixed cache states, retries
and exclusions in the ledger with their reasons. Confirm equivalent commands
and required coverage in the workflow diff. With both revisions available
in the local Git checkout, run the following.

```sh
python3 -B scripts/compare_workspace_cost.py baseline.jsonl candidate.jsonl
```

Each side needs at least three full paired cold runs and three full paired
exact hits. Each numeric triple is minimum, median and maximum in seconds.
The check compares the held source trees, runner inputs, job sets and
budgets. Invalid inputs and missed budgets return nonzero. The report
cannot establish test coverage or approve a merge or release.

## Initial coverage review

The [previous change](../tasks/2026-12-26-ci-workflow-gates.md#candidate-validation)
reduced the number of full runs and limited the SDK selector to named
tests. A filter limits execution after Cargo has selected and built the
targets. The selector still launched six test commands on each platform.
Two of them targeted Runtime's local-storage library separately. The
Windows job also built Agent alone before building the workspace and
repeated the two native Pull targets on their own package graphs.
An exact [dependency cache hit](https://github.com/Swatinem/rust-cache/blob/d1527c8f67ef9af357290475d4af4b0fab8f12e0/README.md#cache-details)
still leaves the workspace crates to compile.

[Original workflow](https://github.com/wjhuang88/talos/blob/a842a3376c46c390393460bb485178dd6d9bf018/.github/workflows/ci.yml)
and [preflight](https://github.com/wjhuang88/talos/blob/a842a3376c46c390393460bb485178dd6d9bf018/scripts/release_preflight.sh)
are the rollback sources. For any row, restore the affected invocation and
associated selector from that revision in a reviewed change. Re-run the
affected native positive path and missing-case or failure fixture. Stop a
migration if the original failure signal cannot be reproduced.

Unless marked reduced or conditional, rows run on the full native route after
both prerequisites. The workflow owner is @wjhuang88. The area in each row
identifies the contract reviewer. Every ordinary or isolated command must
exit successfully. Timings in seconds are observations from the first attempt
of [macOS](https://github.com/wjhuang88/talos/actions/runs/52982266520/job/164045444664)
and [Windows](https://github.com/wjhuang88/talos/actions/runs/52982266520/job/164045444693).
These two jobs passed. Linux language checks failed that attempt, so it is
excluded from paired route comparisons.

| Scope and area | Prior checks and elapsed seconds | Disposition and required signal |
|---|---|---|
| Both, CI | Checkout, pinned toolchain, Rust cache (6/7/96 Mac, 10/13/86 Windows) | Retain setup. Require selected SHA and toolchain. A cache miss must allow a cold build. |
| Mac, CI | Diff whitespace (1), reduced docs (skipped here) | Keep base diff on both routes. On reduced Ubuntu run site, installer and classifier fixtures only. |
| Mac, release | Preflight (1221 including the next two rows) | Keep locked metadata and version sync, site and installer checks, offline installer fixture, text boundary, classifier and Azure/provider audits. Reuse both upstream governance checks only through the CI flag. |
| Mac, workspace | Format, check, Clippy denying warnings, workspace tests | Keep all. Check named results against their own suite. Never accept a filtered or empty required case. |
| Mac, external consumers | SDK metadata, three notebook feature trees, six independent cargo runs, SQLite consumer | Retain independent locks, one direct SDK dependency, default, coding, notebook, local-storage, bundle-discovery and managed-languages, including disabled-feature checks. Keep external SQLite API execution. |
| Mac, Runtime | Isolated local-storage (121) | Retain check, all-target Clippy, library and vector_source tests. Reuse library results for 15 named cases and preserve the isolated notebook host. |
| Mac and Windows, SDK | I334 selector (51 and 142), five normal-edge dependency reports and six named groups | Reuse workspace Session, replay and Memory results (7/3/10). Require Runtime SDK/profile/host (11/4/10) on the isolated local-storage graph. Keep dependency reports for default Runtime, notebook, local-storage, CLI and Desktop UI. |
| Mac, Session | Pending permission regression (1) | Run the exact case with uncaptured output on the workspace library graph. Require one pass and PermissionDenied. NotFound alone must fail. |
| Mac, CLI | Default build and locale, TUI and search override processes (137) | Keep real default build, all three consumers and 15-minute limit. Unified features differ. |
| Both, dependencies | Locked fetch (9/14), offline audits (217/4) | Keep all-feature fetch, Unix JSON, version, registry and cross-shell parity fixtures, PowerShell mapping, failure, baseline, snapshot, candidates, real locked workspace and immutability assertions. |
| Windows, diagnostics | Native Git paths, shell, writable mapping probe (1/0) | Retain executable and mapping checks. Propagate discovery and probe failures. |
| Windows, workspace | Format, check, Clippy (9/51/28) | Keep pinned locked checks and deny warnings. |
| Windows, Tools | Model lifecycle, Git, PowerShell (15/132/18) | Keep exact 7/33/5 serial selections, inventory, Git preparation and PowerShell child tests. Minimal features differ from the Desktop observer graph. |
| Windows, Runtime and MCP | Independent native Pull and prepared transport (included in Git) | Require shared-composition explicitly and all four cases per binary in the workspace. Preserve actual native cancellation, approvals, transport and disconnect outcomes. |
| Windows, Agent | Separate full checkpoint build, discovery and execution (included below) | Keep the full case isolated in time with exact selection and restart assertions. Reuse workspace libraries. Skip only that executed case in the following suite. Compact runs it ordinarily. |
| Windows, workspace | Prebuild (363), execution (987) | Retain both 20-minute budgets, uncaptured output, module identity, process observer cleanup, workspace failure summary and walkthrough pass. |
| Windows, Session | WAL concurrency probe and upload (3/1), failure upload (conditional) | Keep probe after workspace start even on failure. It can fail independently. Preserve original failure, both upload conditions and retention. |
| Windows, governance and CLI | Native governance (16), default mock process (61) | Keep PowerShell validation and default CLI invocation. No workspace feature substitution. |
| Linux, SDK | [Desktop job](https://github.com/wjhuang88/talos/actions/runs/52982266520/attempts/1) SDK selector (173) | No workspace transcript. Keep five trees and all 45 names via isolated invocations. Retain native packages, Bubblewrap, lease exclusion and Desktop checks. |

No historical delivery-only check earns a permanent exception. Keep separate
evidence for different feature graphs, real processes and platform behavior.
An iteration number in a Rust test identifier remains part of its exact name.

## Reviewing a standalone check

The [inventory](ci-checks.tsv) covers every named step in CI. The checkout,
toolchain, Python setup and cache actions form one setup row per job. The
five-target Kit has one reusable workflow row. A row binds a contract to
its job and command sources. Commands supporting the same assertion share
the row and its cost. A new independent contract gets its own named step,
even if its implementation lives in a helper. Do not bury a separate
delivery check in an existing step.

1. Start with the ordinary native suite. For a proposed exception record
   the missing evidence, exact assertion, configuration, expected failure
   and rollback in the owner document. Link a measurement with runner,
   route, cache state and elapsed seconds. Compare the entire route when
   work changes jobs. Use a local measurement with its platform stated
   until comparable CI evidence is available.
2. Run `python3 -B scripts/validate_ci_checks.py --list` and inspect the
   diff in every affected caller, including helpers. Update only reviewed
   rows. Use the exact job ID and step name, responsible GitHub handle,
   integer seconds, reason for isolation and event requiring another review.
   Record `permanent` and `-` for a durable contract, or a future UTC
   `YYYY-MM-DD` and concrete exit condition for a temporary one. The
   `signature` is the short digest shown by the command.
3. Run `scripts/validate_project_governance.sh .` or
   `./scripts/validate_project_governance.ps1 .`, then
   `python3 -B scripts/test_ci_workflows.py`. Project governance checks the
   live inventory on both routes before native jobs. The workflow fixtures
   check the wiring and negative cases. Missing, changed, duplicate, stale
   or expired rows block validation. No check is disabled by expiry. Restore
   the last reviewed command and row together if a change loses coverage.

Signatures include step bodies, literal paths under `scripts/`, Python
imports in that directory or beside a nested entry point, `Path.with_name`
and subprocess arguments assembled through simple assignments. The scan
considers all assignments to a referenced name in the file. It can flag
extra callers when functions reuse variable names. It ignores blank lines
and whole-line comments. This is a change detector for the current layout.
Review job-level conditions and dynamically constructed calls manually.
Use literal paths for new helpers. Extend discovery and a negative fixture
before introducing a new indirection. Reviewers check the assertion and
measurement themselves, including the cost of a helper used by several jobs.

Initial whole-second observations come from
[52982806800](https://github.com/wjhuang88/talos/actions/runs/52982806800/attempts/1),
[reduced docs](https://github.com/wjhuang88/talos/actions/runs/53007213185) and
[the Windows failure upload](https://github.com/wjhuang88/talos/actions/runs/52046864537/job/160929187946).
Use the Actions step timestamps, sum setup actions per runner and take
the maximum for matrices. The Kit uses the longest job. Zero means both
timestamps fell within the same second. Full native steps with measured
results use the [fifth trial's](#accepted-comparison) three exact-hit
medians. Linux SDK uses the six successful runs rounded up to a whole
second. Keep setup, conditional uploads and other initial observations
separate. These figures inform review. The budgets apply to job and
route medians.

## Historical reliability window

Use `collect_ci_attempts.py` for 2026-12-30T00:00:00Z through
2026-12-31T23:59:59Z, keep push and PR events, and run
`report_ci_attempts.py` with the reviewed inputs. Two manual measurements
are excluded. Of 122 runs, 77 passed on the first attempt and 21 failed
(77/98, 78.6%). Twenty-four cancellations are separate. First-attempt
jobs included 928 successes, 92 failures, 711 skips and 209 cancellations.
Of 21 later attempts, 13 passed, four failed and four were cancelled.
None had a fully reviewed input match. Retain the first outcomes.

Use attempt 1's Jobs API timestamps for the following seconds. Identify
the route by its selected job names. Count a matrix only when actual
target jobs appear. Keep the 10 failures and 16 cancellations without a
resolved preflight name separate. Times use successful first attempts,
including setup and teardown. Each cell gives median / nearest-rank P90.
The small groups describe this window only.

| Selected jobs | Pass / fail / cancelled | Total runner | macOS queue | macOS elapsed | Windows queue | Windows elapsed |
|---|---|---|---|---|---|---|
| Reduced | 55 / 0 / 1 | 175 / 194 | — | — | — | — |
| Full | 11 / 3 / 7 | 7308 / 8582 | 2 / 114 | 2757 / 2906 | 2 / 2 | 2601 / 3118 |
| Full + Kit | 5 / 0 / 0 | 9785 / 11313 | 106 / 343 | 2758 / 2831 | 2 / 2 | 2341 / 2911 |
| Full + Computer | 1 / 1 / 0 | 12466 / 12466 | 911 / 911 | 2989 / 2989 | 269 / 269 | 3400 / 3400 |
| Full + both | 5 / 7 / 0 | 13620 / 15411 | 359 / 1711 | 2619 / 3072 | 3 / 305 | 2325 / 2525 |

The reduced Ubuntu documentation job queued 7 / 21 and ran 10 / 12.
The 22 successful full runs used macos-15 and windows-latest. They mix
revisions, images, caches and fixture selections. Use the controlled
cohorts below for performance acceptance. The baseline prime's Swift
fallback also appeared in [52964713524](https://github.com/wjhuang88/talos/actions/runs/52964713524/job/163986915750)
and [52873109451](https://github.com/wjhuang88/talos/actions/runs/52873109451/job/163684478422).
The shared assertion does not establish a common cause.

## Controlled comparison

Use [baseline e10fbc3d8](https://github.com/wjhuang88/talos/commit/e10fbc3d8aa557012b87fb587899c561fb256397),
[first candidate 031dd13c1](https://github.com/wjhuang88/talos/commit/031dd13c14d410561247874f5b857f8d6b74bc00),
[Windows linker trial 0111f36ac](https://github.com/wjhuang88/talos/commit/0111f36acdbfde11f24ed208959c8a75d1693cf1)
and [both linkers 9a16d2466](https://github.com/wjhuang88/talos/commit/9a16d24669e40f1a316d577d1616349c8ce56afa).
All use the product at the claim merge. Compare the same twelve jobs as
a full main push, including the two prerequisites and aggregate gates.
The Computer and Kit matrices are PR-only. Check them separately on the
implementation PR. The later integration of #1652 changes product inputs.

Both measurement refs replace automatic triggers with manual dispatch
and use independent concurrency groups. Only the two workspace jobs have
an adjustable cache prefix. Cold runs use an empty namespace, warm runs
use normal restore keys, and neither saves. A priming run can populate
the measurement ref only. The candidate's setup checks and corresponding
inventory entries reflect those input rules. Do not merge either harness.
Use only mainline CI to establish required PR and release evidence.

For reproduction at those revisions, review the [baseline wrapper](https://github.com/wjhuang88/talos/compare/a842a3376c46c390393460bb485178dd6d9bf018...e10fbc3d8aa557012b87fb587899c561fb256397)
and the [candidate wrapper](https://github.com/wjhuang88/talos/commit/2e0423758f5685978a3aa8a85ec458b1d268100c)
first. On authorized runners pin a measurement branch to the desired SHA.
The candidate branch advanced between trials. Use
`gh workflow run ci.yml --ref <measurement-branch> -f cache=cold` for
each cold sample. Use `prime` to populate the branch cache and `warm`
for a requested hit. Verify the run SHA and actual cache classification
in the resulting log. Do not infer a hit from the input.
Both wrappers predate the production dispatch path's explicit actionlint
run without a comparison base. They use the same diff-only condition.
The later retry reporting change affects analysis only.

### Trace a build to its command

For the paired full runs, index the reporter's `builds` array from one.
Use the profiles and package counts together with the following order.
The Windows list and exact calls each print a Cargo duration, even when
they reuse all artifacts. The standalone SDK selector formerly ran, in
order, Runtime SDK, Session replay, Runtime profile, Session library,
Memory library and Runtime notebook host. Linux now uses three commands
for those six groups. Its dependency reports still run first.

| Platform and targets | Baseline | Candidate |
|---|---|---|
| Mac, workspace check, Clippy and tests | 1–3 | 1–3 |
| Mac, external SDK default, coding, notebook, local-storage, bundle-discovery, managed-languages and SQLite | 4–10 | 4–10 |
| Mac, Runtime local-storage check, all-target Clippy and library plus vector_source | 11–13 | 11–13 |
| Mac, SDK selector | 14–19 | 14 notebook host only |
| Mac, Session denial and default CLI | 20–21 | 15–16 |
| Windows, workspace check and Clippy | 1–2 | 1–2 |
| Windows, Tools project-management library list and run | 3–4 | 3–4 |
| Windows, Git library list, gate list and gate run | 5–7 | 5–7 |
| Windows, Runtime and MCP Pull | 8–9 | workspace at 15 |
| Windows, Git library run, shell library and PowerShell integration list and run | 10–14 | 8–12 |
| Windows, Agent and workspace prebuild | 15–16 | 13 workspace |
| Windows, Agent list and exact run, then ordinary workspace | 17–19 | 14 exact pass, 15 ordinary |
| Windows, SDK selector | 20–25 | 16 isolated Runtime library and host |
| Windows, WAL example and default CLI | 26–27 | 17–18 |

In [the first hit](https://github.com/wjhuang88/talos/actions/runs/53063526596)
and [its candidate counterpart](https://github.com/wjhuang88/talos/actions/runs/53082140156),
macOS Session compile lines went from 11 to nine, Windows Tools from 13
to ten and Windows Agent from six to three. The seven external consumers
account for 75 of the candidate's 140 macOS lines. They exercise different
dependency graphs. The candidate's two Windows Agent runs share executable
suffix `53817cac2df182f2`. The earlier isolated run used `c2fe54bdbdd08057`.
The candidate's checkpoint and ordinary suite each added zero compile lines.

### Coverage comparison method

For each run check the logs of the two workspace jobs and Linux Desktop
against the [case lists](../../scripts/validate_native_contracts.py).
Check exact pass lines inside the right binary, the parent summary and
the job result. Check all five normal dependency reports. Find the two
Agent invocations on full Windows, one for the verified checkpoint and
one for the ordinary tests. Compare the executable suffixes within each
job. Check the PowerShell walkthrough and actual macOS permission denial.

For the broader comparison, use [53011211620](https://github.com/wjhuang88/talos/actions/runs/53011211620)
as the reference. Compare multisets of binary and passing test name from
the workspace command with the Windows checkpoint added back. Exclude
doctests and check the custom MCP harness via the Cargo exit status. In
the older macOS logs, match ordered headers to parent summaries with zero
filtered tests. Stderr can precede the previous stdout summary. On Windows,
begin each suite at its libtest banner. In [164603243797](https://github.com/wjhuang88/talos/actions/runs/53155017975/job/164603243797)
the `diagnostics_e2e` header follows its eight-test banner and first two
passes by under 2 ms. Verify both [names in source](https://github.com/wjhuang88/talos/blob/9a16d24669e40f1a316d577d1616349c8ce56afa/crates/talos-cli/tests/diagnostics_e2e.rs#L59-L80)
and the preceding three-case `copilot_config` summary. The CLI
mock response can run directly into a test line. Split the known
ending `without making real API calls.test ` at `test `. CLI listings
split a config test name from its trailing `ok` in
[164344805431](https://github.com/wjhuang88/talos/actions/runs/53072749935/job/164344805431),
[164516831373](https://github.com/wjhuang88/talos/actions/runs/53127359460/job/164516831373)
and [164521979343](https://github.com/wjhuang88/talos/actions/runs/53129077303/job/164521979343).
For this comparison only, join the two lines when adjacent or separated
solely by the one or two workspace listings and optional dry-run footer.
Check the parent result and reject any intervening test output.
Keep the contract verifier strict. Count parent passes separately
because child processes also print names.

Replaying 44 job transcripts corrected the test and other time columns
below. The reporter previously lost 6.68 s for the late header above.
It could also assign a summary reprinted by grep to the last library.
The two original budget reports were byte-identical after replay.
All build, elapsed, queue and total runner measurements stayed unchanged.

### Retained build configurations

- Both systems build the default CLI explicitly. The workspace graph
  includes the built-in language backends in `talos-text`, Runtime
  shared composition and additional Tools features. The ordinary CLI
  excludes them. Compare `cargo tree --locked -p talos-cli -e normal`
  with the workspace command above using the same `{p}|{f}` format.
  A workspace process cannot prove the default standalone configuration.
- On Linux, Rust 1.99.0 and cargo-xwin 0.23.1, compare
  `cargo xwin check --locked --workspace --target x86_64-pc-windows-msvc --message-format=json`
  with the corresponding Clippy invocation ending in `-- -D warnings`.
  At `200093628` both emitted 798 compiler artifacts including 23 local
  non-build-script targets. Package, target, kind, features and profile
  matched. The drivers still differ. In a disposable library containing
  only `#[cfg(not(clippy))] compile_error!("ordinary compiler path selected");`,
  check exited 101 and Clippy exited 0. Retain both native checks.
- The Windows Tools selections keep their three distinct minimal feature
  graphs and serial execution. The default workspace includes additional
  consumers. Keep the independent WAL process, explicit dependency audits
  and isolated Runtime SDK features. No test timeout changed.

### Excluded attempts

- [53011179307](https://github.com/wjhuang88/talos/actions/runs/53011179307)
  primed the baseline and failed the macOS Swift assertion noted above.
- [53067687158](https://github.com/wjhuang88/talos/actions/runs/53067687158)
  primed an earlier candidate. The
  [uninstall assertion](https://github.com/wjhuang88/talos/actions/runs/53067687158/job/164328489749)
  passed on the [same-SHA macOS retry](https://github.com/wjhuang88/talos/actions/runs/53067687158/job/164340994079).
  Windows remained failed. The [output encoding error](https://github.com/wjhuang88/talos/actions/runs/53067687158/job/164328489796)
  also occurred on [53069727047](https://github.com/wjhuang88/talos/actions/runs/53069727047)
  and [53070412790](https://github.com/wjhuang88/talos/actions/runs/53070412790).
  Both started before diagnosis. See the [pilot record](../tasks/2027-01-01-ci-workspace-validation.md#native-pilot-failures).
- [53075783068](https://github.com/wjhuang88/talos/actions/runs/53075783068/job/164354566111)
  failed the unchanged Linux language job. The Swift download reported a
  missing or invalid HTTPS response. The log provides no HTTP status or
  cause. Exclude both native jobs from the paired comparison. The same
  language check passed on [the same revision](https://github.com/wjhuang88/talos/actions/runs/53076910185/job/164358148601).
- [53076910185](https://github.com/wjhuang88/talos/actions/runs/53076910185)
  passed and primed Windows. It mixed a macOS exact hit with a Windows
  cold build.
- [53081546752](https://github.com/wjhuang88/talos/actions/runs/53081546752/job/164373031607)
  failed the missing-record assertion at `review_tests.rs:472` on macOS.
  The same test at the same line failed on [main before this work](https://github.com/wjhuang88/talos/actions/runs/52335724857/job/161867580590).
  [53115827473](https://github.com/wjhuang88/talos/actions/runs/53115827473/job/164480633193)
  failed the partial-record assertion in the same case at line 474 as in
  [53005254397](https://github.com/wjhuang88/talos/actions/runs/53005254397/job/164122751211).
  The test sources match. The logs omit the actual returned errors.
  Ten exact runs and three four-thread runs of all seven review tests
  passed with the local Linux workspace binary.
- [53083339249](https://github.com/wjhuang88/talos/actions/runs/53083339249/job/164378869288)
  and [53113060784](https://github.com/wjhuang88/talos/actions/runs/53113060784/job/164471803616)
  timed out waiting two seconds for provider entry in the Runtime fork
  case on Windows. [52649547479](https://github.com/wjhuang88/talos/actions/runs/52649547479/job/162932360583)
  reports the same failure before these changes. The two failures and
  successful paired runs on both revisions show the same ordinary Runtime
  executable suffix `03f96bf75e92485f`. This supports the graph comparison,
  without establishing the cause of the delay. Ten isolated Linux runs and
  three four-thread runs of all 165 Runtime library cases passed. Both
  times the native WAL probe and both uploads succeeded. The workspace
  remained failed, the CLI smoke stayed skipped and the Windows aggregate
  rejected the result.
- [53084656298](https://github.com/wjhuang88/talos/actions/runs/53084656298/job/164382837037)
  reached the 20-second child restart deadline in the isolated Windows
  checkpoint. It logged `linear_persist_cursor_failed` and
  `history_preparation_deadline` at provider step 9 with no verification
  calls. Both diagnostics also appear in
  [46353335269](https://github.com/wjhuang88/talos/actions/runs/46353335269/job/141632737906).
  A shared cause is unconfirmed. The upload ran. The ordinary suite
  never started, so the WAL probe stayed skipped. Three exact executions
  with the full Linux workspace binary and the new verifier passed in
  14.60, 15.17 and 14.53 seconds. Keep the full checkpoint and deadline.
- [53086926029](https://github.com/wjhuang88/talos/actions/runs/53086926029/job/164390290019)
  failed the macOS Wikipedia proxy fallback child at `web_search.rs:843`.
  The child reported `Elapsed` and finished in 30.01 seconds. The
  [December 10 job](https://github.com/wjhuang88/talos/actions/runs/48442130046/job/148797599380)
  reported the same error at the same line in 30.02 seconds with the
  same source blob `a2c0819b8`. The test sets a five-second async deadline
  and uses a reserved invalid host. The logs do not identify the delay.
  Ten exact Linux executions and three four-thread runs of all 30
  web_search tests passed.

### Cache observations

The successful macOS pilot retry saved a 2,495,050,069-byte archive in a
67-second post step. The successful Windows prime saved 2,334,474,713
bytes in 123 seconds. At 03:21 UTC on 2027-01-01 the six entries shown
by `gh cache list` totaled 10,695,677,699 bytes, about 9.96 GiB including
the Desktop and registry archives. That leaves little room for additional
archives at the current storage limit. Main's old workspace keys were
absent. The two measurement caches are branch-scoped and cannot warm the
implementation PR. Do not infer the reason for a particular eviction.
Measure actual hits again on main. Retain restore access on Kit PRs, with
no PR-only saves for the five separate release architectures.

### Results by run

Use the two printed revisions above and the first eligible pairs in dispatch
order. Baseline and candidate mostly ran in sequence because the earlier
archives could be evicted on a new save. Both used Rust 1.99.0
(`b940084d7`), full checkpoint, macos-15-arm64 `20261215.0602.1` and
windows-2025-vs2026 `20261213.340.1`. Columns show queue / restore /
Cargo / elapsed seconds rounded to the nearest second, then compile lines.
A cold lookup below half a second rounds to zero. Runner time sums all
twelve executed jobs. Use the stored precision for the budget decision.
Different hosts, queue conditions and the other jobs' caches can affect
these timings even on the same image.

`base` is `e10fbc3d8`. The first candidate, `reuse`, is `031dd13c1`.

| Revision | Cache | Run | macOS | Windows | Runner s |
|---|---|---|---|---|---|
| base | cold | [53011211620](https://github.com/wjhuang88/talos/actions/runs/53011211620) | 562 / 0 / 1777 / 2610 / 1780 | 63 / 0 / 1909 / 3221 / 1537 | 9322 |
| base | exact | [53063526596](https://github.com/wjhuang88/talos/actions/runs/53063526596) | 2 / 102 / 897 / 1961 / 144 | 1 / 72 / 759 / 1974 / 117 | 5616 |
| base | cold | [53063530521](https://github.com/wjhuang88/talos/actions/runs/53063530521) | 69 / 0 / 2067 / 2972 / 1780 | 2 / 0 / 1623 / 2813 / 1537 | 7353 |
| base | exact | [53064110805](https://github.com/wjhuang88/talos/actions/runs/53064110805) | 2 / 48 / 611 / 1419 / 144 | 2 / 88 / 869 / 2139 / 117 | 5439 |
| base | exact | [53066965149](https://github.com/wjhuang88/talos/actions/runs/53066965149) | 2 / 67 / 809 / 1846 / 144 | 1 / 68 / 664 / 1774 / 117 | 5193 |
| base | cold | [53068749781](https://github.com/wjhuang88/talos/actions/runs/53068749781) | 14 / 0 / 1869 / 2784 / 1780 | 1 / 0 / 1928 / 3271 / 1537 | 7797 |
| reuse | cold | [53072749935](https://github.com/wjhuang88/talos/actions/runs/53072749935) | 3 / 0 / 1623 / 2505 / 1651 | 2 / 1 / 954 / 1815 / 1243 | 6528 |
| reuse | cold | [53074498740](https://github.com/wjhuang88/talos/actions/runs/53074498740) | 3 / 0 / 1726 / 2601 / 1651 | 2 / 0 / 1583 / 2835 / 1243 | 7188 |
| reuse | cold | [53081156356](https://github.com/wjhuang88/talos/actions/runs/53081156356) | 6 / 0 / 1307 / 2179 / 1651 | 2 / 0 / 1204 / 2267 / 1243 | 6514 |
| reuse | exact | [53082140156](https://github.com/wjhuang88/talos/actions/runs/53082140156) | 2 / 59 / 615 / 1452 / 140 | 2 / 88 / 686 / 1925 / 82 | 5449 |
| reuse | exact | [53085999137](https://github.com/wjhuang88/talos/actions/runs/53085999137) | 2 / 46 / 671 / 1510 / 140 | 2 / 73 / 582 / 1753 / 82 | 5345 |
| reuse | exact | [53117588893](https://github.com/wjhuang88/talos/actions/runs/53117588893) | 4 / 50 / 654 / 1471 / 140 | 2 / 58 / 715 / 2024 / 82 | 5203 |

All twelve first attempts above passed both native jobs, the Linux SDK
selector, all other selected jobs and both aggregate gates. The five
dependency reports and all 45 SDK names matched on all three platforms.
Every pair had eight Windows Pull passes, a full Agent checkpoint, the
PowerShell walkthrough and actual macOS PermissionDenied evidence. The
ordinary multiset comparison found zero additions or omissions. macOS
had 6,659 parent passes, 6,662 printed names including nested cases and
6,657 distinct binary/name pairs. Windows had 6,449, 6,459 and 6,447.

Across all non-priming attempts on those two SHAs, the baseline passed
6/6. The first candidate passed 3/4 cold and 3/9 exact. See the failed
attempts above. Successful samples alone cannot show improved reliability.
The early encoding failures occurred on different revisions.

### First budget comparison

Median seconds and ranges unless labeled as counts. The changes are
relative to the baseline. The comparator returned 1. Both exact-hit
Windows targets missed their budgets. The two macOS exact-hit targets,
cold elapsed times and both route totals passed.

| Cache | Measurement | Baseline | Reuse | Change |
|---|---|---|---|---|
| cold | macOS elapsed | 2784 (2610–2972) | 2505 (2179–2601) | -10.02% |
| cold | macOS Cargo | 1868.92 (1776.68–2067.27) | 1622.59 (1307.11–1726.3) | -13.18% |
| cold | macOS queue | 69 (14–562) | 3 (3–6) | -95.65% |
| cold | macOS parent tests | 494.73 (425.73–497.15) | 433.69 (425.18–470.67) | -12.34% |
| cold | macOS other | 407.52 (407.31–420.26) | 440.82 (411.44–446.41) | +8.17% |
| cold | macOS compile lines | 1780 | 1651 | -7.25% |
| cold | Windows elapsed | 3221 (2813–3271) | 2267 (1815–2835) | -29.62% |
| cold | Windows Cargo | 1908.55 (1622.68–1928.05) | 1203.95 (954.1–1582.97) | -36.92% |
| cold | Windows queue | 2 (1–63) | 2 | +0.00% |
| cold | Windows parent tests | 1168.35 (1070.04–1205.59) | 936.9 (766.34–1123.26) | -19.81% |
| cold | Windows other | 137.17 (120.07–143.81) | 125.93 (93.91–128.59) | -8.19% |
| cold | Windows compile lines | 1537 | 1243 | -19.13% |
| cold | route total runner | 7797 (7353–9322) | 6528 (6514–7188) | -16.28% |
| exact | macOS elapsed | 1846 (1419–1961) | 1471 (1452–1510) | -20.31% |
| exact | macOS Cargo | 808.96 (610.69–896.75) | 653.74 (615.39–671.34) | -19.19% |
| exact | macOS queue | 2 | 2 (2–4) | +0.00% |
| exact | macOS restore | 67.45 (48.07–101.64) | 50.39 (45.98–59.33) | -25.29% |
| exact | macOS parent tests | 470.33 (397.95–524.89) | 420.03 (383.58–440.11) | -10.69% |
| exact | macOS other | 437.72 (362.29–499.26) | 357.25 (326.76–409.1) | -18.38% |
| exact | macOS compile lines | 144 | 140 | -2.78% |
| exact | Windows elapsed | 1974 (1774–2139) | 1925 (1753–2024) | -2.48% |
| exact | Windows Cargo | 758.72 (663.74–869.39) | 685.81 (581.51–714.82) | -9.61% |
| exact | Windows queue | 1 (1–2) | 2 | +100.00% |
| exact | Windows restore | 72.34 (67.6–88.04) | 73.42 (58.29–87.94) | +1.49% |
| exact | Windows parent tests | 1018.3 (831.12–1029.77) | 1003.99 (977.25–1115.37) | -1.41% |
| exact | Windows other | 151.8 (124.64–211.54) | 135.52 (120.82–147.26) | -10.72% |
| exact | Windows compile lines | 117 | 82 | -29.91% |
| exact | route total runner | 5439 (5193–5616) | 5345 (5203–5449) | -1.73% |

The following cells give median step / Cargo seconds rounded independently.
Group adjacent steps per run before taking medians. The final five rows
show the longest Windows test execution per named binary in seconds with
its range. Child summaries are excluded.

| Stage or Windows test binary | Cold base | Cold reuse | Hit base | Hit reuse |
|---|---|---|---|---|
| macOS Preflight | 1957 / 1412 | 1843 / 1322 | 1032 / 525 | 981 / 538 |
| macOS Local storage and named SDK | 419 / 381 | 257 / 224 | 182 / 141 | 97 / 71 |
| macOS Denial | 0 / 0 | 2 / 1 | 1 / 0 | 1 / 1 |
| macOS CLI | 161 / 110 | 122 / 75 | 128 / 80 | 90 / 51 |
| Windows Check and Clippy | 451 / 443 | 339 / 336 | 94 / 91 | 98 / 97 |
| Windows Tools selections and former Pull | 558 / 498 | 226 / 191 | 176 / 125 | 106 / 66 |
| Windows Prebuild | 643 / 640 | 423 / 421 | 389 / 386 | 365 / 363 |
| Windows Workspace including checkpoint | 1123 / 19 | 914 / 18 | 968 / 16 | 979 / 14 |
| Windows Named verification | 222 / 166 | 163 / 120 | 135 / 79 | 96 / 51 |
| Windows WAL probe | 2 / 1 | 19 / 17 | 2 / 1 | 15 / 13 |
| Windows Default CLI | 135 / 132 | 103 / 101 | 63 / 62 | 74 / 72 |
| talos_tools | 335 (272–338) | 242 (185–336) | 243 (202–281) | 279 (241–333) |
| talos_plugin | 125 (115–126) | 94 (75–125) | 110 (81–111) | 113 (109–125) |
| talos | 79 (78–80) | 60 (50–79) | 70 (53–72) | 72 (70–79) |
| talos_agent | 75 (71–81) | 69 (59–74) | 73 (62–74) | 70 (69–73) |
| talos_session | 55 (50–62) | 47 (44–53) | 45 (42–57) | 46 (45–49) |

The standalone SDK step disappeared from both native jobs. macOS reuses
the local-storage library test and still runs the independent notebook
host. Windows moved Pull into its ordinary run. Some cost moved with it.
The cold prebuild printed 422 compile lines after the change, up from 362,
while the Git step dropped from 512 to 111. The WAL probe now pays for
Session dependencies previously prepared by the standalone selector.
Keeping it preserves its separate failure and diagnostic evidence.

Linux SDK step times across the same six runs per side were 50.5 seconds
(37–182) and 46 seconds (33–59). This job's cache was uncontrolled.
On macOS the CI debug setting applies to several stages at once. These
paired timings measure the combined change. The local single-command
experiments in the [task record](../tasks/2027-01-01-ci-workspace-validation.md#w1-and-w2-checkpoint--2027-01-01)
and the command table identify which invocations disappeared. Neither
establishes a speedup for every individual command.

### Windows linker trial

[0111f36ac](https://github.com/wjhuang88/talos/commit/0111f36acdbfde11f24ed208959c8a75d1693cf1)
changes only the Windows workspace linker from the first candidate.
Keep the same baseline, pairing protocol, original budgets and job set.
Record independent first attempts here. The following runs are excluded.

- [53121728991](https://github.com/wjhuang88/talos/actions/runs/53121728991/job/164499047549)
  was a cache prime. On the unchanged macOS job worker 4 of six Session
  opens reported SQLite codes 5/261 (`SQLITE_BUSY_RECOVERY`) at schema
  initialization. Four attempts took 544 ms against a 500 ms retry
  deadline. The other five workers committed. The same case appears
  in the [historical failures](TEST-005-A-failure-fingerprints.tsv#L140).
  Ten exact Linux runs passed in 0.06–0.16 seconds. Keep the six-way
  assertion and existing budget. The [Windows workspace](https://github.com/wjhuang88/talos/actions/runs/53121728991/job/164499047512)
  passed and saved 2,332,173,184 bytes in a 135-second post step.
- [53122806233](https://github.com/wjhuang88/talos/actions/runs/53122806233/job/164502514658)
  hit the same macOS `swift: PlainText` assertion at `language_identity.rs:196`
  as the baseline prime.
- [53129403950](https://github.com/wjhuang88/talos/actions/runs/53129403950/job/164522985247)
  failed the macOS CLI Rust highlight assertion at
  [integration.rs:763](https://github.com/wjhuang88/talos/blob/a842a3376c46c390393460bb485178dd6d9bf018/crates/talos-cli/src/language_routing/integration.rs#L760-L766).
  The log omits the returned variant and elapsed highlight time. Ten
  isolated Linux runs and three four-thread runs of the nine language
  routing cases passed. On the unmodified Linux baseline workspace
  binary, run `language_routing::integration::same_session_rebuild_uses_only_the_published_selection`
  with `--exact --nocapture` under GDB. Pass SIGILL to the process and
  stop once at `<arborium::highlighter::Highlighter>::highlight_spans`.
  Immediate continuation passed. Holding the process for 600 ms before
  continuing reproduced the same assertion. This exceeds the existing
  [500 ms budget](https://github.com/wjhuang88/talos/blob/a842a3376c46c390393460bb485178dd6d9bf018/crates/talos-text/src/lib.rs#L324-L338).
  This demonstrates timing sensitivity on the baseline. The cause on
  the hosted Mac is unconfirmed. A search of 84 failed macOS preflight
  logs from December 2026 found no earlier failure of this named test.
  Preserve the test and its deadline.
- [53132368697](https://github.com/wjhuang88/talos/actions/runs/53132368697/job/164532401669)
  failed the Windows CLI archive restart test during append at
  [history_restore.rs:783](https://github.com/wjhuang88/talos/blob/a842a3376c46c390393460bb485178dd6d9bf018/crates/talos-cli/src/history_restore.rs#L778-L785)
  with `session identity custody unavailable`. The WAL probe and both
  uploads passed. The CLI smoke stayed skipped and the Windows gate failed.
  Ten isolated Linux baseline runs and three runs of the 14 history
  restore cases with four threads passed. In the same binary under GDB,
  stop on the first `Session::append`, then at the second
  `identity_custody::check_not_retired` call, inside `append_entry`.
  Immediate continuation passed. A 1.1 s pause reproduced the same message
  and line. Delaying the earlier history tip read instead reported
  `history source must be a regular file`. Expiry of the existing
  [one second budget](https://github.com/wjhuang88/talos/blob/a842a3376c46c390393460bb485178dd6d9bf018/crates/talos-session/src/identity_custody.rs#L196-L217)
  is one possible explanation. Lock and database failures can return
  the same message. No underlying cause was recorded on Windows.
  Of 52 failed Windows workspace test logs examined from November 27
  through December 31, 2026, [one earlier job](https://github.com/wjhuang88/talos/actions/runs/52046864537/job/160929187946)
  reported the same message in a different operation, fork intent.
  None reported this CLI test failing.

The trial passed 3/5 cold attempts and 3/4 requested hits, excluding
the prime. All six eligible pairs had the original product inputs, full
fixture and runner images. The [coverage comparison](#coverage-comparison-method)
found the same parent totals, no missing or added binary/name pairs and
all required isolated evidence. Both Windows Agent runs used suffix
`53817cac2df182f2`. The columns use the [same units](#results-by-run).

| Revision | Cache | Run | macOS | Windows | Runner s |
|---|---|---|---|---|---|
| lld | cold | [53123869326](https://github.com/wjhuang88/talos/actions/runs/53123869326) | 3 / 0 / 1655 / 2492 / 1651 | 2 / 0 / 1510 / 2792 / 1243 | 6762 |
| lld | exact | [53126434440](https://github.com/wjhuang88/talos/actions/runs/53126434440) | 2 / 55 / 402 / 1125 / 140 | 1 / 64 / 493 / 1515 / 82 | 4684 |
| lld | cold | [53127359460](https://github.com/wjhuang88/talos/actions/runs/53127359460) | 3 / 0 / 1445 / 2281 / 1651 | 2 / 0 / 1209 / 2279 / 1243 | 6328 |
| lld | exact | [53129077303](https://github.com/wjhuang88/talos/actions/runs/53129077303) | 2 / 38 / 691 / 1467 / 140 | 1 / 62 / 562 / 1680 / 82 | 4885 |
| lld | cold | [53132615224](https://github.com/wjhuang88/talos/actions/runs/53132615224) | 57 / 0 / 1197 / 1930 / 1651 | 2 / 0 / 1154 / 2257 / 1243 | 5923 |
| lld | exact | [53135229437](https://github.com/wjhuang88/talos/actions/runs/53135229437) | 3 / 77 / 718 / 1690 / 140 | 2 / 79 / 549 / 1643 / 82 | 4837 |

| Cache | Measurement | Baseline | Windows LLD | Change |
|---|---|---|---|---|
| cold | macOS elapsed | 2784 (2610–2972) | 2281 (1930–2492) | -18.07% |
| cold | macOS Cargo | 1868.92 (1776.68–2067.27) | 1445.37 (1197.23–1654.81) | -22.66% |
| cold | macOS queue | 69 (14–562) | 3 (3–57) | -95.65% |
| cold | macOS parent tests | 494.73 (425.73–497.15) | 392.48 (340.47–400.05) | -20.67% |
| cold | macOS other | 407.52 (407.31–420.26) | 435.3 (392.24–444.41) | +6.82% |
| cold | Windows elapsed | 3221 (2813–3271) | 2279 (2257–2792) | -29.25% |
| cold | Windows Cargo | 1908.55 (1622.68–1928.05) | 1209.04 (1153.51–1510.25) | -36.65% |
| cold | Windows queue | 2 (1–63) | 2 | +0.00% |
| cold | Windows parent tests | 1168.35 (1070.04–1205.59) | 989.93 (953.6–1146.26) | -15.27% |
| cold | Windows other | 137.17 (120.07–143.81) | 116.02 (113.27–135.11) | -15.42% |
| cold | route total runner | 7797 (7353–9322) | 6328 (5923–6762) | -18.84% |
| exact | macOS elapsed | 1846 (1419–1961) | 1467 (1125–1690) | -20.53% |
| exact | macOS Cargo | 808.96 (610.69–896.75) | 690.55 (401.58–717.96) | -14.64% |
| exact | macOS queue | 2 | 2 (2–3) | +0.00% |
| exact | macOS restore | 67.45 (48.07–101.64) | 55.47 (37.86–77.4) | -17.77% |
| exact | macOS parent tests | 470.33 (397.95–524.89) | 381.21 (330.25–481.37) | -18.95% |
| exact | macOS other | 437.72 (362.29–499.26) | 357.38 (337.7–413.27) | -18.35% |
| exact | Windows elapsed | 1974 (1774–2139) | 1643 (1515–1680) | -16.77% |
| exact | Windows Cargo | 758.72 (663.74–869.39) | 548.57 (493.45–562.29) | -27.70% |
| exact | Windows queue | 1 (1–2) | 1 (1–2) | +0.00% |
| exact | Windows restore | 72.34 (67.6–88.04) | 64.49 (61.88–78.93) | -10.85% |
| exact | Windows parent tests | 1018.3 (831.12–1029.77) | 901.28 (842.66–944.91) | -11.49% |
| exact | Windows other | 151.8 (124.64–211.54) | 114.22 (110.92–114.4) | -24.76% |
| exact | route total runner | 5439 (5193–5616) | 4837 (4684–4885) | -11.07% |

The comparator returned 1. Seven of eight limits passed. Exact macOS Cargo
missed by 2.934 s. The macOS job was unchanged from the first candidate.
Even on the same image, it ranged from 401.58 to 717.96 s of Cargo time.
Keep this outcome separate from the first candidate's 653.74 s median.

Compared with that first candidate, the Windows prebuild fell from 363
to 273 s of Cargo time on hits and from 421 to 401 s cold. Exact default
CLI builds fell from 72 to 59 s and isolated SDK from 51 to 43 s.
Cold Windows elapsed rose 12 s against that candidate. Compile counts
were unchanged. Tools, Plugin, CLI and Agent parent tests took 236, 93,
59 and 63 s on hits. The unchanged Linux SDK step took 39.5 s (33–52)
across the six pairs. Host speed can affect tests and builds together.
To revert Windows linking, remove the job's `CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER`
in a reviewed PR with its workflow test and updated inventory.

### macOS linker trial

The [initial configuration](https://github.com/wjhuang88/talos/actions/runs/53139552910/job/164554681754)
failed to load LLVM. The [corrected setup](https://github.com/wjhuang88/talos/actions/runs/53140364794/job/164557330376)
used the matching Rust component. See the [diagnosis and inputs](../tasks/2027-01-01-ci-workspace-validation.md#w4-windows-linker-results-and-macos-trial).
Both warm-ups also failed Linux language download, first
[CSS](https://github.com/wjhuang88/talos/actions/runs/53139552910/job/164554681775)
and then [Go](https://github.com/wjhuang88/talos/actions/runs/53140364794/job/164557330382).
The same unmodified job passed CSS on the second run. Neither log
provided an HTTP status. On January 1 at 12:54 UTC, downloading GitHub
Release assets 955900398 and 955878810 on Linux returned 377,761 and
390,781 bytes with SHA-256 digests matching the published filenames.
This later check cannot establish the cause or replace the runner job.

The corrected macOS job took one second to configure the linker and
saved a 2,493,881,795-byte branch cache in a 67 s post step. Windows
hit the previous trial's exact key. The two new cache keys and setup
costs require fresh observations after merge.

The first [cold attempt](https://github.com/wjhuang88/talos/actions/runs/53141348327/job/164560492746)
returned `Busy` in `withdrawn_and_expired_evidence_allows_only_offline_removal`
on macOS. [52658861884](https://github.com/wjhuang88/talos/actions/runs/52658861884/job/162962905518)
reported the same error and case before this work with identical test
source `cdd289f66`. Ten isolated executions and three four-thread runs
of all 14 uninstall tests passed on the Linux baseline. Retain the
[I404 investigation](../iterations/I404-signed-store-locks.md#evidence-before-activation)
and the original assertions. The failed operation is unknown.

[53146377605](https://github.com/wjhuang88/talos/actions/runs/53146377605/job/164576309649)
failed the missing-record `Replay` assertion at `review_tests.rs:472`
already seen in [52335724857](https://github.com/wjhuang88/talos/actions/runs/52335724857/job/161867580590).
[53147977533](https://github.com/wjhuang88/talos/actions/runs/53147977533/job/164581142965)
returned `Busy` from the same case without identifying the operation.
Repeating the ten isolated and three four-thread, seven-case runs on
the original Linux binary passed. I404's descriptor lifetime evidence
does not establish either failure's cause. The lock behavior remains
outside this CI change.

[53151021562](https://github.com/wjhuang88/talos/actions/runs/53151021562/job/164590804323)
missed the expected grant refusal (`Error::Consent`) at
`review_tests.rs:163`. [52785223478](https://github.com/wjhuang88/talos/actions/runs/52785223478/job/163385729411)
had the same test source (`20b9d87000`) and assertion. The returned
variant is unknown.

On [Windows in the same attempt](https://github.com/wjhuang88/talos/actions/runs/53151021562/job/164590804372)
the isolated checkpoint passed in 25.55 s. The ordinary Agent suite
used the same executable (`53817cac2df182f2`), with 810 passes, two
failures and the checkpoint filtered out. The WAL probe and both uploads
ran. Both aggregate gates failed. The two affected cases passed together
ten times on the original Linux workspace executable with two test threads
(1.46–5.53 s). For controlled replays use its unmodified binary with
`--exact --nocapture` under GDB. Immediate continuation passed at each
breakpoint below.

- `session::tests::fixture_persistence_failure_is_observable_in_error`
  timed out before tool entry at `tests.rs:4864`. A 5.3 s pause at the
  first `PendingSubmissionStore::recover_running` reproduced that line
  and `Elapsed(())`. The same delay at `CapturingSequenceModel::stream`
  passed. The assertion covers startup and admission before the fixture
  introduces its intended persistence error.
- `session::tests::checkpoint_acceptance::mem007_actor_compression_keeps_one_durable_source_and_receipt_after_reopen`
  failed in its restart child at `checkpoint_acceptance_tests.rs:977`,
  step 2, `mem007-recover-1`. Delivery recorded `history_present=false`,
  `query_returned=false`, and 1,999,995 µs of its 2 s budget remaining.
  Follow the child through exec and pause for 10.3 s at the first
  `History::prepare_until`. This exceeds the separate [10 s preparation
  budget](https://github.com/wjhuang88/talos/blob/a842a3376c46c390393460bb485178dd6d9bf018/crates/talos-agent/src/checkpoint_history.rs#L539-L556)
  and reproduced the same absent-history diagnostic and step.

These baseline reproductions demonstrate timing sensitivity. Neither
the Windows pre-entry delay nor the history preparation outcome was
logged in enough detail to determine the cause. Keep the assertions,
test threads and budgets. A search of 60 failed Windows workspace test
logs from November 15 through December 31, 2026 found neither named
failure. Eight logs contained `history/checkpoint execution unavailable`,
including [a different checkpoint case](https://github.com/wjhuang88/talos/actions/runs/46426955195/job/141878301686).

The unmodified [serial Windows Desktop job](https://github.com/wjhuang88/talos/actions/runs/53152244861/job/164594823381)
passed 130 cases and failed `enabled_auto_allow_once_reports_without_manual_approval`.
It recorded `auto_decision` at 22.8522 ms and `tool_requested` at
34.6793 ms. The last stage was `process_started`, with no tool result
by 15 s. This repeats the [earlier stage](../tasks/2026-12-26-ci-workflow-gates.md#windows-desktop-scheduling-on-2026-12-27)
under serial scheduling. Keep this failure in the separate Desktop
investigation under #1543. Exclude this whole run from both cohorts.

In the same run the [Windows workspace](https://github.com/wjhuang88/talos/actions/runs/53152244861/job/164594823444)
passed its 1,061 s workspace step and all required Git and SDK cases.
The independent WAL example exited 1. Ten of 48 workers reported SQLite
code 5 (`SQLITE_BUSY`) at schema creation. On extended paths five workers
in round 1 took 569 ms each and five in round 3 took 502 ms each against
the 500 ms retry budget. The WAL upload succeeded. The workspace failure
upload correctly stayed skipped because the tests passed. Governance
inside that job, audit and smoke stayed skipped. The Windows gate failed.
[46426955195](https://github.com/wjhuang88/talos/actions/runs/46426955195/job/141878301686)
already reported this schema error on extended and ordinary paths with
the same probe and SQL sources (`ef25af11fa`, `c896100bfb`). Neither
the timing nor path spelling establishes a common cause. Keep this
separate gate and its diagnostic upload.

The next [macOS cold preflight](https://github.com/wjhuang88/talos/actions/runs/53155151854/job/164603953891)
returned `Busy` in `only_an_independently_pinned_current_initial_policy_can_open_a_challenge`.
The error lacks the failing operation. Ten isolated runs and all three
four-thread runs of its review suite passed on the original Linux binary.
[51820443921](https://github.com/wjhuang88/talos/actions/runs/51820443921/job/160207331749)
failed the same case with identical test source at a different assertion,
`review_tests.rs:302` (`Error::Profile` expected, actual result unknown).
Preserve the original test, policy and concurrency.

[53159031174](https://github.com/wjhuang88/talos/actions/runs/53159031174/job/164616226931)
hit the 20-minute Windows test deadline. The ordinary Tools binary
started 851 s into the step, leaving 349 s. Its PowerShell native
pipeline printed a 60 s notice 323 s later. All three successful cold
baselines also printed that notice. They entered Tools at 749, 715
and 780 s, spent 338, 272 and 335 s there and still needed 31–36 s
after Tools. The [process log](https://github.com/wjhuang88/talos/actions/runs/53159031174/artifacts/18411751096)
last sampled four Tools processes and two powershell.exe processes
at 16:14:11 UTC. There was no parent result. This shows budget pressure
without establishing a hung process. The WAL probe and both uploads
succeeded. Native Git verification, SDK, audit and CLI smoke did not run.

All three exact-hit pairs for the two workspace jobs lacked Desktop
caches on macOS and Linux. Compare the [macOS](https://github.com/wjhuang88/talos/actions/runs/53145012489/job/164571902573)
and [Linux](https://github.com/wjhuang88/talos/actions/runs/53145012489/job/164571902617)
jobs to the [earlier hits](https://github.com/wjhuang88/talos/actions/runs/53135229437).
Windows Desktop still hit. On these pairs macOS Desktop rose from the
baseline median of 133 s to 491 s and Linux from 220 s to 570 s.
All jobs outside the two workspaces together rose from 1,681 s to
2,197 s. Include every job in the runner budget regardless of cache state.
A count of five available archives at 16:15 UTC included an earlier
3,247,777,260-byte macOS workspace key. The two trial workspace archives,
three prior Desktop archives and registry key would total 10,692,207,896
bytes, leaving about 43 MiB of 10 GiB. This estimate cannot identify an
eviction reason or predict how long a key will remain available.

At `9a16d2466` three of eight cold and three of five warm first
attempts succeeded, excluding priming. All six pairs matched the held
inputs, dependency reports and test identities from the [baseline](#coverage-comparison-method).
The two Agent executions still used `53817cac2df182f2`. The Linux SDK
step took 151.5 s (112–182) across those six runs. Columns use the
[original units](#results-by-run).

| Revision | Cache | Run | macOS | Windows | Runner s |
|---|---|---|---|---|---|
| mach | cold | [53142737987](https://github.com/wjhuang88/talos/actions/runs/53142737987) | 3 / 0 / 1456 / 2285 / 1651 | 2 / 0 / 1361 / 2508 / 1243 | 7673 |
| mach | exact | [53145012489](https://github.com/wjhuang88/talos/actions/runs/53145012489) | 3 / 69 / 650 / 1479 / 140 | 2 / 61 / 539 / 1775 / 82 | 5440 |
| mach | cold | [53148800600](https://github.com/wjhuang88/talos/actions/runs/53148800600) | 3 / 0 / 1545 / 2345 / 1651 | 1 / 0 / 1525 / 2892 / 1243 | 7486 |
| mach | exact | [53155017975](https://github.com/wjhuang88/talos/actions/runs/53155017975) | 2 / 79 / 794 / 1815 / 140 | 2 / 54 / 670 / 1901 / 82 | 5913 |
| mach | exact | [53157395340](https://github.com/wjhuang88/talos/actions/runs/53157395340) | 2 / 35 / 651 / 1428 / 140 | 2 / 74 / 664 / 1945 / 82 | 6373 |
| mach | cold | [53164570543](https://github.com/wjhuang88/talos/actions/runs/53164570543) | 34 / 0 / 1416 / 2235 / 1651 | 2 / 0 / 1371 / 2503 / 1243 | 7611 |

| Cache | Measurement | Baseline | Both linkers | Change |
|---|---|---|---|---|
| cold | macOS elapsed | 2784 (2610–2972) | 2285 (2235–2345) | -17.92% |
| cold | macOS Cargo | 1868.92 (1776.68–2067.27) | 1455.91 (1416.5–1545.19) | -22.10% |
| cold | macOS queue | 69 (14–562) | 3 (3–34) | -95.65% |
| cold | macOS parent tests | 494.73 (425.73–497.15) | 428.24 (421.53–439.97) | -13.44% |
| cold | macOS other | 407.52 (407.31–420.26) | 389 (371.4–396.85) | -4.54% |
| cold | Windows elapsed | 3221 (2813–3271) | 2508 (2503–2892) | -22.14% |
| cold | Windows Cargo | 1908.55 (1622.68–1928.05) | 1370.77 (1361.1–1524.59) | -28.18% |
| cold | Windows queue | 2 (1–63) | 2 (1–2) | +0.00% |
| cold | Windows parent tests | 1168.35 (1070.04–1205.59) | 1021.61 (995.55–1223.85) | -12.56% |
| cold | Windows other | 137.17 (120.07–143.81) | 136.42 (124.96–143.33) | -0.55% |
| cold | route total runner | 7797 (7353–9322) | 7611 (7486–7673) | -2.39% |
| exact | macOS elapsed | 1846 (1419–1961) | 1479 (1428–1815) | -19.88% |
| exact | macOS Cargo | 808.96 (610.69–896.75) | 651.4 (650.31–794.12) | -19.48% |
| exact | macOS queue | 2 | 2 (2–3) | +0.00% |
| exact | macOS restore | 67.45 (48.07–101.64) | 68.62 (34.71–78.85) | +1.73% |
| exact | macOS parent tests | 470.33 (397.95–524.89) | 431.64 (408.41–464.47) | -8.23% |
| exact | macOS other | 437.72 (362.29–499.26) | 333.48 (328.43–477.56) | -23.81% |
| exact | Windows elapsed | 1974 (1774–2139) | 1901 (1775–1945) | -3.70% |
| exact | Windows Cargo | 758.72 (663.74–869.39) | 663.54 (538.87–670.37) | -12.54% |
| exact | Windows queue | 1 (1–2) | 2 | +100.00% |
| exact | Windows restore | 72.34 (67.6–88.04) | 61.25 (53.54–73.84) | -15.33% |
| exact | Windows parent tests | 1018.3 (831.12–1029.77) | 1048.39 (1034.54–1072.59) | +2.95% |
| exact | Windows other | 151.8 (124.64–211.54) | 135.03 (128.7–140.34) | -11.05% |
| exact | route total runner | 5439 (5193–5616) | 5913 (5440–6373) | +8.71% |

The comparator returned 1. The exact Windows job and Cargo time missed
both limits and the hot runner total rose 8.71%. Keep all six pairs.
The Windows command set was unchanged from `0111f36ac`. Median hot
prebuild Cargo time rose from 273 to 333 s, with 299 s of ordinary
Tools execution versus 236 s. Median time from the test step start to
the ordinary Agent header, excluding the isolated test's own reported
duration, was 17.24 s versus 19.40 s in the original baseline. This
includes job setup inside the step, Cargo and the other library launches.
The isolated call runs 21 library harnesses with the one exact filter.
Cargo 1.99.0 still requires [an unstable flag](https://doc.rust-lang.org/1.99.0/cargo/reference/unstable.html#feature-unification)
to unify the workspace when selecting just the Agent package. Retain
Cargo's normal package environment for this case.

### Windows PDB trial

Keep both linkers. With `CARGO_PROFILE_DEV_DEBUG=0` and
`CARGO_PROFILE_TEST_DEBUG=0`, [Rust 1.99.0](https://github.com/rust-lang/rust/blob/b940084d7eb6a299eb4bfeb8e34901bc051e7ac4/compiler/rustc_codegen_ssa/src/back/linker.rs#L1075-L1087)
still requests a PDB for every MSVC executable. It appends
[user linker arguments](https://github.com/rust-lang/rust/blob/b940084d7eb6a299eb4bfeb8e34901bc051e7ac4/compiler/rustc_codegen_ssa/src/back/link.rs#L3164)
late enough for [LLD 23](https://github.com/llvm/llvm-project/blob/release/23.x/lld/COFF/Driver.cpp#L1814-L1843)
to honor `/DEBUG:NONE`. The CI job does not upload or read these
files. Reproduce with a small locked executable, the pinned compiler,
`cargo xwin rustc --locked --offline --target x86_64-pc-windows-msvc`
on Linux and the bundled `rust-lld` via `-C linker`. Compare
`--print link-args` and `llvm-readobj --coff-debug-directory` in
separate target directories with and without `-C link-arg=/DEBUG:NONE`.
On the test fixture both used `/OPT:REF,NOICF` and `/DEBUG`. Adding
the override removed the 1,179,648-byte PDB and CodeView entry. The
executable went from 133,632 to 133,120 bytes. No inference about
native elapsed time follows from this example.

[5dca9259b](https://github.com/wjhuang88/talos/commit/5dca9259bd048dc10deef5a8d32861e206ea4cf7)
lets the excluded prime warm missing Desktop and registry caches on
the measurement branch. Cold and warm measurements still cannot save.
[ae84f56ea](https://github.com/wjhuang88/talos/commit/ae84f56ea6e152e351d0b4dc247de0b00e9d33ec)
changes only Windows workspace linker arguments. Require fresh cohorts.
Inspect all Desktop restore results before attributing route savings.
If richer symbols are needed for investigation, remove the target
Rust flag in the reproduction environment. Preserve the native observer,
failure uploads, CLI process and debug assertions.

[53170148447](https://github.com/wjhuang88/talos/actions/runs/53170148447)
primed Windows in a 181 s cache post step (2,257,605,701 bytes). macOS
workspace hit the prior key. The missing macOS and Linux Desktop keys
were populated. All three Desktop jobs restored exact matches on both
53176136603 and 53176177241. The prime stays outside both groups.

[53170157483](https://github.com/wjhuang88/talos/actions/runs/53170157483/job/164651077445)
failed the unchanged language job when adding Rust 0.3.2 at 17:09:11 UTC.
The HTTPS diagnostic lacked an HTTP status. The [same revision](https://github.com/wjhuang88/talos/actions/runs/53170148447/job/164651032524)
reported success 45 seconds later. At 17:52 UTC the Linux download of
asset 959726963 had 535,922 bytes. Its SHA-256 matched both the filename
and release metadata. Neither observation explains the failed transfer.

[53176136603](https://github.com/wjhuang88/talos/actions/runs/53176136603/job/164669908301)
failed two macOS `Error::Expired` assertions in `review_tests.rs`.
The quorum grant at line 150 had [failed previously](https://github.com/wjhuang88/talos/actions/runs/52649547479/job/162932360406)
with identical signed-store sources. The expiry-at-commit case at
line 413 failed again in [53176177241](https://github.com/wjhuang88/talos/actions/runs/53176177241/job/164670072452)
at line 418. The latter case first appeared on December 20 and was
absent from the December failure list. Both logs omit the returned error.

On the original Linux workspace binary the two tests passed together
ten times on two threads and the seven review cases passed three times
on four threads. To check lock sensitivity, use a separate temporary
directory for each exact case. In GDB pause at
[`talos_plugin::signed::local::exclusive_lock`](https://github.com/wjhuang88/talos/blob/a842a3376c46c390393460bb485178dd6d9bf018/crates/talos-plugin/src/signed/publisher_review.rs#L399)
on call 2 or 4 of `expiry_at_commit_does_not_consume_proof_and_reissue_keeps_the_root`
or call 6 of `quorum_proves_possession_only_and_revocation_is_terminal`.
Take an independent exclusive file lock on that fixture's `review.lock`.
Holding the lock reproduced the exact assertions at 413, 418 and 150
respectively. Releasing it before resuming passed all three controls.
This establishes a baseline failure mode before the expiry decision.
It cannot identify the holder or actual result on macOS. Keep the original
concurrency, assertions and I404 scope.

[53181743668](https://github.com/wjhuang88/talos/actions/runs/53181743668/job/164687746740)
repeated the macOS missing-record assertion at line 472 described
[above](#macos-linker-trial). [53185982380](https://github.com/wjhuang88/talos/actions/runs/53185982380/job/164701112827)
received the same HTTPS error as the first cold attempt, this time
for PHP 0.1.0. The [concurrent job](https://github.com/wjhuang88/talos/actions/runs/53185988998/job/164701230206)
installed PHP 49 s later. The later Linux download of asset 955894593
at 19:53 UTC matched the expected 445,063 bytes and both digests.
Keep the full route failures, including both unsuccessful downloads.

In successful run 53185988998 [Windows](https://github.com/wjhuang88/talos/actions/runs/53185988998/job/164701230176)
printed a Git initial commit and its two detail lines for `a.txt`
between `state::tests::history_submit_resets_cursor ...` and `ok`.
On [macOS](https://github.com/wjhuang88/talos/actions/runs/53185988998/job/164701230203)
a Git initialization message split the result for
`splash::tests::alternate_screen_splash_uses_compact_wordmark_when_narrow`.
The [TUI fixture](https://github.com/wjhuang88/talos/blob/ae84f56ea6e152e351d0b4dc247de0b00e9d33ec/crates/talos-tui/src/scrollback_status_git.rs#L299-L311)
runs these commands. For this comparison only, match the exact intervening
Git output and the following standalone `ok` in each respective job.
Both TUI summaries had zero filtered cases and 747 and 741 passes
respectively. The resulting name multisets matched the baseline.

[53197004968](https://github.com/wjhuang88/talos/actions/runs/53197004968/job/164736226403)
repeated the Swift `PlainText` assertion from the baseline prime. Its
[Windows checkpoint](https://github.com/wjhuang88/talos/actions/runs/53197004968/job/164736226488)
failed in 11.76 s. It reported `linear_index_build_failed`,
`archive_evidence_not_applicable` and two delivery failures with no
history or query and 1,999,990 and 1,999,996 µs left. The first refusal
was `history_search(user, step 5)` at the second submission.
[CI4728](../tasks/CI4728-windows-checkpoint-diagnostic-report.md)
reported a similar index failure during restart. That was a different
phase. [I425](../iterations/I425-go.md) also reports an earlier step 5
refusal with a different preparation diagnostic.

On the unmodified Linux baseline workspace binary run the same exact
full case with `--nocapture` under GDB. The [initial indexing work](https://github.com/wjhuang88/talos/blob/a842a3376c46c390393460bb485178dd6d9bf018/crates/talos-agent/src/checkpoint_history.rs#L160-L168)
has at most two seconds. Continuing at the first
`SessionIndex::begin_recovery_build` passed in 14.36 s. A 2.2 s pause
there produced the two preparation codes but still passed in 18.52 s.
Pausing 2.2 s at the second call instead reproduced the whole sequence,
including both failed deliveries, the assertions at `tests.rs:7306`
and `8024`, and the first refusal at step 5. The Windows diagnostic
identifies the failing index operation without its underlying error.
Keep the full 8,300 records and deadlines.

The [failure artifact](https://github.com/wjhuang88/talos/actions/runs/53197004968/artifacts/18424917950)
had only the process sample. The ordinary suite never started, so WAL
correctly stayed skipped. Retain the existing checkpoint transcript in
the failed step's artifact alongside any ordinary logs. This changes
diagnostics only. Successful measurements run the same Cargo commands
and skip the failure upload.

#### Windows PDB results

Use the [original columns and baseline](#controlled-comparison). Three of
seven cold runs and three of five exact attempts met the sampling rules.
All six successful pairs restored all three Desktop caches exactly.
The Linux SDK step took 35 s (34–53). macOS and Windows retained 6,659
and 6,449 parent passes, respectively, with the same test name multisets.
Both Windows Agent calls used `9c5fbeb4328c340b` on every pair.

| Revision | Cache | Run | macOS | Windows | Runner s |
|---|---|---|---|---|---|
| pdb | exact | [53181735939](https://github.com/wjhuang88/talos/actions/runs/53181735939) | 3 / 59 / 645 / 1505 / 140 | 2 / 55 / 404 / 1341 / 82 | 4830 |
| pdb | exact | [53185988998](https://github.com/wjhuang88/talos/actions/runs/53185988998) | 3 / 73 / 648 / 1547 / 140 | 2 / 67 / 697 / 2096 / 82 | 5191 |
| pdb | cold | [53190989282](https://github.com/wjhuang88/talos/actions/runs/53190989282) | 3 / 0 / 1593 / 2402 / 1651 | 2 / 0 / 1153 / 2323 / 1243 | 6464 |
| pdb | cold | [53190996115](https://github.com/wjhuang88/talos/actions/runs/53190996115) | 2 / 0 / 1432 / 2233 / 1651 | 2 / 0 / 1456 / 2766 / 1243 | 6796 |
| pdb | cold | [53196997892](https://github.com/wjhuang88/talos/actions/runs/53196997892) | 2 / 0 / 1707 / 2623 / 1651 | 2 / 0 / 1546 / 2848 / 1243 | 6965 |
| pdb | exact | [53203251481](https://github.com/wjhuang88/talos/actions/runs/53203251481) | 4 / 40 / 765 / 1642 / 140 | 2 / 56 / 661 / 2011 / 82 | 5509 |

| Cache | Measurement | Baseline | Windows without PDBs | Change |
|---|---|---|---|---|
| cold | macOS elapsed | 2784 (2610–2972) | 2402 (2233–2623) | -13.72% |
| cold | macOS Cargo | 1868.92 (1776.68–2067.27) | 1593.13 (1431.51–1706.64) | -14.76% |
| cold | macOS queue | 69 (14–562) | 2 (2–3) | -97.10% |
| cold | macOS parent tests | 494.73 (425.73–497.15) | 403.62 (393.57–423.17) | -18.42% |
| cold | macOS other | 407.52 (407.31–420.26) | 415.12 (397.79–493.11) | +1.86% |
| cold | Windows elapsed | 3221 (2813–3271) | 2766 (2323–2848) | -14.13% |
| cold | Windows Cargo | 1908.55 (1622.68–1928.05) | 1456.14 (1153.35–1545.61) | -23.70% |
| cold | Windows queue | 2 (1–63) | 2 | +0.00% |
| cold | Windows parent tests | 1168.35 (1070.04–1205.59) | 1150.31 (1051.65–1166.62) | -1.54% |
| cold | Windows other | 137.17 (120.07–143.81) | 135.51 (117.77–159.18) | -1.21% |
| cold | route total runner | 7797 (7353–9322) | 6796 (6464–6965) | -12.84% |
| exact | macOS elapsed | 1846 (1419–1961) | 1547 (1505–1642) | -16.20% |
| exact | macOS Cargo | 808.96 (610.69–896.75) | 647.73 (644.52–764.72) | -19.93% |
| exact | macOS queue | 2 | 3 (3–4) | +50.00% |
| exact | macOS restore | 67.45 (48.07–101.64) | 58.97 (40.45–73.14) | -12.58% |
| exact | macOS parent tests | 470.33 (397.95–524.89) | 424.03 (410.68–461.51) | -9.84% |
| exact | macOS other | 437.72 (362.29–499.26) | 377.48 (375.32–415.45) | -13.76% |
| exact | Windows elapsed | 1974 (1774–2139) | 2011 (1341–2096) | +1.87% |
| exact | Windows Cargo | 758.72 (663.74–869.39) | 660.9 (404.4–697.23) | -12.89% |
| exact | Windows queue | 1 (1–2) | 2 | +100.00% |
| exact | Windows restore | 72.34 (67.6–88.04) | 55.65 (55.32–67.16) | -23.07% |
| exact | Windows parent tests | 1018.3 (831.12–1029.77) | 1161.59 (786.14–1192.25) | +14.07% |
| exact | Windows other | 151.8 (124.64–211.54) | 132.86 (95.14–139.36) | -12.48% |
| exact | route total runner | 5439 (5193–5616) | 5191 (4830–5509) | -4.56% |

The comparator returned 1. The cold budgets, both hot macOS limits and
hot total runner budget passed. Windows missed both exact-hit limits.
The Windows cache shrank from 2,332,173,184 to 2,257,605,701 bytes. The
three warm jobs took 1,341, 2,096 and 2,011 s, including 404.40, 697.23
and 660.90 s of Cargo time. These timings cannot isolate a speedup from
removing PDBs. The Windows prebuild accounted for a median 325 s of Cargo
time, check and Clippy 97 s, Tools selections 68 s, SDK 56 s, WAL 14 s
and CLI 75 s. Median ordinary suite times were Tools 336, Plugin 127,
CLI 81, Agent 78 and Session 51 s. Medians of separate stages need not
add up to a median job.

### Windows dependency profile trial

On [53203251481](https://github.com/wjhuang88/talos/actions/runs/53203251481/job/164755871270)
and [53181735939](https://github.com/wjhuang88/talos/actions/runs/53181735939/job/164687706225)
the intervals ending in Plugin `signed::tests` passes covered about
124 of 127 s and 71 of 73 s. These are gaps between concurrent completions.
Use them to locate a cost, never to assign CPU time to individual tests.
The comparable Tools intervals were mostly real Git writes and native
PowerShell launches. Keep those processes and their deadlines intact.

On Linux at the same product revision use Rust 1.99.0, six Cargo workers,
debug information and incremental compilation off, and a separate target.
Compare the following library builds and their `cargo tree` reports with
the same features. Execute the resulting Plugin and Session libraries
from their package directories on two test threads. Check every listed
test by name. Use the order optimized, default, default, optimized.

```sh
cargo test --locked --workspace --features talos-runtime/shared-composition --lib --no-run --timings
cargo test --locked --workspace --features talos-runtime/shared-composition --lib --no-run --timings \
  --config profile.dev.package.curve25519-dalek.opt-level=2
```

The 2,449 feature rows matched. The dependency library took 0.6 s and
0.8 s. Its build script took 0.1 s and 0.2 s respectively. Replace
`--timings` with `--message-format=json` and compare the 777
`compiler-artifact` records by package ID, target, kind, features and
profile. Only `curve25519-dalek@5.1.0`'s library and build script moved
from optimization level 0 to 2. All debug assertion and overflow check
settings matched. A profile switch also rebuilt its
dependents once. The second build took 43.66 s including the wait for
the first build's target lock. Compare the total costs on fresh native
cohorts. All 288 Plugin cases passed in 14.44, 145.87, 149.19 and 22.39 s.
User CPU seconds were 27.68, 276.63, 276.70 and 28.65. The 453 Session
cases used the same binary in all four runs and took 10.52, 17.11,
38.64 and 21.85 s. No Session savings are assumed.

[Cargo 1.99 profiles](https://doc.rust-lang.org/1.99.0/cargo/reference/profiles.html#overrides)
allow package-specific optimization. The test profile inherits dev.
[Per-package environment overrides](https://doc.rust-lang.org/1.99.0/cargo/reference/config.html#profilenamepackagename)
are unsupported. Pass [`--config`](https://doc.rust-lang.org/1.99.0/cargo/reference/config.html#command-line-overrides)
on the three Windows workspace test invocations and the separate CLI
smoke build. Both use the same dependency. Include the value in the
cache key. The minimal Tools and isolated local-storage graphs did not
select that dependency. Leave the other jobs, workspace profiles, debug
assertions, overflow checks and release process alone.

The [measurement branch](https://github.com/wjhuang88/talos/commit/502b32c50e5578392af6a3d73a87a233222d657b)
uses the same Cargo commands and test selection as the PDB trial, with
this profile change. [4d019899c](https://github.com/wjhuang88/talos/commit/4d019899c808208042c9168d280b14b559358167)
aligns redirected output handling and checkpoint failure uploads with
the implementation. The successful path retains the same checks. Keep
the first three qualifying pairs of each class, all failures and the
[prime](https://github.com/wjhuang88/talos/actions/runs/53209302000)
as a separate observation.

[53209336159](https://github.com/wjhuang88/talos/actions/runs/53209336159/job/164775256881)
failed on macOS. The quorum test now failed its `Error::Consent`
assertion at line 163, also seen in
[52785223478](https://github.com/wjhuang88/talos/actions/runs/52785223478/job/163385729411).
In the [baseline contention experiment](#windows-pdb-trial),
stop at the ninth call to `exclusive_lock` instead. Holding the test
directory's lock reproduced that assertion. Releasing it before the call
passed. The macOS log does not show which error was returned. Keep the
failed attempt. [Windows](https://github.com/wjhuang88/talos/actions/runs/53209336159/job/164775256845)
passed in 2,191 s with a 26.30 s Plugin suite. Like the preceding trial,
the cold job had one `curve25519-dalek` compile line during check and one
during prebuild. The standalone CLI emitted none. Exclude the whole pair.

Priming run 53209302000 passed. The Windows post step took 173 s
and populated a 2,256,828,500-byte archive. macOS restored an exact hit.
The full native name comparisons and Linux SDK checks passed. Windows
used `6de1e469b9ea5a66` for both Agent commands. Start measuring the
exact-hit cohort only after this cache write.

[53214215015](https://github.com/wjhuang88/talos/actions/runs/53214215015/job/164790712424)
failed the macOS partial-record `Error::Profile` assertion at
`review_tests.rs:474`. [53005254397](https://github.com/wjhuang88/talos/actions/runs/53005254397/job/164122751211)
and [51379463787 attempt 2](https://github.com/wjhuang88/talos/actions/runs/51379463787/job/159075543127)
had the same assertion. The sixth `exclusive_lock` call on the unmodified
Linux test reproduced line 474 with the fixture lock held. Releasing
it passed. This is a possible failure mode. The native error is unknown.
Both excluded cold attempts retained all 6,449 Windows parent passes and
the original Windows test names.

[53218641142](https://github.com/wjhuang88/talos/actions/runs/53218641142/job/164804608123)
returned `Busy` on macOS from the same uninstall cancellation test as
[50100011404](https://github.com/wjhuang88/talos/actions/runs/50100011404/job/154471513941).
It did not identify the failing operation. The 1,285 s Windows
result with both workspace caches restored exactly remains excluded.

[53224112583](https://github.com/wjhuang88/talos/actions/runs/53224112583/job/164822368707)
repeated the Windows Desktop Auto timeout at `auto_tests.rs:244`.
130 passed. The remaining case logged the decision at 31.1131 ms and
tool request at 44.5352 ms. The native stage was `process_started`
at 15 s with no tool result. [53152244861](https://github.com/wjhuang88/talos/actions/runs/53152244861/job/164594823381)
and [52046864537](https://github.com/wjhuang88/talos/actions/runs/52046864537/job/160929187965)
stopped at the same stage. Retain this excluded run for #1543.

[53224975541](https://github.com/wjhuang88/talos/actions/runs/53224975541/job/164825315431)
again reported Swift as `PlainText` at `language_identity.rs:196` on macOS
as in the [baseline prime](https://github.com/wjhuang88/talos/actions/runs/53011179307/job/164142233278).
Exclude this exact-hit run, including its 1,977 s Windows result.

[Windows on 53225049639](https://github.com/wjhuang88/talos/actions/runs/53225049639/job/164825422127)
emitted the Git initialization notice immediately after the complete
`test splash::tests::gradient_matches_row_count ... ok` result at
01:26:15.7634491 UTC. For this identity comparison only, separate the
exact Git message at that boundary. The TUI parent passed all 747 cases
with zero filtered. Leave the production contract matcher unchanged.

### Accepted comparison

The [fifth candidate](https://github.com/wjhuang88/talos/commit/502b32c50e5578392af6a3d73a87a233222d657b)
passed all eight frozen limits against [the baseline](#controlled-comparison).
The first three successful cold pairs took six attempts and the first
three exact hits took five. Retain the five failed routes and separate
prime above. All 18 Desktop cache restores in the six qualifying routes
were exact. Do not infer higher reliability or an isolated linker effect
from these small samples.

Each platform cell gives queue, restore, Cargo and elapsed seconds followed
by compile lines. The final column sums all twelve jobs, excluding queue.

| Revision | Cache | Run | macOS | Windows | Runner s |
|---|---|---|---|---|---|
| curve | exact | [53215030618](https://github.com/wjhuang88/talos/actions/runs/53215030618) | 3 / 58 / 728 / 1604 / 140 | 2 / 67 / 597 / 1652 / 82 | 4847 |
| curve | cold | [53218978162](https://github.com/wjhuang88/talos/actions/runs/53218978162) | 10 / 0 / 1685 / 2486 / 1651 | 2 / 0 / 1156 / 2274 / 1243 | 6857 |
| curve | exact | [53221439932](https://github.com/wjhuang88/talos/actions/runs/53221439932) | 2 / 41 / 441 / 1152 / 140 | 2 / 68 / 591 / 1675 / 82 | 4291 |
| curve | cold | [53225049639](https://github.com/wjhuang88/talos/actions/runs/53225049639) | 2 / 0 / 1355 / 2147 / 1651 | 2 / 0 / 1471 / 2624 / 1243 | 6412 |
| curve | exact | [53228996421](https://github.com/wjhuang88/talos/actions/runs/53228996421) | 5 / 56 / 613 / 1423 / 140 | 2 / 49 / 401 / 1254 / 82 | 4731 |
| curve | cold | [53230321552](https://github.com/wjhuang88/talos/actions/runs/53230321552) | 3 / 0 / 1505 / 2331 / 1651 | 3 / 0 / 1357 / 2395 / 1243 | 6161 |

| Cache | Measurement | Baseline | Windows dependency profile | Change |
|---|---|---|---|---|
| cold | macOS elapsed | 2784 (2610–2972) | 2331 (2147–2486) | -16.27% |
| cold | macOS Cargo | 1868.92 (1776.68–2067.27) | 1505.04 (1354.67–1684.54) | -19.47% |
| cold | macOS queue | 69 (14–562) | 3 (2–10) | -95.65% |
| cold | macOS parent tests | 494.73 (425.73–497.15) | 425.1 (407.11–469.22) | -14.07% |
| cold | macOS other | 407.52 (407.31–420.26) | 385.04 (332.07–400.78) | -5.52% |
| cold | Windows elapsed | 3221 (2813–3271) | 2395 (2274–2624) | -25.64% |
| cold | Windows Cargo | 1908.55 (1622.68–1928.05) | 1356.78 (1155.83–1471.41) | -28.91% |
| cold | Windows queue | 2 (1–63) | 2 (2–3) | +0.00% |
| cold | Windows parent tests | 1168.35 (1070.04–1205.59) | 990.59 (906.51–1024.95) | -15.21% |
| cold | Windows other | 137.17 (120.07–143.81) | 127.26 (127.25–131.37) | -7.22% |
| cold | route total runner | 7797 (7353–9322) | 6412 (6161–6857) | -17.76% |
| exact | macOS elapsed | 1846 (1419–1961) | 1423 (1152–1604) | -22.91% |
| exact | macOS Cargo | 808.96 (610.69–896.75) | 612.79 (441.17–728.22) | -24.25% |
| exact | macOS queue | 2 | 3 (2–5) | +50.00% |
| exact | macOS restore | 67.45 (48.07–101.64) | 55.82 (41.09–57.55) | -17.25% |
| exact | macOS parent tests | 470.33 (397.95–524.89) | 403.18 (336.14–440.34) | -14.28% |
| exact | macOS other | 437.72 (362.29–499.26) | 351.21 (333.59–377.89) | -19.76% |
| exact | Windows elapsed | 1974 (1774–2139) | 1652 (1254–1675) | -16.31% |
| exact | Windows Cargo | 758.72 (663.74–869.39) | 590.67 (400.87–597.28) | -22.15% |
| exact | Windows queue | 1 (1–2) | 2 | +100.00% |
| exact | Windows restore | 72.34 (67.6–88.04) | 66.52 (48.94–67.94) | -8.05% |
| exact | Windows parent tests | 1018.3 (831.12–1029.77) | 866.78 (711.53–890.62) | -14.88% |
| exact | Windows other | 151.8 (124.64–211.54) | 121.42 (92.66–125.77) | -20.01% |
| exact | route total runner | 5439 (5193–5616) | 4731 (4291–4847) | -13.02% |

For each stage compare median elapsed / Cargo seconds. The final five
rows give parent test execution seconds for the slowest Windows libraries
or binaries, with ranges. The Linux SDK step took 41.5 s (32–51) over
these six pairs, against 50.5 s (37–182) in the baseline.

| Stage or Windows executable | Cold baseline | Cold candidate | Hit baseline | Hit candidate |
|---|---|---|---|---|
| macOS Preflight | 1957 / 1412 | 1683 / 1209 | 1032 / 525 | 929 / 476 |
| macOS Local storage and named SDK | 419 / 381 | 236 / 204 | 182 / 141 | 103 / 74 |
| macOS Denial | 0 / 0 | 2 / 1 | 1 / 0 | 1 / 1 |
| macOS CLI | 161 / 110 | 107 / 67 | 128 / 80 | 100 / 59 |
| Windows Check and Clippy | 451 / 443 | 419 / 416 | 94 / 91 | 87 / 85 |
| Windows Tools selections and former Pull | 558 / 498 | 262 / 223 | 176 / 125 | 96 / 59 |
| Windows Prebuild | 643 / 640 | 428 / 427 | 389 / 386 | 302 / 300 |
| Windows Workspace including checkpoint | 1123 / 19 | 962 / 16 | 968 / 16 | 842 / 13 |
| Windows Named verification | 222 / 166 | 180 / 140 | 135 / 79 | 88 / 48 |
| Windows WAL probe | 2 / 1 | 21 / 20 | 2 / 1 | 15 / 13 |
| Windows Default CLI | 135 / 132 | 121 / 118 | 63 / 62 | 68 / 66 |
| talos_tools | 335 (272–338) | 282 (244–333) | 243 (202–281) | 273 (189–275) |
| talos_plugin | 125 (115–126) | 24 (23–28) | 110 (81–111) | 22 (19–23) |
| talos | 79 (78–80) | 57 (51–57) | 70 (53–72) | 46 (40–49) |
| talos_agent | 75 (71–81) | 77 (72–95) | 73 (62–74) | 68 (59–69) |
| talos_session | 55 (50–62) | 52 (46–79) | 45 (42–57) | 43 (43–46) |

All six pairs matched the [original coverage](#coverage-comparison-method).
The two Windows Agent invocations shared `6de1e469b9ea5a66`. The isolated
Git selections still exercise minimal features and serial processes.
Plugin fell from 110 to 22 s on hits. Tools rose from 243 to 273 s
and the WAL step from 2 to 15 s. Keep the original assertions and
failure uploads. In particular, a passing workspace cannot replace
the independent concurrent WAL check.

For a regression, compare against the [pre-change workflow](https://github.com/wjhuang88/talos/blob/a842a3376c46c390393460bb485178dd6d9bf018/.github/workflows/ci.yml)
and restore the affected contract and inventory together. To isolate
cost regressions, first remove the Windows package override from the
four commands, environment and cache input together. The Windows PDB
flag and linker, and the macOS linker step and LLVM component can also
be reverted independently in a reviewed change. Repeat the relevant
native gates after each reviewed change.
